use async_trait::async_trait;
use sdkwork_knowledgebase_contract::provider_binding::{
    CreateKnowledgeEngineProviderBindingRequest,
    CreateKnowledgeEngineProviderCredentialReferenceRequest,
    CreateKnowledgeEngineProviderMigrationOperationRequest, KnowledgeEngineProviderBinding,
    KnowledgeEngineProviderBindingState, KnowledgeEngineProviderCatalog,
    KnowledgeEngineProviderCredentialReference, KnowledgeEngineProviderCredentialRotationState,
    KnowledgeEngineProviderDefault, KnowledgeEngineProviderMigrationOperation,
    KnowledgeEngineProviderMigrationState, RevokeKnowledgeEngineProviderCredentialReferenceRequest,
    RotateKnowledgeEngineProviderCredentialReferenceRequest,
    UpdateKnowledgeEngineProviderBindingRequest, UpdateKnowledgeEngineProviderDefaultRequest,
};
use sdkwork_knowledgebase_contract::{
    AnonymizeKnowledgeAuditSubjectRequest, AnonymizeKnowledgeAuditSubjectResult,
    CreateKnowledgeAuditLegalHoldRequest, CreateKnowledgeSourceRequest,
    CreateKnowledgeSpaceRequest, ExportKnowledgeAuditEventsRequest,
    GroupKnowledgebaseLaunchCapability, IngestionJob, KnowledgeAuditEventExport,
    KnowledgeAuditLegalHoldItem, KnowledgeBrowserListData, KnowledgeBrowserView,
    KnowledgeDocumentContent, KnowledgeIndex, KnowledgeIndexList, KnowledgeIndexRequest,
    KnowledgeOkfBundleFile, KnowledgeOkfBundleFileList, KnowledgeOkfProfileRequest,
    KnowledgeProviderHealth, KnowledgeRetrievalProfile, KnowledgeRetrievalProfileRequest,
    KnowledgeRetrievalTrace, KnowledgeRetrievalTraceList, KnowledgeSource, KnowledgeSpace,
    KnowledgeSpaceMember, KnowledgeSpaceScope, KnowledgeTenantStatus, OkfBundleExportRequest,
    OkfBundleImportRequest, OkfBundleImportResult, OkfCandidateResult, OkfCandidateResultList,
    OkfCandidateReviewRequest, OkfCompileJobRequest, OkfConceptPublishRequest, OkfConceptSummary,
    OkfIndexDocument, OkfIndexRebuildRequest, OkfLogEntry, OkfQualityRun, OkfQualityRunRequest,
};
use sdkwork_utils_rust::{SdkWorkCommandData, SdkWorkPageData};
use std::sync::Arc;

