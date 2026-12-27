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
    /// Content category used by automation and skills to select the matching
    /// knowledge base. Defaults to `general` for older clients.
    #[serde(default)]
    pub category: KnowledgeSpaceCategory,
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
    /// Reclassifies the space's content category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<KnowledgeSpaceCategory>,
}

/// Content category of a knowledge space. Automation and skills use it to
/// select the matching knowledge base without requiring a concrete space id.
///
/// The taxonomy aligns knowledgebase genre categories with schema.org
/// `CreativeWork` subtypes (NewsArticle, BlogPosting, Report, ScholarlyArticle,
/// TechArticle, HowTo, FAQPage, Book, Script, etc.) and common enterprise
/// knowledge-management content types (policy, procedure/guide, note, FAQ).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnowledgeSpaceCategory {
    /// Unclassified knowledge base (legacy default).
    #[default]
    General,
    /// News and current-affairs reporting.
    News,
    /// Articles, features, and essays.
    Article,
    /// Blog posts and personal/community commentary.
    Blog,
    /// Research, business, technical, or case-study reports.
    Report,
    /// Academic papers, theses, and scholarly output.
    Academic,
    /// Marketing, advertising, and commercial copy.
    Copywriting,
    /// Product, technical, and reference documentation.
    Documentation,
    /// How-to guides, tutorials, playbooks, and procedures.
    Guide,
    /// Frequently asked questions and reusable Q&A.
    Faq,
    /// Policies, standards, regulations, and compliance rules.
    Policy,
    /// Notes, memos, and meeting minutes.
    Note,
    /// Novels and long-form fiction.
    Novel,
    /// Books, ebooks, and long-form manuscripts.
    Book,
    /// Screenplays, scripts, and dramatic dialogue.
    Script,
    /// Poetry and verse.
    Poetry,
}

impl KnowledgeSpaceCategory {
    pub const ALL: [Self; 16] = [
        Self::General,
        Self::News,
        Self::Article,
        Self::Blog,
        Self::Report,
        Self::Academic,
        Self::Copywriting,
        Self::Documentation,
        Self::Guide,
        Self::Faq,
        Self::Policy,
        Self::Note,
        Self::Novel,
        Self::Book,
        Self::Script,
        Self::Poetry,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::General => "general",
            Self::News => "news",
            Self::Article => "article",
            Self::Blog => "blog",
            Self::Report => "report",
            Self::Academic => "academic",
            Self::Copywriting => "copywriting",
            Self::Documentation => "documentation",
            Self::Guide => "guide",
            Self::Faq => "faq",
            Self::Policy => "policy",
            Self::Note => "note",
            Self::Novel => "novel",
            Self::Book => "book",
            Self::Script => "script",
            Self::Poetry => "poetry",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|category| category.as_str() == value)
    }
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
    /// Server-side ownership metadata used for object-level authorization.
    ///
    /// The creating actor is recorded when the space is created and is never
    /// serialized on the wire, so the public response shape and generated SDK
    /// models are unchanged. A space always remains reachable by its creator,
    /// even when the separate Drive ACL projection for it is missing or stale;
    /// `0` marks a space created before ownership was recorded (or by a
    /// server-side path without an authenticated actor), which only keeps the
    /// Drive ACL decision.
    #[serde(default, skip_serializing)]
    pub created_by: u64,
    pub name: String,
    pub description: Option<String>,
    pub drive_space_id: Option<String>,
    pub status: KnowledgeSpaceStatus,
    pub okf_bundle_initialized: bool,
    pub knowledge_mode: KnowledgeAgentKnowledgeMode,
    /// Ownership/publishing scope (see [`KnowledgeSpaceScope`]). Older
    /// payloads without the field decode as `personal`.
    #[serde(default)]
    pub scope: KnowledgeSpaceScope,
    /// Content category (see [`KnowledgeSpaceCategory`]). Older payloads
    /// without the field decode as `general`.
    #[serde(default)]
    pub category: KnowledgeSpaceCategory,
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
