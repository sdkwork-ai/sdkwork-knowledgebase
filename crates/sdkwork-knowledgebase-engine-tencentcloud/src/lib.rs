//! Tencent Cloud LLM Knowledge Engine (LKEAP) external knowledge engine adapter.
//!
//! Vendor catalog: `external/knowledge-engines/vendors/tencentcloud/engine.manifest.json`
//! Handlers and services MUST NOT call Tencent Cloud HTTP directly; only this crate may integrate the API.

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
use zeroize::Zeroizing;

pub use client::TencentcloudApiClient;
pub use config::{
    TencentcloudConnectorConfig, TENCENTCLOUD_ALLOW_PRIVATE_NETWORK_ENV, TENCENTCLOUD_BASE_URL_ENV,
    TENCENTCLOUD_DEFAULT_BASE_URL, TENCENTCLOUD_DEFAULT_REGION, TENCENTCLOUD_KNOWLEDGE_BASE_ID_ENV,
    TENCENTCLOUD_REGION_ENV,
};

pub const TENCENTCLOUD_VENDOR_ID: &str = "tencentcloud";
pub const TENCENTCLOUD_IMPLEMENTATION_ID: &str = "engine.knowledge.external.tencentcloud";
pub const TENCENTCLOUD_AGENT_PROVIDER_ID: &str = "provider.knowledge.external.tencentcloud";

pub struct TencentcloudKnowledgeEngine {
    config: Option<TencentcloudConnectorConfig>,
    client: Option<TencentcloudApiClient>,
}

impl TencentcloudKnowledgeEngine {
    pub fn from_env() -> Option<Self> {
        TencentcloudConnectorConfig::from_env().map(Self::with_config)
    }

