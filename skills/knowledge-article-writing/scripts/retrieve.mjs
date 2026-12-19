#!/usr/bin/env node
import process from 'node:process'

import { emitResponse, localError, readJsonInput } from './lib/capability-bridge.mjs'
import {
  InputError,
  finishIngestion,
  optionalEnum,
  pollOptions,
  readInputObject,
  requiredText,
} from './lib/article-flow.mjs'

const ALLOWED = ['ingestId', 'spaceId', 'title', 'visibility', 'poll']
const VISIBILITIES = ['private', 'space', 'organization', 'public']

async function main() {
  if (process.argv.includes('--help')) {
    process.stdout.write('Resumes one existing knowledge ingestion and returns its document. Reads one JSON object on stdin.\n')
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
    const ingestId = requiredText(input, 'ingestId', 'knowledge.ingest_id_required')
    const spaceId = requiredText(input, 'spaceId', 'knowledge.space_id_required')
    const title = requiredText(input, 'title', 'knowledge.title_required')
    const visibility = optionalEnum(input, 'visibility', VISIBILITIES)
    emitResponse(await finishIngestion({ ingestId, spaceId, title, visibility, poll: pollOptions(input) }))
  } catch (error) {
    if (error instanceof InputError) {
      emitResponse(localError('invalid-input', error.code, error.message, false, error.details))
      return
    }
    emitResponse(localError('failed', 'knowledge.article_retrieve_failed', 'The knowledge article retrieval script could not complete.'))
  }
}

main().catch(() => {})
