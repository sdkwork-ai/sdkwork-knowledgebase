//! Independent `kb_space_category` catalog persistence coverage.
//!
//! Production persistence is PostgreSQL-only; this test executes the store SQL
//! against the test SQLite fixture schema (baseline + migrations) so the
//! category table, default provisioning, CRUD operations, and conflict rules
//! stay executable and honest.

use std::fs;
use std::path::PathBuf;
use std::sync::Once;

use sdkwork_intelligence_knowledgebase_repository_sqlx::PostgresKnowledgeSpaceCategoryStore;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_space_category_store::{
    CreateKnowledgeSpaceCategoryRecord, KnowledgeSpaceCategoryStore,
    KnowledgeSpaceCategoryStoreError, UpdateKnowledgeSpaceCategoryRecord,
};
use sdkwork_knowledgebase_contract::space_category::DEFAULT_KNOWLEDGE_SPACE_CATEGORIES;
use sqlx::AnyPool;

const TENANT_ID: u64 = 1;
const ORGANIZATION_ID: u64 = 7;

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("repository root")
        .to_path_buf()
}

async fn sqlite_fixture_pool() -> AnyPool {
    static INSTALL_DRIVERS: Once = Once::new();
    INSTALL_DRIVERS.call_once(sqlx::any::install_default_drivers);
    let pool = sqlx::any::AnyPoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("open in-memory SQLite fixture pool");
    let root = repository_root();
    let baseline = fs::read_to_string(
        root.join("tests/fixtures/database/sqlite/ddl/baseline/0001_knowledgebase_baseline.sql"),
    )
    .expect("read SQLite baseline");
    sqlx::raw_sql(sqlx::AssertSqlSafe(baseline))
        .execute(&pool)
        .await
        .expect("execute SQLite baseline");
    let migrations_dir = root.join("tests/fixtures/database/sqlite/migrations");
    let mut migrations: Vec<PathBuf> = fs::read_dir(&migrations_dir)
        .expect("read SQLite migration directory")
        .map(|entry| entry.expect("migration entry").path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(".up.sql"))
        })
        .collect();
    migrations.sort();
    for migration in migrations {
        let sql = fs::read_to_string(&migration).expect("read SQLite migration");
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .unwrap_or_else(|error| panic!("execute {}: {error}", migration.display()));
    }
    pool
}

fn create_record(code: &str, name: &str) -> CreateKnowledgeSpaceCategoryRecord {
    CreateKnowledgeSpaceCategoryRecord {
        code: code.to_string(),
        name: name.to_string(),
        description: Some("Custom category".to_string()),
        sort_order: 200,
        is_system: false,
        created_by: 42,
    }
}

