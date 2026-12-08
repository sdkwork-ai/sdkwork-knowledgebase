import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const sourceRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

function source(relative: string): string {
  return readFileSync(path.join(sourceRoot, relative), 'utf8');
}

describe('notes editor agent wiring', () => {
  it('mounts the agent panel in the new-note workspace and scopes it to the note', () => {
    const notes = source('NotesWorkspace.tsx');

    expect(notes).toContain('<AiAssistantPanel');
    expect(notes).toContain('docId={editor.id}');
    expect(notes).toContain('onEditorReady={setTiptapEditor}');
    expect(notes).toContain('onApplyAssistantText={applyAssistantText}');
  });

  it('runs inline editor AI through the agents runtime only', () => {
    const editor = source('TiptapEditor.tsx');

    expect(editor).toContain('runKnowledgebaseAgentTurn');
    expect(editor).toContain("surface: 'editor'");
    expect(editor).not.toContain('AIService');
  });

  it('applies assistant replies through the shared editor contract on every writing surface', () => {
    for (const file of ['EditorPanel.tsx', 'NotesWorkspace.tsx', 'WechatPublishPage.tsx']) {
      expect(source(file)).toContain('applyAssistantTextToEditor');
    }
  });
});
