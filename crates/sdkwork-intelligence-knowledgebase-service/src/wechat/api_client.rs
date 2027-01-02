//! WeChat official-account API calls used by the knowledge-base publishing pipeline.
//!
//! Protocol endpoints, access-token acquisition and caching, request encoding, and response
//! decoding live in `sdkwork-wechat-official-account` / `sdkwork-wechat-protocol`. This module
//! keeps only the knowledge-base-facing client shape, the bounded local HTTP transport, the
//! consumer retry policy, and the safe error mapping (no raw upstream detail is exposed).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use reqwest::Client;
use sdkwork_open_core::transport::{HttpMethod, HttpRequest, HttpResponse as OpenHttpResponse};
use sdkwork_open_core::Error as OpenError;
use sdkwork_wechat_official_account::article::Article;
use sdkwork_wechat_official_account::{OfficialAccountClient, OfficialAccountKind};
use sdkwork_wechat_protocol::config::DEFAULT_API_BASE_URL;
use sdkwork_wechat_protocol::token::{
    AccessToken, AccessTokenProvider, ClientCredentialTokenProvider, TokenConfig,
};
use sdkwork_wechat_protocol::{AppCredentials, WechatApp, WechatConfig, WechatTransport};
use thiserror::Error;
use url::Url;

use crate::bounded_http_body::{
    read_bounded_http_body, redacted_reqwest_error_detail, BoundedHttpBodyError,
};

const WECHAT_API_TIMEOUT_SECS: u64 = 30;
const MAX_WECHAT_JSON_RESPONSE_BYTES: usize = 512 * 1024;
/// Hard cap on per-appid client entries. A deployment normally has one account;
/// the cap only bounds a caller that rotates app ids (OOM defense).
const MAX_WECHAT_CACHE_ENTRIES: usize = 256;
/// Bounded retries for rate-limited or transient token requests. The WeChat token
/// endpoint is strictly rate-limited, so retries must stay small and back off.
const WECHAT_TOKEN_MAX_RETRIES: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WechatUserTag {
    pub id: i64,
    pub name: String,
    pub count: u64,
}

/// A permanent image material uploaded through `cgi-bin/material/add_material`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WechatUploadedMaterial {
    pub media_id: String,
    pub url: Option<String>,
}

/// One article inside a WeChat draft (`cgi-bin/draft/add`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WechatDraftArticle {
    pub title: String,
    pub author: String,
    pub digest: Option<String>,
    pub content: String,
    /// Free-text source link rendered under the published article; the current
    /// publish contract has no field for it and passes `None`.
    pub content_source_url: Option<String>,
    /// Cover thumbnail as a media id already uploaded for the same app id. WeChat
    /// media ids are app-scoped, so callers must not reuse one across accounts.
    pub thumb_media_id: Option<String>,
}

/// Bounded HTTP transport handed to the open-libs WeChat protocol client.
struct BoundedWechatTransport {
    client: Client,
    max_response_bytes: usize,
}

#[async_trait]
impl WechatTransport for BoundedWechatTransport {
    async fn send(&self, request: HttpRequest) -> sdkwork_open_core::Result<OpenHttpResponse> {
        let method = match request.method {
            HttpMethod::Get => reqwest::Method::GET,
            HttpMethod::Post => reqwest::Method::POST,
            HttpMethod::Put => reqwest::Method::PUT,
            HttpMethod::Delete => reqwest::Method::DELETE,
            HttpMethod::Patch => reqwest::Method::PATCH,
        };
        let mut builder = self.client.request(method, &request.url);
        for (name, value) in &request.headers {
            builder = builder.header(name.as_str(), value.as_str());
        }
        if let Some(body) = request.body {
            builder = builder.body(body);
        }
        let response = builder
            .send()
            .await
            .map_err(|error| OpenError::Transport(redacted_reqwest_error_detail(&error)))?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| {
                (
                    name.as_str().to_string(),
                    value.to_str().unwrap_or_default().to_string(),
                )
            })
            .collect();
        let body = read_bounded_http_body(response, self.max_response_bytes)
            .await
            .map_err(|error| match error {
                BoundedHttpBodyError::TooLarge { max_bytes } => {
                    OpenError::InvalidResponse(format!("wechat response exceeds {max_bytes} bytes"))
                }
                BoundedHttpBodyError::Read { detail } => OpenError::Transport(detail),
            })?;
        Ok(OpenHttpResponse {
            status,
            headers,
            body,
        })
    }
}

