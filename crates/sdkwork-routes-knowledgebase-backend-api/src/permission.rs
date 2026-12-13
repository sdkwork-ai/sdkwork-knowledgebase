use crate::ports::KnowledgeBackendRequestContext;

pub const KNOWLEDGE_PLATFORM_MANAGE_PERMISSION: &str = "knowledge.platform.manage";
pub const KNOWLEDGE_SPACES_READ_PERMISSION: &str = "knowledge.spaces.read";

pub fn can_access_knowledge_admin(context: &KnowledgeBackendRequestContext) -> bool {
    context
        .permission_scope
        .iter()
        .any(|scope| is_knowledge_platform_manage_scope(scope))
}

/// Read tier for the organization-scoped space listing surface
/// (`spaces.list` / `spaces.members.list`): either the fine-grained
/// `knowledge.spaces.read` permission held by enterprise administrators, or
/// the platform `knowledge.platform.manage` permission. Mutations stay on
/// the platform permission via [`can_access_knowledge_admin`]. The caller
/// organization carried by the verified credential scopes the rows returned,
/// so a fine-grained read grant never widens visibility beyond the caller's
/// own enterprise lane.
pub fn can_read_knowledge_spaces(context: &KnowledgeBackendRequestContext) -> bool {
    context.permission_scope.iter().any(|scope| {
        scope == KNOWLEDGE_SPACES_READ_PERMISSION || is_knowledge_platform_manage_scope(scope)
    })
}

fn is_knowledge_platform_manage_scope(scope: &str) -> bool {
    // Exact permission only: wildcard scopes would grant every backend administration
    // capability (including credential rotation/revocation and audit export) to any
    // principal holding a domain-level grant.
    scope == KNOWLEDGE_PLATFORM_MANAGE_PERMISSION
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context_with_scopes(scopes: &[&str]) -> KnowledgeBackendRequestContext {
        KnowledgeBackendRequestContext {
            tenant_id: 100_001,
            operator_id: Some(99),
            organization_id: None,
            permission_scope: scopes.iter().map(|scope| (*scope).to_string()).collect(),
            trace_id: "trace-permission-test".to_string(),
        }
    }

    #[test]
    fn allows_knowledge_platform_manage_permission() {
        let context = context_with_scopes(&[KNOWLEDGE_PLATFORM_MANAGE_PERMISSION]);
        assert!(can_access_knowledge_admin(&context));
    }

    #[test]
    fn rejects_retired_knowledge_admin_permission() {
        let context = context_with_scopes(&["knowledge.admin"]);
        assert!(!can_access_knowledge_admin(&context));
    }

    #[test]
    fn rejects_knowledge_wildcard_permission() {
        // Least-privilege: a wildcard domain grant must not unlock backend administration.
        let context = context_with_scopes(&["knowledge.*"]);
        assert!(!can_access_knowledge_admin(&context));
    }

    #[test]
    fn rejects_granular_domain_admin_scope() {
        let context = context_with_scopes(&["knowledge.spaces.admin"]);
        assert!(!can_access_knowledge_admin(&context));
    }

    #[test]
    fn rejects_missing_admin_permission() {
        let context = context_with_scopes(&["knowledge.spaces.read"]);
        assert!(!can_access_knowledge_admin(&context));
    }

    #[test]
    fn spaces_read_permission_grants_the_read_tier_only() {
        let context = context_with_scopes(&[KNOWLEDGE_SPACES_READ_PERMISSION]);
        assert!(can_read_knowledge_spaces(&context));
        assert!(!can_access_knowledge_admin(&context));
    }

    #[test]
    fn platform_manage_permission_also_grants_the_read_tier() {
        let context = context_with_scopes(&[KNOWLEDGE_PLATFORM_MANAGE_PERMISSION]);
        assert!(can_read_knowledge_spaces(&context));
    }

    #[test]
    fn read_tier_rejects_wildcards_and_unrelated_scopes() {
        for scopes in [
            vec!["knowledge.*"],
            vec!["knowledge.spaces.*"],
            vec!["*.read"],
            vec!["knowledge.spaces.write"],
            vec![],
        ] {
            assert!(
                !can_read_knowledge_spaces(&context_with_scopes(&scopes)),
                "read tier must reject {scopes:?}"
            );
        }
    }
}
