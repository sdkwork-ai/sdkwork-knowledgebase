use axum::http::StatusCode;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_access_control::{
    KnowledgeAccessControl, KnowledgeAccessControlError, KnowledgeAccessRole,
    KnowledgeSpaceMember as ServiceSpaceMember, KnowledgeSubjectType,
};
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_drive_node_tree::KnowledgeDriveNodeTree as _;
use sdkwork_intelligence_knowledgebase_service::{
    group_space_access::GroupKnowledgeSpaceAccessAuthorizer,
    okf::{OkfBundleFileRegistryService, OkfBundleInitializerService},
    ports::{
        knowledge_access_control::KnowledgeAccessCheckRequest,
        knowledge_group_space_binding_store::GroupKnowledgeSpaceScope,
        knowledge_ingestion_job_store::IngestionJobStore,
        knowledge_space_store::KnowledgeSpaceStore,
    },
    space::KnowledgeSpaceService,
    space_category::KnowledgeSpaceCategoryService,
};
use sdkwork_knowledgebase_contract::rag::{
    KnowledgeAgentBinding, KnowledgeAgentProfile, KnowledgeRetrievalBinding,
};
use sdkwork_knowledgebase_contract::{
    ingest::IngestionJob,
    space_category::{
        CreateKnowledgeSpaceCategoryRequest, KnowledgeSpaceCategory,
        UpdateKnowledgeSpaceCategoryRequest,
    },
    GrantKnowledgeSpaceMemberRequest, KnowledgeDocument, KnowledgeSpace, KnowledgeSpaceMember,
    KnowledgeSpaceMemberRole, KnowledgeSpaceMemberSubjectType, KnowledgeSpaceScope,
    UpdateKnowledgeSpaceRequest,
};
use sdkwork_utils_rust::{is_blank, SdkWorkPageData};
use std::collections::HashSet;

use crate::{
    error::ApiError, hosted::map_okf_concept_store_error, ports::KnowledgeAppRequestContext,
    runtime::KnowledgebaseRuntime, ApiResult,
};

pub(crate) fn ensure_runtime_tenant(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
) -> ApiResult<()> {
    if context.tenant_id != runtime.tenant_id() {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "tenant_id_mismatch",
            "authenticated tenant does not match configured runtime tenant",
        ));
    }
    ensure_runtime_organization(runtime, context)?;
    Ok(())
}

pub(crate) fn ensure_runtime_organization(
    _runtime: &KnowledgebaseRuntime,
    _context: &KnowledgeAppRequestContext,
) -> ApiResult<()> {
    // The session organization is resolved by the server from the verified
    // credential and defines the organization lane a request runs in (see
    // `effective_organization_id`); it is not matched against the
    // deployment-owned runtime organization. Tenant-scope sessions
    // (organization absent/zero) keep reading the runtime lane, while
    // organization-scope sessions are isolated to their own enterprise lane
    // by every lane-scoped store operation instead of being rejected here.
    Ok(())
}

/// Resolves the verified organization lane for a caller-scoped space operation.
/// A TENANT credential is the tenant-global `0` lane; never the deployment's
/// store-bound organization. The runtime parameter is retained for callers.
pub(crate) fn effective_organization_id(
    _runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
) -> u64 {
    request_organization_id(context)
}

fn request_organization_id(context: &KnowledgeAppRequestContext) -> u64 {
    context.organization_id.unwrap_or(0)
}

/// Team spaces are owned by an organization subject. A tenant-level login has
/// no verified organization to own that lane, so the operation is rejected
/// with the canonical organization-scope error instead of creating a
/// tenant-global row or selecting an organization implicitly.
pub(crate) fn ensure_space_scope_allowed(
    context: &KnowledgeAppRequestContext,
    scope: KnowledgeSpaceScope,
) -> ApiResult<()> {
    if scope == KnowledgeSpaceScope::Team && request_organization_id(context) == 0 {
        return Err(ApiError::forbidden(
            "organization_context_required",
            "team knowledge spaces require an organization login",
        ));
    }
    Ok(())
}

fn effective_organization_owner_id(
    _runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
) -> u64 {
    request_organization_id(context)
}

pub(crate) async fn require_writer_drive_space(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    space: &KnowledgeSpace,
) -> ApiResult<()> {
    let drive_space_id = space.drive_space_id.as_deref().ok_or_else(|| {
        ApiError::new(
            StatusCode::FORBIDDEN,
            "knowledge_space_drive_binding_missing",
            "knowledge space is not bound to a Drive space",
        )
    })?;
    let actor = require_actor_id(context)?;
    let allowed = runtime
        .drive_tree()
        .checks_space_role(drive_space_id, &actor, "writer")
        .await
        .map_err(|error| {
            ApiError::internal("knowledge_drive_access_check_failed", error.to_string())
        })?;
    if !allowed {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "knowledge_drive_writer_required",
            "knowledge writer role requires an effective Drive writer grant",
        ));
    }
    Ok(())
}

pub(crate) fn require_actor_id(context: &KnowledgeAppRequestContext) -> ApiResult<String> {
    require_numeric_actor_id(context).map(|value| value.to_string())
}

pub(crate) fn require_numeric_actor_id(context: &KnowledgeAppRequestContext) -> ApiResult<u64> {
    context.actor_id.filter(|value| *value != 0).ok_or_else(|| {
        ApiError::new(
            StatusCode::UNAUTHORIZED,
            "missing_actor_id",
            "authenticated actor_id is required for this operation",
        )
    })
}

