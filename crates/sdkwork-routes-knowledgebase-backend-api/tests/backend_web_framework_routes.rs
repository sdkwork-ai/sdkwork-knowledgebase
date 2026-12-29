use async_trait::async_trait;
use axum::body::Body;
use axum::extract::Request;
use axum::http::{Request as HttpRequest, StatusCode};
use axum::middleware::{self, Next};
use axum::Router;
use sdkwork_iam_web_adapter::IamWebRequestContextResolver;
use sdkwork_knowledgebase_contract::{
    provider_binding::{KnowledgeEngineProviderCatalog, KnowledgeEngineProviderDefault},
    CreateKnowledgeSpaceRequest, KnowledgeSource,
};
use sdkwork_routes_knowledgebase_backend_api::{
    backend_route_manifest, build_router_with_backend_api, manifest,
    wrap_router_with_web_framework, BackendApiResult, KnowledgeBackendApi,
    KnowledgeBackendRequestContext,
};
use sdkwork_utils_rust::SdkWorkPageData;
use sdkwork_web_core::RouteAuth;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use tower::util::ServiceExt;

#[test]
fn backend_route_manifest_declares_dual_token_auth_for_all_operations() {
    let manifest = backend_route_manifest();
    assert_eq!(
        manifest::ROUTES.len(),
        manifest.routes().len(),
        "manifest::ROUTES must stay aligned with backend HTTP route manifest"
    );
    for entry in manifest::ROUTES {
        let matched = manifest
            .match_route(entry.method, entry.path)
            .unwrap_or_else(|| {
                panic!(
                    "missing http route manifest for {} {}",
                    entry.method, entry.path
                )
            });
        assert_eq!(matched.auth, RouteAuth::DualToken);
        assert_eq!(matched.operation_id, entry.operation_id);
    }
}

