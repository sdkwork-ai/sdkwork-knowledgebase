//! Volcengine VikingDB Knowledge Engine HTTP client.

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    engine_provider_error, optional_bearer_token, ProviderErrorCategory, ProviderExecutionContext,
    ProviderHttpRequest, ProviderOperation, ProviderRuntime,
};
use sdkwork_open_volcengine::knowledge::{
    parse_items, parse_point, point_info_body, point_info_url, response_is_success, search_body,
    search_url, VolcengineKnowledgeItem,
};
use serde_json::Value;

use crate::config::VolcengineConnectorConfig;
use crate::VOLCENGINE_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct VolcengineApiClient {
    config: VolcengineConnectorConfig,
    http: ProviderRuntime,
}

impl VolcengineApiClient {
    pub fn new(config: VolcengineConnectorConfig) -> Result<Self, KnowledgeEngineError> {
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

    pub async fn connector_health(
        &self,
        knowledge_base_id: &str,
    ) -> Result<(), KnowledgeEngineError> {
        let _ = self
            .search_raw(
                &ProviderExecutionContext::for_system_health(VOLCENGINE_IMPLEMENTATION_ID),
                knowledge_base_id,
                "health",
                1,
            )
            .await?;
        Ok(())
    }

    pub async fn retrieve(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        knowledge_base_id: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let value = self
            .search_raw(context, knowledge_base_id, query, top_k)
            .await?;
        let hits = parse_items(&value)
            .into_iter()
            .map(|item| map_hit(space_id, knowledge_base_id, item))
            .collect();
        Ok(KnowledgeEngineSearchResult {
            implementation_id: VOLCENGINE_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    async fn search_raw(
        &self,
        context: &ProviderExecutionContext,
        knowledge_base_id: &str,
        query: &str,
        top_k: u32,
    ) -> Result<Value, KnowledgeEngineError> {
        let body = search_body(knowledge_base_id, &self.config.project, query, top_k);
        let value = self
            .post(
                context,
                ProviderOperation::Search,
                search_url(&self.config.base_url),
                &body,
            )
            .await?;
        ensure_volcengine_success(&value, ProviderOperation::Search)?;
        Ok(value)
    }

    pub async fn read_point(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        knowledge_base_id: &str,
        document_id: &str,
        point_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let body = point_info_body(knowledge_base_id, &self.config.project, point_id);
        let value = self
            .post(
                context,
                ProviderOperation::Read,
                point_info_url(&self.config.base_url),
                &body,
            )
            .await?;
        ensure_volcengine_success(&value, ProviderOperation::Read)?;
        let Some(point) = parse_point(&value) else {
            return Err(KnowledgeEngineError::NotFound(format!(
                "Volcengine knowledge point_id={point_id} was not found in knowledge_base_id={knowledge_base_id}"
            )));
        };
        let content = point.content;
        let title = point
            .title
            .or_else(|| {
                let prefix = format!("{space_id}/");
                document_id
                    .split('#')
                    .next()
                    .map(|value| value.strip_prefix(&prefix).unwrap_or(value).to_string())
            })
            .unwrap_or_else(|| point_id.to_string());
        let source_uri = point.source.or_else(|| {
            Some(format!(
                "volcengine://knowledge-base/{knowledge_base_id}/point/{point_id}"
            ))
        });
        Ok(KnowledgeEngineDocument {
            document_id: document_id.to_string(),
            title,
            content,
            source_uri,
        })
    }

    async fn post(
        &self,
        context: &ProviderExecutionContext,
        operation: ProviderOperation,
        url: String,
        body: &Value,
    ) -> Result<Value, KnowledgeEngineError> {
        let request = ProviderHttpRequest::new(operation, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .json(body)
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        response.json().map_err(KnowledgeEngineError::from)
    }
}

fn ensure_volcengine_success(
    value: &Value,
    operation: ProviderOperation,
) -> Result<(), KnowledgeEngineError> {
    if !response_is_success(value) {
        tracing::warn!(
            implementation_id = VOLCENGINE_IMPLEMENTATION_ID,
            operation = %operation,
            "Volcengine VikingDB rejected the request"
        );
        return Err(engine_provider_error(
            operation,
            VOLCENGINE_IMPLEMENTATION_ID,
            ProviderErrorCategory::InvalidResponse,
            "Volcengine VikingDB rejected the request",
        ));
    }
    Ok(())
}

fn map_hit(
    space_id: u64,
    knowledge_base_id: &str,
    item: VolcengineKnowledgeItem,
) -> KnowledgeEngineSearchHit {
    let point_id = item.point_id;
    let doc_id = item.document_id.unwrap_or_else(|| point_id.clone());
    let title = item.title.unwrap_or_else(|| doc_id.clone());
    KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{doc_id}#{point_id}"),
            title,
            source_uri: Some(format!(
                "volcengine://knowledge-base/{knowledge_base_id}/document/{doc_id}/point/{point_id}"
            )),
        },
        snippet: item.content,
        score: item.score,
    }
}
