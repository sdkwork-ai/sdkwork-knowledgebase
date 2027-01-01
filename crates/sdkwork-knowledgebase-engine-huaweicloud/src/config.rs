//! Huawei Cloud AppStage Knowledge Center connector configuration.

use sdkwork_knowledgebase_provider_runtime::env_flag;
use sdkwork_utils_rust::is_blank;
use zeroize::Zeroizing;

pub const HUAWEICLOUD_BASE_URL_ENV: &str = "SDKWORK_KNOWLEDGEBASE_HUAWEICLOUD_BASE_URL";
pub const HUAWEICLOUD_ALLOW_PRIVATE_NETWORK_ENV: &str =
    "SDKWORK_KNOWLEDGEBASE_HUAWEICLOUD_ALLOW_PRIVATE_NETWORK";
pub const HUAWEICLOUD_KNOWLEDGE_BASE_ID_ENV: &str =
    "SDKWORK_KNOWLEDGEBASE_HUAWEICLOUD_KNOWLEDGE_BASE_ID";
pub const HUAWEICLOUD_DEFAULT_BASE_URL: &str =
    sdkwork_open_huawei::knowledge::KNOWLEDGE_DEFAULT_BASE_URL;

#[derive(Clone, PartialEq, Eq)]
pub struct HuaweicloudConnectorConfig {
    pub base_url: String,
    pub api_key: Zeroizing<String>,
    pub default_knowledge_base_id: Option<String>,
    pub allow_private_network: bool,
}

impl HuaweicloudConnectorConfig {
    pub fn from_env() -> Option<Self> {
        let base_url = std::env::var(HUAWEICLOUD_BASE_URL_ENV)
            .ok()
            .map(|value| value.trim_end_matches('/').to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| HUAWEICLOUD_DEFAULT_BASE_URL.to_string());
        let default_knowledge_base_id = std::env::var(HUAWEICLOUD_KNOWLEDGE_BASE_ID_ENV)
            .ok()
            .filter(|value| !is_blank(Some(value.as_str())));
        Some(Self {
            base_url,
            api_key: Zeroizing::new(String::new()),
            default_knowledge_base_id,
            allow_private_network: env_flag(HUAWEICLOUD_ALLOW_PRIVATE_NETWORK_ENV),
        })
    }
}