struct CachedWechatApp {
    app_secret: String,
    app: WechatApp,
}

/// Rate-limit/transient retry policy around the shared token provider.
struct RetryingTokenProvider<P: AccessTokenProvider> {
    inner: Arc<P>,
}

#[async_trait]
impl<P: AccessTokenProvider + 'static> AccessTokenProvider for RetryingTokenProvider<P> {
    async fn access_token(&self) -> sdkwork_open_core::Result<AccessToken> {
        let mut attempt = 0;
        loop {
            match self.inner.access_token().await {
                Ok(token) => return Ok(token),
                Err(error) if attempt < WECHAT_TOKEN_MAX_RETRIES && error.is_retryable() => {
                    tokio::time::sleep(backoff_for_attempt(attempt)).await;
                    attempt += 1;
                }
                Err(error) => return Err(error),
            }
        }
    }

    async fn force_refresh(&self) -> sdkwork_open_core::Result<AccessToken> {
        let mut attempt = 0;
        loop {
            match self.inner.force_refresh().await {
                Ok(token) => return Ok(token),
                Err(error) if attempt < WECHAT_TOKEN_MAX_RETRIES && error.is_retryable() => {
                    tokio::time::sleep(backoff_for_attempt(attempt)).await;
                    attempt += 1;
                }
                Err(error) => return Err(error),
            }
        }
    }

    async fn invalidate(&self, token: &str) {
        self.inner.invalidate(token).await;
    }
}

pub struct WechatApiClient {
    transport: Result<Arc<dyn WechatTransport>, String>,
    api_base: String,
    apps: Mutex<HashMap<String, CachedWechatApp>>,
}

impl Default for WechatApiClient {
    fn default() -> Self {
        let transport = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(WECHAT_API_TIMEOUT_SECS))
            .build()
            .map_err(|error| redacted_reqwest_error_detail(&error))
            .map(|client| {
                let transport: Arc<dyn WechatTransport> = Arc::new(BoundedWechatTransport {
                    client,
                    max_response_bytes: MAX_WECHAT_JSON_RESPONSE_BYTES,
                });
                transport
            });
        Self {
            transport,
            api_base: DEFAULT_API_BASE_URL.to_string(),
            apps: Mutex::new(HashMap::new()),
        }
    }
}

impl WechatApiClient {
    pub fn new() -> Self {
        Self::default()
    }

    /// Routes WeChat API calls at `api_base` instead of the allowlisted production host.
    /// Only embedded harnesses and integration tests should inject a base; application
    /// wiring must use [`WechatApiClient::new`].
    pub fn with_api_base_override(api_base: Url) -> Self {
        Self {
            api_base: api_base.to_string(),
            ..Self::default()
        }
    }

    fn transport(&self) -> Result<&Arc<dyn WechatTransport>, WechatApiClientError> {
        self.transport
            .as_ref()
            .map_err(|detail| WechatApiClientError::Configuration(detail.clone()))
    }

    fn wechat_config(&self) -> WechatConfig {
        WechatConfig::default()
            .with_base_url(self.api_base.clone())
            .with_timeout(Duration::from_secs(WECHAT_API_TIMEOUT_SECS))
    }

    /// Returns the cached application client for `app_id`, rebuilding it when the
    /// stored secret changes so a rotated credential never reuses an old token cache.
    fn app(&self, app_id: &str, app_secret: &str) -> Result<WechatApp, WechatApiClientError> {
        {
            let apps = self
                .apps
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(cached) = apps.get(app_id) {
                if cached.app_secret == app_secret {
                    return Ok(cached.app.clone());
                }
            }
        }
        let transport = self.transport()?.clone();
        let config = self.wechat_config();
        // Preserve the long-standing 7,000 s cache horizon (7,200 s declared lifetime).
        let token_config = TokenConfig::classic().with_refresh_lead(Duration::from_secs(200));
        let inner = Arc::new(ClientCredentialTokenProvider::new(
            app_id,
            app_secret,
            transport.clone(),
            config.base_url.clone(),
            token_config,
        ));
        let provider: Arc<dyn AccessTokenProvider> = Arc::new(RetryingTokenProvider { inner });
        let app = WechatApp::from_parts(
            AppCredentials::direct(app_id, app_secret),
            provider,
            transport,
            config,
        );
        let mut apps = self
            .apps
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !apps.contains_key(app_id) && apps.len() >= MAX_WECHAT_CACHE_ENTRIES {
            if let Some(oldest) = apps.keys().next().cloned() {
                apps.remove(&oldest);
            }
        }
        apps.insert(
            app_id.to_string(),
            CachedWechatApp {
                app_secret: app_secret.to_string(),
                app: app.clone(),
            },
        );
        Ok(app)
    }

