use async_trait::async_trait;
use sdkwork_database_config::DatabaseEngine;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_context_binding_store::{
    KnowledgeContextBindingStore, KnowledgeContextBindingStoreError,
};
use sdkwork_knowledgebase_contract::context_binding::{
    CreateKnowledgeSpaceContextBindingRequest, KnowledgeAccessLevel, KnowledgeContextBindingStatus,
    KnowledgeContextType, KnowledgeSpaceContextBinding, KnowledgeSpaceContextBindingList,
    ListContextBoundSpacesRequest, ListKnowledgeSpaceContextBindingsRequest,
    UpdateKnowledgeSpaceContextBindingRequest,
};
use sdkwork_utils_rust::{DEFAULT_LIST_PAGE_SIZE, MAX_LIST_PAGE_SIZE};
use sqlx::{AnyPool, Row};
use std::sync::Arc;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

use crate::db::sql_timestamp::SqlTimestampDialect;
use crate::id::{default_knowledge_id_generator, next_i64_id, KnowledgeIdGenerator};

const ACTIVE_STATUS: i64 = 1;
const DELETED_STATUS: i64 = 0;
const INITIAL_VERSION: i64 = 0;
const RETIRED_CHAT_GROUP_CONTEXT_TYPE: &str = "chat_group";

#[derive(Debug, Clone)]
pub struct PostgresContextBindingStore {
    pool: AnyPool,
    organization_id: u64,
    id_generator: Arc<dyn KnowledgeIdGenerator>,
    timestamp_dialect: SqlTimestampDialect,
}

impl PostgresContextBindingStore {
    pub fn new(pool: AnyPool, organization_id: u64) -> Self {
        Self {
            pool,
            organization_id,
            id_generator: default_knowledge_id_generator(),
            timestamp_dialect: SqlTimestampDialect::default(),
        }
    }

    pub fn with_id_generator(
        pool: AnyPool,
        organization_id: u64,
        id_generator: Arc<dyn KnowledgeIdGenerator>,
    ) -> Self {
        Self {
            pool,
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
impl KnowledgeContextBindingStore for PostgresContextBindingStore {
    async fn create_binding(
        &self,
        tenant_id: u64,
        created_by: &str,
        request: CreateKnowledgeSpaceContextBindingRequest,
    ) -> Result<KnowledgeSpaceContextBinding, KnowledgeContextBindingStoreError> {
        if matches!(request.context_type, KnowledgeContextType::ChatGroup) {
            return Err(KnowledgeContextBindingStoreError::InvalidRequest(
                "chat_group bindings are managed exclusively through the group knowledge space service"
                    .to_string(),
            ));
        }
        let tenant_i64 = cb_to_i64("tenant_id", tenant_id)?;
        let organization_i64 = cb_to_i64("organization_id", self.organization_id)?;
        let space_i64 = cb_to_i64("space_id", request.space_id)?;
        let id = next_i64_id(&self.id_generator).map_err(cb_id_error)?;
        let now = cb_now()?;
        let context_type_str = request.context_type.as_str();
        let access_level_str = request
            .access_level
            .unwrap_or(KnowledgeAccessLevel::Reader)
            .as_str();

        let created_at_expr = self.timestamp_dialect.sql_timestamp_expr("$11");
        let updated_at_expr = self.timestamp_dialect.sql_timestamp_expr("$12");
        let query = format!(
            r#"
            INSERT INTO kb_space_context_binding (
                id, tenant_id, organization_id, space_id, context_type, context_id,
                context_name, access_level, status, created_by,
                created_at, updated_at, version
            )
            SELECT $1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
                   {created_at_expr}, {updated_at_expr}, $13
            FROM kb_space
            WHERE tenant_id = $2 AND organization_id = $3 AND id = $4 AND status = $14
            RETURNING id, tenant_id, space_id, context_type, context_id,
                      context_name, access_level, status, created_by,
                      created_at, updated_at
            "#,
        );
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(id)
            .bind(tenant_i64)
            .bind(organization_i64)
            .bind(space_i64)
            .bind(context_type_str)
            .bind(&request.context_id)
            .bind(&request.context_name)
            .bind(access_level_str)
            .bind(ACTIVE_STATUS)
            .bind(created_by)
            .bind(&now)
            .bind(&now)
            .bind(INITIAL_VERSION)
            .bind(ACTIVE_STATUS)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("UNIQUE") || msg.contains("unique") {
                    KnowledgeContextBindingStoreError::Conflict(format!(
                        "binding already exists for space {} context {}:{}",
                        request.space_id, context_type_str, request.context_id
                    ))
                } else {
                    KnowledgeContextBindingStoreError::Internal(msg)
                }
            })?
            .ok_or_else(|| {
                KnowledgeContextBindingStoreError::InvalidRequest(format!(
                    "space {} does not exist in the active organization scope",
                    request.space_id
                ))
            })?;

        cb_from_row(&row)
    }

    async fn get_binding(
        &self,
        tenant_id: u64,
        binding_id: u64,
    ) -> Result<KnowledgeSpaceContextBinding, KnowledgeContextBindingStoreError> {
        let tenant_i64 = cb_to_i64("tenant_id", tenant_id)?;
        let organization_i64 = cb_to_i64("organization_id", self.organization_id)?;
        let binding_i64 = cb_to_i64("binding_id", binding_id)?;

        let row = sqlx::query(
            r#"
            SELECT id, tenant_id, space_id, context_type, context_id,
                   context_name, access_level, status, created_by,
                   created_at, updated_at
            FROM kb_space_context_binding
            WHERE tenant_id = $1 AND organization_id = $2 AND id = $3 AND status = $4 AND context_type <> $5
            "#,
        )
        .bind(tenant_i64)
        .bind(organization_i64)
        .bind(binding_i64)
        .bind(ACTIVE_STATUS)
        .bind(RETIRED_CHAT_GROUP_CONTEXT_TYPE)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| KnowledgeContextBindingStoreError::Internal(e.to_string()))?;

        match row {
            Some(row) => cb_from_row(&row),
            None => Err(KnowledgeContextBindingStoreError::NotFound(binding_id)),
        }
    }

