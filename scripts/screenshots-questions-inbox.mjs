// Screenshots of the agents' questions inbox (ADR-0187, fork) in both themes, from the demo window with `?demo-questions`: the notice
// in the bottom corner, and the inbox open with two questions (project, agent, card, when, why, an answer box). Needs the dev server,
// and playwright-core with a Chromium:
//   cd apps/web && npx vite --port 5199 &
//   PW_DIR=<dir with node_modules/playwright-core> CHROME=<chrome> node scripts/screenshots-questions-inbox.mjs http://localhost:5199/ [outdir]
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
const base = process.argv[2] ?? 'http://localhost:5199/';
const out = process.argv[3] ?? fileURLToPath(new URL('../docs/ux/screens', import.meta.url));
const { chromium } = createRequire(join(process.env.PW_DIR ?? '.', 'x.js'))('playwright-core');
const exe = process.env.CHROME ?? `${process.env.HOME}/.cache/ms-playwright/chromium-1259/chrome-linux64/chrome`;
const browser = await chromium.launch({ executablePath: exe, args: ['--no-sandbox'] });
for (const scheme of ['dark', 'light']) {
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme, deviceScaleFactor: 2 });
  const page = await ctx.newPage();
  await page.goto(`${base}?demo-questions#/demo`);
  const badge = page.locator('[data-questions-badge]');
  await badge.waitFor({ timeout: 15000 });
  await page.waitForTimeout(900);
  await page.keyboard.press('Escape');
  await page.mouse.move(0, 0);
  await page.screenshot({ path: join(out, `questions-badge-${scheme}.png`) });
  await badge.click();
  await page.locator('[data-question]').first().waitFor({ timeout: 5000 });
  await page.waitForTimeout(300);
  await page.locator('[data-questions-inbox]').screenshot({ path: join(out, `questions-inbox-${scheme}.png`) });
  await ctx.close();
}
await browser.close();