    /// Returns a cached, still-valid access token when present, otherwise fetches a fresh one
    /// through the open-libs token provider with bounded retries.
    pub async fn fetch_access_token(
        &self,
        app_id: &str,
        app_secret: &str,
    ) -> Result<String, WechatApiClientError> {
        let app = self.app(app_id, app_secret)?;
        let provider = app.api().token_provider().ok_or_else(|| {
            WechatApiClientError::Configuration(
                "wechat access token provider is not configured".to_string(),
            )
        })?;
        provider
            .access_token()
            .await
            .map(|token| token.value)
            .map_err(map_token_error)
    }

    pub async fn list_user_tags(
        &self,
        access_token: &str,
    ) -> Result<Vec<WechatUserTag>, WechatApiClientError> {
        let transport = self.transport()?.clone();
        let app = WechatApp::with_static_token(
            AppCredentials::direct("", ""),
            access_token,
            transport,
            self.wechat_config(),
        );
        let tags = OfficialAccountClient::new(app, OfficialAccountKind::Service)
            .user()
            .get_tags()
            .await
            .map_err(|error| map_operation_error("tag list", error))?;
        Ok(tags
            .into_iter()
            .filter(|tag| !tag.name.is_empty())
            .map(|tag| WechatUserTag {
                id: tag.id,
                name: tag.name,
                count: u64::try_from(tag.count.unwrap_or(0)).unwrap_or(0),
            })
            .collect())
    }

    /// Uploads one image as a permanent material (`cgi-bin/material/add_material`,
    /// `type=image`) and returns its `media_id`/`url`. A 40001-class token rejection
    /// triggers exactly one refresh-and-retry cycle inside the shared WeChat client.
    pub async fn upload_permanent_image(
        &self,
        app_id: &str,
        app_secret: &str,
        file_name: &str,
        content_type: &str,
        image: &[u8],
    ) -> Result<WechatUploadedMaterial, WechatApiClientError> {
        let app = self.app(app_id, app_secret)?;
        let response = OfficialAccountClient::new(app, OfficialAccountKind::Service)
            .material()
            .add_material("image", file_name, content_type, image.to_vec(), None, None)
            .await
            .map_err(|error| map_operation_error("material upload", error))?;
        if response.media_id.is_empty() {
            return Err(WechatApiClientError::Api(
                "wechat material upload response is missing media_id".to_string(),
            ));
        }
        Ok(WechatUploadedMaterial {
            media_id: response.media_id,
            url: response.url,
        })
    }

    /// Creates a draft from the given articles (`cgi-bin/draft/add`) and returns the
    /// draft `media_id` that `freepublish/submit` consumes.
    pub async fn add_draft(
        &self,
        app_id: &str,
        app_secret: &str,
        articles: Vec<WechatDraftArticle>,
    ) -> Result<String, WechatApiClientError> {
        let app = self.app(app_id, app_secret)?;
        let articles = articles.iter().map(open_article).collect::<Vec<_>>();
        let response = OfficialAccountClient::new(app, OfficialAccountKind::Service)
            .draft()
            .add(&articles)
            .await
            .map_err(|error| map_operation_error("draft add", error))?;
        if response.media_id.is_empty() {
            return Err(WechatApiClientError::Api(
                "wechat draft add response is missing media_id".to_string(),
            ));
        }
        Ok(response.media_id)
    }

    /// Submits a draft for publication (`cgi-bin/freepublish/submit`) and returns the
    /// upstream `publish_id`. Publication itself is asynchronous on WeChat's side.
    pub async fn submit_freepublish(
        &self,
        app_id: &str,
        app_secret: &str,
        draft_media_id: &str,
    ) -> Result<String, WechatApiClientError> {
        let app = self.app(app_id, app_secret)?;
        let response = OfficialAccountClient::new(app, OfficialAccountKind::Service)
            .publish()
            .submit(draft_media_id)
            .await
            .map_err(|error| map_operation_error("freepublish submit", error))?;
        if response.publish_id.is_empty() {
            return Err(WechatApiClientError::Api(
                "wechat freepublish submit response is missing publish_id".to_string(),
            ));
        }
        Ok(response.publish_id)
    }
}

