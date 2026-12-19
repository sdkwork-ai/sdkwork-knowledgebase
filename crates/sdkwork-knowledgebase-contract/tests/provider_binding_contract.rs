use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineCapability, KnowledgeEngineDescriptor,
};
use sdkwork_knowledgebase_contract::provider_binding::{
    KnowledgeEngineDataScope, KnowledgeEngineExecutionContext, KnowledgeEngineProviderBinding,
    KnowledgeEngineProviderBindingState, KnowledgeEngineProviderCatalog,
    KnowledgeEngineProviderCredentialReference, KnowledgeEngineProviderCredentialRotationState,
    KnowledgeEngineProviderDefault, KnowledgeEngineProviderMigrationOperation,
    KnowledgeEngineProviderMigrationState, KnowledgeSpaceProviderSelection,
    UpdateKnowledgeEngineProviderDefaultRequest, UpdateKnowledgeSpaceProviderRequest,
};
use sdkwork_knowledgebase_contract::rag::KnowledgeAgentKnowledgeMode;

#[test]
fn provider_lifecycle_states_use_stable_snake_case_wire_values() {
    assert_eq!(
        serde_json::to_string(&KnowledgeEngineProviderBindingState::Active).expect("binding state"),
        "\"active\""
    );
    assert_eq!(
        serde_json::to_string(&KnowledgeEngineProviderMigrationState::RollingBack)
            .expect("migration state"),
        "\"rolling_back\""
    );
}

#[test]
fn provider_credential_read_model_cannot_serialize_secret_locator() {
    let credential = KnowledgeEngineProviderCredentialReference {
        id: 1,
        uuid: "credential-1".to_string(),
        tenant_id: 100_001,
        organization_id: 7,
        implementation_id: "engine.knowledge.external.dify".to_string(),
        display_name: "Dify credential".to_string(),
        rotation_state: KnowledgeEngineProviderCredentialRotationState::Current,
        last_rotated_at: None,
        created_by: "tenant-admin".to_string(),
        updated_by: "tenant-admin".to_string(),
        created_at: "2026-07-20T00:00:00Z".to_string(),
        updated_at: "2026-07-20T00:00:00Z".to_string(),
        version: 0,
    };

    let json = serde_json::to_string(&credential).expect("credential JSON");
    let value: serde_json::Value = serde_json::from_str(&json).expect("credential value");
    assert_eq!(value["id"], "1");
    assert_eq!(value["tenantId"], "100001");
    assert_eq!(value["organizationId"], "7");
    assert_eq!(value["version"], "0");
    assert!(!json.contains("referenceLocator"));
    assert!(!json.contains("secret://"));
}

#[test]
fn execution_context_round_trips_all_security_scope_dimensions() {
    let context = KnowledgeEngineExecutionContext {
        tenant_id: 100_001,
        organization_id: 7,
        actor_id: "actor-42".to_string(),
        permission_scope: vec!["knowledge.platform.manage".to_string()],
        data_scope: KnowledgeEngineDataScope {
            allowed_space_ids: vec![42],
            allowed_source_ids: vec![8],
            allowed_document_ids: vec!["doc-9".to_string()],
        },
        space_id: 42,
        binding_id: Some(3),
        trace_id: "trace-provider-contract".to_string(),
        deadline_unix_ms: 1_800_000_000_000,
    };

    let json = serde_json::to_string(&context).expect("execution context JSON");
    let decoded: KnowledgeEngineExecutionContext =
        serde_json::from_str(&json).expect("execution context decode");
    assert_eq!(decoded, context);
}

#[test]
fn provider_migration_read_model_uses_string_int64_and_hides_worker_state() {
    let operation = KnowledgeEngineProviderMigrationOperation {
        id: 91,
        uuid: "f4d884f2-8d4b-43e0-a6f8-c02113c90c89".to_string(),
        tenant_id: 100_001,
        organization_id: 7,
        space_id: 42,
        source_binding_id: 81,
        target_binding_id: 82,
        operation_state: KnowledgeEngineProviderMigrationState::Observing,
        requested_by: "tenant-admin".to_string(),
        attempt_count: 4,
        cutover_at: Some("2026-07-20T00:00:00Z".to_string()),
        observation_until: Some("2026-07-20T00:01:00Z".to_string()),
        completed_at: None,
        last_error_category: None,
        created_at: "2026-07-19T23:59:00Z".to_string(),
        updated_at: "2026-07-20T00:00:00Z".to_string(),
        version: 8,
    };

    let value = serde_json::to_value(operation).expect("migration operation JSON");
    for (field, expected) in [
        ("id", "91"),
        ("tenantId", "100001"),
        ("organizationId", "7"),
        ("spaceId", "42"),
        ("sourceBindingId", "81"),
        ("targetBindingId", "82"),
        ("version", "8"),
    ] {
        assert_eq!(value[field], expected);
    }
    for internal_field in ["checkpoint", "claimOwner", "claimToken", "leaseExpiresAt"] {
        assert!(value.get(internal_field).is_none());
    }
}

