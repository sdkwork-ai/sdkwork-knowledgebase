use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};
use std::ops::Deref;

use crate::{
    permission::{
        can_access_knowledge_admin, can_read_knowledge_spaces, can_write_knowledge_spaces,
    },
    routes::BackendState,
    BackendApiProblem, KnowledgeBackendRequestContext,
};

/// Authenticated backend request context injected by `sdkwork-web-framework` middleware.
#[derive(Debug, Clone)]
pub struct RequiredBackendContext(pub KnowledgeBackendRequestContext);

impl Deref for RequiredBackendContext {
    type Target = KnowledgeBackendRequestContext;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<S> FromRequestParts<S> for RequiredBackendContext
where
    S: Send + Sync,
{
    type Rejection = BackendApiProblem;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<KnowledgeBackendRequestContext>()
            .cloned()
            .map(RequiredBackendContext)
            .ok_or_else(|| {
                BackendApiProblem::new(
                    StatusCode::UNAUTHORIZED,
                    "missing_backend_request_context",
                    "authenticated backend request context is required",
                )
            })
    }
}

/// Extracts the authenticated backend request context after extractor validation.
///
/// The verified credential resolves the request organization lane (TENANT =
/// `0`, ORGANIZATION = its positive organization id). Deployment runtime
/// organization is never compared with the request scope here; data stores are
/// bound to the verified lane by the request-scoped API.
pub fn require_backend_context(
    state: &BackendState,
    context: RequiredBackendContext,
) -> Result<KnowledgeBackendRequestContext, BackendApiProblem> {
    let context = context.0;
    ensure_runtime_tenant(state, &context)?;
    ensure_knowledge_admin_permission(&context)?;
    Ok(context)
}

/// Extracts and validates context for an admin mutation.
pub fn require_backend_mutation_context(
    state: &BackendState,
    context: RequiredBackendContext,
    _operation: &str,
) -> Result<KnowledgeBackendRequestContext, BackendApiProblem> {
    require_backend_context(state, context)
}

/// Extracts context for deployment-organization-bound background migration
/// administration. The Provider migration worker runs in the deployment
/// runtime organization, so cross-organization migration operations stay
/// intentionally rejected with `40304`.
pub fn require_backend_migration_context(
    state: &BackendState,
    context: RequiredBackendContext,
) -> Result<KnowledgeBackendRequestContext, BackendApiProblem> {
    let context = require_backend_context(state, context)?;
    ensure_runtime_organization(state, &context)?;
    Ok(context)
}

/// Extracts context for a deployment-organization-bound migration mutation.
pub fn require_backend_migration_mutation_context(
    state: &BackendState,
    context: RequiredBackendContext,
    _operation: &str,
) -> Result<KnowledgeBackendRequestContext, BackendApiProblem> {
    require_backend_migration_context(state, context)
}

/// Extracts context for Provider administration operations whose data lane is
/// resolved from the verified credential organization instead of the
/// deployment-owned runtime organization.
///
/// The tenant must still match the configured runtime tenant and the caller
/// must hold `knowledge.platform.manage`. The organization is intentionally
/// not compared with the runtime organization: each organization owns its own
/// Provider default, credential references and bindings, and an organization
/// login with no Provider default reads the verified tenant's tenant-global
/// (`organization_id = 0`) configuration as a declared read-only fallback.
pub fn require_backend_provider_context(
    state: &BackendState,
    context: RequiredBackendContext,
) -> Result<KnowledgeBackendRequestContext, BackendApiProblem> {
    require_backend_context(state, context)
}

/// Extracts and validates context for the organization-scoped space read
/// surface (`spaces.list` / `spaces.members.list`).
///
/// The tenant must still match the configured runtime tenant. The
/// organization is deliberately *not* matched against the deployment-owned
/// runtime organization: the session organization is resolved by the server
/// from the verified credential and defines the data lane the read is scoped
/// to, so an enterprise administrator sees only the current enterprise's
/// member spaces while a tenant-level (organization-less) platform session
/// keeps reading the runtime lane. The read tier accepts
/// `knowledge.spaces.read` or `knowledge.platform.manage`.
pub fn require_backend_read_context(
    state: &BackendState,
    context: RequiredBackendContext,
) -> Result<KnowledgeBackendRequestContext, BackendApiProblem> {
    let context = context.0;
    ensure_runtime_tenant(state, &context)?;
    ensure_knowledge_read_permission(&context)?;
    Ok(context)
}

