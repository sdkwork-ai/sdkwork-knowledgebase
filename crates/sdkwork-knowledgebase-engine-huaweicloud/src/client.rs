//! Huawei Cloud AppStage Knowledge Center HTTP client.

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    encoded_path_segment, engine_provider_error, is_path_segment_id, optional_bearer_token,
    ProviderErrorCategory, ProviderExecutionContext, ProviderHttpRequest, ProviderOperation,
    ProviderRuntime,
};
use serde_json::Value;

use crate::config::HuaweicloudConnectorConfig;
use crate::HUAWEICLOUD_IMPLEMENTATION_ID;

const MAX_LIMIT: u32 = 100;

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
        let hits = data_items(&value)
            .into_iter()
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
        let limit = top_k.clamp(1, MAX_LIMIT);
        let body = serde_json::json!({
            "keyword": query,
            "limit": limit,
        });
        let url = format!(
            "{}/v1/knowledge-bases/{}/embed-datas",
            self.config.base_url.trim_end_matches('/'),
            encoded_path_segment(knowledge_base_id),
        );
        let request = ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.bearer_token())
            .map_err(KnowledgeEngineError::from)?
            .json(&body)
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let value: Value = response.json().map_err(KnowledgeEngineError::from)?;
        if value.get("error_code").and_then(Value::as_str).is_some() {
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
            .search_raw(context, knowledge_base_id, title, MAX_LIMIT)
            .await?;
        let items = data_items(&value);
        let matched = items.into_iter().enumerate().find_map(|(index, item)| {
            let item_id = chunk_id_from_item(item, index);
            (item_id == chunk_id).then_some(item)
        });
        let Some(item) = matched else {
            return Err(KnowledgeEngineError::NotFound(format!(
                "Huawei Cloud AppStage chunk_id={chunk_id} was not found in document_id={document_id}"
            )));
        };
        let content = content_from_item(item).unwrap_or_default();
        let title = title_from_item(item).unwrap_or_else(|| title.to_string());
        Ok(KnowledgeEngineDocument {
            document_id: document_id.to_string(),
            title,
            content,
            source_uri: Some(format!(
                "huaweicloud://appstage/space/{space_id}/knowledge-bases/{knowledge_base_id}/chunks/{chunk_id}"
            )),
        })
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

fn data_items(value: &Value) -> Vec<&Value> {
    value
        .get("data")
        .and_then(Value::as_array)
        .map(|items| items.iter().collect())
        .or_else(|| {
            value
                .get("data")
                .and_then(|data| first_array(data, &["items", "records", "chunks"]))
                .map(|items| items.iter().collect())
        })
        .unwrap_or_default()
}

fn first_array<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a Vec<Value>> {
    keys.iter()
        .find_map(|key| value.get(*key).and_then(Value::as_array))
}

fn string_at<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|key| value.get(*key).and_then(Value::as_str))
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn metadata_at<'a>(value: &'a Value) -> Option<&'a Value> {
    value
        .get("metadata")
        .filter(|metadata| metadata.is_object())
}

fn chunk_id_from_item(item: &Value, index: usize) -> String {
    string_at(item, &["id", "chunk_id", "chunkId"])
        .map(str::to_string)
        .unwrap_or_else(|| format!("chunk-{index}"))
}

fn title_from_item(item: &Value) -> Option<String> {
    metadata_at(item)
        .and_then(|metadata| string_at(metadata, &["file_name", "fileName", "path", "title"]))
        .or_else(|| string_at(item, &["title", "file_name", "fileName"]))
        .map(str::to_string)
}

fn content_from_item(item: &Value) -> Option<String> {
    string_at(item, &["chunk", "content", "document", "text"]).map(str::to_string)
}

fn score_from_item(item: &Value) -> Option<f64> {
    item.get("similarity")
        .and_then(Value::as_f64)
        .or_else(|| item.get("score").and_then(Value::as_f64))
}

fn map_hit(
    space_id: u64,
    knowledge_base_id: &str,
    item: &Value,
    index: usize,
) -> Option<KnowledgeEngineSearchHit> {
    let chunk_id = chunk_id_from_item(item, index);
    let title = title_from_item(item).unwrap_or_else(|| chunk_id.clone());
    let safe_title = title.replace('#', " ");
    Some(KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{safe_title}#{chunk_id}"),
            title,
            source_uri: Some(format!(
                "huaweicloud://appstage/knowledge-bases/{knowledge_base_id}/chunks/{chunk_id}"
            )),
        },
        snippet: content_from_item(item).unwrap_or_default(),
        score: score_from_item(item),
    })
}
