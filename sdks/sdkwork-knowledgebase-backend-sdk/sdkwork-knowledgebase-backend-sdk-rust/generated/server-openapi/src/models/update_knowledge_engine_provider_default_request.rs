use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct UpdateKnowledgeEngineProviderDefaultRequest {
    #[serde(rename = "implementationId")]
    pub implementation_id: String,

    #[serde(rename = "credentialReferenceId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_reference_id: Option<String>,

    #[serde(rename = "clearCredentialReference")]
    pub clear_credential_reference: bool,

    #[serde(rename = "expectedVersion")]
    pub expected_version: String,
}
