//! Regression coverage for the user-visible knowledgebase list default order.
//!
//! The production runtime is PostgreSQL-only; these tests use the test-only
//! SQLite fixture driver to execute the exact page queries and assert the
//! `created_at DESC, id DESC` keyset behaviour. PostgreSQL-only list queries
//! (provider bindings/migrations, retrieval traces, audit legal holds) keep
//! their existing PostgreSQL integration coverage and are compile-checked here.

use std::fs;
use std::path::PathBuf;
use std::sync::Once;

use sdkwork_intelligence_knowledgebase_repository_sqlx::{
    PostgresKnowledgeIndexStore, PostgresKnowledgeOkfBundleFileStore,
    PostgresKnowledgeOkfCandidateStore, PostgresKnowledgeSourceStore, PostgresKnowledgeSpaceStore,
};
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_okf_candidate_store::KnowledgeOkfCandidateStore;
use sdkwork_knowledgebase_contract::space::KnowledgeSpaceCategory;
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

#[tokio::test]
async fn sqlite_source_list_defaults_newest_first_and_continues_with_cursor() {
    let pool = sqlite_fixture_pool().await;
    for (id, created_at) in [
        (301_i64, "2026-01-02T00:00:00Z"),
        (302_i64, "2026-01-03T00:00:00Z"),
        (303_i64, "2026-01-01T00:00:00Z"),
    ] {
        sqlx::query(
            r#"
            INSERT INTO kb_source
                (id, uuid, tenant_id, organization_id, space_id, source_type, status, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, 'upload', 1, ?, ?)
            "#,
        )
        .bind(id)
        .bind(format!("source-{id}"))
        .bind(TENANT_ID as i64)
        .bind(ORGANIZATION_ID as i64)
        .bind(id - 290)
        .bind(created_at)
        .bind(created_at)
        .execute(&pool)
        .await
        .unwrap();
    }

    let store = PostgresKnowledgeSourceStore::new(pool.clone(), TENANT_ID, ORGANIZATION_ID);
    let (first, next_cursor, has_more) = store.list_active_sources_page(None, 2).await.unwrap();
    assert_eq!(
        first.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![302, 301]
    );
    assert_eq!(next_cursor.as_deref(), Some("301"));
    assert!(has_more);

    let (second, next_cursor, has_more) =
        store.list_active_sources_page(Some(301), 2).await.unwrap();
    assert_eq!(
        second.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![303]
    );
    assert_eq!(next_cursor, None);
    assert!(!has_more);
}

#[tokio::test]
async fn sqlite_index_list_defaults_newest_first_and_continues_with_cursor() {
    let pool = sqlite_fixture_pool().await;
    for (id, created_at) in [
        (311_i64, "2026-01-02T00:00:00Z"),
        (312_i64, "2026-01-03T00:00:00Z"),
        (313_i64, "2026-01-01T00:00:00Z"),
    ] {
        sqlx::query(
            r#"
            INSERT INTO kb_index
                (id, uuid, tenant_id, organization_id, space_id, index_kind, schema_version, status, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, 'vector', 'v1', 1, ?, ?)
            "#,
        )
        .bind(id)
        .bind(format!("index-{id}"))
        .bind(TENANT_ID as i64)
        .bind(ORGANIZATION_ID as i64)
        .bind(id - 300)
        .bind(created_at)
        .bind(created_at)
        .execute(&pool)
        .await
        .unwrap();
    }

    let store = PostgresKnowledgeIndexStore::new(pool.clone(), TENANT_ID, ORGANIZATION_ID);
    let (first, next_cursor, has_more) = store.list_active_indexes_page(None, 2).await.unwrap();
    assert_eq!(
        first.iter().map(|item| item.index_id).collect::<Vec<_>>(),
        vec![312, 311]
    );
    assert_eq!(next_cursor.as_deref(), Some("311"));
    assert!(has_more);

    let (second, next_cursor, has_more) =
        store.list_active_indexes_page(Some(311), 2).await.unwrap();
    assert_eq!(
        second.iter().map(|item| item.index_id).collect::<Vec<_>>(),
        vec![313]
    );
    assert_eq!(next_cursor, None);
    assert!(!has_more);
}

