use sdkwork_intelligence_knowledgebase_service::knowledge_engine::KnowledgeEngine;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_engine::ExternalKnowledgeEngine;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineCapability, KnowledgeEngineError, KnowledgeEngineListRequest,
};
use sdkwork_knowledgebase_engine_weaviate::{
    WeaviateConnectorConfig, WeaviateKnowledgeEngine, WEAVIATE_IMPLEMENTATION_ID,
};
use sdkwork_knowledgebase_test_support::provider_execution::provider_execution_context;

fn config() -> WeaviateConnectorConfig {
    let base_url = "https://engine.example.invalid".to_string();
    let key = zeroize::Zeroizing::new("test-provider-key".to_string());
    WeaviateConnectorConfig {
        base_url,
        api_key: Some(key),
        default_class_name: Some("KbItem".to_string()),
        title_property: "title".to_string(),
        content_property: "content".to_string(),
        allow_private_network: false,
    }
}

#[test]
fn provider_descriptor_publishes_only_declared_capabilities() {
    let engine = WeaviateKnowledgeEngine::with_config(config());
    let descriptor = engine.descriptor();
    assert_eq!(descriptor.implementation_id, WEAVIATE_IMPLEMENTATION_ID);
    assert!(descriptor.supports(KnowledgeEngineCapability::Health));
    assert!(descriptor.supports(KnowledgeEngineCapability::Search));
    assert!(descriptor.supports(KnowledgeEngineCapability::ReadDocument));
    assert!(!descriptor.supports(KnowledgeEngineCapability::ListDocuments));
    assert_eq!(
        descriptor.supports(KnowledgeEngineCapability::Ingest),
        false
    );
    assert!(!descriptor.supports(KnowledgeEngineCapability::SyncSources));
}

#[tokio::test]
async fn list_documents_reports_unsupported_without_provider_network() {
    let engine = WeaviateKnowledgeEngine::with_config(config());
    let error = engine
        .list_documents(
            &provider_execution_context(1, 2, 42, 7, "trace-contract-list"),
            KnowledgeEngineListRequest {
                tenant_id: 1,
                space_id: 42,
                limit: 10,
            },
        )
        .await
        .expect_err("list_documents must stay capability-disabled");
    assert!(matches!(error, KnowledgeEngineError::Unsupported(_)));
}

#[tokio::test]
async fn sync_sources_reports_unsupported_without_provider_network() {
    let engine = WeaviateKnowledgeEngine::with_config(config());
    let error = engine
        .sync_sources(
            &provider_execution_context(1, 2, 42, 7, "trace-contract-sync"),
            42,
        )
        .await
        .expect_err("sync_sources must stay capability-disabled");
    assert!(matches!(error, KnowledgeEngineError::Unsupported(_)));
}
