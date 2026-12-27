use async_trait::async_trait;
use sdkwork_knowledgebase_contract::provider_binding::{
    KnowledgeEngineProviderBinding, KnowledgeEngineProviderBindingState,
    KnowledgeEngineProviderCatalog, KnowledgeSpaceProviderSelection,
    UpdateKnowledgeSpaceProviderRequest,
};
use sdkwork_knowledgebase_contract::{
    IngestionJob, KnowledgeBrowserListData, KnowledgeContextPack, KnowledgeContextPackRequest,
    KnowledgeDocument, KnowledgeDocumentContent, KnowledgeDocumentVersion, KnowledgeIngestRequest,
    KnowledgeRetrievalRequest, KnowledgeRetrievalResult, KnowledgeSpace, KnowledgeSpaceCategory,
    KnowledgeSpaceScope, ListKnowledgeBrowserRequest,
};
use sdkwork_knowledgebase_mcp_service::KnowledgeMcpBackend;
use sdkwork_utils_rust::SdkWorkPageData;
use std::sync::Arc;

use crate::{ApiError, ApiResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeOpenApiRequestContext {
    pub api_key_id: String,
    pub tenant_id: u64,
    pub actor_id: Option<u64>,
    pub organization_id: Option<u64>,
    pub request_id: String,
    pub trace_id: Option<String>,
    pub idempotency_key: Option<String>,
    /// Permission codes resolved by the server from the verified principal.
    pub permission_scope: Vec<String>,
}

#[async_trait]
pub trait KnowledgeOpenApi: Send + Sync + 'static {
    /// Optional MCP protocol adapter backed by this same Knowledgebase service.
    fn knowledge_mcp_backend(&self) -> Option<Arc<dyn KnowledgeMcpBackend>> {
        None
    }

    async fn list_spaces(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _cursor: Option<String>,
        _page_size: Option<u32>,
        _scope: Option<KnowledgeSpaceScope>,
        _category: Option<KnowledgeSpaceCategory>,
    ) -> ApiResult<SdkWorkPageData<KnowledgeSpace>> {
        Err(ApiError::unsupported_operation("spaces.list"))
    }

    async fn retrieve_space(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _space_id: u64,
    ) -> ApiResult<KnowledgeSpace> {
        Err(ApiError::unsupported_operation("spaces.retrieve"))
    }

    async fn list_document_versions(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _document_id: u64,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> ApiResult<SdkWorkPageData<KnowledgeDocumentVersion>> {
        Err(ApiError::unsupported_operation("documents.versions.list"))
    }

    async fn retrieve_document_content(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _document_id: u64,
    ) -> ApiResult<KnowledgeDocumentContent> {
        Err(ApiError::unsupported_operation("documents.content.list"))
    }

    async fn retrieve_provider_catalog(
        &self,
        _context: KnowledgeOpenApiRequestContext,
    ) -> ApiResult<KnowledgeEngineProviderCatalog> {
        Err(ApiError::unsupported_operation("providerCatalog.retrieve"))
    }

    async fn list_space_provider_bindings(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _space_id: u64,
        _lifecycle_state: Option<KnowledgeEngineProviderBindingState>,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> ApiResult<SdkWorkPageData<KnowledgeEngineProviderBinding>> {
        Err(ApiError::unsupported_operation(
            "spaces.providerBindings.list",
        ))
    }

    async fn switch_space_provider(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _space_id: u64,
        _request: UpdateKnowledgeSpaceProviderRequest,
    ) -> ApiResult<KnowledgeSpaceProviderSelection> {
        Err(ApiError::unsupported_operation("spaces.provider.update"))
    }

    async fn create_retrieval(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _request: KnowledgeRetrievalRequest,
    ) -> ApiResult<KnowledgeRetrievalResult> {
        Err(ApiError::unsupported_operation("retrievals.create"))
    }

    async fn retrieve_retrieval(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _retrieval_id: u64,
    ) -> ApiResult<KnowledgeRetrievalResult> {
        Err(ApiError::unsupported_operation("retrievals.retrieve"))
    }

    async fn create_context_pack(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _request: KnowledgeContextPackRequest,
    ) -> ApiResult<KnowledgeContextPack> {
        Err(ApiError::unsupported_operation("contextPacks.create"))
    }

    async fn create_ingest(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _request: KnowledgeIngestRequest,
    ) -> ApiResult<IngestionJob> {
        Err(ApiError::unsupported_operation("ingests.create"))
    }

    async fn retrieve_ingest(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _ingest_id: u64,
    ) -> ApiResult<IngestionJob> {
        Err(ApiError::unsupported_operation("ingests.retrieve"))
    }

    async fn list_documents(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _space_id: u64,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> ApiResult<SdkWorkPageData<KnowledgeDocument>> {
        Err(ApiError::unsupported_operation("documents.list"))
    }

    async fn retrieve_document(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _document_id: u64,
    ) -> ApiResult<KnowledgeDocument> {
        Err(ApiError::unsupported_operation("documents.retrieve"))
    }

    async fn list_browser(
        &self,
        _context: KnowledgeOpenApiRequestContext,
        _request: ListKnowledgeBrowserRequest,
    ) -> ApiResult<KnowledgeBrowserListData> {
        Err(ApiError::unsupported_operation("spaces.browser.list"))
    }
}
