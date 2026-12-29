use sdkwork_knowledgebase_contract::rag::KnowledgeAgentKnowledgeMode;
use sdkwork_knowledgebase_contract::space_category::{
    KnowledgeSpaceCategory, DEFAULT_KNOWLEDGE_SPACE_CATEGORIES, DEFAULT_SPACE_CATEGORY_CODE,
};
use sdkwork_knowledgebase_contract::{
    KnowledgeSpace, KnowledgeSpaceScope, KnowledgeSpaceStatus,
};

#[test]
fn create_space_omitted_knowledge_mode_defers_to_the_configured_default_provider() {
    let omitted: sdkwork_knowledgebase_contract::CreateKnowledgeSpaceRequest =
        serde_json::from_value(serde_json::json!({"name": "Defaulted space"}))
            .expect("create-space request without knowledgeMode");
    assert_eq!(omitted.knowledge_mode, None);
    assert_eq!(omitted.category, None);

    let explicit: sdkwork_knowledgebase_contract::CreateKnowledgeSpaceRequest =
        serde_json::from_value(
            serde_json::json!({
                "name": "Explicit space",
                "knowledgeMode": "okf_bundle",
                "category": "news"
            }),
        )
        .expect("create-space request with knowledgeMode");
    assert_eq!(
        explicit.knowledge_mode,
        Some(KnowledgeAgentKnowledgeMode::OkfBundle)
    );
    assert_eq!(explicit.category.as_deref(), Some("news"));
}

fn snowflake_space() -> KnowledgeSpace {
    KnowledgeSpace {
        id: 332_473_351_878_475_800,
        uuid: "kb-test-uuid".to_string(),
        created_by: 42,
        name: "Snowflake Space".to_string(),
        description: None,
        icon: None,
        drive_space_id: Some("kb-drive-space".to_string()),
        status: KnowledgeSpaceStatus::Active,
        okf_bundle_initialized: true,
        knowledge_mode: KnowledgeAgentKnowledgeMode::Rag,
        scope: KnowledgeSpaceScope::Enterprise,
        category: "article".to_string(),
    }
}

#[test]
fn knowledge_space_serializes_snowflake_id_as_json_string() {
    let space = snowflake_space();

    let json = serde_json::to_value(&space).expect("serialize knowledge space");
    assert_eq!(
        json.get("id").and_then(|value| value.as_str()),
        Some("332473351878475800")
    );
    assert_eq!(
        json.get("scope").and_then(|value| value.as_str()),
        Some("enterprise")
    );
    assert_eq!(
        json.get("category").and_then(|value| value.as_str()),
        Some("article")
    );
}

#[test]
fn knowledge_space_scope_defaults_to_personal_when_absent() {
    let json = serde_json::json!({
        "id": "332473351878475800",
        "uuid": "kb-test-uuid",
        "name": "Snowflake Space",
        "status": "active",
        "okfBundleInitialized": true,
        "knowledgeMode": "rag"
    });
    let space: KnowledgeSpace =
        serde_json::from_value(json).expect("deserialize knowledge space without scope");
    assert_eq!(space.scope, KnowledgeSpaceScope::Personal);
    assert_eq!(space.category, DEFAULT_SPACE_CATEGORY_CODE);
    assert_eq!(
        KnowledgeSpaceScope::parse("team"),
        Some(KnowledgeSpaceScope::Team)
    );
    assert_eq!(KnowledgeSpaceScope::parse("bogus"), None);
    assert_eq!(DEFAULT_KNOWLEDGE_SPACE_CATEGORIES.len(), 16);
    let codes: Vec<&str> = DEFAULT_KNOWLEDGE_SPACE_CATEGORIES
        .iter()
        .map(|(code, _, _)| *code)
        .collect();
    assert_eq!(codes[0], DEFAULT_SPACE_CATEGORY_CODE);
    for expected in [
        "news",
        "article",
        "novel",
        "documentation",
        "copywriting",
    ] {
        assert!(codes.contains(&expected), "missing default category {expected}");
    }
    let mut sorted = codes.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), codes.len(), "default category codes must be unique");
}