/// Determines group ownership before generic space services can consult Drive ACLs. A binding in
/// another organization is surfaced as a denial by the group authorizer, never as an ordinary
/// space, which keeps every generic route fail-closed for group-managed resources.
async fn is_group_managed_space(
    runtime: &KnowledgebaseRuntime,
    scope: GroupKnowledgeSpaceScope,
    space_id: u64,
) -> ApiResult<bool> {
    GroupKnowledgeSpaceAccessAuthorizer::new(runtime.group_space_binding_store())
        .resolve_group_managed_space(scope, space_id)
        .await
        .map_err(ApiError::from)
        .map(|binding| binding.is_some())
}

fn group_managed_space_controlled_by_im() -> ApiError {
    ApiError::new(
        StatusCode::FORBIDDEN,
        "group_knowledge_space_managed_by_im",
        "group knowledge space membership and lifecycle are managed by IM",
    )
}

pub(crate) async fn require_bindings_space_access(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    bindings: &[KnowledgeRetrievalBinding],
) -> ApiResult<()> {
    require_bindings_space_access_with_role(runtime, context, bindings, KnowledgeAccessRole::Reader)
        .await
}

pub(crate) async fn require_bindings_space_access_with_role(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    bindings: &[KnowledgeRetrievalBinding],
    required_role: KnowledgeAccessRole,
) -> ApiResult<()> {
    let mut seen = HashSet::new();
    for binding in bindings {
        if seen.insert(binding.space_id) {
            require_space_access_with_role(runtime, context, binding.space_id, required_role)
                .await?;
        }
    }
    Ok(())
}

pub(crate) async fn require_space_access(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    space_id: u64,
) -> ApiResult<KnowledgeSpace> {
    require_space_access_with_role(runtime, context, space_id, KnowledgeAccessRole::Reader).await
}

pub(crate) async fn require_space_access_with_role(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    space_id: u64,
    required_role: KnowledgeAccessRole,
) -> ApiResult<KnowledgeSpace> {
    ensure_runtime_tenant(runtime, context)?;
    let actor_id = require_actor_id(context)?;
    let group_authorizer =
        GroupKnowledgeSpaceAccessAuthorizer::new(runtime.group_space_binding_store());
    if group_authorizer
        .authorize(
            GroupKnowledgeSpaceScope {
                tenant_id: context.tenant_id,
                organization_id: context.organization_id.unwrap_or(0),
            },
            space_id,
            &actor_id,
            required_role,
        )
        .await
        .map_err(ApiError::from)?
        .is_some()
    {
        let space = runtime
            .space_store()
            .get_group_managed_space(space_id)
            .await
            .map_err(ApiError::from)?;
        let drive_space_id = space.drive_space_id.clone().ok_or_else(|| {
            ApiError::new(
                StatusCode::FORBIDDEN,
                "group_knowledge_space_access_denied",
                "group knowledge space is not bound to a Drive space",
            )
        })?;
        let drive_grant = runtime
            .access_control()
            .check_space_access(KnowledgeAccessCheckRequest {
                tenant_id: context.tenant_id.to_string(),
                actor_id: actor_id.clone(),
                drive_space_id,
                required_role,
            })
            .await
            .map_err(|error| {
                // A definitively missing drive-side anchor is a 404 so clients can
                // retire the dead space reference; anything else stays fail-closed 503.
                if matches!(error, KnowledgeAccessControlError::NotFound(_)) {
                    ApiError::not_found("group_knowledge_space_anchor_missing", error.to_string())
                } else {
                    ApiError::new(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "group_knowledge_space_access_check_unavailable",
                        "group knowledge space access is temporarily unavailable",
                    )
                }
            })?;
        if !drive_grant.allowed {
            return Err(ApiError::new(
                StatusCode::FORBIDDEN,
                "group_knowledge_space_access_denied",
                "group knowledge space access is denied",
            ));
        }
        return Ok(space);
    }
    let file_registry = OkfBundleFileRegistryService::new(runtime.okf_bundle_file_store());
    let okf_initializer = OkfBundleInitializerService::new(runtime.drive_storage())
        .with_registry(&file_registry)
        .with_drive_workspace(runtime.drive_workspace());
    KnowledgeSpaceService::new(runtime.space_store(), &okf_initializer)
        .with_drive_context(runtime.tenant_id_str(), runtime.operator_id())
        .with_drive_space_provisioner(runtime.drive_space_provisioner())
        .with_access_control(runtime.access_control())
        .with_organization_id(effective_organization_id(runtime, context))
        .get_space_with_role_check(
            space_id,
            &context.tenant_id.to_string(),
            &actor_id,
            required_role,
        )
        .await
        .map_err(ApiError::from)
}

pub(crate) async fn require_document_access(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    document_id: u64,
) -> ApiResult<KnowledgeDocument> {
    require_document_access_with_role(runtime, context, document_id, KnowledgeAccessRole::Reader)
        .await
}

pub(crate) async fn require_document_access_with_role(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    document_id: u64,
    required_role: KnowledgeAccessRole,
) -> ApiResult<KnowledgeDocument> {
    ensure_runtime_tenant(runtime, context)?;
    let document = runtime
        .document_store()
        .get_document_by_id(document_id)
        .await
        .map_err(ApiError::from)?;
    require_space_access_with_role(runtime, context, document.space_id, required_role).await?;
    Ok(document)
}