#[tokio::test]
async fn sqlite_space_list_defaults_newest_first_and_continues_with_cursor() {
    let pool = sqlite_fixture_pool().await;
    for (id, created_at) in [
        (321_i64, "2026-01-02T00:00:00Z"),
        (322_i64, "2026-01-03T00:00:00Z"),
        (323_i64, "2026-01-01T00:00:00Z"),
    ] {
        sqlx::query(
            r#"
            INSERT INTO kb_space
                (id, uuid, tenant_id, organization_id, name, status, created_by, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, 1, 0, ?, ?)
            "#,
        )
        .bind(id)
        .bind(format!("space-{id}"))
        .bind(TENANT_ID as i64)
        .bind(ORGANIZATION_ID as i64)
        .bind(format!("Space {id}"))
        .bind(created_at)
        .bind(created_at)
        .execute(&pool)
        .await
        .unwrap();
    }

    let store = PostgresKnowledgeSpaceStore::new(pool.clone(), TENANT_ID, ORGANIZATION_ID);
    let (first, next_cursor, has_more) = store
        .list_spaces_page(None, 2, None, None)
        .await
        .unwrap();
    assert_eq!(
        first.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![322, 321]
    );
    assert_eq!(next_cursor.as_deref(), Some("321"));
    assert!(has_more);

    let (second, next_cursor, has_more) = store
        .list_spaces_page(Some(321), 2, None, None)
        .await
        .unwrap();
    assert_eq!(
        second.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![323]
    );
    assert_eq!(next_cursor, None);
    assert!(!has_more);
}

#[tokio::test]
async fn sqlite_space_list_filters_by_content_category() {
    let pool = sqlite_fixture_pool().await;
    for (id, category, created_at) in [
        (331_i64, "news", "2026-01-02T00:00:00Z"),
        (332_i64, "article", "2026-01-03T00:00:00Z"),
        (333_i64, "news", "2026-01-01T00:00:00Z"),
    ] {
        sqlx::query(
            r#"
            INSERT INTO kb_space
                (id, uuid, tenant_id, organization_id, name, status, category, created_by, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, 1, ?, 0, ?, ?)
            "#,
        )
        .bind(id)
        .bind(format!("space-{id}"))
        .bind(TENANT_ID as i64)
        .bind(ORGANIZATION_ID as i64)
        .bind(format!("Space {id}"))
        .bind(category)
        .bind(created_at)
        .bind(created_at)
        .execute(&pool)
        .await
        .unwrap();
    }

    let store = PostgresKnowledgeSpaceStore::new(pool.clone(), TENANT_ID, ORGANIZATION_ID);
    let (news, _, _) = store
        .list_spaces_page(None, 10, None, Some(KnowledgeSpaceCategory::News))
        .await
        .unwrap();
    assert_eq!(
        news.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![331, 333]
    );
    assert!(news
        .iter()
        .all(|item| item.category == KnowledgeSpaceCategory::News));

    let (articles, _, _) = store
        .list_spaces_page(None, 10, None, Some(KnowledgeSpaceCategory::Article))
        .await
        .unwrap();
    assert_eq!(
        articles.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![332]
    );
    assert_eq!(articles[0].category, KnowledgeSpaceCategory::Article);
}

#[tokio::test]
async fn sqlite_okf_bundle_file_list_defaults_newest_first_and_continues_with_cursor() {
    let pool = sqlite_fixture_pool().await;
    for (id, created_at) in [
        (331_i64, "2026-01-02T00:00:00Z"),
        (332_i64, "2026-01-03T00:00:00Z"),
        (333_i64, "2026-01-01T00:00:00Z"),
    ] {
        sqlx::query(
            r#"
            INSERT INTO kb_okf_bundle_file
                (id, uuid, tenant_id, organization_id, space_id, logical_path, file_kind,
                 artifact_role, drive_bucket, drive_object_key, status, created_at, updated_at)
            VALUES (?, ?, ?, ?, 1, ?, 'bundle_profile', 'profile',
                    'bucket', ?, 1, ?, ?)
            "#,
        )
        .bind(id)
        .bind(format!("file-{id}"))
        .bind(TENANT_ID as i64)
        .bind(ORGANIZATION_ID as i64)
        .bind(format!("output/file-{id}.json"))
        .bind(format!("object-{id}"))
        .bind(created_at)
        .bind(created_at)
        .execute(&pool)
        .await
        .unwrap();
    }

    let store = PostgresKnowledgeOkfBundleFileStore::new(pool.clone(), TENANT_ID, ORGANIZATION_ID);
    let (first, next_cursor, has_more) = store.list_file_entries_page(None, 2).await.unwrap();
    assert_eq!(
        first.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![332, 331]
    );
    assert_eq!(next_cursor.as_deref(), Some("331"));
    assert!(has_more);

    let (second, next_cursor, has_more) = store.list_file_entries_page(Some(331), 2).await.unwrap();
    assert_eq!(
        second.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![333]
    );
    assert_eq!(next_cursor, None);
    assert!(!has_more);
}

