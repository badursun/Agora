// Screenshots of the Start an agent window (ADR-0052, docs/ux/main-window.md) and of an agent pane's info row, from the web app's
// development page (no hub: demo machines, folders, agents and conversations; nothing is sent). Needs the dev server and playwright-core
// with a Chromium:
//   cd apps/web && npx vite --port 5199 &
//   PW_DIR=<dir with node_modules/playwright-core> CHROME=<chrome> node scripts/screenshots-start-window.mjs http://127.0.0.1:5199/ [outdir]
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { openStart } from './browser-harness.mjs';
const base = process.argv[2] ?? 'http://127.0.0.1:5199/';
const out = process.argv[3] ?? fileURLToPath(new URL('../docs/ux/screens', import.meta.url));
const { chromium } = createRequire(join(process.env.PW_DIR ?? '.', 'x.js'))('playwright-core');
const exe = process.env.CHROME ?? `${process.env.HOME}/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome`;
const browser = await chromium.launch({ executablePath: exe, args: ['--no-sandbox'] });
const skip = '[data-start-card=skip-permissions]';

for (const scheme of ['dark', 'light']) {
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme: scheme })).newPage();
  const shot = async (name) => { await page.mouse.move(2, 2); await page.waitForTimeout(350); await page.screenshot({ path: join(out, `${name}-${scheme}.png`) }); };
  await page.goto(base);
  await openStart(page);
  const start = page.getByRole('dialog', { name: 'Start an agent' });
  await start.getByRole('combobox', { name: 'Machine' }).click();
  await shot('start-machines');
  await page.keyboard.press('Escape');
  await start.getByRole('tab', { name: 'Browse' }).click();
  await start.locator('.folder-browser__list button').first().waitFor();
  await shot('start-browse');
  await start.getByRole('button', { name: 'Use this folder', exact: true }).click();
  await start.locator('[data-kind=codex]').click();
  await start.locator('[data-start-account=""]').waitFor();
  await shot('start-redesign-agent');
  await start.getByRole('tab', { name: /^Not installed/ }).click();
  await start.locator('[data-missing-kind] summary').first().click();
  await shot('start-redesign-missing');
  await start.getByRole('tab', { name: /^Installed/ }).click();
  await start.locator('[data-kind=claude-code]').click();
  await start.locator('[data-start-card=continue]').click();
  await start.locator('[data-start-session=""]').waitFor();
  await shot('start-earlier');
  await start.locator(skip).click();
  await shot('start-redesign-confirm');
  await page.getByRole('button', { name: 'Skip permissions', exact: true }).click();
  await shot('start-redesign-noask');
  await page.keyboard.press('Escape');
  await start.waitFor({ state: 'detached' });
  await page.getByText('claude · teal', { exact: true }).locator('visible=true').first().click();
  const row = page.locator('.info-cells').locator('visible=true').first();
  await row.waitFor();
  await page.waitForTimeout(400);
  const box = await row.boundingBox();
  await page.screenshot({ path: join(out, `pane-info-row-${scheme}.png`), clip: { x: Math.max(0, box.x - 8), y: Math.max(0, box.y - 60), width: Math.min(box.width + 16, 1280 - box.x), height: 100 } });
  await page.context().close();

  // A phone: the keyboard is played by a shorter visual viewport, as iOS does it.
  const phone = await (await browser.newContext({ viewport: { width: 390, height: 700 }, colorScheme: scheme, hasTouch: true, isMobile: true, deviceScaleFactor: 2 })).newPage();
  await phone.addInitScript(() => {
    const height = Object.getOwnPropertyDescriptor(VisualViewport.prototype, 'height').get;
    Object.defineProperty(VisualViewport.prototype, 'height', { get() { return height.call(this) - (window.__keyboard ?? 0); } });
  });
  const keyboard = (height) => phone.evaluate((h) => { window.__keyboard = h; window.visualViewport.dispatchEvent(new Event('resize')); }, height);
  const pocket = async (name, height = 700) => { await phone.waitForTimeout(350); await phone.screenshot({ path: join(out, `${name}-phone-${scheme}.png`), clip: { x: 0, y: 0, width: 390, height } }); };
  await phone.goto(base);
  await phone.locator('.phone__bottom').getByText('Agents', { exact: true }).tap();
  await phone.locator('.phone__top').getByRole('button', { name: 'Start an agent' }).tap();
  const small = phone.getByRole('dialog', { name: 'Start an agent' });
  await small.getByRole('tab', { name: 'Browse' }).tap();
  await small.locator('.folder-browser__list button').first().waitFor();
  await pocket('start-browse');
  await small.getByRole('button', { name: 'New folder…' }).tap();
  await small.getByRole('textbox', { name: 'Folder name' }).fill('payments-api');
  await keyboard(320);
  await pocket('start-new-folder', 380);
  await small.getByRole('button', { name: "Don't make a folder" }).tap();
  await keyboard(0);
  await small.locator('[data-start-use-folder]').tap();
  await small.locator('[data-kind=codex]').waitFor();
  await pocket('start-redesign-agent');
  await small.locator('[data-start-card=continue]').tap();
  await small.locator(skip).tap();
  await pocket('start-redesign-confirm');
  await phone.getByRole('button', { name: 'Skip permissions', exact: true }).tap();
  await small.locator('[data-start-column=agent] [data-start-open]').tap();
  await pocket('start-redesign-noask');
  await phone.context().close();
}
await browser.close();
