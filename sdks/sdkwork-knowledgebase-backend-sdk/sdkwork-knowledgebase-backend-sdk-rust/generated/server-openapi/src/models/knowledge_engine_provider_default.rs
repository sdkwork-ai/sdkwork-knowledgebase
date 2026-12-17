use serde::{Deserialize, Serialize};

/// Tenant/organization-scoped default knowledge Provider preference.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct KnowledgeEngineProviderDefault {
    #[serde(rename = "implementationId")]
    pub implementation_id: String,

    /// Knowledge execution mode. okf_bundle uses native OKF bundle knowledge, rag uses native RAG retrieval, and external delegates to an external knowledge engine integration.
    #[serde(rename = "knowledgeMode")]
    pub knowledge_mode: String,

    #[serde(rename = "credentialReferenceId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_reference_id: Option<String>,

    /// False when this is the built-in OKF fallback rather than a persisted default.
    pub configured: bool,

    #[serde(rename = "updatedBy")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_by: Option<String>,

    #[serde(rename = "updatedAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,

    pub version: String,
}
