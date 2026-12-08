import type { Editor } from '@tiptap/core';
import { marked } from 'marked';
import { sanitizeEditorHtml } from '@sdkwork/sdkwork-knowledgebase-pc-commons/htmlSanitizer';

/** How one assistant reply is placed into the open document. */
export type AssistantTextApplyMode = 'insert' | 'replace';

/**
 * Apply one agent reply (Markdown) to a TipTap document.
 *
 * Both note editors use this function so the Notion-style contract stays
 * identical: `insert` appends after the current selection without destroying
 * it, while `replace` hands the selection to TipTap so the selected range is
 * rewritten in place. The reply is converted from Markdown and sanitized before
 * it reaches the document.
 *
 * @returns `true` when content was applied, `false` for an empty reply,
 * a missing/destroyed editor, or a conversion failure.
 */
export function applyAssistantTextToEditor(
  editor: Editor | null | undefined,
  markdown: string,
  mode: AssistantTextApplyMode,
): boolean {
  if (!editor || editor.isDestroyed) {
    return false;
  }
  const source = markdown.trim();
  if (!source) {
    return false;
  }
  try {
    const content = sanitizeEditorHtml(marked.parse(source, { async: false }) as string);
    if (mode === 'insert') {
      editor.chain().focus().setTextSelection(editor.state.selection.to).insertContent(content).run();
    } else {
      editor.chain().focus().insertContent(content).run();
    }
    return true;
  } catch (error) {
    console.error('Failed to apply the assistant reply to the document:', error);
    return false;
  }
}
