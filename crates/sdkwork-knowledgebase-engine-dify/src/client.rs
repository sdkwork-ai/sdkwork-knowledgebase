//! Dify dataset retrieve HTTP client (adapter-local; handlers must not call Dify directly).

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineDocumentSyncRequest,
    KnowledgeEngineDocumentSyncResult, KnowledgeEngineError, KnowledgeEngineSearchHit,
    KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    optional_bearer_token, ProviderExecutionContext, ProviderHttpRequest, ProviderOperation,
    ProviderRuntime,
};
use sdkwork_open_dify::{
    create_document_body, create_document_url, dataset_url, parse_retrieve_hits, parse_segment,
    parse_sync_document_id, retrieve_body, retrieve_url, segment_url, DifyHit,
};
use serde_json::Value;

use crate::config::DifyConnectorConfig;
use crate::DIFY_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct DifyApiClient {
    config: DifyConnectorConfig,
    http: ProviderRuntime,
}

impl DifyApiClient {
    pub fn new(config: DifyConnectorConfig) -> Result<Self, KnowledgeEngineError> {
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
        ProviderExecutionContext::for_system_health(DIFY_IMPLEMENTATION_ID)
    }

    pub async fn connector_health(&self, dataset_id: &str) -> Result<(), KnowledgeEngineError> {
        let url = dataset_url(&self.config.base_url, dataset_id)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = ProviderHttpRequest::new(ProviderOperation::Health, Method::GET, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        self.http
            .execute(&self.health_context(), request)
            .await
            .map_err(KnowledgeEngineError::from)?;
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
        let url = retrieve_url(&self.config.base_url, dataset_id)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .json(&retrieve_body(query, top_k))
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let hits = parse_retrieve_hits(&payload)
            .map_err(dify_response_error)?
            .into_iter()
            .map(|hit| scoped_hit(space_id, hit))
            .collect();

        Ok(KnowledgeEngineSearchResult {
            implementation_id: DIFY_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn read_segment(
        &self,
        context: &ProviderExecutionContext,
        dataset_id: &str,
        document_id: &str,
        segment_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let url = segment_url(&self.config.base_url, dataset_id, document_id, segment_id)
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
        let segment = parse_segment(&payload)
            .map_err(dify_response_error)?
            .ok_or_else(|| {
                KnowledgeEngineError::NotFound(format!(
                    "dify segment payload missing for segment_id={segment_id}"
                ))
            })?;
        let title = segment.title.unwrap_or_else(|| document_id.to_string());

        Ok(KnowledgeEngineDocument {
            document_id: format!("{document_id}#{segment_id}"),
            title,
            content: segment.content,
            source_uri: Some(format!(
                "dify://documents/{document_id}/segments/{segment_id}"
            )),
        })
    }

    /// Creates a Provider-side document from Drive-backed extracted text.
    pub async fn sync_document(
        &self,
        context: &ProviderExecutionContext,
        dataset_id: &str,
        request: &KnowledgeEngineDocumentSyncRequest,
    ) -> Result<KnowledgeEngineDocumentSyncResult, KnowledgeEngineError> {
        let url = create_document_url(&self.config.base_url, dataset_id)
            .map_err(KnowledgeEngineError::Validation)?;
        let body = create_document_body(&request.title, &request.content);
        let http_request = ProviderHttpRequest::new(
            sdkwork_knowledgebase_provider_runtime::ProviderOperation::Ingest,
            Method::POST,
            url,
        )
        .map_err(KnowledgeEngineError::from)?
        .optional_bearer_auth(self.bearer_token())
        .map_err(KnowledgeEngineError::from)?
        .json(&body)
        .map_err(KnowledgeEngineError::from)?
        .idempotent(false);
        let response = self
            .http
            .execute(context, http_request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let remote_document_id = parse_sync_document_id(&payload);
        Ok(KnowledgeEngineDocumentSyncResult {
            implementation_id: DIFY_IMPLEMENTATION_ID.to_string(),
            remote_document_id,
            deduplicated: false,
        })
    }
}

fn dify_response_error(error: serde_json::Error) -> KnowledgeEngineError {
    KnowledgeEngineError::Internal(format!("dify response parse failed: {error}"))
}

fn scoped_hit(space_id: u64, hit: DifyHit) -> KnowledgeEngineSearchHit {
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
    fn maps_dify_retrieve_payload_to_scoped_hits() -> Result<(), serde_json::Error> {
        let root = json!({
            "records": [{
                "segment": {
                    "id": "seg-1",
                    "document_id": "doc-1",
                    "content": "hello world",
                    "document": { "name": "Doc A" }
                },
                "score": 0.91
            }]
        });
        let hits = parse_retrieve_hits(&root)?
            .into_iter()
            .map(|hit| scoped_hit(7, hit))
            .collect::<Vec<_>>();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].document.document_id, "7/doc-1#seg-1");
        assert_eq!(hits[0].document.title, "Doc A");
        assert_eq!(hits[0].snippet, "hello world");
        assert_eq!(hits[0].score, Some(0.91));
        Ok(())
    }
}
