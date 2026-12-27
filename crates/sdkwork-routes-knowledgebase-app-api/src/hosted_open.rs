use async_trait::async_trait;
use sdkwork_knowledgebase_contract::provider_binding::{
    KnowledgeEngineProviderBinding, KnowledgeEngineProviderBindingState,
    KnowledgeEngineProviderCatalog, KnowledgeSpaceProviderSelection,
    UpdateKnowledgeSpaceProviderRequest,
};
use sdkwork_knowledgebase_contract::{
    IngestionJob, KnowledgeBrowserListData, KnowledgeContextPack, KnowledgeContextPackRequest,
    KnowledgeDocument, KnowledgeDocumentContent, KnowledgeIngestRequest, KnowledgeRetrievalRequest,
    KnowledgeRetrievalResult, KnowledgeSpace, ListKnowledgeBrowserRequest,
};
use sdkwork_knowledgebase_mcp_service::KnowledgeMcpBackend;
use sdkwork_routes_knowledgebase_open_api::{
    ApiError as OpenApiError, ApiResult as OpenApiResult, KnowledgeOpenApi,
    KnowledgeOpenApiRequestContext,
};

use crate::{
    hosted::{
        HostedBrowserService, HostedDocumentService, HostedIngestService, HostedSpaceService,
    },
    hosted_provider::HostedProviderService,
    runtime::{HostedRetrievalService, KnowledgebaseRuntime},
    ApiError, KnowledgeAppRequestContext, KnowledgeBrowserApi, KnowledgeDocumentAppService,
    KnowledgeIngestAppService, KnowledgeRetrievalAppService, KnowledgeSpaceAppService,
};
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct HostedOpenApi {
    runtime: KnowledgebaseRuntime,
    retrieval: HostedRetrievalService,
    ingest: HostedIngestService,
    document: HostedDocumentService,
    browser: HostedBrowserService,
    space: HostedSpaceService,
    provider: HostedProviderService,
}

impl HostedOpenApi {
    pub fn new(runtime: KnowledgebaseRuntime) -> Self {
        Self {
            retrieval: HostedRetrievalService::new(runtime.clone()),
            ingest: HostedIngestService::new(runtime.clone()),
            document: HostedDocumentService::new(runtime.clone()),
            browser: HostedBrowserService::new(runtime.clone()),
            space: HostedSpaceService::new(runtime.clone()),
            provider: HostedProviderService::new(runtime.clone()),
            runtime,
        }
    }

    fn ensure_tenant(&self, context: &KnowledgeOpenApiRequestContext) -> Result<(), OpenApiError> {
        if context.tenant_id != self.runtime.tenant_id() {
            return Err(OpenApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "tenant_id_mismatch",
                "authenticated tenant does not match configured runtime tenant",
            ));
        }
        Ok(())
    }

    fn app_context(context: &KnowledgeOpenApiRequestContext) -> KnowledgeAppRequestContext {
        KnowledgeAppRequestContext {
            tenant_id: context.tenant_id,
            actor_id: context.actor_id,
            organization_id: context.organization_id,
            session_id: None,
            request_id: context.request_id.clone(),
            trace_id: context.trace_id.clone(),
            idempotency_key: context.idempotency_key.clone(),
        }
    }

    fn map_error<T>(result: Result<T, ApiError>) -> OpenApiResult<T> {
        result.map_err(|error| error.to_open_api_error())
    }

    fn ensure_provider_management(
        &self,
        context: &KnowledgeOpenApiRequestContext,
    ) -> Result<(), OpenApiError> {
        let allowed = context
            .permission_scope
            .iter()
            .any(|permission| permission == "knowledge.platform.manage" || permission == "*");
        if !allowed {
            return Err(OpenApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "provider_management_permission_required",
                "knowledge.platform.manage permission is required",
            ));
        }
        if context.actor_id.is_none() {
            return Err(OpenApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "provider_management_actor_required",
                "an attributable actor is required for Provider management",
            ));
        }
        Ok(())
    }
}

#[async_trait]
impl KnowledgeOpenApi for HostedOpenApi {
    fn knowledge_mcp_backend(&self) -> Option<Arc<dyn KnowledgeMcpBackend>> {
        Some(Arc::new(crate::hosted_mcp::HostedKnowledgeMcpBackend::new(
            self.clone(),
        )))
    }

    async fn list_spaces(
        &self,
        context: KnowledgeOpenApiRequestContext,
        cursor: Option<String>,
        page_size: Option<u32>,
        scope: Option<sdkwork_knowledgebase_contract::KnowledgeSpaceScope>,
        category: Option<sdkwork_knowledgebase_contract::KnowledgeSpaceCategory>,
    ) -> OpenApiResult<sdkwork_utils_rust::SdkWorkPageData<KnowledgeSpace>> {
        self.ensure_tenant(&context)?;
        Self::map_error(
            self.space
                .list_spaces(Self::app_context(&context), cursor, page_size, scope, category)
                .await,
        )
    }

    async fn retrieve_document_content(
        &self,
        context: KnowledgeOpenApiRequestContext,
        document_id: u64,
    ) -> OpenApiResult<KnowledgeDocumentContent> {
        self.ensure_tenant(&context)?;
        Self::map_error(
            self.document
                .retrieve_document_content(Self::app_context(&context), document_id)
                .await,
        )
    }

