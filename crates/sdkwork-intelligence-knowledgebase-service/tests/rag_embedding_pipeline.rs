use async_trait::async_trait;
use cloudrouter_open_sdk::SdkworkAiClient;
use sdkwork_intelligence_knowledgebase_service::embedding_retrieval_backend::CloudRouterEmbeddingRetrievalBackend;
use sdkwork_intelligence_knowledgebase_service::ingest::KnowledgePostIngestEmbeddingService;
use sdkwork_intelligence_knowledgebase_service::ingest::KnowledgePostIngestEmbeddingServiceError;
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_chunk_store::{
    KnowledgeChunkStore, KnowledgeChunkStoreError,
};
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_embedding_store::{
    ChunkEmbeddingUpsertRequest, KnowledgeEmbeddingStore, KnowledgeEmbeddingStoreError,
};
use sdkwork_intelligence_knowledgebase_service::ports::knowledge_retrieval_backend::{
    KnowledgeChunkSearchRequest, KnowledgeRetrievalBackend, KnowledgeRetrievalBackendError,
};
use sdkwork_knowledgebase_agent_provider::{
    CloudRouterEmbeddingClient, DEFAULT_CLOUDROUTER_EMBEDDING_MODEL_ID,
};
use sdkwork_knowledgebase_contract::rag::{
    KnowledgeIndex, KnowledgeRetrievalBinding, KnowledgeRetrievalMethod,
};
use std::sync::{Arc, Mutex};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const EMBEDDING_RESPONSE: &str = r#"{
  "data": [{"object": "embedding", "index": 0, "embedding": [0.25, 0.75]}],
  "model": "openai/text-embedding-3-small",
  "object": "list",
  "usage": {"prompt_tokens": 1, "total_tokens": 1}
}"#;

#[derive(Default)]
struct RecordingChunkStore {
    chunks: Vec<(u64, String)>,
}

#[async_trait]
impl KnowledgeChunkStore for RecordingChunkStore {
    async fn replace_version_chunks(
        &self,
        _document_version_id: u64,
        _chunks: Vec<
            sdkwork_intelligence_knowledgebase_service::ports::knowledge_chunk_store::CreateKnowledgeChunkRecord,
        >,
    ) -> Result<usize, KnowledgeChunkStoreError> {
        Err(KnowledgeChunkStoreError::Internal(
            "recording chunk store does not replace chunks".to_string(),
        ))
    }

    async fn list_chunk_ids_for_document_version(
        &self,
        _document_version_id: u64,
    ) -> Result<Vec<u64>, KnowledgeChunkStoreError> {
        Ok(self.chunks.iter().map(|(id, _)| *id).collect())
    }

    async fn list_chunk_texts_for_document_version(
        &self,
        _document_version_id: u64,
    ) -> Result<Vec<String>, KnowledgeChunkStoreError> {
        Ok(self.chunks.iter().map(|(_, text)| text.clone()).collect())
    }

    async fn list_chunk_id_content_for_document_version(
        &self,
        _document_version_id: u64,
    ) -> Result<Vec<(u64, String)>, KnowledgeChunkStoreError> {
        Ok(self.chunks.clone())
    }
}

#[derive(Default)]
struct RecordingEmbeddingStore {
    upserts: Mutex<Vec<ChunkEmbeddingUpsertRequest>>,
}

#[async_trait]
impl KnowledgeEmbeddingStore for RecordingEmbeddingStore {
    async fn upsert_chunk_embedding(
        &self,
        request: ChunkEmbeddingUpsertRequest,
    ) -> Result<(), KnowledgeEmbeddingStoreError> {
        self.upserts.lock().expect("embedding lock").push(request);
        Ok(())
    }

    async fn load_chunk_content(
        &self,
        _chunk_id: u64,
    ) -> Result<Option<String>, KnowledgeEmbeddingStoreError> {
        Ok(None)
    }

    async fn list_active_chunk_id_content_page(
        &self,
        _space_id: u64,
        _after_chunk_id: u64,
        _limit: u32,
    ) -> Result<Vec<(u64, String)>, KnowledgeEmbeddingStoreError> {
        Ok(Vec::new())
    }
}

fn index() -> KnowledgeIndex {
    KnowledgeIndex {
        index_id: 77,
        tenant_id: 100_001,
        space_id: 9,
        index_kind: "vector".to_string(),
        status: "active".to_string(),
    }
}

async fn embedding_client(server: &MockServer) -> CloudRouterEmbeddingClient {
    Mock::given(method("POST"))
        .and(path("/v1/embeddings"))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(EMBEDDING_RESPONSE, "application/json"),
        )
        .mount(server)
        .await;
    let client = sdk_client(server);
    CloudRouterEmbeddingClient::new(Arc::new(client))
}

fn sdk_client(server: &MockServer) -> SdkworkAiClient {
    let client = SdkworkAiClient::new_with_base_url(server.uri()).expect("embedding SDK client");
    client.set_header("X-Api-Key", "test-cloudrouter-key");
    client
}

