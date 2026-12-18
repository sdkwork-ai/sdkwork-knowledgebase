//! Tencent Cloud LKEAP HTTP client with TC3-HMAC-SHA256 request signing.

use hmac::{Hmac, KeyInit, Mac};
use reqwest::header::{HeaderName, HeaderValue, CONTENT_TYPE};
use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    engine_provider_error, ProviderErrorCategory, ProviderExecutionContext, ProviderHttpRequest,
    ProviderOperation, ProviderRuntime,
};
use sdkwork_utils_rust::is_blank;
use serde_json::Value;
use sha2::{Digest, Sha256};
use time::OffsetDateTime;

use crate::config::{TencentcloudConnectorConfig, TENCENTCLOUD_API_VERSION, TENCENTCLOUD_SERVICE};
use crate::TENCENTCLOUD_IMPLEMENTATION_ID;

type HmacSha256 = Hmac<Sha256>;

const SIGNED_HEADERS: &str =
    "content-type;host;x-tc-action;x-tc-region;x-tc-timestamp;x-tc-version";
const CANONICAL_CONTENT_TYPE: &str = "application/json; charset=utf-8";

#[derive(Clone)]
pub struct TencentcloudApiClient {
    config: TencentcloudConnectorConfig,
    http: ProviderRuntime,
    host: String,
}

impl TencentcloudApiClient {
    pub fn new(config: TencentcloudConnectorConfig) -> Result<Self, KnowledgeEngineError> {
        let parsed = reqwest::Url::parse(&config.base_url).map_err(|_| {
            KnowledgeEngineError::Validation(
                "Tencent Cloud base URL must be an absolute http(s) URL".to_string(),
            )
        })?;
        let host = parsed
            .host_str()
            .filter(|host| !host.is_empty())
            .ok_or_else(|| {
                KnowledgeEngineError::Validation(
                    "Tencent Cloud base URL must include a host".to_string(),
                )
            })?
            .to_string();
        let http = ProviderRuntime::for_base_url_with_private_targets(
            &config.base_url,
            config.allow_private_network,
        )
        .map_err(KnowledgeEngineError::from)?;
        Ok(Self { config, http, host })
    }

    fn has_credentials(&self) -> bool {
        !is_blank(Some(self.config.secret_id.as_str()))
            && !is_blank(Some(self.config.secret_key.as_str()))
    }

    pub async fn connector_health(
        &self,
        knowledge_base_id: &str,
    ) -> Result<(), KnowledgeEngineError> {
        let body = retrieval_body(knowledge_base_id, "health", 1);
        let _ = self
            .call(
                &ProviderExecutionContext::for_system_health(TENCENTCLOUD_IMPLEMENTATION_ID),
                ProviderOperation::Health,
                "RetrieveKnowledge",
                &body,
            )
            .await?;
        Ok(())
    }

