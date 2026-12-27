use std::sync::Arc;

use axum::http::request::Parts;
use rmcp::model::{
    CallToolRequestParams, CallToolResult, ContentBlock, ErrorData, GetPromptRequestParams,
    GetPromptResult, JsonObject, ListPromptsResult, ListResourcesResult, ListToolsResult,
    PaginatedRequestParams, Prompt, PromptMessage, ReadResourceRequestParams, ReadResourceResult,
    Resource, ResourceContents, Role, ServerCapabilities, ServerInfo, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{RoleServer, ServerHandler};
use sdkwork_knowledgebase_contract::{
    KnowledgeContextPackRequest, KnowledgeIngestRequest, KnowledgeRetrievalBinding,
    KnowledgeRetrievalRequest,
};
use sdkwork_utils_rust::is_blank;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};

use crate::{KnowledgeMcpBackend, KnowledgeMcpBackendError, KnowledgeMcpRequestContext};

const CAPABILITIES_URI: &str = "sdkwork://knowledge/mcp/capabilities";
const KNOWLEDGE_PROMPT: &str = "knowledge.grounded_answer";
const MCP_USE_PERMISSION: &str = "knowledge.mcp.use";

const TOOL_SPACES_LIST: &str = "knowledge.spaces.list";
const TOOL_DOCUMENTS_LIST: &str = "knowledge.documents.list";
const TOOL_DOCUMENTS_READ: &str = "knowledge.documents.read";
const TOOL_SEARCH: &str = "knowledge.search";
const TOOL_CONTEXT_PACK: &str = "knowledge.context_pack";
const TOOL_INGEST: &str = "knowledge.documents.ingest";

const PERMISSION_SPACES_READ: &str = "knowledge.spaces.read";
const PERMISSION_DOCUMENTS_READ: &str = "knowledge.documents.read";
const PERMISSION_RETRIEVALS_WRITE: &str = "knowledge.retrievals.write";
const PERMISSION_CONTEXT_PACKS_WRITE: &str = "knowledge.context_packs.write";
const PERMISSION_INGESTS_WRITE: &str = "knowledge.ingests.write";

const SPACE_CATEGORY_DESCRIPTION: &str = "Knowledge space category code maintained in kb_space_category. Built-in defaults are general, news, article, blog, report, academic, copywriting, documentation, guide, faq, policy, note, novel, book, script, and poetry; custom categories created through the space-category API are also accepted.";

const TOOL_PERMISSIONS: &[(&str, &str)] = &[
    (TOOL_SPACES_LIST, PERMISSION_SPACES_READ),
    (TOOL_DOCUMENTS_LIST, PERMISSION_DOCUMENTS_READ),
    (TOOL_DOCUMENTS_READ, PERMISSION_DOCUMENTS_READ),
    (TOOL_SEARCH, PERMISSION_RETRIEVALS_WRITE),
    (TOOL_CONTEXT_PACK, PERMISSION_CONTEXT_PACKS_WRITE),
    (TOOL_INGEST, PERMISSION_INGESTS_WRITE),
];

/// MCP server exposing the provider-neutral Knowledgebase service.
#[derive(Clone)]
pub struct KnowledgeMcpService {
    backend: Arc<dyn KnowledgeMcpBackend>,
}

impl KnowledgeMcpService {
    pub fn new(backend: Arc<dyn KnowledgeMcpBackend>) -> Self {
        Self { backend }
    }

    fn permission_for_tool(name: &str) -> Option<&'static str> {
        TOOL_PERMISSIONS
            .iter()
            .find(|(tool, _)| *tool == name)
            .map(|(_, permission)| *permission)
    }

    fn tools_for(&self, context: Option<&KnowledgeMcpRequestContext>) -> Vec<Tool> {
        tool_definitions()
            .into_iter()
            .filter(|(_, permission)| context.is_some_and(|context| context.allows(permission)))
            .map(|(tool, _)| tool)
            .collect()
    }

    fn allowed_tool_names(&self, context: &KnowledgeMcpRequestContext) -> Vec<&'static str> {
        TOOL_PERMISSIONS
            .iter()
            .filter(|(_, permission)| context.allows(permission))
            .map(|(name, _)| *name)
            .collect()
    }
}