    async fn update_binding(
        &self,
        tenant_id: u64,
        binding_id: u64,
        request: UpdateKnowledgeSpaceContextBindingRequest,
    ) -> Result<KnowledgeSpaceContextBinding, KnowledgeContextBindingStoreError> {
        let tenant_i64 = cb_to_i64("tenant_id", tenant_id)?;
        let organization_i64 = cb_to_i64("organization_id", self.organization_id)?;
        let binding_i64 = cb_to_i64("binding_id", binding_id)?;
        let now = cb_now()?;

        let updated_at_expr = self.timestamp_dialect.sql_timestamp_expr("$3");
        let query = format!(
            r#"
            UPDATE kb_space_context_binding
            SET context_name = COALESCE($1, context_name),
                access_level = COALESCE($2, access_level),
                updated_at = {updated_at_expr},
                version = version + 1
            WHERE tenant_id = $4 AND organization_id = $5 AND id = $6 AND status = $7 AND context_type <> $8
            RETURNING id, tenant_id, space_id, context_type, context_id,
                      context_name, access_level, status, created_by,
                      created_at, updated_at
            "#,
        );
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(&request.context_name)
            .bind(request.access_level.map(|l| l.as_str()))
            .bind(&now)
            .bind(tenant_i64)
            .bind(organization_i64)
            .bind(binding_i64)
            .bind(ACTIVE_STATUS)
            .bind(RETIRED_CHAT_GROUP_CONTEXT_TYPE)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| KnowledgeContextBindingStoreError::Internal(e.to_string()))?;

