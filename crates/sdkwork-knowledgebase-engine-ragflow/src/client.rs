//! RAGFlow retrieval HTTP client (adapter-local; handlers must not call RAGFlow directly).

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineDocumentSyncRequest,
    KnowledgeEngineDocumentSyncResult, KnowledgeEngineError, KnowledgeEngineSearchHit,
    KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    engine_provider_error, optional_bearer_token, ProviderErrorCategory, ProviderExecutionContext,
    ProviderHttpRequest, ProviderOperation, ProviderRuntime,
};
use sdkwork_open_ragflow::{
    chunk_url, create_chunk_body, create_chunk_url, create_document_body, create_document_url,
    dataset_health_url, parse_chunk_detail, parse_envelope, parse_remote_document_id,
    parse_retrieval_chunks, retrieval_body, retrieval_url, RagflowHit,
};
use serde_json::Value;

use crate::config::RagflowConnectorConfig;
use crate::RAGFLOW_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct RagflowApiClient {
    config: RagflowConnectorConfig,
    http: ProviderRuntime,
}

impl RagflowApiClient {
    pub fn new(config: RagflowConnectorConfig) -> Result<Self, KnowledgeEngineError> {
        let http = ProviderRuntime::for_base_url_with_private_targets(
            &config.base_url,
            config.allow_private_network,
        )
        .map_err(KnowledgeEngineError::from)?;
        Ok(Self { config, http })
    }

    fn bearer_token(&self) -> Option<&str> {
        optional_bearer_token(Some(self.config.api_key.as_str()))
    }

    fn health_context(&self) -> ProviderExecutionContext {
        ProviderExecutionContext::for_system_health(RAGFLOW_IMPLEMENTATION_ID)
    }

