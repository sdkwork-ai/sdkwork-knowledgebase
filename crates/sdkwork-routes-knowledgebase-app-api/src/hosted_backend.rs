use async_trait::async_trait;
use sdkwork_intelligence_knowledgebase_repository_sqlx::KnowledgeAuditEventStoreError;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_space_store::{
    KnowledgeSpaceStore, KnowledgeSpaceStoreError,
};
use sdkwork_intelligence_knowledgebase_service::{
    browser::KnowledgeBrowserService,
    ports::{
        knowledge_drive_storage::{KnowledgeDriveStorage, PutKnowledgeObjectRequest},
        knowledge_ingestion_job_store::{CreateIngestionJobRecord, IngestionJobStore},
        knowledge_okf_bundle_file_store::KnowledgeOkfBundleFileStoreError,
        knowledge_okf_candidate_store::KnowledgeOkfCandidateStore,
        knowledge_okf_concept_store::{AppendKnowledgeOkfLogEntryRecord, KnowledgeOkfConceptStore},
        knowledge_source_store::{CreateKnowledgeSourceRecord, KnowledgeSourceStore},
    },
    retrieval::KnowledgeRetrievalService,
};
use sdkwork_knowledgebase_agent_provider::{
    resolve_cloud_router_client_from_env, CloudRouterEmbeddingClient,
};
use sdkwork_knowledgebase_contract::provider_binding::{
    CreateKnowledgeEngineProviderBindingRequest,
    CreateKnowledgeEngineProviderCredentialReferenceRequest,
    CreateKnowledgeEngineProviderMigrationOperationRequest, KnowledgeEngineDataScope,
    KnowledgeEngineExecutionContext, KnowledgeEngineProviderBinding,
    KnowledgeEngineProviderBindingState, KnowledgeEngineProviderCatalog,
    KnowledgeEngineProviderCredentialReference, KnowledgeEngineProviderCredentialRotationState,
    KnowledgeEngineProviderDefault, KnowledgeEngineProviderMigrationOperation,
    KnowledgeEngineProviderMigrationState, ListKnowledgeEngineProviderBindingsRequest,
    ListKnowledgeEngineProviderCredentialReferencesRequest,
    ListKnowledgeEngineProviderMigrationOperationsRequest,
    RevokeKnowledgeEngineProviderCredentialReferenceRequest,
    RotateKnowledgeEngineProviderCredentialReferenceRequest,
    UpdateKnowledgeEngineProviderBindingRequest, UpdateKnowledgeEngineProviderDefaultRequest,
};
use sdkwork_knowledgebase_contract::rag::KnowledgeAgentKnowledgeMode;
use sdkwork_knowledgebase_contract::OkfConceptPublishState;
use sdkwork_knowledgebase_contract::{
    CreateKnowledgeSourceRequest, CreateKnowledgeSpaceRequest, GroupKnowledgebaseLaunchCapability,
    IngestionJob, KnowledgeBrowserListData, KnowledgeBrowserView, KnowledgeDocumentContent,
    KnowledgeIndex, KnowledgeIndexList, KnowledgeIndexRequest, KnowledgeOkfBundleFile,
    KnowledgeOkfBundleFileList, KnowledgeOkfProfileRequest, KnowledgeProviderHealth,
    KnowledgeRetrievalProfile, KnowledgeRetrievalProfileRequest, KnowledgeRetrievalTrace,
    KnowledgeRetrievalTraceList, KnowledgeSource, KnowledgeSpace, KnowledgeSpaceMember,
    KnowledgeTenantStatus, KnowledgeTenantStatusEnum, ListKnowledgeBrowserRequest,
    OkfBundleExportRequest, OkfBundleImportRequest, OkfBundleImportResult, OkfCandidateResult,
    OkfCandidateResultList, OkfCandidateReviewRequest, OkfCompileJobRequest, OkfConceptPublishRequest,
    OkfConceptSummary, OkfIndexDocument, OkfIndexRebuildRequest, OkfLogEntry, OkfQualityRun,
    OkfQualityRunRequest,
};
use sdkwork_routes_knowledgebase_backend_api::{
    BackendApiError, BackendApiResult, KnowledgeBackendApi, KnowledgeBackendRequestContext,
};
use sdkwork_utils_rust::{SdkWorkCommandData, SdkWorkPageData};

use crate::{
    hosted_access::list_space_members_admin_with_runtime,
    hosted_support::{
        concept_to_summary, create_okf_bundle_export, create_okf_bundle_import,
        persist_okf_profile, rebuild_okf_index_document, retrieve_okf_bundle_export,
        run_okf_bundle_lint,
    },
    runtime::KnowledgebaseRuntime,
};
use std::sync::Arc;

/// Wall-clock budget for inline OKF background jobs (compile/lint/eval). The
/// workflow runs synchronously inside the HTTP request (no async enqueue), so
/// this budget bounds how long the request may stay open before the job is
/// marked failed and the caller receives an error.
const KNOWLEDGE_OKF_BACKGROUND_JOB_BUDGET: std::time::Duration =
    std::time::Duration::from_secs(300);

/// The verified request scope, not the deployment store's bound lane.
fn request_backend_organization_id(context: &KnowledgeBackendRequestContext) -> u64 {
    context.organization_id.unwrap_or(0)
}

#[derive(Clone)]
pub(crate) struct HostedBackendApi {
    runtime: KnowledgebaseRuntime,
}

impl HostedBackendApi {
    pub fn new(runtime: KnowledgebaseRuntime) -> Self {
        Self { runtime }
    }

    /// Resolves the verified organization lane for a backend space read.
    /// TENANT is the tenant-global `0` lane, never the deployment organization.
    /// The tenant must match the runtime tenant; a mismatch
    /// fails closed. Enterprise sessions therefore only ever read their own
    /// enterprise's member spaces.
    fn backend_lane_organization_id(
        &self,
        context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<u64> {
        if context.tenant_id != self.runtime.tenant_id() {
            return Err(BackendApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "tenant_id_mismatch",
                "authenticated tenant does not match configured runtime tenant",
            ));
        }
        Ok(request_backend_organization_id(context))
    }

