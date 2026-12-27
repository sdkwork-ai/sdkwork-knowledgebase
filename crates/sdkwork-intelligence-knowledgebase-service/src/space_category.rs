use sdkwork_knowledgebase_contract::space_category::{
    CreateKnowledgeSpaceCategoryRequest, KnowledgeSpaceCategory,
    UpdateKnowledgeSpaceCategoryRequest,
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
    ) -> Result<
        (Vec<KnowledgeSpaceCategory>, Option<String>, bool),
        KnowledgeSpaceCategoryServiceError,
    > {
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
        || !bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-'
        })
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

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use sdkwork_knowledgebase_contract::space_category::{
        DEFAULT_KNOWLEDGE_SPACE_CATEGORIES, DEFAULT_SPACE_CATEGORY_CODE,
    };
    use std::sync::Mutex;

    #[derive(Default)]
    struct MemoryCategoryStore {
        categories: Mutex<Vec<KnowledgeSpaceCategory>>,
        ensured_calls: Mutex<usize>,
        next_id: Mutex<u64>,
    }

    impl MemoryCategoryStore {
        fn new() -> Self {
            Self {
                categories: Mutex::new(Vec::new()),
                ensured_calls: Mutex::new(0),
                next_id: Mutex::new(100),
            }
        }

        fn ensured_calls(&self) -> usize {
            *self.ensured_calls.lock().unwrap()
        }
    }

    #[async_trait]
    impl KnowledgeSpaceCategoryStore for MemoryCategoryStore {
        async fn ensure_default_categories(
            &self,
            _organization_id: Option<u64>,
            created_by: u64,
        ) -> Result<(), KnowledgeSpaceCategoryStoreError> {
            *self.ensured_calls.lock().unwrap() += 1;
            let mut categories = self.categories.lock().unwrap();
            if categories.is_empty() {
                for (index, (code, name, sort_order)) in
                    DEFAULT_KNOWLEDGE_SPACE_CATEGORIES.into_iter().enumerate()
                {
                    categories.push(KnowledgeSpaceCategory {
                        id: (index + 1) as u64,
                        uuid: format!("default-{code}"),
                        code: code.to_string(),
                        name: name.to_string(),
                        description: None,
                        sort_order,
                        is_system: true,
                        created_by,
                    });
                }
            }
            Ok(())
        }

        async fn list_categories_page(
            &self,
            _organization_id: Option<u64>,
            _cursor: Option<u64>,
            _page_size: u32,
        ) -> Result<
            (Vec<KnowledgeSpaceCategory>, Option<String>, bool),
            KnowledgeSpaceCategoryStoreError,
        > {
            Ok((self.categories.lock().unwrap().clone(), None, false))
        }

        async fn get_category(
            &self,
            _organization_id: Option<u64>,
            category_id: u64,
        ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
            self.categories
                .lock()
                .unwrap()
                .iter()
                .find(|category| category.id == category_id)
                .cloned()
                .ok_or_else(|| KnowledgeSpaceCategoryStoreError::NotFound(category_id.to_string()))
        }

        async fn get_category_by_code(
            &self,
            _organization_id: Option<u64>,
            code: &str,
        ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
            self.categories
                .lock()
                .unwrap()
                .iter()
                .find(|category| category.code == code)
                .cloned()
                .ok_or_else(|| KnowledgeSpaceCategoryStoreError::NotFound(code.to_string()))
        }

        async fn create_category(
            &self,
            _organization_id: Option<u64>,
            record: CreateKnowledgeSpaceCategoryRecord,
        ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
            let mut categories = self.categories.lock().unwrap();
            if categories
                .iter()
                .any(|category| category.code == record.code)
            {
                return Err(KnowledgeSpaceCategoryStoreError::Conflict(format!(
                    "category code '{}' already exists",
                    record.code
                )));
            }
            let mut next_id = self.next_id.lock().unwrap();
            let id = *next_id;
            *next_id += 1;
            let category = KnowledgeSpaceCategory {
                id,
                uuid: format!("category-{id}"),
                code: record.code,
                name: record.name,
                description: record.description,
                sort_order: record.sort_order,
                is_system: record.is_system,
                created_by: record.created_by,
            };
            categories.push(category.clone());
            Ok(category)
        }

        async fn update_category(
            &self,
            _organization_id: Option<u64>,
            category_id: u64,
            record: UpdateKnowledgeSpaceCategoryRecord,
        ) -> Result<KnowledgeSpaceCategory, KnowledgeSpaceCategoryStoreError> {
            let mut categories = self.categories.lock().unwrap();
            let category = categories
                .iter_mut()
                .find(|category| category.id == category_id)
                .ok_or_else(|| {
                    KnowledgeSpaceCategoryStoreError::NotFound(category_id.to_string())
                })?;
            category.name = record.name;
            category.description = record.description;
            category.sort_order = record.sort_order;
            Ok(category.clone())
        }

        async fn delete_category(
            &self,
            _organization_id: Option<u64>,
            category_id: u64,
        ) -> Result<(), KnowledgeSpaceCategoryStoreError> {
            let mut categories = self.categories.lock().unwrap();
            let index = categories
                .iter()
                .position(|category| category.id == category_id)
                .ok_or_else(|| {
                    KnowledgeSpaceCategoryStoreError::NotFound(category_id.to_string())
                })?;
            if categories[index].is_system {
                return Err(KnowledgeSpaceCategoryStoreError::Conflict(
                    "system knowledge space categories cannot be deleted".to_string(),
                ));
            }
            categories.remove(index);
            Ok(())
        }
    }

    #[test]
    fn category_code_normalization_accepts_custom_codes_and_rejects_invalid_shapes() {
        assert_eq!(normalize_space_category_code("  News  ").unwrap(), "news");
        assert_eq!(
            normalize_space_category_code("Custom-Briefing_2").unwrap(),
            "custom-briefing_2"
        );
        assert_eq!(
            normalize_space_category_code(DEFAULT_SPACE_CATEGORY_CODE).unwrap(),
            "general"
        );
        let long_code = "a".repeat(65);
        for invalid in [
            "",
            " ",
            "1news",
            "news space",
            "news/space",
            long_code.as_str(),
        ] {
            assert!(
                matches!(
                    normalize_space_category_code(invalid),
                    Err(KnowledgeSpaceCategoryServiceError::InvalidRequest(_))
                ),
                "expected invalid category code rejection for {invalid:?}"
            );
        }
    }

    #[tokio::test]
    async fn create_and_update_normalize_fields_and_preserve_unspecified_values() {
        let store = MemoryCategoryStore::new();
        let service = KnowledgeSpaceCategoryService::new(&store)
            .with_organization_id(7)
            .with_actor(42);

        let created = service
            .create_category(CreateKnowledgeSpaceCategoryRequest {
                code: "  Custom-Briefing  ".to_string(),
                name: "  Custom Briefing  ".to_string(),
                description: Some("  Team updates  ".to_string()),
                sort_order: Some(200),
            })
            .await
            .expect("create custom category");
        assert_eq!(created.code, "custom-briefing");
        assert_eq!(created.name, "Custom Briefing");
        assert_eq!(created.description.as_deref(), Some("Team updates"));
        assert_eq!(created.sort_order, 200);
        assert!(!created.is_system);
        assert_eq!(created.created_by, 42);
        assert_eq!(store.ensured_calls(), 1);

        let updated = service
            .update_category(
                created.id,
                UpdateKnowledgeSpaceCategoryRequest {
                    name: Some("Renamed".to_string()),
                    description: None,
                    sort_order: Some(5),
                },
            )
            .await
            .expect("partial update keeps current description");
        assert_eq!(updated.name, "Renamed");
        assert_eq!(updated.description.as_deref(), Some("Team updates"));
        assert_eq!(updated.sort_order, 5);

        let cleared = service
            .update_category(
                created.id,
                UpdateKnowledgeSpaceCategoryRequest {
                    name: None,
                    description: Some("   ".to_string()),
                    sort_order: None,
                },
            )
            .await
            .expect("blank description clears it");
        assert_eq!(cleared.name, "Renamed");
        assert_eq!(cleared.description, None);
        assert_eq!(cleared.sort_order, 5);

        let (listed, _, _) = service.list_categories(None, 50).await.unwrap();
        assert_eq!(
            listed.iter().filter(|category| category.is_system).count(),
            DEFAULT_KNOWLEDGE_SPACE_CATEGORIES.len()
        );
        assert!(listed
            .iter()
            .any(|category| category.code == "custom-briefing"));
        assert!(store.ensured_calls() >= 4);
    }

    #[tokio::test]
    async fn update_requires_at_least_one_field_and_delete_rejects_system_categories() {
        let store = MemoryCategoryStore::new();
        let service = KnowledgeSpaceCategoryService::new(&store).with_actor(42);
        let systems = service.list_categories(None, 50).await.unwrap().0;
        let general = systems
            .iter()
            .find(|category| category.code == DEFAULT_SPACE_CATEGORY_CODE)
            .expect("general default");

        let empty_update = service
            .update_category(
                general.id,
                UpdateKnowledgeSpaceCategoryRequest {
                    name: None,
                    description: None,
                    sort_order: None,
                },
            )
            .await;
        assert!(matches!(
            empty_update,
            Err(KnowledgeSpaceCategoryServiceError::InvalidRequest(_))
        ));

        let delete_system = service.delete_category(general.id).await;
        assert!(matches!(
            delete_system,
            Err(KnowledgeSpaceCategoryServiceError::Store(
                KnowledgeSpaceCategoryStoreError::Conflict(_)
            ))
        ));

        let custom = service
            .create_category(CreateKnowledgeSpaceCategoryRequest {
                code: "briefing".to_string(),
                name: "Briefing".to_string(),
                description: None,
                sort_order: None,
            })
            .await
            .unwrap();
        service.delete_category(custom.id).await.unwrap();
        let missing = service.delete_category(custom.id).await;
        assert!(matches!(
            missing,
            Err(KnowledgeSpaceCategoryServiceError::Store(
                KnowledgeSpaceCategoryStoreError::NotFound(_)
            ))
        ));
    }

    #[tokio::test]
    async fn require_category_code_maps_missing_code_to_invalid_request() {
        let store = MemoryCategoryStore::new();
        let service = KnowledgeSpaceCategoryService::new(&store);
        let general = service.require_category_code(" GENERAL ").await.unwrap();
        assert_eq!(general.code, DEFAULT_SPACE_CATEGORY_CODE);

        let missing = service.require_category_code("missing").await;
        assert!(matches!(
            missing,
            Err(KnowledgeSpaceCategoryServiceError::InvalidRequest(message))
                if message.contains("missing")
        ));
    }
}
