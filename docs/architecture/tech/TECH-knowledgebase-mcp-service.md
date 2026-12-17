# Knowledgebase MCP Service

Knowledgebase exposes a Model Context Protocol (MCP) server over the existing
public Open API host. The transport is MCP Streamable HTTP, JSON-RPC 2.0 over
`POST /knowledge/v3/api/mcp`.

## Authentication And Authorization

There is no anonymous MCP mode and no MCP-specific credential store. The
endpoint reuses SDKWork IAM and the same Web Framework authentication as the
other Open API operations.

| Credential | Header | Resolution |
| --- | --- | --- |
| SDKWork OAuth access token | `Authorization: Bearer <token>` | IAM OAuth bearer lookup; the token must resolve to a valid tenant, user, organization scope, and permissions. |
| IAM Open API key | `X-API-Key: <key>` | IAM API key lookup by secret hash; revocation and expiry take effect on the next request. |

IAM Open API keys must be sent in `X-API-Key`. Do not place an IAM API key in
`Authorization: Bearer`; that channel is reserved for OAuth access tokens.

Every MCP request requires `knowledge.mcp.use` at the route manifest. Tool
handlers additionally enforce their operation scope:

| Tool | Additional permission | Effect |
| --- | --- | --- |
| `knowledge.spaces.list` | `knowledge.spaces.read` | Lists spaces owned by the authenticated principal. |
| `knowledge.documents.list` | `knowledge.documents.read` | Lists documents after the space ACL check. |
| `knowledge.documents.read` | `knowledge.documents.read` | Returns extracted document content after the space ACL check. |
| `knowledge.search` | `knowledge.retrievals.write` | Creates a tenant/space-scoped retrieval and returns cited fragments. |
| `knowledge.context_pack` | `knowledge.context_packs.write` | Builds a token-bounded cited context pack. |
| `knowledge.documents.ingest` | `knowledge.ingests.write` | Ingests Markdown through the existing Drive-backed pipeline; the caller must still be a space Writer. |

The principal's permission scope is the server-resolved `permission_scope`
from IAM. It is never read from MCP tool arguments or client headers. The
handler receives tenant, organization, actor, credential id, request/trace id,
and permissions only through a verified request extension. Caller-supplied
tenant or organization selectors do not exist in the tools.

The global `*` break-glass grant and domain wildcards such as `knowledge.*`
match the same way as the rest of the platform. A permission missing from a
tool's verified scope returns `isError: true` with `permission_denied` and the
backend is not called. Missing or invalid credentials fail at HTTP
authentication before MCP initialization.

## Tools, Resources, And Prompt

The server registers six tools: `knowledge.spaces.list`,
`knowledge.documents.list`, `knowledge.documents.read`, `knowledge.search`,
`knowledge.context_pack`, and `knowledge.documents.ingest`.

`tools/list` is filtered to the tools available to the verified permission
scope. Read the resource `sdkwork://knowledge/mcp/capabilities` for the current
filtered tool list, authentication requirements, and path guarantees. The
prompt `knowledge.grounded_answer` describes a grounded retrieval workflow.

## Client Configuration

Use a Streamable HTTP MCP client and set the API host explicitly:

```json
{
  "mcpServers": {
    "sdkwork-knowledgebase": {
      "type": "http",
      "url": "https://api.example.com/knowledge/v3/api/mcp",
      "headers": {
        "X-API-Key": "<IAM Open API Key>"
      }
    }
  }
}
```

For OAuth, replace the header with:

```json
{ "Authorization": "Bearer <SDKWork OAuth access token>" }
```

Verify connectivity without an MCP client:

```bash
curl -X POST 'https://api.example.com/knowledge/v3/api/mcp' \
  -H 'X-API-Key: <IAM Open API Key>' \
  -H 'Accept: application/json, text/event-stream' \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'
```

The default transport is stateless JSON (`Content-Type: application/json`).
The endpoint also advertises `text/event-stream` support for MCP clients that
negotiate SSE framing. `SDKWORK_KNOWLEDGEBASE_MCP_STATEFUL=true` enables rmcp's
in-memory session manager; use it only with sticky routing. The default
stateless mode is safe behind a multi-replica load balancer.

## Public Exposure

The route is mounted in `build_open_business_router()` and therefore in the
standalone gateway and in every host that mounts the Knowledgebase open-api
contribution. Expose the existing `/knowledge/v3/api` prefix through the
public gateway or reverse proxy; do not expose the service listener directly.

`SDKWORK_KNOWLEDGEBASE_MCP_ALLOWED_HOSTS` is a comma-separated Host
allowlist for Streamable HTTP DNS-rebinding protection. It defaults to
`localhost,127.0.0.1,::1`; when it is unset, the host from
`SDKWORK_OEM_API_BASE_URL` is appended. Production deployments must name the
public API host (and port when non-default) explicitly. Preserve the client
`Host` header at the gateway; an unrelated internal upstream host will be
rejected.

`SDKWORK_KNOWLEDGEBASE_MCP_ALLOWED_ORIGINS` is an optional comma-separated
allowlist for browser `Origin` values. Non-browser MCP clients normally omit
`Origin`. Set it only for browser-based MCP clients and never use a wildcard.

```bash
SDKWORK_KNOWLEDGEBASE_MCP_ALLOWED_HOSTS=api.example.com
SDKWORK_KNOWLEDGEBASE_MCP_ALLOWED_ORIGINS=https://app.example.com
```

The endpoint is protected even if the allowlists are permissive; host/origin
validation is an additional browser boundary, not the authentication layer.

## Data Boundary And Ingest

MCP tools call the same provider-neutral services as the Open API. Tenant and
organization predicates are applied by the service/repository layer and
per-space ACLs remain authoritative; no tool reaches a Provider credential or
raw Provider endpoint. Retrieval honors the active Knowledgebase ingestion
and Provider configuration without changing the MCP wire.

`knowledge.documents.ingest` accepts Markdown only. It uses the existing
ingest pipeline, which stores the source through SDKWork Drive before local
documents/chunks are created. The MCP adapter does not accept binary file
uploads; original files must use the Drive-first upload flow. The existing
provider synchronization still applies when a space has an active external
Provider with tested `Ingest` capability.

## Verification

Rust tests cover tool filtering, JSON-RPC over Streamable HTTP, server-resolved
context propagation, missing permission denial, API-key/OAuth route
authentication, and the absence of anonymous access. The developer panel in
the PC app shows the endpoint, headers, mandatory scope, and copyable client
configuration.