fn request_context(
    context: &RequestContext<RoleServer>,
) -> Result<KnowledgeMcpRequestContext, ErrorData> {
    let parts = context.extensions.get::<Parts>().ok_or_else(|| {
        ErrorData::invalid_request("MCP HTTP request context is unavailable", None)
    })?;
    parts
        .extensions
        .get::<KnowledgeMcpRequestContext>()
        .cloned()
        .ok_or_else(|| {
            ErrorData::invalid_request("authenticated MCP request context is required", None)
        })
}

fn schema(value: Value) -> JsonObject {
    serde_json::from_value(value).unwrap_or_default()
}

fn tool_definitions() -> Vec<(Tool, &'static str)> {
    vec![
        (
            Tool::new(
                TOOL_SPACES_LIST,
                "List Knowledgebase spaces owned by the authenticated principal. The tenant, organization, and space ACLs are resolved by the server. Requires knowledge.spaces.read.",
                schema(json!({
                    "type": "object",
                    "properties": {
                        "cursor": { "type": "string", "description": "Opaque cursor from a previous page." },
                        "pageSize": { "type": "integer", "minimum": 1, "maximum": 100, "description": "Maximum number of spaces to return." },
                        "category": { "type": "string", "description": format!("Optional category filter. {SPACE_CATEGORY_DESCRIPTION}") }
                    },
                    "additionalProperties": false
                })),
            ),
            PERMISSION_SPACES_READ,
        ),
        (
            Tool::new(
                TOOL_DOCUMENTS_LIST,
                "List documents in one accessible Knowledgebase space. Requires knowledge.documents.read.",
                schema(json!({
                    "type": "object",
                    "properties": {
                        "spaceId": { "type": ["string", "integer"], "description": "Knowledge space id, supplied as a decimal string." },
                        "cursor": { "type": "string", "description": "Opaque cursor from a previous page." },
                        "pageSize": { "type": "integer", "minimum": 1, "maximum": 100, "description": "Maximum number of documents to return." }
                    },
                    "required": ["spaceId"],
                    "additionalProperties": false
                })),
            ),
            PERMISSION_DOCUMENTS_READ,
        ),
        (
            Tool::new(
                TOOL_DOCUMENTS_READ,
                "Read the extracted content of one accessible Knowledgebase document. Requires knowledge.documents.read.",
                schema(json!({
                    "type": "object",
                    "properties": {
                        "documentId": { "type": ["string", "integer"], "description": "Knowledge document id, supplied as a decimal string." }
                    },
                    "required": ["documentId"],
                    "additionalProperties": false
                })),
            ),
            PERMISSION_DOCUMENTS_READ,
        ),
        (
            Tool::new(
                TOOL_SEARCH,
                "Search one accessible Knowledgebase space and return cited fragments. The result is tenant and space scoped by the server. Requires knowledge.retrievals.write.",
                schema(json!({
                    "type": "object",
                    "properties": {
                        "spaceId": { "type": ["string", "integer"], "description": "Knowledge space id to search." },
                        "query": { "type": "string", "minLength": 1, "description": "Natural-language search query." },
                        "topK": { "type": "integer", "minimum": 1, "maximum": 50, "description": "Maximum number of fragments to return." },
                        "includeCitations": { "type": "boolean", "description": "Include document citations. Defaults to true." },
                        "includeTrace": { "type": "boolean", "description": "Include retrieval trace metadata. Defaults to false." }
                    },
                    "required": ["spaceId", "query"],
                    "additionalProperties": false
                })),
            ),
            PERMISSION_RETRIEVALS_WRITE,
        ),
        (
            Tool::new(
                TOOL_CONTEXT_PACK,
                "Build a token-bounded context pack with citations from one accessible Knowledgebase space. Requires knowledge.context_packs.write.",
                schema(json!({
                    "type": "object",
                    "properties": {
                        "spaceId": { "type": ["string", "integer"], "description": "Knowledge space id." },
                        "query": { "type": "string", "minLength": 1, "description": "Natural-language question or query." },
                        "contextBudgetTokens": { "type": "integer", "minimum": 128, "maximum": 32000, "description": "Maximum context budget. Defaults to 4000." },
                        "includeCitations": { "type": "boolean", "description": "Include citations. Defaults to true." }
                    },
                    "required": ["spaceId", "query"],
                    "additionalProperties": false
                })),
            ),
            PERMISSION_CONTEXT_PACKS_WRITE,
        ),
        (
            Tool::new(
                TOOL_INGEST,
                "Ingest Markdown text into one accessible Knowledgebase space. Provide spaceId explicitly, or provide category so the server selects the newest accessible space in that category. Category codes are maintained independently in the knowledge space category catalog; the built-in defaults are general, news, article, blog, report, academic, copywriting, documentation, guide, faq, policy, note, novel, book, script, and poetry, and custom categories are accepted. The server stores the source through the existing Drive-backed ingest pipeline and applies writer ACLs. Requires knowledge.ingests.write.",
                schema(json!({
                    "type": "object",
                    "properties": {
                        "spaceId": { "type": ["string", "integer"], "description": "Target Knowledge space id. When omitted, category selects the target space." },
                        "category": { "type": "string", "description": format!("Category maintained in kb_space_category used to select the target space when spaceId is omitted. {SPACE_CATEGORY_DESCRIPTION}") },
                        "title": { "type": "string", "minLength": 1, "description": "Document title." },
                        "payloadMarkdown": { "type": "string", "minLength": 1, "description": "Markdown content to ingest." },
                        "idempotencyKey": { "type": "string", "description": "Optional caller-provided idempotency key." },
                        "sourceUrl": { "type": "string", "description": "Optional original source URL." }
                    },
                    "required": ["title", "payloadMarkdown"],
                    "additionalProperties": false
                })),
            ),
            PERMISSION_INGESTS_WRITE,
        ),
    ]
}

