use crate::rag::KnowledgeAgentKnowledgeMode;
use crate::serde_int64::{deserialize_u64_from_string_or_number, serialize_u64_as_string};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateKnowledgeSpaceRequest {
    pub name: String,
    pub description: Option<String>,
    pub owner_subject_type: Option<String>,
    pub owner_subject_id: Option<String>,
    /// When omitted, the tenant/organization default Provider decides the
    /// space's initial knowledge mode. `Some(OkfBundle)` explicitly requests
    /// OKF even when another Provider is configured as the default.
    #[serde(default)]
    pub knowledge_mode: Option<KnowledgeAgentKnowledgeMode>,
    /// Ownership/publishing scope of the new space. Defaults to `personal`
    /// when the caller does not declare one.
    #[serde(default)]
    pub scope: KnowledgeSpaceScope,
    /// Content category code used by automation and skills to select the
    /// matching knowledge base. The category must exist in `kb_space_category`.
    /// Defaults to `general` when omitted.
    #[serde(default)]
    pub category: Option<String>,
    /// Short knowledge-base avatar glyph (emoji / bounded icon token). Empty or
    /// omitted leaves the presentation default to the client.
    #[serde(default)]
    pub icon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateKnowledgeSpaceRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    /// Reclassifies the space. Widening visibility is an owner-only action:
    /// the service already requires the Owner role before applying updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<KnowledgeSpaceScope>,
    /// Reclassifies the space's content category code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Replaces the short knowledge-base avatar glyph; omitted keeps the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

fn default_space_category_code() -> String {
    crate::space_category::DEFAULT_SPACE_CATEGORY_CODE.to_string()
}

/// Ownership and publishing scope of a knowledge space. The scope decides
/// which population may discover and read the space; member grants carved
/// into the space ACL still decide write access.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnowledgeSpaceScope {
    /// Owned by one user; visible to the owner and explicitly granted members.
    #[default]
    Personal,
    /// Owned by a group/team subject; visible to that team's members.
    /// Group-managed (IM) spaces are team spaces.
    Team,
    /// Published for reading by every member of the tenant.
    Public,
    /// Organization-official space maintained by organization administrators;
    /// readable by the organization's members.
    Enterprise,
}

impl KnowledgeSpaceScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Team => "team",
            Self::Public => "public",
            Self::Enterprise => "enterprise",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "personal" => Some(Self::Personal),
            "team" => Some(Self::Team),
            "public" => Some(Self::Public),
            "enterprise" => Some(Self::Enterprise),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeSpace {
    #[serde(
        serialize_with = "serialize_u64_as_string",
        deserialize_with = "deserialize_u64_from_string_or_number"
    )]
    pub id: u64,
    pub uuid: String,
    /// Server-side ownership metadata used for object-level authorization and
    /// creator presentation. The creating actor is recorded when the space is
    /// created; `0` marks a space created before ownership was recorded (or by
    /// a server-side path without an authenticated actor). The wire value is a
    /// decimal string per the int64 wire rule and is never accepted from the
    /// request body.
    #[serde(
        default,
        serialize_with = "serialize_u64_as_string",
        deserialize_with = "deserialize_u64_from_string_or_number"
    )]
    pub created_by: u64,
    pub name: String,
    pub description: Option<String>,
    /// Short avatar glyph chosen by the creator; `None` renders the client
    /// presentation default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub drive_space_id: Option<String>,
    pub status: KnowledgeSpaceStatus,
    pub okf_bundle_initialized: bool,
    pub knowledge_mode: KnowledgeAgentKnowledgeMode,
    /// Ownership/publishing scope (see [`KnowledgeSpaceScope`]). Older
    /// payloads without the field decode as `personal`.
    #[serde(default)]
    pub scope: KnowledgeSpaceScope,
    /// Content category code maintained in `kb_space_category`. Older payloads
    /// without the field decode as `general`.
    #[serde(default = "default_space_category_code")]
    pub category: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnowledgeSpaceStatus {
    /// Internal-only state used while a managed space is being initialized. Generic app routes
    /// must not list or retrieve it.
    Provisioning,
    Active,
    Archived,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeSpaceList {
    pub items: Vec<KnowledgeSpace>,
}
