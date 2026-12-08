import { test, expect } from '@playwright/test';

import {
  createE2eMockTelemetry,
  E2E_WRITING_REPLY,
  setupKnowledgebaseE2ePage,
} from './knowledgeApiMocks';

/**
 * New-note AI writing, exercised end to end in a real browser against the
 * mocked Agents app API: the panel auto-selects a system writing agent, the
 * turn streams through the SDK, and the reply can be applied to the note.
 */
test.describe('Notes agent writing flow', () => {
  test('streams an agent reply and applies it to the open note', async ({ page }) => {
    const telemetry = createE2eMockTelemetry();
    await setupKnowledgebaseE2ePage(page, telemetry);

    await page.goto('/');
    await expect(page.getByTestId('knowledgebase-pc-app-shell')).toBeVisible({ timeout: 30_000 });
    await page.getByTitle('Notes').click();
    await expect(page.getByTestId('knowledgebase-pc-notes-workspace')).toBeVisible({ timeout: 15_000 });

    const panel = page.getByTestId('knowledgebase-pc-ai-panel');
    await expect(panel).toBeVisible();
    // The system writing agent is selected from the mocked catalog.
    await expect(panel.getByText('E2E Article Writer').first()).toBeVisible({ timeout: 15_000 });

    await page.getByTestId('knowledgebase-pc-ai-input').fill('Write a launch paragraph.');
    await page.getByTestId('knowledgebase-pc-ai-send').click();

    // Streamed assistant text arrives through the Agents app SDK.
    await expect(panel.getByText(E2E_WRITING_REPLY)).toBeVisible({ timeout: 20_000 });

    // Session creation and the turn both went through the Agents app API.
    expect(telemetry.requestedPaths).toContain(
      'POST /app/v3/api/ai/agents/agent.writing.article.writer/sessions',
    );
    expect(telemetry.requestedPaths).toContain(
      'POST /app/v3/api/ai/agents/agent.writing.article.writer/sessions/e2e-writing-session/turns',
    );

    // The reply is inserted into the open note.
    await page.getByTestId('knowledgebase-pc-ai-apply-insert').click();
    const editor = page.locator('.ProseMirror').first();
    await expect(editor).toContainText(E2E_WRITING_REPLY, { timeout: 15_000 });
  });
});
