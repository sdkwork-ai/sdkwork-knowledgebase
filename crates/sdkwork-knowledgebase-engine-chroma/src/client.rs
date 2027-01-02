//! Chroma v2 HTTP client (adapter-local).

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    ProviderExecutionContext, ProviderHttpRequest, ProviderOperation, ProviderRuntime,
};
use sdkwork_open_chroma::{
    collection_url, get_body, get_url, health_url, parse_collection, parse_get_record,
    parse_query_hits, query_body, query_url, ChromaCollection, ChromaHit, ChromaRecord,
};
use serde_json::Value;

use crate::config::ChromaConnectorConfig;
use crate::CHROMA_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct ChromaApiClient {
    config: ChromaConnectorConfig,
    http: ProviderRuntime,
}

impl ChromaApiClient {
    pub fn new(config: ChromaConnectorConfig) -> Result<Self, KnowledgeEngineError> {
        let http = ProviderRuntime::for_base_url_with_private_targets(
            &config.base_url,
            config.allow_private_network,
        )
        .map_err(KnowledgeEngineError::from)?;
        Ok(Self { config, http })
    }

    fn health_context(&self) -> ProviderExecutionContext {
        ProviderExecutionContext::for_system_health(CHROMA_IMPLEMENTATION_ID)
    }

    pub async fn connector_health(&self) -> Result<(), KnowledgeEngineError> {
        let url = health_url(&self.config.base_url);
        let request = ProviderHttpRequest::new(ProviderOperation::Health, Method::GET, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.config.api_key.as_ref().map(|value| value.as_str()))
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
        collection_id: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let url = query_url(
            &self.config.base_url,
            &self.config.tenant,
            &self.config.database,
            collection_id,
        )
        .map_err(KnowledgeEngineError::Validation)?;
        let request = ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.config.api_key.as_ref().map(|value| value.as_str()))
            .map_err(KnowledgeEngineError::from)?
            .json(&query_body(query, top_k))
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let hits = parse_query_hits(&payload)
            .map_err(chroma_response_error)?
            .into_iter()
            .map(|hit| scoped_hit(space_id, hit))
            .collect();
        Ok(KnowledgeEngineSearchResult {
            implementation_id: CHROMA_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn get_record(
        &self,
        context: &ProviderExecutionContext,
        collection_id: &str,
        record_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let url = get_url(
            &self.config.base_url,
            &self.config.tenant,
            &self.config.database,
            collection_id,
        )
        .map_err(KnowledgeEngineError::Validation)?;
        let request = ProviderHttpRequest::new(ProviderOperation::Read, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.config.api_key.as_ref().map(|value| value.as_str()))
            .map_err(KnowledgeEngineError::from)?
            .json(&get_body(record_id))
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let record = parse_get_record(&payload)
            .map_err(chroma_response_error)?
            .ok_or_else(|| {
                KnowledgeEngineError::NotFound(format!(
                    "chroma record payload missing id={record_id}"
                ))
            })?;
        let ChromaRecord {
            record_id: record_id_value,
            title,
            content,
            source,
        } = record;
        let title = title.unwrap_or_else(|| record_id_value.clone());

        Ok(KnowledgeEngineDocument {
            document_id: format!("{title}#{record_id_value}"),
            title,
            content,
            source_uri: source,
        })
    }

    pub async fn get_collection(
        &self,
        context: &ProviderExecutionContext,
        collection_id: &str,
    ) -> Result<ChromaCollection, KnowledgeEngineError> {
        let url = collection_url(
            &self.config.base_url,
            &self.config.tenant,
            &self.config.database,
            collection_id,
            "",
        )
        .map_err(KnowledgeEngineError::Validation)?;
        let request = ProviderHttpRequest::new(ProviderOperation::Read, Method::GET, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.config.api_key.as_ref().map(|value| value.as_str()))
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        parse_collection(&payload).map_err(chroma_response_error)
    }
}

fn chroma_response_error(error: serde_json::Error) -> KnowledgeEngineError {
    KnowledgeEngineError::Internal(format!("chroma response parse failed: {error}"))
}

fn scoped_hit(space_id: u64, hit: ChromaHit) -> KnowledgeEngineSearchHit {
    let local_document_id = format!("{}#{}", hit.title, hit.record_id);
    KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{local_document_id}"),
            title: hit.title,
            source_uri: hit.source,
        },
        snippet: hit.content,
        score: hit.score,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn maps_chroma_query_payload_to_scoped_hits() -> Result<(), serde_json::Error> {
        let root = json!({
            "ids": [["rec-1"]],
            "documents": [["policy snippet"]],
            "metadatas": [[{"title": "Policy Doc", "source": "file://policy.txt"}]],
            "distances": [[0.12]]
        });
        let hits = parse_query_hits(&root)?
            .into_iter()
            .map(|hit| scoped_hit(4, hit))
            .collect::<Vec<_>>();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].document.document_id, "4/Policy Doc#rec-1");
        assert_eq!(hits[0].snippet, "policy snippet");
        assert_eq!(hits[0].score, Some(0.88));
        Ok(())
    }
}
