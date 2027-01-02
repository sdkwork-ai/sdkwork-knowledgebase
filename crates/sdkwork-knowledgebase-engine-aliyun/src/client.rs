//! Alibaba Cloud Model Studio Knowledge (Bailian / DashScope RAG) HTTP client.

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    engine_provider_error, optional_bearer_token, ProviderErrorCategory, ProviderExecutionContext,
    ProviderHttpRequest, ProviderOperation, ProviderRuntime,
};
use sdkwork_open_aliyun::knowledge::{
    chunk_list_body, chunk_list_url, health_url, parse_items, response_is_success, retrieve_body,
    retrieve_url, AliyunKnowledgeItem,
};
use serde_json::Value;

use crate::config::AliyunConnectorConfig;
use crate::ALIYUN_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct AliyunApiClient {
    config: AliyunConnectorConfig,
    http: ProviderRuntime,
}

impl AliyunApiClient {
    pub fn new(config: AliyunConnectorConfig) -> Result<Self, KnowledgeEngineError> {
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

    async fn get_indices_health(&self) -> Result<Value, KnowledgeEngineError> {
        let url = health_url(&self.config.base_url);
        let request = ProviderHttpRequest::new(ProviderOperation::Health, Method::GET, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(
                &ProviderExecutionContext::for_system_health(ALIYUN_IMPLEMENTATION_ID),
                request,
            )
            .await
            .map_err(KnowledgeEngineError::from)?;
        response.json().map_err(KnowledgeEngineError::from)
    }

    pub async fn connector_health(&self) -> Result<(), KnowledgeEngineError> {
        let value = self.get_indices_health().await?;
        ensure_aliyun_success(&value, ProviderOperation::Health)
    }

    pub async fn retrieve(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        index_id: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let body = retrieve_body(index_id, query, top_k);
        let value = self
            .post(
                context,
                ProviderOperation::Search,
                retrieve_url(&self.config.base_url),
                &body,
            )
            .await?;
        ensure_aliyun_success(&value, ProviderOperation::Search)?;
        let hits = parse_items(&value)
            .into_iter()
            .map(|item| map_hit(space_id, index_id, item))
            .collect();
        Ok(KnowledgeEngineSearchResult {
            implementation_id: ALIYUN_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn read_chunk(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        index_id: &str,
        document_id: &str,
        chunk_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let body = chunk_list_body(index_id, document_id, 1, 100);
        let value = self
            .post(
                context,
                ProviderOperation::Read,
                chunk_list_url(&self.config.base_url),
                &body,
            )
            .await?;
        ensure_aliyun_success(&value, ProviderOperation::Read)?;
        let Some(item) = parse_items(&value)
            .into_iter()
            .find(|item| item.chunk_id == chunk_id)
        else {
            return Err(KnowledgeEngineError::NotFound(format!(
                "Aliyun Model Studio chunk_id={chunk_id} was not found in document_id={document_id}"
            )));
        };
        let content = item.content;
        let title = item.title.unwrap_or_else(|| document_id.to_string());
        Ok(KnowledgeEngineDocument {
            document_id: format!("{space_id}/{document_id}#{chunk_id}"),
            title,
            content,
            source_uri: Some(format!(
                "aliyun://index/{index_id}/document/{document_id}/chunk/{chunk_id}"
            )),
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

fn ensure_aliyun_success(
    value: &Value,
    operation: ProviderOperation,
) -> Result<(), KnowledgeEngineError> {
    if !response_is_success(value) {
        tracing::warn!(
            implementation_id = ALIYUN_IMPLEMENTATION_ID,
            operation = %operation,
            "Aliyun Model Studio rejected the request"
        );
        return Err(rejected(operation));
    }
    Ok(())
}

fn rejected(operation: ProviderOperation) -> KnowledgeEngineError {
    engine_provider_error(
        operation,
        ALIYUN_IMPLEMENTATION_ID,
        ProviderErrorCategory::InvalidResponse,
        "Aliyun Model Studio rejected the request",
    )
}

fn map_hit(space_id: u64, index_id: &str, item: AliyunKnowledgeItem) -> KnowledgeEngineSearchHit {
    let chunk_id = item.chunk_id;
    let doc_id = item.document_id.unwrap_or_else(|| chunk_id.clone());
    let title = item.title.unwrap_or_else(|| doc_id.clone());
    KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{doc_id}#{chunk_id}"),
            title,
            source_uri: Some(format!(
                "aliyun://index/{index_id}/document/{doc_id}/chunk/{chunk_id}"
            )),
        },
        snippet: item.content,
        score: item.score,
    }
}
