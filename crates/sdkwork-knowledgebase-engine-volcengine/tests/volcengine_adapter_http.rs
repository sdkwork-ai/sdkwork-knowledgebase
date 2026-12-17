use sdkwork_intelligence_knowledgebase_service::knowledge_engine::KnowledgeEngine;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineHealthStatus, KnowledgeEngineReadRequest, KnowledgeEngineSearchRequest,
};
use sdkwork_knowledgebase_engine_volcengine::{
    VolcengineConnectorConfig, VolcengineKnowledgeEngine, VOLCENGINE_IMPLEMENTATION_ID,
};
use sdkwork_knowledgebase_test_support::provider_execution::provider_execution_context;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn config(base_url: String) -> VolcengineConnectorConfig {
    VolcengineConnectorConfig {
        base_url,
        api_key: zeroize::Zeroizing::new("test-api-key".to_string()),
        project: "default".to_string(),
        default_knowledge_base_id: Some("kb-space-42".to_string()),
        allow_private_network: true,
    }
}

async fn assert_volcengine_health(upstream_status: u16, expected: KnowledgeEngineHealthStatus) {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/knowledge/collection/search_knowledge"))
        .and(header("authorization", "Bearer test-api-key"))
        .respond_with(
            ResponseTemplate::new(upstream_status).set_body_json(serde_json::json!({
                "code": 0,
                "message": "success",
                "data": { "result_list": [], "count": 0 }
            })),
        )
        .expect(if upstream_status >= 500 { 3 } else { 1 })
        .mount(&mock_server)
        .await;
    let engine = VolcengineKnowledgeEngine::with_config(config(mock_server.uri()));

    assert_eq!(engine.health().await.expect("health").status, expected);
}

#[tokio::test]
async fn volcengine_health_maps_upstream_availability() {
    assert_volcengine_health(200, KnowledgeEngineHealthStatus::Available).await;
    assert_volcengine_health(503, KnowledgeEngineHealthStatus::Degraded).await;
}

#[tokio::test]
async fn volcengine_search_uses_knowledge_base_and_returns_hits() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/knowledge/collection/search_knowledge"))
        .and(header("authorization", "Bearer test-api-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0,
            "message": "success",
            "data": {
                "result_list": [{
                    "id": "point-9",
                    "point_id": "point-9",
                    "doc_id": "doc-42",
                    "content": "space scoped volcengine answer",
                    "score": 0.93,
                    "chunk_title": "Space Doc"
                }]
            }
        })))
        .mount(&mock_server)
        .await;

    let engine = VolcengineKnowledgeEngine::with_config(config(mock_server.uri()));
    let result = engine
        .search(
            &provider_execution_context(1, 2, 42, 7, "trace-volcengine-search"),
            KnowledgeEngineSearchRequest {
                tenant_id: 1,
                space_id: 42,
                query: "hello".to_string(),
                top_k: 3,
            },
        )
        .await
        .expect("search");

    assert_eq!(result.implementation_id, VOLCENGINE_IMPLEMENTATION_ID);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].document.document_id, "42/doc-42#point-9");
    assert_eq!(result.hits[0].document.title, "Space Doc");
    assert_eq!(result.hits[0].snippet, "space scoped volcengine answer");
    assert_eq!(result.hits[0].score, Some(0.93));
}

#[tokio::test]
async fn volcengine_read_document_reads_point_by_id() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/knowledge/point/info"))
        .and(header("authorization", "Bearer test-api-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": 0,
            "message": "success",
            "data": {
                "point_id": "point-9",
                "content": "space scoped volcengine answer",
                "chunk_title": "Space Doc"
            }
        })))
        .mount(&mock_server)
        .await;

    let engine = VolcengineKnowledgeEngine::with_config(config(mock_server.uri()));
    let document = engine
        .read_document(
            &provider_execution_context(1, 2, 42, 7, "trace-volcengine-read"),
            KnowledgeEngineReadRequest {
                tenant_id: 1,
                space_id: 42,
                document_id: "42/doc-42#point-9".to_string(),
            },
        )
        .await
        .expect("read document");

    assert_eq!(document.document_id, "42/doc-42#point-9");
    assert_eq!(document.title, "Space Doc");
    assert_eq!(document.content, "space scoped volcengine answer");
}
