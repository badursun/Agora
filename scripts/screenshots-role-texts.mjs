// ADR-0188 (fork): a project's own instructions for each built-in role, in both themes of the gallery (`#/gallery`), at a desktop and a
// phone width, then the leader's text being written. Screenshots: docs/ux/screens/role-texts-{dark,light}{,-narrow}.png and
// role-texts-edit-{dark,light}.png. It also checks that nothing scrolls sideways and that the text uses no internal words.
//   cd apps/web && npm run build
//   PW_DIR=<dir with node_modules/playwright-core> node scripts/screenshots-role-texts.mjs [dist] [outdir]
import { createServer } from 'node:http';
import { existsSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { extname, join } from 'node:path';
import { hubHeaders } from './hub-headers.mjs';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const dist = process.argv[2] ?? join(root, 'apps/web/dist');
const out = process.argv[3] ?? join(root, 'docs/ux/screens');
const { chromium } = createRequire(join(process.env.PW_DIR ?? '.', 'x.js'))('playwright-core');
const exe = process.env.CHROME ?? `${process.env.HOME}/.cache/ms-playwright/chromium-1259/chrome-linux64/chrome`;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml' };
const server = createServer((req, res) => {
  const url = (req.url ?? '/').split('?')[0];
  const path = join(dist, url === '/' ? 'index.html' : url);
  if (!existsSync(path)) { res.writeHead(404, hubHeaders(url, false)).end(); return; }
  res.writeHead(200, { ...hubHeaders(url, true, req.headers.host), 'content-type': types[extname(path)] ?? 'application/octet-stream' }).end(readFileSync(path));
}).listen(0, '127.0.0.1');
await new Promise((r) => server.once('listening', r));
const browser = await chromium.launch({ executablePath: exe, args: ['--no-sandbox'] });
let failed = 0;
const check = (ok, what) => { console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`); if (!ok) failed++; };
try {
  for (const [width, suffix] of [[1280, ''], [390, '-narrow']]) {
    const ctx = await browser.newContext({ viewport: { width, height: 1400 }, locale: 'en-US', hasTouch: width < 600 });
    await ctx.addInitScript(() => { try { localStorage.setItem('agora.attention.mode', 'off'); } catch { /* the default then */ } });
    const page = await ctx.newPage();
    await page.goto(`http://127.0.0.1:${server.address().port}/#/gallery`);
    await page.addStyleTag({ content: '.sticky { position: static !important; }' });
    for (const theme of ['dark', 'light']) {
      const box = page.locator(`.theme-panel[data-theme="${theme}"] [data-polish-role-texts]`);
      await box.locator('[data-role-text="reviewer"]').waitFor({ timeout: 15000 });
      await box.scrollIntoViewIfNeeded();
      const text = (await box.locator('[data-role-texts]').textContent()) ?? '';
      check(text.includes('threat model'), `${theme}${suffix}: the reviewer's text shows`);
      check(!/\b(grant|binding|mesh|node|hub|run id|specialist)\b/i.test(text), `${theme}${suffix}: no internal words`);
      check(!(await box.evaluate((el) => el.scrollWidth > el.clientWidth + 1)), `${theme}${suffix}: nothing scrolls sideways`);
      const shot = join(out, `role-texts-${theme}${suffix}.png`);
      await box.locator('[data-role-texts]').screenshot({ path: shot });
      console.log(shot);
      if (!suffix) {
        await box.locator('[data-role-text="leader"] button', { hasText: 'Write' }).click();
        await box.locator('[data-role-text="leader"] textarea').fill('Give every open task to an idle agent.\nTell the owner about blockers.');
        const edit = join(out, `role-texts-edit-${theme}.png`);
        await box.locator('[data-role-text="leader"]').screenshot({ path: edit });
        console.log(edit);
      }
    }
    await ctx.close();
  }
} finally {
  await browser.close();
  server.close();
}
process.exit(failed ? 1 : 0);
