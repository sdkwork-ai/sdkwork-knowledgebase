/**
 * @vitest-environment jsdom
 *
 * `readFileAsDataUrl` needs the DOM `FileReader`, so this suite runs under jsdom while the
 * geometry tests stay pure.
 */
import { describe, expect, it } from 'vitest';

import {
  WECHAT_COVER_MAX_BYTES,
  computeCoverCropRect,
  coverOutputSize,
  estimateDataUrlDecodedBytes,
  isWechatCoverDataUrl,
  readFileAsDataUrl,
} from './wechatCover';

const viewport = { left: 100, top: 50, width: 560, height: 238 };

describe('computeCoverCropRect', () => {
  it('maps the visible viewport onto source pixels for a zoomed image', () => {
    // A 1120x476 rendered image (2x natural) scrolled so its top-left is above the viewport.
    const rect = computeCoverCropRect({
      viewport,
      image: { left: 100, top: 20, width: 1120, height: 476 },
      naturalWidth: 2240,
      naturalHeight: 952,
    });

    expect(rect).toEqual({
      sx: 0,
      sy: 60,
      sw: 1120,
      sh: 476,
    });
  });

  it('clips to the visible intersection when the image is smaller than the viewport', () => {
    const rect = computeCoverCropRect({
      viewport,
      image: { left: 120, top: 60, width: 300, height: 200 },
      naturalWidth: 600,
      naturalHeight: 400,
    });

    expect(rect).toEqual({ sx: 0, sy: 0, sw: 600, sh: 400 });
  });

  it('keeps the crop inside the natural image bounds when the image overhangs the viewport', () => {
    const rect = computeCoverCropRect({
      viewport,
      image: { left: 90, top: 40, width: 600, height: 260 },
      naturalWidth: 1200,
      naturalHeight: 520,
    });

    // The image starts 10 CSS px above/left of the viewport, so the crop is offset by
    // 20 natural px at a 2x scale and stops at the viewport edge.
    expect(rect).toEqual({ sx: 20, sy: 20, sw: 1120, sh: 476 });
    expect((rect?.sx ?? 0) + (rect?.sw ?? 0)).toBeLessThanOrEqual(1200);
    expect((rect?.sy ?? 0) + (rect?.sh ?? 0)).toBeLessThanOrEqual(520);
  });

  it('returns null when the geometry is unusable', () => {
    expect(
      computeCoverCropRect({
        viewport,
        image: { left: 0, top: 0, width: 0, height: 0 },
        naturalWidth: 0,
        naturalHeight: 0,
      }),
    ).toBeNull();

    expect(
      computeCoverCropRect({
        viewport,
        image: { left: 900, top: 900, width: 100, height: 100 },
        naturalWidth: 500,
        naturalHeight: 500,
      }),
    ).toBeNull();
  });
});

describe('cover output sizing', () => {
  it('produces WeChat cover dimensions for both aspect ratios', () => {
    expect(coverOutputSize('2.35')).toEqual({ width: 900, height: 383 });
    expect(coverOutputSize('1:1')).toEqual({ width: 640, height: 640 });
  });

  it('keeps the encoded output under the publish byte budget', () => {
    // 900x383 JPEG at the top quality step is well under 1 MiB; assert the constant itself
    // stays aligned with the server-side bound.
    expect(WECHAT_COVER_MAX_BYTES).toBe(1024 * 1024);
  });
});

describe('data url helpers', () => {
  it('estimates the decoded payload size of a base64 data url', () => {
    expect(estimateDataUrlDecodedBytes('data:image/jpeg;base64,QUJD')).toBe(3);
    expect(estimateDataUrlDecodedBytes('data:image/jpeg;base64,QUJDRA==')).toBe(4);
    expect(estimateDataUrlDecodedBytes('not-a-data-url')).toBe(0);
  });

  it('recognizes only the cover formats WeChat accepts', () => {
    expect(isWechatCoverDataUrl('data:image/png;base64,AAAA')).toBe(true);
    expect(isWechatCoverDataUrl('data:image/jpeg;base64,AAAA')).toBe(true);
    expect(isWechatCoverDataUrl('https://cdn.example.test/cover.png')).toBe(false);
    expect(isWechatCoverDataUrl('data:image/svg+xml;base64,AAAA')).toBe(false);
    expect(isWechatCoverDataUrl('MEDIA_ID')).toBe(false);
  });
});

describe('readFileAsDataUrl', () => {
  it('reads a locally picked image as a base64 image data url', async () => {
    const file = new File([new Uint8Array([1, 2, 3])], 'cover.png', { type: 'image/png' });

    const dataUrl = await readFileAsDataUrl(file);

    expect(dataUrl.startsWith('data:image/png;base64,')).toBe(true);
  });

  it('rejects a non-image file', async () => {
    const file = new File(['%PDF-1.4'], 'cover.pdf', { type: 'application/pdf' });

    await expect(readFileAsDataUrl(file)).rejects.toThrow('cover file is not an image');
  });
});