    fn provider_execution_context(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: Option<u64>,
    ) -> BackendApiResult<KnowledgeEngineExecutionContext> {
        let operator_id = context.operator_id.ok_or_else(|| {
            BackendApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "provider_management_operator_required",
                "authenticated operator is required for Provider management",
            )
        })?;
        let now_ms = sdkwork_utils_rust::to_unix_millis(sdkwork_utils_rust::now());
        let deadline_unix_ms = u64::try_from(now_ms)
            .ok()
            .and_then(|value| value.checked_add(30_000))
            .ok_or_else(|| map_internal("failed to create Provider deadline".to_string()))?;
        let allowed_space_ids = space_id.into_iter().collect::<Vec<_>>();
        Ok(KnowledgeEngineExecutionContext {
            tenant_id: context.tenant_id,
            organization_id: request_backend_organization_id(context),
            actor_id: operator_id.to_string(),
            permission_scope: context.permission_scope.clone(),
            data_scope: KnowledgeEngineDataScope {
                allowed_space_ids,
                allowed_source_ids: Vec::new(),
                allowed_document_ids: Vec::new(),
            },
            space_id: space_id.unwrap_or(0),
            binding_id: None,
            trace_id: context.trace_id.clone(),
            deadline_unix_ms,
        })
    }

    fn require_provider_migration_context(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
    ) -> BackendApiResult<String> {
        let execution = self.provider_execution_context(context, Some(space_id))?;
        if execution.tenant_id != self.runtime.tenant_id()
            || execution.organization_id != self.runtime.organization_id()
            || execution.data_scope.allowed_space_ids.as_slice() != [space_id]
        {
            return Err(BackendApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "provider_migration_scope_mismatch",
                "Provider migration scope does not match the Knowledgebase runtime",
            ));
        }
        if !sdkwork_routes_knowledgebase_backend_api::permission::can_access_knowledge_admin(
            context,
        ) {
            return Err(BackendApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "provider_management_permission_required",
                "knowledge.platform.manage permission is required",
            ));
        }
        Ok(execution.actor_id)
    }

    async fn okf_space_for_log(&self) -> BackendApiResult<u64> {
        self.runtime
            .space_store()
            .find_first_okf_bundle_initialized_space()
            .await
            .map_err(|error| map_internal(error.to_string()))?
            .map(|space| space.id)
            .ok_or_else(|| {
                BackendApiError::new(
                    axum::http::StatusCode::NOT_FOUND,
                    "okf_bundle_not_initialized",
                    "no okf-bundle-initialized knowledge space is available for this tenant",
                )
            })
    }

    async fn create_and_run_background_job<F, Fut>(
        &self,
        space_id: u64,
        source_type: &str,
        idempotency_key: String,
        run: F,
    ) -> BackendApiResult<IngestionJob>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<(), String>>,
    {
        use sdkwork_intelligence_knowledgebase_service::ingest::KnowledgeIngestionService;
        use sdkwork_knowledgebase_contract::ingest::IngestionJobState;

        let result = self
            .runtime
            .ingestion_job_store()
            .create_or_get_job(CreateIngestionJobRecord {
                space_id,
                source_type: source_type.to_string(),
                idempotency_key,
                idempotency_fingerprint_sha256_hex: None,
            })
            .await
            .map_err(|error| crate::ApiError::from(error).to_backend_api_error())?;

        let mut job = result.job;
        if job.state != IngestionJobState::Queued {
            return Ok(job);
        }

        let ingestion = KnowledgeIngestionService::new(self.runtime.ingestion_job_store());
        job = ingestion
            .mark_running(job.id)
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        match tokio::time::timeout(KNOWLEDGE_OKF_BACKGROUND_JOB_BUDGET, run()).await {
            Ok(Ok(())) => ingestion
                .mark_succeeded(job.id)
                .await
                .map_err(|error| map_internal(error.to_string())),
            Ok(Err(detail)) => ingestion
                .mark_failed(job.id, detail)
                .await
                .map_err(|error| map_internal(error.to_string())),
            // A budget overrun must not leave the job row stuck in the running
            // state: mark it failed first, then surface the same operation-failed
            // error the handlers already use.
            Err(_elapsed) => {
                let detail = format!(
                    "background job {source_type} exceeded its \
                     {KNOWLEDGE_OKF_BACKGROUND_JOB_BUDGET:?} budget"
                );
                ingestion
                    .mark_failed(job.id, detail.clone())
                    .await
                    .map_err(|error| map_internal(error.to_string()))?;
                Err(map_internal(detail))
            }
        }
    }
}

#[async_trait]
impl KnowledgeBackendApi for HostedBackendApi {
    fn scoped_for_organization(
        &self,
        organization_id: u64,
    ) -> BackendApiResult<Option<Arc<dyn KnowledgeBackendApi>>> {
        let runtime = self
            .runtime
            .scoped_for_organization(organization_id)
            .map_err(|error| map_internal(error.to_string()))?;
        Ok(Some(Arc::new(Self { runtime })))
    }

    async fn retrieve_group_launch_capability(
        &self,
    ) -> BackendApiResult<GroupKnowledgebaseLaunchCapability> {
        Ok(self.runtime.group_launch_capability())
    }