pub(crate) async fn require_ingest_access(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    ingest_id: u64,
) -> ApiResult<IngestionJob> {
    require_ingest_access_with_role(runtime, context, ingest_id, KnowledgeAccessRole::Reader).await
}

pub(crate) async fn require_ingest_access_with_role(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    ingest_id: u64,
    required_role: KnowledgeAccessRole,
) -> ApiResult<IngestionJob> {
    ensure_runtime_tenant(runtime, context)?;
    let job = runtime
        .ingestion_job_store()
        .get_job(ingest_id)
        .await
        .map_err(ApiError::from)?;
    require_space_access_with_role(runtime, context, job.space_id, required_role).await?;
    Ok(job)
}

pub(crate) async fn require_okf_concept_space_access(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    concept_row_id: u64,
) -> ApiResult<KnowledgeSpace> {
    require_okf_concept_space_access_with_role(
        runtime,
        context,
        concept_row_id,
        KnowledgeAccessRole::Reader,
    )
    .await
}

pub(crate) async fn require_okf_concept_space_access_with_role(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    concept_row_id: u64,
    required_role: KnowledgeAccessRole,
) -> ApiResult<KnowledgeSpace> {
    ensure_runtime_tenant(runtime, context)?;
    let concept = runtime
        .okf_concept_store()
        .get_concept_by_row_id(concept_row_id)
        .await
        .map_err(map_okf_concept_store_error)?;
    require_space_access_with_role(runtime, context, concept.space_id, required_role).await
}

pub(crate) async fn create_space_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    mut request: sdkwork_knowledgebase_contract::CreateKnowledgeSpaceRequest,
) -> ApiResult<KnowledgeSpace> {
    ensure_runtime_tenant(runtime, context)?;
    ensure_space_scope_allowed(context, request.scope)?;
    let actor_id = require_numeric_actor_id(context)?;
    let requested_category = request.category.clone().unwrap_or_else(|| {
        sdkwork_knowledgebase_contract::space_category::DEFAULT_SPACE_CATEGORY_CODE.to_string()
    });
    let resolved_category =
        require_space_category_code(runtime, context, &requested_category).await?;
    request.category = Some(resolved_category.code);
    let file_registry = OkfBundleFileRegistryService::new(runtime.okf_bundle_file_store());
    let okf_initializer = OkfBundleInitializerService::new(runtime.drive_storage())
        .with_registry(&file_registry)
        .with_drive_workspace(runtime.drive_workspace());
    // Provision the Drive source scope with the verified actor as its creator.
    // The process-wide runtime operator is a service identity and cannot own
    // the root scope that anchors the creator's Drive ACL.
    let actor_operator_id = actor_id.to_string();
    let wiki_drive_scope = runtime.wiki_drive_scope_for_operator(&actor_operator_id);
    let wiki_initializer =
        sdkwork_intelligence_knowledgebase_service::wiki_initialization::KnowledgeWikiInitializationService::new(
            runtime.wiki_store(),
            runtime.wiki_store(),
            wiki_drive_scope.as_ref(),
        );
    KnowledgeSpaceService::new(runtime.space_store(), &okf_initializer)
        .with_drive_context(runtime.tenant_id_str(), runtime.operator_id())
        .with_drive_space_provisioner(runtime.drive_space_provisioner())
        .with_access_control(runtime.access_control())
        .with_organization_owner(effective_organization_owner_id(runtime, context))
        // The authenticated actor owns the space it creates, so it keeps access even if the
        // Drive ACL projection for the new space is later missing or stale.
        .with_creator(actor_id)
        // The space is stamped into the creator's organization lane (the
        // verified session organization; tenant sessions keep the runtime
        // lane), so enterprise members' spaces stay inside their enterprise.
        .with_organization_id(effective_organization_id(runtime, context))
        .with_wiki_context(
            sdkwork_intelligence_knowledgebase_service::ports::knowledge_wiki_persistence::WikiPersistenceScope {
                tenant_id: context.tenant_id,
                organization_id: effective_organization_id(runtime, context),
            },
            actor_id,
        )
        .with_wiki_initializer(&wiki_initializer)
        .create_space(request)
        .await
        .map_err(ApiError::from)
}

pub(crate) async fn update_space_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    space_id: u64,
    mut request: UpdateKnowledgeSpaceRequest,
) -> ApiResult<KnowledgeSpace> {
    ensure_runtime_tenant(runtime, context)?;
    if let Some(scope) = request.scope {
        ensure_space_scope_allowed(context, scope)?;
    }
    if let Some(category) = request.category.clone() {
        let resolved_category = require_space_category_code(runtime, context, &category).await?;
        request.category = Some(resolved_category.code);
    }
    let actor_id = require_actor_id(context)?;
    let scope = GroupKnowledgeSpaceScope {
        tenant_id: context.tenant_id,
        organization_id: context.organization_id.unwrap_or(0),
    };
    if is_group_managed_space(runtime, scope, space_id).await? {
        if request.name.is_some() || request.category.is_some() || request.icon.is_some() {
            return Err(group_managed_space_controlled_by_im());
        }
        let Some(description) = request.description else {
            return Err(ApiError::invalid_request(
                "invalid_group_knowledge_space_update",
                "a group knowledge space update must include a description",
            ));
        };
        // Description is KB-owned metadata, but its mutation still requires the current IM
        // group owner snapshot plus the matching projected Drive ACL.
        require_space_access_with_role(runtime, context, space_id, KnowledgeAccessRole::Owner)
            .await?;
        let file_registry = OkfBundleFileRegistryService::new(runtime.okf_bundle_file_store());
        let okf_initializer = OkfBundleInitializerService::new(runtime.drive_storage())
            .with_registry(&file_registry)
            .with_drive_workspace(runtime.drive_workspace());
        return KnowledgeSpaceService::new(runtime.space_store(), &okf_initializer)
            .update_group_managed_space_description(space_id, description)
            .await
            .map_err(ApiError::from);
    }
    let file_registry = OkfBundleFileRegistryService::new(runtime.okf_bundle_file_store());
    let okf_initializer = OkfBundleInitializerService::new(runtime.drive_storage())
        .with_registry(&file_registry)
        .with_drive_workspace(runtime.drive_workspace());
    KnowledgeSpaceService::new(runtime.space_store(), &okf_initializer)
        .with_drive_context(runtime.tenant_id_str(), runtime.operator_id())
        .with_drive_space_provisioner(runtime.drive_space_provisioner())
        .with_access_control(runtime.access_control())
        .with_organization_id(effective_organization_id(runtime, context))
        .update_space(space_id, &context.tenant_id.to_string(), &actor_id, request)
        .await
        .map_err(ApiError::from)
}

