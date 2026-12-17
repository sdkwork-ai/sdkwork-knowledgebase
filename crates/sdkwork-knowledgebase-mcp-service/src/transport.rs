use std::sync::Arc;

use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};

use crate::{KnowledgeMcpBackend, KnowledgeMcpService};

/// Transport policy for the public Streamable HTTP endpoint.
///
/// `allowed_hosts` is intentionally loopback-only by default. A public
/// deployment must name its API hosts explicitly through the environment so
/// DNS-rebinding requests cannot reach the MCP endpoint through a browser.
#[derive(Debug, Clone)]
pub struct KnowledgeMcpHttpConfig {
    pub allowed_hosts: Vec<String>,
    pub allowed_origins: Vec<String>,
    pub stateful_mode: bool,
    pub json_response: bool,
}

impl Default for KnowledgeMcpHttpConfig {
    fn default() -> Self {
        Self {
            allowed_hosts: vec![
                "localhost".to_string(),
                "127.0.0.1".to_string(),
                "::1".to_string(),
            ],
            allowed_origins: Vec::new(),
            stateful_mode: false,
            json_response: true,
        }
    }
}

impl KnowledgeMcpHttpConfig {
    pub fn to_rmcp(&self) -> StreamableHttpServerConfig {
        StreamableHttpServerConfig::default()
            .with_allowed_hosts(self.allowed_hosts.clone())
            .with_allowed_origins(self.allowed_origins.clone())
            .with_stateful_mode(self.stateful_mode)
            .with_json_response(self.json_response)
    }
}

fn split_csv(value: Option<String>) -> Vec<String> {
    value
        .into_iter()
        .flat_map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|entry| !entry.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn env_bool(name: &str, default: bool) -> bool {
    std::env::var(name)
        .ok()
        .map(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
        .unwrap_or(default)
}

/// Resolves MCP transport policy from runtime environment.
///
/// Hostnames are taken from `SDKWORK_KNOWLEDGEBASE_MCP_ALLOWED_HOSTS`. When it
/// is absent, the public API origin from `SDKWORK_OEM_API_BASE_URL` (if any) is
/// added to the loopback defaults. Origins remain empty unless explicitly
/// listed in `SDKWORK_KNOWLEDGEBASE_MCP_ALLOWED_ORIGINS`.
pub fn knowledge_mcp_http_config_from_env() -> KnowledgeMcpHttpConfig {
    let mut config = KnowledgeMcpHttpConfig::default();
    let explicit_hosts = split_csv(std::env::var("SDKWORK_KNOWLEDGEBASE_MCP_ALLOWED_HOSTS").ok());
    if explicit_hosts.is_empty() {
        if let Ok(base_url) = std::env::var("SDKWORK_OEM_API_BASE_URL") {
            if let Some(host) = url_host(&base_url) {
                config.allowed_hosts.push(host);
            }
        }
    } else {
        config.allowed_hosts = explicit_hosts;
    }
    config.allowed_origins =
        split_csv(std::env::var("SDKWORK_KNOWLEDGEBASE_MCP_ALLOWED_ORIGINS").ok());
    config.stateful_mode = env_bool("SDKWORK_KNOWLEDGEBASE_MCP_STATEFUL", false);
    config.json_response = env_bool("SDKWORK_KNOWLEDGEBASE_MCP_JSON_RESPONSE", true);
    config
}

fn url_host(value: &str) -> Option<String> {
    let rest = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))?;
    let authority = rest.split('/').next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or(authority);
    let host = host.split(':').next().unwrap_or(host).trim();
    (!host.is_empty()).then(|| host.to_string())
}

/// Builds the rmcp Streamable HTTP service for a single MCP endpoint.
pub fn knowledge_mcp_http_service(
    backend: Arc<dyn KnowledgeMcpBackend>,
    config: KnowledgeMcpHttpConfig,
) -> StreamableHttpService<KnowledgeMcpService, LocalSessionManager> {
    let service = KnowledgeMcpService::new(backend);
    StreamableHttpService::new(
        move || Ok(service.clone()),
        Arc::new(LocalSessionManager::default()),
        config.to_rmcp(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_extraction_keeps_the_public_authority() {
        assert_eq!(
            url_host("https://api.example.com/apps/knowledgebase").as_deref(),
            Some("api.example.com")
        );
        assert_eq!(
            url_host("http://127.0.0.1:8080").as_deref(),
            Some("127.0.0.1")
        );
        assert_eq!(url_host("api.example.com"), None);
    }

    #[test]
    fn default_config_requires_json_stateless_transport() {
        let config = KnowledgeMcpHttpConfig::default();
        assert!(!config.stateful_mode);
        assert!(config.json_response);
        assert!(config.allowed_origins.is_empty());
        assert!(config.allowed_hosts.contains(&"localhost".to_string()));
    }
}
