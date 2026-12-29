use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CreateKnowledgeSpaceRequest {
    pub name: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Knowledge execution mode. okf_bundle uses native OKF bundle knowledge, rag uses native RAG retrieval, and external delegates to an external knowledge engine integration.
    #[serde(rename = "knowledgeMode")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knowledge_mode: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,

    /// Knowledge space category code maintained independently in kb_space_category. The built-in defaults are general, news, article, blog, report, academic, copywriting, documentation, guide, faq, policy, note, novel, book, script, and poetry; custom categories are supported through the space category CRUD API.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,

    /// Optional short knowledge-base avatar/icon glyph (emoji or icon token).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}