fn open_article(article: &WechatDraftArticle) -> Article {
    Article {
        title: article.title.clone(),
        author: Some(article.author.clone()),
        digest: article.digest.clone(),
        content: article.content.clone(),
        content_source_url: article.content_source_url.clone(),
        thumb_media_id: article.thumb_media_id.clone(),
        need_open_comment: Some(0),
        only_fans_can_comment: Some(0),
        ..Article::default()
    }
}

#[derive(Debug, Error)]
pub enum WechatApiClientError {
    #[error("invalid wechat api request: {0}")]
    InvalidRequest(String),
    #[error("wechat api client configuration failed: {0}")]
    Configuration(String),
    /// Upstream rejected the presented access token (40001-class errcode). Callers that
    /// hold app credentials refresh the token and may retry the operation exactly once.
    #[error("wechat access token was rejected by upstream")]
    AccessTokenRejected,
    #[error("wechat api call failed: {0}")]
    Api(String),
    #[error("wechat api transport failed: {0}")]
    Http(String),
}

/// Maps token-endpoint failures. Upstream detail is logged, never carried into the error.
fn map_token_error(error: OpenError) -> WechatApiClientError {
    if error.is_token_invalid() {
        return WechatApiClientError::AccessTokenRejected;
    }
    match error {
        OpenError::Api { errcode, errmsg } => {
            tracing::warn!(
                errcode,
                upstream_detail = errmsg.as_str(),
                "wechat token request rejected by upstream"
            );
            WechatApiClientError::Api(format!(
                "wechat token request failed with upstream code {errcode}"
            ))
        }
        OpenError::Transport(_) => {
            WechatApiClientError::Http("wechat api transport failed".to_string())
        }
        OpenError::Config(detail) => WechatApiClientError::Configuration(detail),
        _ => WechatApiClientError::Api("wechat token request failed".to_string()),
    }
}

/// Maps an API-call failure. The raw upstream message is diagnostic only: it is logged,
/// never carried into the error surface.
fn map_operation_error(operation: &'static str, error: OpenError) -> WechatApiClientError {
    if error.is_token_invalid() {
        if let OpenError::Api { errcode, errmsg } = &error {
            tracing::warn!(
                errcode = *errcode,
                upstream_detail = errmsg.as_str(),
                "wechat {operation} rejected by upstream"
            );
        }
        return WechatApiClientError::AccessTokenRejected;
    }
    match error {
        OpenError::Api { errcode, errmsg } => {
            tracing::warn!(
                errcode,
                upstream_detail = errmsg.as_str(),
                "wechat {operation} rejected by upstream"
            );
            WechatApiClientError::Api(format!(
                "wechat {operation} failed with upstream code {errcode}"
            ))
        }
        OpenError::Transport(_) => {
            WechatApiClientError::Http("wechat api transport failed".to_string())
        }
        OpenError::InvalidResponse(_) | OpenError::Serialization(_) | OpenError::Base64(_) => {
            WechatApiClientError::Api(format!("wechat {operation} response could not be decoded"))
        }
        OpenError::HttpStatus { status, .. } => {
            WechatApiClientError::Http(format!("wechat api returned HTTP {status}"))
        }
        OpenError::Token(_) => WechatApiClientError::Api("wechat token request failed".to_string()),
        _ => WechatApiClientError::Api(format!("wechat {operation} failed")),
    }
}

