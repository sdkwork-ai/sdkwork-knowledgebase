use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::post_service;
use axum::Router;
use sdkwork_knowledgebase_contract::{
    IngestionJob, KnowledgeContextPack, KnowledgeContextPackRequest, KnowledgeDocument,
    KnowledgeDocumentContent, KnowledgeIngestRequest, KnowledgeRetrievalRequest,
    KnowledgeRetrievalResult, KnowledgeSpace,
};
use sdkwork_knowledgebase_mcp_service::{
    knowledge_mcp_http_service, KnowledgeMcpBackend, KnowledgeMcpBackendError,
    KnowledgeMcpHttpConfig, KnowledgeMcpRequestContext, KNOWLEDGE_MCP_USE_PERMISSION,
};
use sdkwork_utils_rust::SdkWorkPageData;
use serde_json::{json, Value};
use tower::ServiceExt;

const ENDPOINT: &str = "/knowledge/v3/api/mcp";

#[derive(Default)]
struct RecordingBackend {
    retrieval_contexts: Mutex<Vec<KnowledgeMcpRequestContext>>,
    retrieval_requests: Mutex<Vec<KnowledgeRetrievalRequest>>,
    context_pack_requests: Mutex<Vec<KnowledgeContextPackRequest>>,
    ingest_requests: Mutex<Vec<KnowledgeIngestRequest>>,
}

#[async_trait]
impl KnowledgeMcpBackend for RecordingBackend {
    async fn list_spaces(
        &self,
        _context: KnowledgeMcpRequestContext,
        _cursor: Option<String>,
        _page_size: Option<u32>,
        _category: Option<sdkwork_knowledgebase_contract::KnowledgeSpaceCategory>,
    ) -> Result<SdkWorkPageData<KnowledgeSpace>, KnowledgeMcpBackendError> {
        Err(KnowledgeMcpBackendError::new("not_used", "not used"))
    }

    async fn list_documents(
        &self,
        _context: KnowledgeMcpRequestContext,
        _space_id: u64,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> Result<SdkWorkPageData<KnowledgeDocument>, KnowledgeMcpBackendError> {
        Err(KnowledgeMcpBackendError::new("not_used", "not used"))
    }

    async fn retrieve_document(
        &self,
        _context: KnowledgeMcpRequestContext,
        _document_id: u64,
    ) -> Result<KnowledgeDocument, KnowledgeMcpBackendError> {
        Err(KnowledgeMcpBackendError::new("not_used", "not used"))
    }

    async fn retrieve_document_content(
        &self,
        _context: KnowledgeMcpRequestContext,
        _document_id: u64,
    ) -> Result<KnowledgeDocumentContent, KnowledgeMcpBackendError> {
        Err(KnowledgeMcpBackendError::new("not_used", "not used"))
    }

    async fn create_retrieval(
        &self,
        context: KnowledgeMcpRequestContext,
        request: KnowledgeRetrievalRequest,
    ) -> Result<KnowledgeRetrievalResult, KnowledgeMcpBackendError> {
        self.retrieval_contexts
            .lock()
            .map_err(|_| KnowledgeMcpBackendError::new("lock", "lock unavailable"))?
            .push(context);
        self.retrieval_requests
            .lock()
            .map_err(|_| KnowledgeMcpBackendError::new("lock", "lock unavailable"))?
            .push(request);
        serde_json::from_value(json!({
            "retrievalId": "91",
            "trace": null,
            "hits": []
        }))
        .map_err(|error| KnowledgeMcpBackendError::new("fixture", error.to_string()))
    }

    async fn create_context_pack(
        &self,
        context: KnowledgeMcpRequestContext,
        request: KnowledgeContextPackRequest,
    ) -> Result<KnowledgeContextPack, KnowledgeMcpBackendError> {
        assert_eq!(context.tenant_id, 100001);
        assert_eq!(context.organization_id, Some(100));
        self.context_pack_requests
            .lock()
            .map_err(|_| KnowledgeMcpBackendError::new("lock", "lock unavailable"))?
            .push(request);
        serde_json::from_value(json!({
            "contextPackId": "92",
            "retrievalId": "91",
            "query": "expense policy",
            "fragments": [],
            "memoryFragments": [],
            "estimatedTokens": 12,
            "citations": [],
            "truncated": false
        }))
        .map_err(|error| KnowledgeMcpBackendError::new("fixture", error.to_string()))
    }

    async fn create_ingest(
        &self,
        context: KnowledgeMcpRequestContext,
        request: KnowledgeIngestRequest,
    ) -> Result<IngestionJob, KnowledgeMcpBackendError> {
        assert_eq!(context.tenant_id, 100001);
        self.ingest_requests
            .lock()
            .map_err(|_| KnowledgeMcpBackendError::new("lock", "lock unavailable"))?
            .push(request);
        serde_json::from_value(json!({
            "id": "93",
            "spaceId": "42",
            "sourceType": "api-ingest",
            "idempotencyKey": "mcp-test-idempotency",
            "state": "queued",
            "errorMessage": null
        }))
        .map_err(|error| KnowledgeMcpBackendError::new("fixture", error.to_string()))
    }
}

async fn inject_test_context(mut request: Request, next: Next) -> Response {
    let permissions = request
        .headers()
        .get("x-test-permissions")
        .and_then(|value| value.to_str().ok())
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|entry| !entry.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        });
    let Some(permissions) = permissions else {
        return (
            StatusCode::UNAUTHORIZED,
            axum::Json(json!({ "error": "authentication_required" })),
        )
            .into_response();
    };
    request.extensions_mut().insert(KnowledgeMcpRequestContext {
        credential_id: "credential-77".to_string(),
        tenant_id: 100001,
        actor_id: Some(30001),
        organization_id: Some(100),
        request_id: "request-mcp-test".to_string(),
        trace_id: Some("trace-mcp-test".to_string()),
        idempotency_key: None,
        permission_scope: permissions,
    });
    next.run(request).await
}

