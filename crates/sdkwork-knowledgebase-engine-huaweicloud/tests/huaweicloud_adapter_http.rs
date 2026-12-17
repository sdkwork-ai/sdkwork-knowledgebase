use sdkwork_intelligence_knowledgebase_service::knowledge_engine::KnowledgeEngine;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineHealthStatus, KnowledgeEngineReadRequest, KnowledgeEngineSearchRequest,
};
use sdkwork_knowledgebase_engine_huaweicloud::{
    HuaweicloudConnectorConfig, HuaweicloudKnowledgeEngine, HUAWEICLOUD_IMPLEMENTATION_ID,
};
use sdkwork_knowledgebase_test_support::provider_execution::provider_execution_context;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn config(base_url: String) -> HuaweicloudConnectorConfig {
    HuaweicloudConnectorConfig {
        base_url,
        api_key: zeroize::Zeroizing::new("test-api-key".to_string()),
        default_knowledge_base_id: Some("kb-space-42".to_string()),
        allow_private_network: true,
    }
}

async fn assert_huaweicloud_health(upstream_status: u16, expected: KnowledgeEngineHealthStatus) {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/knowledge-bases/kb-space-42/embed-datas"))
        .and(header("authorization", "Bearer test-api-key"))
        .respond_with(
            ResponseTemplate::new(upstream_status).set_body_json(serde_json::json!({
                "data": []
            })),
        )
        .expect(if upstream_status >= 500 { 3 } else { 1 })
        .mount(&mock_server)
        .await;
    let engine = HuaweicloudKnowledgeEngine::with_config(config(mock_server.uri()));

    assert_eq!(engine.health().await.expect("health").status, expected);
}

#[tokio::test]
async fn huaweicloud_health_maps_upstream_availability() {
    assert_huaweicloud_health(200, KnowledgeEngineHealthStatus::Available).await;
    assert_huaweicloud_health(503, KnowledgeEngineHealthStatus::Degraded).await;
}

#[tokio::test]
async fn huaweicloud_search_uses_knowledge_base_and_returns_hits() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/knowledge-bases/kb-space-42/embed-datas"))
        .and(header("authorization", "Bearer test-api-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "data": [{
                "id": "chunk-9",
                "document": "space scoped huaweicloud answer",
                "chunk": "space scoped huaweicloud answer",
                "similarity": 0.87,
                "metadata": {
                    "order": 10,
                    "file_name": "Space Doc",
                    "path": "Space Doc"
                }
            }]
        })))
        .mount(&mock_server)
        .await;

    let engine = HuaweicloudKnowledgeEngine::with_config(config(mock_server.uri()));
    let result = engine
        .search(
            &provider_execution_context(1, 2, 42, 7, "trace-huaweicloud-search"),
            KnowledgeEngineSearchRequest {
                tenant_id: 1,
                space_id: 42,
                query: "hello".to_string(),
                top_k: 3,
            },
        )
        .await
        .expect("search");

    assert_eq!(result.implementation_id, HUAWEICLOUD_IMPLEMENTATION_ID);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].document.document_id, "42/Space Doc#chunk-9");
    assert_eq!(result.hits[0].document.title, "Space Doc");
    assert_eq!(result.hits[0].snippet, "space scoped huaweicloud answer");
    assert_eq!(result.hits[0].score, Some(0.87));
}

#[tokio::test]
async fn huaweicloud_read_document_reads_chunk_by_id() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/knowledge-bases/kb-space-42/embed-datas"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "data": [{
                "id": "chunk-9",
                "document": "space scoped huaweicloud answer",
                "chunk": "space scoped huaweicloud answer",
                "similarity": 0.87,
                "metadata": { "file_name": "Space Doc" }
            }]
        })))
        .mount(&mock_server)
        .await;

    let engine = HuaweicloudKnowledgeEngine::with_config(config(mock_server.uri()));
    let document = engine
        .read_document(
            &provider_execution_context(1, 2, 42, 7, "trace-huaweicloud-read"),
            KnowledgeEngineReadRequest {
                tenant_id: 1,
                space_id: 42,
                document_id: "42/Space Doc#chunk-9".to_string(),
            },
        )
        .await
        .expect("read document");

    assert_eq!(document.document_id, "42/Space Doc#chunk-9");
    assert_eq!(document.title, "Space Doc");
    assert_eq!(document.content, "space scoped huaweicloud answer");
}