pub(crate) async fn delete_space_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    space_id: u64,
) -> ApiResult<()> {
    ensure_runtime_tenant(runtime, context)?;
    if is_group_managed_space(
        runtime,
        GroupKnowledgeSpaceScope {
            tenant_id: context.tenant_id,
            organization_id: context.organization_id.unwrap_or(0),
        },
        space_id,
    )
    .await?
    {
        return Err(group_managed_space_controlled_by_im());
    }
    let actor_id = require_actor_id(context)?;
    let file_registry = OkfBundleFileRegistryService::new(runtime.okf_bundle_file_store());
    let okf_initializer = OkfBundleInitializerService::new(runtime.drive_storage())
        .with_registry(&file_registry)
        .with_drive_workspace(runtime.drive_workspace());
    KnowledgeSpaceService::new(runtime.space_store(), &okf_initializer)
        .with_drive_context(runtime.tenant_id_str(), runtime.operator_id())
        .with_drive_space_provisioner(runtime.drive_space_provisioner())
        .with_access_control(runtime.access_control())
        .with_organization_id(effective_organization_id(runtime, context))
        .delete_space(space_id, &context.tenant_id.to_string(), &actor_id)
        .await
        .map_err(ApiError::from)
}

fn map_member_role(role: KnowledgeAccessRole) -> KnowledgeSpaceMemberRole {
    match role {
        KnowledgeAccessRole::Reader => KnowledgeSpaceMemberRole::Reader,
        KnowledgeAccessRole::Writer => KnowledgeSpaceMemberRole::Writer,
        KnowledgeAccessRole::Owner => KnowledgeSpaceMemberRole::Owner,
    }
}

fn map_member_subject_type(subject_type: KnowledgeSubjectType) -> KnowledgeSpaceMemberSubjectType {
    match subject_type {
        KnowledgeSubjectType::User => KnowledgeSpaceMemberSubjectType::User,
        KnowledgeSubjectType::Group => KnowledgeSpaceMemberSubjectType::Group,
        KnowledgeSubjectType::Domain => KnowledgeSpaceMemberSubjectType::Domain,
        KnowledgeSubjectType::App => KnowledgeSpaceMemberSubjectType::App,
    }
}

fn map_contract_member(member: ServiceSpaceMember) -> KnowledgeSpaceMember {
    KnowledgeSpaceMember {
        subject_type: map_member_subject_type(member.subject_type),
        subject_id: member.subject_id,
        role: map_member_role(member.role),
        inherited: member.inherited,
    }
}

pub(crate) fn parse_member_subject_type(
    subject_type: KnowledgeSpaceMemberSubjectType,
) -> KnowledgeSubjectType {
    match subject_type {
        KnowledgeSpaceMemberSubjectType::User => KnowledgeSubjectType::User,
        KnowledgeSpaceMemberSubjectType::Group => KnowledgeSubjectType::Group,
        KnowledgeSpaceMemberSubjectType::Domain => KnowledgeSubjectType::Domain,
        KnowledgeSpaceMemberSubjectType::App => KnowledgeSubjectType::App,
    }
}

pub(crate) fn parse_member_role(role: KnowledgeSpaceMemberRole) -> KnowledgeAccessRole {
    match role {
        KnowledgeSpaceMemberRole::Reader => KnowledgeAccessRole::Reader,
        KnowledgeSpaceMemberRole::Writer => KnowledgeAccessRole::Writer,
        KnowledgeSpaceMemberRole::Owner => KnowledgeAccessRole::Owner,
    }
}

fn space_service<'a>(
    runtime: &'a KnowledgebaseRuntime,
    okf_initializer: &'a OkfBundleInitializerService,
    organization_id: u64,
) -> KnowledgeSpaceService<'a> {
    KnowledgeSpaceService::new(runtime.space_store(), okf_initializer)
        .with_drive_context(runtime.tenant_id_str(), runtime.operator_id())
        .with_drive_space_provisioner(runtime.drive_space_provisioner())
        .with_access_control(runtime.access_control())
        .with_organization_id(organization_id)
}

