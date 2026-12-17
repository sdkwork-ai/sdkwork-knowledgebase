use sdkwork_intelligence_knowledgebase_service::knowledge_engine::KnowledgeEngine;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineHealthStatus, KnowledgeEngineReadRequest, KnowledgeEngineSearchRequest,
};
use sdkwork_knowledgebase_engine_aliyun::{
    AliyunConnectorConfig, AliyunKnowledgeEngine, ALIYUN_IMPLEMENTATION_ID,
};
use sdkwork_knowledgebase_test_support::provider_execution::provider_execution_context;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn assert_aliyun_health(upstream_status: u16, expected: KnowledgeEngineHealthStatus) {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/indices/rag/index/list"))
        .and(header("authorization", "Bearer test-api-key"))
        .respond_with(
            ResponseTemplate::new(upstream_status).set_body_json(serde_json::json!({
                "code": "Success",
                "data": {}
            })),
        )
        .expect(if upstream_status >= 500 { 3 } else { 1 })
        .mount(&mock_server)
        .await;
    let engine = AliyunKnowledgeEngine::with_config(AliyunConnectorConfig {
        base_url: mock_server.uri(),
        api_key: zeroize::Zeroizing::new("test-api-key".to_string()),
        default_index_id: Some("index-health".to_string()),
        allow_private_network: true,
    });

    assert_eq!(engine.health().await.expect("health").status, expected);
}

#[tokio::test]
async fn aliyun_health_maps_upstream_availability() {
    assert_aliyun_health(200, KnowledgeEngineHealthStatus::Available).await;
    assert_aliyun_health(503, KnowledgeEngineHealthStatus::Degraded).await;
}

#[tokio::test]
async fn aliyun_search_uses_configured_index_id() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/indices/rag/index/retrieve"))
        .and(header("authorization", "Bearer test-api-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": "Success",
            "data": {
                "nodes": [{
                    "metadata": {
                        "doc_id": "doc-42",
                        "_id": "chunk-9",
                        "file_name": "Space Doc"
                    },
                    "score": 0.91,
                    "text": "space scoped aliyun answer"
                }]
            }
        })))
        .mount(&mock_server)
        .await;

    let engine = AliyunKnowledgeEngine::with_config(AliyunConnectorConfig {
        base_url: mock_server.uri(),
        api_key: zeroize::Zeroizing::new("test-api-key".to_string()),
        default_index_id: Some("index-space-42".to_string()),
        allow_private_network: true,
    });
    let result = engine
        .search(
            &provider_execution_context(1, 2, 42, 7, "trace-aliyun-search"),
            KnowledgeEngineSearchRequest {
                tenant_id: 1,
                space_id: 42,
                query: "hello".to_string(),
                top_k: 3,
            },
        )
        .await
        .expect("search");

    assert_eq!(result.implementation_id, ALIYUN_IMPLEMENTATION_ID);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].document.document_id, "42/doc-42#chunk-9");
    assert_eq!(result.hits[0].snippet, "space scoped aliyun answer");
    assert_eq!(result.hits[0].score, Some(0.91));
}

#[tokio::test]
async fn aliyun_read_document_reads_chunk_by_id() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/indices/rag/index/chunklist"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": "Success",
            "data": {
                "nodes": [{
                    "metadata": {
                        "doc_id": "doc-42",
                        "_id": "chunk-9",
                        "file_name": "Space Doc"
                    },
                    "text": "space scoped aliyun answer"
                }]
            }
        })))
        .mount(&mock_server)
        .await;

    let engine = AliyunKnowledgeEngine::with_config(AliyunConnectorConfig {
        base_url: mock_server.uri(),
        api_key: zeroize::Zeroizing::new("test-api-key".to_string()),
        default_index_id: Some("index-space-42".to_string()),
        allow_private_network: true,
    });
    let document = engine
        .read_document(
            &provider_execution_context(1, 2, 42, 7, "trace-aliyun-read"),
            KnowledgeEngineReadRequest {
                tenant_id: 1,
                space_id: 42,
                document_id: "42/doc-42#chunk-9".to_string(),
            },
        )
        .await
        .expect("read document");

    assert_eq!(document.document_id, "42/doc-42#chunk-9");
    assert_eq!(document.title, "Space Doc");
    assert_eq!(document.content, "space scoped aliyun answer");
}