use crate::error::{BackendApiError, BackendApiResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeBackendRequestContext {
    pub tenant_id: u64,
    pub operator_id: Option<u64>,
    pub organization_id: Option<u64>,
    pub permission_scope: Vec<String>,
    pub trace_id: String,
}

#[async_trait]
pub trait KnowledgeBackendApi: Send + Sync + 'static {
    /// Returns a request-scoped API bound to the verified organization lane.
    ///
    /// Implementations backed by organization-scoped stores use this to bind
    /// reads and writes to the server-resolved `TENANT` (`0`) or
    /// `ORGANIZATION` lane instead of the deployment-owned runtime
    /// organization. The default keeps simple/in-memory test doubles unchanged.
    fn scoped_for_organization(
        &self,
        _organization_id: u64,
    ) -> BackendApiResult<Option<Arc<dyn KnowledgeBackendApi>>> {
        Ok(None)
    }

    async fn retrieve_group_launch_capability(
        &self,
    ) -> BackendApiResult<GroupKnowledgebaseLaunchCapability> {
        Err(BackendApiError::unsupported_operation("group.launch.list"))
    }

    async fn list_sources_page(
        &self,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeSource>> {
        // Default implementations MUST NOT wrap unbounded legacy lists into a
        // cursor-shaped page (PAGINATION_SPEC §2.1/§2.2 forbids facade in-process
        // pagination). Implementers override this method with a store-level keyset query.
        Err(BackendApiError::unsupported_operation("sources.list"))
    }

    async fn create_source(
        &self,
        _request: CreateKnowledgeSourceRequest,
    ) -> BackendApiResult<KnowledgeSource> {
        Err(BackendApiError::unsupported_operation("sources.create"))
    }

    async fn create_okf_compile_job(
        &self,
        _request: OkfCompileJobRequest,
    ) -> BackendApiResult<IngestionJob> {
        Err(BackendApiError::unsupported_operation(
            "okf.compileJobs.create",
        ))
    }

    async fn list_okf_candidates(
        &self,
        _space_id: u64,
    ) -> BackendApiResult<OkfCandidateResultList> {
        Err(BackendApiError::unsupported_operation(
            "okf.candidates.list",
        ))
    }

    async fn list_okf_candidates_page(
        &self,
        _space_id: u64,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<OkfCandidateResult>> {
        // Default implementations MUST NOT wrap unbounded legacy lists into a
        // cursor-shaped page (PAGINATION_SPEC §2.1/§2.2 forbids facade in-process
        // pagination). Implementers override this method with a store-level keyset query.
        Err(BackendApiError::unsupported_operation(
            "okf.candidates.list",
        ))
    }

    async fn approve_okf_candidate(
        &self,
        _candidate_id: u64,
        _request: OkfCandidateReviewRequest,
    ) -> BackendApiResult<OkfCandidateResult> {
        Err(BackendApiError::unsupported_operation(
            "okf.candidates.approve",
        ))
    }

    async fn reject_okf_candidate(
        &self,
        _candidate_id: u64,
        _request: OkfCandidateReviewRequest,
    ) -> BackendApiResult<OkfCandidateResult> {
        Err(BackendApiError::unsupported_operation(
            "okf.candidates.reject",
        ))
    }

    async fn publish_okf_concept(
        &self,
        _concept_id: u64,
        _request: OkfConceptPublishRequest,
    ) -> BackendApiResult<OkfConceptSummary> {
        Err(BackendApiError::unsupported_operation(
            "okf.concepts.publish",
        ))
    }

    async fn create_okf_profile(
        &self,
        _request: KnowledgeOkfProfileRequest,
    ) -> BackendApiResult<KnowledgeOkfBundleFile> {
        Err(BackendApiError::unsupported_operation("okf.profile.create"))
    }

    async fn update_okf_profile(
        &self,
        _profile_id: u64,
        _request: KnowledgeOkfProfileRequest,
    ) -> BackendApiResult<KnowledgeOkfBundleFile> {
        Err(BackendApiError::unsupported_operation("okf.profile.update"))
    }

    async fn rebuild_okf_index(
        &self,
        _request: OkfIndexRebuildRequest,
    ) -> BackendApiResult<OkfIndexDocument> {
        Err(BackendApiError::unsupported_operation(
            "okf.bundle.index.rebuild",
        ))
    }

    async fn create_okf_log_entry(&self, _request: OkfLogEntry) -> BackendApiResult<OkfLogEntry> {
        Err(BackendApiError::unsupported_operation(
            "okf.log.entries.create",
        ))
    }

    async fn create_okf_export(
        &self,
        _request: OkfBundleExportRequest,
    ) -> BackendApiResult<KnowledgeOkfBundleFile> {
        Err(BackendApiError::unsupported_operation(
            "okf.bundle.export.create",
        ))
    }

    async fn create_okf_import(
        &self,
        _request: OkfBundleImportRequest,
    ) -> BackendApiResult<OkfBundleImportResult> {
        Err(BackendApiError::unsupported_operation(
            "okf.bundle.import.create",
        ))
    }

    async fn retrieve_okf_export(
        &self,
        _export_id: u64,
    ) -> BackendApiResult<KnowledgeOkfBundleFile> {
        Err(BackendApiError::unsupported_operation(
            "okf.bundle.export.retrieve",
        ))
    }

    async fn list_okf_bundle_files(&self) -> BackendApiResult<KnowledgeOkfBundleFileList> {
        Err(BackendApiError::unsupported_operation(
            "okf.bundle.files.list",
        ))
    }

    async fn list_okf_bundle_files_page(
        &self,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeOkfBundleFile>> {
        // Default implementations MUST NOT wrap unbounded legacy lists into a
        // cursor-shaped page (PAGINATION_SPEC §2.1/§2.2 forbids facade in-process
        // pagination). Implementers override this method with a store-level keyset query.
        Err(BackendApiError::unsupported_operation(
            "okf.bundle.files.list",
        ))
    }

    async fn create_okf_lint_run(
        &self,
        _request: OkfQualityRunRequest,
    ) -> BackendApiResult<OkfQualityRun> {
        Err(BackendApiError::unsupported_operation(
            "okf.lintRuns.create",
        ))
    }

    async fn create_okf_eval_run(
        &self,
        _request: OkfQualityRunRequest,
    ) -> BackendApiResult<OkfQualityRun> {
        Err(BackendApiError::unsupported_operation(
            "okf.evalRuns.create",
        ))
    }

    async fn list_indexes(&self) -> BackendApiResult<KnowledgeIndexList> {
        Err(BackendApiError::unsupported_operation("indexes.list"))
    }

    async fn list_indexes_page(
        &self,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeIndex>> {
        // Default implementations MUST NOT wrap unbounded legacy lists into a
        // cursor-shaped page (PAGINATION_SPEC §2.1/§2.2 forbids facade in-process
        // pagination). Implementers override this method with a store-level keyset query.
        Err(BackendApiError::unsupported_operation("indexes.list"))
    }

    async fn create_index(
        &self,
        _request: KnowledgeIndexRequest,
    ) -> BackendApiResult<KnowledgeIndex> {
        Err(BackendApiError::unsupported_operation("indexes.create"))
    }

    async fn retrieve_index(&self, _index_id: u64) -> BackendApiResult<KnowledgeIndex> {
        Err(BackendApiError::unsupported_operation("indexes.retrieve"))
    }

    async fn rebuild_index(
        &self,
        _index_id: u64,
        _request: OkfIndexRebuildRequest,
    ) -> BackendApiResult<OkfIndexDocument> {
        Err(BackendApiError::unsupported_operation("indexes.rebuild"))
    }

    async fn create_retrieval_profile(
        &self,
        _request: KnowledgeRetrievalProfileRequest,
    ) -> BackendApiResult<KnowledgeRetrievalProfile> {
        Err(BackendApiError::unsupported_operation(
            "retrievalProfiles.create",
        ))
    }

    async fn retrieve_retrieval_profile(
        &self,
        _profile_id: u64,
    ) -> BackendApiResult<KnowledgeRetrievalProfile> {
        Err(BackendApiError::unsupported_operation(
            "retrievalProfiles.retrieve",
        ))
    }

    async fn update_retrieval_profile(
        &self,
        _profile_id: u64,
        _request: KnowledgeRetrievalProfileRequest,
    ) -> BackendApiResult<KnowledgeRetrievalProfile> {
        Err(BackendApiError::unsupported_operation(
            "retrievalProfiles.update",
        ))
    }

    async fn list_retrieval_traces(&self) -> BackendApiResult<KnowledgeRetrievalTraceList> {
        Err(BackendApiError::unsupported_operation(
            "retrievalTraces.list",
        ))
    }

    async fn list_retrieval_traces_page(
        &self,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeRetrievalTrace>> {
        // Default implementations MUST NOT wrap unbounded legacy lists into a
        // cursor-shaped page (PAGINATION_SPEC §2.1/§2.2 forbids facade in-process
        // pagination). Implementers override this method with a store-level keyset query.
        Err(BackendApiError::unsupported_operation(
            "retrievalTraces.list",
        ))
    }

    async fn retrieve_retrieval_trace(
        &self,
        _trace_id: u64,
    ) -> BackendApiResult<KnowledgeRetrievalTrace> {
        Err(BackendApiError::unsupported_operation(
            "retrievalTraces.retrieve",
        ))
    }

    async fn retrieve_provider_health(
        &self,
        _context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeProviderHealth> {
        Err(BackendApiError::unsupported_operation(
            "providerHealth.list",
        ))
    }

    async fn retrieve_provider_default(
        &self,
        _context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeEngineProviderDefault> {
        Err(BackendApiError::unsupported_operation(
            "providerDefault.retrieve",
        ))
    }

    async fn retrieve_provider_catalog(
        &self,
        _context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeEngineProviderCatalog> {
        Err(BackendApiError::unsupported_operation(
            "providerCatalog.retrieve",
        ))
    }

    async fn update_provider_default(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _request: UpdateKnowledgeEngineProviderDefaultRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderDefault> {
        Err(BackendApiError::unsupported_operation(
            "providerDefault.update",
        ))
    }

    async fn create_provider_credential_reference(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _request: CreateKnowledgeEngineProviderCredentialReferenceRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderCredentialReference> {
        Err(BackendApiError::unsupported_operation(
            "providerCredentialReferences.create",
        ))
    }

    async fn list_provider_credential_references(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _implementation_id: Option<String>,
        _rotation_state: Option<KnowledgeEngineProviderCredentialRotationState>,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeEngineProviderCredentialReference>> {
        Err(BackendApiError::unsupported_operation(
            "providerCredentialReferences.list",
        ))
    }

    async fn retrieve_provider_credential_reference(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _credential_reference_id: u64,
    ) -> BackendApiResult<KnowledgeEngineProviderCredentialReference> {
        Err(BackendApiError::unsupported_operation(
            "providerCredentialReferences.retrieve",
        ))
    }

    async fn rotate_provider_credential_reference(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _credential_reference_id: u64,
        _request: RotateKnowledgeEngineProviderCredentialReferenceRequest,
    ) -> BackendApiResult<SdkWorkCommandData> {
        Err(BackendApiError::unsupported_operation(
            "providerCredentialReferences.rotate",
        ))
    }

    async fn revoke_provider_credential_reference(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _credential_reference_id: u64,
        _request: RevokeKnowledgeEngineProviderCredentialReferenceRequest,
    ) -> BackendApiResult<SdkWorkCommandData> {
        Err(BackendApiError::unsupported_operation(
            "providerCredentialReferences.revoke",
        ))
    }

    async fn list_provider_bindings(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _lifecycle_state: Option<KnowledgeEngineProviderBindingState>,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeEngineProviderBinding>> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerBindings.list",
        ))
    }

    async fn create_provider_binding(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _request: CreateKnowledgeEngineProviderBindingRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderBinding> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerBindings.create",
        ))
    }

    async fn retrieve_provider_binding(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _binding_id: u64,
    ) -> BackendApiResult<KnowledgeEngineProviderBinding> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerBindings.retrieve",
        ))
    }

    async fn update_provider_binding(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _binding_id: u64,
        _request: UpdateKnowledgeEngineProviderBindingRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderBinding> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerBindings.update",
        ))
    }

    async fn test_provider_binding(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _binding_id: u64,
        _expected_version: u64,
    ) -> BackendApiResult<SdkWorkCommandData> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerBindings.test",
        ))
    }

    async fn activate_provider_binding(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _binding_id: u64,
        _expected_version: u64,
    ) -> BackendApiResult<SdkWorkCommandData> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerBindings.activate",
        ))
    }

    async fn disable_provider_binding(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _binding_id: u64,
        _expected_version: u64,
    ) -> BackendApiResult<SdkWorkCommandData> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerBindings.disable",
        ))
    }

    async fn list_provider_migrations(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _operation_state: Option<KnowledgeEngineProviderMigrationState>,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeEngineProviderMigrationOperation>> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerMigrations.list",
        ))
    }

    async fn create_provider_migration(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _request: CreateKnowledgeEngineProviderMigrationOperationRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderMigrationOperation> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerMigrations.create",
        ))
    }

    async fn retrieve_provider_migration(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _migration_operation_id: u64,
    ) -> BackendApiResult<KnowledgeEngineProviderMigrationOperation> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerMigrations.retrieve",
        ))
    }

    async fn rollback_provider_migration(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _migration_operation_id: u64,
        _expected_version: u64,
    ) -> BackendApiResult<SdkWorkCommandData> {
        Err(BackendApiError::unsupported_operation(
            "spaces.providerMigrations.rollback",
        ))
    }

    /// Retrieves the caller's own tenant knowledgebase status.
    ///
    /// **Security**: The summary is scoped to the authenticated principal's
    /// tenant id carried in the request context; implementations must fail
    /// closed when that tenant does not match the tenant the summary store
    /// is bound to.
    async fn retrieve_current_tenant(
        &self,
        _context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeTenantStatus> {
        Err(BackendApiError::unsupported_operation("tenants.current"))
    }

    /// Lists knowledge spaces in the caller's organization lane.
    ///
    /// **Security**: `context` carries the server-resolved tenant and
    /// organization from the verified credential; implementations MUST scope
    /// the listing to that organization (an organization-less tenant session
    /// reads the runtime lane) and fail closed on tenant mismatch. The
    /// handler has already enforced the read-tier permission
    /// (`knowledge.spaces.read` or `knowledge.platform.manage`).
    async fn list_spaces(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _cursor: Option<String>,
        _page_size: Option<u32>,
        _scope: Option<KnowledgeSpaceScope>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeSpace>> {
        Err(BackendApiError::unsupported_operation("spaces.list"))
    }

    /// Retrieves one knowledge space from the caller's organization lane.
    ///
    /// **Security**: `context` carries the server-resolved tenant and
    /// organization from the verified credential; implementations MUST scope
    /// the read to that organization lane and fail closed on tenant mismatch.
    async fn retrieve_space(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
    ) -> BackendApiResult<KnowledgeSpace> {
        Err(BackendApiError::unsupported_operation("spaces.retrieve"))
    }

    /// Lists one cursor page from a bounded knowledge browser view in the
    /// caller's organization lane. The reader is the administration surface,
    /// so the owning space lookup, not a per-user Drive grant, authorizes the
    /// read.
    async fn list_space_browser(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _view: KnowledgeBrowserView,
        _parent_id: Option<String>,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<KnowledgeBrowserListData> {
        Err(BackendApiError::unsupported_operation(
            "spaces.browser.list",
        ))
    }

    /// Retrieves authoritative markdown content for one document in the
    /// caller's organization lane for the read-only detail preview.
    async fn retrieve_document_content(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _document_id: u64,
    ) -> BackendApiResult<KnowledgeDocumentContent> {
        Err(BackendApiError::unsupported_operation(
            "documents.content.list",
        ))
    }

    /// Creates a knowledge space in the caller's organization lane.
    ///
    /// **Security**: `context` carries the server-resolved tenant and
    /// organization from the verified credential; implementations MUST
    /// stamp the new space into that organization lane, MUST record the
    /// authenticated operator as the space creator/owner, and MUST fail
    /// closed on tenant mismatch. The handler has already enforced the
    /// write-tier permission (`knowledge.spaces.write` or
    /// `knowledge.platform.manage`).
    async fn create_space(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _request: CreateKnowledgeSpaceRequest,
    ) -> BackendApiResult<KnowledgeSpace> {
        Err(BackendApiError::unsupported_operation("spaces.create"))
    }

    /// Lists members of a knowledge space in the caller's organization lane.
    ///
    /// **Security**: same caller-lane rule as [`list_spaces`](Self::list_spaces);
    /// a space outside the caller's organization lane must surface as not
    /// found, never as its member list.
    async fn list_space_members(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _space_id: u64,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeSpaceMember>> {
        Err(BackendApiError::unsupported_operation(
            "spaces.members.list",
        ))
    }

    async fn export_audit_events(
        &self,
        _request: ExportKnowledgeAuditEventsRequest,
    ) -> BackendApiResult<KnowledgeAuditEventExport> {
        Err(BackendApiError::unsupported_operation(
            "compliance.auditEvents.export.create",
        ))
    }

    async fn anonymize_audit_subject(
        &self,
        _request: AnonymizeKnowledgeAuditSubjectRequest,
    ) -> BackendApiResult<AnonymizeKnowledgeAuditSubjectResult> {
        Err(BackendApiError::unsupported_operation(
            "compliance.auditEvents.anonymizeActor.create",
        ))
    }

    async fn create_audit_legal_hold(
        &self,
        _request: CreateKnowledgeAuditLegalHoldRequest,
        _created_by: String,
    ) -> BackendApiResult<KnowledgeAuditLegalHoldItem> {
        Err(BackendApiError::unsupported_operation(
            "compliance.auditLegalHolds.create",
        ))
    }

    async fn list_audit_legal_holds(
        &self,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeAuditLegalHoldItem>> {
        Err(BackendApiError::unsupported_operation(
            "compliance.auditLegalHolds.list",
        ))
    }

    async fn release_audit_legal_hold(
        &self,
        _hold_id: u64,
        _released_by: String,
    ) -> BackendApiResult<KnowledgeAuditLegalHoldItem> {
        Err(BackendApiError::unsupported_operation(
            "compliance.auditLegalHolds.release.create",
        ))
    }
}
