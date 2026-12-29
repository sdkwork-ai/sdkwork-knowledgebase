use async_trait::async_trait;
use sdkwork_database_config::DatabaseEngine;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_space_category_store::{
    CreateKnowledgeSpaceCategoryRecord, KnowledgeSpaceCategoryStore,
    KnowledgeSpaceCategoryStoreError, UpdateKnowledgeSpaceCategoryRecord,
};
use sdkwork_knowledgebase_contract::space_category::{
    KnowledgeSpaceCategory, DEFAULT_KNOWLEDGE_SPACE_CATEGORIES,
};
use sqlx::{any::AnyRow, Any, AnyConnection, AnyPool, Row};
use std::sync::Arc;
use uuid::Uuid;

use crate::db::sql_timestamp::{utc_sql_timestamp_text, SqlTimestampDialect};
use crate::id::{default_knowledge_id_generator, next_i64_id, KnowledgeIdGenerator};

#[derive(Debug, Clone)]
pub struct PostgresKnowledgeSpaceCategoryStore {
    pool: AnyPool,
    tenant_id: u64,
    organization_id: u64,
    id_generator: Arc<dyn KnowledgeIdGenerator>,
    timestamp_dialect: SqlTimestampDialect,
}

impl PostgresKnowledgeSpaceCategoryStore {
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

    fn effective_organization_id(&self, organization_id: Option<u64>) -> u64 {
        organization_id.unwrap_or(self.organization_id)
    }