    async fn list_sources_page(
        &self,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeSource>> {
        let cursor = parse_backend_cursor(cursor)?;
        let page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let (items, next_cursor, has_more) = self
            .runtime
            .source_store()
            .list_active_sources_page(cursor, page_size)
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                items,
                sdkwork_routes_knowledgebase_backend_api::pagination::encode_opaque_next_cursor(
                    next_cursor,
                ),
                has_more,
                page_size,
            ),
        )
    }

    async fn create_source(
        &self,
        request: CreateKnowledgeSourceRequest,
    ) -> BackendApiResult<KnowledgeSource> {
        if request.space_id == 0 {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_knowledge_source_request",
                "space_id is required",
            ));
        }
        self.runtime
            .source_store()
            .create_source(CreateKnowledgeSourceRecord {
                space_id: request.space_id,
                source_type: request.source_type,
                provider: request.provider,
                drive_bucket: request.drive_bucket,
                drive_prefix: request.drive_prefix,
                connector_metadata_json: request.connector_metadata_json,
            })
            .await
            .map_err(|error| map_internal(error.to_string()))
    }

    async fn create_okf_compile_job(
        &self,
        request: OkfCompileJobRequest,
    ) -> BackendApiResult<IngestionJob> {
        if request.space_id == 0 {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_okf_compile_job_request",
                "space_id is required",
            ));
        }
        let space_id = request.space_id;
        let source_id = request.source_id;
        let runtime = self.runtime.clone();
        let actor = self.runtime.operator_id().to_string();
        self.create_and_run_background_job(
            space_id,
            "okf_compile",
            format!(
                "okf-compile:{}:{}",
                request.space_id,
                source_id.unwrap_or(0)
            ),
            move || async move {
                crate::hosted_support::run_okf_compile_workflow_for_space(
                    &runtime, space_id, source_id, &actor,
                )
                .await
                .map_err(|error| format!("{error:?}"))
            },
        )
        .await
    }

    async fn list_okf_candidates(&self, space_id: u64) -> BackendApiResult<OkfCandidateResultList> {
        if space_id == 0 {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_okf_candidate_list_request",
                "space_id is required",
            ));
        }
        let items = self
            .runtime
            .okf_candidate_store()
            .list_open_candidates(Some(space_id))
            .await
            .map_err(|error| map_internal(error.to_string()))?
            .into_iter()
            .map(|candidate| OkfCandidateResult {
                id: candidate.concept_row_id,
                state: candidate.publish_state.as_str().to_string(),
            })
            .collect();
        Ok(OkfCandidateResultList { items })
    }

    async fn list_okf_candidates_page(
        &self,
        space_id: u64,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<OkfCandidateResult>> {
        if space_id == 0 {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_okf_candidate_list_request",
                "space_id is required",
            ));
        }
        let cursor = parse_backend_cursor(cursor)?;
        let page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let (items, next_cursor, has_more) = self
            .runtime
            .okf_candidate_store()
            .list_open_candidates_page(Some(space_id), cursor, page_size)
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        let items = items
            .into_iter()
            .map(|candidate| OkfCandidateResult {
                id: candidate.concept_row_id,
                state: candidate.publish_state.as_str().to_string(),
            })
            .collect();
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                items,
                sdkwork_routes_knowledgebase_backend_api::pagination::encode_opaque_next_cursor(
                    next_cursor,
                ),
                has_more,
                page_size,
            ),
        )
    }

    async fn approve_okf_candidate(
        &self,
        candidate_id: u64,
        _request: OkfCandidateReviewRequest,
    ) -> BackendApiResult<OkfCandidateResult> {
        let actor = self.runtime.operator_id().to_string();
        let published = crate::hosted_support::publish_okf_concept_revision(
            &self.runtime,
            candidate_id,
            &actor,
        )
        .await
        .map_err(map_api_error)?;
        Ok(OkfCandidateResult {
            id: published.id,
            state: published.publish_state.as_str().to_string(),
        })
    }

    async fn reject_okf_candidate(
        &self,
        candidate_id: u64,
        request: OkfCandidateReviewRequest,
    ) -> BackendApiResult<OkfCandidateResult> {
        let reviewer_id = self.runtime.operator_id().parse::<u64>().ok();
        self.runtime
            .okf_concept_store()
            .update_concept_publish_state(candidate_id, OkfConceptPublishState::Rejected)
            .await
            .map_err(map_okf_concept)?;
        self.runtime
            .okf_candidate_store()
            .update_candidate_state_by_concept_row_id(
                candidate_id,
                OkfConceptPublishState::Rejected,
                reviewer_id,
                request.note,
            )
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        Ok(OkfCandidateResult {
            id: candidate_id,
            state: OkfConceptPublishState::Rejected.as_str().to_string(),
        })
    }

    async fn publish_okf_concept(
        &self,
        concept_id: u64,
        _request: OkfConceptPublishRequest,
    ) -> BackendApiResult<OkfConceptSummary> {
        let actor = self.runtime.operator_id().to_string();
        let published =
            crate::hosted_support::publish_okf_concept_revision(&self.runtime, concept_id, &actor)
                .await
                .map_err(map_api_error)?;
        Ok(concept_to_summary(published))
    }

    async fn create_okf_profile(
        &self,
        request: KnowledgeOkfProfileRequest,
    ) -> BackendApiResult<KnowledgeOkfBundleFile> {
        if request.space_id == 0 {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_okf_profile_request",
                "space_id is required",
            ));
        }
        persist_okf_profile(&self.runtime, request.space_id)
            .await
            .map_err(map_api_error)
    }

    async fn update_okf_profile(
        &self,
        profile_id: u64,
        request: KnowledgeOkfProfileRequest,
    ) -> BackendApiResult<KnowledgeOkfBundleFile> {
        if request.space_id == 0 {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_okf_profile_request",
                "space_id is required",
            ));
        }
        // The PATCH must operate on the addressed profile: load it and verify it
        // belongs to the request's space before regenerating. Unconditionally
        // forwarding to create ignored `profileId`, so PATCH /profile/A mutated
        // (or created) whatever profile the body's space_id pointed at.
        let addressed = self
            .runtime
            .okf_bundle_file_store()
            .get_file_entry_by_id(profile_id)
            .await
            .map_err(|error| match error {
                KnowledgeOkfBundleFileStoreError::NotFound(_) => BackendApiError::new(
                    axum::http::StatusCode::NOT_FOUND,
                    "okf_profile_not_found",
                    "okf profile was not found",
                ),
                other => BackendApiError::new(
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    "okf_bundle_file_lookup_failed",
                    other.to_string(),
                ),
            })?;
        if addressed.space_id != request.space_id {
            return Err(BackendApiError::new(
                axum::http::StatusCode::CONFLICT,
                "okf_profile_space_mismatch",
                "profileId does not belong to the requested space",
            ));
        }
        persist_okf_profile(&self.runtime, request.space_id)
            .await
            .map_err(map_api_error)
    }

    async fn rebuild_okf_index(
        &self,
        request: OkfIndexRebuildRequest,
    ) -> BackendApiResult<OkfIndexDocument> {
        if request.space_id == 0 {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_okf_index_rebuild_request",
                "space_id is required",
            ));
        }
        rebuild_okf_index_document(&self.runtime, request.space_id)
            .await
            .map_err(map_api_error)
    }

    async fn create_okf_log_entry(&self, request: OkfLogEntry) -> BackendApiResult<OkfLogEntry> {
        let space_id = self.okf_space_for_log().await?;
        self.runtime
            .okf_concept_store()
            .append_log_entry(AppendKnowledgeOkfLogEntryRecord {
                space_id,
                event_type: request.event_type.as_str().to_string(),
                event_time: request.occurred_at,
                title: request.title.clone(),
                actor: request.actor.clone(),
                affected_concepts: request.affected_concepts.clone(),
                audit_event_id: request.audit_event_id.clone(),
                warnings: request.warnings.clone(),
                privacy_level: "internal".to_string(),
            })
            .await
            .map_err(map_okf_concept)
    }

    async fn create_okf_export(
        &self,
        request: OkfBundleExportRequest,
    ) -> BackendApiResult<KnowledgeOkfBundleFile> {
        create_okf_bundle_export(&self.runtime, request)
            .await
            .map_err(map_api_error)
    }

    async fn create_okf_import(
        &self,
        request: OkfBundleImportRequest,
    ) -> BackendApiResult<OkfBundleImportResult> {
        let actor = self.runtime.operator_id().to_string();
        create_okf_bundle_import(&self.runtime, request, &actor)
            .await
            .map_err(map_api_error)
    }

    async fn retrieve_okf_export(
        &self,
        export_id: u64,
    ) -> BackendApiResult<KnowledgeOkfBundleFile> {
        retrieve_okf_bundle_export(&self.runtime, export_id)
            .await
            .map_err(map_api_error)
    }

    async fn list_okf_bundle_files(&self) -> BackendApiResult<KnowledgeOkfBundleFileList> {
        let items = self
            .runtime
            .okf_bundle_file_store()
            .list_file_entries()
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        Ok(KnowledgeOkfBundleFileList { items })
    }

    async fn list_okf_bundle_files_page(
        &self,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeOkfBundleFile>> {
        let cursor = parse_backend_cursor(cursor)?;
        let page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let (items, next_cursor, has_more) = self
            .runtime
            .okf_bundle_file_store()
            .list_file_entries_page(cursor, page_size)
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                items,
                sdkwork_routes_knowledgebase_backend_api::pagination::encode_opaque_next_cursor(
                    next_cursor,
                ),
                has_more,
                page_size,
            ),
        )
    }

    async fn create_okf_lint_run(
        &self,
        request: OkfQualityRunRequest,
    ) -> BackendApiResult<OkfQualityRun> {
        if request.space_id == 0 {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_okf_quality_run_request",
                "space_id is required",
            ));
        }
        let space_id = request.space_id;
        let runtime = self.runtime.clone();
        let job = self
            .create_and_run_background_job(
                space_id,
                "okf_lint_run",
                format!(
                    "okf-lint:{}:{}",
                    request.space_id,
                    request.profile.as_deref().unwrap_or("default")
                ),
                || async move {
                    let space = runtime
                        .space_store()
                        .get_space(space_id)
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let lint_result = run_okf_bundle_lint(&runtime, space_id)
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let report_path = format!("output/lint-reports/{space_id}.json");
                    runtime
                        .drive_storage()
                        .put_object(
                            PutKnowledgeObjectRequest {
                                logical_path: report_path,
                                object_role: "output_export".to_string(),
                                content_type: "application/json; charset=utf-8".to_string(),
                                body: serde_json::to_vec_pretty(&lint_result).map_err(|error| {
                                    format!("failed to serialize lint report: {error}")
                                })?,
                                checksum_sha256_hex: None,
                                space_uuid: None,
                            }
                            .with_drive_space_id(space.drive_space_id.as_deref()),
                        )
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    if lint_result.conformance != "pass" {
                        return Err(format!(
                            "okf bundle lint failed with {} issue(s)",
                            lint_result.issues.len()
                        ));
                    }
                    rebuild_okf_index_document(&runtime, space_id)
                        .await
                        .map(|_| ())
                        .map_err(|error| format!("{error:?}"))
                },
            )
            .await?;
        Ok(OkfQualityRun {
            id: job.id,
            state: format!("{:?}", job.state).to_ascii_lowercase(),
        })
    }

    async fn create_okf_eval_run(
        &self,
        request: OkfQualityRunRequest,
    ) -> BackendApiResult<OkfQualityRun> {
        if request.space_id == 0 {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_okf_quality_run_request",
                "space_id is required",
            ));
        }
        let space_id = request.space_id;
        let runtime = self.runtime.clone();
        let actor = self.runtime.operator_id().to_string();
        let job = self
            .create_and_run_background_job(
                space_id,
                "okf_eval_run",
                format!(
                    "okf-eval:{}:{}",
                    request.space_id,
                    request.profile.as_deref().unwrap_or("default")
                ),
                move || async move {
                    let space = runtime
                        .space_store()
                        .get_space(space_id)
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    let lint_result = crate::hosted_support::run_okf_eval_workflow_for_space(
                        &runtime, space_id, &actor,
                    )
                    .await
                    .map_err(|error| format!("{error:?}"))?;
                    let report_path = format!("output/eval-reports/{space_id}.json");
                    runtime
                        .drive_storage()
                        .put_object(
                            sdkwork_intelligence_knowledgebase_service::ports::knowledge_drive_storage::PutKnowledgeObjectRequest {
                                logical_path: report_path,
                                object_role: "output_export".to_string(),
                                content_type: "application/json; charset=utf-8".to_string(),
                                body: serde_json::to_vec_pretty(&lint_result)
                                    .map_err(|error| format!("failed to serialize eval report: {error}"))?,
                                checksum_sha256_hex: None,
                                space_uuid: None,
                            }
                            .with_drive_space_id(space.drive_space_id.as_deref()),
                        )
                        .await
                        .map_err(|error| format!("{error:?}"))?;
                    if lint_result.conformance != "pass" {
                        return Err(format!(
                            "okf bundle eval failed with {} issue(s)",
                            lint_result.issues.len()
                        ));
                    }
                    Ok(())
                },
            )
            .await?;
        Ok(OkfQualityRun {
            id: job.id,
            state: format!("{:?}", job.state).to_ascii_lowercase(),
        })
    }

    async fn list_indexes(&self) -> BackendApiResult<KnowledgeIndexList> {
        let items = self
            .runtime
            .index_store()
            .list_active_indexes(200)
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        Ok(KnowledgeIndexList { items })
    }

    async fn list_indexes_page(
        &self,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeIndex>> {
        let cursor = parse_backend_cursor(cursor)?;
        let page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let (items, next_cursor, has_more) = self
            .runtime
            .index_store()
            .list_active_indexes_page(cursor, page_size)
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                items,
                sdkwork_routes_knowledgebase_backend_api::pagination::encode_opaque_next_cursor(
                    next_cursor,
                ),
                has_more,
                page_size,
            ),
        )
    }

    async fn create_index(
        &self,
        request: KnowledgeIndexRequest,
    ) -> BackendApiResult<KnowledgeIndex> {
        let index = self
            .runtime
            .index_store()
            .create_index(request)
            .await
            .map_err(|error| map_internal(error.to_string()))?;

        let space = self
            .runtime
            .space_store()
            .get_space(index.space_id)
            .await
            .map_err(|error| map_internal(error.to_string()))?;

        if space.knowledge_mode == KnowledgeAgentKnowledgeMode::Rag {
            // The index row is already persisted, so embedding failures must not be
            // silently dropped: a zero-embedding index would make every RAG
            // retrieval return empty results without any operator-visible signal.
            // Surfacing the failure keeps parity with `rebuild_index`, which
            // propagates the same embedding errors, and the error detail names the
            // rebuild endpoint as the repair path for the persisted index row.
            let client = resolve_cloud_router_client_from_env().map_err(|error| {
                tracing::error!(
                    index_id = index.index_id,
                    space_id = index.space_id,
                    error = %error,
                    "rag index created without embeddings: cloud-router client unavailable"
                );
                map_internal(format!(
                    "rag index {} created in space {} without embeddings because the \
                     cloud-router embedding client is unavailable; configure the \
                     cloud-router environment and repair the index via the index \
                     rebuild endpoint: {error}",
                    index.index_id, index.space_id
                ))
            })?;
            let embedder = CloudRouterEmbeddingClient::new(Arc::new(client));
            self.runtime
                .knowledge_engines()
                .embed_rag_index(index.index_id, index.space_id, embedder)
                .await
                .map_err(|error| {
                    tracing::error!(
                        index_id = index.index_id,
                        space_id = index.space_id,
                        error = %error,
                        "rag index initial embedding failed"
                    );
                    map_internal(format!(
                        "rag index {} created in space {} but initial embedding failed; \
                         the persisted index has no embeddings and can be repaired via \
                         the index rebuild endpoint: {error}",
                        index.index_id, index.space_id
                    ))
                })?;
        }

        Ok(index)
    }

    async fn retrieve_index(&self, index_id: u64) -> BackendApiResult<KnowledgeIndex> {
        self.runtime
            .index_store()
            .get_index(index_id)
            .await
            .map_err(|error| match error {
                sdkwork_intelligence_knowledgebase_repository_sqlx::KnowledgeIndexStoreError::NotFound(
                    detail,
                ) => BackendApiError::new(
                    axum::http::StatusCode::NOT_FOUND,
                    "knowledge_index_not_found",
                    detail,
                ),
                other => map_internal(other.to_string()),
            })
    }

    async fn rebuild_index(
        &self,
        index_id: u64,
        request: OkfIndexRebuildRequest,
    ) -> BackendApiResult<OkfIndexDocument> {
        let index = self.retrieve_index(index_id).await?;
        let space_id = if request.space_id == 0 {
            index.space_id
        } else {
            request.space_id
        };

        let space = self
            .runtime
            .space_store()
            .get_space(space_id)
            .await
            .map_err(|error| map_internal(error.to_string()))?;

        if space.knowledge_mode == KnowledgeAgentKnowledgeMode::Rag {
            let indexed = self
                .runtime
                .knowledge_engines()
                .rebuild_rag_index(space_id)
                .await
                .map_err(|error| map_internal(error.to_string()))?;

            return Ok(OkfIndexDocument {
                markdown: format!(
                    "# RAG embedding index rebuild\n\nIndexed {indexed} chunk embedding(s) for index {index_id} in space {space_id}."
                ),
            });
        }

        rebuild_okf_index_document(&self.runtime, space_id)
            .await
            .map_err(map_api_error)
    }

    async fn create_retrieval_profile(
        &self,
        request: KnowledgeRetrievalProfileRequest,
    ) -> BackendApiResult<KnowledgeRetrievalProfile> {
        self.runtime
            .retrieval_profile_store()
            .create_profile(request)
            .await
            .map_err(|error| map_internal(error.to_string()))
    }

    async fn retrieve_retrieval_profile(
        &self,
        profile_id: u64,
    ) -> BackendApiResult<KnowledgeRetrievalProfile> {
        self.runtime
            .retrieval_profile_store()
            .get_profile(profile_id)
            .await
            .map_err(|error| match error {
                sdkwork_intelligence_knowledgebase_repository_sqlx::KnowledgeRetrievalProfileStoreError::NotFound(
                    detail,
                ) => BackendApiError::new(
                    axum::http::StatusCode::NOT_FOUND,
                    "retrieval_profile_not_found",
                    detail,
                ),
                other => map_internal(other.to_string()),
            })
    }

    async fn update_retrieval_profile(
        &self,
        profile_id: u64,
        request: KnowledgeRetrievalProfileRequest,
    ) -> BackendApiResult<KnowledgeRetrievalProfile> {
        self.runtime
            .retrieval_profile_store()
            .update_profile(profile_id, request)
            .await
            .map_err(|error| map_internal(error.to_string()))
    }

    async fn list_retrieval_traces(&self) -> BackendApiResult<KnowledgeRetrievalTraceList> {
        let records = self
            .runtime
            .retrieval_store()
            .list_trace_summaries(200)
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        let items = records
            .into_iter()
            .map(|record| KnowledgeRetrievalTrace {
                retrieval_trace_id: record.retrieval_trace_id,
                status: record.status,
                latency_ms: record.latency_ms,
                result_count: record.result_count,
            })
            .collect();
        Ok(KnowledgeRetrievalTraceList { items })
    }

    async fn list_retrieval_traces_page(
        &self,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeRetrievalTrace>> {
        let cursor = parse_backend_cursor(cursor)?;
        let page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let (records, next_cursor, has_more) = self
            .runtime
            .retrieval_store()
            .list_trace_summaries_page(cursor, page_size)
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        let items = records
            .into_iter()
            .map(|record| KnowledgeRetrievalTrace {
                retrieval_trace_id: record.retrieval_trace_id,
                status: record.status,
                latency_ms: record.latency_ms,
                result_count: record.result_count,
            })
            .collect();
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                items,
                sdkwork_routes_knowledgebase_backend_api::pagination::encode_opaque_next_cursor(
                    next_cursor,
                ),
                has_more,
                page_size,
            ),
        )
    }

    async fn retrieve_retrieval_trace(
        &self,
        trace_id: u64,
    ) -> BackendApiResult<KnowledgeRetrievalTrace> {
        let result = KnowledgeRetrievalService::new(
            self.runtime.retrieval_store(),
            self.runtime.retrieval_store(),
        )
        .retrieve_persisted(self.runtime.tenant_id(), trace_id)
        .await
        .map_err(map_retrieval)?;
        result.trace.ok_or_else(|| {
            BackendApiError::new(
                axum::http::StatusCode::NOT_FOUND,
                "retrieval_trace_not_found",
                format!("retrieval trace was not found: {trace_id}"),
            )
        })
    }

    async fn retrieve_provider_health(
        &self,
        context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeProviderHealth> {
        self.runtime.readiness_check().await.map_err(|error| {
            BackendApiError::new(
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                "provider_health_check_failed",
                error.to_string(),
            )
        })?;

        use sdkwork_intelligence_knowledgebase_service::knowledge_engine::KnowledgeEngineRegistry;
        use sdkwork_knowledgebase_contract::knowledge_engine::{
            KnowledgeEngineCapability, KnowledgeEngineHealthStatus,
        };

        let registry = self.runtime.knowledge_engine_registry();
        let mut engine_ids = Vec::new();
        let mut degraded = false;

        for descriptor in registry.list_registered() {
            if !descriptor.native || !descriptor.supports(KnowledgeEngineCapability::Health) {
                continue;
            }
            engine_ids.push(descriptor.implementation_id.clone());
            let engine = registry
                .resolve_by_id(&descriptor.implementation_id)
                .map_err(|error| map_internal(error.to_string()))?;
            match engine.health().await {
                Ok(health) if health.status == KnowledgeEngineHealthStatus::Available => {}
                Ok(_) => degraded = true,
                Err(error) => {
                    degraded = true;
                    tracing::warn!(
                        implementation_id = %descriptor.implementation_id,
                        error = %error,
                        "knowledge engine health check failed"
                    );
                }
            }
        }

        let execution_context = self.provider_execution_context(context, None)?;
        let external_health = self
            .runtime
            .knowledge_engine_provider_binding_service()
            .probe_active_bindings_health(&execution_context)
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        engine_ids.extend(external_health.implementation_ids);
        degraded |= external_health.degraded;
        engine_ids.sort();
        engine_ids.dedup();

        Ok(KnowledgeProviderHealth {
            status: if degraded {
                "degraded".to_string()
            } else {
                "ok".to_string()
            },
            provider_id: engine_ids.join(","),
            checked_at: time::OffsetDateTime::now_utc()
                .format(&time::format_description::well_known::Rfc3339)
                .ok(),
        })
    }

    async fn retrieve_provider_default(
        &self,
        context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeEngineProviderDefault> {
        let execution_context = self.provider_execution_context(context, None)?;
        self.runtime
            .knowledge_engine_provider_binding_service()
            .get_provider_default(&execution_context)
            .await
            .map_err(|error| map_api_error(error.into()))
    }

    async fn retrieve_provider_catalog(
        &self,
        context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeEngineProviderCatalog> {
        let execution_context = self.provider_execution_context(context, None)?;
        self.runtime
            .knowledge_engine_provider_binding_service()
            .registered_provider_catalog(&execution_context)
            .map_err(|error| map_api_error(error.into()))
    }

    async fn update_provider_default(
        &self,
        context: &KnowledgeBackendRequestContext,
        request: UpdateKnowledgeEngineProviderDefaultRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderDefault> {
        let execution_context = self.provider_execution_context(context, None)?;
        self.runtime
            .knowledge_engine_provider_binding_service()
            .update_provider_default(&execution_context, request)
            .await
            .map_err(|error| map_api_error(error.into()))
    }

    async fn create_provider_credential_reference(
        &self,
        context: &KnowledgeBackendRequestContext,
        request: CreateKnowledgeEngineProviderCredentialReferenceRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderCredentialReference> {
        let execution_context = self.provider_execution_context(context, None)?;
        self.runtime
            .knowledge_engine_provider_binding_service()
            .create_credential_reference(&execution_context, request)
            .await
            .map_err(|error| map_api_error(error.into()))
    }

    async fn list_provider_credential_references(
        &self,
        context: &KnowledgeBackendRequestContext,
        implementation_id: Option<String>,
        rotation_state: Option<KnowledgeEngineProviderCredentialRotationState>,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeEngineProviderCredentialReference>> {
        let execution_context = self.provider_execution_context(context, None)?;
        let normalized_page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let page = self
            .runtime
            .knowledge_engine_provider_binding_service()
            .list_credential_references(
                &execution_context,
                ListKnowledgeEngineProviderCredentialReferencesRequest {
                    implementation_id,
                    rotation_state,
                    cursor,
                    page_size: Some(normalized_page_size),
                },
            )
            .await
            .map_err(|error| map_api_error(error.into()))?;
        let has_more = page.next_cursor.is_some();
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                page.items,
                page.next_cursor,
                has_more,
                normalized_page_size,
            ),
        )
    }

    async fn retrieve_provider_credential_reference(
        &self,
        context: &KnowledgeBackendRequestContext,
        credential_reference_id: u64,
    ) -> BackendApiResult<KnowledgeEngineProviderCredentialReference> {
        let execution_context = self.provider_execution_context(context, None)?;
        self.runtime
            .knowledge_engine_provider_binding_service()
            .get_credential_reference(&execution_context, credential_reference_id)
            .await
            .map_err(|error| map_api_error(error.into()))
    }

    async fn rotate_provider_credential_reference(
        &self,
        context: &KnowledgeBackendRequestContext,
        credential_reference_id: u64,
        request: RotateKnowledgeEngineProviderCredentialReferenceRequest,
    ) -> BackendApiResult<SdkWorkCommandData> {
        let execution_context = self.provider_execution_context(context, None)?;
        let credential = self
            .runtime
            .knowledge_engine_provider_binding_service()
            .rotate_credential_reference(&execution_context, credential_reference_id, request)
            .await
            .map_err(|error| map_api_error(error.into()))?;
        Ok(provider_command(
            credential.id,
            credential.rotation_state.as_str(),
        ))
    }

    async fn revoke_provider_credential_reference(
        &self,
        context: &KnowledgeBackendRequestContext,
        credential_reference_id: u64,
        request: RevokeKnowledgeEngineProviderCredentialReferenceRequest,
    ) -> BackendApiResult<SdkWorkCommandData> {
        let execution_context = self.provider_execution_context(context, None)?;
        let credential = self
            .runtime
            .knowledge_engine_provider_binding_service()
            .revoke_credential_reference(&execution_context, credential_reference_id, request)
            .await
            .map_err(|error| map_api_error(error.into()))?;
        Ok(provider_command(
            credential.id,
            credential.rotation_state.as_str(),
        ))
    }

    async fn list_provider_bindings(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        lifecycle_state: Option<KnowledgeEngineProviderBindingState>,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeEngineProviderBinding>> {
        let execution_context = self.provider_execution_context(context, Some(space_id))?;
        let normalized_page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let page = self
            .runtime
            .knowledge_engine_provider_binding_service()
            .list_bindings(
                &execution_context,
                ListKnowledgeEngineProviderBindingsRequest {
                    space_id: Some(space_id),
                    lifecycle_state,
                    cursor,
                    page_size: Some(normalized_page_size),
                },
            )
            .await
            .map_err(|error| map_api_error(error.into()))?;
        let has_more = page.next_cursor.is_some();
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                page.items,
                page.next_cursor,
                has_more,
                normalized_page_size,
            ),
        )
    }

    async fn create_provider_binding(
        &self,
        context: &KnowledgeBackendRequestContext,
        request: CreateKnowledgeEngineProviderBindingRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderBinding> {
        let execution_context = self.provider_execution_context(context, Some(request.space_id))?;
        self.runtime
            .knowledge_engine_provider_binding_service()
            .create_binding(&execution_context, request)
            .await
            .map_err(|error| map_api_error(error.into()))
    }

    async fn retrieve_provider_binding(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        binding_id: u64,
    ) -> BackendApiResult<KnowledgeEngineProviderBinding> {
        let execution_context = self.provider_execution_context(context, Some(space_id))?;
        self.runtime
            .knowledge_engine_provider_binding_service()
            .get_binding(&execution_context, binding_id)
            .await
            .map_err(|error| map_api_error(error.into()))
    }

    async fn update_provider_binding(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        binding_id: u64,
        request: UpdateKnowledgeEngineProviderBindingRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderBinding> {
        let execution_context = self.provider_execution_context(context, Some(space_id))?;
        self.runtime
            .knowledge_engine_provider_binding_service()
            .update_binding(&execution_context, binding_id, request)
            .await
            .map_err(|error| map_api_error(error.into()))
    }

    async fn test_provider_binding(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        binding_id: u64,
        expected_version: u64,
    ) -> BackendApiResult<SdkWorkCommandData> {
        let execution_context = self.provider_execution_context(context, Some(space_id))?;
        let binding = self
            .runtime
            .knowledge_engine_provider_binding_service()
            .test_binding(&execution_context, binding_id, expected_version)
            .await
            .map_err(|error| map_api_error(error.into()))?;
        Ok(provider_command(
            binding.id,
            binding.lifecycle_state.as_str(),
        ))
    }

    async fn activate_provider_binding(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        binding_id: u64,
        expected_version: u64,
    ) -> BackendApiResult<SdkWorkCommandData> {
        let execution_context = self.provider_execution_context(context, Some(space_id))?;
        let binding = self
            .runtime
            .knowledge_engine_provider_binding_service()
            .activate_binding(&execution_context, binding_id, expected_version)
            .await
            .map_err(|error| map_api_error(error.into()))?;
        Ok(provider_command(
            binding.id,
            binding.lifecycle_state.as_str(),
        ))
    }

    async fn disable_provider_binding(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        binding_id: u64,
        expected_version: u64,
    ) -> BackendApiResult<SdkWorkCommandData> {
        let execution_context = self.provider_execution_context(context, Some(space_id))?;
        let binding = self
            .runtime
            .knowledge_engine_provider_binding_service()
            .disable_binding(&execution_context, binding_id, expected_version)
            .await
            .map_err(|error| map_api_error(error.into()))?;
        Ok(provider_command(
            binding.id,
            binding.lifecycle_state.as_str(),
        ))
    }

    async fn list_provider_migrations(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        operation_state: Option<KnowledgeEngineProviderMigrationState>,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeEngineProviderMigrationOperation>> {
        self.require_provider_migration_context(context, space_id)?;
        let normalized_page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let page = self
            .runtime
            .knowledge_engine_provider_migration_service()
            .list_operations(ListKnowledgeEngineProviderMigrationOperationsRequest {
                space_id,
                operation_state,
                cursor,
                page_size: Some(normalized_page_size),
            })
            .await
            .map_err(map_provider_migration_error)?;
        let has_more = page.next_cursor.is_some();
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                page.items,
                page.next_cursor,
                has_more,
                normalized_page_size,
            ),
        )
    }

    async fn create_provider_migration(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        request: CreateKnowledgeEngineProviderMigrationOperationRequest,
    ) -> BackendApiResult<KnowledgeEngineProviderMigrationOperation> {
        let actor_id = self.require_provider_migration_context(context, space_id)?;
        self.runtime
            .knowledge_engine_provider_migration_service()
            .create_operation(space_id, &actor_id, request)
            .await
            .map_err(map_provider_migration_error)
    }

    async fn retrieve_provider_migration(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        migration_operation_id: u64,
    ) -> BackendApiResult<KnowledgeEngineProviderMigrationOperation> {
        self.require_provider_migration_context(context, space_id)?;
        let operation = self
            .runtime
            .knowledge_engine_provider_migration_service()
            .get_operation(migration_operation_id)
            .await
            .map_err(map_provider_migration_error)?;
        require_provider_migration_space(&operation, space_id)?;
        Ok(operation)
    }

    async fn rollback_provider_migration(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        migration_operation_id: u64,
        expected_version: u64,
    ) -> BackendApiResult<SdkWorkCommandData> {
        let actor_id = self.require_provider_migration_context(context, space_id)?;
        let service = self.runtime.knowledge_engine_provider_migration_service();
        let existing = service
            .get_operation(migration_operation_id)
            .await
            .map_err(map_provider_migration_error)?;
        require_provider_migration_space(&existing, space_id)?;
        let operation = service
            .request_rollback(migration_operation_id, &actor_id, expected_version)
            .await
            .map_err(map_provider_migration_error)?;
        Ok(provider_command(
            operation.id,
            operation.operation_state.as_str(),
        ))
    }

    async fn retrieve_current_tenant(
        &self,
        context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeTenantStatus> {
        // The summary store is bound to the runtime tenant at construction, so
        // the authenticated tenant must match it; fail closed on mismatch
        // rather than serving another tenant's counts.
        if context.tenant_id != self.runtime.tenant_id() {
            return Err(BackendApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "tenant_id_mismatch",
                "authenticated tenant does not match configured runtime tenant",
            ));
        }
        let summary = self
            .runtime
            .space_store()
            .summarize_tenant_knowledgebase()
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        let quota = crate::tenant_quota_enforcement::load_tenant_quota_status(&self.runtime)
            .await
            .map_err(|error| error.to_backend_api_error())?;
        Ok(KnowledgeTenantStatus {
            tenant_name: None,
            status: KnowledgeTenantStatusEnum::Active,
            space_count: summary.space_count,
            document_count: summary.document_count,
            created_at: summary.created_at,
            quota: Some(quota),
        })
    }

    async fn list_spaces(
        &self,
        context: &KnowledgeBackendRequestContext,
        cursor: Option<String>,
        page_size: Option<u32>,
        scope: Option<sdkwork_knowledgebase_contract::KnowledgeSpaceScope>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeSpace>> {
        let normalized_page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let cursor_id = sdkwork_routes_knowledgebase_backend_api::pagination::parse_u64_cursor(
            cursor.as_deref(),
        )
        .map_err(|_| {
            BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_parameter",
                "cursor must be a valid space id",
            )
        })?;
        let organization_id = self.backend_lane_organization_id(context)?;
        let (items, next_cursor, has_more) = self
            .runtime
            .space_store()
            .list_spaces_page_in_organization(
                Some(organization_id),
                cursor_id,
                normalized_page_size,
                scope,
                None,
                None,
            )
            .await
            .map_err(|error| map_internal(error.to_string()))?;
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                items,
                sdkwork_routes_knowledgebase_backend_api::pagination::encode_opaque_next_cursor(
                    next_cursor,
                ),
                has_more,
                normalized_page_size,
            ),
        )
    }

    async fn create_space(
        &self,
        context: &KnowledgeBackendRequestContext,
        mut request: CreateKnowledgeSpaceRequest,
    ) -> BackendApiResult<KnowledgeSpace> {
        if request.knowledge_mode.is_none() {
            let execution_context = self.provider_execution_context(context, None)?;
            let provider_default = self
                .runtime
                .knowledge_engine_provider_binding_service()
                .get_provider_default(&execution_context)
                .await
                .map_err(|error| map_api_error(error.into()))?;
            request.knowledge_mode = Some(provider_default.knowledge_mode);
        }
        // The authenticated backend operator is the creator and owner of
        // the new space; a body-supplied owner subject is never trusted
        // on the administration surface.
        request.owner_subject_type = Some("user".to_string());
        request.owner_subject_id = context
            .operator_id
            .map(|operator_id| operator_id.to_string());
        let app_context = crate::ports::KnowledgeAppRequestContext {
            tenant_id: context.tenant_id,
            actor_id: context.operator_id,
            organization_id: context.organization_id,
            session_id: None,
            request_id: context.trace_id.clone(),
            trace_id: Some(context.trace_id.clone()),
            idempotency_key: None,
        };
        crate::hosted_access::create_space_with_context(&self.runtime, &app_context, request)
            .await
            .map_err(map_api_error)
    }

    async fn retrieve_space(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
    ) -> BackendApiResult<KnowledgeSpace> {
        let organization_id = self.backend_lane_organization_id(context)?;
        self.runtime
            .space_store()
            .get_space_in_organization(space_id, Some(organization_id))
            .await
            .map_err(map_space_store_error)
    }

    async fn list_space_browser(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        view: KnowledgeBrowserView,
        parent_id: Option<String>,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<KnowledgeBrowserListData> {
        let organization_id = self.backend_lane_organization_id(context)?;
        let space = self
            .runtime
            .space_store()
            .get_space_in_organization(space_id, Some(organization_id))
            .await
            .map_err(map_space_store_error)?;
        let normalized_page_size =
            sdkwork_routes_knowledgebase_backend_api::pagination::normalize_page_size(page_size)
                .map_err(|_| {
                    BackendApiError::new(
                        axum::http::StatusCode::BAD_REQUEST,
                        "invalid_parameter",
                        format!(
                            "page_size must be between 1 and {}",
                            sdkwork_utils_rust::MAX_LIST_PAGE_SIZE
                        ),
                    )
                })?;
        let service = KnowledgeBrowserService::new(
            self.runtime.drive_tree(),
            self.runtime.browser_projection_store(),
        );
        let page = service
            .list(
                &space,
                ListKnowledgeBrowserRequest {
                    space_id,
                    parent_id,
                    view,
                    cursor,
                    page_size: Some(normalized_page_size),
                },
            )
            .await
            .map_err(|error| map_api_error(crate::ApiError::from(error)))?;
        Ok(page.into())
    }

    async fn retrieve_document_content(
        &self,
        _context: &KnowledgeBackendRequestContext,
        document_id: u64,
    ) -> BackendApiResult<KnowledgeDocumentContent> {
        self.runtime
            .read_document_content_markdown(document_id)
            .await
            .map_err(|detail| {
                if detail == "document has no versions"
                    || detail == "document content is not available"
                {
                    BackendApiError::new(
                        axum::http::StatusCode::NOT_FOUND,
                        "document_content_not_available",
                        detail,
                    )
                } else {
                    map_internal(detail)
                }
            })
    }

    async fn list_space_members(
        &self,
        context: &KnowledgeBackendRequestContext,
        space_id: u64,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<sdkwork_utils_rust::SdkWorkPageData<KnowledgeSpaceMember>> {
        let organization_id = self.backend_lane_organization_id(context)?;
        list_space_members_admin_with_runtime(
            &self.runtime,
            organization_id,
            space_id,
            cursor,
            page_size,
        )
        .await
        .map_err(map_api_error)
    }

    async fn export_audit_events(
        &self,
        request: sdkwork_knowledgebase_contract::ExportKnowledgeAuditEventsRequest,
    ) -> BackendApiResult<sdkwork_knowledgebase_contract::KnowledgeAuditEventExport> {
        use sdkwork_knowledgebase_contract::KnowledgeAuditEventItem;
        use sdkwork_utils_rust::is_blank;

        if is_blank(Some(request.actor_id.as_str())) {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_audit_export_request",
                "actor_id is required",
            ));
        }
        let records = self
            .runtime
            .audit_event_store()
            .list_events_by_actor(&request.actor_id, 5_000)
            .await
            .map_err(|error| map_audit_event_store_error(error, "invalid_audit_export_request"))?;
        let items = records
            .into_iter()
            .map(|record| {
                let id = record
                    .uuid
                    .or_else(|| record.id.map(|value| value.to_string()))
                    .filter(|value| !is_blank(Some(value.as_str())))
                    .ok_or_else(|| map_internal("audit event id is missing".to_string()))?;
                let created_at = record
                    .created_at
                    .filter(|value| !is_blank(Some(value.as_str())))
                    .ok_or_else(|| map_internal("audit event created_at is missing".to_string()))?;
                Ok(KnowledgeAuditEventItem {
                    id,
                    event_type: record.event_type,
                    actor_type: record.actor_type,
                    actor_id: record.actor_id,
                    resource_type: record.resource_type,
                    resource_id: record.resource_id.map(|value| value.to_string()),
                    result: record.result,
                    trace_id: record.trace_id.or(record.request_id),
                    created_at,
                })
            })
            .collect::<BackendApiResult<Vec<_>>>()?;
        Ok(sdkwork_knowledgebase_contract::KnowledgeAuditEventExport { items })
    }

    async fn anonymize_audit_subject(
        &self,
        request: sdkwork_knowledgebase_contract::AnonymizeKnowledgeAuditSubjectRequest,
    ) -> BackendApiResult<sdkwork_knowledgebase_contract::AnonymizeKnowledgeAuditSubjectResult>
    {
        use sdkwork_utils_rust::is_blank;

        if is_blank(Some(request.actor_id.as_str())) {
            return Err(BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_audit_anonymize_request",
                "actor_id is required",
            ));
        }
        let anonymized_count = self
            .runtime
            .audit_event_store()
            .anonymize_actor(&request.actor_id)
            .await
            .map_err(|error| {
                map_audit_event_store_error(error, "invalid_audit_anonymize_request")
            })?;
        Ok(
            sdkwork_knowledgebase_contract::AnonymizeKnowledgeAuditSubjectResult {
                anonymized_count,
            },
        )
    }

    async fn create_audit_legal_hold(
        &self,
        request: sdkwork_knowledgebase_contract::CreateKnowledgeAuditLegalHoldRequest,
        created_by: String,
    ) -> BackendApiResult<sdkwork_knowledgebase_contract::KnowledgeAuditLegalHoldItem> {
        use sdkwork_intelligence_knowledgebase_repository_sqlx::CreateKnowledgeAuditLegalHold;

        let hold = self
            .runtime
            .audit_event_store()
            .create_legal_hold(CreateKnowledgeAuditLegalHold {
                subject_type: request.subject_type.as_str().to_string(),
                subject_id: request.subject_id,
                reason: request.reason,
                case_reference: request.case_reference,
                created_by,
            })
            .await
            .map_err(|error| {
                map_audit_event_store_error(error, "invalid_audit_legal_hold_request")
            })?;
        audit_legal_hold_item(hold)
    }

    async fn list_audit_legal_holds(
        &self,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> BackendApiResult<
        sdkwork_utils_rust::SdkWorkPageData<
            sdkwork_knowledgebase_contract::KnowledgeAuditLegalHoldItem,
        >,
    > {
        use sdkwork_routes_knowledgebase_backend_api::pagination;

        let page_size = pagination::normalize_page_size(page_size).map_err(|_| {
            BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_parameter",
                "page_size must be between 1 and 200",
            )
        })?;
        let cursor = parse_backend_cursor(cursor)?;
        let (holds, next_cursor) = self
            .runtime
            .audit_event_store()
            .list_active_legal_holds_page(cursor, page_size)
            .await
            .map_err(|error| {
                map_audit_event_store_error(error, "invalid_audit_legal_hold_request")
            })?;
        let has_more = next_cursor.is_some();
        let items = holds
            .into_iter()
            .map(audit_legal_hold_item)
            .collect::<BackendApiResult<Vec<_>>>()?;
        Ok(pagination::cursor_page_data(
            items,
            pagination::encode_opaque_next_cursor(next_cursor.map(|value| value.to_string())),
            has_more,
            page_size,
        ))
    }

    async fn release_audit_legal_hold(
        &self,
        hold_id: u64,
        released_by: String,
    ) -> BackendApiResult<sdkwork_knowledgebase_contract::KnowledgeAuditLegalHoldItem> {
        let hold = self
            .runtime
            .audit_event_store()
            .release_legal_hold(hold_id, &released_by)
            .await
            .map_err(|error| {
                map_audit_event_store_error(error, "invalid_audit_legal_hold_request")
            })?;
        audit_legal_hold_item(hold)
    }
}

