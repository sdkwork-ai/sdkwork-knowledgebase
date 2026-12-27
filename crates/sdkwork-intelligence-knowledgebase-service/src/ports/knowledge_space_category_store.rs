use async_trait::async_trait;
use sdkwork_knowledgebase_contract::space_category::KnowledgeSpaceCategory;
use thiserror::Error;

#[async_trait]
pub trait KnowledgeSpaceCategoryStore: Send + Sync {
    /// Ensures the built-in system categories exist for the lane without
    /// overwriting user-maintained labels or custom rows.
    async fn ensure_default_categories(
        &self,
        organization_id: Option<u64>,
        created_by: u64,
    ) -> Result<(), KnowledgeSpaceCategoryStoreError>;

    async fn list_categories_page(
        &self,
        organization_id: Option<u64>,
        cursor: Option<u64>,
        page_size: u32,
    ) -> Result<(Vec<KnowledgeSpaceCategory>, Option<String>, bool), KnowledgeSpaceCategoryStoreError>;

    async fn get_category(
        &self,
        organization_id: Option<u64>,
        category_id: u64,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError>;

    async fn get_category_by_code(
        &self,
        organization_id: Option<u64>,
        code: &str,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError>;

    async fn create_category(
        &self,
        organization_id: Option<u64>,
        record: CreateKnowledgeSpaceCategoryRecord,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError>;

    async fn update_category(
        &self,
        organization_id: Option<u64>,
        category_id: u64,
        record: UpdateKnowledgeSpaceCategoryRecord,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError>;

    async fn delete_category(
        &self,
        organization_id: Option<u64>,
        category_id: u64,
    ) -> Result<(), KnowledgeSpaceCategoryStoreError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateKnowledgeSpaceCategoryRecord {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub sort_order: i32,
    pub is_system: bool,
    pub created_by: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateKnowledgeSpaceCategoryRecord {
    pub name: String,
    pub description: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum KnowledgeSpaceCategoryStoreError {
    #[error("knowledge space category conflict: {0}")]
    Conflict(String),
    #[error("knowledge space category was not found: {0}")]
    NotFound(String),
    #[error("knowledge space category store internal error: {0}")]
    Internal(String),
}
