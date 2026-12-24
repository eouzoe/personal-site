import { chromium } from "playwright";

const base = process.argv[2] || "http://127.0.0.1:8793";
const pages = ["/", "/a/sample.html"];
let failed = false;

function lum(rgb) {
  const lin = (c) => {
    const s = c / 255;
    return s <= 0.04045 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2]);
}

function parseRgb(text) {
  const m = text.match(/\d+/g);
  return m ? m.slice(0, 3).map(Number) : null;
}

const browser = await chromium.launch();
for (const path of pages) {
  const page = await browser.newPage({ viewport: { width: 375, height: 667 } });
  await page.goto(base + path, { waitUntil: "load" });
  const title = await page.title();
  if (!title.trim()) {
    console.log(`FAIL ${path} missing title`);
    failed = true;
  }
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth > 376);
  if (overflow) {
    console.log(`FAIL ${path} horizontal overflow at 375px`);
    failed = true;
  }
  const ratios = await page.evaluate(() => {
    const out = [];
    const check = (sel) => {
      const el = document.querySelector(sel);
      if (!el) return;
      const cs = getComputedStyle(el);
      out.push([sel, cs.color, cs.backgroundColor]);
    };
    check("body");
    check(".meta");
    check(".stamp");
    return out;
  });
  const bg = parseRgb(await page.evaluate(() => getComputedStyle(document.body).backgroundColor));
  for (const [sel, fgText] of ratios) {
    const fg = parseRgb(fgText);
    if (!fg || !bg) continue;
    const hi = Math.max(lum(fg), lum(bg));
    const lo = Math.min(lum(fg), lum(bg));
    const ratio = (hi + 0.05) / (lo + 0.05);
    console.log(`${path} ${sel} contrast ${ratio.toFixed(2)}`);
    if (ratio < 4.5) {
      console.log(`FAIL ${path} ${sel} contrast ${ratio.toFixed(2)} < 4.5`);
      failed = true;
    }
  }
  await page.close();
}
await browser.close();
process.exit(failed ? 1 : 0);