        match row {
            Some(row) => cb_from_row(&row),
            None => Err(KnowledgeContextBindingStoreError::NotFound(binding_id)),
        }
    }

    async fn delete_binding(
        &self,
        tenant_id: u64,
        binding_id: u64,
    ) -> Result<(), KnowledgeContextBindingStoreError> {
        let tenant_i64 = cb_to_i64("tenant_id", tenant_id)?;
        let organization_i64 = cb_to_i64("organization_id", self.organization_id)?;
        let binding_i64 = cb_to_i64("binding_id", binding_id)?;
        let now = cb_now()?;

        let updated_at_expr = self.timestamp_dialect.sql_timestamp_expr("$2");
        let query = format!(
            r#"
            UPDATE kb_space_context_binding
            SET status = $1, updated_at = {updated_at_expr}, version = version + 1
            WHERE tenant_id = $3 AND organization_id = $4 AND id = $5 AND status = $6 AND context_type <> $7
            "#,
        );
        let result = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(DELETED_STATUS)
            .bind(&now)
            .bind(tenant_i64)
            .bind(organization_i64)
            .bind(binding_i64)
            .bind(ACTIVE_STATUS)
            .bind(RETIRED_CHAT_GROUP_CONTEXT_TYPE)
            .execute(&self.pool)
            .await
            .map_err(|e| KnowledgeContextBindingStoreError::Internal(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(KnowledgeContextBindingStoreError::NotFound(binding_id));
        }

        Ok(())
    }

    async fn list_space_bindings(
        &self,
        tenant_id: u64,
        request: ListKnowledgeSpaceContextBindingsRequest,
    ) -> Result<KnowledgeSpaceContextBindingList, KnowledgeContextBindingStoreError> {
        let tenant_i64 = cb_to_i64("tenant_id", tenant_id)?;
        let organization_i64 = cb_to_i64("organization_id", self.organization_id)?;
        let space_i64 = cb_to_i64("space_id", request.space_id)?;
        let page_size = request
            .page_size
            .unwrap_or(DEFAULT_LIST_PAGE_SIZE as u32)
            .clamp(1, MAX_LIST_PAGE_SIZE as u32) as i64;
        let fetch_limit = page_size + 1;
        let cursor_id = parse_binding_cursor_id(request.cursor.as_deref())?;

        let rows = if let Some(ref ctx_type) = request.context_type {
            let ctx_str = ctx_type.as_str();
            if let Some(after_id) = cursor_id {
                sqlx::query(
                    r#"
                    SELECT id, tenant_id, space_id, context_type, context_id,
                           context_name, access_level, status, created_by,
                           created_at, updated_at
                    FROM kb_space_context_binding
                    WHERE tenant_id = $1 AND organization_id = $2 AND space_id = $3 AND context_type = $4 AND status = $5
                      AND context_type <> $6 AND id > $7
                    ORDER BY id ASC
                    LIMIT $8
                    "#,
                )
                .bind(tenant_i64)
                .bind(organization_i64)
                .bind(space_i64)
                .bind(ctx_str)
                .bind(ACTIVE_STATUS)
                .bind(RETIRED_CHAT_GROUP_CONTEXT_TYPE)
                .bind(after_id)
                .bind(fetch_limit)
                .fetch_all(&self.pool)
                .await
                .map_err(|e| KnowledgeContextBindingStoreError::Internal(e.to_string()))?
            } else {
                sqlx::query(
                    r#"
                    SELECT id, tenant_id, space_id, context_type, context_id,
                           context_name, access_level, status, created_by,
                           created_at, updated_at
                    FROM kb_space_context_binding
                    WHERE tenant_id = $1 AND organization_id = $2 AND space_id = $3 AND context_type = $4 AND status = $5
                      AND context_type <> $6
                    ORDER BY id ASC
                    LIMIT $7
                    "#,
                )
                .bind(tenant_i64)
                .bind(organization_i64)
                .bind(space_i64)
                .bind(ctx_str)
                .bind(ACTIVE_STATUS)
                .bind(RETIRED_CHAT_GROUP_CONTEXT_TYPE)
                .bind(fetch_limit)
                .fetch_all(&self.pool)
                .await
                .map_err(|e| KnowledgeContextBindingStoreError::Internal(e.to_string()))?
            }
        } else if let Some(after_id) = cursor_id {
            sqlx::query(
                r#"
                SELECT id, tenant_id, space_id, context_type, context_id,
                       context_name, access_level, status, created_by,
                       created_at, updated_at
                FROM kb_space_context_binding
                WHERE tenant_id = $1 AND organization_id = $2 AND space_id = $3 AND status = $4
                  AND context_type <> $5 AND id > $6
                ORDER BY id ASC
                LIMIT $7
                "#,
            )
            .bind(tenant_i64)
            .bind(organization_i64)
            .bind(space_i64)
            .bind(ACTIVE_STATUS)
            .bind(RETIRED_CHAT_GROUP_CONTEXT_TYPE)
            .bind(after_id)
            .bind(fetch_limit)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| KnowledgeContextBindingStoreError::Internal(e.to_string()))?
        } else {
            sqlx::query(
                r#"
                SELECT id, tenant_id, space_id, context_type, context_id,
                       context_name, access_level, status, created_by,
                       created_at, updated_at
                FROM kb_space_context_binding
                WHERE tenant_id = $1 AND organization_id = $2 AND space_id = $3 AND status = $4 AND context_type <> $5
                ORDER BY id ASC
                LIMIT $6
                "#,
            )
            .bind(tenant_i64)
            .bind(organization_i64)
            .bind(space_i64)
            .bind(ACTIVE_STATUS)
            .bind(RETIRED_CHAT_GROUP_CONTEXT_TYPE)
            .bind(fetch_limit)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| KnowledgeContextBindingStoreError::Internal(e.to_string()))?
        };

        let has_more = rows.len() > page_size as usize;
        let mut items = Vec::new();
        for row in rows.into_iter().take(page_size as usize) {
            items.push(cb_from_row(&row)?);
        }

        let next_cursor = if has_more {
            items.last().map(|binding| binding.id.to_string())
        } else {
            None
        };

        Ok(KnowledgeSpaceContextBindingList { items, next_cursor })
    }

    async fn list_context_bound_spaces(
        &self,
        tenant_id: u64,
        request: ListContextBoundSpacesRequest,
    ) -> Result<Vec<u64>, KnowledgeContextBindingStoreError> {
        let tenant_i64 = cb_to_i64("tenant_id", tenant_id)?;
        let organization_i64 = cb_to_i64("organization_id", self.organization_id)?;
        let ctx_str = request.context_type.as_str();
        let page_size = request.page_size.unwrap_or(50).min(200) as i64;

        let rows = sqlx::query(
            r#"
            SELECT space_id
            FROM kb_space_context_binding
            WHERE tenant_id = $1 AND organization_id = $2 AND context_type = $3 AND context_id = $4 AND status = $5
              AND context_type <> $6
            ORDER BY created_at
            LIMIT $7
            "#,
        )
        .bind(tenant_i64)
        .bind(organization_i64)
        .bind(ctx_str)
        .bind(&request.context_id)
        .bind(ACTIVE_STATUS)
        .bind(RETIRED_CHAT_GROUP_CONTEXT_TYPE)
        .bind(page_size)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| KnowledgeContextBindingStoreError::Internal(e.to_string()))?;

        let mut space_ids = Vec::new();
        for row in rows {
            let space_id_i64: i64 = row.get("space_id");
            let space_id = cb_from_i64("space_id", space_id_i64)?;
            space_ids.push(space_id);
        }

        Ok(space_ids)
    }
}

