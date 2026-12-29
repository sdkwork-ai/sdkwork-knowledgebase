use async_trait::async_trait;
use sdkwork_intelligence_knowledgebase_service::knowledge_engine::KnowledgeEngineRegistry;
use sdkwork_intelligence_knowledgebase_service::okf::{
    OkfBundleFileRegistryService, OkfBundleInitializerService,
};
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_access_control::KnowledgeAccessRole;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_space_store::{
    KnowledgeSpaceStore, UpdateKnowledgeSpaceRecord,
};
use sdkwork_knowledgebase_contract::knowledge_engine::KnowledgeEngineCapability;
use sdkwork_knowledgebase_contract::provider_binding::{
    KnowledgeEngineProviderBinding, KnowledgeEngineProviderBindingState,
    KnowledgeEngineProviderCatalog, KnowledgeSpaceProviderSelection,
    ListKnowledgeEngineProviderBindingsRequest, UpdateKnowledgeSpaceProviderRequest,
};
use sdkwork_knowledgebase_contract::rag::KnowledgeAgentKnowledgeMode;
use sdkwork_utils_rust::{is_blank, PageInfo, PageMode, SdkWorkPageData};

use crate::hosted_access::{require_space_access, require_space_access_with_role};
use crate::ports::{KnowledgeAppRequestContext, KnowledgeProviderAppService};
use crate::runtime::KnowledgebaseRuntime;
use crate::{ApiError, ApiResult};

/// App and open Provider discovery/switching over the existing Provider SPI.
///
/// This service never creates or rotates credentials. App callers must pass
/// the space ACL check before entering the `*_privileged` helpers; open API
/// callers are gated by the `knowledge.platform.manage` contract scope.
#[derive(Clone)]
pub(crate) struct HostedProviderService {
    runtime: KnowledgebaseRuntime,
}

impl HostedProviderService {
    pub(crate) fn new(runtime: KnowledgebaseRuntime) -> Self {
        Self { runtime }
    }

    pub(crate) async fn provider_catalog(
        &self,
        context: KnowledgeAppRequestContext,
    ) -> ApiResult<KnowledgeEngineProviderCatalog> {
        let execution_context = self
            .runtime
            .knowledge_engine_execution_context(&context, Vec::new())?;
        self.runtime
            .knowledge_engine_provider_binding_service()
            .registered_provider_catalog_for_actor(&execution_context)
            .map_err(ApiError::from)
    }

