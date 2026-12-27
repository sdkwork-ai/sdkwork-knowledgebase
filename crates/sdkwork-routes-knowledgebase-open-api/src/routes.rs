use axum::{
    extract::Request,
    extract::{FromRequestParts, Path, Query, State},
    http::{request::Parts, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, post_service, put},
    Json, Router,
};
use sdkwork_knowledgebase_contract::provider_binding::{
    KnowledgeEngineProviderBindingState, UpdateKnowledgeSpaceProviderRequest,
};
use sdkwork_knowledgebase_contract::{
    KnowledgeBrowserListData, KnowledgeBrowserView, KnowledgeContextPackRequest,
    KnowledgeIngestRequest, KnowledgeRetrievalRequest, KnowledgeSpaceCategory, KnowledgeSpaceScope,
    ListKnowledgeBrowserRequest,
};
use sdkwork_knowledgebase_mcp_service::{
    knowledge_mcp_http_config_from_env, knowledge_mcp_http_service, KnowledgeMcpRequestContext,
};
use sdkwork_routes_knowledgebase_backend_api::{health, KnowledgebaseReadinessCheck};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{
    auth::{require_context, RequiredOpenContext},
    paths, ApiProblem, ApiResult, KnowledgeOpenApi, KnowledgeOpenApiRequestContext,
};

#[derive(Clone)]
struct OpenState {
    api: Arc<dyn KnowledgeOpenApi>,
}

pub fn build_router_with_open_api<A>(api: A) -> Router
where
    A: KnowledgeOpenApi,
{
    build_router_with_shared_open_api(Arc::new(api))
}

pub fn build_router_with_shared_open_api(api: Arc<dyn KnowledgeOpenApi>) -> Router {
    build_router_with_shared_open_api_and_readiness(api, None)
}

pub fn build_router_with_shared_open_api_and_readiness(
    api: Arc<dyn KnowledgeOpenApi>,
    readiness: Option<KnowledgebaseReadinessCheck>,
) -> Router {
    health::mount_knowledgebase_infra_routes(
        build_business_router_with_shared_open_api(api),
        health::knowledgebase_service_router_config(readiness),
    )
}

pub fn build_business_router_with_shared_open_api(api: Arc<dyn KnowledgeOpenApi>) -> Router {
    let mcp_backend = api.knowledge_mcp_backend();
    let business = Router::new()
        .route(paths::RETRIEVALS, post(create_retrieval))
        .route(paths::RETRIEVAL, get(retrieve_retrieval))
        .route(paths::CONTEXT_PACKS, post(create_context_pack))
        .route(paths::INGESTS, post(create_ingest))
        .route(paths::INGEST, get(retrieve_ingest))
        .route(paths::DOCUMENTS, get(list_documents))
        .route(paths::DOCUMENT, get(retrieve_document))
        .route(paths::DOCUMENT_CONTENT, get(retrieve_document_content))
        .route(paths::DOCUMENT_VERSIONS, get(list_document_versions))
        .route(paths::SPACES, get(list_spaces))
        .route(paths::SPACE, get(retrieve_space))
        .route(paths::SPACE_BROWSER, get(list_browser))
        .route(paths::PROVIDER_CATALOG, get(retrieve_provider_catalog))
        .route(
            paths::SPACE_PROVIDER_BINDINGS,
            get(list_space_provider_bindings),
        )
        .route(paths::SPACE_PROVIDER, put(switch_space_provider));
    let business = if let Some(backend) = mcp_backend {
        let mcp_service = knowledge_mcp_http_service(backend, knowledge_mcp_http_config_from_env());
        let mcp_router = Router::new()
            .route(paths::MCP, post_service(mcp_service))
            .route_layer(middleware::from_fn(inject_mcp_request_context));
        business.merge(mcp_router)
    } else {
        business
    };
    business
        // Explicit transport-level request body bound: the largest Open API payload is the
        // 512 KiB markdown ingest envelope, so 1 MiB leaves headroom while rejecting
        // oversized bodies before JSON deserialization.
        .layer(axum::extract::DefaultBodyLimit::max(1_048_576))
        .with_state(OpenState { api })
}

/// Bridges the authenticated open-api principal into the MCP protocol adapter.
/// The route lives behind the same Web Framework layer, so a missing verified
/// context is rejected before initialize or any tool call is processed.
async fn inject_mcp_request_context(mut request: Request, next: Next) -> Response {
    let Some(open_context) = request
        .extensions()
        .get::<KnowledgeOpenApiRequestContext>()
        .cloned()
    else {
        return ApiProblem::new(
            StatusCode::UNAUTHORIZED,
            "missing_open_api_request_context",
            "authenticated open-api request context is required for MCP",
        )
        .into_response();
    };
    let context = KnowledgeMcpRequestContext {
        credential_id: open_context.api_key_id,
        tenant_id: open_context.tenant_id,
        actor_id: open_context.actor_id,
        organization_id: open_context.organization_id,
        request_id: open_context.request_id,
        trace_id: open_context.trace_id,
        idempotency_key: open_context.idempotency_key,
        permission_scope: open_context.permission_scope,
    };
    request.extensions_mut().insert(context);
    next.run(request).await
}

