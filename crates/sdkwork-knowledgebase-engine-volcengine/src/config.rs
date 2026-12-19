//! Volcengine VikingDB Knowledge Engine connector configuration.

use sdkwork_knowledgebase_provider_runtime::env_flag;
use sdkwork_utils_rust::is_blank;
use zeroize::Zeroizing;

pub const VOLCENGINE_BASE_URL_ENV: &str = "SDKWORK_KNOWLEDGEBASE_VOLCENGINE_BASE_URL";
pub const VOLCENGINE_ALLOW_PRIVATE_NETWORK_ENV: &str =
    "SDKWORK_KNOWLEDGEBASE_VOLCENGINE_ALLOW_PRIVATE_NETWORK";
pub const VOLCENGINE_KNOWLEDGE_BASE_ID_ENV: &str =
    "SDKWORK_KNOWLEDGEBASE_VOLCENGINE_KNOWLEDGE_BASE_ID";
pub const VOLCENGINE_PROJECT_ENV: &str = "SDKWORK_KNOWLEDGEBASE_VOLCENGINE_PROJECT";

#[derive(Clone, PartialEq, Eq)]
pub struct VolcengineConnectorConfig {
    pub base_url: String,
    pub api_key: Zeroizing<String>,
    pub project: String,
    pub default_knowledge_base_id: Option<String>,
    pub allow_private_network: bool,
}

impl VolcengineConnectorConfig {
    pub fn from_env() -> Option<Self> {
        let base_url = std::env::var(VOLCENGINE_BASE_URL_ENV)
            .ok()
            .map(|value| value.trim_end_matches('/').to_string())
            .filter(|value| !value.is_empty())?;
        let project = std::env::var(VOLCENGINE_PROJECT_ENV)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "default".to_string());
        let default_knowledge_base_id = std::env::var(VOLCENGINE_KNOWLEDGE_BASE_ID_ENV)
            .ok()
            .filter(|value| !is_blank(Some(value.as_str())));
        Some(Self {
            base_url,
            api_key: Zeroizing::new(String::new()),
            project,
            default_knowledge_base_id,
            allow_private_network: env_flag(VOLCENGINE_ALLOW_PRIVATE_NETWORK_ENV),
        })
    }
}
