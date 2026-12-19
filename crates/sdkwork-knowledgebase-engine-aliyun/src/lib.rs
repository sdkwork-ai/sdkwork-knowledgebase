//! Alibaba Cloud Model Studio Knowledge (Bailian) external knowledge engine adapter.
//!
//! Vendor catalog: `external/knowledge-engines/vendors/aliyun/engine.manifest.json`
//! Handlers and services MUST NOT call Aliyun HTTP directly; only this crate may integrate the API.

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

pub use client::AliyunApiClient;
pub use config::{
    AliyunConnectorConfig, ALIYUN_ALLOW_PRIVATE_NETWORK_ENV, ALIYUN_BASE_URL_ENV,
    ALIYUN_INDEX_ID_ENV,
};

pub const ALIYUN_VENDOR_ID: &str = "aliyun";
pub const ALIYUN_IMPLEMENTATION_ID: &str = "engine.knowledge.external.aliyun";
pub const ALIYUN_AGENT_PROVIDER_ID: &str = "provider.knowledge.external.aliyun";

pub struct AliyunKnowledgeEngine {
    config: Option<AliyunConnectorConfig>,
    client: Option<AliyunApiClient>,
}

impl AliyunKnowledgeEngine {
    pub fn from_env() -> Option<Self> {
        AliyunConnectorConfig::from_env().map(Self::with_config)
    }

    pub fn with_config(config: AliyunConnectorConfig) -> Self {
        match AliyunApiClient::new(config.clone()) {
            Ok(client) => Self {
                config: Some(config),
                client: Some(client),
            },
            Err(error) => {
                sdkwork_knowledgebase_provider_runtime::log_engine_degraded(
                    ALIYUN_IMPLEMENTATION_ID,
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
            "Alibaba Cloud Model Studio Knowledge (Bailian)"
        } else {
            "Alibaba Cloud Model Studio Knowledge (Bailian) - unconfigured"
        };
        if self.config.is_some() {
            descriptor_for_external_search_read(ALIYUN_VENDOR_ID, display_name)
        } else {
            descriptor_for_external(ALIYUN_VENDOR_ID, display_name)
        }
    }

    fn unconfigured_message(&self) -> String {
        format!(
            "Aliyun Model Studio adapter requires {ALIYUN_BASE_URL_ENV}; an active Provider binding must supply a credential reference and the index id"
        )
    }

    fn required_index_id(&self, space_id: u64) -> Result<String, KnowledgeEngineError> {
        self.config
            .as_ref()
            .and_then(|config| config.default_index_id.clone())
            .ok_or_else(|| {
                KnowledgeEngineError::Validation(format!(
                    "Aliyun Model Studio execution requires an active Provider binding with a remote resource id for space_id={space_id}"
                ))
            })
    }
}

#[async_trait]
impl KnowledgeEngine for AliyunKnowledgeEngine {
    fn descriptor(&self) -> KnowledgeEngineDescriptor {
        self.descriptor_value()
    }

    fn bind_provider(
        &self,
        binding: &sdkwork_knowledgebase_contract::provider_binding::KnowledgeEngineProviderBinding,
        credential: Option<KnowledgeEngineProviderCredential>,
    ) -> Result<Arc<dyn KnowledgeEngine>, KnowledgeEngineError> {
        if binding.implementation_id != ALIYUN_IMPLEMENTATION_ID {
            return Err(KnowledgeEngineError::Validation(
                "Aliyun Model Studio cannot bind a different Provider implementation".to_string(),
            ));
        }
        let mut config = self
            .config
            .clone()
            .ok_or_else(|| KnowledgeEngineError::Unsupported(self.unconfigured_message()))?;
        config.api_key = credential
            .ok_or_else(|| {
                KnowledgeEngineError::Validation(
                    "Aliyun Model Studio Provider binding requires a credential reference"
                        .to_string(),
                )
            })?
            .into_secret();
        if is_blank(Some(binding.remote_resource_id.as_str())) {
            return Err(KnowledgeEngineError::Validation(
                "Aliyun Model Studio binding requires an index id as the remote resource"
                    .to_string(),
            ));
        }
        config.default_index_id = Some(binding.remote_resource_id.clone());
        let engine = Self::with_config(config);
        if engine.client.is_none() {
            return Err(KnowledgeEngineError::Validation(
                "Aliyun Model Studio base URL does not satisfy the Provider runtime target policy"
                    .to_string(),
            ));
        }
        Ok(Arc::new(engine))
    }

    async fn health(&self) -> Result<KnowledgeEngineHealth, KnowledgeEngineError> {
        let Some(client) = self.client.as_ref() else {
            return Ok(KnowledgeEngineHealth {
                implementation_id: ALIYUN_IMPLEMENTATION_ID.to_string(),
                status: KnowledgeEngineHealthStatus::Degraded,
                detail: Some(self.unconfigured_message()),
            });
        };
        if self
            .config
            .as_ref()
            .and_then(|config| config.default_index_id.as_ref())
            .is_none()
        {
            return Ok(KnowledgeEngineHealth {
                implementation_id: ALIYUN_IMPLEMENTATION_ID.to_string(),
                status: KnowledgeEngineHealthStatus::Degraded,
                detail: Some(
                    "Aliyun Model Studio connector health requires an active Provider binding with an index id"
                        .to_string(),
                ),
            });
        }
        match client.connector_health().await {
            Ok(()) => Ok(KnowledgeEngineHealth {
                implementation_id: ALIYUN_IMPLEMENTATION_ID.to_string(),
                status: KnowledgeEngineHealthStatus::Available,
                detail: None,
            }),
            Err(error) => Ok(KnowledgeEngineHealth {
                implementation_id: ALIYUN_IMPLEMENTATION_ID.to_string(),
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
        let index_id = self.required_index_id(request.space_id)?;
        let provider_context = ProviderExecutionContext::from_knowledge_engine_request(
            context,
            ALIYUN_IMPLEMENTATION_ID,
            ProviderOperation::Search,
            request.tenant_id,
            request.space_id,
        )
        .map_err(KnowledgeEngineError::from)?;
        client
            .retrieve(
                &provider_context,
                request.space_id,
                &index_id,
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
                    "Aliyun Model Studio read_document requires docId#chunkId ids from search hits"
                        .to_string(),
                )
            })?;
        let prefix = format!("{}/", request.space_id);
        let document_id = document_hint
            .strip_prefix(&prefix)
            .unwrap_or(&document_hint);
        let index_id = self.required_index_id(request.space_id)?;
        let provider_context = ProviderExecutionContext::from_knowledge_engine_request(
            context,
            ALIYUN_IMPLEMENTATION_ID,
            ProviderOperation::Read,
            request.tenant_id,
            request.space_id,
        )
        .map_err(KnowledgeEngineError::from)?;
        client
            .read_chunk(
                &provider_context,
                request.space_id,
                &index_id,
                document_id,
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
            "adapter-tier list_documents is unsupported; use search hits or the Aliyun console for document management"
                .to_string(),
        ))
    }
}

#[async_trait]
impl ExternalKnowledgeEngine for AliyunKnowledgeEngine {
    async fn connector_health(&self) -> Result<KnowledgeEngineHealth, KnowledgeEngineError> {
        self.health().await
    }

    async fn sync_sources(
        &self,
        _context: &KnowledgeEngineExecutionContext,
        _space_id: u64,
    ) -> Result<u32, KnowledgeEngineError> {
        Err(KnowledgeEngineError::Unsupported(
            "Aliyun Model Studio sync_sources is unsupported; ingestion remains in the Aliyun console"
                .to_string(),
        ))
    }
}
