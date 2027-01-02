//! Weaviate GraphQL / REST HTTP client (adapter-local).

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    engine_provider_error, ProviderErrorCategory, ProviderExecutionContext, ProviderHttpRequest,
    ProviderOperation, ProviderRuntime,
};
use sdkwork_open_weaviate::{
    graphql_url, near_text_body, object_url, parse_object_response, parse_search_response,
    ready_url, validate_graphql_identifier, WeaviateHit,
};
use serde_json::Value;

use crate::config::WeaviateConnectorConfig;
use crate::WEAVIATE_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct WeaviateApiClient {
    config: WeaviateConnectorConfig,
    http: ProviderRuntime,
}

impl WeaviateApiClient {
    pub fn new(config: WeaviateConnectorConfig) -> Result<Self, KnowledgeEngineError> {
        // Identifiers are spliced into GraphQL text and URL paths, so they must be
        // validated at construction instead of escaped per request.
        validate_graphql_identifier("Weaviate title property", &config.title_property)
            .map_err(KnowledgeEngineError::Validation)?;
        validate_graphql_identifier("Weaviate content property", &config.content_property)
            .map_err(KnowledgeEngineError::Validation)?;
        if let Some(class_name) = config.default_class_name.as_deref() {
            validate_graphql_identifier("Weaviate class name", class_name)
                .map_err(KnowledgeEngineError::Validation)?;
        }
        let http = ProviderRuntime::for_base_url_with_private_targets(
            &config.base_url,
            config.allow_private_network,
        )
        .map_err(KnowledgeEngineError::from)?;
        Ok(Self { config, http })
    }

    fn health_context(&self) -> ProviderExecutionContext {
        ProviderExecutionContext::for_system_health(WEAVIATE_IMPLEMENTATION_ID)
    }

    pub async fn connector_health(&self) -> Result<(), KnowledgeEngineError> {
        let url = ready_url(&self.config.base_url);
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

    pub async fn near_text_search(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        class_name: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let body = near_text_body(
            class_name,
            &self.config.title_property,
            &self.config.content_property,
            query,
            top_k,
        )
        .map_err(KnowledgeEngineError::Validation)?;
        let url = graphql_url(&self.config.base_url);
        let request = ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.config.api_key.as_ref().map(|value| value.as_str()))
            .map_err(KnowledgeEngineError::from)?
            .json(&body)
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let payload: Value = response.json().map_err(KnowledgeEngineError::from)?;
        let parsed = parse_search_response(
            &payload,
            class_name,
            &self.config.title_property,
            &self.config.content_property,
        )
        .map_err(weaviate_response_error)?;

        if !parsed.errors.is_empty() {
            let detail = parsed.errors.join("; ");
            tracing::warn!(implementation_id = WEAVIATE_IMPLEMENTATION_ID, error = %detail, "engine request failed");
            return Err(engine_provider_error(
                ProviderOperation::Search,
                WEAVIATE_IMPLEMENTATION_ID,
                ProviderErrorCategory::InvalidResponse,
                "weaviate query rejected",
            ));
        }

        let hits = parsed
            .hits
            .into_iter()
            .map(|hit| scoped_hit(space_id, hit))
            .collect();

        Ok(KnowledgeEngineSearchResult {
            implementation_id: WEAVIATE_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn get_object(
        &self,
        context: &ProviderExecutionContext,
        class_name: &str,
        object_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let url = object_url(&self.config.base_url, class_name, object_id)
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
        let object = parse_object_response(
            &payload,
            &self.config.title_property,
            &self.config.content_property,
        )
        .map_err(weaviate_response_error)?;
        let title = object.title.unwrap_or_else(|| object_id.to_string());

        Ok(KnowledgeEngineDocument {
            document_id: format!("{title}#{object_id}"),
            title,
            content: object.content,
            source_uri: object.source,
        })
    }
}

fn weaviate_response_error(error: serde_json::Error) -> KnowledgeEngineError {
    KnowledgeEngineError::Internal(format!("weaviate response parse failed: {error}"))
}

fn scoped_hit(space_id: u64, hit: WeaviateHit) -> KnowledgeEngineSearchHit {
    let local_document_id = format!("{}#{}", hit.title, hit.object_id);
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
    fn maps_weaviate_graphql_object_to_scoped_hit() -> Result<(), serde_json::Error> {
        let root = json!({
            "data": {"Get": {"KnowledgeChunk": [{
                "title": "Policy Doc",
                "content": "policy snippet",
                "_additional": {"id": "rec-1", "certainty": 0.91}
            }]}}
        });
        let parsed = parse_search_response(&root, "KnowledgeChunk", "title", "content")?;
        let hits = parsed
            .hits
            .into_iter()
            .map(|hit| scoped_hit(4, hit))
            .collect::<Vec<_>>();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].document.document_id, "4/Policy Doc#rec-1");
        assert_eq!(hits[0].snippet, "policy snippet");
        assert_eq!(hits[0].score, Some(0.91));
        Ok(())
    }

    #[test]
    fn graphql_body_splices_validated_identifiers_and_parameterizes_query() {
        let body =
            near_text_body("KnowledgeChunk", "title", "content", "hello", 3).unwrap_or(Value::Null);
        let graphql = body["query"].as_str().unwrap_or_default();
        assert!(graphql.contains("$concepts"));
        assert!(graphql.contains("KnowledgeChunk(nearText: { concepts: $concepts }"));
        assert_eq!(body["variables"]["concepts"][0], json!("hello"));
        assert_eq!(body["variables"]["limit"], json!(3));
    }
}
