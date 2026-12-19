//! Huawei Cloud AppStage Knowledge Center external knowledge engine adapter.
//!
//! Vendor catalog: `external/knowledge-engines/vendors/huaweicloud/engine.manifest.json`
//! Handlers and services MUST NOT call Huawei Cloud HTTP directly; only this crate may integrate the API.

mod client;
mod config;

use async_trait::async_trait;
use sdkwork_intelligence_knowledgebase_service::knowledge_engine::KnowledgeEngine;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_engine::ExternalKnowledgeEngine;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_provider_credential_resolver::KnowledgeEngineProviderCredential;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    descriptor_for_external, descriptor_for_external_search_read, parse_compound_document_ref,
    KnowledgeEngineDescriptor, KnowledgeEngineDocument, KnowledgeEngineDocumentList,
    KnowledgeEngineError, KnowledgeEngineHealth, KnowledgeEngineHealthStatus,
    KnowledgeEngineListRequest, KnowledgeEngineReadRequest, KnowledgeEngineSearchRequest,
    KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_contract::provider_binding::KnowledgeEngineExecutionContext;
use sdkwork_knowledgebase_provider_runtime::{ProviderExecutionContext, ProviderOperation};
use sdkwork_utils_rust::is_blank;
use std::sync::Arc;

pub use client::HuaweicloudApiClient;
pub use config::{
    HuaweicloudConnectorConfig, HUAWEICLOUD_ALLOW_PRIVATE_NETWORK_ENV, HUAWEICLOUD_BASE_URL_ENV,
    HUAWEICLOUD_DEFAULT_BASE_URL, HUAWEICLOUD_KNOWLEDGE_BASE_ID_ENV,
};

pub const HUAWEICLOUD_VENDOR_ID: &str = "huaweicloud";
pub const HUAWEICLOUD_IMPLEMENTATION_ID: &str = "engine.knowledge.external.huaweicloud";
pub const HUAWEICLOUD_AGENT_PROVIDER_ID: &str = "provider.knowledge.external.huaweicloud";

pub struct HuaweicloudKnowledgeEngine {
    config: Option<HuaweicloudConnectorConfig>,
    client: Option<HuaweicloudApiClient>,
}

impl HuaweicloudKnowledgeEngine {
    pub fn from_env() -> Option<Self> {
        HuaweicloudConnectorConfig::from_env().map(Self::with_config)
    }

    pub fn with_config(config: HuaweicloudConnectorConfig) -> Self {
        match HuaweicloudApiClient::new(config.clone()) {
            Ok(client) => Self {
                config: Some(config),
                client: Some(client),
            },
            Err(error) => {
                sdkwork_knowledgebase_provider_runtime::log_engine_degraded(
                    HUAWEICLOUD_IMPLEMENTATION_ID,
                    &error,
                );
                Self {
                    config: None,
                    client: None,
                }
            }
        }
    }

    fn descriptor_value(&self) -> KnowledgeEngineDescriptor {
        let display_name = if self.config.is_some() {
            "Huawei Cloud AppStage Knowledge Center"
        } else {
            "Huawei Cloud AppStage Knowledge Center - unconfigured"
        };
        if self.config.is_some() {
            descriptor_for_external_search_read(HUAWEICLOUD_VENDOR_ID, display_name)
        } else {
            descriptor_for_external(HUAWEICLOUD_VENDOR_ID, display_name)
        }
    }

    fn unconfigured_message(&self) -> String {
        format!(
            "Huawei Cloud adapter requires {HUAWEICLOUD_BASE_URL_ENV}; an active Provider binding must supply a credential reference and the knowledge base id"
        )
    }

    fn required_knowledge_base_id(&self, space_id: u64) -> Result<String, KnowledgeEngineError> {
        self.config
            .as_ref()
            .and_then(|config| config.default_knowledge_base_id.clone())
            .ok_or_else(|| {
                KnowledgeEngineError::Validation(format!(
                    "Huawei Cloud execution requires an active Provider binding with a remote resource id for space_id={space_id}"
                ))
            })
    }
}

#[async_trait]
impl KnowledgeEngine for HuaweicloudKnowledgeEngine {
    fn descriptor(&self) -> KnowledgeEngineDescriptor {
        self.descriptor_value()
    }

    fn bind_provider(
        &self,
        binding: &sdkwork_knowledgebase_contract::provider_binding::KnowledgeEngineProviderBinding,
        credential: Option<KnowledgeEngineProviderCredential>,
    ) -> Result<Arc<dyn KnowledgeEngine>, KnowledgeEngineError> {
        if binding.implementation_id != HUAWEICLOUD_IMPLEMENTATION_ID {
            return Err(KnowledgeEngineError::Validation(
                "Huawei Cloud AppStage cannot bind a different Provider implementation".to_string(),
            ));
        }
        let mut config = self
            .config
            .clone()
            .ok_or_else(|| KnowledgeEngineError::Unsupported(self.unconfigured_message()))?;
        config.api_key = credential
            .ok_or_else(|| {
                KnowledgeEngineError::Validation(
                    "Huawei Cloud Provider binding requires a credential reference".to_string(),
                )
            })?
            .into_secret();
        if is_blank(Some(binding.remote_resource_id.as_str())) {
            return Err(KnowledgeEngineError::Validation(
                "Huawei Cloud binding requires a knowledge base id as the remote resource"
                    .to_string(),
            ));
        }
        config.default_knowledge_base_id = Some(binding.remote_resource_id.clone());
        let engine = Self::with_config(config);
        if engine.client.is_none() {
            return Err(KnowledgeEngineError::Validation(
                "Huawei Cloud base URL does not satisfy the Provider runtime target policy"
                    .to_string(),
            ));
        }
        Ok(Arc::new(engine))
    }

