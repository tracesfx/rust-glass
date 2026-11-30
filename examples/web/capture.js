// Opens the web example in headless Chromium with WebGPU, optionally clicks,
// and writes the frame the page read back from WebGPU as raw RGBA. With
// `?capture=N` in the address the page draws offscreen and reads back frame
// N, since headless Chromium cannot show or read a WebGPU canvas.
//
//   python3 -m http.server 8765 -d examples/web &
//   node examples/web/capture.js "http://localhost:8765/?capture=200" out '[[107,131]]'
//   convert -size 1100x720 -depth 8 rgba:out.rgba out.png
//
// Needs Playwright with Chromium.
const { chromium } = require('playwright');
const fs = require('fs');
const [url, out, clicksJson] = process.argv.slice(2);
const clicks = clicksJson ? JSON.parse(clicksJson) : [];
(async () => {
  const browser = await chromium.launch({ args: ['--enable-unsafe-webgpu', '--enable-features=Vulkan'] });
  const page = await browser.newPage({ viewport: { width: 1100, height: 720 } });
  page.on('console', (m) => console.log('console:', m.text()));
  page.on('pageerror', (e) => console.log('pageerror:', e.message));
  // Log why the browser rejects a buffer mapping, which wgpu reports only
  // as a generic error.
  await page.addInitScript(() => {
    const map = GPUBuffer.prototype.mapAsync;
    GPUBuffer.prototype.mapAsync = function (...args) {
      const p = map.apply(this, args);
      p.catch((e) => console.log('mapAsync rejected:', e && e.name, e && e.message, 'size', this.size, 'state', this.mapState, 'args', JSON.stringify(args)));
      return p;
    };
  });
  await page.goto(url);
  await page.waitForTimeout(2500);
  for (const [x, y] of clicks) {
    await page.mouse.click(x, y);
    await page.waitForTimeout(400);
  }
  await page.waitForFunction(() => window.__capture, null, { timeout: 120000 });
  const c = await page.evaluate(() => ({
    width: window.__capture.width, height: window.__capture.height, format: window.__capture.format,
    rgba: Array.from(window.__capture.rgba),
  }));
  fs.writeFileSync(out + '.rgba', Buffer.from(c.rgba));
  console.log(`size ${c.width}x${c.height} ${c.format}`);
  await browser.close();
})();
