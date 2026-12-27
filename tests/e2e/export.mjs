// Adds every block to a page, with a player in one video and an address that is not one in
// another, and exports it with the button. `OUT` is where the zip goes.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { URL, check, finish, launch, settle } from './browser.mjs';

const browser = await launch();
const page = await browser.newPage();
await page.setViewport({ width: 1600, height: 1000 });
const downloads = fs.mkdtempSync(path.join(os.tmpdir(), 'itzamna-export-'));
const session = await browser.target().createCDPSession();
await session.send('Browser.setDownloadBehavior', { behavior: 'allow', downloadPath: downloads });

await page.goto(URL, { waitUntil: 'networkidle0' });
const kinds = await page.$$eval('[data-pb-palette]', els => els.map(e => e.dataset.pbPalette));
for (const kind of kinds) {
  await page.$eval(`[data-pb-palette="${kind}"]`, el => el.click());
  await settle(60);
}
await page.$eval('[data-pb-palette="video"]', el => el.click());
await settle();
for (const [i, address] of ['http://127.0.0.1:9/embed/1', 'data:text/plain,hello'].entries()) {
  await page.$$eval('.pb-canvas > [data-pb-kind="video"]', (all, n) => all[n].click(), i);
  await settle();
  await page.$eval('aside input[placeholder^="https://www.youtube.com/embed/"]', (input, text) => {
    input.value = text;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, address);
  await settle();
}
await page.$eval('.pb-canvas > [data-pb-kind="contact_form"]', el => el.click());
await settle();
const note = await page.$eval('[data-pb="inspector"]', el => el.textContent);
check('the panel of a form says where it goes', note.includes('data/forms.jsonl'));

await page.click('[data-pb="export"]');
let zip;
for (let i = 0; i < 40 && !zip; i++) {
  await settle(250);
  zip = fs.readdirSync(downloads).find(name => name.endsWith('.zip'));
}
check('the button downloads the project', Boolean(zip), zip);
if (zip && process.env.OUT) fs.copyFileSync(path.join(downloads, zip), process.env.OUT);
fs.rmSync(downloads, { recursive: true });
await finish(browser);
