//! Huawei Cloud AppStage Knowledge Center HTTP client.

use reqwest::Method;
use sdkwork_open_core::HttpMethod;
use sdkwork_open_huawei::knowledge::{
    build_search_request, parse_items, response_error_code, HuaweiKnowledgeItem, KNOWLEDGE_MAX_LIMIT,
};
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    engine_provider_error, is_path_segment_id, optional_bearer_token, ProviderErrorCategory,
    ProviderExecutionContext, ProviderHttpRequest, ProviderOperation, ProviderRuntime,
};
use serde_json::Value;

use crate::config::HuaweicloudConnectorConfig;
use crate::HUAWEICLOUD_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct HuaweicloudApiClient {
    config: HuaweicloudConnectorConfig,
    http: ProviderRuntime,
}

impl HuaweicloudApiClient {
    pub fn new(config: HuaweicloudConnectorConfig) -> Result<Self, KnowledgeEngineError> {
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
                &ProviderExecutionContext::for_system_health(HUAWEICLOUD_IMPLEMENTATION_ID),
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
        let items = parse_items(&value);
        let hits = items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| map_hit(space_id, knowledge_base_id, item, index))
            .collect();
        Ok(KnowledgeEngineSearchResult {
            implementation_id: HUAWEICLOUD_IMPLEMENTATION_ID.to_string(),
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
        let knowledge_base_id = validated_id("knowledge base id", knowledge_base_id)?;
        let request = build_search_request(&self.config.base_url, knowledge_base_id, query, top_k);
        let request = ProviderHttpRequest::new(
            ProviderOperation::Search,
            provider_method(request.method),
            request.url,
        )
        .map_err(KnowledgeEngineError::from)?
        .optional_bearer_auth(self.bearer_token())
        .map_err(KnowledgeEngineError::from)?
        .json(&request.body)
        .map_err(KnowledgeEngineError::from)?
        .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let value: Value = response.json().map_err(KnowledgeEngineError::from)?;
        if response_error_code(&value).is_some() {
            tracing::warn!(
                implementation_id = HUAWEICLOUD_IMPLEMENTATION_ID,
                "Huawei Cloud AppStage rejected the knowledge retrieval request"
            );
            return Err(engine_provider_error(
                ProviderOperation::Search,
                HUAWEICLOUD_IMPLEMENTATION_ID,
                ProviderErrorCategory::InvalidResponse,
                "Huawei Cloud AppStage rejected the request",
            ));
        }
        Ok(value)
    }

    pub async fn read_chunk(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        knowledge_base_id: &str,
        document_id: &str,
        title: &str,
        chunk_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let value = self
            .search_raw(context, knowledge_base_id, title, KNOWLEDGE_MAX_LIMIT)
            .await?;
        let items = parse_items(&value);
        let Some(item) = items.into_iter().find(|item| item.chunk_id == chunk_id) else {
            return Err(KnowledgeEngineError::NotFound(format!(
                "Huawei Cloud AppStage chunk_id={chunk_id} was not found in document_id={document_id}"
            )));
        };
        let title = item.title.unwrap_or_else(|| title.to_string());
        Ok(KnowledgeEngineDocument {
            document_id: document_id.to_string(),
            title,
            content: item.content,
            source_uri: Some(format!(
                "huaweicloud://appstage/space/{space_id}/knowledge-bases/{knowledge_base_id}/chunks/{chunk_id}"
            )),
        })
    }
}

fn provider_method(method: HttpMethod) -> Method {
    match method {
        HttpMethod::Get => Method::GET,
        HttpMethod::Post => Method::POST,
        HttpMethod::Put => Method::PUT,
        HttpMethod::Delete => Method::DELETE,
        HttpMethod::Patch => Method::PATCH,
    }
}

fn validated_id<'a>(kind: &str, value: &'a str) -> Result<&'a str, KnowledgeEngineError> {
    if is_path_segment_id(value) {
        Ok(value)
    } else {
        Err(KnowledgeEngineError::Validation(format!(
            "Huawei Cloud AppStage {kind} must match [A-Za-z0-9._:-]{{1,256}}"
        )))
    }
}

fn map_hit(
    space_id: u64,
    knowledge_base_id: &str,
    item: &HuaweiKnowledgeItem,
    _index: usize,
) -> Option<KnowledgeEngineSearchHit> {
    let chunk_id = item.chunk_id.clone();
    let title = item.title.clone().unwrap_or_else(|| chunk_id.clone());
    let safe_title = title.replace('#', " ");
    Some(KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{safe_title}#{chunk_id}"),
            title,
            source_uri: Some(format!(
                "huaweicloud://appstage/knowledge-bases/{knowledge_base_id}/chunks/{chunk_id}"
            )),
        },
        snippet: item.content.clone(),
        score: item.score,
    })
}