pub fn gateway_mount_business(api: Arc<dyn KnowledgeOpenApi>) -> Router {
    build_business_router_with_shared_open_api(api)
}

async fn create_retrieval(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Json(request): Json<KnowledgeRetrievalRequest>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    let tenant_id = context.tenant_id;
    let actor_id = context.actor_id;
    created_json(
        state
            .api
            .create_retrieval(
                context,
                request.with_tenant_id(tenant_id).with_actor_id(actor_id),
            )
            .await,
    )
}

async fn retrieve_retrieval(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Path(retrieval_id): Path<u64>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_json(state.api.retrieve_retrieval(context, retrieval_id).await)
}

async fn create_context_pack(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Json(request): Json<KnowledgeContextPackRequest>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    let tenant_id = context.tenant_id;
    let actor_id = context.actor_id;
    created_json(
        state
            .api
            .create_context_pack(
                context,
                request.with_tenant_id(tenant_id).with_actor_id(actor_id),
            )
            .await,
    )
}

async fn create_ingest(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Json(request): Json<KnowledgeIngestRequest>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    created_json(state.api.create_ingest(context, request).await)
}

async fn retrieve_ingest(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Path(ingest_id): Path<u64>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_json(state.api.retrieve_ingest(context, ingest_id).await)
}

async fn list_documents(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    CheckedQuery(query): CheckedQuery<ListDocumentsQuery>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_list_json(
        state
            .api
            .list_documents(context, query.space_id, query.cursor, query.page_size)
            .await,
    )
}

async fn retrieve_document(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Path(document_id): Path<u64>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_json(state.api.retrieve_document(context, document_id).await)
}

async fn retrieve_document_content(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Path(document_id): Path<u64>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_json(
        state
            .api
            .retrieve_document_content(context, document_id)
            .await,
    )
}

async fn list_document_versions(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Path(document_id): Path<u64>,
    CheckedQuery(query): CheckedQuery<ListDocumentVersionsQuery>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_list_json(
        state
            .api
            .list_document_versions(context, document_id, query.cursor, query.page_size)
            .await,
    )
}

async fn list_spaces(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    CheckedQuery(query): CheckedQuery<ListSpacesQuery>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_list_json(
        state
            .api
            .list_spaces(
                context,
                query.cursor,
                query.page_size,
                query.scope,
                query.category,
            )
            .await,
    )
}

async fn retrieve_space(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Path(space_id): Path<u64>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_json(state.api.retrieve_space(context, space_id).await)
}

async fn list_browser(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Path(space_id): Path<u64>,
    CheckedQuery(query): CheckedQuery<ListBrowserQuery>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    let view = parse_view(query.view.as_deref())?;
    ok_browser_list_json(
        state
            .api
            .list_browser(
                context,
                ListKnowledgeBrowserRequest {
                    space_id,
                    parent_id: query.parent_id,
                    view,
                    cursor: query.cursor,
                    page_size: query.page_size,
                },
            )
            .await,
    )
}

async fn retrieve_provider_catalog(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_json(state.api.retrieve_provider_catalog(context).await)
}

async fn list_space_provider_bindings(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Path(space_id): Path<u64>,
    CheckedQuery(query): CheckedQuery<ListProviderBindingsQuery>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_list_json(
        state
            .api
            .list_space_provider_bindings(
                context,
                space_id,
                query.lifecycle_state,
                query.cursor,
                query.page_size,
            )
            .await,
    )
}

async fn switch_space_provider(
    State(state): State<OpenState>,
    context: RequiredOpenContext,
    Path(space_id): Path<u64>,
    Json(request): Json<UpdateKnowledgeSpaceProviderRequest>,
) -> Result<Response, ApiProblem> {
    let context = require_context(context)?;
    ok_json(
        state
            .api
            .switch_space_provider(context, space_id, request)
            .await,
    )
}

fn ok_list_json<T>(
    result: ApiResult<sdkwork_utils_rust::SdkWorkPageData<T>>,
) -> Result<Response, ApiProblem>
where
    T: Serialize,
{
    result
        .map(|value| {
            sdkwork_knowledgebase_observability::request_correlation::success_list_json_response(
                StatusCode::OK,
                value,
            )
        })
        .map_err(ApiProblem::from)
}

