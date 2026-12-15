use async_trait::async_trait;
use sdkwork_drive_storage_contract::{
    AbortMultipartUploadRequest, CompleteMultipartUploadRequest, CompleteMultipartUploadResponse,
    CopyObjectRequest, CopyObjectResponse, CreateBucketRequest, CreateBucketResponse,
    CreateMultipartUploadRequest, CreateMultipartUploadResponse, DeleteBucketRequest,
    DeleteBucketResponse, DeleteObjectRequest, DeleteObjectResponse, DriveObjectChunkStream,
    DriveObjectLocator, DriveObjectStore, DriveObjectStoreError, DriveObjectStoreErrorKind,
    DriveStorageProviderCapabilities, DriveStorageProviderKind, HeadBucketRequest,
    HeadBucketResponse, HeadObjectRequest, HeadObjectResponse, ListBucketsRequest,
    ListBucketsResponse, ListObjectsRequest, ListObjectsResponse, ListedObject,
    PresignDownloadRequest, PresignUploadPartRequest, PresignedDownloadResponse,
    PresignedUploadPartResponse, PutObjectRequest, PutObjectResponse, ReadObjectRangeRequest,
    ReadObjectRangeResponse,
};
use sdkwork_drive_workspace_service::application::space_service::{
    GetSpaceCommand, SqlDriveSpaceService,
};
use sdkwork_drive_workspace_service::domain::space::DriveSpaceType;
use sdkwork_drive_workspace_service::DriveServiceError;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_drive_node_tree::{
    DriveNodeKind, KnowledgeDriveNodeTree, ListKnowledgeDriveNodeChildrenRequest,
    ResolveKnowledgeDriveNodePathRequest,
};
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_drive_space::{
    CreateKnowledgeDriveSpaceRequest, DeleteKnowledgeDriveSpaceRequest,
    KnowledgeDriveSpaceProvisioner,
};
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_drive_storage::{
    KnowledgeDriveStorage, KnowledgeStorageError, PutKnowledgeObjectRequest,
};
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_drive_workspace::{
    EnsureKnowledgeDriveNodeKind, EnsureKnowledgeDriveNodeRequest,
    EnsureKnowledgeDriveNodesRequest, KnowledgeDriveWorkspace,
};
use sdkwork_knowledgebase_drive::{
    KnowledgebaseDriveNodeTreeAdapter, KnowledgebaseDriveSpaceProvisionerAdapter,
    KnowledgebaseDriveStorageAdapter, KnowledgebaseDriveWorkspaceAdapter,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[test]
fn knowledgebase_drive_permission_adapter_does_not_reference_drive_physical_tables() {
    let adapter_source = include_str!("../src/permission_adapter.rs");
    for forbidden_reference in [
        "dr_drive_space",
        "dr_drive_node",
        "dr_drive_node_permission",
        "FROM dr_",
        "JOIN dr_",
        "INSERT INTO dr_",
        "UPDATE dr_",
        "sqlx::query(",
        "sqlx::query_scalar(",
        "sdkwork_drive_workspace_service::infrastructure",
        "SqlDriveWorkspaceStore",
    ] {
        assert!(
            !adapter_source.contains(forbidden_reference),
            "knowledgebase drive permission adapter must call sdkwork-drive workspace service APIs instead of referencing: {forbidden_reference}"
        );
    }
}

#[test]
fn knowledgebase_drive_adapter_does_not_reference_drive_physical_tables() {
    let adapter_source = include_str!("../src/adapter.rs");
    for forbidden_reference in [
        "dr_space",
        "dr_node",
        "dr_storage_object",
        "dr_drive_space",
        "dr_drive_node",
        "dr_drive_storage_object",
        "FROM drive_space",
        "JOIN drive_space",
        "INSERT INTO drive_space",
        "UPDATE drive_space",
        "FROM drive_node",
        "JOIN drive_node",
        "INSERT INTO drive_node",
        "UPDATE drive_node",
        "FROM drive_storage_object",
        "JOIN drive_storage_object",
        "INSERT INTO drive_storage_object",
        "UPDATE drive_storage_object",
        "sqlx::query(",
        "sqlx::query_scalar(",
        "sdkwork_drive_workspace_service::infrastructure",
        "SqlDriveWorkspaceStore",
    ] {
        assert!(
            !adapter_source.contains(forbidden_reference),
            "knowledgebase drive adapter must call sdkwork-drive workspace service APIs instead of referencing: {forbidden_reference}"
        );
    }
}

#[tokio::test]
async fn space_provisioner_adapter_creates_dedicated_drive_knowledge_space_idempotently() {
    let Some((pool, _database_guard)) = postgres_drive_pool().await else {
        return;
    };
    let adapter = KnowledgebaseDriveSpaceProvisionerAdapter::new(pool.clone());
    let request = CreateKnowledgeDriveSpaceRequest {
        tenant_id: "tenant-001".to_string(),
        knowledge_space_id: 42,
        knowledge_space_uuid: "space-uuid-001".to_string(),
        display_name: "Research Space".to_string(),
        owner_subject_type: "app".to_string(),
        owner_subject_id: "sdkwork-knowledgebase:space-uuid-001".to_string(),
        operator_id: "system".to_string(),
    };

    let first = adapter
        .create_knowledge_drive_space(request.clone())
        .await
        .unwrap();
    let replay = adapter.create_knowledge_drive_space(request).await.unwrap();

    assert_eq!(first, replay);
    assert_eq!(first.drive_space_id, "kb-space-uuid-001");

    let drive_space = SqlDriveSpaceService::new(pool)
        .get_space(GetSpaceCommand {
            tenant_id: "tenant-001".to_string(),
            space_id: first.drive_space_id.clone(),
        })
        .await
        .unwrap();
    assert_eq!(
        drive_space.owner_subject_id,
        "sdkwork-knowledgebase:space-uuid-001"
    );
    assert_eq!(drive_space.owner_subject_type, "app");
    assert_eq!(drive_space.space_type, DriveSpaceType::KnowledgeBase);
    assert_eq!(drive_space.tenant_id, "tenant-001");
    assert_eq!(drive_space.display_name, "Research Space");
}

#[tokio::test]
async fn space_provisioner_adapter_creates_distinct_drive_spaces_for_same_user_owner() {
    let Some((pool, _database_guard)) = postgres_drive_pool().await else {
        return;
    };
    let adapter = KnowledgebaseDriveSpaceProvisionerAdapter::new(pool.clone());

    let first = adapter
        .create_knowledge_drive_space(CreateKnowledgeDriveSpaceRequest {
            tenant_id: "tenant-001".to_string(),
            knowledge_space_id: 1,
            knowledge_space_uuid: "space-uuid-a".to_string(),
            display_name: "First Space".to_string(),
            owner_subject_type: "app".to_string(),
            owner_subject_id: "sdkwork-knowledgebase:space-uuid-a".to_string(),
            operator_id: "42".to_string(),
        })
        .await
        .unwrap();
    let second = adapter
        .create_knowledge_drive_space(CreateKnowledgeDriveSpaceRequest {
            tenant_id: "tenant-001".to_string(),
            knowledge_space_id: 2,
            knowledge_space_uuid: "space-uuid-b".to_string(),
            display_name: "Second Space".to_string(),
            owner_subject_type: "app".to_string(),
            owner_subject_id: "sdkwork-knowledgebase:space-uuid-b".to_string(),
            operator_id: "42".to_string(),
        })
        .await
        .unwrap();

    assert_ne!(first.drive_space_id, second.drive_space_id);
    assert_eq!(first.drive_space_id, "kb-space-uuid-a");
    assert_eq!(second.drive_space_id, "kb-space-uuid-b");
}

#[tokio::test]
async fn space_provisioner_adapter_deletes_only_matching_knowledge_space_idempotently() {
    let Some((pool, _database_guard)) = postgres_drive_pool().await else {
        return;
    };
    let adapter = KnowledgebaseDriveSpaceProvisionerAdapter::new(pool.clone());
    let create_request = CreateKnowledgeDriveSpaceRequest {
        tenant_id: "tenant-001".to_string(),
        knowledge_space_id: 42,
        knowledge_space_uuid: "space-uuid-delete".to_string(),
        display_name: "Research Space".to_string(),
        owner_subject_type: "app".to_string(),
        owner_subject_id: "sdkwork-knowledgebase:space-uuid-delete".to_string(),
        operator_id: "system".to_string(),
    };

    let binding = adapter
        .create_knowledge_drive_space(create_request)
        .await
        .unwrap();
    let delete_request = DeleteKnowledgeDriveSpaceRequest {
        tenant_id: "tenant-001".to_string(),
        drive_space_id: binding.drive_space_id.clone(),
        owner_subject_type: "app".to_string(),
        owner_subject_id: "sdkwork-knowledgebase:space-uuid-delete".to_string(),
        operator_id: "system".to_string(),
    };

    adapter
        .delete_knowledge_drive_space(delete_request.clone())
        .await
        .unwrap();
    adapter
        .delete_knowledge_drive_space(delete_request)
        .await
        .unwrap();

    let error = SqlDriveSpaceService::new(pool)
        .get_space(GetSpaceCommand {
            tenant_id: "tenant-001".to_string(),
            space_id: binding.drive_space_id,
        })
        .await
        .unwrap_err();
    assert_eq!(
        error,
        DriveServiceError::NotFound("space not found".to_string())
    );
}

#[tokio::test]
async fn adapter_puts_and_reads_objects_through_drive_object_store() {
    let store = Arc::new(FakeDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store, "provider-kb", "kb-bucket", "tenant");

    let object_ref = adapter
        .put_object(
            PutKnowledgeObjectRequest::text("okf/index.md", "bundle_index", "# Index", None)
                .with_space_uuid("space"),
        )
        .await
        .unwrap();

    assert_eq!(object_ref.object_key, "knowledge/tenant/space/okf/index.md");
    assert_eq!(
        adapter.get_object_text(&object_ref).await.unwrap(),
        "# Index"
    );
}

#[tokio::test]
async fn adapter_deletes_objects_idempotently_for_saga_compensation() {
    let store = Arc::new(FakeDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store.clone(), "provider-kb", "kb-bucket", "tenant");
    let object_ref = adapter
        .put_object(
            PutKnowledgeObjectRequest::text("okf/revision.md", "concept_revision", "body", None)
                .with_space_uuid("space"),
        )
        .await
        .unwrap();

    adapter.delete_object(&object_ref).await.unwrap();
    adapter.delete_object(&object_ref).await.unwrap();

    assert!(!store
        .objects
        .lock()
        .unwrap()
        .contains_key(&object_ref.object_key));
}

#[tokio::test]
async fn adapter_rejects_oversized_reads_before_opening_drive_stream() {
    let store = Arc::new(FakeDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store.clone(), "provider-kb", "kb-bucket", "tenant");
    let mut object_ref = adapter
        .put_object(
            PutKnowledgeObjectRequest::text("okf/index.md", "bundle_index", "# Index", None)
                .with_space_uuid("space"),
        )
        .await
        .unwrap();
    object_ref.size_bytes = 1025;

    let error = adapter
        .get_object_bytes_bounded(&object_ref, 1024)
        .await
        .unwrap_err();

    assert!(matches!(error, KnowledgeStorageError::InvalidRequest(_)));
    assert_eq!(store.read_count(), 0);
}

#[tokio::test]
async fn storage_adapter_returns_computed_checksum_when_request_omits_checksum() {
    let store = Arc::new(FakeDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store, "provider-kb", "kb-bucket", "tenant");

    let object_ref = adapter
        .put_object(
            PutKnowledgeObjectRequest::text("okf/index.md", "bundle_index", "# Index", None)
                .with_space_uuid("space"),
        )
        .await
        .unwrap();

    assert_eq!(
        object_ref.checksum_sha256_hex.as_deref(),
        Some("f084b1db4213219779bb8482e2256389c8e0a2ececf5996a3139afaa314c3e0a")
    );
}

#[tokio::test]
async fn storage_adapter_rejects_mismatched_request_checksum_before_drive_write() {
    let store = Arc::new(FakeDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store.clone(), "provider-kb", "kb-bucket", "tenant");

    let error = adapter
        .put_object(
            PutKnowledgeObjectRequest::text(
                "okf/index.md",
                "bundle_index",
                "# Index",
                Some(
                    "0000000000000000000000000000000000000000000000000000000000000000".to_string(),
                ),
            )
            .with_space_uuid("space"),
        )
        .await
        .unwrap_err();

    assert!(matches!(error, KnowledgeStorageError::IntegrityFailed(_)));
    assert!(store.objects.lock().unwrap().is_empty());
}

#[tokio::test]
async fn storage_adapter_synthesizes_content_version_for_versionless_drive_store() {
    let store = Arc::new(VersionlessDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store, "provider-kb", "kb-bucket", "tenant");

    let first = adapter
        .put_object(
            PutKnowledgeObjectRequest::text("okf/index.md", "bundle_index", "# Index v1", None)
                .with_space_uuid("space"),
        )
        .await
        .unwrap();
    let second = adapter
        .put_object(
            PutKnowledgeObjectRequest::text("okf/index.md", "bundle_index", "# Index v2", None)
                .with_space_uuid("space"),
        )
        .await
        .unwrap();

    assert_eq!(
        first.version_id.as_deref(),
        Some("sha256:3ae523fc4f79094da2a298d84b6c5bdb60c2039fe16f7e4c6b317ba07e4f78ca")
    );
    assert_eq!(
        second.version_id.as_deref(),
        Some("sha256:2d968e05caff078d47e09670f7ade6067ffd3d4a9e19aaa350c7cf7247534bb6")
    );
    assert_ne!(first.version_id, second.version_id);
}

#[tokio::test]
async fn storage_adapter_treats_blank_provider_version_as_versionless() {
    let store = Arc::new(BlankVersionDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store, "provider-kb", "kb-bucket", "tenant");

    let object_ref = adapter
        .put_object(
            PutKnowledgeObjectRequest::text("okf/log.md", "bundle_log", "# Log", None)
                .with_space_uuid("space"),
        )
        .await
        .unwrap();

    assert_eq!(
        object_ref.version_id.as_deref(),
        Some("sha256:d92b6f58e6ce298267202e148cedb2a48c2b73afd0134e1ac5acab957a5f1195")
    );
}

#[tokio::test]
async fn storage_adapter_accepts_new_source_version_for_existing_logical_path() {
    let store = Arc::new(VersionlessDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store, "provider-kb", "kb-bucket", "tenant");

    let first = adapter
        .put_object(
            PutKnowledgeObjectRequest::text(
                "sources/raw/guides/install.md",
                "raw_source",
                "# Install v1",
                None,
            )
            .with_space_uuid("space"),
        )
        .await
        .unwrap();
    let second = adapter
        .put_object(
            PutKnowledgeObjectRequest::text(
                "sources/raw/guides/install.md",
                "raw_source",
                "# Install v2",
                None,
            )
            .with_space_uuid("space"),
        )
        .await
        .unwrap();

    assert_eq!(first.logical_path, second.logical_path);
    assert_ne!(first.version_id, second.version_id);
    assert_eq!(
        adapter.get_object_text(&second).await.unwrap(),
        "# Install v2"
    );
}

#[tokio::test]
async fn adapter_rejects_unsafe_managed_logical_paths_before_drive_write() {
    let store = Arc::new(FakeDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store.clone(), "provider-kb", "kb-bucket", "tenant");

    let error = adapter
        .put_object(
            PutKnowledgeObjectRequest::text("../escape.md", "bundle_index", "# Escape", None)
                .with_space_uuid("space"),
        )
        .await
        .unwrap_err();

    assert!(matches!(error, KnowledgeStorageError::InvalidRequest(_)));
    assert!(store.objects.lock().unwrap().is_empty());
}

#[tokio::test]
async fn adapter_reads_empty_text_object_without_requesting_invalid_range() {
    let store = Arc::new(FakeDriveObjectStore::default());
    let adapter =
        KnowledgebaseDriveStorageAdapter::new(store.clone(), "provider-kb", "kb-bucket", "tenant");

    let object_ref = adapter
        .put_object(
            PutKnowledgeObjectRequest::text("okf/empty.md", "concept_markdown", "", None)
                .with_space_uuid("space"),
        )
        .await
        .unwrap();

    assert_eq!(adapter.get_object_text(&object_ref).await.unwrap(), "");
    assert_eq!(store.read_count(), 0);
}

#[tokio::test]
async fn workspace_adapter_creates_browser_visible_drive_nodes_and_file_object_bindings() {
    initialize_knowledge_workspace("tenant-001", "kb-drv-kb-001", 42).await;
}

#[tokio::test]
async fn workspace_adapter_is_idempotent_for_repeated_initialization() {
    initialize_knowledge_workspace("tenant-001", "kb-drv-kb-001", 42).await;
}

#[tokio::test]
async fn node_tree_adapter_resolves_paths_and_pages_children_from_drive_nodes() {
    initialize_knowledge_workspace("tenant-001", "kb-drv-kb-001", 42).await;
}

#[derive(Default)]
struct FakeDriveObjectStore {
    objects: Mutex<HashMap<String, Vec<u8>>>,
    read_count: Mutex<usize>,
}

impl FakeDriveObjectStore {
    fn read_count(&self) -> usize {
        *self.read_count.lock().unwrap()
    }
}

#[async_trait]
impl DriveObjectStore for FakeDriveObjectStore {
    fn provider_kind(&self) -> DriveStorageProviderKind {
        DriveStorageProviderKind::LocalFilesystem
    }

    fn capabilities(&self) -> DriveStorageProviderCapabilities {
        DriveStorageProviderCapabilities::default_local_filesystem()
    }

    async fn put_object(
        &self,
        request: PutObjectRequest,
    ) -> Result<PutObjectResponse, DriveObjectStoreError> {
        self.objects
            .lock()
            .unwrap()
            .insert(request.locator.object_key.clone(), request.body);

        Ok(PutObjectResponse {
            locator: request.locator,
            etag: Some("etag".to_string()),
            version_id: Some("v1".to_string()),
        })
    }

    async fn head_object(
        &self,
        request: HeadObjectRequest,
    ) -> Result<HeadObjectResponse, DriveObjectStoreError> {
        let objects = self.objects.lock().unwrap();
        let body = objects.get(&request.locator.object_key).ok_or_else(|| {
            DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotFound, "missing")
        })?;

        Ok(HeadObjectResponse {
            locator: request.locator,
            content_length: body.len() as u64,
            content_type: Some("text/markdown; charset=utf-8".to_string()),
            etag: Some("etag".to_string()),
            version_id: Some("v1".to_string()),
            checksum_sha256_hex: None,
            metadata: Default::default(),
        })
    }

    async fn read_object_range(
        &self,
        request: ReadObjectRangeRequest,
    ) -> Result<(ReadObjectRangeResponse, Box<dyn DriveObjectChunkStream>), DriveObjectStoreError>
    {
        *self.read_count.lock().unwrap() += 1;
        let objects = self.objects.lock().unwrap();
        let body = objects.get(&request.locator.object_key).ok_or_else(|| {
            DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotFound, "missing")
        })?;
        if body.is_empty() && request.range.start_inclusive == 0 && request.range.end_inclusive == 0
        {
            return Err(DriveObjectStoreError::new(
                DriveObjectStoreErrorKind::InvalidRequest,
                "empty objects have no readable byte range",
            ));
        }

        Ok((
            ReadObjectRangeResponse {
                locator: request.locator,
                content_type: Some("text/markdown; charset=utf-8".to_string()),
                etag: Some("etag".to_string()),
                content_length: body.len() as u64,
            },
            Box::new(SingleChunkStream {
                next: Some(body.clone()),
            }),
        ))
    }

    async fn delete_object(
        &self,
        request: DeleteObjectRequest,
    ) -> Result<DeleteObjectResponse, DriveObjectStoreError> {
        let deleted = self
            .objects
            .lock()
            .unwrap()
            .remove(&request.locator.object_key)
            .is_some();
        Ok(DeleteObjectResponse {
            locator: request.locator,
            deleted,
        })
    }

    async fn head_bucket(
        &self,
        request: HeadBucketRequest,
    ) -> Result<HeadBucketResponse, DriveObjectStoreError> {
        Ok(HeadBucketResponse {
            bucket: request.bucket,
            exists: true,
        })
    }

    async fn list_buckets(
        &self,
        _request: ListBucketsRequest,
    ) -> Result<ListBucketsResponse, DriveObjectStoreError> {
        Ok(ListBucketsResponse { items: Vec::new() })
    }

    async fn create_bucket(
        &self,
        request: CreateBucketRequest,
    ) -> Result<CreateBucketResponse, DriveObjectStoreError> {
        Ok(CreateBucketResponse {
            bucket: request.bucket,
            created: false,
        })
    }

    async fn delete_bucket(
        &self,
        request: DeleteBucketRequest,
    ) -> Result<DeleteBucketResponse, DriveObjectStoreError> {
        Ok(DeleteBucketResponse {
            bucket: request.bucket,
            deleted: false,
        })
    }

    async fn list_objects(
        &self,
        request: ListObjectsRequest,
    ) -> Result<ListObjectsResponse, DriveObjectStoreError> {
        let prefix = request.prefix.clone().unwrap_or_default();
        let items = self
            .objects
            .lock()
            .unwrap()
            .iter()
            .filter(|(object_key, _)| object_key.starts_with(&prefix))
            .take(request.max_keys as usize)
            .map(|(object_key, body)| ListedObject {
                object_key: object_key.clone(),
                content_length: body.len() as u64,
                etag: Some("etag".to_string()),
                storage_class: None,
                last_modified_epoch_ms: None,
            })
            .collect();
        Ok(ListObjectsResponse {
            bucket: request.bucket,
            prefix: request.prefix,
            items,
            prefixes: Vec::new(),
            next_continuation_token: None,
            is_truncated: false,
        })
    }

    async fn copy_object(
        &self,
        request: CopyObjectRequest,
    ) -> Result<CopyObjectResponse, DriveObjectStoreError> {
        let body = self
            .objects
            .lock()
            .unwrap()
            .get(&request.source.object_key)
            .cloned()
            .ok_or_else(|| {
                DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotFound, "missing")
            })?;
        self.objects
            .lock()
            .unwrap()
            .insert(request.destination.object_key.clone(), body);
        Ok(CopyObjectResponse {
            locator: request.destination,
            etag: Some("etag".to_string()),
            version_id: Some("v1".to_string()),
        })
    }

    async fn create_multipart_upload(
        &self,
        request: CreateMultipartUploadRequest,
    ) -> Result<CreateMultipartUploadResponse, DriveObjectStoreError> {
        Err(not_supported(request.locator))
    }

    async fn presign_upload_part(
        &self,
        _request: PresignUploadPartRequest,
    ) -> Result<PresignedUploadPartResponse, DriveObjectStoreError> {
        Err(not_supported_message())
    }

    async fn complete_multipart_upload(
        &self,
        request: CompleteMultipartUploadRequest,
    ) -> Result<CompleteMultipartUploadResponse, DriveObjectStoreError> {
        Err(not_supported(request.locator))
    }

    async fn abort_multipart_upload(
        &self,
        _request: AbortMultipartUploadRequest,
    ) -> Result<(), DriveObjectStoreError> {
        Err(not_supported_message())
    }

    async fn presign_download(
        &self,
        _request: PresignDownloadRequest,
    ) -> Result<PresignedDownloadResponse, DriveObjectStoreError> {
        Err(not_supported_message())
    }
}

