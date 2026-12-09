use serde::{Deserialize, Serialize};

use crate::models::{KnowledgeWechatPublishOutcome};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct KnowledgeWechatOperationResult {
    pub accepted: bool,

    pub status: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcomes: Option<Vec<KnowledgeWechatPublishOutcome>>,
}