fn audit_legal_hold_item(
    hold: sdkwork_intelligence_knowledgebase_repository_sqlx::KnowledgeAuditLegalHold,
) -> BackendApiResult<sdkwork_knowledgebase_contract::KnowledgeAuditLegalHoldItem> {
    use sdkwork_knowledgebase_contract::{
        KnowledgeAuditLegalHoldItem, KnowledgeAuditLegalHoldStatus,
        KnowledgeAuditLegalHoldSubjectType,
    };

    let subject_type = match hold.subject_type.as_str() {
        "actor" => KnowledgeAuditLegalHoldSubjectType::Actor,
        "resource" => KnowledgeAuditLegalHoldSubjectType::Resource,
        other => {
            return Err(BackendApiError::sanitized_internal(
                "knowledgebase_store_failed",
                format!("unknown audit legal hold subject type: {other}"),
            ));
        }
    };
    Ok(KnowledgeAuditLegalHoldItem {
        hold_id: hold.hold_id,
        uuid: hold.uuid,
        subject_type,
        subject_id: hold.subject_id,
        reason: hold.reason,
        case_reference: hold.case_reference,
        status: KnowledgeAuditLegalHoldStatus::from_persisted(hold.status),
        created_by: hold.created_by,
        released_by: hold.released_by,
        released_at: hold.released_at,
        created_at: hold.created_at,
    })
}