/// Lists the caller's own knowledge spaces (App API `GET /knowledge/spaces`).
///
/// Only spaces the caller created (`kb_space.created_by`) are returned, so the
/// list cannot enumerate another actor's private space. The page is read from
/// the caller's organization lane (session organization, or the runtime lane
/// for tenant sessions), and the creator filter is applied inside the store
/// query so each cursor page is full and `hasMore`/`nextCursor` describe the
/// caller-owned row set rather than an unfiltered window. Spaces in the
/// internal `provisioning` state are never listed, and shared/group-managed
/// spaces stay out of this window until an access-control listing capability
/// exists. When a `scope` filter is supplied it is applied in the store query
/// and intersected with the caller-ownership rule above, so a caller paging
/// `public` here sees only public spaces they created; other actors'
/// published spaces are not enumerated by this caller-scoped list.
pub(crate) async fn list_spaces_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    cursor: Option<String>,
    page_size: Option<u32>,
    scope: Option<sdkwork_knowledgebase_contract::KnowledgeSpaceScope>,
    category: Option<String>,
) -> ApiResult<SdkWorkPageData<KnowledgeSpace>> {
    ensure_runtime_tenant(runtime, context)?;
    let actor_id = require_numeric_actor_id(context)?;
    let normalized_page_size = crate::pagination::normalize_api_page_size(page_size)?;
    let after_id = crate::pagination::parse_opaque_u64_cursor(cursor.as_deref()).map_err(|_| {
        ApiError::invalid_request(
            "invalid_parameter",
            "cursor must reference a valid knowledge space position",
        )
    })?;
    let (items, next_cursor, has_more) = runtime
        .space_store()
        .list_spaces_page_in_organization(
            Some(effective_organization_id(runtime, context)),
            after_id,
            normalized_page_size,
            scope,
            Some(actor_id),
            category.as_deref(),
        )
        .await
        .map_err(ApiError::from)?;
    Ok(crate::pagination::cursor_page_data(
        items,
        next_cursor,
        has_more,
        normalized_page_size,
    ))
}

fn space_category_service<'a>(
    runtime: &'a KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    actor_id: u64,
) -> KnowledgeSpaceCategoryService<'a> {
    KnowledgeSpaceCategoryService::new(runtime.space_category_store())
        .with_organization_id(effective_organization_id(runtime, context))
        .with_actor(actor_id)
}

/// Resolves and normalizes a category code against the caller's lane,
/// provisioning the default system catalog first. Used by space create/update
/// so a space can only reference a category that exists in `kb_space_category`.
pub(crate) async fn require_space_category_code(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    code: &str,
) -> ApiResult<KnowledgeSpaceCategory> {
    ensure_runtime_tenant(runtime, context)?;
    let actor_id = context.actor_id.unwrap_or(0);
    space_category_service(runtime, context, actor_id)
        .require_category_code(code)
        .await
        .map_err(ApiError::from)
}

fn parse_space_category_cursor(cursor: Option<&str>) -> ApiResult<Option<u64>> {
    crate::pagination::parse_opaque_u64_cursor(cursor).map_err(|_| {
        ApiError::invalid_request(
            "invalid_parameter",
            "cursor must reference a valid knowledge space category position",
        )
    })
}

pub(crate) async fn list_space_categories_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    cursor: Option<String>,
    page_size: Option<u32>,
) -> ApiResult<SdkWorkPageData<KnowledgeSpaceCategory>> {
    ensure_runtime_tenant(runtime, context)?;
    let actor_id = require_numeric_actor_id(context)?;
    let normalized_page_size = crate::pagination::normalize_api_page_size(page_size)?;
    let after_id = parse_space_category_cursor(cursor.as_deref())?;
    let (items, next_cursor, has_more) = space_category_service(runtime, context, actor_id)
        .list_categories(after_id, normalized_page_size)
        .await
        .map_err(ApiError::from)?;
    Ok(crate::pagination::cursor_page_data(
        items,
        next_cursor,
        has_more,
        normalized_page_size,
    ))
}

pub(crate) async fn create_space_category_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    request: CreateKnowledgeSpaceCategoryRequest,
) -> ApiResult<KnowledgeSpaceCategory> {
    ensure_runtime_tenant(runtime, context)?;
    let actor_id = require_numeric_actor_id(context)?;
    space_category_service(runtime, context, actor_id)
        .create_category(request)
        .await
        .map_err(ApiError::from)
}

pub(crate) async fn retrieve_space_category_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    category_id: u64,
) -> ApiResult<KnowledgeSpaceCategory> {
    ensure_runtime_tenant(runtime, context)?;
    let actor_id = context.actor_id.unwrap_or(0);
    space_category_service(runtime, context, actor_id)
        .retrieve_category(category_id)
        .await
        .map_err(ApiError::from)
}

pub(crate) async fn update_space_category_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    category_id: u64,
    request: UpdateKnowledgeSpaceCategoryRequest,
) -> ApiResult<KnowledgeSpaceCategory> {
    ensure_runtime_tenant(runtime, context)?;
    let actor_id = require_numeric_actor_id(context)?;
    space_category_service(runtime, context, actor_id)
        .update_category(category_id, request)
        .await
        .map_err(ApiError::from)
}

pub(crate) async fn delete_space_category_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    category_id: u64,
) -> ApiResult<()> {
    ensure_runtime_tenant(runtime, context)?;
    let actor_id = require_numeric_actor_id(context)?;
    space_category_service(runtime, context, actor_id)
        .delete_category(category_id)
        .await
        .map_err(ApiError::from)
}

