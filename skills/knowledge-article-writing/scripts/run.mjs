#!/usr/bin/env node
import { randomUUID } from 'node:crypto'
import process from 'node:process'

import { emitResponse, invokeCapability, localError, readJsonInput } from './lib/capability-bridge.mjs'
import {
  InputError,
  KNOWLEDGE_SDK,
  finishIngestion,
  optionalEnum,
  optionalText,
  pollOptions,
  readInputObject,
  requiredText,
} from './lib/article-flow.mjs'

const ALLOWED = ['spaceId', 'title', 'markdown', 'visibility', 'idempotencyKey', 'poll']
const VISIBILITIES = ['private', 'space', 'organization', 'public']

async function main() {
  if (process.argv.includes('--help')) {
    process.stdout.write('Creates a new Markdown article by knowledge ingestion and waits for its document. Reads one JSON object on stdin.\n')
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
    const spaceId = requiredText(input, 'spaceId', 'knowledge.space_id_required')
    const title = requiredText(input, 'title', 'knowledge.title_required')
    const markdown = requiredText(input, 'markdown', 'knowledge.markdown_required')
    const visibility = optionalEnum(input, 'visibility', VISIBILITIES)
    const idempotencyKey = optionalText(input, 'idempotencyKey') ?? randomUUID()
    if (idempotencyKey.length > 256) throw new InputError('knowledge.invalid_idempotency_key', 'idempotencyKey is too long.')
    const poll = pollOptions(input)

    const created = await invokeCapability({
      sdk: KNOWLEDGE_SDK,
      operationId: 'ingests.create',
      input: { body: { spaceId, title, payloadMarkdown: markdown, idempotencyKey } },
    })
    if (created.status !== 'ok') {
      created.error = { ...created.error, details: { ...(created.error.details ?? {}), idempotencyKey } }
      emitResponse(created)
      return
    }
    const ingestId = created.result?.id
    if (typeof ingestId !== 'string' || ingestId === '') {
      emitResponse(localError('failed', 'knowledge.invalid_ingest_response', 'The ingestion create response did not include an ingest id.'))
      return
    }
    const settled = await finishIngestion({ ingestId, spaceId, title, visibility, poll })
    if (settled.status === 'ok') {
      settled.result.idempotencyKey = idempotencyKey
    } else {
      settled.error = { ...settled.error, details: { ...(settled.error.details ?? {}), idempotencyKey } }
    }
    emitResponse(settled)
  } catch (error) {
    if (error instanceof InputError) {
      emitResponse(localError('invalid-input', error.code, error.message, false, error.details))
      return
    }
    emitResponse(localError('failed', 'knowledge.article_script_failed', 'The knowledge article script could not complete.'))
  }
}

main().catch(() => {})
