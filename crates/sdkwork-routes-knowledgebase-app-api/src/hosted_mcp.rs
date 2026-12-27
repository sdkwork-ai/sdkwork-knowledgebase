use async_trait::async_trait;
use sdkwork_knowledgebase_contract::{
    IngestionJob, KnowledgeContextPack, KnowledgeContextPackRequest, KnowledgeDocument,
    KnowledgeDocumentContent, KnowledgeIngestRequest, KnowledgeRetrievalRequest,
    KnowledgeRetrievalResult, KnowledgeSpace,
};
use sdkwork_knowledgebase_mcp_service::{
    KnowledgeMcpBackend, KnowledgeMcpBackendError, KnowledgeMcpRequestContext,
};
use sdkwork_routes_knowledgebase_open_api::{
    ApiError as OpenApiError, KnowledgeOpenApi, KnowledgeOpenApiRequestContext,
};
use sdkwork_utils_rust::SdkWorkPageData;

use crate::hosted_open::HostedOpenApi;

/// Bridges MCP tool calls into the same provider-neutral service methods used
/// by the public Open API. The verified MCP context is converted without
/// accepting any caller-supplied tenant, organization, or credential field.
#[derive(Clone)]
pub(crate) struct HostedKnowledgeMcpBackend {
    api: HostedOpenApi,
}

impl HostedKnowledgeMcpBackend {
    pub fn new(api: HostedOpenApi) -> Self {
        Self { api }
    }

    fn open_context(context: KnowledgeMcpRequestContext) -> KnowledgeOpenApiRequestContext {
        KnowledgeOpenApiRequestContext {
            api_key_id: context.credential_id,
            tenant_id: context.tenant_id,
            actor_id: context.actor_id,
            organization_id: context.organization_id,
            request_id: context.request_id,
            trace_id: context.trace_id,
            idempotency_key: context.idempotency_key,
            permission_scope: context.permission_scope,
        }
    }

    fn map_error(error: OpenApiError) -> KnowledgeMcpBackendError {
        let message = if error.status_code().is_server_error() {
            "Knowledgebase service is temporarily unavailable. Please try again later.".to_string()
        } else {
            error.detail().to_string()
        };
        KnowledgeMcpBackendError::new(error.code().to_string(), message)
    }
}

#[async_trait]
impl KnowledgeMcpBackend for HostedKnowledgeMcpBackend {
    async fn list_spaces(
        &self,
        context: KnowledgeMcpRequestContext,
        cursor: Option<String>,
        page_size: Option<u32>,
        category: Option<sdkwork_knowledgebase_contract::KnowledgeSpaceCategory>,
    ) -> Result<SdkWorkPageData<KnowledgeSpace>, KnowledgeMcpBackendError> {
        self.api
            .list_spaces(Self::open_context(context), cursor, page_size, None, category)
            .await
            .map_err(Self::map_error)
    }

    async fn list_documents(
        &self,
        context: KnowledgeMcpRequestContext,
        space_id: u64,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> Result<SdkWorkPageData<KnowledgeDocument>, KnowledgeMcpBackendError> {
        self.api
            .list_documents(Self::open_context(context), space_id, cursor, page_size)
            .await
            .map_err(Self::map_error)
    }

    async fn retrieve_document(
        &self,
        context: KnowledgeMcpRequestContext,
        document_id: u64,
    ) -> Result<KnowledgeDocument, KnowledgeMcpBackendError> {
        self.api
            .retrieve_document(Self::open_context(context), document_id)
            .await
            .map_err(Self::map_error)
    }

    async fn retrieve_document_content(
        &self,
        context: KnowledgeMcpRequestContext,
        document_id: u64,
    ) -> Result<KnowledgeDocumentContent, KnowledgeMcpBackendError> {
        self.api
            .retrieve_document_content(Self::open_context(context), document_id)
            .await
            .map_err(Self::map_error)
    }

    async fn create_retrieval(
        &self,
        context: KnowledgeMcpRequestContext,
        request: KnowledgeRetrievalRequest,
    ) -> Result<KnowledgeRetrievalResult, KnowledgeMcpBackendError> {
        self.api
            .create_retrieval(Self::open_context(context), request)
            .await
            .map_err(Self::map_error)
    }

    async fn create_context_pack(
        &self,
        context: KnowledgeMcpRequestContext,
        request: KnowledgeContextPackRequest,
    ) -> Result<KnowledgeContextPack, KnowledgeMcpBackendError> {
        self.api
            .create_context_pack(Self::open_context(context), request)
            .await
            .map_err(Self::map_error)
    }

    async fn create_ingest(
        &self,
        context: KnowledgeMcpRequestContext,
        request: KnowledgeIngestRequest,
    ) -> Result<IngestionJob, KnowledgeMcpBackendError> {
        self.api
            .create_ingest(Self::open_context(context), request)
            .await
            .map_err(Self::map_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;

    #[test]
    fn verified_mcp_identity_is_preserved_without_client_override_fields() {
        let context = KnowledgeMcpRequestContext {
            credential_id: "credential-7".to_string(),
            tenant_id: 100001,
            actor_id: Some(30001),
            organization_id: Some(100),
            request_id: "request-7".to_string(),
            trace_id: Some("trace-7".to_string()),
            idempotency_key: Some("idem-7".to_string()),
            permission_scope: vec![
                "knowledge.mcp.use".to_string(),
                "knowledge.documents.read".to_string(),
            ],
        };
        let open = HostedKnowledgeMcpBackend::open_context(context);
        assert_eq!(open.api_key_id, "credential-7");
        assert_eq!(open.tenant_id, 100001);
        assert_eq!(open.actor_id, Some(30001));
        assert_eq!(open.organization_id, Some(100));
        assert_eq!(open.request_id, "request-7");
        assert_eq!(open.trace_id.as_deref(), Some("trace-7"));
        assert_eq!(open.idempotency_key.as_deref(), Some("idem-7"));
        assert_eq!(
            open.permission_scope,
            vec![
                "knowledge.mcp.use".to_string(),
                "knowledge.documents.read".to_string()
            ]
        );
    }

    #[test]
    fn internal_backend_errors_are_sanitized_before_reaching_mcp_clients() {
        let error = HostedKnowledgeMcpBackend::map_error(OpenApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "knowledge_store_failed",
            "postgres password=secret",
        ));
        assert_eq!(error.code(), "knowledge_store_failed");
        assert!(!error.message().contains("postgres"));
        assert!(!error.message().contains("secret"));
    }
}
