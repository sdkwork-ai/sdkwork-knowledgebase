use sdkwork_knowledgebase_contract::space_category::{
    CreateKnowledgeSpaceCategoryRequest, KnowledgeSpaceCategory, UpdateKnowledgeSpaceCategoryRequest,
};
use thiserror::Error;

use crate::ports::knowledge_space_category_store::{
    CreateKnowledgeSpaceCategoryRecord, KnowledgeSpaceCategoryStore,
    KnowledgeSpaceCategoryStoreError, UpdateKnowledgeSpaceCategoryRecord,
};

const MAX_CATEGORY_CODE_LEN: usize = 64;
const MAX_CATEGORY_NAME_LEN: usize = 128;
const MAX_CATEGORY_DESCRIPTION_LEN: usize = 512;

pub struct KnowledgeSpaceCategoryService<'a> {
    store: &'a dyn KnowledgeSpaceCategoryStore,
    organization_id: Option<u64>,
    actor_id: u64,
}

impl<'a> KnowledgeSpaceCategoryService<'a> {
    pub fn new(store: &'a dyn KnowledgeSpaceCategoryStore) -> Self {
        Self {
            store,
            organization_id: None,
            actor_id: 0,
        }
    }

    pub fn with_organization_id(mut self, organization_id: u64) -> Self {
        self.organization_id = Some(organization_id);
        self
    }

    pub fn with_actor(mut self, actor_id: u64) -> Self {
        self.actor_id = actor_id;
        self
    }

    pub async fn ensure_defaults(&self) -> Result<(), KnowledgeSpaceCategoryServiceError> {
        self.store
            .ensure_default_categories(self.organization_id, self.actor_id)
            .await
            .map_err(KnowledgeSpaceCategoryServiceError::Store)
    }

    pub async fn list_categories(
        &self,
        cursor: Option<u64>,
        page_size: u32,
    ) -> Result<(Vec<KnowledgeSpaceCategory>, Option<String>, bool), KnowledgeSpaceCategoryServiceError>
    {
        self.ensure_defaults().await?;
        self.store
            .list_categories_page(self.organization_id, cursor, page_size)
            .await
            .map_err(KnowledgeSpaceCategoryServiceError::Store)
    }

    pub async fn retrieve_category(
        &self,
        category_id: u64,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryServiceError> {
        self.ensure_defaults().await?;
        self.store
            .get_category(self.organization_id, category_id)
            .await
            .map_err(KnowledgeSpaceCategoryServiceError::Store)
    }

    pub async fn create_category(
        &self,
        request: CreateKnowledgeSpaceCategoryRequest,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryServiceError> {
        let code = normalize_code(&request.code)?;
        let name = normalize_name(&request.name)?;
        let description = normalize_description(request.description)?;
        self.ensure_defaults().await?;
        self.store
            .create_category(
                self.organization_id,
                CreateKnowledgeSpaceCategoryRecord {
                    code,
                    name,
                    description,
                    sort_order: request.sort_order.unwrap_or(0),
                    is_system: false,
                    created_by: self.actor_id,
                },
            )
            .await
            .map_err(KnowledgeSpaceCategoryServiceError::Store)
    }

    pub async fn update_category(
        &self,
        category_id: u64,
        request: UpdateKnowledgeSpaceCategoryRequest,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryServiceError> {
        if request.name.is_none() && request.description.is_none() && request.sort_order.is_none() {
            return Err(KnowledgeSpaceCategoryServiceError::InvalidRequest(
                "at least one of name, description, or sort_order is required".to_string(),
            ));
        }
        self.ensure_defaults().await?;
        let current = self
            .store
            .get_category(self.organization_id, category_id)
            .await
            .map_err(KnowledgeSpaceCategoryServiceError::Store)?;
        let name = match request.name {
            Some(name) => normalize_name(&name)?,
            None => current.name,
        };
        let description = match request.description {
            Some(description) => normalize_description(Some(description))?,
            None => current.description,
        };
        let sort_order = request.sort_order.unwrap_or(current.sort_order);
        self.store
            .update_category(
                self.organization_id,
                category_id,
                UpdateKnowledgeSpaceCategoryRecord {
                    name,
                    description,
                    sort_order,
                },
            )
            .await
            .map_err(KnowledgeSpaceCategoryServiceError::Store)
    }

    pub async fn delete_category(
        &self,
        category_id: u64,
    ) -> Result<(), KnowledgeSpaceCategoryServiceError> {
        self.ensure_defaults().await?;
        self.store
            .delete_category(self.organization_id, category_id)
            .await
            .map_err(KnowledgeSpaceCategoryServiceError::Store)
    }

    /// Resolves a space category code inside the current lane, ensuring the
    /// default system catalog exists before lookup.
    pub async fn require_category_code(
        &self,
        code: &str,
    ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryServiceError> {
        let code = normalize_code(code)?;
        self.ensure_defaults().await?;
        self.store
            .get_category_by_code(self.organization_id, &code)
            .await
            .map_err(|error| match error {
                KnowledgeSpaceCategoryStoreError::NotFound(_) => {
                    KnowledgeSpaceCategoryServiceError::InvalidRequest(format!(
                        "knowledge space category '{code}' does not exist"
                    ))
                }
                other => KnowledgeSpaceCategoryServiceError::Store(other),
            })
    }
}

pub fn normalize_space_category_code(
    value: &str,
) -> Result<String, KnowledgeSpaceCategoryServiceError> {
    normalize_code(value)
}

fn normalize_code(value: &str) -> Result<String, KnowledgeSpaceCategoryServiceError> {
    let code = value.trim().to_ascii_lowercase();
    if code.is_empty() || code.len() > MAX_CATEGORY_CODE_LEN {
        return Err(KnowledgeSpaceCategoryServiceError::InvalidRequest(format!(
            "category code must be 1..={MAX_CATEGORY_CODE_LEN} characters"
        )));
    }
    let mut bytes = code.bytes();
    let Some(first) = bytes.next() else {
        return Err(KnowledgeSpaceCategoryServiceError::InvalidRequest(
            "category code is required".to_string(),
        ));
    };
    if !first.is_ascii_lowercase()
        || !bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-')
    {
        return Err(KnowledgeSpaceCategoryServiceError::InvalidRequest(
            "category code must start with a lowercase letter and contain only lowercase letters, digits, '_' or '-'".to_string(),
        ));
    }
    Ok(code)
}

fn normalize_name(value: &str) -> Result<String, KnowledgeSpaceCategoryServiceError> {
    let name = value.trim();
    if name.is_empty() || name.chars().count() > MAX_CATEGORY_NAME_LEN {
        return Err(KnowledgeSpaceCategoryServiceError::InvalidRequest(format!(
            "category name must be 1..={MAX_CATEGORY_NAME_LEN} characters"
        )));
    }
    Ok(name.to_string())
}

fn normalize_description(
    value: Option<String>,
) -> Result<Option<String>, KnowledgeSpaceCategoryServiceError> {
    match value {
        None => Ok(None),
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > MAX_CATEGORY_DESCRIPTION_LEN {
                return Err(KnowledgeSpaceCategoryServiceError::InvalidRequest(format!(
                    "category description must be at most {MAX_CATEGORY_DESCRIPTION_LEN} characters"
                )));
            }
            Ok(Some(trimmed.to_string()))
        }
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum KnowledgeSpaceCategoryServiceError {
    #[error("invalid knowledge space category request: {0}")]
    InvalidRequest(String),
    #[error(transparent)]
    Store(#[from] KnowledgeSpaceCategoryStoreError),
}
