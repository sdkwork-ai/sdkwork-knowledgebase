//! Alibaba Cloud Model Studio Knowledge (Bailian) connector configuration.

use sdkwork_knowledgebase_provider_runtime::env_flag;
use sdkwork_utils_rust::is_blank;
use zeroize::Zeroizing;

pub const ALIYUN_BASE_URL_ENV: &str = "SDKWORK_KNOWLEDGEBASE_ALIYUN_BASE_URL";
pub const ALIYUN_ALLOW_PRIVATE_NETWORK_ENV: &str =
    "SDKWORK_KNOWLEDGEBASE_ALIYUN_ALLOW_PRIVATE_NETWORK";
pub const ALIYUN_INDEX_ID_ENV: &str = "SDKWORK_KNOWLEDGEBASE_ALIYUN_INDEX_ID";

#[derive(Clone, PartialEq, Eq)]
pub struct AliyunConnectorConfig {
    pub base_url: String,
    pub api_key: Zeroizing<String>,
    pub default_index_id: Option<String>,
    pub allow_private_network: bool,
}

impl AliyunConnectorConfig {
    pub fn from_env() -> Option<Self> {
        let base_url = std::env::var(ALIYUN_BASE_URL_ENV)
            .ok()
            .map(|value| value.trim_end_matches('/').to_string())
            .filter(|value| !value.is_empty())?;
        let default_index_id = std::env::var(ALIYUN_INDEX_ID_ENV)
            .ok()
            .filter(|value| !is_blank(Some(value.as_str())));
        Some(Self {
            base_url,
            api_key: Zeroizing::new(String::new()),
            default_index_id,
            allow_private_network: env_flag(ALIYUN_ALLOW_PRIVATE_NETWORK_ENV),
        })
    }
}
