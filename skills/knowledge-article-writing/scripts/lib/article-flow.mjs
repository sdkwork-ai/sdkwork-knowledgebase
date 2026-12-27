import { randomUUID } from 'node:crypto'

import { PROTOCOL_VERSION, invokeCapability, localError } from './capability-bridge.mjs'

export const KNOWLEDGE_SDK = '@sdkwork/knowledgebase-app-sdk'
/**
 * Category codes are maintained independently in `kb_space_category`; the
 * built-in defaults include general, news, article, novel, etc., and custom
 * categories created through the space-category API use the same code shape.
 */
export const SPACE_CATEGORY_CODE_PATTERN = /^[a-z][a-z0-9_-]{0,63}$/u
export const DEFAULT_SPACE_CATEGORY = 'article'

export class InputError extends Error {
  constructor(code, message, details) {
    super(message)
    this.code = code
    this.details = details
  }
}

function object(value) {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
}

export function readInputObject(raw, allowedKeys) {
  if (!object(raw)) throw new InputError('knowledge.input_must_be_object', 'Standard input must be one JSON object.')
  for (const key of Object.keys(raw)) {
    if (!allowedKeys.includes(key)) throw new InputError('knowledge.unknown_field', `Unknown input field: ${key}`, { field: key })
  }
  return raw
}

export function requiredText(input, key, code = 'knowledge.missing_field') {
  if (typeof input[key] !== 'string' || input[key].trim() === '') {
    throw new InputError(code, `${key} must be a non-empty string.`, { field: key })
  }
  return input[key].trim()
}

export function optionalText(input, key) {
  const value = input[key]
  if (value === undefined) return undefined
  if (typeof value !== 'string') throw new InputError('knowledge.invalid_field', `${key} must be a string.`, { field: key })
  return value.trim() === '' ? undefined : value.trim()
}

export function optionalBoolean(input, key) {
  const value = input[key]
  if (value === undefined) return undefined
  if (typeof value !== 'boolean') throw new InputError('knowledge.invalid_field', `${key} must be a boolean.`, { field: key })
  return value
}

export function optionalEnum(input, key, allowed) {
  const value = input[key]
  if (value === undefined) return undefined
  if (typeof value !== 'string' || !allowed.includes(value)) {
    throw new InputError('knowledge.invalid_field', `${key} is not an allowed value.`, { field: key })
  }
  return value
}

export function optionalCategoryCode(input, key = 'category') {
  const value = input[key]
  if (value === undefined) return undefined
  if (typeof value !== 'string') {
    throw new InputError('knowledge.invalid_category', `${key} must be a category code string.`, { field: key })
  }
  const normalized = value.trim().toLowerCase()
  if (!SPACE_CATEGORY_CODE_PATTERN.test(normalized)) {
    throw new InputError(
      'knowledge.invalid_category',
      `${key} must be a valid knowledge space category code.`,
      { field: key },
    )
  }
  return normalized
}

/**
 * Resolves the target knowledge space. An explicit spaceId always wins;
 * otherwise the newest accessible space in the requested category is selected.
 */
export async function resolveSpaceContext({ spaceId, category, defaultCategory = DEFAULT_SPACE_CATEGORY }) {
  const explicitSpaceId = spaceId === undefined ? undefined : String(spaceId).trim()
  if (explicitSpaceId !== undefined && explicitSpaceId !== '') {
    return {
      spaceId: explicitSpaceId,
      resolvedBy: 'explicit',
      ...(category === undefined ? {} : { category }),
    }
  }
  const selectedCategory = category ?? defaultCategory
  let cursor
  for (let page = 0; page < 100; page += 1) {
    const response = await invokeCapability({
      sdk: KNOWLEDGE_SDK,
      operationId: 'spaces.list',
      input: {
        query: {
          category: selectedCategory,
          pageSize: 200,
          ...(cursor === undefined ? {} : { cursor }),
        },
      },
    })
    if (response.status !== 'ok') {
      return { response, category: selectedCategory }
    }
    const result = response.result
    if (result === null || typeof result !== 'object' || !Array.isArray(result.items)) {
      return {
        response: localError('failed', 'knowledge.invalid_spaces_response', 'The space-list response was invalid.'),
        category: selectedCategory,
      }
    }
    const match = result.items.find((item) => typeof item?.id === 'string' && item.id.trim() !== '')
    if (match !== undefined) {
      return {
        spaceId: match.id.trim(),
        resolvedBy: 'category',
        category: selectedCategory,
        spaceName: typeof match.name === 'string' ? match.name : undefined,
      }
    }
    if (!result.pageInfo?.hasMore) {
      return {
        response: localError(
          'not-found',
          'knowledge.space_not_found',
          `No accessible knowledge space has category '${selectedCategory}'. Create one with that category before saving.`,
          false,
          { category: selectedCategory },
        ),
        category: selectedCategory,
      }
    }
    const next = result.pageInfo.nextCursor
    if (typeof next !== 'string' || next === '' || next === cursor) {
      return {
        response: localError('failed', 'knowledge.invalid_spaces_response', 'The space-list cursor was invalid.'),
        category: selectedCategory,
      }
    }
    cursor = next
  }
  return {
    response: localError('failed', 'knowledge.spaces_limit', 'There are more knowledge spaces than this script can safely list.'),
    category: selectedCategory,
  }
}