fn app(backend: Arc<RecordingBackend>) -> Router {
    let service = knowledge_mcp_http_service(backend, KnowledgeMcpHttpConfig::default());
    Router::new()
        .route(ENDPOINT, post_service(service))
        .route_layer(middleware::from_fn(inject_test_context))
}

fn request(permissions: Option<&str>, body: Value) -> Request {
    let mut builder = Request::post(ENDPOINT)
        .header("host", "localhost")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream");
    if let Some(permissions) = permissions {
        builder = builder.header("x-test-permissions", permissions);
    }
    builder
        .body(Body::from(body.to_string()))
        .expect("request body")
}

fn initialize_request(id: u64) -> Request {
    request(
        Some("knowledge.mcp.use,knowledge.retrievals.write"),
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "knowledgebase-mcp-test", "version": "1.0.0" }
            }
        }),
    )
}

async fn json_body(response: Response) -> Value {
    let bytes = axum::body::to_bytes(response.into_body(), 2 * 1024 * 1024)
        .await
        .expect("read response");
    serde_json::from_slice(&bytes).expect("JSON response")
}

#[tokio::test]
async fn initialize_requires_an_authenticated_request_context() {
    let backend = Arc::new(RecordingBackend::default());
    let response = app(backend)
        .oneshot(request(None, json!({ "jsonrpc": "2.0", "id": 1 })))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn initialize_returns_the_server_contract_over_stateless_json_http() {
    let backend = Arc::new(RecordingBackend::default());
    let response = app(backend)
        .oneshot(initialize_request(1))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("application/json")));
    let payload = json_body(response).await;
    let result = &payload["result"];
    assert_eq!(
        result["serverInfo"]["name"],
        "sdkwork-knowledgebase-mcp-service"
    );
    assert!(result["capabilities"]["tools"].is_object());
    assert!(result["capabilities"]["resources"].is_object());
}

#[tokio::test]
async fn tools_list_is_filtered_by_verified_permissions() {
    let backend = Arc::new(RecordingBackend::default());
    let response = app(backend)
        .oneshot(request(
            Some("knowledge.mcp.use,knowledge.retrievals.write"),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = json_body(response).await;
    let names = payload["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect::<Vec<_>>();
    assert_eq!(names, vec!["knowledge.search"]);
}

#[tokio::test]
async fn tool_call_uses_server_resolved_identity_and_space_scope() {
    let backend = Arc::new(RecordingBackend::default());
    let response = app(backend.clone())
        .oneshot(request(
            Some("knowledge.mcp.use,knowledge.retrievals.write"),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "knowledge.search",
                    "arguments": {
                        "spaceId": "9223372036854775807",
                        "query": "expense policy",
                        "topK": 3
                    }
                }
            }),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = json_body(response).await;
    assert_ne!(payload["result"]["isError"], Value::Bool(true));
    assert_eq!(payload["result"]["structuredContent"]["retrievalId"], "91");

    let contexts = backend.retrieval_contexts.lock().expect("contexts");
    assert_eq!(contexts.len(), 1);
    assert_eq!(contexts[0].tenant_id, 100001);
    assert_eq!(contexts[0].organization_id, Some(100));
    assert_eq!(contexts[0].credential_id, "credential-77");
    let requests = backend.retrieval_requests.lock().expect("requests");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].bindings[0].space_id, 9223372036854775807);
    assert_eq!(requests[0].top_k, Some(3));
    assert_eq!(requests[0].query, "expense policy");
}