    async fn retrieve_provider_catalog(
        &self,
        context: KnowledgeOpenApiRequestContext,
    ) -> OpenApiResult<KnowledgeEngineProviderCatalog> {
        self.ensure_tenant(&context)?;
        self.ensure_provider_management(&context)?;
        Self::map_error(
            self.provider
                .provider_catalog(Self::app_context(&context))
                .await,
        )
    }

    async fn retrieve_space(
        &self,
        context: KnowledgeOpenApiRequestContext,
        space_id: u64,
    ) -> OpenApiResult<KnowledgeSpace> {
        self.ensure_tenant(&context)?;
        Self::map_error(
            self.space
                .retrieve_space(Self::app_context(&context), space_id)
                .await,
        )
    }

    async fn list_document_versions(
        &self,
        context: KnowledgeOpenApiRequestContext,
        document_id: u64,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> OpenApiResult<
        sdkwork_utils_rust::SdkWorkPageData<
            sdkwork_knowledgebase_contract::KnowledgeDocumentVersion,
        >,
    > {
        self.ensure_tenant(&context)?;
        Self::map_error(
            self.document
                .list_document_versions(Self::app_context(&context), document_id, cursor, page_size)
                .await,
        )
    }

    async fn list_space_provider_bindings(
        &self,
        context: KnowledgeOpenApiRequestContext,
        space_id: u64,
        lifecycle_state: Option<KnowledgeEngineProviderBindingState>,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> OpenApiResult<sdkwork_utils_rust::SdkWorkPageData<KnowledgeEngineProviderBinding>> {
        self.ensure_tenant(&context)?;
        self.ensure_provider_management(&context)?;
        Self::map_error(
            self.provider
                .list_space_provider_bindings_privileged(
                    Self::app_context(&context),
                    space_id,
                    lifecycle_state,
                    cursor,
                    page_size,
                )
                .await,
        )
    }

    async fn switch_space_provider(
        &self,
        context: KnowledgeOpenApiRequestContext,
        space_id: u64,
        request: UpdateKnowledgeSpaceProviderRequest,
    ) -> OpenApiResult<KnowledgeSpaceProviderSelection> {
        self.ensure_tenant(&context)?;
        self.ensure_provider_management(&context)?;
        Self::map_error(
            self.provider
                .switch_space_provider_privileged(Self::app_context(&context), space_id, request)
                .await,
        )
    }

    async fn create_retrieval(
        &self,
        context: KnowledgeOpenApiRequestContext,
        request: KnowledgeRetrievalRequest,
    ) -> OpenApiResult<KnowledgeRetrievalResult> {
        self.ensure_tenant(&context)?;
        let app_context = Self::app_context(&context);
        Self::map_error(
            self.retrieval
                .retrieve(
                    app_context,
                    request
                        .with_tenant_id(context.tenant_id)
                        .with_actor_id(context.actor_id),
                )
                .await,
        )
    }

    async fn retrieve_retrieval(
        &self,
        context: KnowledgeOpenApiRequestContext,
        retrieval_id: u64,
    ) -> OpenApiResult<KnowledgeRetrievalResult> {
        self.ensure_tenant(&context)?;
        Self::map_error(
            self.retrieval
                .retrieve_retrieval(Self::app_context(&context), retrieval_id)
                .await,
        )
    }

    async fn create_context_pack(
        &self,
        context: KnowledgeOpenApiRequestContext,
        request: KnowledgeContextPackRequest,
    ) -> OpenApiResult<KnowledgeContextPack> {
        self.ensure_tenant(&context)?;
        let app_context = Self::app_context(&context);
        Self::map_error(
            self.retrieval
                .create_context_pack(
                    app_context,
                    request
                        .with_tenant_id(context.tenant_id)
                        .with_actor_id(context.actor_id),
                )
                .await,
        )
    }

    async fn create_ingest(
        &self,
        context: KnowledgeOpenApiRequestContext,
        request: KnowledgeIngestRequest,
    ) -> OpenApiResult<IngestionJob> {
        self.ensure_tenant(&context)?;
        Self::map_error(
            self.ingest
                .create_ingest(Self::app_context(&context), request)
                .await,
        )
    }

    async fn retrieve_ingest(
        &self,
        context: KnowledgeOpenApiRequestContext,
        ingest_id: u64,
    ) -> OpenApiResult<IngestionJob> {
        self.ensure_tenant(&context)?;
        Self::map_error(
            self.ingest
                .retrieve_ingest(Self::app_context(&context), ingest_id)
                .await,
        )
    }

    async fn list_documents(
        &self,
        context: KnowledgeOpenApiRequestContext,
        space_id: u64,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> OpenApiResult<sdkwork_utils_rust::SdkWorkPageData<KnowledgeDocument>> {
        self.ensure_tenant(&context)?;
        self.document
            .list_documents(Self::app_context(&context), space_id, cursor, page_size)
            .await
            .map_err(|error| error.to_open_api_error())
    }

    async fn retrieve_document(
        &self,
        context: KnowledgeOpenApiRequestContext,
        document_id: u64,
    ) -> OpenApiResult<KnowledgeDocument> {
        self.ensure_tenant(&context)?;
        Self::map_error(
            self.document
                .retrieve_document(Self::app_context(&context), document_id)
                .await,
        )
    }

    async fn list_browser(
        &self,
        context: KnowledgeOpenApiRequestContext,
        request: ListKnowledgeBrowserRequest,
    ) -> OpenApiResult<KnowledgeBrowserListData> {
        self.ensure_tenant(&context)?;
        Self::map_error(
            self.browser
                .list_browser(Self::app_context(&context), request)
                .await,
        )
    }
}