/// Extracts and validates context for the organization-scoped space
/// creation surface (`spaces.create`).
///
/// The tenant must still match the configured runtime tenant. As on the
/// read surface, the organization is deliberately *not* matched against
/// the deployment-owned runtime organization: the session organization
/// resolved by the server from the verified credential defines the lane
/// the new space is created in. The write tier accepts
/// `knowledge.spaces.write` or `knowledge.platform.manage`.
pub fn require_backend_space_write_context(
    state: &BackendState,
    context: RequiredBackendContext,
) -> Result<KnowledgeBackendRequestContext, BackendApiProblem> {
    let context = context.0;
    ensure_runtime_tenant(state, &context)?;
    ensure_knowledge_write_permission(&context)?;
    Ok(context)
}

pub fn ensure_runtime_tenant(
    state: &BackendState,
    context: &KnowledgeBackendRequestContext,
) -> Result<(), BackendApiProblem> {
    if context.tenant_id != state.runtime_tenant_id {
        return Err(BackendApiProblem::new(
            StatusCode::FORBIDDEN,
            "tenant_id_mismatch",
            "authenticated tenant does not match configured runtime tenant",
        ));
    }
    Ok(())
}

pub fn ensure_runtime_organization(
    state: &BackendState,
    context: &KnowledgeBackendRequestContext,
) -> Result<(), BackendApiProblem> {
    let runtime_org = state.runtime_organization_id;
    let context_org = context.organization_id.unwrap_or(0);
    // Only deployment-organization-bound administration (the background
    // Provider migration worker) uses this guard. Ordinary backend routes
    // resolve the request data lane from the verified credential organization
    // instead of comparing it with the deployment runtime organization.
    if context_org != 0 && context_org != runtime_org {
        return Err(BackendApiProblem::new(
            StatusCode::FORBIDDEN,
            "organization_id_mismatch",
            "authenticated organization does not match configured runtime organization",
        ));
    }
    Ok(())
}

fn ensure_knowledge_admin_permission(
    context: &KnowledgeBackendRequestContext,
) -> Result<(), BackendApiProblem> {
    if can_access_knowledge_admin(context) {
        return Ok(());
    }
    Err(BackendApiProblem::new(
        StatusCode::FORBIDDEN,
        "knowledge_admin_permission_required",
        "knowledge.platform.manage permission is required for backend-api operations",
    ))
}

fn ensure_knowledge_read_permission(
    context: &KnowledgeBackendRequestContext,
) -> Result<(), BackendApiProblem> {
    if can_read_knowledge_spaces(context) {
        return Ok(());
    }
    Err(BackendApiProblem::new(
        StatusCode::FORBIDDEN,
        "knowledge_admin_permission_required",
        "knowledge.spaces.read or knowledge.platform.manage permission is required for backend-api read operations",
    ))
}

fn ensure_knowledge_write_permission(
    context: &KnowledgeBackendRequestContext,
) -> Result<(), BackendApiProblem> {
    if can_write_knowledge_spaces(context) {
        return Ok(());
    }
    Err(BackendApiProblem::new(
        StatusCode::FORBIDDEN,
        "knowledge_admin_permission_required",
        "knowledge.spaces.write or knowledge.platform.manage permission is required for backend-api space creation",
    ))
}

/// Resolves the configured runtime organization id from the environment.
/// Called once at router-state construction; the auth path reads the cached
/// value from [`BackendState`] instead of touching the environment per request.
pub(crate) fn configured_runtime_organization_id() -> u64 {
    std::env::var("SDKWORK_KNOWLEDGEBASE_ORGANIZATION_ID")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}
