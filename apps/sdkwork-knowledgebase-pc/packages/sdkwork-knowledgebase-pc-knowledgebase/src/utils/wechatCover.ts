/**
 * Geometry and encoding helpers for turning the on-screen cover crop viewport into the
 * bounded `data:image/...;base64` payload the WeChat publish API accepts.
 *
 * The knowledge base only ever holds remotely hosted images, while WeChat rejects remote
 * cover URLs and requires a permanent `thumb_media_id`. Producing the bytes in the browser
 * keeps the server from fetching caller-supplied URLs and keeps the payload bounded.
 */

/** Largest decoded cover the publish API accepts (mirrors the server-side bound). */
export const WECHAT_COVER_MAX_BYTES = 1024 * 1024;

/** WeChat cover aspect ratios: 2.35:1 for the content feed, 1:1 for cards. */
export type WechatCoverAspect = '2.35' | '1:1';

export interface CoverRect {
  sx: number;
  sy: number;
  sw: number;
  sh: number;
}

export interface CoverCropInput {
  viewport: { left: number; top: number; width: number; height: number };
  image: { left: number; top: number; width: number; height: number };
  naturalWidth: number;
  naturalHeight: number;
}

/**
 * Maps the visible crop viewport onto source-image pixels.
 *
 * Both rectangles are viewport-space `getBoundingClientRect()` values, so the mapping
 * already includes the CSS translate/zoom transform the cropper applies to the image.
 * Returns `null` when the geometry is unusable or the image no longer covers the viewport.
 */
export function computeCoverCropRect(input: CoverCropInput): CoverRect | null {
  const { viewport, image, naturalWidth, naturalHeight } = input;
  if (
    naturalWidth <= 0 ||
    naturalHeight <= 0 ||
    image.width <= 0 ||
    image.height <= 0 ||
    viewport.width <= 0 ||
    viewport.height <= 0
  ) {
    return null;
  }
  const left = Math.max(viewport.left, image.left);
  const top = Math.max(viewport.top, image.top);
  const right = Math.min(viewport.left + viewport.width, image.left + image.width);
  const bottom = Math.min(viewport.top + viewport.height, image.top + image.height);
  if (right <= left || bottom <= top) {
    return null;
  }
  const scaleX = naturalWidth / image.width;
  const scaleY = naturalHeight / image.height;
  const rect: CoverRect = {
    sx: clamp((left - image.left) * scaleX, 0, naturalWidth),
    sy: clamp((top - image.top) * scaleY, 0, naturalHeight),
    sw: clamp((right - left) * scaleX, 0, naturalWidth),
    sh: clamp((bottom - top) * scaleY, 0, naturalHeight),
  };
  if (rect.sw <= 0 || rect.sh <= 0) {
    return null;
  }
  return rect;
}

/** Output pixel size for one cover aspect; large enough for retina feeds, small enough
 * to stay well under the 1 MiB bound after JPEG encoding. */
export function coverOutputSize(aspect: WechatCoverAspect): { width: number; height: number } {
  if (aspect === '1:1') {
    return { width: 640, height: 640 };
  }
  return { width: 900, height: Math.round(900 / 2.35) };
}

/** Decoded byte size of a base64 data URL payload, without materializing a buffer. */
export function estimateDataUrlDecodedBytes(dataUrl: string): number {
  const separator = dataUrl.indexOf(',');
  if (separator < 0) {
    return 0;
  }
  const payload = dataUrl.slice(separator + 1);
  const padding = payload.endsWith('==') ? 2 : payload.endsWith('=') ? 1 : 0;
  return Math.max(0, Math.floor((payload.length * 3) / 4) - padding);
}

/** True when a cover value is already in the format WeChat accepts. */
export function isWechatCoverDataUrl(value: string): boolean {
  return /^data:image\/(png|jpe?g|gif|bmp);base64,/i.test(value.trim());
}

/** JPEG quality ladder used when the first encode exceeds the byte budget. */
export const COVER_QUALITY_LADDER = [0.9, 0.75, 0.6, 0.45] as const;

/**
 * Reads a locally picked image as a base64 data URL.
 *
 * The crop canvas can only export pixels it is allowed to read. Locally picked files stay
 * same-origin, while Drive-hosted download URLs are cross-origin and the Drive service does
 * not allow the knowledge base origin, so covering from the file itself is the only path
 * that works without a server-side Drive read.
 */
export function readFileAsDataUrl(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(reader.error ?? new Error('cover file could not be read'));
    reader.onload = () => {
      const result = reader.result;
      if (typeof result === 'string' && result.startsWith('data:image/')) {
        resolve(result);
        return;
      }
      reject(new Error('cover file is not an image'));
    };
    reader.readAsDataURL(file);
  });
}

function clamp(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) {
    return min;
  }
  return Math.min(Math.max(value, min), max);
}
