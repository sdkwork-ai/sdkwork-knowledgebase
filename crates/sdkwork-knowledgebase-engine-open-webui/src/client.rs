//! Open WebUI retrieval HTTP client (adapter-local).

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    optional_bearer_token, ProviderExecutionContext, ProviderHttpRequest, ProviderOperation,
    ProviderRuntime,
};
use sdkwork_open_open_web_ui::{
    knowledge_url, parse_query_hits, retrieval_query_body, retrieval_query_url, OpenWebuiHit,
};
use serde_json::Value;

use crate::config::OpenWebuiConnectorConfig;
use crate::OPEN_WEBUI_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct OpenWebuiApiClient {
    config: OpenWebuiConnectorConfig,
    http: ProviderRuntime,
}

impl OpenWebuiApiClient {
    pub fn new(config: OpenWebuiConnectorConfig) -> Result<Self, KnowledgeEngineError> {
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
        ProviderExecutionContext::for_system_health(OPEN_WEBUI_IMPLEMENTATION_ID)
    }

    pub async fn connector_health(&self, knowledge_id: &str) -> Result<(), KnowledgeEngineError> {
        let url = knowledge_url(&self.config.base_url, knowledge_id)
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

    pub async fn query_collection(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        knowledge_id: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let url = retrieval_query_url(&self.config.base_url);
        let request = ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .json(&retrieval_query_body(knowledge_id, query, top_k))
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let hits = parse_query_hits(&payload)
            .map_err(open_web_ui_response_error)?
            .into_iter()
            .map(|hit| scoped_hit(space_id, hit))
            .collect();
        Ok(KnowledgeEngineSearchResult {
            implementation_id: OPEN_WEBUI_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn read_chunk(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        knowledge_id: &str,
        document_hint: &str,
        chunk_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let search = self
            .query_collection(context, space_id, knowledge_id, document_hint, 25)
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
                    "open-webui chunk not found in knowledge_id={knowledge_id} chunk_id={chunk_id}"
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

fn open_web_ui_response_error(error: serde_json::Error) -> KnowledgeEngineError {
    KnowledgeEngineError::Internal(format!("open-webui response parse failed: {error}"))
}

fn scoped_hit(space_id: u64, hit: OpenWebuiHit) -> KnowledgeEngineSearchHit {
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
    fn maps_open_webui_query_payload_to_scoped_hits() -> Result<(), serde_json::Error> {
        let root = json!({
            "distances": [[0.91]],
            "documents": [["policy snippet"]],
            "metadatas": [[{"source": "Policy Doc", "url": "file://policy.txt"}]]
        });
        let hits = parse_query_hits(&root)?
            .into_iter()
            .map(|hit| scoped_hit(4, hit))
            .collect::<Vec<_>>();
        let chunk_id = sdkwork_open_open_web_ui::chunk_id_from_content("policy snippet");
        assert_eq!(hits.len(), 1);
        assert_eq!(
            hits[0].document.document_id,
            format!("4/Policy Doc#{chunk_id}")
        );
        assert_eq!(hits[0].document.title, "Policy Doc");
        assert_eq!(hits[0].snippet, "policy snippet");
        let score = hits[0].score.unwrap_or_default();
        assert!((score - 0.09).abs() < 1e-9, "score was {score}");
        Ok(())
    }
}
