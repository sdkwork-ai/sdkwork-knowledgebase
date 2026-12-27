import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const testDir = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(testDir, "..");
const skillsRoot = path.join(repoRoot, "skills");

function createHarness() {
  const root = mkdtempSync(path.join(os.tmpdir(), "sdkwork-knowledgebase-skills-"));
  const bridge = path.join(root, "bridge.mjs");
  const capture = path.join(root, "requests.jsonl");
  writeFileSync(bridge, [
    "import { appendFileSync } from 'node:fs'",
    "const chunks = []",
    "for await (const chunk of process.stdin) chunks.push(chunk)",
    "const request = JSON.parse(Buffer.concat(chunks).toString('utf8'))",
    "if (process.env.SKILL_TEST_CAPTURE) appendFileSync(process.env.SKILL_TEST_CAPTURE, JSON.stringify(request) + '\\n')",
    "const operationId = request.target.operationId",
    "const mode = process.env.SKILL_TEST_MODE",
    "const ok = (result) => process.stdout.write(JSON.stringify({ protocolVersion: '1.0', requestId: request.requestId, status: 'ok', result }))",
    "const space = { id: '15', name: 'Support', description: 'Support policies', scope: 'team', category: 'article', status: 'active' }",
    "if (mode === 'auth-required') {",
    "  process.stdout.write(JSON.stringify({ protocolVersion: '1.0', requestId: request.requestId, status: 'auth-required', error: { code: 'iam.login_required', message: 'Sign in to continue.', retryable: false } }))",
    "} else if (operationId === 'spaces.list') {",
    "  ok({ items: [space], pageInfo: { mode: 'cursor', hasMore: false } })",
    "} else if (operationId === 'retrievals.create') {",
    "  ok({ retrievalId: 'retrieval-1', hits: [{ chunkId: 'chunk-1', documentId: 'doc-1', spaceId: '15', title: 'Returns', content: 'Opened products follow the policy.', score: 0.9, rank: 1, retrievalMethod: 'hybrid', citation: { documentId: 'doc-1', title: 'Returns' } }] })",
    "} else if (operationId === 'ingests.create') {",
    "  ok({ id: 'ingest-1', spaceId: request.input.body.spaceId, sourceType: 'markdown', idempotencyKey: request.input.body.idempotencyKey, state: 'queued' })",
    "} else if (operationId === 'ingests.retrieve') {",
    "  ok({ id: request.input.path.ingestId, spaceId: '15', sourceType: 'markdown', idempotencyKey: 'article-key-1', state: mode === 'failed' ? 'failed' : 'succeeded' })",
    "} else if (operationId === 'documents.list') {",
    "  ok({ items: [{ id: '101', spaceId: '15', title: 'Returns policy', contentState: 'ready', indexState: 'ready' }], pageInfo: { mode: 'cursor', hasMore: false } })",
    "} else if (operationId === 'documents.update') {",
    "  ok({ id: '101', spaceId: '15', title: 'Returns policy', visibility: request.input.body.visibility, contentState: 'ready', indexState: 'ready' })",
    "} else if (operationId === 'okf.concepts.update') {",
    "  ok({ conceptId: request.input.body.conceptId, title: request.input.body.title, updatedAt: '2026-01-01T00:00:00Z' })",
    "} else {",
    "  process.stdout.write(JSON.stringify({ protocolVersion: '1.0', requestId: request.requestId, status: 'failed', error: { code: 'test.unexpected_operation', message: 'Unexpected operation.', retryable: false } }))",
    "}",
    "",
  ].join("\n"), "utf8");
  return { root, bridge, capture };
}

function run(harness, skill, script, input, extraEnv = {}) {
  return spawnSync(process.execPath, [path.join(skillsRoot, skill, "scripts", script)], {
    cwd: repoRoot,
    encoding: "utf8",
    input: JSON.stringify(input),
    env: {
      ...process.env,
      SDKWORK_CAPABILITY_BIN: harness.bridge,
      SKILL_TEST_CAPTURE: harness.capture,
      ...extraEnv,
    },
    windowsHide: true,
  });
}

function captured(harness) {
  return readFileSync(harness.capture, "utf8").trim().split("\n").filter(Boolean).map((line) => JSON.parse(line));
}