#[test]
fn postgres_only_list_queries_keep_the_desc_created_at_id_keyset_shape() {
    let root =
        repository_root().join("crates/sdkwork-intelligence-knowledgebase-repository-sqlx/src");
    for (file, expected) in [
        ("retrieval_store.rs", "ORDER BY created_at DESC, id DESC"),
        (
            "provider_binding_store.rs",
            "ORDER BY created_at DESC, id DESC",
        ),
        (
            "provider_migration_store.rs",
            "ORDER BY created_at DESC, id DESC",
        ),
        (
            "audit_event_store.rs",
            "ORDER BY hold.created_at DESC, hold.id DESC",
        ),
    ] {
        let source = fs::read_to_string(root.join(file)).expect("read list store source");
        assert!(
            source.contains(expected),
            "{file} must keep the descending created_at/id keyset order"
        );
        assert!(
            source.contains("(created_at, id) <")
                || source.contains("(hold.created_at, hold.id) <"),
            "{file} must reverse the cursor comparison with the ordering"
        );
    }
}

#[tokio::test]
async fn sqlite_okf_candidate_list_defaults_newest_first_and_continues_with_cursor() {
    let pool = sqlite_fixture_pool().await;
    for (concept_row_id, candidate_created_at) in [
        (341_i64, "2026-01-02T00:00:00Z"),
        (342_i64, "2026-01-03T00:00:00Z"),
        (343_i64, "2026-01-01T00:00:00Z"),
    ] {
        sqlx::query(
            r#"
            INSERT INTO kb_okf_concept
                (id, uuid, tenant_id, organization_id, space_id, concept_id, title, concept_type,
                 logical_path, publish_state, status, created_at, updated_at)
            VALUES (?, ?, ?, ?, 1, ?, ?, 'entity', ?, 'candidate_ready', 1, ?, ?)
            "#,
        )
        .bind(concept_row_id)
        .bind(format!("concept-uuid-{concept_row_id}"))
        .bind(TENANT_ID as i64)
        .bind(ORGANIZATION_ID as i64)
        .bind(format!("concept-{concept_row_id}"))
        .bind(format!("Concept {concept_row_id}"))
        .bind(format!("concepts/{concept_row_id}.md"))
        .bind(candidate_created_at)
        .bind(candidate_created_at)
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            r#"
            INSERT INTO kb_okf_candidate
                (id, uuid, tenant_id, organization_id, space_id, concept_id, candidate_type,
                 state, status, created_at, updated_at)
            VALUES (?, ?, ?, ?, 1, ?, 'concept', 'candidate_ready', 1, ?, ?)
            "#,
        )
        .bind(concept_row_id + 1000)
        .bind(format!("candidate-uuid-{concept_row_id}"))
        .bind(TENANT_ID as i64)
        .bind(ORGANIZATION_ID as i64)
        .bind(format!("concept-{concept_row_id}"))
        .bind(candidate_created_at)
        .bind(candidate_created_at)
        .execute(&pool)
        .await
        .unwrap();
    }

    let store = PostgresKnowledgeOkfCandidateStore::new(pool.clone(), TENANT_ID, ORGANIZATION_ID);
    let (first, next_cursor, has_more) = store
        .list_open_candidates_page(Some(1), None, 2)
        .await
        .unwrap();
    assert_eq!(
        first
            .iter()
            .map(|item| item.concept_row_id)
            .collect::<Vec<_>>(),
        vec![342, 341]
    );
    assert_eq!(next_cursor.as_deref(), Some("341"));
    assert!(has_more);

    let (second, next_cursor, has_more) = store
        .list_open_candidates_page(Some(1), Some(341), 2)
        .await
        .unwrap();
    assert_eq!(
        second
            .iter()
            .map(|item| item.concept_row_id)
            .collect::<Vec<_>>(),
        vec![343]
    );
    assert_eq!(next_cursor, None);
    assert!(!has_more);
}