#[test]
fn space_provider_switch_request_and_selection_use_string_ids_and_stable_modes() {
    let request: UpdateKnowledgeSpaceProviderRequest = serde_json::from_value(serde_json::json!({
        "implementationId": "engine.knowledge.external.ragflow",
        "bindingId": "7",
        "expectedBindingVersion": "3"
    }))
    .expect("space provider switch request");
    assert_eq!(request.binding_id, Some(7));
    assert_eq!(request.expected_binding_version, Some(3));

    let selection = KnowledgeSpaceProviderSelection {
        space_id: 42,
        knowledge_mode: KnowledgeAgentKnowledgeMode::External,
        implementation_id: "engine.knowledge.external.ragflow".to_string(),
        display_name: "RAGFlow".to_string(),
        binding: None,
        capabilities: vec![KnowledgeEngineCapability::Search],
    };
    let value = serde_json::to_value(&selection).expect("space provider selection JSON");
    assert_eq!(value["spaceId"], "42");
    assert_eq!(value["knowledgeMode"], "external");
    assert_eq!(value["binding"], serde_json::Value::Null);
    assert_eq!(value["capabilities"], serde_json::json!(["search"]));
}

#[test]
fn provider_default_uses_string_int64_and_round_trips_the_version_fence() {
    let provider_default = KnowledgeEngineProviderDefault {
        implementation_id: "engine.knowledge.external.ragflow".to_string(),
        knowledge_mode: KnowledgeAgentKnowledgeMode::External,
        credential_reference_id: Some(9),
        configured: true,
        updated_by: Some("tenant-admin".to_string()),
        updated_at: Some("2026-12-17T00:00:00Z".to_string()),
        version: 3,
    };
    let value = serde_json::to_value(&provider_default).expect("provider default JSON");
    assert_eq!(
        value["implementationId"],
        "engine.knowledge.external.ragflow"
    );
    assert_eq!(value["knowledgeMode"], "external");
    assert_eq!(value["credentialReferenceId"], "9");
    assert_eq!(value["version"], "3");
    assert_eq!(value["configured"], true);

    let request: UpdateKnowledgeEngineProviderDefaultRequest =
        serde_json::from_value(serde_json::json!({
            "implementationId": "engine.knowledge.external.ragflow",
            "credentialReferenceId": "9",
            "clearCredentialReference": false,
            "expectedVersion": "3"
        }))
        .expect("provider default update request");
    assert_eq!(request.credential_reference_id, Some(9));
    assert_eq!(request.expected_version, 3);
    assert!(!request.clear_credential_reference);
}

#[test]
fn provider_catalog_serializes_registered_capabilities_for_the_admin() {
    let catalog = KnowledgeEngineProviderCatalog {
        providers: vec![KnowledgeEngineDescriptor {
            implementation_id: "engine.knowledge.external.aliyun".to_string(),
            knowledge_mode: KnowledgeAgentKnowledgeMode::External,
            display_name: "Alibaba Cloud Model Studio Knowledge".to_string(),
            agent_provider_id: "provider.knowledge.external.aliyun".to_string(),
            native: false,
            capabilities: vec![
                KnowledgeEngineCapability::Health,
                KnowledgeEngineCapability::Search,
                KnowledgeEngineCapability::ReadDocument,
            ],
        }],
    };
    let value = serde_json::to_value(&catalog).expect("provider catalog JSON");
    let provider = &value["providers"][0];
    assert_eq!(
        provider["implementationId"],
        "engine.knowledge.external.aliyun"
    );
    assert_eq!(provider["knowledgeMode"], "external");
    assert_eq!(provider["native"], false);
    assert_eq!(
        provider["capabilities"],
        serde_json::json!(["health", "search", "read_document"])
    );
}

#[test]
fn every_catalog_provider_roundtrips_the_provider_neutral_binding_model() {
    const CATALOG: &str = include_str!("../../../external/knowledge-engines/catalog.manifest.json");
    let catalog: serde_json::Value =
        serde_json::from_str(CATALOG).expect("parse external engine catalog");
    for vendor in catalog["vendors"].as_array().expect("vendors").iter() {
        let implementation_id = vendor["implementationId"]
            .as_str()
            .expect("implementationId");
        let binding = KnowledgeEngineProviderBinding {
            id: 1,
            uuid: "f4d884f2-8d4b-43e0-a6f8-c02113c90c89".to_string(),
            tenant_id: 100_001,
            organization_id: 7,
            space_id: 42,
            implementation_id: implementation_id.to_string(),
            remote_resource_type: "knowledge_base".to_string(),
            remote_resource_id: "provider-resource-1".to_string(),
            credential_reference_id: Some(9),
            lifecycle_state: KnowledgeEngineProviderBindingState::Active,
            capability_snapshot: vec![
                KnowledgeEngineCapability::Health,
                KnowledgeEngineCapability::Search,
                KnowledgeEngineCapability::ReadDocument,
            ],
            capability_snapshot_version: 1,
            last_tested_at: Some("2026-12-17T00:00:00Z".to_string()),
            activated_at: Some("2026-12-17T00:00:01Z".to_string()),
            disabled_at: None,
            last_error_category: None,
            created_by: "tenant-admin".to_string(),
            updated_by: "tenant-admin".to_string(),
            created_at: "2026-12-17T00:00:00Z".to_string(),
            updated_at: "2026-12-17T00:00:01Z".to_string(),
            version: 2,
        };
        let json = serde_json::to_string(&binding).expect("binding JSON");
        let decoded: KnowledgeEngineProviderBinding =
            serde_json::from_str(&json).expect("binding decode");
        assert_eq!(decoded, binding, "vendor {implementation_id}");
    }
}
