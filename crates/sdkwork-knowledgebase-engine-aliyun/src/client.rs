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
        let url = format!(
            "{}/api/v1/indices/rag/index/list?page_number=1&page_size=1",
            self.config.base_url.trim_end_matches('/')
        );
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
        let body = serde_json::json!({
            "index_id": index_id,
            "query": query,
            "top_k": top_k,
        });
        let value = self
            .post(
                context,
                ProviderOperation::Search,
                "/api/v1/indices/rag/index/retrieve",
                &body,
            )
            .await?;
        ensure_aliyun_success(&value, ProviderOperation::Search)?;
        let nodes = extract_nodes(&value);
        let hits = nodes
            .into_iter()
            .enumerate()
            .filter_map(|(index, node)| map_hit(space_id, index_id, node, index))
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
        let body = serde_json::json!({
            "indexId": index_id,
            "docId": document_id,
            "pageNum": 1,
            "pageSize": 100,
        });
        let value = self
            .post(
                context,
                ProviderOperation::Read,
                "/api/v1/indices/rag/index/chunklist",
                &body,
            )
            .await?;
        ensure_aliyun_success(&value, ProviderOperation::Read)?;
        let nodes = extract_nodes(&value);
        let matched = nodes.into_iter().enumerate().find_map(|(index, node)| {
            let node_chunk_id = chunk_id_from_node(node, index);
            (node_chunk_id == chunk_id).then_some(node)
        });
        let Some(node) = matched else {
            return Err(KnowledgeEngineError::NotFound(format!(
                "Aliyun Model Studio chunk_id={chunk_id} was not found in document_id={document_id}"
            )));
        };
        let content = content_from_node(node).unwrap_or_default();
        let title = title_from_node(node).unwrap_or_else(|| document_id.to_string());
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

fn ensure_aliyun_success(
    value: &Value,
    operation: ProviderOperation,
) -> Result<(), KnowledgeEngineError> {
    if value.get("success").and_then(Value::as_bool) == Some(false) {
        return Err(rejected(operation));
    }
    if let Some(code) = value.get("code") {
        let ok = code
            .as_i64()
            .map(|code| code == 0)
            .or_else(|| {
                code.as_str().map(|code| {
                    matches!(
                        code.to_ascii_lowercase().as_str(),
                        "0" | "success" | "ok" | "200"
                    )
                })
            })
            .unwrap_or(false);
        if !ok {
            tracing::warn!(
                implementation_id = ALIYUN_IMPLEMENTATION_ID,
                operation = %operation,
                "Aliyun Model Studio rejected the request"
            );
            return Err(rejected(operation));
        }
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

fn extract_nodes(value: &Value) -> Vec<&Value> {
    if let Some(data) = value.get("data") {
        if let Some(nodes) = data.as_array() {
            return nodes.iter().collect();
        }
        if let Some(nodes) =
            first_array(data, &["nodes", "results", "chunks", "items", "documents"])
        {
            return nodes.iter().collect();
        }
    }
    first_array(value, &["nodes", "results", "chunks", "items", "documents"])
        .map(|nodes| nodes.iter().collect())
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

fn metadata_at<'a>(node: &'a Value) -> Option<&'a Value> {
    node.get("metadata").filter(|value| value.is_object())
}

fn doc_id_from_node(node: &Value) -> Option<&str> {
    string_at(node, &["doc_id", "docId", "document_id", "documentId"]).or_else(|| {
        metadata_at(node).and_then(|metadata| {
            string_at(
                metadata,
                &[
                    "doc_id",
                    "docId",
                    "document_id",
                    "documentId",
                    "file_id",
                    "fileId",
                ],
            )
        })
    })
}

fn chunk_id_from_node(node: &Value, index: usize) -> String {
    string_at(node, &["chunk_id", "chunkId", "id", "node_id", "nodeId"])
        .or_else(|| {
            metadata_at(node)
                .and_then(|metadata| string_at(metadata, &["_id", "chunk_id", "chunkId", "id"]))
        })
        .map(str::to_string)
        .unwrap_or_else(|| format!("chunk-{index}"))
}

fn title_from_node(node: &Value) -> Option<String> {
    string_at(node, &["title", "document_name", "documentName", "name"])
        .or_else(|| {
            metadata_at(node).and_then(|metadata| {
                string_at(
                    metadata,
                    &["file_name", "fileName", "title", "name", "path"],
                )
            })
        })
        .map(str::to_string)
}

fn content_from_node(node: &Value) -> Option<String> {
    string_at(
        node,
        &[
            "text",
            "content",
            "snippet",
            "chunk",
            "origin_text",
            "originText",
        ],
    )
    .or_else(|| metadata_at(node).and_then(|metadata| string_at(metadata, &["text", "content"])))
    .map(str::to_string)
}

fn score_from_node(node: &Value) -> Option<f64> {
    node.get("score").and_then(Value::as_f64).or_else(|| {
        metadata_at(node).and_then(|metadata| metadata.get("score").and_then(Value::as_f64))
    })
}

fn map_hit(
    space_id: u64,
    index_id: &str,
    node: &Value,
    index: usize,
) -> Option<KnowledgeEngineSearchHit> {
    let chunk_id = chunk_id_from_node(node, index);
    let doc_id = doc_id_from_node(node).unwrap_or(&chunk_id);
    let title = title_from_node(node).unwrap_or_else(|| doc_id.to_string());
    Some(KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{doc_id}#{chunk_id}"),
            title,
            source_uri: Some(format!(
                "aliyun://index/{index_id}/document/{doc_id}/chunk/{chunk_id}"
            )),
        },
        snippet: content_from_node(node).unwrap_or_default(),
        score: score_from_node(node),
    })
}