#[tokio::test]
async fn post_ingest_embedding_persists_vectors_for_every_chunk() {
    let server = MockServer::start().await;
    let client = embedding_client(&server).await;
    let chunks = RecordingChunkStore {
        chunks: vec![
            (11, "Refunds are issued within five business days.".to_string()),
            (12, "Contact support for enterprise renewal questions.".to_string()),
        ],
    };
    let embeddings = RecordingEmbeddingStore::default();
    let service = KnowledgePostIngestEmbeddingService::new(&chunks, &embeddings, client);

    let embedded = service
        .embed_document_version(100_001, &index(), 501)
        .await
        .expect("post-ingest embedding succeeds");

    assert_eq!(embedded, 2);
    let upserts = embeddings.upserts.lock().expect("embedding lock");
    assert_eq!(upserts.len(), 2);
    assert_eq!(upserts[0].tenant_id, 100_001);
    assert_eq!(upserts[0].index_id, 77);
    assert_eq!(upserts[0].chunk_id, 11);
    assert_eq!(upserts[1].chunk_id, 12);
    for request in upserts.iter() {
        assert_eq!(request.vector, vec![0.25, 0.75]);
        assert_eq!(request.provider_id, None);
        assert_eq!(request.model, None);
    }
    let received = server.received_requests().await.expect("embedding requests");
    assert_eq!(received.len(), 2);
    for request in received {
        let body: serde_json::Value =
            serde_json::from_slice(&request.body).expect("embedding request JSON");
        assert_eq!(body["model"], DEFAULT_CLOUDROUTER_EMBEDDING_MODEL_ID);
        assert!(body["input"].is_string());
    }
    server.verify().await;
}

#[tokio::test]
async fn post_ingest_embedding_rejects_zero_identifiers_without_calling_the_provider() {
    let server = MockServer::start().await;
    let client = CloudRouterEmbeddingClient::new(Arc::new(sdk_client(&server)));
    let chunks = RecordingChunkStore::default();
    let embeddings = RecordingEmbeddingStore::default();
    let service = KnowledgePostIngestEmbeddingService::new(&chunks, &embeddings, client);

    let error = service
        .embed_document_version(0, &index(), 501)
        .await
        .expect_err("zero tenant must be rejected");
    assert!(matches!(
        error,
        KnowledgePostIngestEmbeddingServiceError::InvalidRequest(_)
    ));
    assert!(server.received_requests().await.expect("requests").is_empty());
}

#[derive(Clone, Default)]
struct RecordingRetrievalBackend {
    requests: Arc<Mutex<Vec<KnowledgeChunkSearchRequest>>>,
}

#[async_trait]
impl KnowledgeRetrievalBackend for RecordingRetrievalBackend {
    async fn search_chunks(
        &self,
        request: KnowledgeChunkSearchRequest,
    ) -> Result<
        Vec<
            sdkwork_intelligence_knowledgebase_service::ports::knowledge_retrieval_backend::KnowledgeChunkSearchHit,
        >,
        KnowledgeRetrievalBackendError,
    > {
        self.requests.lock().expect("retrieval lock").push(request);
        Ok(Vec::new())
    }
}

fn retrieval_request(method: KnowledgeRetrievalMethod) -> KnowledgeChunkSearchRequest {
    KnowledgeChunkSearchRequest {
        tenant_id: 100_001,
        query: "how do refunds work".to_string(),
        binding: KnowledgeRetrievalBinding {
            space_id: 9,
            source_filter: None,
            document_filter: None,
            priority: 0,
            top_k: Some(5),
            min_score: None,
        },
        method,
        top_k: 5,
        query_embedding: None,
    }
}

#[tokio::test]
async fn hybrid_retrieval_embeds_the_query_before_searching_chunks() {
    let server = MockServer::start().await;
    let client = embedding_client(&server).await;
    let inner = RecordingRetrievalBackend::default();
    let backend = CloudRouterEmbeddingRetrievalBackend::new(Arc::new(inner.clone()), client);

    backend
        .search_chunks(retrieval_request(KnowledgeRetrievalMethod::Hybrid))
        .await
        .expect("hybrid search succeeds");

    let requests = inner.requests.lock().expect("retrieval lock");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].query_embedding, Some(vec![0.25, 0.75]));
    assert_eq!(
        server
            .received_requests()
            .await
            .expect("embedding requests")
            .len(),
        1
    );
    server.verify().await;
}

#[tokio::test]
async fn keyword_retrieval_skips_embedding_and_preserves_an_absent_query_vector() {
    let server = MockServer::start().await;
    let client = CloudRouterEmbeddingClient::new(Arc::new(sdk_client(&server)));
    let inner = RecordingRetrievalBackend::default();
    let backend = CloudRouterEmbeddingRetrievalBackend::new(Arc::new(inner.clone()), client);

    backend
        .search_chunks(retrieval_request(KnowledgeRetrievalMethod::Keyword))
        .await
        .expect("keyword search succeeds");

    let requests = inner.requests.lock().expect("retrieval lock");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].query_embedding, None);
    assert!(server.received_requests().await.expect("requests").is_empty());
}
