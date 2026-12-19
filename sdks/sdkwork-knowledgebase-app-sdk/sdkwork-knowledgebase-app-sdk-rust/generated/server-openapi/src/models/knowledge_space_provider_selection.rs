use serde::{Deserialize, Serialize};

use crate::models::{KnowledgeEngineProviderBinding};

/// Effective Provider selection for one knowledge space after a switch.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct KnowledgeSpaceProviderSelection {
    #[serde(rename = "spaceId")]
    pub space_id: String,

    /// Knowledge execution mode. okf_bundle uses native OKF bundle knowledge, rag uses native RAG retrieval, and external delegates to an external knowledge engine integration.
    #[serde(rename = "knowledgeMode")]
    pub knowledge_mode: String,

    #[serde(rename = "implementationId")]
    pub implementation_id: String,

    #[serde(rename = "displayName")]
    pub display_name: String,

    pub binding: KnowledgeEngineProviderBinding,

    pub capabilities: Vec<String>,
}