struct SingleChunkStream {
    next: Option<Vec<u8>>,
}

#[async_trait]
impl DriveObjectChunkStream for SingleChunkStream {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, DriveObjectStoreError> {
        Ok(self.next.take())
    }
}

fn not_supported(_locator: DriveObjectLocator) -> DriveObjectStoreError {
    not_supported_message()
}

fn not_supported_message() -> DriveObjectStoreError {
    DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotSupported, "not supported")
}

#[derive(Default)]
struct VersionlessDriveObjectStore {
    objects: Mutex<HashMap<String, Vec<u8>>>,
}

#[async_trait]
impl DriveObjectStore for VersionlessDriveObjectStore {
    fn provider_kind(&self) -> DriveStorageProviderKind {
        DriveStorageProviderKind::LocalFilesystem
    }

    fn capabilities(&self) -> DriveStorageProviderCapabilities {
        DriveStorageProviderCapabilities::default_local_filesystem()
    }

    async fn put_object(
        &self,
        request: PutObjectRequest,
    ) -> Result<PutObjectResponse, DriveObjectStoreError> {
        self.objects
            .lock()
            .unwrap()
            .insert(request.locator.object_key.clone(), request.body);

        Ok(PutObjectResponse {
            locator: request.locator,
            etag: None,
            version_id: None,
        })
    }