    pub(crate) async fn list_space_provider_bindings_privileged(
        &self,
        context: KnowledgeAppRequestContext,
        space_id: u64,
        lifecycle_state: Option<KnowledgeEngineProviderBindingState>,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> ApiResult<SdkWorkPageData<KnowledgeEngineProviderBinding>> {
        let page_size = page_size.unwrap_or(20).clamp(1, 200);
        let organization_id = context.organization_id.unwrap_or(0);
        self.ensure_space_exists(space_id, organization_id).await?;
        let execution_context = self
            .runtime
            .knowledge_engine_execution_context(&context, vec![space_id])?;
        let page = self
            .runtime
            .knowledge_engine_provider_binding_service()
            .list_bindings_for_actor(
                &execution_context,
                ListKnowledgeEngineProviderBindingsRequest {
                    space_id: Some(space_id),
                    lifecycle_state,
                    cursor,
                    page_size: Some(page_size),
                },
            )
            .await
            .map_err(ApiError::from)?;
        Ok(SdkWorkPageData {
            items: page.items,
            page_info: PageInfo {
                mode: PageMode::Cursor,
                page: None,
                page_size: Some(page_size as i32),
                total_items: None,
                total_pages: None,
                has_more: Some(page.next_cursor.is_some()),
                next_cursor: page.next_cursor,
            },
        })
    }

    pub(crate) async fn switch_space_provider_privileged(
        &self,
        context: KnowledgeAppRequestContext,
        space_id: u64,
        request: UpdateKnowledgeSpaceProviderRequest,
    ) -> ApiResult<KnowledgeSpaceProviderSelection> {
        let organization_id = context.organization_id.unwrap_or(0);
        self.ensure_space_exists(space_id, organization_id).await?;
        let execution_context = self
            .runtime
            .knowledge_engine_execution_context(&context, vec![space_id])?;
        let implementation_id = request.implementation_id.trim();
        if is_blank(Some(implementation_id)) {
            return Err(ApiError::invalid_request(
                "provider_implementation_required",
                "implementationId is required",
            ));
        }
        let engine = self
            .runtime
            .knowledge_engine_registry()
            .resolve_by_id(implementation_id)
            .map_err(|error| ApiError::from(error))?;
        let descriptor = engine.descriptor();

        if descriptor.knowledge_mode == KnowledgeAgentKnowledgeMode::External {
            return self
                .switch_to_external_provider(&execution_context, space_id, &request, descriptor)
                .await;
        }

        if request.binding_id.is_some() || request.expected_binding_version.is_some() {
            return Err(ApiError::invalid_request(
                "provider_binding_not_applicable",
                "bindingId and expectedBindingVersion apply only to external Providers",
            ));
        }

        if descriptor.knowledge_mode == KnowledgeAgentKnowledgeMode::OkfBundle {
            self.ensure_okf_bundle_initialized(space_id, organization_id)
                .await?;
        }
        self.update_space_knowledge_mode(space_id, descriptor.knowledge_mode, organization_id)
            .await?;

        Ok(KnowledgeSpaceProviderSelection {
            space_id,
            knowledge_mode: descriptor.knowledge_mode,
            implementation_id: descriptor.implementation_id.clone(),
            display_name: descriptor.display_name.clone(),
            binding: None,
            capabilities: descriptor.capabilities,
        })
    }

    async fn switch_to_external_provider(
        &self,
        execution_context: &sdkwork_knowledgebase_contract::provider_binding::KnowledgeEngineExecutionContext,
        space_id: u64,
        request: &UpdateKnowledgeSpaceProviderRequest,
        descriptor: sdkwork_knowledgebase_contract::knowledge_engine::KnowledgeEngineDescriptor,
    ) -> ApiResult<KnowledgeSpaceProviderSelection> {
        let service = self.runtime.knowledge_engine_provider_binding_service();
        let mut bindings = Vec::new();
        let mut cursor = None;
        loop {
            let page = service
                .list_bindings_for_actor(
                    execution_context,
                    ListKnowledgeEngineProviderBindingsRequest {
                        space_id: Some(space_id),
                        lifecycle_state: None,
                        cursor: cursor.clone(),
                        page_size: Some(200),
                    },
                )
                .await
                .map_err(ApiError::from)?;
            bindings.extend(page.items);
            match page.next_cursor {
                Some(next) if cursor.as_deref() != Some(next.as_str()) => cursor = Some(next),
                _ => break,
            }
        }
        let implementation_id = descriptor.implementation_id.as_str();
        let candidates = bindings
            .into_iter()
            .filter(|binding| {
                binding.implementation_id == implementation_id
                    && binding
                        .capability_snapshot
                        .contains(&KnowledgeEngineCapability::Health)
                    && binding
                        .capability_snapshot
                        .contains(&KnowledgeEngineCapability::Search)
                    && matches!(
                        binding.lifecycle_state,
                        KnowledgeEngineProviderBindingState::Testing
                            | KnowledgeEngineProviderBindingState::Active
                    )
            })
            .collect::<Vec<_>>();

        let selected = if let Some(binding_id) = request.binding_id {
            let binding = service
                .get_binding_for_actor(execution_context, binding_id)
                .await
                .map_err(ApiError::from)?;
            if binding.space_id != space_id
                || binding.implementation_id != implementation_id
                || !candidates
                    .iter()
                    .any(|candidate| candidate.id == binding.id)
            {
                return Err(ApiError::invalid_request(
                    "provider_binding_not_selectable",
                    "bindingId must identify a tested binding of the requested implementation in this space",
                ));
            }
            binding
        } else if let Some(active) = candidates
            .iter()
            .find(|binding| binding.lifecycle_state == KnowledgeEngineProviderBindingState::Active)
        {
            active.clone()
        } else if candidates.len() == 1 {
            candidates[0].clone()
        } else if candidates.is_empty() {
            return Err(ApiError::invalid_request(
                "provider_binding_not_ready",
                "no tested external Provider binding exposes health and search for this space; configure and test the binding in the Provider admin",
            ));
        } else {
            return Err(ApiError::invalid_request(
                "provider_binding_ambiguous",
                "multiple tested bindings exist for this implementation; select one with bindingId",
            ));
        };

        if let Some(expected_version) = request.expected_binding_version {
            if expected_version != selected.version {
                return Err(ApiError::conflict(
                    "provider_binding_version_conflict",
                    "the selected Provider binding has changed; reload and retry",
                ));
            }
        }

        let active = if selected.lifecycle_state == KnowledgeEngineProviderBindingState::Active {
            selected
        } else {
            service
                .activate_binding_for_actor(
                    execution_context,
                    selected.id,
                    request.expected_binding_version.unwrap_or(selected.version),
                )
                .await
                .map_err(ApiError::from)?
        };
        self.update_space_knowledge_mode(
            space_id,
            KnowledgeAgentKnowledgeMode::External,
            execution_context.organization_id,
        )
        .await?;

        Ok(KnowledgeSpaceProviderSelection {
            space_id,
            knowledge_mode: descriptor.knowledge_mode,
            implementation_id: descriptor.implementation_id.clone(),
            display_name: descriptor.display_name.clone(),
            capabilities: active.capability_snapshot.clone(),
            binding: Some(active),
        })
    }

    async fn update_space_knowledge_mode(
        &self,
        space_id: u64,
        knowledge_mode: KnowledgeAgentKnowledgeMode,
        organization_id: u64,
    ) -> ApiResult<()> {
        self.runtime
            .space_store()
            .update_space_in_organization(
                space_id,
                UpdateKnowledgeSpaceRecord {
                    name: None,
                    description: None,
                    knowledge_mode: Some(knowledge_mode),
                    scope: None,
                    category: None,
                    icon: None,
                },
                Some(organization_id),
            )
            .await
            .map(|_| ())
            .map_err(ApiError::from)
    }

    async fn ensure_space_exists(&self, space_id: u64, organization_id: u64) -> ApiResult<()> {
        self.runtime
            .space_store()
            .get_space_in_organization(space_id, Some(organization_id))
            .await
            .map(|_| ())
            .map_err(ApiError::from)
    }

    async fn ensure_okf_bundle_initialized(
        &self,
        space_id: u64,
        organization_id: u64,
    ) -> ApiResult<()> {
        let space = self
            .runtime
            .space_store()
            .get_space_in_organization(space_id, Some(organization_id))
            .await
            .map_err(ApiError::from)?;
        if space.okf_bundle_initialized {
            return Ok(());
        }
        let file_registry = OkfBundleFileRegistryService::new(self.runtime.okf_bundle_file_store());
        let initializer = OkfBundleInitializerService::new(self.runtime.drive_storage())
            .with_registry(&file_registry)
            .with_drive_workspace(self.runtime.drive_workspace());
        initializer
            .initialize_standard_files(space_id, &space.name, space.drive_space_id.as_deref())
            .await
            .map_err(|error| {
                ApiError::internal("provider_switch_okf_init_failed", error.to_string())
            })?;
        self.runtime
            .space_store()
            .mark_okf_bundle_initialized_in_organization(space_id, Some(organization_id))
            .await
            .map_err(ApiError::from)?;
        Ok(())
    }
}

#[async_trait]
impl KnowledgeProviderAppService for HostedProviderService {
    async fn retrieve_provider_catalog(
        &self,
        context: KnowledgeAppRequestContext,
    ) -> ApiResult<KnowledgeEngineProviderCatalog> {
        self.provider_catalog(context).await
    }

    async fn list_space_provider_bindings(
        &self,
        context: KnowledgeAppRequestContext,
        space_id: u64,
        lifecycle_state: Option<KnowledgeEngineProviderBindingState>,
        cursor: Option<String>,
        page_size: Option<u32>,
    ) -> ApiResult<SdkWorkPageData<KnowledgeEngineProviderBinding>> {
        require_space_access(&self.runtime, &context, space_id).await?;
        self.list_space_provider_bindings_privileged(
            context,
            space_id,
            lifecycle_state,
            cursor,
            page_size,
        )
        .await
    }

    async fn switch_space_provider(
        &self,
        context: KnowledgeAppRequestContext,
        space_id: u64,
        request: UpdateKnowledgeSpaceProviderRequest,
    ) -> ApiResult<KnowledgeSpaceProviderSelection> {
        require_space_access_with_role(
            &self.runtime,
            &context,
            space_id,
            KnowledgeAccessRole::Owner,
        )
        .await?;
        self.switch_space_provider_privileged(context, space_id, request)
            .await
    }
}
