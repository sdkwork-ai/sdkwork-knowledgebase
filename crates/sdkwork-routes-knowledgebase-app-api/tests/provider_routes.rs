use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use sdkwork_knowledgebase_contract::provider_binding::{
    KnowledgeEngineProviderBinding, KnowledgeEngineProviderBindingState,
    KnowledgeEngineProviderCatalog, KnowledgeSpaceProviderSelection,
    UpdateKnowledgeSpaceProviderRequest,
};
use sdkwork_knowledgebase_contract::rag::KnowledgeAgentKnowledgeMode;
use sdkwork_routes_knowledgebase_app_api::{
    build_router_with_shared_app_api, ApiResult, KnowledgeAppApi, KnowledgeAppRequestContext,
};
use sdkwork_utils_rust::{PageInfo, PageMode, SdkWorkPageData};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tower::util::ServiceExt;

#[derive(Clone, Default)]
struct RecordingProviderAppApi {
    calls: Arc<Mutex<Vec<String>>>,
    switch_request: Arc<Mutex<Option<UpdateKnowledgeSpaceProviderRequest>>>,
}

impl RecordingProviderAppApi {
    fn record(&self, operation: &str) {
        self.calls.lock().unwrap().push(operation.to_string());
    }
}

#[async_trait]
impl KnowledgeAppApi for RecordingProviderAppApi {
    async fn retrieve_provider_catalog(
        &self,
        _context: KnowledgeAppRequestContext,
    ) -> ApiResult<KnowledgeEngineProviderCatalog> {
        self.record("providerCatalog.retrieve");
        Ok(KnowledgeEngineProviderCatalog {
            providers: Vec::new(),
        })
    }

    async fn list_space_provider_bindings(
        &self,
        _context: KnowledgeAppRequestContext,
        _space_id: u64,
        _lifecycle_state: Option<KnowledgeEngineProviderBindingState>,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> ApiResult<SdkWorkPageData<KnowledgeEngineProviderBinding>> {
        self.record("spaces.providerBindings.list");
        Ok(SdkWorkPageData {
            items: Vec::new(),
            page_info: PageInfo {
                mode: PageMode::Cursor,
                page: None,
                page_size: Some(20),
                total_items: None,
                total_pages: None,
                next_cursor: None,
                has_more: Some(false),
            },
        })
    }

    async fn switch_space_provider(
        &self,
        _context: KnowledgeAppRequestContext,
        space_id: u64,
        request: UpdateKnowledgeSpaceProviderRequest,
    ) -> ApiResult<KnowledgeSpaceProviderSelection> {
        self.record("spaces.provider.update");
        *self.switch_request.lock().unwrap() = Some(request.clone());
        Ok(KnowledgeSpaceProviderSelection {
            space_id,
            knowledge_mode: KnowledgeAgentKnowledgeMode::External,
            implementation_id: request.implementation_id,
            display_name: "RAGFlow".to_string(),
            binding: None,
            capabilities: Vec::new(),
        })
    }
}

fn app_context() -> KnowledgeAppRequestContext {
    KnowledgeAppRequestContext {
        tenant_id: 100001,
        actor_id: Some(30001),
        organization_id: None,
        session_id: None,
        request_id: "provider-route-test".to_string(),
        trace_id: None,
        idempotency_key: None,
    }
}

async fn response_json(response: axum::response::Response) -> Value {
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("response body");
    serde_json::from_slice(&bytes).expect("response JSON")
}

#[tokio::test]
async fn provider_catalog_and_bindings_routes_return_standard_envelopes() {
    let api = RecordingProviderAppApi::default();
    let app = build_router_with_shared_app_api(Arc::new(api.clone()));

    let catalog = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/app/v3/api/knowledge/provider_catalog")
                .extension(app_context())
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(catalog.status(), StatusCode::OK);
    let catalog_body = response_json(catalog).await;
    assert_eq!(catalog_body["code"], 0);
    assert_eq!(
        catalog_body["data"]["item"]["providers"],
        Value::Array(Vec::new())
    );

    let bindings = app
        .oneshot(
            Request::builder()
                .uri("/app/v3/api/knowledge/spaces/42/provider_bindings?page_size=20")
                .extension(app_context())
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bindings.status(), StatusCode::OK);
    let bindings_body = response_json(bindings).await;
    assert_eq!(bindings_body["code"], 0);
    assert_eq!(bindings_body["data"]["items"], Value::Array(Vec::new()));
    assert_eq!(bindings_body["data"]["pageInfo"]["mode"], "cursor");
    assert_eq!(
        api.calls.lock().unwrap().as_slice(),
        ["providerCatalog.retrieve", "spaces.providerBindings.list"]
    );
}

#[tokio::test]
async fn provider_switch_route_forwards_implementation_and_binding_selection() {
    let api = RecordingProviderAppApi::default();
    let app = build_router_with_shared_app_api(Arc::new(api.clone()));

    let response = app
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/app/v3/api/knowledge/spaces/42/provider")
                .header(header::CONTENT_TYPE, "application/json")
                .extension(app_context())
                .body(Body::from(
                    r#"{"implementationId":"engine.knowledge.external.ragflow","bindingId":"7","expectedBindingVersion":"3"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["code"], 0);
    assert_eq!(body["data"]["item"]["spaceId"], "42");
    assert_eq!(body["data"]["item"]["knowledgeMode"], "external");
    assert_eq!(
        body["data"]["item"]["implementationId"],
        "engine.knowledge.external.ragflow"
    );
    let recorded = api
        .switch_request
        .lock()
        .unwrap()
        .clone()
        .expect("switch request");
    assert_eq!(recorded.binding_id, Some(7));
    assert_eq!(recorded.expected_binding_version, Some(3));
}
