//! Haystack Hayhooks / Deepset Cloud HTTP client (adapter-local).

use reqwest::Method;
use sdkwork_knowledgebase_contract::knowledge_engine::{
    KnowledgeEngineDocument, KnowledgeEngineDocumentRef, KnowledgeEngineError,
    KnowledgeEngineSearchHit, KnowledgeEngineSearchResult,
};
use sdkwork_knowledgebase_provider_runtime::{
    ProviderExecutionContext, ProviderHttpRequest, ProviderOperation, ProviderRuntime,
};
use sdkwork_open_haystack::{
    deepset_cloud_pipeline_url, deepset_cloud_search_body, deepset_cloud_search_url,
    extract_haystack_documents, hayhooks_run_body, hayhooks_run_url, hayhooks_status_url,
    HaystackDocumentRecord,
};
use serde_json::Value;

use crate::config::{HaystackConnectorConfig, HaystackDeploymentMode};
use crate::HAYSTACK_IMPLEMENTATION_ID;

#[derive(Clone)]
pub struct HaystackApiClient {
    config: HaystackConnectorConfig,
    http: ProviderRuntime,
}

impl HaystackApiClient {
    pub fn new(config: HaystackConnectorConfig) -> Result<Self, KnowledgeEngineError> {
        let http = ProviderRuntime::for_base_url_with_private_targets(
            &config.base_url,
            config.allow_private_network,
        )
        .map_err(KnowledgeEngineError::from)?;
        Ok(Self { config, http })
    }

    fn health_context(&self) -> ProviderExecutionContext {
        ProviderExecutionContext::for_system_health(HAYSTACK_IMPLEMENTATION_ID)
    }

    pub async fn connector_health(
        &self,
        workspace: Option<&str>,
        pipeline: &str,
    ) -> Result<(), KnowledgeEngineError> {
        let url = match self.config.deployment_mode {
            HaystackDeploymentMode::Hayhooks => hayhooks_status_url(&self.config.base_url),
            HaystackDeploymentMode::DeepsetCloud => {
                let workspace = workspace.ok_or_else(|| {
                    KnowledgeEngineError::Validation(
                        "Haystack cloud health requires workspace name".to_string(),
                    )
                })?;
                deepset_cloud_pipeline_url(&self.config.base_url, workspace, pipeline)
                    .map_err(KnowledgeEngineError::Validation)?
            }
        };

        let request = ProviderHttpRequest::new(ProviderOperation::Health, Method::GET, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.config.api_key.as_ref().map(|value| value.as_str()))
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        self.http
            .execute(&self.health_context(), request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        Ok(())
    }

    pub async fn search(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        workspace: Option<&str>,
        pipeline: &str,
        query: &str,
        top_k: u32,
    ) -> Result<KnowledgeEngineSearchResult, KnowledgeEngineError> {
        let payload = match self.config.deployment_mode {
            HaystackDeploymentMode::Hayhooks => {
                self.run_hayhooks_pipeline(context, pipeline, query).await?
            }
            HaystackDeploymentMode::DeepsetCloud => {
                self.run_deepset_search(context, workspace, pipeline, query, top_k)
                    .await?
            }
        };

        let mut documents = extract_haystack_documents(&payload);
        documents.truncate(top_k as usize);
        let hits = documents
            .into_iter()
            .map(|document| map_record_to_hit(space_id, document))
            .collect();

        Ok(KnowledgeEngineSearchResult {
            implementation_id: HAYSTACK_IMPLEMENTATION_ID.to_string(),
            hits,
        })
    }

    pub async fn read_document(
        &self,
        context: &ProviderExecutionContext,
        space_id: u64,
        workspace: Option<&str>,
        pipeline: &str,
        document_hint: &str,
        chunk_id: &str,
    ) -> Result<KnowledgeEngineDocument, KnowledgeEngineError> {
        let search = self
            .search(context, space_id, workspace, pipeline, document_hint, 25)
            .await?;

        let hit = search
            .hits
            .into_iter()
            .find(|candidate| {
                let local = candidate
                    .document
                    .document_id
                    .split_once('/')
                    .map(|(_, rest)| rest)
                    .unwrap_or(candidate.document.document_id.as_str());
                local
                    .split_once('#')
                    .is_some_and(|(title, id)| title == document_hint && id == chunk_id)
            })
            .ok_or_else(|| {
                KnowledgeEngineError::NotFound(format!(
                    "haystack document not found in pipeline={pipeline} chunk_id={chunk_id}"
                ))
            })?;

        Ok(KnowledgeEngineDocument {
            document_id: hit
                .document
                .document_id
                .split_once('/')
                .map(|(_, rest)| rest.to_string())
                .unwrap_or_else(|| format!("{document_hint}#{chunk_id}")),
            title: hit.document.title,
            content: hit.snippet,
            source_uri: hit.document.source_uri,
        })
    }

    async fn run_hayhooks_pipeline(
        &self,
        context: &ProviderExecutionContext,
        pipeline: &str,
        query: &str,
    ) -> Result<Value, KnowledgeEngineError> {
        let url = hayhooks_run_url(&self.config.base_url, pipeline)
            .map_err(KnowledgeEngineError::Validation)?;
        let body = hayhooks_run_body(&self.config.query_field, query);

        let request = ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.config.api_key.as_ref().map(|value| value.as_str()))
            .map_err(KnowledgeEngineError::from)?
            .json(&body)
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        response.json().map_err(KnowledgeEngineError::from)
    }