    async fn head_object(
        &self,
        request: HeadObjectRequest,
    ) -> Result<HeadObjectResponse, DriveObjectStoreError> {
        let objects = self.objects.lock().unwrap();
        let body = objects.get(&request.locator.object_key).ok_or_else(|| {
            DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotFound, "missing")
        })?;

        Ok(HeadObjectResponse {
            locator: request.locator,
            content_length: body.len() as u64,
            content_type: Some("text/markdown; charset=utf-8".to_string()),
            etag: None,
            version_id: None,
            checksum_sha256_hex: None,
            metadata: Default::default(),
        })
    }

    async fn read_object_range(
        &self,
        request: ReadObjectRangeRequest,
    ) -> Result<(ReadObjectRangeResponse, Box<dyn DriveObjectChunkStream>), DriveObjectStoreError>
    {
        let objects = self.objects.lock().unwrap();
        let body = objects.get(&request.locator.object_key).ok_or_else(|| {
            DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotFound, "missing")
        })?;

        Ok((
            ReadObjectRangeResponse {
                locator: request.locator,
                content_type: Some("text/markdown; charset=utf-8".to_string()),
                etag: None,
                content_length: body.len() as u64,
            },
            Box::new(SingleChunkStream {
                next: Some(body.clone()),
            }),
        ))
    }

    async fn delete_object(
        &self,
        request: DeleteObjectRequest,
    ) -> Result<DeleteObjectResponse, DriveObjectStoreError> {
        let deleted = self
            .objects
            .lock()
            .unwrap()
            .remove(&request.locator.object_key)
            .is_some();
        Ok(DeleteObjectResponse {
            locator: request.locator,
            deleted,
        })
    }

    async fn head_bucket(
        &self,
        request: HeadBucketRequest,
    ) -> Result<HeadBucketResponse, DriveObjectStoreError> {
        Ok(HeadBucketResponse {
            bucket: request.bucket,
            exists: true,
        })
    }

    async fn list_buckets(
        &self,
        _request: ListBucketsRequest,
    ) -> Result<ListBucketsResponse, DriveObjectStoreError> {
        Ok(ListBucketsResponse { items: Vec::new() })
    }

    async fn create_bucket(
        &self,
        request: CreateBucketRequest,
    ) -> Result<CreateBucketResponse, DriveObjectStoreError> {
        Ok(CreateBucketResponse {
            bucket: request.bucket,
            created: false,
        })
    }

    async fn delete_bucket(
        &self,
        request: DeleteBucketRequest,
    ) -> Result<DeleteBucketResponse, DriveObjectStoreError> {
        Ok(DeleteBucketResponse {
            bucket: request.bucket,
            deleted: false,
        })
    }

    async fn list_objects(
        &self,
        request: ListObjectsRequest,
    ) -> Result<ListObjectsResponse, DriveObjectStoreError> {
        let prefix = request.prefix.clone().unwrap_or_default();
        let items = self
            .objects
            .lock()
            .unwrap()
            .iter()
            .filter(|(object_key, _)| object_key.starts_with(&prefix))
            .take(request.max_keys as usize)
            .map(|(object_key, body)| ListedObject {
                object_key: object_key.clone(),
                content_length: body.len() as u64,
                etag: None,
                storage_class: None,
                last_modified_epoch_ms: None,
            })
            .collect();
        Ok(ListObjectsResponse {
            bucket: request.bucket,
            prefix: request.prefix,
            items,
            prefixes: Vec::new(),
            next_continuation_token: None,
            is_truncated: false,
        })
    }

    async fn copy_object(
        &self,
        request: CopyObjectRequest,
    ) -> Result<CopyObjectResponse, DriveObjectStoreError> {
        let body = self
            .objects
            .lock()
            .unwrap()
            .get(&request.source.object_key)
            .cloned()
            .ok_or_else(|| {
                DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotFound, "missing")
            })?;
        self.objects
            .lock()
            .unwrap()
            .insert(request.destination.object_key.clone(), body);
        Ok(CopyObjectResponse {
            locator: request.destination,
            etag: None,
            version_id: None,
        })
    }

    async fn create_multipart_upload(
        &self,
        request: CreateMultipartUploadRequest,
    ) -> Result<CreateMultipartUploadResponse, DriveObjectStoreError> {
        Err(not_supported(request.locator))
    }

    async fn presign_upload_part(
        &self,
        _request: PresignUploadPartRequest,
    ) -> Result<PresignedUploadPartResponse, DriveObjectStoreError> {
        Err(not_supported_message())
    }

    async fn complete_multipart_upload(
        &self,
        request: CompleteMultipartUploadRequest,
    ) -> Result<CompleteMultipartUploadResponse, DriveObjectStoreError> {
        Err(not_supported(request.locator))
    }

    async fn abort_multipart_upload(
        &self,
        _request: AbortMultipartUploadRequest,
    ) -> Result<(), DriveObjectStoreError> {
        Err(not_supported_message())
    }

    async fn presign_download(
        &self,
        _request: PresignDownloadRequest,
    ) -> Result<PresignedDownloadResponse, DriveObjectStoreError> {
        Err(not_supported_message())
    }
}