fn parse_backend_cursor(cursor: Option<String>) -> BackendApiResult<Option<u64>> {
    sdkwork_routes_knowledgebase_backend_api::pagination::parse_u64_cursor(cursor.as_deref())
        .map_err(|_| {
            BackendApiError::new(
                axum::http::StatusCode::BAD_REQUEST,
                "invalid_parameter",
                "cursor must be a valid cursor token",
            )
        })
}

fn map_space_store_error(error: KnowledgeSpaceStoreError) -> BackendApiError {
    match error {
        KnowledgeSpaceStoreError::NotFound(detail) => BackendApiError::new(
            axum::http::StatusCode::NOT_FOUND,
            "knowledge_space_not_found",
            detail,
        ),
        KnowledgeSpaceStoreError::Conflict(detail) => BackendApiError::new(
            axum::http::StatusCode::CONFLICT,
            "knowledge_space_conflict",
            detail,
        ),
        KnowledgeSpaceStoreError::Internal(detail) => map_internal(detail),
    }
}

fn map_internal(detail: String) -> BackendApiError {
    BackendApiError::new(
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        "knowledgebase_store_failed",
        detail,
    )
}

fn map_audit_event_store_error(
    error: KnowledgeAuditEventStoreError,
    invalid_request_code: &'static str,
) -> BackendApiError {
    match error {
        KnowledgeAuditEventStoreError::InvalidRequest(detail) => BackendApiError::new(
            axum::http::StatusCode::BAD_REQUEST,
            invalid_request_code,
            detail,
        ),
        KnowledgeAuditEventStoreError::ExportLimitExceeded { max_events } => BackendApiError::new(
            axum::http::StatusCode::PAYLOAD_TOO_LARGE,
            "audit_export_limit_exceeded",
            format!(
                "audit export exceeds {max_events} events; use an approved paginated or asynchronous export workflow"
            ),
        ),
        KnowledgeAuditEventStoreError::NotFound(detail) => BackendApiError::new(
            axum::http::StatusCode::NOT_FOUND,
            "audit_legal_hold_not_found",
            detail,
        ),
        KnowledgeAuditEventStoreError::Conflict(detail) => BackendApiError::new(
            axum::http::StatusCode::CONFLICT,
            "audit_legal_hold_conflict",
            detail,
        ),
        internal_error => BackendApiError::sanitized_internal(
            "knowledgebase_store_failed",
            internal_error.to_string(),
        ),
    }
}

