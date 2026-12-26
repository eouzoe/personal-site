import init, { Runtime } from 'display_runtime';
const W = 1920, H = 1080;
const cv = document.getElementById('cv');
const ctx = cv.getContext('2d');
const hud = document.getElementById('hud');
const img = new ImageData(W, H);
let rt = null, pageH = 864, scroll = 0, lastScroll = -1, frames = 0, fps = 0, last = performance.now();

const WASM_SHA384 = '__WASM_SHA384__';
async function load() {
  const wasmBytes = new Uint8Array(await (await fetch('./pkg/display_runtime_bg.wasm')).arrayBuffer());
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-384', wasmBytes));
  const hex = Array.from(digest, (b) => b.toString(16).padStart(2, '0')).join('');
  if (hex !== WASM_SHA384) { hud.textContent = 'wasm integrity mismatch'; return; }
  await init({ module_or_path: wasmBytes });
  rt = new Runtime(W, H);
  const rle = new Uint8Array(await (await fetch('page.rle')).arrayBuffer());
  const pal = new Uint8Array(await (await fetch('palette.bin')).arrayBuffer());
  const stats = await (await fetch('stats.txt')).text();
  const m = stats.match(/page \d+x(\d+)/);
  if (m) pageH = Number(m[1]);
  rt.set_palette(pal);
  const decoded = rt.load_page_rle(rle, W, pageH);
  hud.textContent = `decoded=${decoded} bytes, starting...`;
  requestAnimationFrame(frame);
}

function frame(now) {
  if (now - last >= 1000) { fps = frames; frames = 0; last = now; }
  frames++;
  const maxScroll = Math.max(0, pageH - H);
  scroll = Math.max(0, Math.min(scroll, maxScroll));
  if (scroll !== lastScroll) {
    rt.expand_rows(scroll, 0, H);
    img.data.set(rt.fb_rows(0, H), 0);
    ctx.putImageData(img, 0, 0);
    lastScroll = scroll;
  }
  hud.textContent = `fps=${fps} scroll=${scroll}/${maxScroll} ops=${rt.ops()} expanded_px=${rt.pixels_expanded()}`;
  requestAnimationFrame(frame);
}

addEventListener('wheel', (e) => { scroll += Math.sign(e.deltaY) * 36; }, { passive: true });
addEventListener('keydown', (e) => {
  if (e.key === 'ArrowDown' || e.key === 'j') scroll += 48;
  if (e.key === 'ArrowUp' || e.key === 'k') scroll -= 48;
  if (e.key === ' ') scroll += H - 80;
});
load().catch((e) => { hud.textContent = 'error: ' + e; });