fn ok_browser_list_json(
    result: ApiResult<KnowledgeBrowserListData>,
) -> Result<Response, ApiProblem> {
    result
        .map(|value| {
            sdkwork_knowledgebase_observability::request_correlation::success_browser_list_json_response(
                StatusCode::OK,
                value,
            )
        })
        .map_err(ApiProblem::from)
}

fn ok_json<T>(result: ApiResult<T>) -> Result<Response, ApiProblem>
where
    T: Serialize,
{
    result
        .map(|value| {
            sdkwork_knowledgebase_observability::request_correlation::success_json_response(
                StatusCode::OK,
                value,
            )
        })
        .map_err(ApiProblem::from)
}

fn created_json<T>(result: ApiResult<T>) -> Result<Response, ApiProblem>
where
    T: Serialize,
{
    result
        .map(|value| {
            sdkwork_knowledgebase_observability::request_correlation::success_json_response(
                StatusCode::CREATED,
                value,
            )
        })
        .map_err(ApiProblem::from)
}

// Query parameter names follow the API_SPEC §13 lower_snake_case canonical form.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListDocumentsQuery {
    space_id: u64,
    cursor: Option<String>,
    #[serde(rename = "page_size")]
    page_size: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListSpacesQuery {
    scope: Option<KnowledgeSpaceScope>,
    category: Option<KnowledgeSpaceCategory>,
    cursor: Option<String>,
    #[serde(rename = "page_size")]
    page_size: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListDocumentVersionsQuery {
    cursor: Option<String>,
    #[serde(rename = "page_size")]
    page_size: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListBrowserQuery {
    view: Option<String>,
    parent_id: Option<String>,
    cursor: Option<String>,
    #[serde(rename = "page_size")]
    page_size: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListProviderBindingsQuery {
    lifecycle_state: Option<KnowledgeEngineProviderBindingState>,
    cursor: Option<String>,
    #[serde(rename = "page_size")]
    page_size: Option<u32>,
}

/// Query extractor that rejects forbidden pagination aliases (PAGINATION_SPEC
/// §3.1) BEFORE serde deserialization, and converts deserialization failures
/// (including unknown parameters rejected by `deny_unknown_fields`) into the
/// standard problem+json envelope instead of axum's plain-text 400, matching
/// the app-api `CheckedQuery` error contract.
struct CheckedQuery<T>(T);

impl<S, T> FromRequestParts<S> for CheckedQuery<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiProblem;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        reject_forbidden_pagination_aliases(parts.uri.query())?;
        let query = Query::<T>::from_request_parts(parts, state)
            .await
            .map_err(|rejection| {
                ApiProblem::new(
                    StatusCode::BAD_REQUEST,
                    "invalid_parameter",
                    rejection.to_string(),
                )
            })?;
        Ok(Self(query.0))
    }
}

fn parse_view(value: Option<&str>) -> Result<KnowledgeBrowserView, ApiProblem> {
    match value.unwrap_or("files") {
        "files" => Ok(KnowledgeBrowserView::Files),
        "okf_bundle" => Ok(KnowledgeBrowserView::OkfBundle),
        "outputs" => Ok(KnowledgeBrowserView::Outputs),
        value => Err(ApiProblem::new(
            StatusCode::BAD_REQUEST,
            "invalid_browser_view",
            format!("unsupported browser view: {value}"),
        )),
    }
}

const FORBIDDEN_PAGINATION_QUERY_ALIASES: &[(&str, &str)] = &[
    ("pageSize", "page_size"),
    ("limit", "page_size"),
    ("page_no", "page"),
    ("pageNo", "page"),
    ("per_page", "page_size"),
    ("size", "page_size"),
];

fn reject_forbidden_pagination_aliases(query: Option<&str>) -> Result<(), ApiProblem> {
    let Some(query) = query else {
        return Ok(());
    };
    // Percent-decode keys with the same parser the app surface uses, so an encoded
    // alias (`pa%67eSize`) cannot slip past the wire-contract check. The error code
    // matches the app/backend surfaces for one pagination contract across APIs.
    for (key, _) in url::form_urlencoded::parse(query.as_bytes()) {
        if let Some((alias, canonical)) = FORBIDDEN_PAGINATION_QUERY_ALIASES
            .iter()
            .find(|(alias, _)| key == *alias)
        {
            return Err(ApiProblem::new(
                StatusCode::BAD_REQUEST,
                "invalid_parameter",
                format!("HTTP query parameter {alias} is forbidden; use {canonical}"),
            ));
        }
    }
    Ok(())
}
