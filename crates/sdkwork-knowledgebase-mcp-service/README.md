# SDKWork Knowledgebase MCP Service

MCP Streamable HTTP protocol adapter for SDKWork Knowledgebase.

Public surface:

- Transport: `POST /knowledge/v3/api/mcp` (JSON-RPC 2.0)
- Tools: `knowledge.spaces.list`, `knowledge.documents.list`,
  `knowledge.documents.read`, `knowledge.search`, `knowledge.context_pack`,
  `knowledge.documents.ingest`
- Resource: `sdkwork://knowledge/mcp/capabilities`
- Prompt: `knowledge.grounded_answer`
- Authentication: SDKWork OAuth bearer or IAM Open API key, plus per-tool
  `knowledge.*` scopes. The host injects the verified request context; this
  crate never reads credentials or tenant/org selectors from tool input.

The crate exposes a `KnowledgeMcpBackend` port. The Knowledgebase application
composition implements it with the same service methods used by the Open API,
so tenant/organization scoping and space ACL enforcement are not reimplemented
here. The host owns transports, TLS, rate limiting, IAM resolution, and route
manifest registration.

See `docs/architecture/tech/TECH-knowledgebase-mcp-service.md` for deployment,
client configuration, and authorization details.