#[derive(Default)]
struct BlankVersionDriveObjectStore {
    objects: Mutex<HashMap<String, Vec<u8>>>,
}

#[async_trait]
impl DriveObjectStore for BlankVersionDriveObjectStore {
    fn provider_kind(&self) -> DriveStorageProviderKind {
        DriveStorageProviderKind::LocalFilesystem
    }

    fn capabilities(&self) -> DriveStorageProviderCapabilities {
        DriveStorageProviderCapabilities::default_local_filesystem()
    }

    async fn put_object(
        &self,
        request: PutObjectRequest,
    ) -> Result<PutObjectResponse, DriveObjectStoreError> {
        self.objects
            .lock()
            .unwrap()
            .insert(request.locator.object_key.clone(), request.body);

        Ok(PutObjectResponse {
            locator: request.locator,
            etag: None,
            version_id: Some("   ".to_string()),
        })
    }

    async fn head_object(
        &self,
        request: HeadObjectRequest,
    ) -> Result<HeadObjectResponse, DriveObjectStoreError> {
        let objects = self.objects.lock().unwrap();
        let body = objects.get(&request.locator.object_key).ok_or_else(|| {
            DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotFound, "missing")
        })?;

        Ok(HeadObjectResponse {
            locator: request.locator,
            content_length: body.len() as u64,
            content_type: Some("text/markdown; charset=utf-8".to_string()),
            etag: None,
            version_id: Some(String::new()),
            checksum_sha256_hex: Some(sdkwork_utils_rust::sha256_hash(body)),
            metadata: Default::default(),
        })
    }

    async fn read_object_range(
        &self,
        request: ReadObjectRangeRequest,
    ) -> Result<(ReadObjectRangeResponse, Box<dyn DriveObjectChunkStream>), DriveObjectStoreError>
    {
        let objects = self.objects.lock().unwrap();
        let body = objects.get(&request.locator.object_key).ok_or_else(|| {
            DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotFound, "missing")
        })?;

        Ok((
            ReadObjectRangeResponse {
                locator: request.locator,
                content_type: Some("text/markdown; charset=utf-8".to_string()),
                etag: None,
                content_length: body.len() as u64,
            },
            Box::new(SingleChunkStream {
                next: Some(body.clone()),
            }),
        ))
    }

    async fn delete_object(
        &self,
        request: DeleteObjectRequest,
    ) -> Result<DeleteObjectResponse, DriveObjectStoreError> {
        let deleted = self
            .objects
            .lock()
            .unwrap()
            .remove(&request.locator.object_key)
            .is_some();
        Ok(DeleteObjectResponse {
            locator: request.locator,
            deleted,
        })
    }

    async fn head_bucket(
        &self,
        request: HeadBucketRequest,
    ) -> Result<HeadBucketResponse, DriveObjectStoreError> {
        Ok(HeadBucketResponse {
            bucket: request.bucket,
            exists: true,
        })
    }

    async fn list_buckets(
        &self,
        _request: ListBucketsRequest,
    ) -> Result<ListBucketsResponse, DriveObjectStoreError> {
        Ok(ListBucketsResponse { items: Vec::new() })
    }

    async fn create_bucket(
        &self,
        request: CreateBucketRequest,
    ) -> Result<CreateBucketResponse, DriveObjectStoreError> {
        Ok(CreateBucketResponse {
            bucket: request.bucket,
            created: false,
        })
    }

    async fn delete_bucket(
        &self,
        request: DeleteBucketRequest,
    ) -> Result<DeleteBucketResponse, DriveObjectStoreError> {
        Ok(DeleteBucketResponse {
            bucket: request.bucket,
            deleted: false,
        })
    }

    async fn list_objects(
        &self,
        request: ListObjectsRequest,
    ) -> Result<ListObjectsResponse, DriveObjectStoreError> {
        let prefix = request.prefix.clone().unwrap_or_default();
        let items = self
            .objects
            .lock()
            .unwrap()
            .iter()
            .filter(|(object_key, _)| object_key.starts_with(&prefix))
            .take(request.max_keys as usize)
            .map(|(object_key, body)| ListedObject {
                object_key: object_key.clone(),
                content_length: body.len() as u64,
                etag: None,
                storage_class: None,
                last_modified_epoch_ms: None,
            })
            .collect();
        Ok(ListObjectsResponse {
            bucket: request.bucket,
            prefix: request.prefix,
            items,
            prefixes: Vec::new(),
            next_continuation_token: None,
            is_truncated: false,
        })
    }

    async fn copy_object(
        &self,
        request: CopyObjectRequest,
    ) -> Result<CopyObjectResponse, DriveObjectStoreError> {
        let body = self
            .objects
            .lock()
            .unwrap()
            .get(&request.source.object_key)
            .cloned()
            .ok_or_else(|| {
                DriveObjectStoreError::new(DriveObjectStoreErrorKind::NotFound, "missing")
            })?;
        self.objects
            .lock()
            .unwrap()
            .insert(request.destination.object_key.clone(), body);
        Ok(CopyObjectResponse {
            locator: request.destination,
            etag: None,
            version_id: Some(String::new()),
        })
    }

    async fn create_multipart_upload(
        &self,
        request: CreateMultipartUploadRequest,
    ) -> Result<CreateMultipartUploadResponse, DriveObjectStoreError> {
        Err(not_supported(request.locator))
    }

    async fn presign_upload_part(
        &self,
        _request: PresignUploadPartRequest,
    ) -> Result<PresignedUploadPartResponse, DriveObjectStoreError> {
        Err(not_supported_message())
    }

    async fn complete_multipart_upload(
        &self,
        request: CompleteMultipartUploadRequest,
    ) -> Result<CompleteMultipartUploadResponse, DriveObjectStoreError> {
        Err(not_supported(request.locator))
    }

    async fn abort_multipart_upload(
        &self,
        _request: AbortMultipartUploadRequest,
    ) -> Result<(), DriveObjectStoreError> {
        Err(not_supported_message())
    }

    async fn presign_download(
        &self,
        _request: PresignDownloadRequest,
    ) -> Result<PresignedDownloadResponse, DriveObjectStoreError> {
        Err(not_supported_message())
    }
}

