#!/usr/bin/env node
import process from 'node:process'

import { emitResponse, invokeCapability, localError, readJsonInput } from './lib/capability-bridge.mjs'

const SDK = '@sdkwork/knowledgebase-app-sdk'
const METHODS = new Set(['exact', 'keyword', 'full_text', 'structured', 'graph', 'vector', 'hybrid', 'llm_rerank', 'external'])
const ALLOWED = ['query', 'spaceIds', 'topK', 'methods', 'metadata', 'contextBudgetTokens', 'includeCitations', 'includeTrace']

class InputError extends Error {
  constructor(code, message, details) {
    super(message)
    this.code = code
    this.details = details
  }
}

function object(value) {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
}

function positiveInteger(value, field) {
  if (value === undefined) return undefined
  if (!Number.isInteger(value) || value < 1) throw new InputError('knowledge.invalid_field', `${field} must be a positive integer.`, { field })
  return value
}

function normalizeHits(hits) {
  if (!Array.isArray(hits)) return null
  return hits.map((hit) => ({
    chunkId: hit.chunkId,
    documentId: hit.documentId,
    ...(hit.documentVersionId === undefined ? {} : { documentVersionId: hit.documentVersionId }),
    spaceId: hit.spaceId,
    title: hit.title,
    content: hit.content,
    ...(hit.score === undefined ? {} : { score: hit.score }),
    rank: hit.rank,
    ...(hit.tokenCount === undefined ? {} : { tokenCount: hit.tokenCount }),
    retrievalMethod: hit.retrievalMethod,
    ...(hit.citation === undefined ? {} : { citation: hit.citation }),
  }))
}

async function main() {
  if (process.argv.includes('--help')) {
    process.stdout.write('Retrieves relevant knowledge passages. Reads one JSON object on stdin; see references/request-contract.md.\n')
    return
  }
  let raw
  try {
    raw = await readJsonInput()
  } catch {
    emitResponse(localError('invalid-input', 'protocol.invalid_json', 'Standard input must be one JSON object.'))
    return
  }
  try {
    if (!object(raw)) throw new InputError('knowledge.input_must_be_object', 'Standard input must be one JSON object.')
    for (const key of Object.keys(raw)) {
      if (!ALLOWED.includes(key)) throw new InputError('knowledge.unknown_field', `Unknown input field: ${key}`, { field: key })
    }
    if (typeof raw.query !== 'string' || raw.query.trim() === '') throw new InputError('knowledge.query_required', 'query must be a non-empty string.', { field: 'query' })
    if (!Array.isArray(raw.spaceIds) || raw.spaceIds.length === 0 || raw.spaceIds.some((id) => typeof id !== 'string' || id.trim() === '')) {
      throw new InputError('knowledge.space_ids_required', 'spaceIds must contain at least one space id from the space-list result.', { field: 'spaceIds' })
    }
    const spaceIds = [...new Set(raw.spaceIds.map((id) => id.trim()))]
    const topK = positiveInteger(raw.topK, 'topK') ?? 5
    const contextBudgetTokens = positiveInteger(raw.contextBudgetTokens, 'contextBudgetTokens')
    if (raw.methods !== undefined && (!Array.isArray(raw.methods) || raw.methods.some((method) => !METHODS.has(method)))) {
      throw new InputError('knowledge.invalid_methods', 'methods contains an unsupported retrieval method.', { field: 'methods' })
    }
    if (raw.metadata !== undefined && (!Array.isArray(raw.metadata) || raw.metadata.some((entry) => !object(entry) || typeof entry.key !== 'string' || typeof entry.value !== 'string'))) {
      throw new InputError('knowledge.invalid_metadata', 'metadata must be an array of {key, value} strings.', { field: 'metadata' })
    }
    for (const field of ['includeCitations', 'includeTrace']) {
      if (raw[field] !== undefined && typeof raw[field] !== 'boolean') throw new InputError('knowledge.invalid_field', `${field} must be a boolean.`, { field })
    }
    const body = {
      query: raw.query.trim(),
      bindings: spaceIds.map((spaceId) => ({ spaceId, priority: 0, topK })),
      topK,
      includeCitations: raw.includeCitations ?? true,
      includeTrace: raw.includeTrace ?? false,
    }
    if (raw.methods !== undefined) body.methods = raw.methods
    if (raw.metadata !== undefined) body.metadata = raw.metadata
    if (contextBudgetTokens !== undefined) body.contextBudgetTokens = contextBudgetTokens

    const response = await invokeCapability({ sdk: SDK, operationId: 'retrievals.create', input: { body } })
    if (response.status !== 'ok') {
      emitResponse(response)
      return
    }
    const hits = normalizeHits(response.result?.hits)
    if (hits === null || typeof response.result?.retrievalId !== 'string') {
      emitResponse(localError('failed', 'knowledge.invalid_retrieval_response', 'The retrieval response did not contain hits and a retrieval id.'))
      return
    }
    emitResponse({
      protocolVersion: '1.0',
      requestId: response.requestId,
      status: 'ok',
      result: {
        retrievalId: response.result.retrievalId,
        query: body.query,
        spaceIds,
        hits,
        citationsAvailable: hits.some((hit) => hit.citation !== undefined && hit.citation !== null),
        ...(body.includeTrace && response.result.trace !== undefined ? { trace: response.result.trace } : {}),
      },
    })
  } catch (error) {
    if (error instanceof InputError) {
      emitResponse(localError('invalid-input', error.code, error.message, false, error.details))
      return
    }
    emitResponse(localError('failed', 'knowledge.search_failed', 'The knowledge search script could not complete.'))
  }
}

main().catch(() => {})
