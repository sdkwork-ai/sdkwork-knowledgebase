/**
 * Static content for the Open API developer panel.
 *
 * Endpoint list mirrors the authoritative route manifest
 * (`sdks/_route-manifests/open-api/sdkwork-routes-knowledgebase-open-api.route-manifest.json`)
 * and the OpenAPI authority
 * (`sdks/sdkwork-knowledgebase-sdk/openapi/knowledgebase-open-api.openapi.json`).
 * Keep both in sync when the open-api surface changes.
 */

export type OpenApiEndpointMethod = 'GET' | 'POST';

export interface OpenApiEndpointDoc {
  method: OpenApiEndpointMethod;
  /** Path relative to the Open API base URL (`/knowledge/v3/api`). */
  path: string;
  operationId: string;
  summary: string;
  /** POST command endpoints accept an `Idempotency-Key` header. */
  idempotent: boolean;
}

export const OPEN_API_PREFIX = '/knowledge/v3/api';
export const KNOWLEDGE_MCP_PATH = '/mcp';

export const KNOWLEDGE_MCP_TOOL_SCOPES = [
  { permission: 'knowledge.mcp.use', purpose: '调用 MCP 端点（必须）' },
  { permission: 'knowledge.spaces.read', purpose: '列出你拥有的知识空间' },
  { permission: 'knowledge.documents.read', purpose: '列出并读取知识文档内容' },
  { permission: 'knowledge.retrievals.write', purpose: '执行知识检索并返回引用片段' },
  { permission: 'knowledge.context_packs.write', purpose: '生成受 token 预算约束的上下文包' },
  { permission: 'knowledge.ingests.write', purpose: '以 Markdown 文本发起摄取（仍需空间写权限）' },
] as const;

export const OPEN_API_ENDPOINTS: OpenApiEndpointDoc[] = [
  {
    method: 'POST',
    path: '/retrievals',
    operationId: 'retrievals.create',
    summary: '创建知识检索请求',
    idempotent: true,
  },
  {
    method: 'GET',
    path: '/retrievals/{retrievalId}',
    operationId: 'retrievals.retrieve',
    summary: '查询检索结果',
    idempotent: false,
  },
  {
    method: 'POST',
    path: '/context_packs',
    operationId: 'contextPacks.create',
    summary: '创建知识上下文包',
    idempotent: true,
  },
  {
    method: 'POST',
    path: '/ingests',
    operationId: 'ingests.create',
    summary: '创建摄取任务',
    idempotent: true,
  },
  {
    method: 'GET',
    path: '/ingests/{ingestId}',
    operationId: 'ingests.retrieve',
    summary: '查询摄取任务状态',
    idempotent: false,
  },
  {
    method: 'GET',
    path: '/documents',
    operationId: 'documents.list',
    summary: '列出知识文档',
    idempotent: false,
  },
  {
    method: 'GET',
    path: '/documents/{documentId}',
    operationId: 'documents.retrieve',
    summary: '查询单个知识文档',
    idempotent: false,
  },
  {
    method: 'GET',
    path: '/spaces/{spaceId}/browser',
    operationId: 'spaces.browser.list',
    summary: '列出知识空间浏览器视图',
    idempotent: false,
  },
];

export function buildOpenApiCurlExample(
  openApiBaseUrl: string,
  endpoint: OpenApiEndpointDoc = OPEN_API_ENDPOINTS[0],
): string {
  const base = openApiBaseUrl.replace(/\/+$/, '');
  const fullBase = base.endsWith(OPEN_API_PREFIX) ? base : `${base}${OPEN_API_PREFIX}`;
  const command =
    endpoint.method === 'POST'
      ? `curl -X POST '${fullBase}${endpoint.path}'`
      : `curl '${fullBase}${endpoint.path}'`;
  const headers = [
    "  -H 'x-api-key: <你的 Open API Key>'",
  ];
  if (endpoint.idempotent) {
    headers.push("  -H 'Idempotency-Key: <UUID>'");
  }
  headers.push("  -H 'Content-Type: application/json'");
  const body = endpoint.method === 'POST' ? "  \\\n  -d '{ ... }'" : '';
  return [command, ...headers].join(' \\\n') + body;
}

export function buildKnowledgeMcpEndpoint(openApiBaseUrl: string): string {
  const base = openApiBaseUrl.replace(/\/+$/, '');
  const fullBase = base.endsWith(OPEN_API_PREFIX) ? base : `${base}${OPEN_API_PREFIX}`;
  return `${fullBase}${KNOWLEDGE_MCP_PATH}`;
}

export function buildKnowledgeMcpConfigExample(openApiBaseUrl: string): string {
  return JSON.stringify(
    {
      mcpServers: {
        'sdkwork-knowledgebase': {
          type: 'http',
          url: buildKnowledgeMcpEndpoint(openApiBaseUrl),
          headers: {
            'X-API-Key': '<IAM Open API Key>',
          },
        },
      },
    },
    null,
    2,
  );
}

export function buildKnowledgeMcpCurlExample(openApiBaseUrl: string): string {
  return [
    `curl -X POST '${buildKnowledgeMcpEndpoint(openApiBaseUrl)}' \\`,
    "  -H 'X-API-Key: <IAM Open API Key>' \\",
    "  -H 'Accept: application/json, text/event-stream' \\",
    "  -H 'Content-Type: application/json' \\",
    `  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'`,
  ].join('\n');
}