async fn postgres_drive_pool() -> Option<(
    sqlx::PgPool,
    sdkwork_drive_test_support::PostgresTestDatabaseGuard,
)> {
    sdkwork_drive_test_support::postgres_test_database().await
}

async fn initialize_knowledge_workspace(tenant_id: &str, drive_space_id: &str, creator: u64) {
    let Some((pool, _database_guard)) = postgres_drive_pool().await else { return; };
    seed_drive_space(&pool, tenant_id, drive_space_id).await;
    let creator = creator.to_string();
    let resource_id = drive_space_id.strip_prefix("kb-").unwrap_or(drive_space_id).to_string();
    let adapter = KnowledgebaseDriveWorkspaceAdapter::new(pool.clone(), tenant_id, creator.clone());
    let native = sdkwork_drive_workspace_service::application::workspace_service::SqlDriveWorkspaceService::new(pool.clone());
    native.ensure_nodes(sdkwork_drive_workspace_service::application::workspace_service::EnsureDriveWorkspaceNodesCommand {
        tenant_id: tenant_id.to_string(), space_id: drive_space_id.to_string(), operator_id: "system".to_string(),
        nodes: vec![sdkwork_drive_workspace_service::application::workspace_service::EnsureDriveWorkspaceNode::folder("workspace")],
    }).await.unwrap();
    let anchor = sqlx::query_scalar::<_, String>(
        "SELECT id FROM dr_drive_node WHERE tenant_id=$1 AND space_id=$2 AND parent_node_id IS NULL AND lifecycle_status='active'",
    ).bind(tenant_id).bind(drive_space_id).fetch_one(&pool).await.unwrap();
    let permission = sdkwork_drive_workspace_service::application::permission_service::SqlDrivePermissionService::new(pool.clone());
    use sdkwork_drive_workspace_service::ports::permission_store::DrivePermissionStore as _;
    permission.grant_node_permission(sdkwork_drive_workspace_service::ports::permission_store::GrantDriveNodePermissionCommand {
        tenant_id: tenant_id.to_string(), node_id: anchor.clone(), subject_type: "user".to_string(), subject_id: creator.clone(), role: "owner".to_string(), operator_id: creator.clone(),
    }).await.unwrap();
    // This native material-write abstraction requires an existing active,
    // canonical knowledge root scope. The web-space bootstrap owns its raw
    // scope; the transport-free adapter fixture supplies that already-created
    // scope with the authenticated creator.
    sqlx::query(
        "INSERT INTO dr_drive_root_scope_subscription (
           id, uuid, tenant_id, space_id, consumer_kind, consumer_resource_id,
           root_node_id, scope_status, version, created_by, updated_by
         ) VALUES ($1, $2, $3, $4, 'knowledgebase_raw', $5, $6, 'active', 1, $7, $7)",
    ).bind(format!("scope-{drive_space_id}")).bind(format!("scope-uuid-{drive_space_id}"))
    .bind(tenant_id).bind(drive_space_id).bind(&resource_id)
    .bind(&anchor).bind(&creator)
    .execute(&pool).await.unwrap();
    adapter.ensure_creator_anchor(drive_space_id, creator.parse().unwrap()).await.unwrap();
    let request = EnsureKnowledgeDriveNodesRequest {
        drive_space_id: drive_space_id.to_string(),
        nodes: vec![folder_node("okf"), folder_node("okf/schema"), file_node("okf/schema/AGENTS.md", "provider-kb", "kb-bucket", "knowledge/space/okf/schema/AGENTS.md", 64)],
    };
    adapter.ensure_nodes(request.clone()).await.unwrap();
    adapter.ensure_nodes(request).await.unwrap();
    let tree = KnowledgebaseDriveNodeTreeAdapter::for_drive_space(pool.clone(), tenant_id, drive_space_id);
    let schema = tree.resolve_path(ResolveKnowledgeDriveNodePathRequest {
        drive_space_id: drive_space_id.to_string(), logical_path: "okf/schema".to_string(), required_subject_id: Some(creator.clone()),
    }).await.unwrap().unwrap();
    let page = tree.list_children(ListKnowledgeDriveNodeChildrenRequest {
        drive_space_id: drive_space_id.to_string(), parent_drive_node_id: Some(schema.drive_node_id),
        required_subject_id: Some(creator.clone()), cursor: None, page_size: 200,
    }).await.unwrap();
    assert_eq!(page.nodes.len(), 1);
    assert_eq!(page.nodes[0].name, "AGENTS.md");
    assert_eq!(page.nodes[0].size_bytes, Some(64));
    assert_eq!(page.nodes[0].content_type.as_deref(), Some("text/markdown"));
    let okf = tree.resolve_path(ResolveKnowledgeDriveNodePathRequest {
        drive_space_id: drive_space_id.to_string(), logical_path: "okf".to_string(),
        required_subject_id: Some(creator.clone()),
    }).await.unwrap().unwrap();
    let index = tree.list_children(ListKnowledgeDriveNodeChildrenRequest {
        drive_space_id: drive_space_id.to_string(), parent_drive_node_id: Some(okf.drive_node_id),
        required_subject_id: Some(creator.clone()), cursor: None, page_size: 200,
    }).await.unwrap();
    assert_eq!(index.nodes.len(), 1);
    assert_eq!(index.nodes[0].name, "schema");
    assert_eq!(index.nodes[0].kind, DriveNodeKind::Folder);
    assert!(tree.resolve_path(ResolveKnowledgeDriveNodePathRequest {
        drive_space_id: drive_space_id.to_string(), logical_path: "okf".to_string(), required_subject_id: Some("999".to_string()),
    }).await.is_err());
}