    async fn health(&self) -> Result<KnowledgeEngineHealth, KnowledgeEngineError> {
        let Some(client) = self.client.as_ref() else {
            return Ok(KnowledgeEngineHealth {
                implementation_id: HUAWEICLOUD_IMPLEMENTATION_ID.to_string(),
                status: KnowledgeEngineHealthStatus::Degraded,
                detail: Some(self.unconfigured_message()),
            });
        };
        let Some(knowledge_base_id) = self
            .config
            .as_ref()
            .and_then(|config| config.default_knowledge_base_id.clone())
        else {
            return Ok(KnowledgeEngineHealth {
                implementation_id: HUAWEICLOUD_IMPLEMENTATION_ID.to_string(),
                status: KnowledgeEngineHealthStatus::Degraded,
                detail: Some(
                    "Huawei Cloud connector health requires an active Provider binding with a knowledge base id"
                        .to_string(),
                ),
            });
        };
        match client.connector_health(&knowledge_base_id).await {
            Ok(()) => Ok(KnowledgeEngineHealth {
                implementation_id: HUAWEICLOUD_IMPLEMENTATION_ID.to_string(),
                status: KnowledgeEngineHealthStatus::Available,
                detail: None,
            }),
            Err(error) => Ok(KnowledgeEngineHealth {
                implementation_id: HUAWEICLOUD_IMPLEMENTATION_ID.to_string(),
                status: KnowledgeEngineHealthStatus::Degraded,
                detail: Some(error.to_string()),
            }),
        }
    }

    async fn search(
        &self,
        context: &KnowledgeEngineExecutionContext,
        request: KnowledgeEngineSearchRequest,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let Some(client) = self.client.as_ref() else {
            return Err(KnowledgeEngineError::Unsupported(
                self.unconfigured_message(),
            ));
        };
        let knowledge_base_id = self.required_knowledge_base_id(request.space_id)?;
        let provider_context = ProviderExecutionContext::from_knowledge_engine_request(
            context,
            HUAWEICLOUD_IMPLEMENTATION_ID,
            ProviderOperation::Search,
            request.tenant_id,
            request.space_id,
        )
        .map_err(KnowledgeEngineError::from)?;
        client
            .retrieve(
                &provider_context,
                request.space_id,
                &knowledge_base_id,
                &request.query,
                request.top_k,
            )
            .await
    }

    async fn read_document(
        &self,
        context: &KnowledgeEngineExecutionContext,
        request: KnowledgeEngineReadRequest,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let Some(client) = self.client.as_ref() else {
            return Err(KnowledgeEngineError::Unsupported(
                self.unconfigured_message(),
            ));
        };
        let (document_hint, chunk_id) = parse_compound_document_ref(&request.document_id)
            .ok_or_else(|| {
                KnowledgeEngineError::Validation(
                    "Huawei Cloud read_document requires fileName#chunkId ids from search hits"
                        .to_string(),
                )
            })?;
        let prefix = format!("{}/", request.space_id);
        let title = document_hint
            .strip_prefix(&prefix)
            .unwrap_or(&document_hint);
        let knowledge_base_id = self.required_knowledge_base_id(request.space_id)?;
        let provider_context = ProviderExecutionContext::from_knowledge_engine_request(
            context,
            HUAWEICLOUD_IMPLEMENTATION_ID,
            ProviderOperation::Read,
            request.tenant_id,
            request.space_id,
        )
        .map_err(KnowledgeEngineError::from)?;
        client
            .read_chunk(
                &provider_context,
                request.space_id,
                &knowledge_base_id,
                &request.document_id,
                title,
                &chunk_id,
            )
            .await
    }

    async fn list_documents(
        &self,
        _context: &KnowledgeEngineExecutionContext,
        _request: KnowledgeEngineListRequest,
    ) -> Result<KnowledgeEngineDocumentList, KnowledgeEngineError> {
        Err(KnowledgeEngineError::Unsupported(
            "adapter-tier list_documents is unsupported; use search hits or the Huawei Cloud console for document management"
                .to_string(),
        ))
    }
}

#[async_trait]
impl ExternalKnowledgeEngine for HuaweicloudKnowledgeEngine {
    async fn connector_health(&self) -> Result<KnowledgeEngineHealth, KnowledgeEngineError> {
        self.health().await
    }

    async fn sync_sources(
        &self,
        _context: &KnowledgeEngineExecutionContext,
        _space_id: u64,
    ) -> Result<u32, KnowledgeEngineError> {
        Err(KnowledgeEngineError::Unsupported(
            "Huawei Cloud sync_sources is unsupported; ingestion remains in the Huawei Cloud console"
                .to_string(),
        ))
    }
}