fn resources() -> Vec<Resource> {
    vec![Resource::new(CAPABILITIES_URI, "knowledgebase-mcp-capabilities")
        .with_title("Knowledgebase MCP capabilities")
        .with_description(
            "Available Knowledgebase MCP tools, authorization requirements, and server guarantees.",
        )
        .with_mime_type("application/json")]
}

impl ServerHandler for KnowledgeMcpService {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
        .with_server_info(rmcp::model::Implementation::new(
            "sdkwork-knowledgebase-mcp-service",
            env!("CARGO_PKG_VERSION"),
        ))
        .with_instructions(
            "Use the Knowledgebase tools through the unified SDKWork Knowledgebase service. Tenant, organization, and space access are resolved by the server from the authenticated credential; never pass or assume them from client state. Read sdkwork://knowledge/mcp/capabilities for the current authorization scope.",
        )
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let tools = request_context(&context).map(|context| self.tools_for(Some(&context)));
        tools.map(ListToolsResult::with_all_items)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        let context = request_context(&context)?;
        let Some(permission) = Self::permission_for_tool(request.name.as_ref()) else {
            return Err(ErrorData::invalid_params(
                "unknown Knowledgebase MCP tool",
                None,
            ));
        };
        if !context.allows(permission) {
            return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "permission_denied: {MCP_USE_PERMISSION} and {permission} are required"
            ))]));
        }
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let result: Result<Value, KnowledgeMcpBackendError> = match request.name.as_ref() {
            TOOL_SPACES_LIST => {
                let input: ListSpacesInput = parse_arguments(arguments)?;
                self.backend
                    .list_spaces(context, input.cursor, input.page_size, input.category)
                    .await
                    .and_then(serialize_result)
            }
            TOOL_DOCUMENTS_LIST => {
                let input: ListDocumentsInput = parse_arguments(arguments)?;
                self.backend
                    .list_documents(context, input.space_id, input.cursor, input.page_size)
                    .await
                    .and_then(serialize_result)
            }
            TOOL_DOCUMENTS_READ => {
                let input: DocumentReadInput = parse_arguments(arguments)?;
                self.backend
                    .retrieve_document_content(context, input.document_id)
                    .await
                    .and_then(serialize_result)
            }
            TOOL_SEARCH => {
                let input: SearchInput = parse_arguments(arguments)?;
                let request = input.into_retrieval_request()?;
                self.backend
                    .create_retrieval(context, request)
                    .await
                    .and_then(serialize_result)
            }
            TOOL_CONTEXT_PACK => {
                let input: ContextPackInput = parse_arguments(arguments)?;
                let request = input.into_context_pack_request()?;
                self.backend
                    .create_context_pack(context, request)
                    .await
                    .and_then(serialize_result)
            }
            TOOL_INGEST => {
                let input: IngestInput = parse_arguments(arguments)?;
                if input.space_id.is_none() && input.category.is_none() {
                    return Err(ErrorData::invalid_params(
                        "either spaceId or category is required",
                        None,
                    ));
                }
                let request = resolve_ingest_request(&self.backend, &context, input).await;
                match request {
                    Ok(request) => self
                        .backend
                        .create_ingest(context, request)
                        .await
                        .and_then(serialize_result),
                    Err(error) => Err(error),
                }
            }
            _ => Err(KnowledgeMcpBackendError::new(
                "unknown_tool",
                "tool is not available",
            )),
        };
        match result {
            Ok(value) => Ok(CallToolResult::structured(value)),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "{}: {}",
                error.code(),
                error.message()
            ))])),
        }
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult::with_all_items(resources()))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResult, ErrorData> {
        if request.uri != CAPABILITIES_URI {
            return Err(ErrorData::resource_not_found(
                "Knowledgebase MCP resource was not found",
                None,
            ));
        }
        let context = request_context(&context)?;
        if !context.can_use_mcp() {
            return Err(ErrorData::invalid_request(
                "permission_denied: knowledge.mcp.use is required",
                None,
            ));
        }
        let value = json!({
            "server": "sdkwork-knowledgebase",
            "protocol": "mcp",
            "transport": "streamable-http",
            "tools": self.allowed_tool_names(&context),
            "resources": [CAPABILITIES_URI],
            "authentication": {
                "methods": ["oauth-bearer", "api-key"],
                "headers": ["Authorization: Bearer <credential>", "X-API-Key: <credential>"],
                "requiredPermission": MCP_USE_PERMISSION,
                "note": "Use a signed-in SDKWork bearer token or an IAM-issued API key. Permissions are resolved by the server; tenant and organization ids are never supplied by the client."
            },
            "guarantees": {
                "tenantScoped": true,
                "organizationScoped": true,
                "spaceAclEnforced": true,
                "driveFirstIngest": true
            }
        });
        let text = serde_json::to_string_pretty(&value)
            .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
        Ok(ReadResourceResult::new(vec![ResourceContents::text(
            text,
            CAPABILITIES_URI,
        )
        .with_mime_type("application/json")]))
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        Ok(ListPromptsResult::with_all_items(vec![Prompt::new(
            KNOWLEDGE_PROMPT,
            Some(
                "Prepare a grounded answer workflow using Knowledgebase search and context tools.",
            ),
            None,
        )]))
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResult, ErrorData> {
        if request.name != KNOWLEDGE_PROMPT {
            return Err(ErrorData::invalid_params(
                "Knowledgebase MCP prompt was not found",
                None,
            ));
        }
        Ok(GetPromptResult::new(vec![PromptMessage::new_text(
            Role::User,
            "Use knowledge.spaces.list to find an authorized space, then knowledge.search or knowledge.context_pack with that space id. Ground the answer in returned fragments and preserve citations. Use knowledge.documents.read only for documents the credential is allowed to read; use knowledge.documents.ingest only when the credential has writer scope.",
        )])
        .with_description("Grounded Knowledgebase answer workflow"))
    }
}