    pub async fn retrieve(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        knowledge_base_id: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let body = retrieval_body(knowledge_base_id, query, top_k);
        let value = self
            .call(
                context,
                ProviderOperation::Search,
                "RetrieveKnowledge",
                &body,
            )
            .await?;
        let records = records_from_value(&value);
        let hits = records
            .into_iter()
            .enumerate()
            .filter_map(|(index, record)| map_record(space_id, knowledge_base_id, record, index))
            .collect();
        Ok(KnowledgeEngineSearchResult {
            implementation_id: TENCENTCLOUD_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn read_record(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        knowledge_base_id: &str,
        document_id: &str,
        title: &str,
        ordinal: usize,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let body = retrieval_body(knowledge_base_id, title, 50);
        let value = self
            .call(context, ProviderOperation::Read, "RetrieveKnowledge", &body)
            .await?;
        let records = records_from_value(&value);
        let Some(record) = records.get(ordinal) else {
            return Err(KnowledgeEngineError::NotFound(format!(
                "Tencent Cloud knowledge record {document_id} was not returned by the retrieval API"
            )));
        };
        let Some(content) = record.get("Content").and_then(Value::as_str) else {
            return Err(KnowledgeEngineError::NotFound(format!(
                "Tencent Cloud knowledge record {document_id} has no content"
            )));
        };
        let record_title = record
            .get("Title")
            .and_then(Value::as_str)
            .filter(|value| !is_blank(Some(*value)))
            .unwrap_or(title);
        Ok(KnowledgeEngineDocument {
            document_id: document_id.to_string(),
            title: record_title.to_string(),
            content: content.to_string(),
            source_uri: Some(format!(
                "tencentcloud://lkeap/space/{space_id}/knowledge-base/{knowledge_base_id}/document/{title}/chunk/{ordinal}"
            )),
        })
    }

    async fn call(
        &self,
        context: &ProviderExecutionContext,
        operation: ProviderOperation,
        action: &str,
        body: &Value,
    ) -> Result<Value, KnowledgeEngineError> {
        if !self.has_credentials() {
            return Err(KnowledgeEngineError::Unsupported(
                "Tencent Cloud adapter requires a SecretId and SecretKey".to_string(),
            ));
        }
        let body_bytes = serde_json::to_vec(body)
            .map_err(|error| KnowledgeEngineError::Internal(error.to_string()))?;
        let now = OffsetDateTime::now_utc();
        let timestamp = now.unix_timestamp().to_string();
        let date = now.date().to_string();
        let action_lower = action.to_ascii_lowercase();
        let region_lower = self.config.region.to_ascii_lowercase();
        let canonical_headers = format!(
            "content-type:{CANONICAL_CONTENT_TYPE}\nhost:{}\nx-tc-action:{action_lower}\nx-tc-region:{region_lower}\nx-tc-timestamp:{timestamp}\nx-tc-version:{TENCENTCLOUD_API_VERSION}\n",
            self.host
        );
        let body_hash = hex::encode(Sha256::digest(&body_bytes));
        let canonical_request =
            format!("POST\n/\n\n{canonical_headers}\n{SIGNED_HEADERS}\n{body_hash}");
        let credential_scope = format!("{date}/{TENCENTCLOUD_SERVICE}/tc3_request");
        let string_to_sign = format!(
            "TC3-HMAC-SHA256\n{timestamp}\n{credential_scope}\n{}",
            hex::encode(Sha256::digest(canonical_request.as_bytes()))
        );
        let secret_date = hmac_sha256(
            format!("TC3{}", self.config.secret_key.as_str()).as_bytes(),
            &date,
        )?;
        let secret_service = hmac_sha256(&secret_date, TENCENTCLOUD_SERVICE)?;
        let secret_signing = hmac_sha256(&secret_service, "tc3_request")?;
        let signature = hex::encode(hmac_sha256(&secret_signing, &string_to_sign)?);
        let authorization = format!(
            "TC3-HMAC-SHA256 Credential={}/{}/tc3_request, SignedHeaders={SIGNED_HEADERS}, Signature={signature}",
            self.config.secret_id.as_str(),
            date
        );

        let url = format!("{}/", self.config.base_url.trim_end_matches('/'));
        let request = ProviderHttpRequest::new(operation, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .json(body)
            .map_err(KnowledgeEngineError::from)?
            .header(
                CONTENT_TYPE,
                HeaderValue::from_static(CANONICAL_CONTENT_TYPE),
            )
            .header(
                HeaderName::from_static("x-tc-action"),
                HeaderValue::from_str(action).map_err(|_| {
                    KnowledgeEngineError::Validation(
                        "Tencent Cloud action header is invalid".to_string(),
                    )
                })?,
            )
            .header(
                HeaderName::from_static("x-tc-version"),
                HeaderValue::from_static(TENCENTCLOUD_API_VERSION),
            )
            .header(
                HeaderName::from_static("x-tc-timestamp"),
                HeaderValue::from_str(&timestamp).map_err(|_| {
                    KnowledgeEngineError::Internal("Tencent Cloud timestamp is invalid".to_string())
                })?,
            )
            .header(
                HeaderName::from_static("x-tc-region"),
                HeaderValue::from_str(&self.config.region).map_err(|_| {
                    KnowledgeEngineError::Validation("Tencent Cloud region is invalid".to_string())
                })?,
            )
            .sensitive_header("authorization", &authorization)
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        let value: Value = response.json().map_err(KnowledgeEngineError::from)?;
        if let Some(error) = value
            .get("Response")
            .and_then(|response| response.get("Error"))
        {
            let code = error
                .get("Code")
                .and_then(Value::as_str)
                .unwrap_or("UnknownError");
            tracing::warn!(
                implementation_id = TENCENTCLOUD_IMPLEMENTATION_ID,
                operation = %operation,
                provider_code = %code,
                "Tencent Cloud rejected the request"
            );
            return Err(engine_provider_error(
                operation,
                TENCENTCLOUD_IMPLEMENTATION_ID,
                tencent_error_category(code),
                "Tencent Cloud rejected the request",
            ));
        }
        Ok(value)
    }
}

fn retrieval_body(knowledge_base_id: &str, query: &str, top_k: u32) -> Value {
    serde_json::json!({
        "KnowledgeBaseId": knowledge_base_id,
        "Query": query,
        "RetrievalMethod": "HYBRID",
        "RetrievalSetting": {
            "TopK": top_k,
        },
    })
}

fn records_from_value(value: &Value) -> Vec<&Value> {
    value
        .get("Response")
        .and_then(|response| response.get("Records"))
        .and_then(Value::as_array)
        .map(|records| records.iter().collect())
        .unwrap_or_default()
}

fn map_record(
    space_id: u64,
    knowledge_base_id: &str,
    record: &Value,
    index: usize,
) -> Option<KnowledgeEngineSearchHit> {
    let title = record
        .get("Title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("document");
    let safe_title = title.replace('#', " ");
    let content = record.get("Content").and_then(Value::as_str).unwrap_or("");
    let score = record.get("Score").and_then(Value::as_f64).or_else(|| {
        record
            .get("Metadata")
            .and_then(|metadata| metadata.get("Score"))
            .and_then(Value::as_f64)
    });
    Some(KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{safe_title}#{index}"),
            title: title.to_string(),
            source_uri: Some(format!(
                "tencentcloud://lkeap/knowledge-base/{knowledge_base_id}/document/{safe_title}/chunk/{index}"
            )),
        },
        snippet: content.to_string(),
        score,
    })
}

fn tencent_error_category(code: &str) -> ProviderErrorCategory {
    if code.starts_with("AuthFailure") {
        ProviderErrorCategory::Authentication
    } else if code.starts_with("Unauthorized") {
        ProviderErrorCategory::PermissionDenied
    } else if code.contains("RequestLimit") || code.contains("LimitExceeded") {
        ProviderErrorCategory::RateLimited
    } else if code.contains("NotFound") {
        ProviderErrorCategory::NotFound
    } else if code.starts_with("InvalidParameter") {
        ProviderErrorCategory::Validation
    } else if code.starts_with("InternalError") {
        ProviderErrorCategory::Unavailable
    } else {
        ProviderErrorCategory::InvalidResponse
    }
}

fn hmac_sha256(key: &[u8], data: &str) -> Result<Vec<u8>, KnowledgeEngineError> {
    let mut mac = HmacSha256::new_from_slice(key)
        .map_err(|error| KnowledgeEngineError::Internal(error.to_string()))?;
    mac.update(data.as_bytes());
    Ok(mac.finalize().into_bytes().to_vec())
}
