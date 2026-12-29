use async_trait::async_trait;
use sdkwork_database_config::DatabaseEngine;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_okf_candidate_store::{
    KnowledgeOkfCandidateListItem, KnowledgeOkfCandidateStore, KnowledgeOkfCandidateStoreError,
    UpsertKnowledgeOkfCandidateRecord,
};
use sdkwork_intelligence_knowledgebase_service::ports::okf_concept_revision_metadata_store::UpdateOkfConceptCandidateStateRecord;
use sdkwork_knowledgebase_contract::OkfConceptPublishState;
use sqlx::AnyPool;
use std::sync::Arc;

use crate::db::sql_timestamp::SqlTimestampDialect;
use crate::id::{default_knowledge_id_generator, KnowledgeIdGenerator};
use crate::postgres_okf_candidate_transaction::{
    update_okf_candidate_state_by_concept_row_id_in_transaction,
    upsert_okf_candidate_in_transaction, OKF_CANDIDATE_ACTIVE_STATUS,
};

const MAX_CANDIDATE_ROWS: i64 = 200;

#[derive(Debug, Clone)]
pub struct PostgresKnowledgeOkfCandidateStore {
    pool: AnyPool,
    tenant_id: u64,
    organization_id: u64,
    id_generator: Arc<dyn KnowledgeIdGenerator>,
    timestamp_dialect: SqlTimestampDialect,
}

impl PostgresKnowledgeOkfCandidateStore {
    pub fn new(pool: AnyPool, tenant_id: u64, organization_id: u64) -> Self {
        Self::with_id_generator(
            pool,
            tenant_id,
            organization_id,
            default_knowledge_id_generator(),
        )
    }

    pub fn with_id_generator(
        pool: AnyPool,
        tenant_id: u64,
        organization_id: u64,
        id_generator: Arc<dyn KnowledgeIdGenerator>,
    ) -> Self {
        Self {
            pool,
            tenant_id,
            organization_id,
            id_generator,
            timestamp_dialect: SqlTimestampDialect::default(),
        }
    }

    pub fn with_database_engine(mut self, database_engine: DatabaseEngine) -> Self {
        self.timestamp_dialect = SqlTimestampDialect::from_database_engine(database_engine);
        self
    }

    /// Returns a clone bound to an explicit verified request organization lane.
    pub fn with_organization_lane(mut self, organization_id: u64) -> Self {
        self.organization_id = organization_id;
        self
    }
}

#[async_trait]
impl KnowledgeOkfCandidateStore for PostgresKnowledgeOkfCandidateStore {
    async fn upsert_candidate(
        &self,
        record: UpsertKnowledgeOkfCandidateRecord,
    ) -> Result<(), KnowledgeOkfCandidateStoreError> {
        let mut transaction = self.pool.begin().await.map_err(sqlx_error)?;
        upsert_okf_candidate_in_transaction(
            &mut transaction,
            self.tenant_id,
            self.organization_id,
            &self.id_generator,
            self.timestamp_dialect,
            record,
        )
        .await?;
        transaction.commit().await.map_err(sqlx_error)?;
        Ok(())
    }

    async fn update_candidate_state_by_concept_row_id(
        &self,
        concept_row_id: u64,
        state: OkfConceptPublishState,
        reviewer_id: Option<u64>,
        review_note: Option<String>,
    ) -> Result<(), KnowledgeOkfCandidateStoreError> {
        let mut transaction = self.pool.begin().await.map_err(sqlx_error)?;
        update_okf_candidate_state_by_concept_row_id_in_transaction(
            &mut transaction,
            self.tenant_id,
            self.organization_id,
            self.timestamp_dialect,
            UpdateOkfConceptCandidateStateRecord {
                concept_row_id,
                state,
                reviewer_id,
                review_note,
            },
        )
        .await?;
        transaction.commit().await.map_err(sqlx_error)?;
        Ok(())
    }

    async fn list_open_candidates(
        &self,
        space_id: Option<u64>,
    ) -> Result<Vec<KnowledgeOkfCandidateListItem>, KnowledgeOkfCandidateStoreError> {
        let tenant_id = to_i64("tenant_id", self.tenant_id)?;
        let organization_id = to_i64("organization_id", self.organization_id)?;
        let rows = if let Some(space_id) = space_id {
            let space_id = to_i64("space_id", space_id)?;
            sqlx::query_as::<_, (i64, String)>(
                r#"
                SELECT c.id, k.state
                FROM kb_okf_concept c
                INNER JOIN kb_okf_candidate k
                  ON k.tenant_id = c.tenant_id
                 AND k.organization_id = c.organization_id
                 AND k.space_id = c.space_id
                 AND k.concept_id = c.concept_id
                 AND k.status = $2
                WHERE c.tenant_id = $1
                  AND c.organization_id = $3
                  AND c.space_id = $4
                  AND c.status = $2
                  AND k.state IN ('candidate_ready', 'needs_review')
                ORDER BY k.created_at DESC, c.id DESC
                LIMIT $5
                "#,
            )
            .bind(tenant_id)
            .bind(OKF_CANDIDATE_ACTIVE_STATUS)
            .bind(organization_id)
            .bind(space_id)
            .bind(MAX_CANDIDATE_ROWS)
            .fetch_all(&self.pool)
            .await
            .map_err(sqlx_error)?
        } else {
            sqlx::query_as::<_, (i64, String)>(
                r#"
                SELECT c.id, k.state
                FROM kb_okf_concept c
                INNER JOIN kb_okf_candidate k
                  ON k.tenant_id = c.tenant_id
                 AND k.organization_id = c.organization_id
                 AND k.space_id = c.space_id
                 AND k.concept_id = c.concept_id
                 AND k.status = $2
                WHERE c.tenant_id = $1
                  AND c.organization_id = $3
                  AND c.status = $2
                  AND k.state IN ('candidate_ready', 'needs_review')
                ORDER BY k.created_at DESC, c.id DESC
                LIMIT $4
                "#,
            )
            .bind(tenant_id)
            .bind(OKF_CANDIDATE_ACTIVE_STATUS)
            .bind(organization_id)
            .bind(MAX_CANDIDATE_ROWS)
            .fetch_all(&self.pool)
            .await
            .map_err(sqlx_error)?
        };

        rows.into_iter()
            .map(|(concept_row_id, publish_state)| {
                Ok(KnowledgeOkfCandidateListItem {
                    concept_row_id: from_i64("concept_row_id", concept_row_id)?,
                    publish_state: publish_state_from_str(&publish_state)?,
                })
            })
            .collect()
    }