    pub fn with_config(config: TencentcloudConnectorConfig) -> Self {
        match TencentcloudApiClient::new(config.clone()) {
            Ok(client) => Self {
                config: Some(config),
                client: Some(client),
            },
            Err(error) => {
                sdkwork_knowledgebase_provider_runtime::log_engine_degraded(
                    TENCENTCLOUD_IMPLEMENTATION_ID,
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
            "Tencent Cloud LLM Knowledge Engine (LKEAP)"
        } else {
            "Tencent Cloud LLM Knowledge Engine (LKEAP) - unconfigured"
        };
        if self.config.is_some() {
            descriptor_for_external_search_read(TENCENTCLOUD_VENDOR_ID, display_name)
        } else {
            descriptor_for_external(TENCENTCLOUD_VENDOR_ID, display_name)
        }
    }

    fn unconfigured_message(&self) -> String {
        format!(
            "Tencent Cloud LKEAP adapter requires {TENCENTCLOUD_BASE_URL_ENV}; an active Provider binding must supply a credential reference and the knowledge base id"
        )
    }

    fn required_knowledge_base_id(&self, space_id: u64) -> Result<String, KnowledgeEngineError> {
        self.config
            .as_ref()
            .and_then(|config| config.default_knowledge_base_id.clone())
            .ok_or_else(|| {
                KnowledgeEngineError::Validation(format!(
                    "Tencent Cloud LKEAP execution requires an active Provider binding with a remote resource id for space_id={space_id}"
                ))
            })
    }
}

fn parse_secret_pair(
    secret: &str,
) -> Result<(Zeroizing<String>, Zeroizing<String>), KnowledgeEngineError> {
    let trimmed = secret.trim();
    if trimmed.starts_with('{') {
        let value: serde_json::Value = serde_json::from_str(trimmed).map_err(|_| {
            KnowledgeEngineError::Validation(
                "Tencent Cloud credential JSON must contain secretId and secretKey".to_string(),
            )
        })?;
        let secret_id = value
            .get("secretId")
            .or_else(|| value.get("SecretId"))
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let secret_key = value
            .get("secretKey")
            .or_else(|| value.get("SecretKey"))
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if let (Some(secret_id), Some(secret_key)) = (secret_id, secret_key) {
            return Ok((
                Zeroizing::new(secret_id.to_string()),
                Zeroizing::new(secret_key.to_string()),
            ));
        }
    }
    let (secret_id, secret_key) = trimmed.split_once(':').ok_or_else(|| {
        KnowledgeEngineError::Validation(
            "Tencent Cloud credential must be secretId:secretKey or JSON with secretId/secretKey"
                .to_string(),
        )
    })?;
    if is_blank(Some(secret_id)) || is_blank(Some(secret_key)) {
        return Err(KnowledgeEngineError::Validation(
            "Tencent Cloud credential must contain both SecretId and SecretKey".to_string(),
        ));
    }
    Ok((
        Zeroizing::new(secret_id.trim().to_string()),
        Zeroizing::new(secret_key.trim().to_string()),
    ))
}

#[async_trait]
impl KnowledgeEngine for TencentcloudKnowledgeEngine {
    fn descriptor(&self) -> KnowledgeEngineDescriptor {
        self.descriptor_value()
    }

    fn bind_provider(
        &self,
        binding: &sdkwork_knowledgebase_contract::provider_binding::KnowledgeEngineProviderBinding,
        credential: Option<KnowledgeEngineProviderCredential>,
    ) -> Result<Arc<dyn KnowledgeEngine>, KnowledgeEngineError> {
        if binding.implementation_id != TENCENTCLOUD_IMPLEMENTATION_ID {
            return Err(KnowledgeEngineError::Validation(
                "Tencent Cloud LKEAP cannot bind a different Provider implementation".to_string(),
            ));
        }
        let mut config = self
            .config
            .clone()
            .ok_or_else(|| KnowledgeEngineError::Unsupported(self.unconfigured_message()))?;
        let credential = credential.ok_or_else(|| {
            KnowledgeEngineError::Validation(
                "Tencent Cloud LKEAP Provider binding requires a credential reference".to_string(),
            )
        })?;
        let (secret_id, secret_key) = parse_secret_pair(credential.into_secret().as_str())?;
        config.secret_id = secret_id;
        config.secret_key = secret_key;
        if is_blank(Some(binding.remote_resource_id.as_str())) {
            return Err(KnowledgeEngineError::Validation(
                "Tencent Cloud LKEAP binding requires a knowledge base id as the remote resource"
                    .to_string(),
            ));
        }
        config.default_knowledge_base_id = Some(binding.remote_resource_id.clone());
        let engine = Self::with_config(config);
        if engine.client.is_none() {
            return Err(KnowledgeEngineError::Validation(
                "Tencent Cloud base URL does not satisfy the Provider runtime target policy"
                    .to_string(),
            ));
        }
        Ok(Arc::new(engine))
    }

    async fn health(&self) -> Result<KnowledgeEngineHealth, KnowledgeEngineError> {
        let Some(client) = self.client.as_ref() else {
            return Ok(KnowledgeEngineHealth {
                implementation_id: TENCENTCLOUD_IMPLEMENTATION_ID.to_string(),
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
                implementation_id: TENCENTCLOUD_IMPLEMENTATION_ID.to_string(),
                status: KnowledgeEngineHealthStatus::Degraded,
                detail: Some(
                    "Tencent Cloud LKEAP connector health requires an active Provider binding with a knowledge base id"
                        .to_string(),
                ),
            });
        };
        match client.connector_health(&knowledge_base_id).await {
            Ok(()) => Ok(KnowledgeEngineHealth {
                implementation_id: TENCENTCLOUD_IMPLEMENTATION_ID.to_string(),
                status: KnowledgeEngineHealthStatus::Available,
                detail: None,
            }),
            Err(error) => Ok(KnowledgeEngineHealth {
                implementation_id: TENCENTCLOUD_IMPLEMENTATION_ID.to_string(),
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
            TENCENTCLOUD_IMPLEMENTATION_ID,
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
        let (document_hint, ordinal) = parse_compound_document_ref(&request.document_id)
            .ok_or_else(|| {
                KnowledgeEngineError::Validation(
                    "Tencent Cloud LKEAP read_document requires title#ordinal ids from search hits"
                        .to_string(),
                )
            })?;
        let ordinal = ordinal.parse::<usize>().map_err(|_| {
            KnowledgeEngineError::Validation(
                "Tencent Cloud LKEAP chunk ordinal must be a non-negative integer".to_string(),
            )
        })?;
        let prefix = format!("{}/", request.space_id);
        let title = document_hint
            .strip_prefix(&prefix)
            .unwrap_or(&document_hint);
        let knowledge_base_id = self.required_knowledge_base_id(request.space_id)?;
        let provider_context = ProviderExecutionContext::from_knowledge_engine_request(
            context,
            TENCENTCLOUD_IMPLEMENTATION_ID,
            ProviderOperation::Read,
            request.tenant_id,
            request.space_id,
        )
        .map_err(KnowledgeEngineError::from)?;
        client
            .read_record(
                &provider_context,
                request.space_id,
                &knowledge_base_id,
                &request.document_id,
                title,
                ordinal,
            )
            .await
    }

    async fn list_documents(
        &self,
        _context: &KnowledgeEngineExecutionContext,
        _request: KnowledgeEngineListRequest,
    ) -> Result<KnowledgeEngineDocumentList, KnowledgeEngineError> {
        Err(KnowledgeEngineError::Unsupported(
            "adapter-tier list_documents is unsupported; use search hits or the Tencent Cloud console for document management"
                .to_string(),
        ))
    }
}

#[async_trait]
impl ExternalKnowledgeEngine for TencentcloudKnowledgeEngine {
    async fn connector_health(&self) -> Result<KnowledgeEngineHealth, KnowledgeEngineError> {
        self.health().await
    }

    async fn sync_sources(
        &self,
        _context: &KnowledgeEngineExecutionContext,
        _space_id: u64,
    ) -> Result<u32, KnowledgeEngineError> {
        Err(KnowledgeEngineError::Unsupported(
            "Tencent Cloud LKEAP sync_sources is unsupported; ingestion remains in the Tencent Cloud console"
                .to_string(),
        ))
    }
}
