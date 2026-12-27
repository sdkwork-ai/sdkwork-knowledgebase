#!/usr/bin/env node
import process from 'node:process'

import { emitResponse, invokeCapability, localError, readJsonInput } from './lib/capability-bridge.mjs'

const SDK = '@sdkwork/knowledgebase-app-sdk'
const SCOPES = new Set(['personal', 'team', 'public', 'enterprise'])
const CATEGORY_CODE_PATTERN = /^[a-z][a-z0-9_-]{0,63}$/u

async function main() {
  if (process.argv.includes('--help')) {
    process.stdout.write('Lists accessible knowledge spaces. Reads one JSON object on stdin; see references/request-contract.md.\n')
    return
  }
  let raw
  try {
    raw = await readJsonInput()
  } catch {
    emitResponse(localError('invalid-input', 'protocol.invalid_json', 'Standard input must be one JSON object.'))
    return
  }
  if (raw === null || typeof raw !== 'object' || Array.isArray(raw)) {
    emitResponse(localError('invalid-input', 'knowledge.input_must_be_object', 'Standard input must be one JSON object.'))
    return
  }
  for (const key of Object.keys(raw)) {
    if (key !== 'scope' && key !== 'pageSize' && key !== 'category') {
      emitResponse(localError('invalid-input', 'knowledge.unknown_field', `Unknown input field: ${key}`, false, { field: key }))
      return
    }
  }
  if (raw.scope !== undefined && !SCOPES.has(raw.scope)) {
    emitResponse(localError('invalid-input', 'knowledge.invalid_scope', 'scope is not a supported knowledge space scope.', false, { field: 'scope' }))
    return
  }
  const normalizedCategory = raw.category === undefined
    ? undefined
    : typeof raw.category === 'string' ? raw.category.trim().toLowerCase() : ''
  if (normalizedCategory !== undefined && !CATEGORY_CODE_PATTERN.test(normalizedCategory)) {
    emitResponse(localError('invalid-input', 'knowledge.invalid_category', 'category must be a valid knowledge space category code.', false, { field: 'category' }))
    return
  }
  if (raw.pageSize !== undefined && (!Number.isInteger(raw.pageSize) || raw.pageSize < 1 || raw.pageSize > 200)) {
    emitResponse(localError('invalid-input', 'knowledge.invalid_page_size', 'pageSize must be an integer from 1 to 200.', false, { field: 'pageSize' }))
    return
  }

  const items = []
  let cursor
  for (let page = 0; page < 100; page += 1) {
    const response = await invokeCapability({
      sdk: SDK,
      operationId: 'spaces.list',
      input: {
        query: {
          ...(raw.scope === undefined ? {} : { scope: raw.scope }),
          ...(normalizedCategory === undefined ? {} : { category: normalizedCategory }),
          pageSize: raw.pageSize ?? 200,
          ...(cursor === undefined ? {} : { cursor }),
        },
      },
    })
    if (response.status !== 'ok') {
      emitResponse(response)
      return
    }
    const result = response.result
    if (result === null || typeof result !== 'object' || !Array.isArray(result.items)) {
      emitResponse(localError('failed', 'knowledge.invalid_spaces_response', 'The space-list response was invalid.'))
      return
    }
    items.push(...result.items.map((space) => ({
      id: space.id,
      name: space.name,
      ...(space.description === undefined || space.description === null ? {} : { description: space.description }),
      ...(space.scope === undefined ? {} : { scope: space.scope }),
      ...(space.category === undefined ? {} : { category: space.category }),
      ...(space.status === undefined ? {} : { status: space.status }),
      ...(space.driveSpaceId === undefined || space.driveSpaceId === null ? {} : { driveSpaceId: space.driveSpaceId }),
    })))
    if (!result.pageInfo?.hasMore) {
      emitResponse({
        protocolVersion: '1.0',
        requestId: response.requestId,
        status: 'ok',
        result: { items },
      })
      return
    }
    const next = result.pageInfo.nextCursor
    if (typeof next !== 'string' || next === '' || next === cursor) {
      emitResponse(localError('failed', 'knowledge.invalid_spaces_response', 'The space-list cursor was invalid.'))
      return
    }
    cursor = next
  }
  emitResponse(localError('failed', 'knowledge.spaces_limit', 'There are more knowledge spaces than this script can safely list.'))
}

main().catch(() => {
  emitResponse(localError('failed', 'knowledge.spaces_failed', 'The knowledge spaces script could not complete.'))
})