    async fn list_open_candidates_page(
        &self,
        space_id: Option<u64>,
        cursor: Option<u64>,
        page_size: u32,
    ) -> Result<
        (Vec<KnowledgeOkfCandidateListItem>, Option<String>, bool),
        KnowledgeOkfCandidateStoreError,
    > {
        let tenant_id = to_i64("tenant_id", self.tenant_id)?;
        let organization_id = to_i64("organization_id", self.organization_id)?;
        let space_id = space_id
            .map(|value| to_i64("space_id", value))
            .transpose()?;
        let cursor = cursor.map(|value| to_i64("cursor", value)).transpose()?;
        let page_size = page_size.clamp(1, 200) as usize;
        let rows = sqlx::query_as::<_, (i64, String)>(
            r#"
            SELECT c.id, k.state
            FROM kb_okf_concept c
            INNER JOIN kb_okf_candidate k
              ON k.tenant_id = c.tenant_id
             AND k.organization_id = c.organization_id
             AND k.space_id = c.space_id
             AND k.concept_id = c.concept_id
             AND k.status = $2
            WHERE c.tenant_id = $1
              AND c.organization_id = $3
              AND c.status = $2
              AND k.state IN ('candidate_ready', 'needs_review')
              AND ($4 IS NULL OR c.space_id = $4)
              AND (
                $5 IS NULL
                OR (k.created_at, c.id) < (
                  SELECT k2.created_at, c2.id
                  FROM kb_okf_candidate k2
                  INNER JOIN kb_okf_concept c2
                    ON c2.tenant_id = k2.tenant_id
                   AND c2.organization_id = k2.organization_id
                   AND c2.space_id = k2.space_id
                   AND c2.concept_id = k2.concept_id
                   AND c2.status = $2
                  WHERE k2.tenant_id = $1
                    AND k2.organization_id = $3
                    AND k2.status = $2
                    AND c2.id = $5
                  LIMIT 1
                )
              )
            ORDER BY k.created_at DESC, c.id DESC
            LIMIT $6
            "#,
        )
        .bind(tenant_id)
        .bind(OKF_CANDIDATE_ACTIVE_STATUS)
        .bind(organization_id)
        .bind(space_id)
        .bind(cursor)
        .bind((page_size + 1) as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(sqlx_error)?;

        let has_more = rows.len() > page_size;
        let items = rows
            .into_iter()
            .take(page_size)
            .map(|(concept_row_id, state)| {
                Ok(KnowledgeOkfCandidateListItem {
                    concept_row_id: from_i64("concept_row_id", concept_row_id)?,
                    publish_state: publish_state_from_str(&state)?,
                })
            })
            .collect::<Result<Vec<_>, KnowledgeOkfCandidateStoreError>>()?;
        let next_cursor = has_more
            .then(|| items.last().map(|item| item.concept_row_id.to_string()))
            .flatten();
        Ok((items, next_cursor, has_more))
    }
}

fn to_i64(field: &str, value: u64) -> Result<i64, KnowledgeOkfCandidateStoreError> {
    i64::try_from(value)
        .map_err(|_| KnowledgeOkfCandidateStoreError::Internal(format!("{field} is out of range")))
}

fn from_i64(field: &str, value: i64) -> Result<u64, KnowledgeOkfCandidateStoreError> {
    u64::try_from(value)
        .map_err(|_| KnowledgeOkfCandidateStoreError::Internal(format!("{field} is out of range")))
}

fn publish_state_from_str(
    value: &str,
) -> Result<OkfConceptPublishState, KnowledgeOkfCandidateStoreError> {
    match value {
        "draft" => Ok(OkfConceptPublishState::Draft),
        "candidate_ready" => Ok(OkfConceptPublishState::CandidateReady),
        "needs_review" => Ok(OkfConceptPublishState::NeedsReview),
        "published" => Ok(OkfConceptPublishState::Published),
        "stale" => Ok(OkfConceptPublishState::Stale),
        "rejected" => Ok(OkfConceptPublishState::Rejected),
        "failed" => Ok(OkfConceptPublishState::Failed),
        other => Err(KnowledgeOkfCandidateStoreError::Internal(format!(
            "unknown okf publish state: {other}"
        ))),
    }
}

fn sqlx_error(error: sqlx::Error) -> KnowledgeOkfCandidateStoreError {
    KnowledgeOkfCandidateStoreError::Internal(error.to_string())
}