#[test]
fn category_catalog_record_round_trips_camel_case_and_string_id() {
    let category = KnowledgeSpaceCategory {
        id: 535_000_000_000_000_001,
        uuid: "e023e707-058b-416e-a05a-11cb467df5b6".to_string(),
        code: "custom-briefing".to_string(),
        name: "Custom Briefing".to_string(),
        description: Some("Team briefing".to_string()),
        sort_order: 160,
        is_system: false,
        created_by: 42,
    };
    let json = serde_json::to_value(&category).expect("serialize category");
    assert_eq!(
        json.get("id").and_then(|value| value.as_str()),
        Some("535000000000000001")
    );
    assert_eq!(json.get("code").and_then(|value| value.as_str()), Some("custom-briefing"));
    assert_eq!(json.get("isSystem").and_then(|value| value.as_bool()), Some(false));
    assert!(json.get("createdBy").is_none());
}

#[test]
fn space_category_default_catalog_has_names_and_order() {
    let mut previous = -1;
    for (code, name, sort_order) in DEFAULT_KNOWLEDGE_SPACE_CATEGORIES {
        assert!(!code.is_empty());
        assert!(!name.is_empty());
        assert!(sort_order > previous);
        previous = sort_order;
    }
}

#[test]
fn update_space_accepts_category_reclassification() {
    let request: sdkwork_knowledgebase_contract::UpdateKnowledgeSpaceRequest =
        serde_json::from_value(serde_json::json!({"category": "novel"}))
            .expect("update-space request with category");
    assert_eq!(request.category.as_deref(), Some("novel"));
    assert_eq!(request.name, None);
    assert_eq!(request.description, None);
    assert_eq!(request.scope, None);
    assert_eq!(request.icon, None);
}

#[test]
fn create_and_update_space_accept_an_icon_glyph() {
    let create: sdkwork_knowledgebase_contract::CreateKnowledgeSpaceRequest =
        serde_json::from_value(serde_json::json!({"name": "Icon space", "icon": "📘"}))
            .expect("create-space request with icon");
    assert_eq!(create.icon.as_deref(), Some("📘"));
    let update: sdkwork_knowledgebase_contract::UpdateKnowledgeSpaceRequest =
        serde_json::from_value(serde_json::json!({"icon": "🚀"}))
            .expect("update-space request with icon");
    assert_eq!(update.icon.as_deref(), Some("🚀"));
}

#[test]
fn knowledge_space_serializes_creator_id_as_decimal_string_without_accepting_client_override() {
    let space = snowflake_space();

    let json = serde_json::to_value(&space).expect("serialize knowledge space");
    assert_eq!(
        json.get("createdBy").and_then(|value| value.as_str()),
        Some("42"),
        "creator id must be exposed as an int64 decimal string: {json}"
    );
    assert_eq!(
        json.get("icon").and_then(|value| value.as_str()),
        None,
        "an unset icon is omitted from the wire payload: {json}"
    );
    assert!(
        json.get("created_by").is_none(),
        "snake_case storage naming must not leak onto the wire: {json}"
    );
}

#[test]
fn knowledge_space_deserializes_snowflake_id_from_json_string() {
    let json = serde_json::json!({
        "id": "332473351878475800",
        "uuid": "kb-test-uuid",
        "name": "Snowflake Space",
        "status": "active",
        "okfBundleInitialized": true,
        "knowledgeMode": "rag"
    });

    let space: KnowledgeSpace =
        serde_json::from_value(json).expect("deserialize knowledge space from string id");
    assert_eq!(space.id, 332_473_351_878_475_800);
    // A legacy payload without a creator id decodes as zero rather than failing.
    assert_eq!(space.created_by, 0);
    assert_eq!(space.icon, None);
}