fn provider_command(resource_id: u64, status: &str) -> SdkWorkCommandData {
    SdkWorkCommandData {
        accepted: true,
        resource_id: Some(resource_id.to_string()),
        status: Some(status.to_string()),
    }
}

fn require_provider_migration_space(
    operation: &KnowledgeEngineProviderMigrationOperation,
    space_id: u64,
) -> BackendApiResult<()> {
    if operation.space_id != space_id {
        return Err(BackendApiError::new(
            axum::http::StatusCode::NOT_FOUND,
            "provider_migration_not_found",
            "Provider migration operation was not found in the requested space",
        ));
    }
    Ok(())
}

fn map_provider_migration_error(
    error: sdkwork_intelligence_knowledgebase_service::provider_migration::ProviderMigrationServiceError,
) -> BackendApiError {
    use sdkwork_intelligence_knowledgebase_service::ports::{
        knowledge_provider_binding_store::KnowledgeEngineProviderBindingStoreError,
        knowledge_provider_migration_store::KnowledgeEngineProviderMigrationStoreError,
    };
    use sdkwork_intelligence_knowledgebase_service::provider_migration::ProviderMigrationServiceError;

    let status = match &error {
        ProviderMigrationServiceError::InvalidRequest(_)
        | ProviderMigrationServiceError::InvalidCheckpoint(_)
        | ProviderMigrationServiceError::MigrationStore(
            KnowledgeEngineProviderMigrationStoreError::InvalidRequest(_),
        )
        | ProviderMigrationServiceError::BindingStore(
            KnowledgeEngineProviderBindingStoreError::InvalidRequest(_),
        ) => axum::http::StatusCode::BAD_REQUEST,
        ProviderMigrationServiceError::MigrationStore(
            KnowledgeEngineProviderMigrationStoreError::NotFound(_),
        )
        | ProviderMigrationServiceError::BindingStore(
            KnowledgeEngineProviderBindingStoreError::NotFound(_),
        ) => axum::http::StatusCode::NOT_FOUND,
        ProviderMigrationServiceError::InvalidLifecycle(_)
        | ProviderMigrationServiceError::MigrationStore(
            KnowledgeEngineProviderMigrationStoreError::Conflict(_)
            | KnowledgeEngineProviderMigrationStoreError::InvalidLifecycle(_)
            | KnowledgeEngineProviderMigrationStoreError::ClaimLost(_),
        )
        | ProviderMigrationServiceError::BindingStore(
            KnowledgeEngineProviderBindingStoreError::Conflict(_)
            | KnowledgeEngineProviderBindingStoreError::InvalidLifecycle(_)
            | KnowledgeEngineProviderBindingStoreError::CredentialUnavailable(_),
        ) => axum::http::StatusCode::CONFLICT,
        ProviderMigrationServiceError::MigrationStore(
            KnowledgeEngineProviderMigrationStoreError::Internal(_),
        )
        | ProviderMigrationServiceError::BindingStore(
            KnowledgeEngineProviderBindingStoreError::Internal(_),
        )
        | ProviderMigrationServiceError::Internal(_)
        | ProviderMigrationServiceError::Audit(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
    };
    BackendApiError::new(status, "provider_migration_failed", error.to_string())
}

fn map_api_error(error: crate::ApiError) -> BackendApiError {
    error.to_backend_api_error()
}

fn map_okf_concept(
    error: sdkwork_intelligence_knowledgebase_service::ports::knowledge_okf_concept_store::KnowledgeOkfConceptStoreError,
) -> BackendApiError {
    use sdkwork_intelligence_knowledgebase_service::ports::knowledge_okf_concept_store::KnowledgeOkfConceptStoreError;
    match error {
        KnowledgeOkfConceptStoreError::NotFound(detail) => BackendApiError::new(
            axum::http::StatusCode::NOT_FOUND,
            "okf_concept_not_found",
            detail,
        ),
        other => map_internal(other.to_string()),
    }
}

#[cfg(test)]
mod organization_scope_tests {
    use super::request_backend_organization_id;
    use sdkwork_routes_knowledgebase_backend_api::KnowledgeBackendRequestContext;

    #[test]
    fn tenant_level_request_uses_zero_not_a_deployment_organization() {
        let context = |organization_id| KnowledgeBackendRequestContext {
            tenant_id: 100_001,
            operator_id: Some(42),
            organization_id,
            permission_scope: Vec::new(),
            trace_id: "scope-test".to_string(),
        };
        assert_eq!(request_backend_organization_id(&context(None)), 0);
        assert_eq!(request_backend_organization_id(&context(Some(0))), 0);
        assert_eq!(
            request_backend_organization_id(&context(Some(200_001))),
            200_001
        );
    }
}

fn map_retrieval(
    error: sdkwork_intelligence_knowledgebase_service::retrieval::KnowledgeRetrievalServiceError,
) -> BackendApiError {
    use sdkwork_intelligence_knowledgebase_service::ports::knowledge_retrieval_trace_store::KnowledgeRetrievalTraceStoreError;
    match error {
        sdkwork_intelligence_knowledgebase_service::retrieval::KnowledgeRetrievalServiceError::InvalidRequest(detail) => {
            BackendApiError::new(axum::http::StatusCode::BAD_REQUEST, "invalid_retrieval_request", detail)
        }
        sdkwork_intelligence_knowledgebase_service::retrieval::KnowledgeRetrievalServiceError::TraceStore(
            KnowledgeRetrievalTraceStoreError::NotFound(trace_id),
        ) => BackendApiError::new(
            axum::http::StatusCode::NOT_FOUND,
            "retrieval_trace_not_found",
            format!("knowledge retrieval trace not found: {trace_id}"),
        ),
        sdkwork_intelligence_knowledgebase_service::retrieval::KnowledgeRetrievalServiceError::TraceStore(
            KnowledgeRetrievalTraceStoreError::Internal(detail),
        ) => map_internal(detail),
        other => map_internal(other.to_string()),
    }
}