#[tokio::test]
async fn sqlite_category_store_provisions_defaults_and_supports_full_crud() {
    let pool = sqlite_fixture_pool().await;
    let store = PostgresKnowledgeSpaceCategoryStore::new(pool.clone(), TENANT_ID, ORGANIZATION_ID);

    // First access provisions the independent default category rows.
    store
        .ensure_default_categories(Some(ORGANIZATION_ID), 42)
        .await
        .expect("provision default categories");
    let (defaults, _, _) = store
        .list_categories_page(Some(ORGANIZATION_ID), None, 200)
        .await
        .expect("list default categories");
    assert_eq!(defaults.len(), DEFAULT_KNOWLEDGE_SPACE_CATEGORIES.len());
    assert!(defaults
        .iter()
        .any(|category| category.code == "general" && category.is_system));
    let general = defaults
        .iter()
        .find(|category| category.code == "general")
        .expect("general default category");

    // Provisioning is idempotent and never duplicates or overwrites rows.
    store
        .ensure_default_categories(Some(ORGANIZATION_ID), 42)
        .await
        .expect("idempotent default provisioning");
    let (again, _, _) = store
        .list_categories_page(Some(ORGANIZATION_ID), None, 200)
        .await
        .expect("list categories after re-provision");
    assert_eq!(again.len(), defaults.len());

    // Create a custom category.
    let created = store
        .create_category(Some(ORGANIZATION_ID), create_record("briefing", "Briefing"))
        .await
        .expect("create custom category");
    assert_eq!(created.code, "briefing");
    assert_eq!(created.name, "Briefing");
    assert!(!created.is_system);

    // Codes are unique per lane.
    let duplicate = store
        .create_category(Some(ORGANIZATION_ID), create_record("briefing", "Other"))
        .await;
    assert!(matches!(
        duplicate,
        Err(KnowledgeSpaceCategoryStoreError::Conflict(_))
    ));

    // Retrieve by id and by code.
    let by_id = store
        .get_category(Some(ORGANIZATION_ID), created.id)
        .await
        .expect("retrieve by id");
    assert_eq!(by_id.code, "briefing");
    let by_code = store
        .get_category_by_code(Some(ORGANIZATION_ID), "briefing")
        .await
        .expect("retrieve by code");
    assert_eq!(by_code.id, created.id);

    // Update name/description/sort order.
    let updated = store
        .update_category(
            Some(ORGANIZATION_ID),
            created.id,
            UpdateKnowledgeSpaceCategoryRecord {
                name: "Team Briefing".to_string(),
                description: Some("Updated".to_string()),
                sort_order: 5,
            },
        )
        .await
        .expect("update category");
    assert_eq!(updated.name, "Team Briefing");
    assert_eq!(updated.description.as_deref(), Some("Updated"));
    assert_eq!(updated.sort_order, 5);

    // Default categories remain mutable but cannot be deleted.
    let renamed_general = store
        .update_category(
            Some(ORGANIZATION_ID),
            general.id,
            UpdateKnowledgeSpaceCategoryRecord {
                name: "General Knowledge".to_string(),
                description: general.description.clone(),
                sort_order: general.sort_order,
            },
        )
        .await
        .expect("rename system category");
    assert_eq!(renamed_general.name, "General Knowledge");
    assert!(renamed_general.is_system);
    let delete_system = store
        .delete_category(Some(ORGANIZATION_ID), general.id)
        .await;
    assert!(matches!(
        delete_system,
        Err(KnowledgeSpaceCategoryStoreError::Conflict(_))
    ));

    // A category referenced by a knowledge space cannot be deleted.
    sqlx::query(
        r#"
        INSERT INTO kb_space (
            id, uuid, tenant_id, organization_id, name, status, category,
            created_at, updated_at
        )
        VALUES (9001, 'space-category-ref', 1, 7, 'Briefing Space', 1, 'briefing',
                '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')
        "#,
    )
    .execute(&pool)
    .await
    .expect("insert referencing space");
    let delete_referenced = store
        .delete_category(Some(ORGANIZATION_ID), created.id)
        .await;
    assert!(matches!(
        delete_referenced,
        Err(KnowledgeSpaceCategoryStoreError::Conflict(_))
    ));

    // Unreferenced custom categories can be deleted.
    let disposable = store
        .create_category(
            Some(ORGANIZATION_ID),
            create_record("disposable", "Disposable"),
        )
        .await
        .expect("create disposable category");
    store
        .delete_category(Some(ORGANIZATION_ID), disposable.id)
        .await
        .expect("delete custom category");
    assert!(matches!(
        store
            .get_category(Some(ORGANIZATION_ID), disposable.id)
            .await,
        Err(KnowledgeSpaceCategoryStoreError::NotFound(_))
    ));

    // Lanes are isolated: another organization store does not see this lane's rows.
    let other_store = PostgresKnowledgeSpaceCategoryStore::new(pool.clone(), TENANT_ID, 8);
    other_store
        .ensure_default_categories(Some(8), 42)
        .await
        .expect("provision other organization lane");
    let (other_lane, _, _) = other_store
        .list_categories_page(Some(8), None, 200)
        .await
        .expect("list other organization lane");
    assert_eq!(other_lane.len(), DEFAULT_KNOWLEDGE_SPACE_CATEGORIES.len());
    assert!(other_lane
        .iter()
        .all(|category| category.code != "briefing"));
}
