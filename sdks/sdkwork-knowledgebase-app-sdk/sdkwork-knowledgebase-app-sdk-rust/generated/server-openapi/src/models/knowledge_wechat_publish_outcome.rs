use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct KnowledgeWechatPublishOutcome {
    #[serde(rename = "accountId")]
    pub account_id: String,

    pub accepted: bool,

    pub status: String,

    #[serde(rename = "publishId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publish_id: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
