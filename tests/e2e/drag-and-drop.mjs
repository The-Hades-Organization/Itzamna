import { URL, check, finish, firefox, launch, settle } from './browser.mjs';

const browser = await launch();
const page = await browser.newPage();
// Tall enough in Firefox for both ends of a drag: the mouse cannot leave the window.
await page.setViewport({ width:1600, height: firefox ? 4000 : 1200 });
const notFound = [];
page.on('response', r => { if (r.status() === 404) notFound.push(r.url()); });
await page.goto(URL, { waitUntil:'networkidle0' });
if (!firefox) await page.setDragInterception(true);

const kinds = () => page.$$eval('.pb-canvas > [data-pb-block]',
  els => els.map(e => e.dataset.pbKind));
const frames = () => page.$$('.pb-canvas > [data-pb-block]');
/** Index of the slot currently marked as the destination, or null. */
const activeSlot = () => page.evaluate(() => {
  const el = [...document.querySelectorAll('.pb-canvas > [data-pb-slot]')]
    .find(e => e.className.includes('bg-primary'));
  return el ? Number(el.dataset.pbSlot) : null;
});

/**
 * Drags `src` and drops it on `target`.
 * Returns the index the indicator was marking at the moment of the drop — the
 * invariant that matters is that the block lands exactly there, and not at a
 * position recomputed afterwards.
 */
async function dragOnto(src, target) {
  if (firefox) return dragWithMouse(src, target);
  const data = await src.drag({ x: 0, y: 0 });
  await target.dragEnter(data);
  await target.dragOver(data);
  await settle(150);
  const promised = await activeSlot();
  await target.drop(data);
  await page.mouse.up().catch(() => {});
  await settle();
  return promised;
}

/**
 * The same in Firefox, which has no drag interception. The mouse starts a real
 * drag and moves it over the canvas, but headless Firefox never delivers the
 * drop, on any page. Only that last event is dispatched by hand.
 */
async function dragWithMouse(src, target) {
  const center = async el => {
    const { x, y, width, height } = await el.boundingBox();
    return [x + width / 2, y + height / 2];
  };
  const [x, y] = await center(src);
  const [tx, ty] = await center(target);
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 10, y + 10, { steps: 3 });
  await page.mouse.move(tx, ty, { steps: 10 });
  await settle(150);
  const promised = await activeSlot();
  await page.mouse.up();
  await src.evaluate((from, to, clientX, clientY) => {
    const event = type => new DragEvent(type, { bubbles: true, cancelable: true, clientX, clientY });
    to.dispatchEvent(event('drop'));
    from.dispatchEvent(event('dragend'));
  }, target, tx, ty);
  await settle();
  return promised;
}

/** Finds a palette item by the kind of block, which is the same in every language. */
const palette = kind => page.$(`[data-pb-palette="${kind}"]`);

const start = await kinds();
check('the starter page has 8 blocks', start.length === 8, start.join(','));

// --- insert from the palette ---
let promised = await dragOnto(await palette('stats'), (await frames())[2]);
check('the indicator marks a position during the drag', promised !== null, `slot ${promised}`);
let now = await kinds();
check('the new block was inserted', now.length === 9, `${now.length} blocks`);
check('the block landed exactly where the indicator promised',
      now[promised] === 'stats', `slot ${promised} -> ${now[promised]}`);
check('the indicator goes away after the drop', (await activeSlot()) === null);

// --- reorder ---
const from = now.indexOf('stats');
const h = await (await frames())[from].$('[draggable="true"]');
promised = await dragOnto(h, (await frames())[6]);
now = await kinds();
check('reordering neither duplicates nor loses blocks', now.length === 9, `${now.length} blocks`);
check('the reordered block landed where the indicator promised',
      now[promised] === 'stats' || now[promised - 1] === 'stats',
      `slot ${promised} -> ${now.slice(Math.max(0,promised-1), promised+1).join(',')}`);

// --- accessible fallback ---
const first = (await kinds())[0];
await page.evaluate(() => document.querySelector('.pb-canvas > [data-pb-block]').click());
await settle(200);
await page.evaluate(() => [...document.querySelector('.pb-canvas > [data-pb-block]')
  .querySelectorAll('button')].find(b => b.textContent.trim() === '↓').click());
await settle();
check('the ↓ button moves the block one position', (await kinds())[1] === first, (await kinds()).slice(0,3).join(','));

// --- duplicate and remove ---
const n = (await kinds()).length;
await page.evaluate(() => [...document.querySelector('.pb-canvas > [data-pb-block]')
  .querySelectorAll('button')].find(b => b.textContent.trim() === '⧉').click());
await settle();
check('the ⧉ button duplicates', (await kinds()).length === n + 1, `${n} -> ${(await kinds()).length}`);
await page.evaluate(() => [...document.querySelector('.pb-canvas > [data-pb-block]')
  .querySelectorAll('button')].find(b => b.textContent.trim() === '✕').click());
await settle();
check('the ✕ button removes', (await kinds()).length === n);

check('no 404s', notFound.length === 0, notFound.join(','));

await finish(browser);