async fn seed_drive_space(pool: &sqlx::PgPool, tenant_id: &str, drive_space_id: &str) {
    let knowledge_space_uuid = drive_space_id
        .strip_prefix("kb-")
        .unwrap_or(drive_space_id)
        .to_string();
    seed_storage_provider(pool, "provider-kb", "kb-bucket").await;
    let binding = KnowledgebaseDriveSpaceProvisionerAdapter::new(pool.clone())
        .create_knowledge_drive_space(CreateKnowledgeDriveSpaceRequest {
            tenant_id: tenant_id.to_string(),
            knowledge_space_id: 1,
            knowledge_space_uuid: knowledge_space_uuid.clone(),
            display_name: "Knowledge".to_string(),
            owner_subject_type: "app".to_string(),
            owner_subject_id: format!("sdkwork-knowledgebase:{knowledge_space_uuid}"),
            operator_id: "system".to_string(),
        })
        .await
        .unwrap();
    assert_eq!(binding.drive_space_id, drive_space_id);
    let _ = knowledge_space_uuid;
}

async fn seed_storage_provider(pool: &sqlx::PgPool, provider_id: &str, bucket: &str) {
    sqlx::query(
        "INSERT INTO dr_drive_storage_provider (
            id, provider_kind, name, endpoint_url, region, bucket, path_style,
            strict_tls, credential_ref, server_side_encryption_mode, default_storage_class,
            status, version, created_by, updated_by
        ) VALUES (
            $1, 's3_compatible', $1, 'https://s3.example.com', 'us-east-1',
            $2, TRUE, TRUE, 'plain:test-access:test-secret', NULL, NULL,
            'active', 1, 'test', 'test'
        )",
    )
    .bind(provider_id)
    .bind(bucket)
    .execute(pool)
    .await
    .expect("seed storage provider should succeed");
}

