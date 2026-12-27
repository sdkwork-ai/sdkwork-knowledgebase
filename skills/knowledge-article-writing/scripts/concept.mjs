#!/usr/bin/env node
import process from 'node:process'

import { emitResponse, invokeCapability, localError, readJsonInput } from './lib/capability-bridge.mjs'
import {
  InputError,
  KNOWLEDGE_SDK,
  SPACE_CATEGORIES,
  optionalBoolean,
  optionalEnum,
  optionalText,
  readInputObject,
  requiredText,
  resolveSpaceContext,
} from './lib/article-flow.mjs'

const ALLOWED = ['spaceId', 'category', 'title', 'markdown', 'conceptId', 'publish']

function hashKey(value) {
  let hash = 0x811c9dc5
  for (let index = 0; index < value.length; index += 1) {
    hash ^= value.charCodeAt(index)
    hash = Math.imul(hash, 0x01000193) >>> 0
  }
  return hash.toString(16).padStart(8, '0')
}

function conceptIdForTitle(title) {
  const slug = title.toLowerCase().replace(/[^a-z0-9]+/gu, '-').replace(/^-+|-+$/gu, '')
  return slug === '' ? `article-${hashKey(title)}` : slug.slice(0, 64)
}

async function main() {
  if (process.argv.includes('--help')) {
    process.stdout.write('Creates or updates one wiki concept from Markdown. Reads one JSON object on stdin.\n')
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
    const input = readInputObject(raw, ALLOWED)
    const title = requiredText(input, 'title', 'knowledge.title_required')
    const markdown = requiredText(input, 'markdown', 'knowledge.markdown_required')
    const category = optionalEnum(input, 'category', SPACE_CATEGORIES)
    const conceptId = optionalText(input, 'conceptId') ?? conceptIdForTitle(title)
    const publish = optionalBoolean(input, 'publish') ?? false
    const explicitSpaceId = input.spaceId === undefined
      ? undefined
      : requiredText(input, 'spaceId', 'knowledge.space_id_required')
    const resolved = await resolveSpaceContext({
      spaceId: explicitSpaceId,
      category,
      defaultCategory: 'article',
    })
    if (resolved.response !== undefined) {
      emitResponse(resolved.response)
      return
    }
    const spaceId = resolved.spaceId
    const response = await invokeCapability({
      sdk: KNOWLEDGE_SDK,
      operationId: 'okf.concepts.update',
      input: { body: { spaceId, conceptId, markdown, publish } },
    })
    if (response.status !== 'ok') {
      emitResponse(response)
      return
    }
    const summary = response.result
    if (summary === null || typeof summary !== 'object' || summary.conceptId !== conceptId) {
      emitResponse(localError('failed', 'knowledge.invalid_concept_response', 'The concept update response was invalid.'))
      return
    }
    emitResponse({
      protocolVersion: '1.0',
      requestId: response.requestId,
      status: 'ok',
      result: {
        conceptId: summary.conceptId,
        title: summary.title,
        spaceId,
        resolvedBy: resolved.resolvedBy,
        ...(resolved.category === undefined ? {} : { category: resolved.category }),
        state: publish ? 'published' : 'draft',
        ...(summary.updatedAt === undefined ? {} : { updatedAt: summary.updatedAt }),
      },
    })
  } catch (error) {
    if (error instanceof InputError) {
      emitResponse(localError('invalid-input', error.code, error.message, false, error.details))
      return
    }
    emitResponse(localError('failed', 'knowledge.concept_script_failed', 'The knowledge concept script could not complete.'))
  }
}

main().catch(() => {})
