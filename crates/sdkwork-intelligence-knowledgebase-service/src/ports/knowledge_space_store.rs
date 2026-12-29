use async_trait::async_trait;
use sdkwork_knowledgebase_contract::rag::KnowledgeAgentKnowledgeMode;
use sdkwork_knowledgebase_contract::space::{KnowledgeSpace, KnowledgeSpaceScope};
use thiserror::Error;

#[async_trait]
pub trait KnowledgeSpaceStore: Send + Sync {
    async fn create_space(
        &self,
        record: CreateKnowledgeSpaceRecord,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError>;

    /// Creates a space in an explicit organization lane; `None` keeps the
    /// store-bound deployment lane. The lane is server-resolved from the
    /// caller's verified credential, never from client input.
    async fn create_space_in_organization(
        &self,
        record: CreateKnowledgeSpaceRecord,
        _organization_id: Option<u64>,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        self.create_space(record).await
    }

    async fn get_space(&self, space_id: u64) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError>;

    /// Lane-scoped variant of [`get_space`](Self::get_space); `None` keeps
    /// the store-bound deployment lane.
    async fn get_space_in_organization(
        &self,
        space_id: u64,
        _organization_id: Option<u64>,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        self.get_space(space_id).await
    }

    /// Returns a group-managed active space only after the caller has performed group snapshot
    /// authorization. This must not be used by generic knowledge-space routes.
    async fn get_group_managed_space(
        &self,
        space_id: u64,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        Err(KnowledgeSpaceStoreError::Internal(format!(
            "group-managed space access is unsupported for space {space_id}"
        )))
    }

    /// Returns a group-managed provisioning space for trusted provisioning orchestration only.
    async fn get_group_provisioning_space(
        &self,
        space_id: u64,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        Err(KnowledgeSpaceStoreError::Internal(format!(
            "group-managed provisioning access is unsupported for space {space_id}"
        )))
    }

    async fn mark_drive_space_bound(
        &self,
        space_id: u64,
        record: BindKnowledgeDriveSpaceRecord,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError>;

    /// Lane-scoped variant of
    /// [`mark_drive_space_bound`](Self::mark_drive_space_bound).
    async fn mark_drive_space_bound_in_organization(
        &self,
        space_id: u64,
        record: BindKnowledgeDriveSpaceRecord,
        _organization_id: Option<u64>,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        self.mark_drive_space_bound(space_id, record).await
    }

    async fn mark_okf_bundle_initialized(
        &self,
        space_id: u64,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError>;

    /// Lane-scoped variant of
    /// [`mark_okf_bundle_initialized`](Self::mark_okf_bundle_initialized).
    async fn mark_okf_bundle_initialized_in_organization(
        &self,
        space_id: u64,
        _organization_id: Option<u64>,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        self.mark_okf_bundle_initialized(space_id).await
    }

    /// Makes a successfully initialized group-managed space visible to its specialized access
    /// path. Generic routes still exclude group-managed spaces.
    async fn activate_group_managed_space(
        &self,
        space_id: u64,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        Err(KnowledgeSpaceStoreError::Internal(format!(
            "group-managed activation is unsupported for space {space_id}"
        )))
    }

    /// Idempotently archives a group-managed space for the durable group archive saga. An
    /// already archived space is a successful convergence result; content is retained.
    async fn archive_group_managed_space(
        &self,
        space_id: u64,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        Err(KnowledgeSpaceStoreError::Internal(format!(
            "group-managed archive is unsupported for space {space_id}"
        )))
    }

    async fn update_space(
        &self,
        space_id: u64,
        record: UpdateKnowledgeSpaceRecord,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError>;

    /// Lane-scoped variant of [`update_space`](Self::update_space);
    /// `None` keeps the store-bound deployment lane.
    async fn update_space_in_organization(
        &self,
        space_id: u64,
        record: UpdateKnowledgeSpaceRecord,
        _organization_id: Option<u64>,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        self.update_space(space_id, record).await
    }

    /// Updates only Knowledgebase-owned description metadata for an active group-managed space.
    /// The caller must first establish the current IM owner snapshot and projected Drive owner
    /// grant. Generic space updates intentionally remain unavailable for group-managed spaces.
    async fn update_group_managed_space_description(
        &self,
        space_id: u64,
        _description: String,
    ) -> Result<KnowledgeSpace, KnowledgeSpaceStoreError> {
        Err(KnowledgeSpaceStoreError::Internal(format!(
            "group-managed description update is unsupported for space {space_id}"
        )))
    }

    async fn mark_space_deleted(&self, space_id: u64) -> Result<(), KnowledgeSpaceStoreError>;

    /// Lane-scoped variant of [`mark_space_deleted`](Self::mark_space_deleted).
    async fn mark_space_deleted_in_organization(
        &self,
        space_id: u64,
        _organization_id: Option<u64>,
    ) -> Result<(), KnowledgeSpaceStoreError> {
        self.mark_space_deleted(space_id).await
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateKnowledgeSpaceRecord {
    pub name: String,
    pub description: Option<String>,
    pub okf_bundle_initialized: bool,
    pub knowledge_mode: KnowledgeAgentKnowledgeMode,
    /// Authenticated actor that created the space, or `0` when the creating path
    /// has no authenticated actor (for example a trusted provisioning reservation).
    /// Persisted so the creator keeps object-level access without depending on the
    /// separately projected Drive ACL.
    pub created_by: u64,
    /// Ownership/publishing scope of the new space.
    pub scope: KnowledgeSpaceScope,
    /// Content category code of the new space.
    pub category: String,
    /// Optional short avatar glyph persisted with the space.
    pub icon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateKnowledgeSpaceRecord {
    pub name: Option<String>,
    pub description: Option<String>,
    pub knowledge_mode: Option<KnowledgeAgentKnowledgeMode>,
    pub scope: Option<KnowledgeSpaceScope>,
    pub category: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindKnowledgeDriveSpaceRecord {
    pub drive_space_id: String,
    pub actor_id: u64,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum KnowledgeSpaceStoreError {
    #[error("knowledge space store conflict: {0}")]
    Conflict(String),
    #[error("knowledge space was not found: {0}")]
    NotFound(String),
    #[error("knowledge space store internal error: {0}")]
    Internal(String),
}