    async fn run_deepset_search(
        &self,
        context: &ProviderExecutionContext,
        workspace: Option<&str>,
        pipeline: &str,
        query: &str,
        top_k: u32,
    ) -> Result<Value, KnowledgeEngineError> {
        let workspace = workspace.ok_or_else(|| {
            KnowledgeEngineError::Validation(
                "Haystack cloud search requires workspace name".to_string(),
            )
        })?;
        let url = deepset_cloud_search_url(&self.config.base_url, workspace, pipeline)
            .map_err(KnowledgeEngineError::Validation)?;
        let request = ProviderHttpRequest::new(ProviderOperation::Search, Method::POST, url)
            .map_err(KnowledgeEngineError::from)?
            .optional_bearer_auth(self.config.api_key.as_ref().map(|value| value.as_str()))
            .map_err(KnowledgeEngineError::from)?
            .json(&deepset_cloud_search_body(query, top_k))
            .map_err(KnowledgeEngineError::from)?
            .idempotent(true);
        let response = self
            .http
            .execute(context, request)
            .await
            .map_err(KnowledgeEngineError::from)?;
        response.json().map_err(KnowledgeEngineError::from)
    }
}

fn map_record_to_hit(space_id: u64, record: HaystackDocumentRecord) -> KnowledgeEngineSearchHit {
    let local_document_id = format!("{}#{}", record.title, record.document_id);
    KnowledgeEngineSearchHit {
        document: KnowledgeEngineDocumentRef {
            document_id: format!("{space_id}/{local_document_id}"),
            title: record.title.clone(),
            source_uri: record.source_uri,
        },
        snippet: record.content,
        score: record.score,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn extracts_documents_from_hayhooks_wrapper_payload() {
        let payload = json!({
            "retriever": {
                "documents": [{
                    "id": "doc-1",
                    "content": "policy snippet",
                    "meta": {
                        "title": "Policy Doc",
                        "source": "file://policy.txt"
                    },
                    "score": 0.91
                }]
            }
        });
        let documents = extract_haystack_documents(&payload);

        assert_eq!(documents.len(), 1);
        assert_eq!(documents[0].document_id, "doc-1");
        assert_eq!(documents[0].title, "Policy Doc");
        assert_eq!(documents[0].content, "policy snippet");
    }

    #[test]
    fn extracts_documents_from_deepset_search_payload() {
        let payload = json!({
            "results": [{
                "documents": [{
                    "content": "cloud snippet",
                    "meta": { "title": "Cloud Doc" },
                    "id": "cloud-1"
                }]
            }]
        });
        let documents = extract_haystack_documents(&payload);

        assert_eq!(documents.len(), 1);
        assert_eq!(documents[0].title, "Cloud Doc");
    }
}