fn cb_from_row(
    row: &sqlx::any::AnyRow,
) -> Result<KnowledgeSpaceContextBinding, KnowledgeContextBindingStoreError> {
    let id: i64 = row.get("id");
    let tenant_id: i64 = row.get("tenant_id");
    let space_id: i64 = row.get("space_id");
    let context_type_str: String = row.get("context_type");
    let context_id: String = row.get("context_id");
    let context_name: Option<String> = row.get("context_name");
    let access_level_str: String = row.get("access_level");
    let status: i64 = row.get("status");
    let created_by: String = row.get("created_by");
    let created_at: String = row.get("created_at");
    let updated_at: String = row.get("updated_at");

    let context_type = context_type_str
        .parse::<KnowledgeContextType>()
        .map_err(|()| {
            KnowledgeContextBindingStoreError::Internal(format!(
                "unknown context_type: {context_type_str}"
            ))
        })?;

    let access_level = access_level_str
        .parse::<KnowledgeAccessLevel>()
        .map_err(|()| {
            KnowledgeContextBindingStoreError::Internal(format!(
                "unknown access_level: {access_level_str}"
            ))
        })?;

    let binding_status = if status == ACTIVE_STATUS {
        KnowledgeContextBindingStatus::Active
    } else {
        KnowledgeContextBindingStatus::Deleted
    };

    Ok(KnowledgeSpaceContextBinding {
        id: cb_from_i64("id", id)?,
        tenant_id: cb_from_i64("tenant_id", tenant_id)?,
        space_id: cb_from_i64("space_id", space_id)?,
        context_type,
        context_id,
        context_name,
        access_level,
        status: binding_status,
        created_by,
        created_at,
        updated_at,
    })
}

fn cb_now() -> Result<String, KnowledgeContextBindingStoreError> {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|e| KnowledgeContextBindingStoreError::Internal(e.to_string()))
}

fn cb_to_i64(field: &str, value: u64) -> Result<i64, KnowledgeContextBindingStoreError> {
    i64::try_from(value).map_err(|_| {
        KnowledgeContextBindingStoreError::InvalidRequest(format!("{field} is out of range"))
    })
}

fn cb_from_i64(field: &str, value: i64) -> Result<u64, KnowledgeContextBindingStoreError> {
    u64::try_from(value)
        .map_err(|_| KnowledgeContextBindingStoreError::Internal(format!("{field} is negative")))
}

fn cb_id_error(error: crate::KnowledgeIdGeneratorError) -> KnowledgeContextBindingStoreError {
    KnowledgeContextBindingStoreError::Internal(error.to_string())
}

fn parse_binding_cursor_id(
    cursor: Option<&str>,
) -> Result<Option<i64>, KnowledgeContextBindingStoreError> {
    let Some(cursor) = cursor.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    cursor.parse::<i64>().map(Some).map_err(|_| {
        KnowledgeContextBindingStoreError::InvalidRequest(
            "cursor must be a valid binding id".to_string(),
        )
    })
}
