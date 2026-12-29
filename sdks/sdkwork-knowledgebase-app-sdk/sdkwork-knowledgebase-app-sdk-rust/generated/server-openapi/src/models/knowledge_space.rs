use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct KnowledgeSpace {
    pub id: String,

    pub uuid: String,

    /// Creating actor id as a decimal string; "0" marks a row created without a recorded authenticated actor.
    #[serde(rename = "createdBy")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,

    pub name: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Short knowledge-base avatar/icon glyph chosen by the creator. Never a data URL or media path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,

    #[serde(rename = "driveSpaceId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive_space_id: Option<String>,

    pub status: String,

    #[serde(rename = "okfBundleInitialized")]
    pub okf_bundle_initialized: bool,

    /// Knowledge execution mode. okf_bundle uses native OKF bundle knowledge, rag uses native RAG retrieval, and external delegates to an external knowledge engine integration.
    #[serde(rename = "knowledgeMode")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knowledge_mode: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,

    /// Knowledge space category code maintained independently in kb_space_category. The built-in defaults are general, news, article, blog, report, academic, copywriting, documentation, guide, faq, policy, note, novel, book, script, and poetry; custom categories are supported through the space category CRUD API.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}