pub(crate) async fn list_space_members_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    space_id: u64,
    cursor: Option<String>,
    page_size: Option<u32>,
) -> ApiResult<SdkWorkPageData<KnowledgeSpaceMember>> {
    ensure_runtime_tenant(runtime, context)?;
    if is_group_managed_space(
        runtime,
        GroupKnowledgeSpaceScope {
            tenant_id: context.tenant_id,
            organization_id: context.organization_id.unwrap_or(0),
        },
        space_id,
    )
    .await?
    {
        // The generic Drive member list is not an authority for group membership. Keep this
        // fail-closed until the IM snapshot list has its own paginated App API surface.
        require_space_access(runtime, context, space_id).await?;
        return Err(group_managed_space_controlled_by_im());
    }
    let actor_id = require_actor_id(context)?;
    let file_registry = OkfBundleFileRegistryService::new(runtime.okf_bundle_file_store());
    let okf_initializer = OkfBundleInitializerService::new(runtime.drive_storage())
        .with_registry(&file_registry)
        .with_drive_workspace(runtime.drive_workspace());
    let normalized_page_size = crate::pagination::normalize_api_page_size(page_size)?;
    let members = space_service(
        runtime,
        &okf_initializer,
        effective_organization_id(runtime, context),
    )
    .list_space_members(
        space_id,
        &context.tenant_id.to_string(),
        &actor_id,
        cursor,
        Some(normalized_page_size),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(crate::pagination::cursor_page_data(
        members
            .members
            .into_iter()
            .map(map_contract_member)
            .collect(),
        members.next_cursor.clone(),
        members.next_cursor.is_some(),
        normalized_page_size,
    ))
}

pub(crate) async fn list_space_members_admin_with_runtime(
    runtime: &KnowledgebaseRuntime,
    organization_id: u64,
    space_id: u64,
    cursor: Option<String>,
    page_size: Option<u32>,
) -> ApiResult<sdkwork_utils_rust::SdkWorkPageData<KnowledgeSpaceMember>> {
    if is_group_managed_space(
        runtime,
        GroupKnowledgeSpaceScope {
            tenant_id: runtime.tenant_id(),
            organization_id,
        },
        space_id,
    )
    .await?
    {
        return Err(group_managed_space_controlled_by_im());
    }
    let file_registry = OkfBundleFileRegistryService::new(runtime.okf_bundle_file_store());
    let okf_initializer = OkfBundleInitializerService::new(runtime.drive_storage())
        .with_registry(&file_registry)
        .with_drive_workspace(runtime.drive_workspace());
    let normalized_page_size = crate::pagination::normalize_api_page_size(page_size)?;
    let members = space_service(runtime, &okf_initializer, organization_id)
        .list_space_members_admin(
            space_id,
            runtime.tenant_id_str(),
            cursor,
            Some(normalized_page_size),
        )
        .await
        .map_err(ApiError::from)?;
    Ok(crate::pagination::cursor_page_data(
        members
            .members
            .into_iter()
            .map(map_contract_member)
            .collect(),
        members.next_cursor.clone(),
        members.next_cursor.is_some(),
        normalized_page_size,
    ))
}

pub(crate) async fn grant_space_member_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    space_id: u64,
    request: GrantKnowledgeSpaceMemberRequest,
) -> ApiResult<sdkwork_utils_rust::SdkWorkCommandData> {
    ensure_runtime_tenant(runtime, context)?;
    if is_group_managed_space(
        runtime,
        GroupKnowledgeSpaceScope {
            tenant_id: context.tenant_id,
            organization_id: context.organization_id.unwrap_or(0),
        },
        space_id,
    )
    .await?
    {
        return Err(group_managed_space_controlled_by_im());
    }
    let actor_id = require_actor_id(context)?;
    if is_blank(Some(request.subject_id.as_str())) {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_subject_id",
            "subjectId must not be blank",
        ));
    }
    let file_registry = OkfBundleFileRegistryService::new(runtime.okf_bundle_file_store());
    let okf_initializer = OkfBundleInitializerService::new(runtime.drive_storage())
        .with_registry(&file_registry)
        .with_drive_workspace(runtime.drive_workspace());
    let role = parse_member_role(request.role);
    space_service(
        runtime,
        &okf_initializer,
        effective_organization_id(runtime, context),
    )
    .grant_space_member(
        space_id,
        &context.tenant_id.to_string(),
        parse_member_subject_type(request.subject_type),
        request.subject_id.trim(),
        role,
        &actor_id,
    )
    .await
    .map_err(ApiError::from)?;
    sdkwork_knowledgebase_observability::audit::record_space_member_granted(
        space_id,
        context.actor_id.unwrap_or(0),
        member_subject_type_label(request.subject_type),
        request.subject_id.trim(),
        member_role_label(request.role),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(sdkwork_utils_rust::SdkWorkCommandData {
        accepted: true,
        resource_id: Some(space_id.to_string()),
        status: Some(member_role_label(request.role).to_string()),
    })
}

