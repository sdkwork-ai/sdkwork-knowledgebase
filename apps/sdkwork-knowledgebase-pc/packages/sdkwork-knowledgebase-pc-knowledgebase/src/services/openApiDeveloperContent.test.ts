import { describe, expect, it } from 'vitest';

import {
  buildKnowledgeMcpConfigExample,
  buildKnowledgeMcpCurlExample,
  buildKnowledgeMcpEndpoint,
  buildOpenApiCurlExample,
  KNOWLEDGE_MCP_TOOL_SCOPES,
  OPEN_API_ENDPOINTS,
  OPEN_API_PREFIX,
  type OpenApiEndpointDoc,
} from './openApiDeveloperContent';

describe('open api developer content', () => {
  it('exposes exactly the eight routes of the open-api manifest', () => {
    expect(OPEN_API_ENDPOINTS).toHaveLength(8);
    expect(OPEN_API_ENDPOINTS.map((endpoint) => endpoint.operationId).sort()).toEqual([
      'contextPacks.create',
      'documents.list',
      'documents.retrieve',
      'ingests.create',
      'ingests.retrieve',
      'retrievals.create',
      'retrievals.retrieve',
      'spaces.browser.list',
    ]);
  });

  it('marks every POST command endpoint as idempotent and every GET as not', () => {
    for (const endpoint of OPEN_API_ENDPOINTS) {
      expect(endpoint.idempotent).toBe(endpoint.method === 'POST');
    }
  });

  it('uses the /knowledge/v3/api prefix shared with the spec servers entry', () => {
    expect(OPEN_API_PREFIX).toBe('/knowledge/v3/api');
    for (const endpoint of OPEN_API_ENDPOINTS) {
      expect(endpoint.path.startsWith('/')).toBe(true);
      expect(endpoint.path.includes(' ')).toBe(false);
    }
  });

  it('builds a GET curl without body or idempotency header', () => {
    const getEndpoint = OPEN_API_ENDPOINTS.find(
      (endpoint) => endpoint.method === 'GET' && endpoint.path.includes('{documentId}'),
    ) as OpenApiEndpointDoc;
    const curl = buildOpenApiCurlExample('https://api.example.com', getEndpoint);
    expect(curl).toContain("curl 'https://api.example.com/knowledge/v3/api/documents/{documentId}'");
    expect(curl).toContain("'x-api-key: <你的 Open API Key>'");
    expect(curl).not.toContain('Idempotency-Key');
    expect(curl).not.toContain('-d');
  });

  it('builds a POST curl with idempotency header and JSON body', () => {
    const postEndpoint = OPEN_API_ENDPOINTS[0];
    expect(postEndpoint.method).toBe('POST');
    const curl = buildOpenApiCurlExample('https://api.example.com/', postEndpoint);
    expect(curl).toContain("curl -X POST 'https://api.example.com/knowledge/v3/api/retrievals'");
    expect(curl).toContain("'Idempotency-Key: <UUID>'");
    expect(curl).toContain("-d '{ ... }'");
  });

  it('trims trailing slashes from the base url exactly once', () => {
    const endpoint = OPEN_API_ENDPOINTS[0];
    const withSlash = buildOpenApiCurlExample('https://api.example.com//', endpoint);
    const withoutSlash = buildOpenApiCurlExample('https://api.example.com', endpoint);
    expect(withSlash).toBe(withoutSlash);
  });

  it('does not double-append the prefix when the base already ends with it', () => {
    const endpoint = OPEN_API_ENDPOINTS[0];
    const prefixed = buildOpenApiCurlExample('https://api.example.com/knowledge/v3/api', endpoint);
    const bare = buildOpenApiCurlExample('https://api.example.com', endpoint);
    expect(prefixed).toBe(bare);
    expect(prefixed.match(/knowledge\/v3\/api/g)).toHaveLength(1);
  });
});

describe('Knowledgebase MCP developer content', () => {
  it('builds the endpoint from either the root or the open-api base', () => {
    expect(buildKnowledgeMcpEndpoint('https://api.example.com')).toBe(
      'https://api.example.com/knowledge/v3/api/mcp',
    );
    expect(
      buildKnowledgeMcpEndpoint('https://api.example.com/knowledge/v3/api/'),
    ).toBe('https://api.example.com/knowledge/v3/api/mcp');
  });

  it('uses API key auth as a header instead of putting an IAM key in Bearer', () => {
    const config = JSON.parse(
      buildKnowledgeMcpConfigExample('https://api.example.com'),
    ) as {
      mcpServers: Record<
        string,
        { type: string; url: string; headers: Record<string, string> }
      >;
    };
    const server = config.mcpServers['sdkwork-knowledgebase'];
    expect(server.type).toBe('http');
    expect(server.url).toBe(
      'https://api.example.com/knowledge/v3/api/mcp',
    );
    expect(server.headers).toEqual({ 'X-API-Key': '<IAM Open API Key>' });
    expect(JSON.stringify(config)).not.toContain('Authorization');
  });

  it('sends an MCP JSON-RPC request with Streamable HTTP headers', () => {
    const curl = buildKnowledgeMcpCurlExample(
      'https://api.example.com/knowledge/v3/api',
    );
    expect(curl).toContain(
      "curl -X POST 'https://api.example.com/knowledge/v3/api/mcp'",
    );
    expect(curl).toContain('X-API-Key: <IAM Open API Key>');
    expect(curl).toContain('Accept: application/json, text/event-stream');
    expect(curl).toContain('"method":"tools/list"');
  });

  it('documents the mandatory MCP scope and operation scopes', () => {
    expect(KNOWLEDGE_MCP_TOOL_SCOPES[0].permission).toBe(
      'knowledge.mcp.use',
    );
    expect(KNOWLEDGE_MCP_TOOL_SCOPES.map((item) => item.permission)).toEqual(
      expect.arrayContaining([
        'knowledge.spaces.read',
        'knowledge.documents.read',
        'knowledge.retrievals.write',
        'knowledge.context_packs.write',
        'knowledge.ingests.write',
      ]),
    );
  });
});
