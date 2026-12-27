use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct KnowledgeSpaceCategoryRecord {
    pub id: String,

    pub uuid: String,

    /// Stable category code referenced by kb_space.category.
    pub code: String,

    pub name: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(rename = "sortOrder")]
    pub sort_order: i64,

    /// True for platform-managed default categories, which may be renamed/reordered but not deleted.
    #[serde(rename = "isSystem")]
    pub is_system: bool,
}
