import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const readJson = (relativePath) => JSON.parse(readFileSync(path.join(repoRoot, relativePath), 'utf8'));
const readText = (relativePath) => readFileSync(path.join(repoRoot, relativePath), 'utf8');

const topology = readJson('specs/topology.spec.json');
const deployManifest = readText('deployments/deploy.yaml');

// APP_RUNTIME_TOPOLOGY_NAMING.md section 9.2: knowledgebase role on
// sdkwork.com; auxiliary surfaces knowledgebase-admin / knowledge follow the
// same suffix formula.
const expectedHosts = {
  public: {
    production: 'knowledgebase.sdkwork.com',
    development: 'knowledgebase-dev.sdkwork.com',
    test: 'knowledgebase-test.sdkwork.com',
    staging: 'knowledgebase-staging.sdkwork.com',
  },
  admin: {
    production: 'knowledgebase-admin.sdkwork.com',
    development: 'knowledgebase-admin-dev.sdkwork.com',
    test: 'knowledgebase-admin-test.sdkwork.com',
    staging: 'knowledgebase-admin-staging.sdkwork.com',
  },
  open: {
    production: 'knowledge.sdkwork.com',
    development: 'knowledge-dev.sdkwork.com',
    test: 'knowledge-test.sdkwork.com',
    staging: 'knowledge-staging.sdkwork.com',
  },
  gateway: {
    production: 'api.sdkwork.com',
    development: 'api-dev.sdkwork.com',
    test: 'api-test.sdkwork.com',
    staging: 'api-staging.sdkwork.com',
  },
};

// KB PUBLIC_HTTP_URL semantics: app API base URL including /app/v3/api path;
// BACKEND includes /backend/v3/api; OPEN includes /knowledge/v3/api.
const urlSuffixes = {
  public: '/app/v3/api',
  admin: '/backend/v3/api',
  open: '/knowledge/v3/api',
};

// cloudPublicHosts must register all four surfaces with per-environment hosts.
for (const [surfaceId, role] of [
  ['application.public-ingress', 'public'],
  ['application.backend-http', 'admin'],
  ['application.open-http', 'open'],
  ['platform.api-gateway', 'gateway'],
]) {
  const entry = topology.cloudPublicHosts?.[surfaceId];
  assert.ok(entry, `topology must register ${surfaceId}`);
  // Multi-OEM topology: production hosts live in `httpHosts` (plus the
  // canonical `httpHost`); non-production environments carry their own host
  // array. The canonical sdkwork.com host must always be registered.
  const productionHosts = [entry.httpHost, ...(entry.httpHosts ?? [])].filter(Boolean);
  assert.ok(
    productionHosts.includes(expectedHosts[role].production),
    `${surfaceId} production host must include ${expectedHosts[role].production}`,
  );
  for (const environment of ['development', 'test', 'staging']) {
    const envEntry = entry.environments?.[environment];
    const envHosts = envEntry?.httpHosts ?? (envEntry?.httpHost ? [envEntry.httpHost] : []);
    assert.ok(
      envHosts.includes(expectedHosts[role][environment]),
      `${surfaceId} ${environment} host must include ${expectedHosts[role][environment]}`,
    );
  }
}

const topologyEnvFiles = [
  'cloud.development.env', 'cloud.test.env', 'cloud.staging.env', 'cloud.production.env',
  'standalone.development.env', 'standalone.test.env', 'standalone.staging.env', 'standalone.production.env',
];

for (const environment of ['development', 'test', 'staging', 'production']) {
  const profileSource = readText(`etc/topology/cloud.${environment}.env`);
  assert.match(profileSource, new RegExp(`SDKWORK_KNOWLEDGEBASE_ENVIRONMENT=${environment}`, 'u'));
  const valueFor = (key) => profileSource.match(
    new RegExp(`^SDKWORK_KNOWLEDGEBASE_${key}=(.+)$`, 'mu'),
  )?.[1]?.trim();
  const gatewayValue = valueFor('PLATFORM_API_GATEWAY_HTTP_URL');
  assert.ok(gatewayValue, `cloud ${environment} must declare the platform gateway URL`);
  const gatewayUrl = new URL(gatewayValue);
  assert.equal(gatewayUrl.protocol, 'https:', `cloud ${environment} gateway must be HTTPS`);
  const gatewayPrefix = environment === 'production'
    ? 'api.'
    : `api-${environment === 'development' ? 'dev' : environment}.`;
  assert.ok(
    gatewayUrl.hostname.startsWith(gatewayPrefix),
    `cloud ${environment} gateway host must start with ${gatewayPrefix}`,
  );
  // The materialized profile follows the selected OEM binding: application
  // surfaces resolve to the OEM brand origin and the gateway host belongs to
  // the same brand domain with the environment prefix.
  const brandDomain = gatewayUrl.hostname.slice(gatewayPrefix.length);
  assert.ok(brandDomain.includes('.'), `cloud ${environment} gateway must carry an OEM brand domain`);
  for (const [key, role] of [
    ['APPLICATION_PUBLIC_HTTP_URL', 'public'],
    ['APPLICATION_BACKEND_HTTP_URL', 'admin'],
    ['APPLICATION_OPEN_HTTP_URL', 'open'],
    ['PLATFORM_API_GATEWAY_HTTP_URL', 'gateway'],
  ]) {
    const expected = role === 'gateway' ? `https://${gatewayUrl.hostname}` : `https://${brandDomain}`;
    assert.ok(
      profileSource.includes(`SDKWORK_KNOWLEDGEBASE_${key}=${expected}`),
      `cloud ${environment} ${key} must be ${expected}`,
    );
    assert.ok(
      profileSource.includes(`VITE_SDKWORK_KNOWLEDGEBASE_${key}=${expected}`),
      `cloud ${environment} VITE ${key} must be ${expected}`,
    );
  }
}