#[tokio::test]
async fn backend_router_web_framework_rejects_unauthenticated_requests() {
    let app = wrap_router_with_web_framework(
        IamWebRequestContextResolver::new(None),
        build_router_with_backend_api(EmptyBackendApi, 1),
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/sources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn dev_backend_auth_injects_backend_context_before_handler() {
    let app = with_dev_backend_auth(
        build_router_with_backend_api(OkBackendApi, 100_001),
        100_001,
        Some(99),
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/sources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn dev_backend_auth_rejects_tenant_id_mismatch() {
    let app = with_dev_backend_auth(
        build_router_with_backend_api(OkBackendApi, 100_001),
        200_002,
        Some(99),
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/sources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn dev_backend_auth_rejects_missing_knowledge_admin_permission() {
    let app = build_router_with_backend_api(OkBackendApi, 100_001).layer(middleware::from_fn(
        |mut request: Request, next: Next| async move {
            if request
                .extensions()
                .get::<KnowledgeBackendRequestContext>()
                .is_none()
            {
                request
                    .extensions_mut()
                    .insert(KnowledgeBackendRequestContext {
                        tenant_id: 100_001,
                        operator_id: Some(99),
                        organization_id: None,
                        permission_scope: vec!["knowledge.spaces.read".to_string()],
                        trace_id: "trace-insufficient-permission".to_string(),
                    });
            }
            next.run(request).await
        },
    ));

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/sources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn backend_router_authorizes_personal_login_scope_sessions_with_permission() {
    // The SDKWork web-framework authority permits personal (TENANT login scope)
    // sessions on backend surfaces (sdkwork-web-core `EnforcePrincipalTenantIsolationPolicy`
    // and sdkwork-iam `IamAuthorizationPolicy`); backend authorization stays
    // permission-driven, so the `knowledge.platform.manage` scope alone must pass.
    std::env::set_var("SDKWORK_ENV", "dev");
    let app = wrap_router_with_web_framework(
        IamWebRequestContextResolver::new(None),
        build_router_with_backend_api(OkBackendApi, 100_001),
    );

    let tenant_id = "100001";
    let auth = format!(
        "Bearer {}",
        sdkwork_web_core::auth_token_jwt_with_permissions(
            tenant_id,
            "99",
            "session-1",
            "sdkwork-knowledgebase",
            "knowledge.platform.manage",
        )
    );
    let access =
        sdkwork_web_core::access_token_jwt(tenant_id, "99", "session-1", "sdkwork-knowledgebase");

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/sources")
                .header("Authorization", auth)
                .header("Access-Token", access)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn backend_router_rejects_personal_login_scope_sessions_without_permission() {
    // Permission gate stays authoritative for personal-scope sessions: without the
    // `knowledge.platform.manage` scope the backend surface must still reject.
    std::env::set_var("SDKWORK_ENV", "dev");
    let app = wrap_router_with_web_framework(
        IamWebRequestContextResolver::new(None),
        build_router_with_backend_api(OkBackendApi, 100_001),
    );

    let tenant_id = "100001";
    let auth = format!(
        "Bearer {}",
        sdkwork_web_core::auth_token_jwt_with_permissions(
            tenant_id,
            "99",
            "session-1",
            "sdkwork-knowledgebase",
            "knowledge.spaces.read",
        )
    );
    let access =
        sdkwork_web_core::access_token_jwt(tenant_id, "99", "session-1", "sdkwork-knowledgebase");

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/sources")
                .header("Authorization", auth)
                .header("Access-Token", access)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

fn with_dev_backend_auth(router: Router, tenant_id: u64, operator_id: Option<u64>) -> Router {
    router.layer(middleware::from_fn(
        move |mut request: Request, next: Next| {
            let operator_id = operator_id;
            async move {
                if request
                    .extensions()
                    .get::<KnowledgeBackendRequestContext>()
                    .is_none()
                {
                    request
                        .extensions_mut()
                        .insert(KnowledgeBackendRequestContext {
                            tenant_id,
                            operator_id,
                            organization_id: None,
                            permission_scope: vec![
                                sdkwork_routes_knowledgebase_backend_api::permission::KNOWLEDGE_PLATFORM_MANAGE_PERMISSION
                                    .to_string(),
                            ],
                            trace_id: "trace-backend-auth".to_string(),
                        });
                }
                next.run(request).await
            }
        },
    ))
}

fn with_backend_context(
    router: Router,
    organization_id: Option<u64>,
    permission_scope: Vec<String>,
) -> Router {
    router.layer(middleware::from_fn(
        move |mut request: Request, next: Next| {
            let permission_scope = permission_scope.clone();
            async move {
                if request
                    .extensions()
                    .get::<KnowledgeBackendRequestContext>()
                    .is_none()
                {
                    request
                        .extensions_mut()
                        .insert(KnowledgeBackendRequestContext {
                            tenant_id: 100_001,
                            operator_id: Some(99),
                            organization_id,
                            permission_scope,
                            trace_id: "trace-backend-read-tier".to_string(),
                        });
                }
                next.run(request).await
            }
        },
    ))
}

#[tokio::test]
async fn spaces_read_permission_authorizes_organization_lane_listing() {
    // Enterprise administrators hold the fine-grained read permission and an
    // organization-scoped session; neither the platform permission nor a
    // runtime-lane organization match may be required for `spaces.list`.
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        Some(7),
        vec!["knowledge.spaces.read".to_string()],
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/spaces")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn spaces_read_permission_authorizes_tenant_lane_listing() {
    // The same operation remains available to a TENANT login; the runtime
    // binds its tenant-global 0 lane without requiring an organization.
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        None,
        vec!["knowledge.spaces.read".to_string()],
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/spaces")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn spaces_listing_without_read_permission_is_forbidden() {
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        Some(7),
        vec!["knowledge.spaces.write".to_string()],
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/spaces")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn spaces_read_permission_does_not_authorize_mutation_surfaces() {
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        Some(7),
        vec!["knowledge.spaces.read".to_string()],
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/sources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn provider_management_accepts_verified_organization_outside_runtime_lane() {
    // The deployment runtime organization is configuration for legacy
    // deployment-bound admin routes only. Provider settings/preferences belong
    // to the verified session organization lane (or tenant-global 0), so an
    // authenticated organization administrator must not receive 40304 here.
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        Some(7_001),
        vec!["knowledge.platform.manage".to_string()],
    );

    for path in [
        "/backend/v3/api/knowledge/provider_default",
        "/backend/v3/api/knowledge/provider_catalog",
    ] {
        let response = app
            .clone()
            .oneshot(
                HttpRequest::builder()
                    .method("GET")
                    .uri(path)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{path}");
    }
}

#[tokio::test]
async fn admin_routes_accept_verified_organization_outside_runtime_lane() {
    // Admin reads are bound to the verified credential organization lane by
    // the request-scoped API; the deployment runtime organization is never a
    // request scope or a 40304 gate.
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        Some(7_001),
        vec!["knowledge.platform.manage".to_string()],
    );
    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/sources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn admin_route_binds_api_to_verified_organization_lane() {
    let requested = Arc::new(AtomicU64::new(u64::MAX));
    let app = with_backend_context(
        build_router_with_backend_api(
            ScopedRecordingApi {
                requested: Arc::clone(&requested),
            },
            100_001,
        ),
        Some(7_001),
        vec!["knowledge.platform.manage".to_string()],
    );
    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/sources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(requested.load(Ordering::SeqCst), 7_001);
}

#[tokio::test]
async fn provider_migration_admin_stays_deployment_organization_bound() {
    // The background migration worker runs in the deployment runtime
    // organization, so migration administration intentionally stays bound to
    // it and rejects another organization with 40304.
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        Some(7_001),
        vec!["knowledge.platform.manage".to_string()],
    );
    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("GET")
                .uri("/backend/v3/api/knowledge/spaces/7/provider_migrations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

fn install_test_audit_persistence() {
    // Mutation handlers audit successful operations; without an installed
    // persistence handler the audit write fails closed after the mutation.
    sdkwork_knowledgebase_observability::install_audit_persistence(|_event| async {
        Ok::<(), sdkwork_knowledgebase_observability::AuditPersistenceError>(())
    });
}

#[tokio::test]
async fn spaces_write_permission_authorizes_space_creation() {
    install_test_audit_persistence();
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        Some(7),
        vec!["knowledge.spaces.write".to_string()],
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("POST")
                .uri("/backend/v3/api/knowledge/spaces")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"name":"Team KB","description":"Handbook","scope":"team"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(body.contains("Team KB"), "unexpected response body: {body}");
}

#[tokio::test]
async fn spaces_write_permission_authorizes_tenant_personal_space_creation() {
    install_test_audit_persistence();
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        None,
        vec!["knowledge.spaces.write".to_string()],
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("POST")
                .uri("/backend/v3/api/knowledge/spaces")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"name":"Personal KB","description":"Tenant lane","scope":"personal"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn spaces_read_permission_does_not_authorize_space_creation() {
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        Some(7),
        vec!["knowledge.spaces.read".to_string()],
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("POST")
                .uri("/backend/v3/api/knowledge/spaces")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"name":"Team KB","scope":"team"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn platform_manage_permission_authorizes_space_creation() {
    install_test_audit_persistence();
    let app = with_backend_context(
        build_router_with_backend_api(OkBackendApi, 100_001),
        Some(7),
        vec!["knowledge.platform.manage".to_string()],
    );

    let response = app
        .oneshot(
            HttpRequest::builder()
                .method("POST")
                .uri("/backend/v3/api/knowledge/spaces")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"name":"Enterprise KB","scope":"enterprise"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
}

struct EmptyBackendApi;

impl KnowledgeBackendApi for EmptyBackendApi {}

struct ScopedRecordingApi {
    requested: Arc<AtomicU64>,
}

#[async_trait]
impl KnowledgeBackendApi for ScopedRecordingApi {
    fn scoped_for_organization(
        &self,
        organization_id: u64,
    ) -> BackendApiResult<Option<Arc<dyn KnowledgeBackendApi>>> {
        self.requested.store(organization_id, Ordering::SeqCst);
        Ok(Some(Arc::new(OkBackendApi)))
    }
}

struct OkBackendApi;

#[async_trait]
impl KnowledgeBackendApi for OkBackendApi {
    async fn list_sources_page(
        &self,
        _cursor: Option<String>,
        _page_size: Option<u32>,
    ) -> BackendApiResult<SdkWorkPageData<KnowledgeSource>> {
        // Auth tests exercise the router boundary; the page method must return an empty
        // page instead of relying on the (now forbidden) unbounded facade default.
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                vec![],
                None,
                false,
                20,
            ),
        )
    }

    async fn create_space(
        &self,
        _context: &KnowledgeBackendRequestContext,
        request: CreateKnowledgeSpaceRequest,
    ) -> BackendApiResult<sdkwork_knowledgebase_contract::space::KnowledgeSpace> {
        Ok(sdkwork_knowledgebase_contract::space::KnowledgeSpace {
            id: 7,
            uuid: "space-uuid-7".to_string(),
            created_by: 0,
            name: request.name,
            description: request.description,
            icon: None,
            drive_space_id: None,
            status: sdkwork_knowledgebase_contract::space::KnowledgeSpaceStatus::Active,
            okf_bundle_initialized: false,
            knowledge_mode: Default::default(),
            scope: request.scope,
            category: request.category.unwrap_or_else(|| "general".to_string()),
        })
    }

    async fn list_spaces(
        &self,
        _context: &KnowledgeBackendRequestContext,
        _cursor: Option<String>,
        _page_size: Option<u32>,
        _scope: Option<sdkwork_knowledgebase_contract::space::KnowledgeSpaceScope>,
    ) -> BackendApiResult<SdkWorkPageData<sdkwork_knowledgebase_contract::space::KnowledgeSpace>>
    {
        Ok(
            sdkwork_routes_knowledgebase_backend_api::pagination::cursor_page_data(
                vec![],
                None,
                false,
                20,
            ),
        )
    }

    async fn retrieve_provider_default(
        &self,
        _context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeEngineProviderDefault> {
        Ok(KnowledgeEngineProviderDefault {
            implementation_id: "engine.knowledge.okf.native".to_string(),
            knowledge_mode: Default::default(),
            credential_reference_id: None,
            configured: false,
            updated_by: None,
            updated_at: None,
            version: 0,
        })
    }

    async fn retrieve_provider_catalog(
        &self,
        _context: &KnowledgeBackendRequestContext,
    ) -> BackendApiResult<KnowledgeEngineProviderCatalog> {
        Ok(KnowledgeEngineProviderCatalog {
            providers: Vec::new(),
        })
    }
}
