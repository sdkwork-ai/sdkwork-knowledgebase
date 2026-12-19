use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct UpdateKnowledgeSpaceProviderRequest {
    #[serde(rename = "implementationId")]
    pub implementation_id: String,

    #[serde(rename = "bindingId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding_id: Option<String>,

    #[serde(rename = "expectedBindingVersion")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_binding_version: Option<String>,
}
