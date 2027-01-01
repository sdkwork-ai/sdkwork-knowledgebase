//! Tencent Cloud LLM Knowledge Engine (LKEAP) connector configuration.

use sdkwork_knowledgebase_provider_runtime::env_flag;
use sdkwork_utils_rust::is_blank;
use zeroize::Zeroizing;

pub const TENCENTCLOUD_BASE_URL_ENV: &str = "SDKWORK_KNOWLEDGEBASE_TENCENTCLOUD_BASE_URL";
pub const TENCENTCLOUD_ALLOW_PRIVATE_NETWORK_ENV: &str =
    "SDKWORK_KNOWLEDGEBASE_TENCENTCLOUD_ALLOW_PRIVATE_NETWORK";
pub const TENCENTCLOUD_REGION_ENV: &str = "SDKWORK_KNOWLEDGEBASE_TENCENTCLOUD_REGION";
pub const TENCENTCLOUD_KNOWLEDGE_BASE_ID_ENV: &str =
    "SDKWORK_KNOWLEDGEBASE_TENCENTCLOUD_KNOWLEDGE_BASE_ID";
pub const TENCENTCLOUD_DEFAULT_BASE_URL: &str =
    sdkwork_open_tencentcloud::knowledge::LKEAP_BASE_URL;
pub const TENCENTCLOUD_DEFAULT_REGION: &str =
    sdkwork_open_tencentcloud::knowledge::LKEAP_DEFAULT_REGION;
#[allow(dead_code)]
pub const TENCENTCLOUD_SERVICE: &str = sdkwork_open_tencentcloud::knowledge::LKEAP_SERVICE;
#[allow(dead_code)]
pub const TENCENTCLOUD_API_VERSION: &str =
    sdkwork_open_tencentcloud::knowledge::LKEAP_API_VERSION;

#[derive(Clone, PartialEq, Eq)]
pub struct TencentcloudConnectorConfig {
    pub base_url: String,
    pub region: String,
    pub secret_id: Zeroizing<String>,
    pub secret_key: Zeroizing<String>,
    pub default_knowledge_base_id: Option<String>,
    pub allow_private_network: bool,
}

impl TencentcloudConnectorConfig {
    pub fn from_env() -> Option<Self> {
        let base_url = std::env::var(TENCENTCLOUD_BASE_URL_ENV)
            .ok()
            .map(|value| value.trim_end_matches('/').to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| TENCENTCLOUD_DEFAULT_BASE_URL.to_string());
        let region = std::env::var(TENCENTCLOUD_REGION_ENV)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| TENCENTCLOUD_DEFAULT_REGION.to_string());
        let default_knowledge_base_id = std::env::var(TENCENTCLOUD_KNOWLEDGE_BASE_ID_ENV)
            .ok()
            .filter(|value| !is_blank(Some(value.as_str())));
        Some(Self {
            base_url,
            region,
            secret_id: Zeroizing::new(String::new()),
            secret_key: Zeroizing::new(String::new()),
            default_knowledge_base_id,
            allow_private_network: env_flag(TENCENTCLOUD_ALLOW_PRIVATE_NETWORK_ENV),
        })
    }
}
