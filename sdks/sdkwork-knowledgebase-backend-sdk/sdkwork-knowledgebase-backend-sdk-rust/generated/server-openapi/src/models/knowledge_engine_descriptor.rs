use serde::{Deserialize, Serialize};

/// Vendor-neutral descriptor of a registered knowledge engine implementation.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct KnowledgeEngineDescriptor {
    #[serde(rename = "implementationId")]
    pub implementation_id: String,

    /// Knowledge execution mode. okf_bundle uses native OKF bundle knowledge, rag uses native RAG retrieval, and external delegates to an external knowledge engine integration.
    #[serde(rename = "knowledgeMode")]
    pub knowledge_mode: String,

    #[serde(rename = "displayName")]
    pub display_name: String,

    #[serde(rename = "agentProviderId")]
    pub agent_provider_id: String,

    pub native: bool,

    pub capabilities: Vec<String>,
}