    pub async fn connector_health(&self, dataset_id: &str) -> Result<(), KnowledgeEngineError> {
        let url = dataset_health_url(&self.config.base_url, dataset_id)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = ProviderHttpRequest::new(ProviderOperation::Health, Method::GET, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(&self.health_context(), request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let envelope = parse_envelope(&payload).map_err(ragflow_response_error)?;

        if envelope.code != 0 {
            // Raw engine error text is diagnostic-only and must not reach API errors.
            let detail = envelope.message.unwrap_or_default();
            tracing::warn!(implementation_id = RAGFLOW_IMPLEMENTATION_ID, error = %detail, "engine request failed");
            return Err(engine_provider_error(
                ProviderOperation::Health,
                RAGFLOW_IMPLEMENTATION_ID,
                ProviderErrorCategory::InvalidResponse,
                "ragflow rejected the request",
            ));
        }

        Ok(())
    }

    pub async fn retrieve(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        dataset_id: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let url = retrieval_url(&self.config.base_url);
        let request = ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .json(&retrieval_body(query, dataset_id, top_k))
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let envelope = parse_envelope(&payload).map_err(ragflow_response_error)?;

        if envelope.code != 0 {
            // Raw engine error text is diagnostic-only and must not reach API errors.
            let detail = envelope.message.unwrap_or_default();
            tracing::warn!(implementation_id = RAGFLOW_IMPLEMENTATION_ID, error = %detail, "engine request failed");
            return Err(engine_provider_error(
                ProviderOperation::Search,
                RAGFLOW_IMPLEMENTATION_ID,
                ProviderErrorCategory::InvalidResponse,
                "ragflow rejected the request",
            ));
        }

        let hits = parse_retrieval_chunks(envelope.data.as_ref())
            .map_err(ragflow_response_error)?
            .into_iter()
            .map(|hit| scoped_hit(space_id, hit))
            .collect();

        Ok(KnowledgeEngineSearchResult {
            implementation_id: RAGFLOW_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn read_chunk(
        &self,
        context: &ProviderExecutionContext,
        dataset_id: &str,
        document_id: &str,
        chunk_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let url = chunk_url(&self.config.base_url, dataset_id, document_id, chunk_id)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = ProviderHttpRequest::new(ProviderOperation::Read, Method::GET, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let envelope = parse_envelope(&payload).map_err(ragflow_response_error)?;

        if envelope.code != 0 {
            return Err(KnowledgeEngineError::NotFound(
                "ragflow chunk not found for the requested document".to_string(),
            ));
        }

        let chunk = parse_chunk_detail(envelope.data.as_ref())
            .map_err(ragflow_response_error)?
            .ok_or_else(|| {
                KnowledgeEngineError::NotFound(format!(
                    "ragflow chunk payload missing for chunk_id={chunk_id}"
                ))
            })?;

        let title = chunk.title.unwrap_or_else(|| document_id.to_string());

        Ok(KnowledgeEngineDocument {
            document_id: format!("{document_id}#{chunk_id}"),
            title,
            content: chunk.content,
            source_uri: Some(format!(
                "ragflow://document/{document_id}/chunks/{chunk_id}"
            )),
        })
    }

    /// Creates an empty RAGFlow document and adds the Drive-extracted text as
    /// a manual chunk, avoiding multipart upload at adapter tier.
    pub async fn sync_document(
        &self,
        context: &ProviderExecutionContext,
        dataset_id: &str,
        request: &KnowledgeEngineDocumentSyncRequest,
    ) -> Result<KnowledgeEngineDocumentSyncResult, KnowledgeEngineError> {
        let create_url = create_document_url(&self.config.base_url, dataset_id)
            .map_err(KnowledgeEngineError::Validation)?;
        let create_request =
            ProviderHttpRequest::new(ProviderOperation::Ingest, Method::POST, create_url)
                .map_err(KnowledgeEngineError::from)?
                .optional_bearer_auth(self.bearer_token())
                .map_err(KnowledgeEngineError::from)?
                .json(&create_document_body(&request.title))
                .map_err(KnowledgeEngineError::from)?
                .idempotent(false);
        let create_response = self
            .http
            .execute(context, create_request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let created_value: Value = create_response.json().map_err(KnowledgeEngineError::from)?;
        let created = parse_envelope(&created_value).map_err(ragflow_response_error)?;
        if created.code != 0 {
            return Err(engine_provider_error(
                ProviderOperation::Ingest,
                RAGFLOW_IMPLEMENTATION_ID,
                ProviderErrorCategory::InvalidResponse,
                "ragflow rejected document creation",
            ));
        }
        let remote_document_id =
            parse_remote_document_id(created.data.as_ref()).ok_or_else(|| {
                KnowledgeEngineError::Validation(
                    "ragflow document creation did not return a document id".to_string(),
                )
            })?;
        let chunk_url = create_chunk_url(&self.config.base_url, dataset_id, &remote_document_id)
            .map_err(KnowledgeEngineError::Validation)?;
        let chunk_request =
            ProviderHttpRequest::new(ProviderOperation::Ingest, Method::POST, chunk_url)
                .map_err(KnowledgeEngineError::from)?
                .optional_bearer_auth(self.bearer_token())
                .map_err(KnowledgeEngineError::from)?
                .json(&create_chunk_body(&request.content))
                .map_err(KnowledgeEngineError::from)?
                .idempotent(false);
        let chunk_response = self
            .http
            .execute(context, chunk_request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let chunk_result_value: Value =
            chunk_response.json().map_err(KnowledgeEngineError::from)?;
        let chunk_result = parse_envelope(&chunk_result_value).map_err(ragflow_response_error)?;
        if chunk_result.code != 0 {
            return Err(engine_provider_error(
                ProviderOperation::Ingest,
                RAGFLOW_IMPLEMENTATION_ID,
                ProviderErrorCategory::InvalidResponse,
                "ragflow rejected chunk creation",
            ));
        }
        Ok(KnowledgeEngineDocumentSyncResult {
            implementation_id: RAGFLOW_IMPLEMENTATION_ID.to_string(),
            remote_document_id: Some(remote_document_id),
            deduplicated: false,
        })
    }
}

fn ragflow_response_error(error: serde_json::Error) -> KnowledgeEngineError {
    KnowledgeEngineError::Internal(format!("ragflow response parse failed: {error}"))
}

fn scoped_hit(space_id: u64, hit: RagflowHit) -> KnowledgeEngineSearchHit {
    KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{}", hit.local_document_id),
            title: hit.title,
            source_uri: hit.source_uri,
        },
        snippet: hit.snippet,
        score: hit.score,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn maps_ragflow_retrieve_payload_to_scoped_hits() -> Result<(), serde_json::Error> {
        let root = json!({
            "code": 0,
            "data": {"chunks": [{
                "id": "chunk-1",
                "content": "ragflow snippet",
                "document_id": "doc-9",
                "document_keyword": "Policy Doc",
                "similarity": 0.87
            }]}
        });
        let envelope = parse_envelope(&root)?;
        let hits = parse_retrieval_chunks(envelope.data.as_ref())?
            .into_iter()
            .map(|hit| scoped_hit(11, hit))
            .collect::<Vec<_>>();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].document.document_id, "11/doc-9#chunk-1");
        assert_eq!(hits[0].document.title, "Policy Doc");
        assert_eq!(hits[0].snippet, "ragflow snippet");
        assert_eq!(hits[0].score, Some(0.87));
        Ok(())
    }
}
