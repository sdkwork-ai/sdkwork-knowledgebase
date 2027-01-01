//! Tencent Cloud LKEAP HTTP client with TC3-HMAC-SHA256 request signing.

use reqwest::header::{HeaderName, HeaderValue};
use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    engine_provider_error, ProviderErrorCategory, ProviderExecutionContext, ProviderHttpRequest,
    ProviderOperation, ProviderRuntime,
};
use sdkwork_open_core::HttpMethod;
use sdkwork_open_tencentcloud::knowledge::{build_retrieve_request, retrieval_body};
use sdkwork_utils_rust::is_blank;
use serde_json::Value;

use crate::config::TencentcloudConnectorConfig;
use crate::TENCENTCLOUD_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct TencentcloudApiClient {
    config: TencentcloudConnectorConfig,
    http: ProviderRuntime,
}

impl TencentcloudApiClient {
    pub fn new(config: TencentcloudConnectorConfig) -> Result<Self, KnowledgeEngineError> {
        let parsed = reqwest::Url::parse(&config.base_url).map_err(|_| {
            KnowledgeEngineError::Validation(
                "Tencent Cloud base URL must be an absolute http(s) URL".to_string(),
            )
        })?;
        parsed
            .host_str()
            .filter(|host| !host.is_empty())
            .ok_or_else(|| {
                KnowledgeEngineError::Validation(
                    "Tencent Cloud base URL must include a host".to_string(),
                )
            })?;
        let http = ProviderRuntime::for_base_url_with_private_targets(
            &config.base_url,
            config.allow_private_network,
        )
        .map_err(KnowledgeEngineError::from)?;
        Ok(Self { config, http })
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
            .call(context, ProviderOperation::Search, &body)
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
            .call(context, ProviderOperation::Read, &body)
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
        body: &Value,
    ) -> Result<Value, KnowledgeEngineError> {
        if !self.has_credentials() {
            return Err(KnowledgeEngineError::Unsupported(
                "Tencent Cloud adapter requires a SecretId and SecretKey".to_string(),
            ));
        }
        let signed = build_retrieve_request(
            &self.config.base_url,
            &self.config.region,
            self.config.secret_id.as_str(),
            self.config.secret_key.as_str(),
            body.clone(),
        )
        .map_err(|error| KnowledgeEngineError::Internal(error.to_string()))?;
        let mut request = ProviderHttpRequest::new(
            operation,
            provider_method(signed.method),
            signed.url,
        )
        .map_err(KnowledgeEngineError::from)?
        .json(&signed.body)
        .map_err(KnowledgeEngineError::from)?;
        for (name, value) in signed.headers {
            if name.eq_ignore_ascii_case("authorization") {
                request = request
                    .sensitive_header("authorization", &value)
                    .map_err(KnowledgeEngineError::from)?;
            } else {
                let header_name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| {
                    KnowledgeEngineError::Validation(format!(
                        "Tencent Cloud header name is invalid: {name}"
                    ))
                })?;
                let header_value = HeaderValue::from_str(&value).map_err(|_| {
                    KnowledgeEngineError::Validation(format!(
                        "Tencent Cloud header value is invalid: {name}"
                    ))
                })?;
                request = request.header(header_name, header_value);
            }
        }
        let request = request.idempotent(true);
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

fn provider_method(method: HttpMethod) -> Method {
    match method {
        HttpMethod::Get => Method::GET,
        HttpMethod::Post => Method::POST,
        HttpMethod::Put => Method::PUT,
        HttpMethod::Delete => Method::DELETE,
        HttpMethod::Patch => Method::PATCH,
    }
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