pub(crate) async fn revoke_space_member_with_context(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    space_id: u64,
    subject_type: KnowledgeSpaceMemberSubjectType,
    subject_id: &str,
) -> ApiResult<()> {
    ensure_runtime_tenant(runtime, context)?;
    if is_group_managed_space(
        runtime,
        GroupKnowledgeSpaceScope {
            tenant_id: context.tenant_id,
            organization_id: context.organization_id.unwrap_or(0),
        },
        space_id,
    )
    .await?
    {
        return Err(group_managed_space_controlled_by_im());
    }
    let actor_id = require_actor_id(context)?;
    if is_blank(Some(subject_id)) {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_subject_id",
            "subjectId must not be blank",
        ));
    }
    let file_registry = OkfBundleFileRegistryService::new(runtime.okf_bundle_file_store());
    let okf_initializer = OkfBundleInitializerService::new(runtime.drive_storage())
        .with_registry(&file_registry)
        .with_drive_workspace(runtime.drive_workspace());
    space_service(
        runtime,
        &okf_initializer,
        effective_organization_id(runtime, context),
    )
    .revoke_space_member(
        space_id,
        &context.tenant_id.to_string(),
        parse_member_subject_type(subject_type),
        subject_id.trim(),
        &actor_id,
    )
    .await
    .map_err(ApiError::from)?;
    sdkwork_knowledgebase_observability::audit::record_space_member_revoked(
        space_id,
        context.actor_id.unwrap_or(0),
        member_subject_type_label(subject_type),
        subject_id.trim(),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(())
}

pub(crate) async fn require_enabled_agent_bindings_space_access_with_role(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    bindings: &[KnowledgeAgentBinding],
    required_role: KnowledgeAccessRole,
) -> ApiResult<()> {
    let retrieval_bindings: Vec<KnowledgeRetrievalBinding> = bindings
        .iter()
        .filter(|binding| binding.enabled)
        .map(|binding| KnowledgeRetrievalBinding {
            space_id: binding.space_id,
            source_filter: binding.source_filter.clone(),
            document_filter: binding.document_filter.clone(),
            priority: binding.priority,
            top_k: binding.top_k,
            min_score: binding.min_score,
        })
        .collect();
    require_bindings_space_access_with_role(runtime, context, &retrieval_bindings, required_role)
        .await
}

/// Object-level access decision for an agent profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AgentProfileAccess {
    /// The caller is recorded as the profile creator (`kb_agent_profile.created_by`).
    Owner,
    /// The caller is not the owner but shares an enabled space binding with the profile.
    SpaceBindings,
    /// No owner match and no enabled binding: there is no ACL to consult.
    Denied,
}

fn resolve_agent_profile_access(
    profile: &KnowledgeAgentProfile,
    actor_id: Option<u64>,
) -> AgentProfileAccess {
    if profile.created_by != 0 && actor_id == Some(profile.created_by) {
        return AgentProfileAccess::Owner;
    }
    if !profile.bindings.iter().any(|binding| binding.enabled) {
        // A binding-less profile exposes system_instruction, model parameters, and
        // memory policy without any space ACL to consult, so access must fail closed
        // instead of iterating zero bindings and returning Ok. This covers both a
        // legacy row (created_by == 0) and an owned profile that has not been shared
        // with any space yet.
        return AgentProfileAccess::Denied;
    }
    AgentProfileAccess::SpaceBindings
}

fn agent_profile_access_denied() -> ApiError {
    ApiError::new(
        StatusCode::FORBIDDEN,
        "agent_profile_access_denied",
        "agent profile has no enabled space binding and the caller is not its owner",
    )
}

/// Authorizes object-level access to an agent profile.
///
/// The profile creator always retains access to the profile it created, even
/// before the first space binding is attached. Every other caller is authorized
/// only through the profile's enabled space bindings, exactly as before, and a
/// binding-less profile with no owner match is denied instead of silently
/// passing the tenant-only check.
pub(crate) async fn require_agent_profile_manage_access(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    profile: &KnowledgeAgentProfile,
    required_role: KnowledgeAccessRole,
) -> ApiResult<()> {
    ensure_agent_profile_tenant(runtime, context, profile)?;
    match resolve_agent_profile_access(profile, context.actor_id) {
        AgentProfileAccess::Owner => Ok(()),
        AgentProfileAccess::Denied => Err(agent_profile_access_denied()),
        AgentProfileAccess::SpaceBindings => {
            require_enabled_agent_bindings_space_access_with_role(
                runtime,
                context,
                &profile.bindings,
                required_role,
            )
            .await
        }
    }
}

fn ensure_agent_profile_tenant(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    profile: &KnowledgeAgentProfile,
) -> ApiResult<()> {
    ensure_runtime_tenant(runtime, context)?;
    if profile.tenant_id != context.tenant_id {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "tenant_id_mismatch",
            "agent profile tenant does not match authenticated tenant",
        ));
    }
    Ok(())
}

pub(crate) async fn require_agent_binding_space_access_with_role(
    runtime: &KnowledgebaseRuntime,
    context: &KnowledgeAppRequestContext,
    space_id: u64,
    required_role: KnowledgeAccessRole,
) -> ApiResult<()> {
    require_space_access_with_role(runtime, context, space_id, required_role).await?;
    Ok(())
}

fn member_role_label(role: KnowledgeSpaceMemberRole) -> &'static str {
    match role {
        KnowledgeSpaceMemberRole::Reader => "reader",
        KnowledgeSpaceMemberRole::Writer => "writer",
        KnowledgeSpaceMemberRole::Owner => "owner",
    }
}

