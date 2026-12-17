/// Route-level permission required for every MCP request.
pub const KNOWLEDGE_MCP_USE_PERMISSION: &str = "knowledge.mcp.use";

/// Server-resolved identity and authorization scope for one MCP request.
///
/// This value is constructed only by the HTTP authentication composition and
/// carried in request extensions. It is never accepted from MCP tool input or
/// from a client-supplied tenant/organization field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeMcpRequestContext {
    pub credential_id: String,
    pub tenant_id: u64,
    pub actor_id: Option<u64>,
    pub organization_id: Option<u64>,
    pub request_id: String,
    pub trace_id: Option<String>,
    pub idempotency_key: Option<String>,
    pub permission_scope: Vec<String>,
}

impl KnowledgeMcpRequestContext {
    pub fn can_use_mcp(&self) -> bool {
        has_permission(&self.permission_scope, KNOWLEDGE_MCP_USE_PERMISSION)
    }

    /// Returns whether this request may invoke a tool or read a resource.
    ///
    /// MCP access is additive to, never a replacement for, the operation's
    /// ordinary Knowledgebase permission.
    pub fn allows(&self, operation_permission: &str) -> bool {
        self.can_use_mcp() && has_permission(&self.permission_scope, operation_permission)
    }
}

/// Matches exact grants, the global wildcard, and segment wildcards such as
/// `knowledge.*`. A malformed wildcard never grants access.
pub fn has_permission(granted: &[String], required: &str) -> bool {
    granted.iter().any(|grant| {
        grant == "*"
            || grant == required
            || grant
                .strip_suffix('*')
                .is_some_and(|prefix| required.starts_with(prefix))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcard_permissions_match_only_their_prefix() {
        assert!(has_permission(&["*".to_string()], "knowledge.mcp.use"));
        assert!(has_permission(
            &["knowledge.*".to_string()],
            "knowledge.mcp.use"
        ));
        assert!(!has_permission(
            &["knowledge.*".to_string()],
            "knowledgebase.mcp.use"
        ));
        assert!(!has_permission(
            &["knowledge.mcp.read".to_string()],
            "knowledge.mcp.use"
        ));
    }

    #[test]
    fn mcp_use_is_required_in_addition_to_the_operation_scope() {
        let context = KnowledgeMcpRequestContext {
            credential_id: "key-1".to_string(),
            tenant_id: 1,
            actor_id: Some(2),
            organization_id: Some(3),
            request_id: "request-1".to_string(),
            trace_id: None,
            idempotency_key: None,
            permission_scope: vec!["knowledge.documents.read".to_string()],
        };
        assert!(!context.allows("knowledge.documents.read"));
        let mut granted = context;
        granted
            .permission_scope
            .push(KNOWLEDGE_MCP_USE_PERMISSION.to_string());
        assert!(granted.allows("knowledge.documents.read"));
        assert!(!granted.allows("knowledge.documents.write"));
    }
}
