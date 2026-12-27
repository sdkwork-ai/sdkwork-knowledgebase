use async_trait::async_trait;
use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
    response::Response,
};
use sdkwork_knowledgebase_contract::{
    CreateKnowledgeSpaceCategoryRequest, KnowledgeSpaceCategory,
    UpdateKnowledgeSpaceCategoryRequest,
};
use sdkwork_routes_knowledgebase_app_api::{
    build_router_with_app_api, ApiError, ApiResult, KnowledgeAppApi, KnowledgeAppRequestContext,
};
use sdkwork_utils_rust::{PageInfo, PageMode, SdkWorkPageData};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const TENANT_ID: u64 = 100_001;
const ORGANIZATION_ID: u64 = 200_001;
const ACTOR_ID: u64 = 300_001;
const CATEGORY_ID: u64 = 535_000_000_000_000_001;

fn request_context() -> KnowledgeAppRequestContext {
    KnowledgeAppRequestContext {
        tenant_id: TENANT_ID,
        actor_id: Some(ACTOR_ID),
        organization_id: Some(ORGANIZATION_ID),
        session_id: Some("session-category-routes".to_string()),
        request_id: "request-category-routes".to_string(),
        trace_id: Some("trace-category-routes".to_string()),
        idempotency_key: None,
    }
}

fn category(id: u64, code: &str, name: &str, is_system: bool) -> KnowledgeSpaceCategory {
    KnowledgeSpaceCategory {
        id,
        uuid: format!("category-uuid-{id}"),
        code: code.to_string(),
        name: name.to_string(),
        description: Some("Category description".to_string()),
        sort_order: 200,
        is_system,
        created_by: ACTOR_ID,
    }
}

#[derive(Debug, Clone)]
struct CategoryCall {
    operation: &'static str,
    context: KnowledgeAppRequestContext,
    category_id: Option<u64>,
    cursor: Option<String>,
    page_size: Option<u32>,
    create: Option<CreateKnowledgeSpaceCategoryRequest>,
    update: Option<UpdateKnowledgeSpaceCategoryRequest>,
}

#[derive(Clone, Default)]
struct RecordingCategoryApi {
    calls: Arc<Mutex<Vec<CategoryCall>>>,
    fail_delete: Arc<Mutex<bool>>,
}

impl RecordingCategoryApi {
    fn with_delete_conflict() -> Self {
        Self {
            calls: Arc::default(),
            fail_delete: Arc::new(Mutex::new(true)),
        }
    }