    async fn begin_organization_transaction(
        &self,
        organization_id: u64,
    ) -> Result<sqlx::Transaction<'_, Any>, KnowledgeSpaceCategoryStoreError> {
        let mut transaction = self.pool.begin().await.map_err(category_sqlx_error)?;
        if organization_id != self.organization_id {
            sqlx::query("SELECT set_config($1, $2, true)")
                .bind(crate::db::POSTGRES_ORGANIZATION_SESSION_KEY)
                .bind(organization_id.to_string())
                .execute(&mut *transaction)
                .await
                .map_err(category_sqlx_error)?;
        }
        Ok(transaction)
    }

    async fn ensure_defaults_on(
        &self,
        connection: &mut AnyConnection,
        tenant_id: i64,
        organization_id: i64,
        created_by: i64,
    ) -> Result<(), KnowledgeSpaceCategoryStoreError> {
        let existing_codes: Vec<String> = sqlx::query_scalar(
            r#"
            SELECT code FROM kb_space_category
            WHERE tenant_id = $1 AND organization_id = $2 AND is_system = 1
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(category_sqlx_error)?;
        let existing_codes: std::collections::HashSet<String> =
            existing_codes.into_iter().collect();
        let missing: Vec<(&str, &str, i32)> = DEFAULT_KNOWLEDGE_SPACE_CATEGORIES
            .into_iter()
            .filter(|(code, _, _)| !existing_codes.contains(*code))
            .collect();
        if missing.is_empty() {
            return Ok(());
        }

        let now = utc_sql_timestamp_text().map_err(KnowledgeSpaceCategoryStoreError::Internal)?;
        let created_at_expr = self.timestamp_dialect.sql_timestamp_expr("$9");
        let updated_at_expr = self.timestamp_dialect.sql_timestamp_expr("$10");
        let query = format!(
            r#"
            INSERT INTO kb_space_category (
                id, uuid, tenant_id, organization_id, code, name, description,
                sort_order, is_system, created_by, created_at, updated_at, version
            )
            VALUES ($1, $2, $3, $4, $5, $6, NULL, $7, 1, $8, {created_at_expr}, {updated_at_expr}, 0)
            ON CONFLICT (tenant_id, organization_id, code) DO NOTHING
            "#
        );
        for (code, name, sort_order) in missing {
            let id = next_i64_id(&self.id_generator).map_err(category_id_error)?;
            sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
                .bind(id)
                .bind(Uuid::new_v4().to_string())
                .bind(tenant_id)
                .bind(organization_id)
                .bind(code)
                .bind(name)
                .bind(sort_order)
                .bind(created_by)
                .bind(&now)
                .bind(&now)
                .execute(&mut *connection)
                .await
                .map_err(category_sqlx_error)?;
        }
        Ok(())
    }

    async fn list_page_on(
        &self,
        connection: &mut AnyConnection,
        tenant_id: i64,
        organization_id: i64,
        cursor: Option<i64>,
        fetch_limit: i64,
    ) -> Result<Vec<AnyRow>, KnowledgeSpaceCategoryStoreError> {
        if let Some(after_id) = cursor {
            sqlx::query(
                r#"
                SELECT id, uuid, code, name, description, sort_order, is_system, created_by
                FROM kb_space_category
                WHERE tenant_id = $1 AND organization_id = $2 AND id < $3
                ORDER BY id DESC
                LIMIT $4
                "#,
            )
            .bind(tenant_id)
            .bind(organization_id)
            .bind(after_id)
            .bind(fetch_limit)
            .fetch_all(&mut *connection)
            .await
            .map_err(category_sqlx_error)
        } else {
            sqlx::query(
                r#"
                SELECT id, uuid, code, name, description, sort_order, is_system, created_by
                FROM kb_space_category
                WHERE tenant_id = $1 AND organization_id = $2
                ORDER BY id DESC
                LIMIT $3
                "#,
            )
            .bind(tenant_id)
            .bind(organization_id)
            .bind(fetch_limit)
            .fetch_all(&mut *connection)
            .await
            .map_err(category_sqlx_error)
        }
    }

    async fn fetch_category_on(
        &self,
        connection: &mut AnyConnection,
        tenant_id: i64,
        organization_id: i64,
        category_id: i64,
        public_id: u64,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
        let row = sqlx::query(
            r#"
            SELECT id, uuid, code, name, description, sort_order, is_system, created_by
            FROM kb_space_category
            WHERE tenant_id = $1 AND organization_id = $2 AND id = $3
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(category_id)
        .fetch_optional(&mut *connection)
        .await
        .map_err(category_sqlx_error)?
        .ok_or_else(|| KnowledgeSpaceCategoryStoreError::NotFound(public_id.to_string()))?;
        category_from_row(&row)
    }

    async fn fetch_category_by_code_on(
        &self,
        connection: &mut AnyConnection,
        tenant_id: i64,
        organization_id: i64,
        code: &str,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
        let row = sqlx::query(
            r#"
            SELECT id, uuid, code, name, description, sort_order, is_system, created_by
            FROM kb_space_category
            WHERE tenant_id = $1 AND organization_id = $2 AND code = $3
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(code)
        .fetch_optional(&mut *connection)
        .await
        .map_err(category_sqlx_error)?
        .ok_or_else(|| KnowledgeSpaceCategoryStoreError::NotFound(code.to_string()))?;
        category_from_row(&row)
    }

    async fn insert_category_on(
        &self,
        connection: &mut AnyConnection,
        tenant_id: i64,
        organization_id: i64,
        record: CreateKnowledgeSpaceCategoryRecord,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
        let existing: Option<i64> = sqlx::query_scalar(
            r#"
            SELECT id FROM kb_space_category
            WHERE tenant_id = $1 AND organization_id = $2 AND code = $3
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&record.code)
        .fetch_optional(&mut *connection)
        .await
        .map_err(category_sqlx_error)?;
        if existing.is_some() {
            return Err(KnowledgeSpaceCategoryStoreError::Conflict(format!(
                "category code '{}' already exists",
                record.code
            )));
        }

        let id = next_i64_id(&self.id_generator).map_err(category_id_error)?;
        let now = utc_sql_timestamp_text().map_err(KnowledgeSpaceCategoryStoreError::Internal)?;
        let created_at_expr = self.timestamp_dialect.sql_timestamp_expr("$11");
        let updated_at_expr = self.timestamp_dialect.sql_timestamp_expr("$12");
        let query = format!(
            r#"
            INSERT INTO kb_space_category (
                id, uuid, tenant_id, organization_id, code, name, description,
                sort_order, is_system, created_by, created_at, updated_at, version
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, {created_at_expr}, {updated_at_expr}, 0)
            RETURNING id, uuid, code, name, description, sort_order, is_system, created_by
            "#
        );
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(id)
            .bind(Uuid::new_v4().to_string())
            .bind(tenant_id)
            .bind(organization_id)
            .bind(record.code)
            .bind(record.name)
            .bind(record.description)
            .bind(record.sort_order)
            .bind(bool_code(record.is_system))
            .bind(space_to_i64("created_by", record.created_by)?)
            .bind(&now)
            .bind(&now)
            .fetch_one(&mut *connection)
            .await
            .map_err(category_sqlx_error)?;
        category_from_row(&row)
    }

    async fn update_category_on(
        &self,
        connection: &mut AnyConnection,
        tenant_id: i64,
        organization_id: i64,
        category_id: i64,
        public_id: u64,
        record: UpdateKnowledgeSpaceCategoryRecord,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
        let now = utc_sql_timestamp_text().map_err(KnowledgeSpaceCategoryStoreError::Internal)?;
        let updated_at_expr = self.timestamp_dialect.sql_timestamp_expr("$4");
        let query = format!(
            r#"
            UPDATE kb_space_category
            SET name = $1, description = $2, sort_order = $3,
                updated_at = {updated_at_expr}, version = version + 1
            WHERE tenant_id = $5 AND organization_id = $6 AND id = $7
            RETURNING id, uuid, code, name, description, sort_order, is_system, created_by
            "#
        );
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(record.name)
            .bind(record.description)
            .bind(record.sort_order)
            .bind(&now)
            .bind(tenant_id)
            .bind(organization_id)
            .bind(category_id)
            .fetch_optional(&mut *connection)
            .await
            .map_err(category_sqlx_error)?
            .ok_or_else(|| KnowledgeSpaceCategoryStoreError::NotFound(public_id.to_string()))?;
        category_from_row(&row)
    }

    async fn delete_category_on(
        &self,
        connection: &mut AnyConnection,
        tenant_id: i64,
        organization_id: i64,
        category_id: i64,
        public_id: u64,
    ) -> Result<(), KnowledgeSpaceCategoryStoreError> {
        let category = self
            .fetch_category_on(
                connection,
                tenant_id,
                organization_id,
                category_id,
                public_id,
            )
            .await?;
        if category.is_system {
            return Err(KnowledgeSpaceCategoryStoreError::Conflict(
                "system knowledge space categories cannot be deleted".to_string(),
            ));
        }
        let referenced: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*) FROM kb_space
            WHERE tenant_id = $1 AND organization_id = $2 AND category = $3
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&category.code)
        .fetch_one(&mut *connection)
        .await
        .map_err(category_sqlx_error)?;
        if referenced > 0 {
            return Err(KnowledgeSpaceCategoryStoreError::Conflict(format!(
                "category '{}' is still referenced by {referenced} knowledge space(s)",
                category.code
            )));
        }
        sqlx::query(
            r#"
            DELETE FROM kb_space_category
            WHERE tenant_id = $1 AND organization_id = $2 AND id = $3
            "#,
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(category_id)
        .execute(&mut *connection)
        .await
        .map_err(category_sqlx_error)?;
        Ok(())
    }
}

#[async_trait]
impl KnowledgeSpaceCategoryStore for PostgresKnowledgeSpaceCategoryStore {
    async fn ensure_default_categories(
        &self,
        organization_id: Option<u64>,
        created_by: u64,
    ) -> Result<(), KnowledgeSpaceCategoryStoreError> {
        let effective = self.effective_organization_id(organization_id);
        let tenant_id = space_to_i64("tenant_id", self.tenant_id)?;
        let organization_id = space_to_i64("organization_id", effective)?;
        let created_by = space_to_i64("created_by", created_by)?;
        let mut transaction = self.begin_organization_transaction(effective).await?;
        let result = self
            .ensure_defaults_on(&mut transaction, tenant_id, organization_id, created_by)
            .await;
        match result {
            Ok(()) => transaction.commit().await.map_err(category_sqlx_error),
            Err(error) => {
                let _ = transaction.rollback().await;
                Err(error)
            }
        }
    }

    async fn list_categories_page(
        &self,
        organization_id: Option<u64>,
        cursor: Option<u64>,
        page_size: u32,
    ) -> Result<(Vec<KnowledgeSpaceCategory>, Option<String>, bool), KnowledgeSpaceCategoryStoreError>
    {
        let effective = self.effective_organization_id(organization_id);
        let tenant_id = space_to_i64("tenant_id", self.tenant_id)?;
        let organization_id = space_to_i64("organization_id", effective)?;
        let page_size = i64::from(page_size.clamp(1, 200));
        let fetch_limit = page_size + 1;
        let cursor_id = cursor
            .map(|value| space_to_i64("cursor", value))
            .transpose()?;
        let mut transaction = self.begin_organization_transaction(effective).await?;
        let rows = self
            .list_page_on(
                &mut transaction,
                tenant_id,
                organization_id,
                cursor_id,
                fetch_limit,
            )
            .await;
        let rows = match rows {
            Ok(rows) => {
                transaction.commit().await.map_err(category_sqlx_error)?;
                rows
            }
            Err(error) => {
                let _ = transaction.rollback().await;
                return Err(error);
            }
        };
        let has_more = rows.len() > page_size as usize;
        let mut items = Vec::new();
        for row in rows.iter().take(page_size as usize) {
            items.push(category_from_row(row)?);
        }
        let next_cursor = if has_more {
            items.last().map(|category| category.id.to_string())
        } else {
            None
        };
        Ok((items, next_cursor, has_more))
    }

    async fn get_category(
        &self,
        organization_id: Option<u64>,
        category_id: u64,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
        let effective = self.effective_organization_id(organization_id);
        let tenant_id = space_to_i64("tenant_id", self.tenant_id)?;
        let organization_id = space_to_i64("organization_id", effective)?;
        let category_id_i64 = space_to_i64("category_id", category_id)?;
        let mut transaction = self.begin_organization_transaction(effective).await?;
        let category = self
            .fetch_category_on(
                &mut transaction,
                tenant_id,
                organization_id,
                category_id_i64,
                category_id,
            )
            .await;
        match category {
            Ok(category) => {
                transaction.commit().await.map_err(category_sqlx_error)?;
                Ok(category)
            }
            Err(error) => {
                let _ = transaction.rollback().await;
                Err(error)
            }
        }
    }

    async fn get_category_by_code(
        &self,
        organization_id: Option<u64>,
        code: &str,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
        let effective = self.effective_organization_id(organization_id);
        let tenant_id = space_to_i64("tenant_id", self.tenant_id)?;
        let organization_id = space_to_i64("organization_id", effective)?;
        let mut transaction = self.begin_organization_transaction(effective).await?;
        let category = self
            .fetch_category_by_code_on(&mut transaction, tenant_id, organization_id, code)
            .await;
        match category {
            Ok(category) => {
                transaction.commit().await.map_err(category_sqlx_error)?;
                Ok(category)
            }
            Err(error) => {
                let _ = transaction.rollback().await;
                Err(error)
            }
        }
    }

    async fn create_category(
        &self,
        organization_id: Option<u64>,
        record: CreateKnowledgeSpaceCategoryRecord,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
        let effective = self.effective_organization_id(organization_id);
        let tenant_id = space_to_i64("tenant_id", self.tenant_id)?;
        let organization_id = space_to_i64("organization_id", effective)?;
        let mut transaction = self.begin_organization_transaction(effective).await?;
        let category = self
            .insert_category_on(&mut transaction, tenant_id, organization_id, record)
            .await;
        match category {
            Ok(category) => {
                transaction.commit().await.map_err(category_sqlx_error)?;
                Ok(category)
            }
            Err(error) => {
                let _ = transaction.rollback().await;
                Err(error)
            }
        }
    }

    async fn update_category(
        &self,
        organization_id: Option<u64>,
        category_id: u64,
        record: UpdateKnowledgeSpaceCategoryRecord,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
        let effective = self.effective_organization_id(organization_id);
        let tenant_id = space_to_i64("tenant_id", self.tenant_id)?;
        let organization_id = space_to_i64("organization_id", effective)?;
        let category_id_i64 = space_to_i64("category_id", category_id)?;
        let mut transaction = self.begin_organization_transaction(effective).await?;
        let category = self
            .update_category_on(
                &mut transaction,
                tenant_id,
                organization_id,
                category_id_i64,
                category_id,
                record,
            )
            .await;
        match category {
            Ok(category) => {
                transaction.commit().await.map_err(category_sqlx_error)?;
                Ok(category)
            }
            Err(error) => {
                let _ = transaction.rollback().await;
                Err(error)
            }
        }
    }

    async fn delete_category(
        &self,
        organization_id: Option<u64>,
        category_id: u64,
    ) -> Result<(), KnowledgeSpaceCategoryStoreError> {
        let effective = self.effective_organization_id(organization_id);
        let tenant_id = space_to_i64("tenant_id", self.tenant_id)?;
        let organization_id = space_to_i64("organization_id", effective)?;
        let category_id_i64 = space_to_i64("category_id", category_id)?;
        let mut transaction = self.begin_organization_transaction(effective).await?;
        let result = self
            .delete_category_on(
                &mut transaction,
                tenant_id,
                organization_id,
                category_id_i64,
                category_id,
            )
            .await;
        match result {
            Ok(()) => transaction.commit().await.map_err(category_sqlx_error),
            Err(error) => {
                let _ = transaction.rollback().await;
                Err(error)
            }
        }
    }
}

fn category_from_row(
    row: &AnyRow,
) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
    let is_system: i64 = row.try_get("is_system").map_err(category_sqlx_error)?;
    Ok(KnowledgeSpaceCategory {
        id: space_from_i64("id", row.try_get("id").map_err(category_sqlx_error)?)?,
        uuid: row.try_get("uuid").map_err(category_sqlx_error)?,
        code: row.try_get("code").map_err(category_sqlx_error)?,
        name: row.try_get("name").map_err(category_sqlx_error)?,
        description: row.try_get("description").map_err(category_sqlx_error)?,
        sort_order: row.try_get("sort_order").map_err(category_sqlx_error)?,
        is_system: is_system != 0,
        created_by: space_from_i64(
            "created_by",
            row.try_get("created_by").map_err(category_sqlx_error)?,
        )?,
    })
}

fn bool_code(value: bool) -> i64 {
    if value {
        1
    } else {
        0
    }
}

fn space_to_i64(field: &str, value: u64) -> Result<i64, KnowledgeSpaceCategoryStoreError> {
    i64::try_from(value).map_err(|_| {
        KnowledgeSpaceCategoryStoreError::Internal(format!("value out of range for {field}"))
    })
}

fn space_from_i64(field: &str, value: i64) -> Result<u64, KnowledgeSpaceCategoryStoreError> {
    u64::try_from(value).map_err(|_| {
        KnowledgeSpaceCategoryStoreError::Internal(format!("negative value read for {field}"))
    })
}

fn category_id_error(
    error: crate::id::KnowledgeIdGeneratorError,
) -> KnowledgeSpaceCategoryStoreError {
    KnowledgeSpaceCategoryStoreError::Internal(error.to_string())
}

fn category_sqlx_error(error: sqlx::Error) -> KnowledgeSpaceCategoryStoreError {
    KnowledgeSpaceCategoryStoreError::Internal(error.to_string())
}
