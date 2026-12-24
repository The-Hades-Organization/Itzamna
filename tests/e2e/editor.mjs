import { URL, check, finish, launch, settle } from './browser.mjs';

const browser = await launch();
const page = await browser.newPage();
await page.setViewport({ width: 1600, height: 1000 });
const errors = [];
page.on('pageerror', e => errors.push(String(e)));
page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });

await page.goto(URL, { waitUntil: 'networkidle0' });

const sections = () => page.$$eval('.pb-canvas > [data-pb-block]', els => els.length);
const heroTitle = () => page.$eval('.pb-canvas h1', el => el.textContent.trim());

// --- hydration: only a hydrated app responds to a click ---
const before = await sections();
check('SSR renders the 8 starter blocks', before === 8, `counted ${before}`);

await page.evaluate(() => document.querySelector('[data-pb-palette="stats"]').click());
await settle(300);
const afterAdd = await sections();
check('clicking the palette adds a block (hydrated wasm)', afterAdd === before + 1, `${before} -> ${afterAdd}`);

// --- undo ---
await page.keyboard.down('Control'); await page.keyboard.press('KeyZ'); await page.keyboard.up('Control');
await settle(300);
const afterUndo = await sections();
check('Ctrl+Z undoes the insertion', afterUndo === before, `${afterAdd} -> ${afterUndo}`);

// --- redo ---
await page.keyboard.down('Control'); await page.keyboard.down('Shift');
await page.keyboard.press('KeyZ');
await page.keyboard.up('Shift'); await page.keyboard.up('Control');
await settle(300);
check('Ctrl+Shift+Z redoes it', (await sections()) === before + 1);
await page.keyboard.down('Control'); await page.keyboard.press('KeyZ'); await page.keyboard.up('Control');
await settle(300);

// --- selection by click ---
await page.click('.pb-canvas [data-pb-block]:nth-of-type(2)');
await settle(200);
const ringed = await page.$$eval('.pb-canvas [data-pb-block]',
  els => els.filter(e => e.className.includes('ring-2')).length);
check('a click selects exactly one block', ringed === 1, `${ringed} with ring-2`);

// --- inline editing ---
const titleBefore = await heroTitle();
const span = await page.$('.pb-canvas h1 .pb-editable');
check('the hero title is editable', span !== null);
if (span) {
  await span.click();
  await page.keyboard.press('End');
  await page.keyboard.type(' EDITED');
  const duringTyping = await heroTitle();
  check('text shows up while typing', duringTyping.includes('EDITED'), duringTyping.slice(-24));
  // blur: click outside
  await page.click('.pb-canvas h1', { offset: { x: 2, y: 2 } });
  await page.evaluate(() => document.activeElement.blur());
  await settle(400);
  const committed = await heroTitle();
  check('the value survives the blur', committed.includes('EDITED'), committed.slice(-24));

  await page.keyboard.down('Control'); await page.keyboard.press('KeyZ'); await page.keyboard.up('Control');
  await settle(400);
  const reverted = await heroTitle();
  check('Ctrl+Z undoes the whole edit at once', reverted === titleBefore, `"${reverted.slice(-24)}"`);
}

// --- viewport ---
await page.evaluate(() => document.querySelector('[data-pb-viewport="390"]').click());
await settle(400);
const w = await page.$eval('.pb-canvas', el => Math.round(el.getBoundingClientRect().width));
check('the phone preview narrows the canvas', w > 380 && w < 400, `${w}px`);

check('no console errors', errors.length === 0, errors.slice(0, 2).join(' | '));

await finish(browser);