fn member_subject_type_label(subject_type: KnowledgeSpaceMemberSubjectType) -> &'static str {
    match subject_type {
        KnowledgeSpaceMemberSubjectType::User => "user",
        KnowledgeSpaceMemberSubjectType::Group => "group",
        KnowledgeSpaceMemberSubjectType::Domain => "domain",
        KnowledgeSpaceMemberSubjectType::App => "app",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdkwork_knowledgebase_contract::rag::{KnowledgeAgentKnowledgeMode, KnowledgeAgentStatus};

    fn binding(space_id: u64, enabled: bool) -> KnowledgeAgentBinding {
        KnowledgeAgentBinding {
            binding_id: space_id + 100,
            profile_id: 501,
            tenant_id: 100_001,
            space_id,
            source_filter: None,
            document_filter: None,
            priority: 0,
            top_k: None,
            min_score: None,
            enabled,
        }
    }

    fn stub_profile(
        created_by: u64,
        bindings: Vec<KnowledgeAgentBinding>,
    ) -> KnowledgeAgentProfile {
        KnowledgeAgentProfile {
            profile_id: 501,
            tenant_id: 100_001,
            created_by,
            name: "Support Agent".to_string(),
            description: None,
            system_instruction: "Answer with citations.".to_string(),
            model_provider_id: "provider.model.openai".to_string(),
            model_id: "gpt-4.1".to_string(),
            model_parameters: Some(r#"{"temperature":0.2}"#.to_string()),
            retrieval_profile_id: None,
            citation_policy: None,
            memory_policy_ref: Some("memory.short_term".to_string()),
            tool_policy_ref: None,
            answer_policy: None,
            knowledge_mode: KnowledgeAgentKnowledgeMode::Rag,
            agent_implementation_id:
                sdkwork_knowledgebase_contract::default_agent_implementation_id(),
            status: KnowledgeAgentStatus::Active,
            bindings,
        }
    }

    #[test]
    fn user_b_cannot_retrieve_update_or_delete_user_a_zero_binding_profile() {
        // Every profile route (retrieve/list/preview/chat with Reader and
        // update/delete/binding mutations with Writer) funnels through this same
        // owner-or-enabled-bindings decision, so a Denied decision covers all of them.
        let profile = stub_profile(42, Vec::new());

        assert_eq!(
            resolve_agent_profile_access(&profile, Some(99)),
            AgentProfileAccess::Denied
        );
        assert_eq!(
            resolve_agent_profile_access(&profile, None),
            AgentProfileAccess::Denied
        );

        let denial = agent_profile_access_denied();
        assert_eq!(denial.status_code(), StatusCode::FORBIDDEN);
        assert_eq!(denial.error_code(), "agent_profile_access_denied");
    }

    #[test]
    fn user_a_can_retrieve_update_or_delete_its_own_zero_binding_profile() {
        let profile = stub_profile(42, Vec::new());

        assert_eq!(
            resolve_agent_profile_access(&profile, Some(42)),
            AgentProfileAccess::Owner
        );
    }

    #[test]
    fn legacy_bindingless_profile_is_denied_for_every_actor() {
        // Pre-ownership rows (created_by == 0) have no owner to match and no space
        // ACL to consult, so they must fail closed instead of passing on tenant only.
        let profile = stub_profile(0, Vec::new());

        assert_eq!(
            resolve_agent_profile_access(&profile, Some(42)),
            AgentProfileAccess::Denied
        );
        assert_eq!(
            resolve_agent_profile_access(&profile, None),
            AgentProfileAccess::Denied
        );
    }

    #[test]
    fn enabled_binding_keeps_a_profile_shared_with_space_members() {
        let profile = stub_profile(42, vec![binding(7, true)]);

        assert_eq!(
            resolve_agent_profile_access(&profile, Some(99)),
            AgentProfileAccess::SpaceBindings
        );
        assert_eq!(
            resolve_agent_profile_access(&profile, Some(42)),
            AgentProfileAccess::Owner
        );
    }

    #[test]
    fn disabled_bindings_do_not_share_a_profile() {
        let profile = stub_profile(42, vec![binding(7, false)]);

        assert_eq!(
            resolve_agent_profile_access(&profile, Some(99)),
            AgentProfileAccess::Denied
        );
    }

    #[test]
    fn request_organization_lane_keeps_tenant_zero_and_positive_scope() {
        let context = |organization_id| KnowledgeAppRequestContext {
            tenant_id: 100_001,
            actor_id: Some(42),
            organization_id,
            session_id: None,
            request_id: "scope-test".to_string(),
            trace_id: None,
            idempotency_key: None,
        };
        assert_eq!(request_organization_id(&context(None)), 0);
        assert_eq!(request_organization_id(&context(Some(0))), 0);
        assert_eq!(request_organization_id(&context(Some(200_001))), 200_001);
    }

    #[test]
    fn team_space_scope_requires_a_verified_organization_login() {
        let context = |organization_id| KnowledgeAppRequestContext {
            tenant_id: 100_001,
            actor_id: Some(42),
            organization_id,
            session_id: None,
            request_id: "team-scope-test".to_string(),
            trace_id: None,
            idempotency_key: None,
        };

        for organization_id in [None, Some(0)] {
            let error =
                ensure_space_scope_allowed(&context(organization_id), KnowledgeSpaceScope::Team)
                    .expect_err("TENANT login must not create a team space");
            assert_eq!(error.status_code(), StatusCode::FORBIDDEN);
            assert_eq!(error.error_code(), "organization_context_required");
        }
        assert!(
            ensure_space_scope_allowed(&context(Some(200_001)), KnowledgeSpaceScope::Team).is_ok()
        );
        assert!(ensure_space_scope_allowed(&context(None), KnowledgeSpaceScope::Personal).is_ok());
    }
}