export function pollOptions(input) {
  const value = input.poll
  if (value === undefined) return { timeoutSeconds: 120, intervalSeconds: 2 }
  if (!object(value)) throw new InputError('knowledge.invalid_field', 'poll must be an object.', { field: 'poll' })
  for (const key of Object.keys(value)) {
    if (key !== 'timeoutSeconds' && key !== 'intervalSeconds') {
      throw new InputError('knowledge.unknown_field', `Unknown poll field: ${key}`, { field: `poll.${key}` })
    }
  }
  const timeout = value.timeoutSeconds ?? 120
  const interval = value.intervalSeconds ?? 2
  if (typeof timeout !== 'number' || !Number.isFinite(timeout) || timeout < 1 || timeout > 600) {
    throw new InputError('knowledge.invalid_field', 'poll.timeoutSeconds must be from 1 to 600.', { field: 'poll.timeoutSeconds' })
  }
  if (typeof interval !== 'number' || !Number.isFinite(interval) || interval < 0.5 || interval > 15) {
    throw new InputError('knowledge.invalid_field', 'poll.intervalSeconds must be from 0.5 to 15.', { field: 'poll.intervalSeconds' })
  }
  return { timeoutSeconds: timeout, intervalSeconds: interval }
}

function success(result) {
  return { protocolVersion: PROTOCOL_VERSION, requestId: randomUUID(), status: 'ok', result }
}

function errorWithContext(response, context) {
  if (response.status === 'ok') return response
  return {
    ...response,
    error: { ...response.error, details: { ...(response.error.details ?? {}), ...context } },
  }
}

function compareIds(left, right) {
  if (/^\d+$/u.test(left) && /^\d+$/u.test(right)) {
    const difference = BigInt(left) - BigInt(right)
    if (difference !== 0n) return difference > 0n ? 1 : -1
  }
  return left.localeCompare(right)
}

async function findDocument(spaceId, title) {
  let winner
  let cursor
  for (let page = 0; page < 100; page += 1) {
    const response = await invokeCapability({
      sdk: KNOWLEDGE_SDK,
      operationId: 'documents.list',
      input: { query: { spaceId, pageSize: 200, ...(cursor === undefined ? {} : { cursor }) } },
    })
    if (response.status !== 'ok') return { response: errorWithContext(response, { spaceId }) }
    const result = response.result
    if (!object(result) || !Array.isArray(result.items)) {
      return { response: localError('failed', 'knowledge.invalid_documents_response', 'The document-list response was invalid.') }
    }
    for (const document of result.items) {
      if (document.title?.trim() === title && (winner === undefined || compareIds(document.id, winner.id) > 0)) winner = document
    }
    if (!result.pageInfo?.hasMore) return { document: winner }
    const next = result.pageInfo.nextCursor
    if (typeof next !== 'string' || next === '' || next === cursor) {
      return { response: localError('failed', 'knowledge.invalid_documents_response', 'The document-list cursor was invalid.') }
    }
    cursor = next
  }
  return { response: localError('failed', 'knowledge.documents_limit', 'There are more documents than this script can safely inspect.') }
}

export async function finishIngestion({ ingestId, spaceId, title, visibility, poll }) {
  const deadline = Date.now() + poll.timeoutSeconds * 1000
  while (true) {
    const response = await invokeCapability({
      sdk: KNOWLEDGE_SDK,
      operationId: 'ingests.retrieve',
      input: { path: { ingestId } },
    })
    if (response.status !== 'ok') return errorWithContext(response, { ingestId, spaceId, title })
    const job = response.result
    if (!object(job) || job.id !== ingestId || typeof job.state !== 'string') {
      return errorWithContext(localError('failed', 'knowledge.invalid_ingest_record', 'The ingestion record was invalid.'), { ingestId, spaceId, title })
    }
    if (job.state === 'failed' || job.state === 'cancelled') {
      return errorWithContext(
        localError('failed', `knowledge.ingest_${job.state}`, `The knowledge ingestion ended with state ${job.state}.`, false, { state: job.state }),
        { ingestId, spaceId, title },
      )
    }
    if (job.state === 'succeeded') {
      const found = await findDocument(spaceId, title)
      if (found.response !== undefined) return errorWithContext(found.response, { ingestId, spaceId, title })
      if (found.document === undefined) {
        return errorWithContext(
          localError('failed', 'knowledge.document_not_found', 'The ingestion succeeded but no document with the written title was found in the space.', false, { title }),
          { ingestId, spaceId, title },
        )
      }
      let document = found.document
      if (visibility !== undefined) {
        const updated = await invokeCapability({
          sdk: KNOWLEDGE_SDK,
          operationId: 'documents.update',
          input: { path: { documentId: document.id }, body: { spaceId, title, visibility } },
        })
        if (updated.status !== 'ok') return errorWithContext(updated, { ingestId, spaceId, title, documentId: document.id })
        document = updated.result
      }
      return success({
        ingestId,
        spaceId,
        title,
        state: 'succeeded',
        document: {
          id: document.id,
          spaceId: document.spaceId,
          title: document.title,
          ...(document.visibility === undefined ? {} : { visibility: document.visibility }),
          ...(document.contentState === undefined ? {} : { contentState: document.contentState }),
          ...(document.indexState === undefined ? {} : { indexState: document.indexState }),
        },
      })
    }
    if (job.state !== 'queued' && job.state !== 'running') {
      return errorWithContext(localError('failed', 'knowledge.invalid_ingest_state', 'The ingestion returned an unknown state.'), { ingestId, spaceId, title })
    }
    if (Date.now() >= deadline) {
      return errorWithContext(
        localError('unavailable', 'knowledge.ingest_still_running', 'The ingestion is still running. Resume the same ingestId instead of starting another write.', true, { state: job.state }),
        { ingestId, spaceId, title },
      )
    }
    await new Promise((resolve) => setTimeout(resolve, Math.max(0, Math.min(poll.intervalSeconds * 1000, deadline - Date.now()))))
  }
}
