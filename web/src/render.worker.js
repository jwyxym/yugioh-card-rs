import init, { RasterCard } from 'yugioh-card-rs';
import wasmUrl from 'yugioh-card-rs/yugioh_card_bg.wasm?url';

const limit = 64 * 1024 * 1024;
const assets = new Map();
const pending = new Map();
let cacheBytes = 0;
let ready;

async function fetchBytes(url, label) {
  let response;
  try {
    response = await fetch(url);
  } catch (error) {
    throw new Error(`无法加载${label}：${error.message}`);
  }
  if (!response.ok) throw new Error(`无法加载${label}（HTTP ${response.status}）`);
  return new Uint8Array(await response.arrayBuffer());
}

async function loadAsset(root, key) {
  const url = new URL(key, root).href;
  if (assets.has(url)) {
    const bytes = assets.get(url);
    assets.delete(url);
    assets.set(url, bytes);
    return bytes;
  }
  if (!pending.has(url)) {
    pending.set(url, fetchBytes(url, `素材 ${key}`).then((bytes) => {
      if (bytes.byteLength <= limit) {
        while (cacheBytes + bytes.byteLength > limit) {
          const first = assets.keys().next().value;
          cacheBytes -= assets.get(first).byteLength;
          assets.delete(first);
        }
        assets.set(url, bytes);
        cacheBytes += bytes.byteLength;
      }
      return bytes;
    }).finally(() => pending.delete(url)));
  }
  return pending.get(url);
}

self.addEventListener('message', async ({ data: { id, kind, cardData, root, artwork } }) => {
  let card;
  try {
    ready ??= init({ module_or_path: new URL(wasmUrl, self.location.href) }).catch((error) => {
      ready = undefined;
      throw error;
    });
    await ready;
    card = new RasterCard(kind, JSON.stringify(cardData));
    const image = card.usesArtwork() && artwork
      ? fetchBytes(artwork, '主图（请确认图片地址允许跨域读取）')
      : new Uint8Array();
    const [bytes, needed] = await Promise.all([
      image,
      Promise.all(card.requiredAssets().map(async (key) => [key, await loadAsset(root, key)])),
    ]);
    for (const [key, data] of needed) card.setAsset(key, data);
    const png = card.renderPng(bytes);
    self.postMessage({ id, png }, [png.buffer]);
  } catch (error) {
    self.postMessage({ id, error: error instanceof Error ? error.message : String(error) });
  } finally {
    card?.free();
  }
});