fn backoff_for_attempt(attempt: u32) -> Duration {
    // 500 ms doubling to 1 s, plus a small deterministic jitter fraction.
    let base_ms = 500u64 * 2u64.pow(attempt);
    Duration::from_millis(base_ms + (attempt as u64 * 137))
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, Request, ResponseTemplate};

    struct ScriptedTokenProvider {
        calls: AtomicUsize,
        failures: usize,
    }

    #[async_trait]
    impl AccessTokenProvider for ScriptedTokenProvider {
        async fn access_token(&self) -> sdkwork_open_core::Result<AccessToken> {
            let call = self.calls.fetch_add(1, Ordering::SeqCst);
            if call < self.failures {
                Err(OpenError::api(45009, "api freq out of limit"))
            } else {
                Ok(AccessToken::static_token("token-1"))
            }
        }
    }

    #[tokio::test]
    async fn token_provider_retries_rate_limited_errors() {
        let inner = Arc::new(ScriptedTokenProvider {
            calls: AtomicUsize::new(0),
            failures: 2,
        });
        let provider = RetryingTokenProvider {
            inner: Arc::clone(&inner),
        };
        let token = provider.access_token().await.expect("token after retries");
        assert_eq!(token.value, "token-1");
        assert_eq!(inner.calls.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn transport_errors_are_rendered_without_request_urls_or_credentials() {
        let error = map_operation_error(
            "draft add",
            OpenError::Transport("http://[::1?access_token=super-secret".to_string()),
        );
        let rendered = error.to_string();
        assert!(!rendered.contains("super-secret"));
        assert!(!rendered.contains("access_token"));
        assert!(!rendered.contains("http://"));
    }

    #[test]
    fn backoff_is_bounded_and_increases() {
        let first = backoff_for_attempt(0);
        let second = backoff_for_attempt(1);
        assert_eq!(first, Duration::from_millis(500));
        assert_eq!(second, Duration::from_millis(1_137));
        assert!(second > first);
        assert!(second <= Duration::from_secs(2));
    }

    #[test]
    fn app_cache_stays_bounded_under_app_id_churn() {
        let client = WechatApiClient::new();
        for index in 0..(MAX_WECHAT_CACHE_ENTRIES + 32) {
            client
                .app(&format!("app-{index}"), "secret")
                .expect("cached app");
        }
        let apps = client.apps.lock().expect("apps lock");
        assert!(
            apps.len() <= MAX_WECHAT_CACHE_ENTRIES,
            "app cache grew to {} entries",
            apps.len()
        );
    }

    fn mock_client(server_uri: &str) -> WechatApiClient {
        WechatApiClient::with_api_base_override(server_uri.parse().expect("mock api base url"))
    }

    fn draft_article() -> WechatDraftArticle {
        WechatDraftArticle {
            title: "Title".to_string(),
            author: "Author".to_string(),
            digest: Some("Digest".to_string()),
            content: "<p>Body</p>".to_string(),
            content_source_url: None,
            thumb_media_id: Some("THUMB_1".to_string()),
        }
    }

    async fn mount_token_endpoint(server: &MockServer, expected_calls: u64) {
        Mock::given(method("GET"))
            .and(path("/cgi-bin/token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "access_token": "token-1",
                "expires_in": 7200
            })))
            .expect(expected_calls)
            .mount(server)
            .await;
    }

    /// Captures `path?query` plus the raw request body of every matched request so the
    /// assertions can inspect the exact wire format the client produced.
    type CapturedRequests = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

    fn capture_requests() -> CapturedRequests {
        Arc::new(Mutex::new(Vec::new()))
    }

    fn captured(captures: &CapturedRequests) -> Vec<(String, String)> {
        captures
            .lock()
            .expect("capture lock")
            .iter()
            .map(|(path_and_query, body)| {
                (
                    path_and_query.clone(),
                    String::from_utf8_lossy(body).to_string(),
                )
            })
            .collect()
    }

    fn capture_multipart(
        responder_target: CapturedRequests,
    ) -> impl Fn(&Request) -> ResponseTemplate {
        move |request: &Request| {
            if let Ok(mut captures) = responder_target.lock() {
                captures.push((
                    format!(
                        "{}?{}",
                        request.url.path(),
                        request.url.query().unwrap_or_default()
                    ),
                    request.body.clone(),
                ));
            }
            ResponseTemplate::new(200).set_body_json(json!({
                "media_id": "MEDIA_ID_1",
                "url": "https://mmbiz.example.com/cover.png"
            }))
        }
    }

    #[tokio::test]
    async fn upload_permanent_image_posts_multipart_media_field_and_parses_media_id() {
        let server = MockServer::start().await;
        mount_token_endpoint(&server, 1).await;
        let captures = capture_requests();
        Mock::given(method("POST"))
            .and(path("/cgi-bin/material/add_material"))
            .respond_with(capture_multipart(Arc::clone(&captures)))
            .expect(1)
            .mount(&server)
            .await;
        let client = mock_client(&server.uri());

        let material = client
            .upload_permanent_image(
                "wx-app",
                "app-secret",
                "cover.png",
                "image/png",
                b"png-bytes",
            )
            .await
            .expect("permanent material upload");

        assert_eq!(material.media_id, "MEDIA_ID_1");
        assert_eq!(
            material.url.as_deref(),
            Some("https://mmbiz.example.com/cover.png")
        );
        let requests = captured(&captures);
        assert_eq!(requests.len(), 1);
        let (path_and_query, body) = &requests[0];
        assert_eq!(
            path_and_query.as_str(),
            "/cgi-bin/material/add_material?type=image&access_token=token-1"
        );
        assert!(body.contains("name=\"media\""), "multipart body: {body}");
        assert!(body.contains("filename=\"cover.png\""));
        assert!(body.contains("image/png"));
        assert!(body.contains("png-bytes"));
    }

    #[tokio::test]
    async fn add_draft_posts_wechat_article_payload_and_parses_draft_media_id() {
        let server = MockServer::start().await;
        mount_token_endpoint(&server, 1).await;
        let captures = capture_requests();
        let responder_target = Arc::clone(&captures);
        Mock::given(method("POST"))
            .and(path("/cgi-bin/draft/add"))
            .respond_with(move |request: &Request| {
                if let Ok(mut captures) = responder_target.lock() {
                    captures.push((
                        format!(
                            "{}?{}",
                            request.url.path(),
                            request.url.query().unwrap_or_default()
                        ),
                        request.body.clone(),
                    ));
                }
                ResponseTemplate::new(200).set_body_json(json!({ "media_id": "DRAFT_ID_1" }))
            })
            .expect(1)
            .mount(&server)
            .await;
        let client = mock_client(&server.uri());

        let draft_media_id = client
            .add_draft("wx-app", "app-secret", vec![draft_article()])
            .await
            .expect("draft add");

        assert_eq!(draft_media_id, "DRAFT_ID_1");
        let requests = captured(&captures);
        assert_eq!(requests.len(), 1);
        let (path_and_query, body) = &requests[0];
        assert_eq!(
            path_and_query.as_str(),
            "/cgi-bin/draft/add?access_token=token-1"
        );
        let payload: serde_json::Value =
            serde_json::from_str(body).expect("draft add request body json");
        assert_eq!(payload["articles"].as_array().map(Vec::len), Some(1));
        assert_eq!(payload["articles"][0]["title"], "Title");
        assert_eq!(payload["articles"][0]["author"], "Author");
        assert_eq!(payload["articles"][0]["digest"], "Digest");
        assert_eq!(payload["articles"][0]["content"], "<p>Body</p>");
        assert_eq!(payload["articles"][0]["thumb_media_id"], "THUMB_1");
        assert_eq!(payload["articles"][0]["need_open_comment"], 0);
        assert_eq!(payload["articles"][0]["only_fans_can_comment"], 0);
        assert!(payload["articles"][0]["content_source_url"].is_null());
    }

    #[tokio::test]
    async fn submit_freepublish_parses_publish_id() {
        let server = MockServer::start().await;
        mount_token_endpoint(&server, 1).await;
        Mock::given(method("POST"))
            .and(path("/cgi-bin/freepublish/submit"))
            .respond_with(|request: &Request| {
                let payload: serde_json::Value =
                    serde_json::from_slice(&request.body).unwrap_or(serde_json::Value::Null);
                assert_eq!(payload["media_id"], "DRAFT_ID_1");
                ResponseTemplate::new(200).set_body_json(json!({
                    "errcode": 0,
                    "errmsg": "ok",
                    "publish_id": "PUBLISH_ID_1"
                }))
            })
            .expect(1)
            .mount(&server)
            .await;
        let client = mock_client(&server.uri());

        let publish_id = client
            .submit_freepublish("wx-app", "app-secret", "DRAFT_ID_1")
            .await
            .expect("freepublish submit");

        assert_eq!(publish_id, "PUBLISH_ID_1");
    }

    #[tokio::test]
    async fn submit_freepublish_accepts_a_numeric_publish_id() {
        let server = MockServer::start().await;
        mount_token_endpoint(&server, 1).await;
        Mock::given(method("POST"))
            .and(path("/cgi-bin/freepublish/submit"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "errcode": 0,
                "errmsg": "ok",
                "publish_id": 100000001,
                "msg_data_id": 206227730
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = mock_client(&server.uri());

        let publish_id = client
            .submit_freepublish("wx-app", "app-secret", "DRAFT_ID_1")
            .await
            .expect("numeric publish_id must decode instead of failing after submission");

        assert_eq!(publish_id, "100000001");
    }

    #[tokio::test]
    async fn upstream_errcode_maps_to_safe_typed_error_without_upstream_text() {
        let server = MockServer::start().await;
        mount_token_endpoint(&server, 1).await;
        Mock::given(method("POST"))
            .and(path("/cgi-bin/draft/add"))
            .respond_with(|_request: &Request| {
                ResponseTemplate::new(200).set_body_json(json!({
                    "errcode": 53401,
                    "errmsg": "secret upstream detail text"
                }))
            })
            .mount(&server)
            .await;
        let client = mock_client(&server.uri());

        let error = client
            .add_draft("wx-app", "app-secret", vec![draft_article()])
            .await
            .expect_err("draft add must fail on upstream errcode");

        match error {
            WechatApiClientError::Api(detail) => {
                assert!(detail.contains("53401"), "detail: {detail}");
                assert!(
                    !detail.contains("secret upstream detail"),
                    "raw upstream text leaked: {detail}"
                );
            }
            other => panic!("expected Api error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn token_rejection_triggers_single_refresh_and_retry() {
        let server = MockServer::start().await;
        let token_calls = Arc::new(AtomicUsize::new(0));
        let token_counter = Arc::clone(&token_calls);
        Mock::given(method("GET"))
            .and(path("/cgi-bin/token"))
            .respond_with(move |_request: &Request| {
                let call = token_counter.fetch_add(1, Ordering::SeqCst);
                let token = if call == 0 { "token-a" } else { "token-b" };
                ResponseTemplate::new(200).set_body_json(json!({
                    "access_token": token,
                    "expires_in": 7200
                }))
            })
            .expect(2)
            .mount(&server)
            .await;
        let draft_calls = Arc::new(AtomicUsize::new(0));
        let draft_counter = Arc::clone(&draft_calls);
        Mock::given(method("POST"))
            .and(path("/cgi-bin/draft/add"))
            .respond_with(move |request: &Request| {
                let call = draft_counter.fetch_add(1, Ordering::SeqCst);
                let presented = request
                    .url
                    .query_pairs()
                    .find(|(key, _)| key == "access_token")
                    .map(|(_, value)| value.to_string())
                    .unwrap_or_default();
                if call == 0 {
                    assert_eq!(
                        presented, "token-a",
                        "first draft call uses the cached token"
                    );
                    ResponseTemplate::new(200).set_body_json(json!({
                        "errcode": 40001,
                        "errmsg": "invalid credential"
                    }))
                } else {
                    assert_eq!(
                        presented, "token-b",
                        "retry must present the refreshed token"
                    );
                    ResponseTemplate::new(200).set_body_json(json!({
                        "media_id": "DRAFT_AFTER_REFRESH"
                    }))
                }
            })
            .expect(2)
            .mount(&server)
            .await;
        let client = mock_client(&server.uri());

        let draft_media_id = client
            .add_draft("wx-app", "app-secret", vec![draft_article()])
            .await
            .expect("draft add succeeds after one refresh-and-retry");

        assert_eq!(draft_media_id, "DRAFT_AFTER_REFRESH");
        assert_eq!(token_calls.load(Ordering::SeqCst), 2);
        assert_eq!(draft_calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn repeated_token_rejection_fails_after_the_single_retry() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/cgi-bin/token"))
            .respond_with(|_request: &Request| {
                ResponseTemplate::new(200).set_body_json(json!({
                    "access_token": "fresh-token",
                    "expires_in": 7200
                }))
            })
            .mount(&server)
            .await;
        let draft_calls = Arc::new(AtomicUsize::new(0));
        let draft_counter = Arc::clone(&draft_calls);
        Mock::given(method("POST"))
            .and(path("/cgi-bin/draft/add"))
            .respond_with(move |_request: &Request| {
                draft_counter.fetch_add(1, Ordering::SeqCst);
                ResponseTemplate::new(200).set_body_json(json!({
                    "errcode": 40001,
                    "errmsg": "invalid credential"
                }))
            })
            .mount(&server)
            .await;
        let client = mock_client(&server.uri());

        let error = client
            .add_draft("wx-app", "app-secret", vec![draft_article()])
            .await
            .expect_err("a second rejection must fail, not loop");

        assert!(matches!(error, WechatApiClientError::AccessTokenRejected));
        assert_eq!(draft_calls.load(Ordering::SeqCst), 2);
    }
}
