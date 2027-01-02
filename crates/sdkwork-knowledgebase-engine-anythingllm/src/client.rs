//! AnythingLLM workspace vector-search HTTP client (adapter-local).

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    optional_bearer_token, ProviderExecutionContext, ProviderHttpRequest, ProviderOperation,
    ProviderRuntime,
};
use sdkwork_open_anythingllm::{
    parse_vector_search_hits, vector_search_body, vector_search_url, workspace_url, AnythingLlmHit,
};
use serde_json::Value;

use crate::config::AnythingLlmConnectorConfig;
use crate::ANYTHINGLLM_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct AnythingLlmApiClient {
    config: AnythingLlmConnectorConfig,
    http: ProviderRuntime,
}

impl AnythingLlmApiClient {
    pub fn new(config: AnythingLlmConnectorConfig) -> Result<Self, KnowledgeEngineError> {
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
        ProviderExecutionContext::for_system_health(ANYTHINGLLM_IMPLEMENTATION_ID)
    }

    pub async fn connector_health(&self, workspace_slug: &str) -> Result<(), KnowledgeEngineError> {
        let url = workspace_url(&self.config.base_url, workspace_slug)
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

    pub async fn vector_search(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        workspace_slug: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let url = vector_search_url(&self.config.base_url, workspace_slug)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .json(&vector_search_body(query, top_k))
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let hits = parse_vector_search_hits(&payload)
            .map_err(anythingllm_response_error)?
            .into_iter()
            .map(|hit| scoped_hit(space_id, hit))
            .collect();

        Ok(KnowledgeEngineSearchResult {
            implementation_id: ANYTHINGLLM_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn read_chunk(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        workspace_slug: &str,
        document_hint: &str,
        chunk_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let search = self
            .vector_search(context, space_id, workspace_slug, document_hint, 25)
            .await?;

        let hit = search
            .hits
            .into_iter()
            .find(|candidate| {
                let local = candidate
                    .document
                    .document_id
                    .split_once('/')
                    .map(|(_, rest)| rest)
                    .unwrap_or(candidate.document.document_id.as_str());
                local
                    .split_once('#')
                    .is_some_and(|(title, id)| title == document_hint && id == chunk_id)
            })
            .ok_or_else(|| {
                KnowledgeEngineError::NotFound(format!(
                    "anythingllm chunk not found in workspace={workspace_slug} chunk_id={chunk_id}"
                ))
            })?;

        let local_document_id = hit
            .document
            .document_id
            .split_once('/')
            .map(|(_, rest)| rest.to_string())
            .unwrap_or_else(|| format!("{document_hint}#{chunk_id}"));

        Ok(KnowledgeEngineDocument {
            document_id: local_document_id,
            title: hit.document.title,
            content: hit.snippet,
            source_uri: hit.document.source_uri,
        })
    }
}

fn anythingllm_response_error(error: serde_json::Error) -> KnowledgeEngineError {
    KnowledgeEngineError::Internal(format!("anythingllm response parse failed: {error}"))
}

fn scoped_hit(space_id: u64, hit: AnythingLlmHit) -> KnowledgeEngineSearchHit {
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
    fn maps_anythingllm_vector_search_payload_to_scoped_hits() -> Result<(), serde_json::Error> {
        let root = json!({
            "results": [{
                "id": "chunk-1",
                "text": "workspace snippet",
                "score": 0.82,
                "metadata": {
                    "title": "Policy Doc",
                    "url": "file://policy.txt"
                }
            }]
        });
        let hits = parse_vector_search_hits(&root)?
            .into_iter()
            .map(|hit| scoped_hit(4, hit))
            .collect::<Vec<_>>();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].document.document_id, "4/Policy Doc#chunk-1");
        assert_eq!(hits[0].document.title, "Policy Doc");
        assert_eq!(hits[0].snippet, "workspace snippet");
        assert_eq!(hits[0].score, Some(0.82));
        Ok(())
    }
}
