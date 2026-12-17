//! Model Context Protocol (MCP) server for SDKWork Knowledgebase.
//!
//! The protocol adapter is deliberately independent of HTTP authentication:
//! the host injects a verified [`KnowledgeMcpRequestContext`] into each
//! transport request, and every tool is authorized again against the
//! principal's permission scope before it reaches [`KnowledgeMcpBackend`].

mod context;
mod ports;
mod service;
mod transport;

pub use context::{has_permission, KnowledgeMcpRequestContext, KNOWLEDGE_MCP_USE_PERMISSION};
pub use ports::{KnowledgeMcpBackend, KnowledgeMcpBackendError};
pub use service::KnowledgeMcpService;
pub use transport::{
    knowledge_mcp_http_config_from_env, knowledge_mcp_http_service, KnowledgeMcpHttpConfig,
};
