use async_trait::async_trait;
use sdkwork_knowledgebase_contract::{
    IngestionJob, KnowledgeContextPack, KnowledgeContextPackRequest, KnowledgeDocument,
    KnowledgeDocumentContent, KnowledgeIngestRequest, KnowledgeRetrievalRequest,
    KnowledgeRetrievalResult, KnowledgeSpace, KnowledgeSpaceCategory,
};
use sdkwork_utils_rust::SdkWorkPageData;

use crate::KnowledgeMcpRequestContext;

/// A safe, client-visible backend failure.
///
/// Adapters map internal/upstream errors to a stable code and sanitized
/// message; credentials, SQL, and upstream response bodies never belong here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeMcpBackendError {
    code: String,
    message: String,
}

impl KnowledgeMcpBackendError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

/// Provider-neutral Knowledgebase operations exposed to MCP tools.
///
/// Implementations receive the fully server-resolved request context and
/// remain responsible for tenant/organization scoping and per-space ACLs.
#[async_trait]
pub trait KnowledgeMcpBackend: Send + Sync + 'static {
    async fn list_spaces(
        &self,
        context: KnowledgeMcpRequestContext,
        cursor: Option<String>,
        page_size: Option<u32>,
        category: Option<KnowledgeSpaceCategory>,
    ) -> Result<SdkWorkPageData<KnowledgeSpace>, KnowledgeMcpBackendError>;

    async fn list_documents(
        &self,
        context: KnowledgeMcpRequestContext,
        space_id: u64,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> Result<SdkWorkPageData<KnowledgeDocument>, KnowledgeMcpBackendError>;

    async fn retrieve_document(
        &self,
        context: KnowledgeMcpRequestContext,
        document_id: u64,
    ) -> Result<KnowledgeDocument, KnowledgeMcpBackendError>;

    async fn retrieve_document_content(
        &self,
        context: KnowledgeMcpRequestContext,
        document_id: u64,
    ) -> Result<KnowledgeDocumentContent, KnowledgeMcpBackendError>;

    async fn create_retrieval(
        &self,
        context: KnowledgeMcpRequestContext,
        request: KnowledgeRetrievalRequest,
    ) -> Result<KnowledgeRetrievalResult, KnowledgeMcpBackendError>;

    async fn create_context_pack(
        &self,
        context: KnowledgeMcpRequestContext,
        request: KnowledgeContextPackRequest,
    ) -> Result<KnowledgeContextPack, KnowledgeMcpBackendError>;

    async fn create_ingest(
        &self,
        context: KnowledgeMcpRequestContext,
        request: KnowledgeIngestRequest,
    ) -> Result<IngestionJob, KnowledgeMcpBackendError>;
}
