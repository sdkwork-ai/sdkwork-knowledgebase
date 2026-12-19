/**
 * Loads a remote cover image through CORS so its pixels can be exported.
 *
 * Remote knowledge-base images are cross-origin; without CORS the canvas would
 * be tainted and WeChat would receive an unusable URL instead of image bytes.
 * This is a browser media capability, not a knowledge API call: it takes a
 * user-provided image URL supplied by the cover editor, sends no credentials,
 * and never talks to a Knowledgebase/Drive endpoint.
 */
export async function loadCrossOriginBitmap(src: string): Promise<ImageBitmap> {
  const response = await fetch(src, { credentials: 'omit', mode: 'cors' });
  if (!response.ok) {
    throw new Error(`cover fetch failed with status ${response.status}`);
  }
  return createImageBitmap(await response.blob());
}