    fn calls(&self) -> Vec<CategoryCall> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl KnowledgeAppApi for RecordingCategoryApi {
    async fn list_space_categories(
        &self,
        context: KnowledgeAppRequestContext,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> ApiResult<SdkWorkPageData<KnowledgeSpaceCategory>> {
        self.calls.lock().unwrap().push(CategoryCall {
            operation: "list",
            context,
            category_id: None,
            cursor,
            page_size,
            create: None,
            update: None,
        });
        Ok(SdkWorkPageData {
            items: vec![
                category(CATEGORY_ID, "general", "General", true),
                category(CATEGORY_ID + 1, "briefing", "Briefing", false),
            ],
            page_info: PageInfo {
                mode: PageMode::Cursor,
                page: None,
                page_size: Some(page_size.unwrap_or(20) as i32),
                total_items: None,
                total_pages: None,
                next_cursor: Some("535000000000000001".to_string()),
                has_more: Some(true),
            },
        })
    }

    async fn create_space_category(
        &self,
        context: KnowledgeAppRequestContext,
        request: CreateKnowledgeSpaceCategoryRequest,
    ) -> ApiResult<KnowledgeSpaceCategory> {
        self.calls.lock().unwrap().push(CategoryCall {
            operation: "create",
            context,
            category_id: None,
            cursor: None,
            page_size: None,
            create: Some(request.clone()),
            update: None,
        });
        Ok(category(
            CATEGORY_ID + 2,
            &request.code,
            &request.name,
            false,
        ))
    }

    async fn retrieve_space_category(
        &self,
        context: KnowledgeAppRequestContext,
        category_id: u64,
    ) -> ApiResult<KnowledgeSpaceCategory> {
        self.calls.lock().unwrap().push(CategoryCall {
            operation: "retrieve",
            context,
            category_id: Some(category_id),
            cursor: None,
            page_size: None,
            create: None,
            update: None,
        });
        Ok(category(category_id, "briefing", "Briefing", false))
    }

    async fn update_space_category(
        &self,
        context: KnowledgeAppRequestContext,
        category_id: u64,
        request: UpdateKnowledgeSpaceCategoryRequest,
    ) -> ApiResult<KnowledgeSpaceCategory> {
        self.calls.lock().unwrap().push(CategoryCall {
            operation: "update",
            context,
            category_id: Some(category_id),
            cursor: None,
            page_size: None,
            create: None,
            update: Some(request.clone()),
        });
        Ok(category(
            category_id,
            "briefing",
            request.name.as_deref().unwrap_or("Briefing"),
            false,
        ))
    }

    async fn delete_space_category(
        &self,
        context: KnowledgeAppRequestContext,
        category_id: u64,
    ) -> ApiResult<()> {
        self.calls.lock().unwrap().push(CategoryCall {
            operation: "delete",
            context,
            category_id: Some(category_id),
            cursor: None,
            page_size: None,
            create: None,
            update: None,
        });
        if *self.fail_delete.lock().unwrap() {
            return Err(ApiError::conflict(
                "knowledge_space_category_conflict",
                "system knowledge space categories cannot be deleted",
            ));
        }
        Ok(())
    }
}

async fn send(app: axum::Router, method: &str, uri: &str, body: Option<Value>) -> Response {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .extension(request_context());
    let request = match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("request"),
        None => {
            builder = builder.header(header::ACCEPT, "application/json");
            builder.body(Body::empty()).expect("request")
        }
    };
    app.oneshot(request).await.expect("response")
}

async fn response_json(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("response body");
    serde_json::from_slice(&bytes).expect("response JSON")
}

#[tokio::test]
async fn space_category_routes_forward_context_and_return_standard_envelopes() {
    let api = RecordingCategoryApi::default();
    let app = build_router_with_app_api(api.clone());

    let list = send(
        app.clone(),
        "GET",
        &format!("/app/v3/api/knowledge/space_categories?cursor=abc&page_size=50"),
        None,
    )
    .await;
    assert_eq!(list.status(), StatusCode::OK);
    let list_json = response_json(list).await;
    assert_eq!(list_json["code"], 0);
    assert_eq!(list_json["data"]["items"][0]["code"], "general");
    assert_eq!(list_json["data"]["items"][0]["id"], CATEGORY_ID.to_string());
    assert_eq!(list_json["data"]["items"][1]["code"], "briefing");
    assert_eq!(
        list_json["data"]["pageInfo"]["nextCursor"],
        "535000000000000001"
    );
    assert_eq!(list_json["data"]["pageInfo"]["hasMore"], true);

    let created = send(
        app.clone(),
        "POST",
        "/app/v3/api/knowledge/space_categories",
        Some(json!({"code": "briefing", "name": "Briefing", "sortOrder": 210})),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let created_json = response_json(created).await;
    assert_eq!(created_json["code"], 0);
    assert_eq!(created_json["data"]["item"]["code"], "briefing");
    assert_eq!(created_json["data"]["item"]["isSystem"], false);

    let category_id = CATEGORY_ID + 1;
    let retrieved = send(
        app.clone(),
        "GET",
        &format!("/app/v3/api/knowledge/space_categories/{category_id}"),
        None,
    )
    .await;
    assert_eq!(retrieved.status(), StatusCode::OK);
    let retrieved_json = response_json(retrieved).await;
    assert_eq!(
        retrieved_json["data"]["item"]["id"],
        category_id.to_string()
    );

    let updated = send(
        app.clone(),
        "PATCH",
        &format!("/app/v3/api/knowledge/space_categories/{category_id}"),
        Some(json!({"name": "Team Briefing", "description": null, "sortOrder": 5})),
    )
    .await;
    assert_eq!(updated.status(), StatusCode::OK);
    let updated_json = response_json(updated).await;
    assert_eq!(updated_json["data"]["item"]["name"], "Team Briefing");

    let calls = api.calls();
    assert_eq!(calls.len(), 4);
    assert!(calls.iter().all(|call| call.context == request_context()));
    assert_eq!(calls[0].operation, "list");
    assert_eq!(calls[0].cursor.as_deref(), Some("abc"));
    assert_eq!(calls[0].page_size, Some(50));
    assert_eq!(calls[1].operation, "create");
    assert_eq!(calls[1].create.as_ref().unwrap().code, "briefing");
    assert_eq!(calls[1].create.as_ref().unwrap().sort_order, Some(210));
    assert_eq!(calls[2].operation, "retrieve");
    assert_eq!(calls[2].category_id, Some(category_id));
    assert_eq!(calls[3].operation, "update");
    assert_eq!(calls[3].category_id, Some(category_id));
    assert_eq!(
        calls[3].update.as_ref().unwrap().name.as_deref(),
        Some("Team Briefing")
    );
    assert_eq!(calls[3].update.as_ref().unwrap().sort_order, Some(5));
}

#[tokio::test]
async fn space_category_delete_returns_no_content_and_conflicts_map_to_problem_details() {
    let success_api = RecordingCategoryApi::default();
    // Switch the fake to success by clearing the deletion conflict flag.
    *success_api.fail_delete.lock().unwrap() = false;
    let app = build_router_with_app_api(success_api.clone());
    let deleted = send(
        app,
        "DELETE",
        &format!("/app/v3/api/knowledge/space_categories/{CATEGORY_ID}"),
        None,
    )
    .await;
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

    let conflict_api = RecordingCategoryApi::with_delete_conflict();
    let conflict_app = build_router_with_app_api(conflict_api.clone());
    let conflict = send(
        conflict_app,
        "DELETE",
        &format!("/app/v3/api/knowledge/space_categories/{CATEGORY_ID}"),
        None,
    )
    .await;
    assert_eq!(conflict.status(), StatusCode::CONFLICT);
    assert_eq!(
        conflict.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
    let problem = response_json(conflict).await;
    assert_eq!(problem["status"], 409);
    assert_eq!(problem["code"], 40901);
}
