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
        let items = extract_result_list(&value);
        let hits = items
            .into_iter()
            .enumerate()
            .filter_map(|(index, item)| map_hit(space_id, knowledge_base_id, item, index))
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
        let body = serde_json::json!({
            "resource_id": knowledge_base_id,
            "project": self.config.project,
            "query": query,
            "query_param": {
                "limit": top_k,
            },
        });
        let value = self
            .post(
                context,
                ProviderOperation::Search,
                "/api/knowledge/collection/search_knowledge",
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
        let body = serde_json::json!({
            "resource_id": knowledge_base_id,
            "project": self.config.project,
            "point_id": point_id,
        });
        let value = self
            .post(
                context,
                ProviderOperation::Read,
                "/api/knowledge/point/info",
                &body,
            )
            .await?;
        ensure_volcengine_success(&value, ProviderOperation::Read)?;
        let Some(data) = value.get("data").filter(|data| data.is_object()) else {
            return Err(KnowledgeEngineError::NotFound(format!(
                "Volcengine knowledge point_id={point_id} was not found in knowledge_base_id={knowledge_base_id}"
            )));
        };
        let content = content_from_object(data).unwrap_or_default();
        let title = title_from_object(data)
            .or_else(|| {
                let prefix = format!("{space_id}/");
                document_id
                    .split('#')
                    .next()
                    .map(|value| value.strip_prefix(&prefix).unwrap_or(value).to_string())
            })
            .unwrap_or_else(|| point_id.to_string());
        let source_uri = string_at(data, &["source"])
            .map(str::to_string)
            .or_else(|| {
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
        path: &str,
        body: &Value,
    ) -> Result<Value, KnowledgeEngineError> {
        let url = format!("{}{}", self.config.base_url.trim_end_matches('/'), path);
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
    if let Some(code) = value.get("code") {
        let ok = code
            .as_i64()
            .map(|code| code == 0)
            .or_else(|| code.as_str().map(|code| code == "0"))
            .unwrap_or(false);
        if !ok {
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
    }
    Ok(())
}

fn extract_result_list(value: &Value) -> Vec<&Value> {
    let data = value.get("data");
    data.and_then(|data| first_array(data, &["result_list", "resultList", "results", "items"]))
        .or_else(|| first_array(value, &["result_list", "resultList", "results", "items"]))
        .map(|items| items.iter().collect())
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

fn title_from_object(value: &Value) -> Option<String> {
    string_at(
        value,
        &[
            "chunk_title",
            "chunkTitle",
            "doc_name",
            "docName",
            "title",
            "name",
        ],
    )
    .or_else(|| {
        metadata_at(value).and_then(|metadata| {
            string_at(
                metadata,
                &["file_name", "fileName", "title", "name", "path"],
            )
        })
    })
    .map(str::to_string)
}

fn content_from_object(value: &Value) -> Option<String> {
    string_at(
        value,
        &[
            "content",
            "origin_text",
            "originText",
            "md_content",
            "mdContent",
            "text",
            "chunk",
        ],
    )
    .or_else(|| metadata_at(value).and_then(|metadata| string_at(metadata, &["content", "text"])))
    .map(str::to_string)
}

fn point_id_from_item(item: &Value, index: usize) -> String {
    string_at(item, &["point_id", "pointId", "id"])
        .or_else(|| {
            metadata_at(item)
                .and_then(|metadata| string_at(metadata, &["point_id", "pointId", "id"]))
        })
        .map(str::to_string)
        .unwrap_or_else(|| format!("point-{index}"))
}

fn doc_id_from_item(item: &Value) -> Option<&str> {
    string_at(item, &["doc_id", "docId", "document_id", "documentId"]).or_else(|| {
        metadata_at(item).and_then(|metadata| {
            string_at(metadata, &["doc_id", "docId", "document_id", "documentId"])
        })
    })
}

fn score_from_item(item: &Value) -> Option<f64> {
    item.get("score")
        .and_then(Value::as_f64)
        .or_else(|| item.get("rerank_score").and_then(Value::as_f64))
        .or_else(|| item.get("rerankScore").and_then(Value::as_f64))
}

fn map_hit(
    space_id: u64,
    knowledge_base_id: &str,
    item: &Value,
    index: usize,
) -> Option<KnowledgeEngineSearchHit> {
    let point_id = point_id_from_item(item, index);
    let doc_id = doc_id_from_item(item).unwrap_or(&point_id);
    let title = title_from_object(item).unwrap_or_else(|| doc_id.to_string());
    Some(KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{doc_id}#{point_id}"),
            title,
            source_uri: Some(format!(
                "volcengine://knowledge-base/{knowledge_base_id}/document/{doc_id}/point/{point_id}"
            )),
        },
        snippet: content_from_object(item).unwrap_or_default(),
        score: score_from_item(item),
    })
}