// Standalone profiles fold to loopback URLs and must not reference cloud
// hostnames (standalone.development may keep its local dev origins).
for (const environment of ['test', 'staging', 'production']) {
  const profileSource = readText(`etc/topology/standalone.${environment}.env`);
  // CORS origins enumerate the OEM domains for the environment, but every
  // runtime API URL of a standalone profile must stay on loopback.
  const runtimeUrlLines = profileSource.split(/\r?\n/u).filter((line) =>
    /^(?:VITE_)?SDKWORK_KNOWLEDGEBASE_(?:APPLICATION_(?:PUBLIC|BACKEND|OPEN)_HTTP_URL|PLATFORM_API_GATEWAY_HTTP_URL)=/u
      .test(line));
  assert.equal(runtimeUrlLines.length, 8, `standalone ${environment} must declare four runtime URLs and their VITE mirrors`);
  for (const line of runtimeUrlLines) {
    const [, value] = line.split('=');
    assert.match(value ?? '', /^http:\/\/127\.0\.0\.1/u, `standalone ${environment} must fold runtime URLs to loopback: ${line.split('=')[0]}`);
    assert.doesNotMatch(line, /\.sdkwork\.com/u, `standalone ${environment} runtime URL must not reference cloud hostnames`);
  }
}

// Retired vocabulary must not appear in source config.
const workspaceConfigText = [
  ...topologyEnvFiles.map((name) => readText(`etc/topology/${name}`)),
  readText('etc/sdkwork.deployment.config.json'),
  readText('specs/topology.spec.json'),
  deployManifest,
].join('\n');
assert.doesNotMatch(workspaceConfigText, /testapikb\.sdkwork\.com/u, 'testapikb.sdkwork.com is a docker-only test domain and must not appear in source config');

// deploy.yaml cloud expose domain + aliases must all belong to the registered
// host set (standalone.production uses an internal customer domain, exempt).
const cloudSection = deployManifest.split('standalone.production:')[0] ?? deployManifest;
const hostSets = new Set();
for (const entry of Object.values(topology.cloudPublicHosts ?? {})) {
  for (const host of [entry.httpHost, ...(entry.httpHosts ?? [])]) {
    if (host) hostSets.add(host);
  }
  for (const envEntry of Object.values(entry.environments ?? {})) {
    for (const host of [envEntry.httpHost, ...(envEntry.httpHosts ?? [])]) {
      if (host) hostSets.add(host);
    }
  }
}
const exposes = [];
let currentExpose = null;
let readingAliases = false;
for (const line of cloudSection.split(/\r?\n/u)) {
  const domainMatch = line.match(/^\s*- domain:\s*(\S+)\s*$/u);
  if (domainMatch) {
    currentExpose = { domain: domainMatch[1], aliases: [] };
    exposes.push(currentExpose);
    readingAliases = false;
    continue;
  }
  if (!currentExpose) continue;
  if (/^\s*aliases:\s*$/u.test(line)) {
    readingAliases = true;
    continue;
  }
  if (readingAliases) {
    const aliasMatch = line.match(/^\s*-\s+(\S+)\s*$/u);
    if (aliasMatch) {
      currentExpose.aliases.push(aliasMatch[1]);
      continue;
    }
    if (line.trim() !== '') readingAliases = false;
  }
}
assert.ok(exposes.length >= 3, 'deploy.yaml must declare cloud test/staging/production exposes');
for (const { domain, aliases } of exposes) {
  assert.ok(hostSets.has(domain), `expose domain ${domain} must be registered in cloudPublicHosts`);
  for (const alias of aliases) {
    assert.ok(hostSets.has(alias), `expose alias ${alias} must be registered in cloudPublicHosts`);
  }
}

console.log('sdkwork-knowledgebase web domain routing standard passed');
