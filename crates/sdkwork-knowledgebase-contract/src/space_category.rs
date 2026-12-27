use crate::serde_int64::{deserialize_u64_from_string_or_number, serialize_u64_as_string};
use serde::{Deserialize, Serialize};

/// Default category code used when a knowledge space does not declare one.
pub const DEFAULT_SPACE_CATEGORY_CODE: &str = "general";

/// Seed taxonomy inserted for every tenant/organization lane when the category
/// catalog is initialized. Names are stable API defaults; clients may localize
/// display labels by code.
pub const DEFAULT_KNOWLEDGE_SPACE_CATEGORIES: [(&str, &str, i32); 16] = [
    ("general", "General", 0),
    ("news", "News", 10),
    ("article", "Article", 20),
    ("blog", "Blog Post", 30),
    ("report", "Report", 40),
    ("academic", "Academic", 50),
    ("copywriting", "Marketing Copy", 60),
    ("documentation", "Documentation", 70),
    ("guide", "Guide", 80),
    ("faq", "FAQ", 90),
    ("policy", "Policy", 100),
    ("note", "Note", 110),
    ("novel", "Novel", 120),
    ("book", "Book", 130),
    ("script", "Script", 140),
    ("poetry", "Poetry", 150),
];

/// Independently maintained knowledge-space content category.
///
/// Categories live in `kb_space_category` and can be created, renamed,
/// reordered, and deleted through the space-category CRUD API. Knowledge spaces
/// store the stable `code` value in `kb_space.category`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeSpaceCategory {
    #[serde(
        serialize_with = "serialize_u64_as_string",
        deserialize_with = "deserialize_u64_from_string_or_number"
    )]
    pub id: u64,
    pub uuid: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub sort_order: i32,
    pub is_system: bool,
    #[serde(default, skip_serializing)]
    pub created_by: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateKnowledgeSpaceCategoryRequest {
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateKnowledgeSpaceCategoryRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub sort_order: Option<i32>,
}