#[tokio::test]
async fn tool_call_denies_missing_operation_permission_without_reaching_the_backend() {
    let backend = Arc::new(RecordingBackend::default());
    let response = app(backend.clone())
        .oneshot(request(
            Some("knowledge.mcp.use"),
            json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": {
                    "name": "knowledge.search",
                    "arguments": { "spaceId": "42", "query": "policy" }
                }
            }),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = json_body(response).await;
    assert_eq!(payload["result"]["isError"], Value::Bool(true));
    let text = payload["result"]["content"][0]["text"]
        .as_str()
        .expect("error text");
    assert!(text.contains("permission_denied"));
    assert!(backend
        .retrieval_contexts
        .lock()
        .expect("contexts")
        .is_empty());
}

#[tokio::test]
async fn capabilities_resource_reflects_the_current_permission_scope() {
    let backend = Arc::new(RecordingBackend::default());
    let response = app(backend)
        .oneshot(request(
            Some("knowledge.mcp.use,knowledge.documents.read"),
            json!({
                "jsonrpc": "2.0",
                "id": 5,
                "method": "resources/read",
                "params": { "uri": "sdkwork://knowledge/mcp/capabilities" }
            }),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = json_body(response).await;
    let text = payload["result"]["contents"][0]["text"]
        .as_str()
        .expect("resource text");
    let capabilities: Value = serde_json::from_str(text).expect("capabilities JSON");
    let tools = capabilities["tools"].as_array().expect("tools");
    assert_eq!(tools.len(), 2);
    assert!(tools.iter().any(|tool| tool == "knowledge.documents.read"));
    assert!(!tools.iter().any(|tool| tool == "knowledge.search"));
    assert_eq!(
        capabilities["authentication"]["requiredPermission"],
        KNOWLEDGE_MCP_USE_PERMISSION
    );
}

#[tokio::test]
async fn context_pack_tool_maps_arguments_to_the_unified_service_request() {
    let backend = Arc::new(RecordingBackend::default());
    let response = app(backend.clone())
        .oneshot(request(
            Some("knowledge.mcp.use,knowledge.context_packs.write"),
            json!({
                "jsonrpc": "2.0",
                "id": 6,
                "method": "tools/call",
                "params": {
                    "name": "knowledge.context_pack",
                    "arguments": {
                        "spaceId": "42",
                        "query": "expense policy",
                        "contextBudgetTokens": 2048
                    }
                }
            }),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = json_body(response).await;
    assert_eq!(
        payload["result"]["structuredContent"]["contextPackId"],
        "92"
    );
    let requests = backend.context_pack_requests.lock().expect("requests");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].bindings[0].space_id, 42);
    assert_eq!(requests[0].tenant_id, 0);
    assert_eq!(requests[0].context_budget_tokens, 2048);
    assert_eq!(requests[0].include_citations, true);
}

#[tokio::test]
async fn ingest_tool_uses_server_scope_and_a_drive_first_ingest_request() {
    let backend = Arc::new(RecordingBackend::default());
    let response = app(backend.clone())
        .oneshot(request(
            Some("knowledge.mcp.use,knowledge.ingests.write"),
            json!({
                "jsonrpc": "2.0",
                "id": 7,
                "method": "tools/call",
                "params": {
                    "name": "knowledge.documents.ingest",
                    "arguments": {
                        "spaceId": "42",
                        "title": "Policy update",
                        "payloadMarkdown": "# Policy\n\nExpenses are reviewed.",
                        "idempotencyKey": "idem-policy-1"
                    }
                }
            }),
        ))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = json_body(response).await;
    assert_eq!(
        payload["result"]["structuredContent"]["idempotencyKey"],
        "mcp-test-idempotency"
    );
    let requests = backend.ingest_requests.lock().expect("requests");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].space_id, 42);
    assert_eq!(requests[0].title, "Policy update");
    assert_eq!(requests[0].idempotency_key, "idem-policy-1");
    assert!(requests[0]
        .payload_markdown
        .contains("Expenses are reviewed."));
}