fn folder_node(logical_path: &str) -> EnsureKnowledgeDriveNodeRequest {
    EnsureKnowledgeDriveNodeRequest {
        logical_path: logical_path.to_string(),
        kind: EnsureKnowledgeDriveNodeKind::Folder,
        object_ref: None,
    }
}

fn file_node(
    logical_path: &str,
    storage_provider_id: &str,
    bucket: &str,
    object_key: &str,
    size_bytes: u64,
) -> EnsureKnowledgeDriveNodeRequest {
    EnsureKnowledgeDriveNodeRequest {
        logical_path: logical_path.to_string(),
        kind: EnsureKnowledgeDriveNodeKind::File,
        object_ref: Some(
            sdkwork_intelligence_knowledgebase_service::ports::knowledge_drive_storage::KnowledgeObjectRef {
                storage_provider_id: storage_provider_id.to_string(),
                bucket: bucket.to_string(),
                object_key: object_key.to_string(),
                logical_path: logical_path.to_string(),
                object_role: "bundle_profile".to_string(),
                content_type: "text/markdown; charset=utf-8".to_string(),
                size_bytes,
                checksum_sha256_hex: Some(
                    "9cb34ab8b2d953ad722c1d727df449e0a216e4fe12f5433a3a945db596d792fb".to_string(),
                ),
                etag: None,
                version_id: None,
            },
        ),
    }
}