function output(result) {
  assert.equal(result.status, 0, result.stderr || result.stdout);
  return JSON.parse(result.stdout);
}

test("knowledge-base-search lists spaces and performs one mapped retrieval", () => {
  const harness = createHarness();
  try {
    const spaces = output(run(harness, "knowledge-base-search", "spaces.mjs", { scope: "team" }));
    assert.equal(spaces.status, "ok");
    assert.equal(spaces.result.items[0].id, "15");
    const search = output(run(harness, "knowledge-base-search", "run.mjs", {
      query: "How are opened products handled?",
      spaceIds: ["15", "15"],
      topK: 3,
      methods: ["hybrid"],
      includeCitations: true,
    }));
    assert.equal(search.status, "ok");
    assert.equal(search.result.hits[0].documentId, "doc-1");
    const requests = captured(harness);
    assert.equal(requests[0].target.operationId, "spaces.list");
    assert.equal(requests[0].input.query.scope, "team");
    assert.equal(requests[1].target.operationId, "retrievals.create");
    assert.deepEqual(requests[1].input.body.bindings, [{ spaceId: "15", priority: 0, topK: 3 }]);
    assert.deepEqual(requests[1].input.body.methods, ["hybrid"]);
    assert.equal(requests[1].input.body.includeCitations, true);
    assert.equal(Object.hasOwn(requests[1], "idempotencyKey"), false);
  } finally {
    rmSync(harness.root, { recursive: true, force: true });
  }
});

test("knowledge-base-search spaces script filters by content category", () => {
  const harness = createHarness();
  try {
    const spaces = output(run(harness, "knowledge-base-search", "spaces.mjs", { category: "news" }));
    assert.equal(spaces.status, "ok");
    assert.equal(spaces.result.items[0].category, "article");
    const requests = captured(harness);
    assert.equal(requests[0].target.operationId, "spaces.list");
    assert.equal(requests[0].input.query.category, "news");
  } finally {
    rmSync(harness.root, { recursive: true, force: true });
  }
});

test("skills accept custom category codes maintained in kb_space_category", () => {
  const harness = createHarness();
  try {
    const spaces = output(run(harness, "knowledge-base-search", "spaces.mjs", { category: "Custom-Briefing" }));
    assert.equal(spaces.status, "ok");
    assert.equal(spaces.result.items[0].id, "15");
    const article = output(run(harness, "knowledge-article-writing", "run.mjs", {
      category: "Custom-Briefing",
      title: "Returns policy",
      markdown: "# Returns policy\n\nBody.",
    }));
    assert.equal(article.status, "ok");
    assert.equal(article.result.category, "custom-briefing");
    const requests = captured(harness);
    assert.equal(requests[0].input.query.category, "custom-briefing");
    assert.equal(requests[1].input.query.category, "custom-briefing");
    assert.equal(requests[2].target.operationId, "ingests.create");
  } finally {
    rmSync(harness.root, { recursive: true, force: true });
  }
});

test("knowledge-article-writing auto-selects the category knowledge base when spaceId is omitted", () => {
  const harness = createHarness();
  try {
    const response = output(run(harness, "knowledge-article-writing", "run.mjs", {
      category: "news",
      title: "Returns policy",
      markdown: "# Returns policy\n\nStocks rose today.",
      idempotencyKey: "news-key-1",
    }));
    assert.equal(response.status, "ok");
    assert.equal(response.result.spaceId, "15");
    assert.equal(response.result.resolvedBy, "category");
    assert.equal(response.result.category, "news");
    const requests = captured(harness);
    assert.deepEqual(requests.map((request) => request.target.operationId), [
      "spaces.list",
      "ingests.create",
      "ingests.retrieve",
      "documents.list",
    ]);
    assert.equal(requests[0].input.query.category, "news");
    assert.equal(requests[1].input.body.spaceId, "15");
  } finally {
    rmSync(harness.root, { recursive: true, force: true });
  }
});

test("knowledge-article-writing defaults category resolution to article when no spaceId is given", () => {
  const harness = createHarness();
  try {
    const response = output(run(harness, "knowledge-article-writing", "run.mjs", {
      title: "Returns policy",
      markdown: "# Returns policy\n\nBody.",
    }));
    assert.equal(response.status, "ok");
    assert.equal(response.result.resolvedBy, "category");
    assert.equal(response.result.category, "article");
    assert.equal(captured(harness)[0].input.query.category, "article");
  } finally {
    rmSync(harness.root, { recursive: true, force: true });
  }
});

