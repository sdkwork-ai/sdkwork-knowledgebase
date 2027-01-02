//! Qdrant REST HTTP client (adapter-local).

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    ProviderExecutionContext, ProviderHttpRequest, ProviderOperation, ProviderRuntime,
};
use sdkwork_open_qdrant::{
    get_points_body, get_points_url, health_url, parse_collection_info, parse_point,
    parse_search_hits, query_points_url, search_body, QdrantCollectionInfo, QdrantHit,
};
use serde_json::Value;

use crate::config::{QdrantConnectorConfig, QDRANT_QUERY_MODEL_ENV};
use crate::QDRANT_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct QdrantApiClient {
    config: QdrantConnectorConfig,
    http: ProviderRuntime,
}

impl QdrantApiClient {
    pub fn new(config: QdrantConnectorConfig) -> Result<Self, KnowledgeEngineError> {
        let http = ProviderRuntime::for_base_url_with_private_targets(
            &config.base_url,
            config.allow_private_network,
        )
        .map_err(KnowledgeEngineError::from)?;
        Ok(Self { config, http })
    }

    fn health_context(&self) -> ProviderExecutionContext {
        ProviderExecutionContext::for_system_health(QDRANT_IMPLEMENTATION_ID)
    }

    fn authed(
        &self,
        request: ProviderHttpRequest,
    ) -> Result<ProviderHttpRequest, KnowledgeEngineError> {
        match self.config.api_key.as_ref().map(|value| value.as_str()) {
            Some(api_key) => request
                .sensitive_header("api-key", api_key)
                .map_err(KnowledgeEngineError::from),
            None => Ok(request),
        }
    }

    pub async fn connector_health(
        &self,
        collection_name: &str,
    ) -> Result<(), KnowledgeEngineError> {
        let url = health_url(&self.config.base_url, collection_name)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = self
            .authed(
                ProviderHttpRequest::new(ProviderOperation::Health, Method::GET, url)
                    .map_err(KnowledgeEngineError::from)?,
            )?
            .idempotent(true);
        self.http
            .execute(&self.health_context(), request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        Ok(())
    }

    pub async fn query_points(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        collection_name: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let query_model = self.config.query_model.as_deref().ok_or_else(|| {
            KnowledgeEngineError::Validation(format!(
                "Qdrant text query requires {QDRANT_QUERY_MODEL_ENV} for server-side embedding"
            ))
        })?;

        let body = search_body(
            query,
            query_model,
            top_k,
            self.config.using_vector.as_deref(),
        );
        let url = query_points_url(&self.config.base_url, collection_name)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = self
            .authed(
                ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
                    .map_err(KnowledgeEngineError::from)?,
            )?
            .json(&body)
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let hits = parse_search_hits(&payload)
            .map_err(qdrant_response_error)?
            .into_iter()
            .map(|hit| scoped_hit(space_id, hit))
            .collect();

        Ok(KnowledgeEngineSearchResult {
            implementation_id: QDRANT_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn get_point(
        &self,
        context: &ProviderExecutionContext,
        collection_name: &str,
        point_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let body = get_points_body(point_id);
        let url = get_points_url(&self.config.base_url, collection_name)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = self
            .authed(
                ProviderHttpRequest::new(ProviderOperation::Read, Method::POST, url)
                    .map_err(KnowledgeEngineError::from)?,
            )?
            .json(&body)
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let point = parse_point(&payload)
            .map_err(qdrant_response_error)?
            .ok_or_else(|| {
                KnowledgeEngineError::NotFound(format!(
                    "qdrant point not found: collection={collection_name} id={point_id}"
                ))
            })?;
        let title = point.title.unwrap_or_else(|| point_id.to_string());
        let point_id_string = point.point_id;

        Ok(KnowledgeEngineDocument {
            document_id: format!("{title}#{point_id_string}"),
            title,
            content: point.content,
            source_uri: point.source,
        })
    }

    pub async fn get_collection(
        &self,
        context: &ProviderExecutionContext,
        collection_name: &str,
    ) -> Result<QdrantCollectionInfo, KnowledgeEngineError> {
        let url = health_url(&self.config.base_url, collection_name)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = self
            .authed(
                ProviderHttpRequest::new(ProviderOperation::Read, Method::GET, url)
                    .map_err(KnowledgeEngineError::from)?,
            )?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        parse_collection_info(&payload)
            .map_err(qdrant_response_error)?
            .ok_or_else(|| {
                KnowledgeEngineError::Internal(
                    "qdrant collection payload missing result".to_string(),
                )
            })
    }
}

fn qdrant_response_error(error: serde_json::Error) -> KnowledgeEngineError {
    KnowledgeEngineError::Internal(format!("qdrant response parse failed: {error}"))
}

fn scoped_hit(space_id: u64, hit: QdrantHit) -> KnowledgeEngineSearchHit {
    let local_document_id = format!("{}#{}", hit.title, hit.point_id);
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
    use super::*;

    #[test]
    fn maps_qdrant_query_payload_to_scoped_hits() -> Result<(), serde_json::Error> {
        let root = serde_json::json!({
            "result": {"points": [{
                "id": "pt-1",
                "score": 0.91,
                "payload": {
                    "title": "Policy Doc",
                    "text": "policy snippet",
                    "source": "file://policy.txt"
                }
            }]}
        });
        let hits = parse_search_hits(&root)?
            .into_iter()
            .map(|hit| scoped_hit(4, hit))
            .collect::<Vec<_>>();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].document.document_id, "4/Policy Doc#pt-1");
        assert_eq!(hits[0].snippet, "policy snippet");
        assert_eq!(hits[0].score, Some(0.91));
        assert_eq!(
            hits[0].document.source_uri.as_deref(),
            Some("file://policy.txt")
        );
        Ok(())
    }
}