fn serialize_result<T: serde::Serialize>(value: T) -> Result<Value, KnowledgeMcpBackendError> {
    serde_json::to_value(value).map_err(|error| {
        KnowledgeMcpBackendError::new(
            "serialization_failed",
            format!("Knowledgebase result could not be serialized: {error}"),
        )
    })
}

fn parse_arguments<T: serde::de::DeserializeOwned>(arguments: Value) -> Result<T, ErrorData> {
    serde_json::from_value(arguments)
        .map_err(|error| ErrorData::invalid_params(format!("invalid arguments: {error}"), None))
}

fn parse_u64_value(value: &Value) -> Result<u64, serde_json::Error> {
    match value {
        Value::String(raw) => raw.trim().parse::<u64>().map_err(|_| {
            serde_json::Error::custom("expected a non-negative decimal integer string")
        }),
        Value::Number(number) => number
            .as_u64()
            .ok_or_else(|| serde_json::Error::custom("expected a non-negative integer")),
        _ => Err(serde_json::Error::custom(
            "expected a non-negative decimal integer string or integer",
        )),
    }
}

fn deserialize_u64<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    parse_u64_value(&value).map_err(D::Error::custom)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListSpacesInput {
    #[serde(default)]
    cursor: Option<String>,
    #[serde(default)]
    page_size: Option<u32>,
    #[serde(default)]
    category: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListDocumentsInput {
    #[serde(deserialize_with = "deserialize_u64")]
    space_id: u64,
    #[serde(default)]
    cursor: Option<String>,
    #[serde(default)]
    page_size: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DocumentReadInput {
    #[serde(deserialize_with = "deserialize_u64")]
    document_id: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchInput {
    #[serde(deserialize_with = "deserialize_u64")]
    space_id: u64,
    query: String,
    #[serde(default)]
    top_k: Option<u32>,
    #[serde(default)]
    include_citations: Option<bool>,
    #[serde(default)]
    include_trace: Option<bool>,
}

impl SearchInput {
    fn into_retrieval_request(self) -> Result<KnowledgeRetrievalRequest, ErrorData> {
        let query = self.query.trim();
        if query.is_empty() {
            return Err(ErrorData::invalid_params("query must not be empty", None));
        }
        let top_k = self.top_k.unwrap_or(8);
        if !(1..=50).contains(&top_k) {
            return Err(ErrorData::invalid_params(
                "topK must be between 1 and 50",
                None,
            ));
        }
        Ok(KnowledgeRetrievalRequest {
            tenant_id: 0,
            actor_id: None,
            query: query.to_string(),
            retrieval_profile_id: None,
            bindings: vec![KnowledgeRetrievalBinding {
                space_id: self.space_id,
                source_filter: None,
                document_filter: None,
                priority: 0,
                top_k: Some(top_k),
                min_score: None,
            }],
            methods: Vec::new(),
            top_k: Some(top_k),
            include_citations: self.include_citations.unwrap_or(true),
            include_trace: self.include_trace.unwrap_or(false),
            context_budget_tokens: None,
            metadata: Vec::new(),
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContextPackInput {
    #[serde(deserialize_with = "deserialize_u64")]
    space_id: u64,
    query: String,
    #[serde(default)]
    context_budget_tokens: Option<u32>,
    #[serde(default)]
    include_citations: Option<bool>,
}

impl ContextPackInput {
    fn into_context_pack_request(self) -> Result<KnowledgeContextPackRequest, ErrorData> {
        let query = self.query.trim();
        if query.is_empty() {
            return Err(ErrorData::invalid_params("query must not be empty", None));
        }
        let budget = self.context_budget_tokens.unwrap_or(4000);
        if !(128..=32_000).contains(&budget) {
            return Err(ErrorData::invalid_params(
                "contextBudgetTokens must be between 128 and 32000",
                None,
            ));
        }
        Ok(KnowledgeContextPackRequest {
            tenant_id: 0,
            actor_id: None,
            query: query.to_string(),
            retrieval_profile_id: None,
            bindings: vec![KnowledgeRetrievalBinding {
                space_id: self.space_id,
                source_filter: None,
                document_filter: None,
                priority: 0,
                top_k: None,
                min_score: None,
            }],
            context_budget_tokens: budget,
            include_citations: self.include_citations.unwrap_or(true),
            memory_policy_ref: None,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IngestInput {
    #[serde(default, deserialize_with = "deserialize_optional_u64")]
    space_id: Option<u64>,
    #[serde(default)]
    category: Option<String>,
    title: String,
    payload_markdown: String,
    #[serde(default)]
    idempotency_key: Option<String>,
    #[serde(default)]
    source_url: Option<String>,
}

fn deserialize_optional_u64<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value: Option<Value> = Option::deserialize(deserializer)?;
    value
        .map(|value| parse_u64_value(&value).map_err(D::Error::custom))
        .transpose()
}

impl IngestInput {
    fn into_ingest_request(self, space_id: u64) -> KnowledgeIngestRequest {
        let idempotency_key = self
            .idempotency_key
            .filter(|value| !is_blank(Some(value.as_str())))
            .unwrap_or_else(|| format!("mcp-{}", uuid::Uuid::new_v4()));
        KnowledgeIngestRequest {
            space_id,
            title: self.title,
            payload_markdown: self.payload_markdown,
            source_url: self.source_url,
            idempotency_key,
        }
    }
}

async fn resolve_ingest_request(
    backend: &Arc<dyn KnowledgeMcpBackend>,
    context: &KnowledgeMcpRequestContext,
    input: IngestInput,
) -> Result<KnowledgeIngestRequest, KnowledgeMcpBackendError> {
    let space_id = match input.space_id {
        Some(space_id) => space_id,
        None => {
            let category = input
                .category
                .as_deref()
                .map(|value| value.trim().to_ascii_lowercase())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    KnowledgeMcpBackendError::new("invalid_arguments", "category is required")
                })?;
            let page = backend
                .list_spaces(context.clone(), None, Some(50), Some(category.clone()))
                .await?;
            page.items
                .first()
                .map(|space| space.id)
                .ok_or_else(|| {
                    KnowledgeMcpBackendError::new(
                        "knowledge.space_not_found",
                        format!(
                            "No accessible knowledge space matches category '{}'.",
                            category
                        ),
                    )
                })?
        }
    };
    Ok(input.into_ingest_request(space_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_accept_both_decimal_strings_and_json_integers() {
        let input: SearchInput = serde_json::from_value(json!({
            "spaceId": "9223372036854775807",
            "query": "policy"
        }))
        .expect("string id");
        assert_eq!(input.space_id, i64::MAX as u64);
        let input: SearchInput =
            serde_json::from_value(json!({ "spaceId": 42, "query": "policy" }))
                .expect("integer id");
        assert_eq!(input.space_id, 42);
        assert!(serde_json::from_value::<SearchInput>(json!({
            "spaceId": "-1", "query": "policy"
        }))
        .is_err());
    }

    #[test]
    fn ingest_and_list_inputs_accept_content_category_selection() {
        let ingest: IngestInput = serde_json::from_value(json!({
            "category": "news",
            "title": "Market update",
            "payloadMarkdown": "# Market update"
        }))
        .expect("category-selected ingest input");
        assert_eq!(ingest.space_id, None);
        assert_eq!(ingest.category.as_deref(), Some("news"));

        let explicit: IngestInput = serde_json::from_value(json!({
            "spaceId": "42",
            "title": "Market update",
            "payloadMarkdown": "# Market update"
        }))
        .expect("space-selected ingest input");
        assert_eq!(explicit.space_id, Some(42));
        assert_eq!(explicit.category, None);

        let list: ListSpacesInput = serde_json::from_value(json!({ "category": "novel" }))
            .expect("category-filtered list input");
        assert_eq!(list.category.as_deref(), Some("novel"));

        let custom: ListSpacesInput =
            serde_json::from_value(json!({ "category": "custom-briefing" }))
                .expect("custom category code must be accepted");
        assert_eq!(custom.category.as_deref(), Some("custom-briefing"));
    }

    #[test]
    fn tool_table_and_schemas_are_stable() {
        let definitions = tool_definitions();
        let names = definitions
            .iter()
            .map(|(tool, _)| tool.name.as_ref())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            vec![
                TOOL_SPACES_LIST,
                TOOL_DOCUMENTS_LIST,
                TOOL_DOCUMENTS_READ,
                TOOL_SEARCH,
                TOOL_CONTEXT_PACK,
                TOOL_INGEST
            ]
        );
        for (tool, permission) in &definitions {
            assert!(tool.input_schema.contains_key("properties"));
            assert!(KnowledgeMcpService::permission_for_tool(&tool.name).is_some());
            assert!(!permission.is_empty());
        }
    }
}