test("knowledge-article-writing creates once, polls to settlement, and applies visibility", () => {
  const harness = createHarness();
  try {
    const response = output(run(harness, "knowledge-article-writing", "run.mjs", {
      spaceId: "15",
      title: "Returns policy",
      markdown: "# Returns policy\n\nOpened products follow the published policy.",
      visibility: "space",
      idempotencyKey: "article-key-1",
    }));
    assert.equal(response.status, "ok");
    assert.equal(response.result.document.id, "101");
    assert.equal(response.result.document.visibility, "space");
    assert.equal(response.result.idempotencyKey, "article-key-1");
    const requests = captured(harness);
    assert.deepEqual(requests.map((request) => request.target.operationId), [
      "ingests.create",
      "ingests.retrieve",
      "documents.list",
      "documents.update",
    ]);
    assert.equal(requests[0].input.body.idempotencyKey, "article-key-1");
    assert.equal(requests[0].input.body.payloadMarkdown, "# Returns policy\n\nOpened products follow the published policy.");
    assert.equal(Object.hasOwn(requests[0], "idempotencyKey"), false);
    assert.deepEqual(requests[3].input.body, { spaceId: "15", title: "Returns policy", visibility: "space" });
  } finally {
    rmSync(harness.root, { recursive: true, force: true });
  }
});

test("knowledge-article-writing resumes an ingest without creating and propagates auth failures", () => {
  const harness = createHarness();
  try {
    const resumed = output(run(harness, "knowledge-article-writing", "retrieve.mjs", {
      ingestId: "ingest-1",
      spaceId: "15",
      title: "Returns policy",
    }));
    assert.equal(resumed.status, "ok");
    assert.ok(captured(harness).every((request) => request.target.operationId !== "ingests.create"));

    const auth = output(run(harness, "knowledge-article-writing", "run.mjs", {
      spaceId: "15",
      title: "Returns policy",
      markdown: "Body",
    }, { SKILL_TEST_MODE: "auth-required" }));
    assert.equal(auth.status, "auth-required");
    const requests = captured(harness).filter((request) => request.target.operationId === "ingests.create");
    assert.equal(requests.length, 1, "the auth failure must not start another write");
  } finally {
    rmSync(harness.root, { recursive: true, force: true });
  }
});

test("knowledge-article-writing upserts a concept and keeps publish opt-in", () => {
  const harness = createHarness();
  try {
    const response = output(run(harness, "knowledge-article-writing", "concept.mjs", {
      spaceId: "15",
      title: "Returns policy",
      markdown: "A concept body.",
    }));
    assert.equal(response.status, "ok");
    assert.equal(response.result.conceptId, "returns-policy");
    assert.equal(response.result.state, "draft");
    const request = captured(harness)[0];
    assert.equal(request.target.operationId, "okf.concepts.update");
    assert.deepEqual(request.input.body, {
      spaceId: "15",
      conceptId: "returns-policy",
      markdown: "A concept body.",
      publish: false,
    });
  } finally {
    rmSync(harness.root, { recursive: true, force: true });
  }
});

test("every knowledgebase skill ships an executable run script and request contract", () => {
  const skills = readdirSync(skillsRoot, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name);
  assert.ok(skills.length >= 2);
  for (const name of skills) {
    const skillDir = path.join(skillsRoot, name);
    const script = path.join(skillDir, "scripts", "run.mjs");
    assert.ok(existsSync(script), `${name} must ship scripts/run.mjs`);
    assert.ok(existsSync(path.join(skillDir, "references", "request-contract.md")), `${name} must ship references/request-contract.md`);
    const instructions = readFileSync(path.join(skillDir, "SKILL.md"), "utf8");
    assert.match(instructions, /scripts\/run\.mjs/u, `${name} must document its executable entrypoint`);
    assert.match(instructions, /references\/request-contract\.md/u, `${name} must reference its request contract`);
    const help = spawnSync(process.execPath, [script, "--help"], { encoding: "utf8", windowsHide: true });
    assert.equal(help.status, 0, help.stderr || help.stdout);
    assert.match(help.stdout, /JSON/u);
  }
});
