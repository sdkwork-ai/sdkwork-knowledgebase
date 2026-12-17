use sdkwork_intelligence_knowledgebase_service::knowledge_engine::KnowledgeEngine;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineHealthStatus, KnowledgeEngineReadRequest, KnowledgeEngineSearchRequest,
};
use sdkwork_knowledgebase_engine_tencentcloud::{
    TencentcloudConnectorConfig, TencentcloudKnowledgeEngine, TENCENTCLOUD_IMPLEMENTATION_ID,
};
use sdkwork_knowledgebase_test_support::provider_execution::provider_execution_context;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn config(base_url: String) -> TencentcloudConnectorConfig {
    TencentcloudConnectorConfig {
        base_url,
        region: "ap-guangzhou".to_string(),
        secret_id: zeroize::Zeroizing::new("AKID-test".to_string()),
        secret_key: zeroize::Zeroizing::new("secret-test".to_string()),
        default_knowledge_base_id: Some("kb-space-42".to_string()),
        allow_private_network: true,
    }
}

async fn assert_tencentcloud_health(upstream_status: u16, expected: KnowledgeEngineHealthStatus) {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/"))
        .respond_with(
            ResponseTemplate::new(upstream_status).set_body_json(serde_json::json!({
                "Response": {
                    "Records": [],
                    "TotalCount": 0,
                    "RequestId": "request-health"
                }
            })),
        )
        .expect(if upstream_status >= 500 { 3 } else { 1 })
        .mount(&mock_server)
        .await;
    let engine = TencentcloudKnowledgeEngine::with_config(config(mock_server.uri()));

    assert_eq!(engine.health().await.expect("health").status, expected);
}

#[tokio::test]
async fn tencentcloud_health_maps_upstream_availability() {
    assert_tencentcloud_health(200, KnowledgeEngineHealthStatus::Available).await;
    assert_tencentcloud_health(503, KnowledgeEngineHealthStatus::Degraded).await;
}

#[tokio::test]
async fn tencentcloud_search_returns_retrieval_records() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "Response": {
                "Records": [{
                    "Title": "My Doc",
                    "Content": "space scoped tencentcloud answer",
                    "Score": 0.89,
                    "Metadata": { "Type": "DOC", "ResultSource": "SEMANTIC" }
                }],
                "TotalCount": 1,
                "RequestId": "request-search"
            }
        })))
        .mount(&mock_server)
        .await;

    let engine = TencentcloudKnowledgeEngine::with_config(config(mock_server.uri()));
    let result = engine
        .search(
            &provider_execution_context(1, 2, 42, 7, "trace-tencentcloud-search"),
            KnowledgeEngineSearchRequest {
                tenant_id: 1,
                space_id: 42,
                query: "hello".to_string(),
                top_k: 3,
            },
        )
        .await
        .expect("search");

    assert_eq!(result.implementation_id, TENCENTCLOUD_IMPLEMENTATION_ID);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].document.document_id, "42/My Doc#0");
    assert_eq!(result.hits[0].document.title, "My Doc");
    assert_eq!(result.hits[0].snippet, "space scoped tencentcloud answer");
    assert_eq!(result.hits[0].score, Some(0.89));
}

#[tokio::test]
async fn tencentcloud_read_document_reads_retrieved_record() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "Response": {
                "Records": [{
                    "Title": "My Doc",
                    "Content": "space scoped tencentcloud answer",
                    "Score": 0.89
                }],
                "TotalCount": 1,
                "RequestId": "request-read"
            }
        })))
        .mount(&mock_server)
        .await;

    let engine = TencentcloudKnowledgeEngine::with_config(config(mock_server.uri()));
    let document = engine
        .read_document(
            &provider_execution_context(1, 2, 42, 7, "trace-tencentcloud-read"),
            KnowledgeEngineReadRequest {
                tenant_id: 1,
                space_id: 42,
                document_id: "42/My Doc#0".to_string(),
            },
        )
        .await
        .expect("read document");

    assert_eq!(document.document_id, "42/My Doc#0");
    assert_eq!(document.title, "My Doc");
    assert_eq!(document.content, "space scoped tencentcloud answer");
}
