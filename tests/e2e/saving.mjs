// What happens to an edit that is not saved yet: switching pages, slow and
// failed saves, closing the tab. Creates pages, so run it against a scratch
// database.
import { URL, check, finish, launch, settle } from './browser.mjs';

const browser = await launch();
const page = await browser.newPage();
await page.setViewport({ width: 1600, height: 1000 });
const errors = [];
page.on('pageerror', e => errors.push(String(e)));

// Records every save and can hold or fail it. Done inside the page because
// request interception does not expose the body in every browser.
await page.evaluateOnNewDocument(() => {
  const real = window.fetch;
  window.saves = [];
  window.fetch = async (input, init) => {
    const request = new Request(input, init);
    if (!request.url.includes('/api/save_document')) return real(request);
    const { id, doc } = await request.clone().json();
    window.saves.push({ id, name: doc.name, blocks: doc.blocks.length });
    if (window.failSaves) throw new TypeError('offline');
    const response = await real(request);
    if (window.holdSaves) await new Promise(r => { window.release = r; });
    return response;
  };
});
await page.goto(URL, { waitUntil: 'networkidle0' });

const blocks = () => page.$$eval('.pb-canvas > [data-pb-block]', els => els.length);
const saveState = () => page.$eval('[data-pb-save]', e => e.dataset.pbSave);
const saves = () => page.evaluate(() => window.saves);
const add = kind => page.evaluate(k => document.querySelector(`[data-pb-palette="${k}"]`).click(), kind);
const options = () => page.$$eval('[data-pb="page-switcher"] option',
  els => els.map(e => ({ id: e.value, name: e.textContent.trim(), selected: e.selected })));
const current = async () => (await options()).find(o => o.selected);
const switchTo = id => page.select('[data-pb="page-switcher"]', id);
const set = (name, value) => page.evaluate((n, v) => { window[n] = v; }, name, value);
const rename = name => page.$eval('[data-pb="page-name"]', (el, value) => {
  el.value = value;
  el.dispatchEvent(new Event('change', { bubbles: true }));
}, name);
/** What a real attempt to close the tab would get: whether the page objects. */
const closingIsBlocked = () => page.evaluate(() =>
  !window.dispatchEvent(new Event('beforeunload', { cancelable: true })));

// --- a second page to switch to ---
const first = (await current()).id;
await page.evaluate(() => document.querySelector('[data-pb="new-page"]').click());
await settle(900);
const second = (await current()).id;
check('the switcher follows the new page', second !== first);
check('opening pages saves nothing', (await saves()).length === 0);
check('closing the tab is free when all is saved', !(await closingIsBlocked()));

// --- switching with a pending edit ---
await add('stats');
await settle(100);
check('the edit is still pending', (await saveState()) === 'pending', await saveState());
check('closing the tab with an unsaved edit asks first', await closingIsBlocked());
await settle(1500);
await add('quote');
await switchTo(first);
await settle(900);
check('the other page opened', (await blocks()) === 8 && (await current()).id === first);
const sent = await saves();
check('the pending edit was saved under its own page',
  sent.at(-1).id === second && sent.at(-1).blocks === 10, JSON.stringify(sent));
await settle(1600);
check('the page just opened is not saved without changes',
  (await saves()).every(s => s.id === second));
await switchTo(second);
await settle(900);
check('coming back finds the edit', (await blocks()) === 10, `${await blocks()} blocks`);

// --- renaming ---
await rename('Renamed page');
await settle(2000);
const names = (await options()).map(o => o.name);
check('the list shows the new name after the save', names.includes('Renamed page'), names.join(' | '));

// --- an edit made while a save is on its way ---
await set('holdSaves', true);
await add('stats');
await settle(1500);
check('the save is on its way', (await saveState()) === 'saving', await saveState());
await add('stats');
await settle(100);
await page.evaluate(() => { window.holdSaves = false; window.release(); });
await settle(200);
check('the answer of an old save does not hide a newer edit',
  (await saveState()) === 'pending', await saveState());
await settle(1800);
check('the newer edit is saved next',
  (await saveState()) === 'saved' && (await saves()).at(-1).blocks === 12);

// --- a save that fails ---
await set('failSaves', true);
await add('stats');
await settle(1700);
check('a failed save is reported', (await saveState()) === 'failed', await saveState());
await switchTo(first);
await settle(700);
check('a page that cannot be saved stays open',
  (await blocks()) === 13 && (await current()).id === second, JSON.stringify(await current()));
await set('failSaves', false);
await switchTo(first);
await settle(900);
check('switching tries the save again', (await current()).id === first && (await saveState()) === 'saved');

// --- the canvas is not a browser ---
const before = page.url();
await page.$eval('.pb-canvas [data-pb-kind="navbar"] a', a => { a.href = '/elsewhere'; });
await page.click('.pb-canvas [data-pb-kind="navbar"] a');
await settle();
check('a click on a link of the page stays in the editor', page.url() === before, page.url());
check('and selects its block', await page.$eval('.pb-canvas [data-pb-kind="navbar"]',
  el => el.className.includes('ring-2')));

const isOpen = () => page.$eval('.pb-canvas details', d => d.open);
const wasOpen = await isOpen();
await page.click('.pb-canvas details summary svg');
await settle();
check('a question of the FAQ still opens and closes', (await isOpen()) !== wasOpen);

await add('feature_tabs');
await settle();
await page.click('.pb-canvas [data-pb-kind="feature_tabs"] label:nth-of-type(2)');
await settle();
check('the feature tabs still switch', await page.$eval(
  '.pb-canvas [data-pb-kind="feature_tabs"] input:nth-of-type(2)', el => el.checked));

// --- changes that are not about the blocks ---
await page.$eval('.pb-canvas > [data-pb-block]', el => { el.dataset.marked = 'yes'; });
await rename('Same blocks');
await settle();
check('renaming does not rebuild the blocks',
  await page.$eval('.pb-canvas > [data-pb-block]', el => el.dataset.marked === 'yes'));

await settle(2000);
await page.reload({ waitUntil: 'networkidle0' });
check('everything is there after a reload',
  (await blocks()) === 9 && (await current()).name === 'Same blocks', JSON.stringify(await current()));

check('no errors', errors.length === 0, errors.slice(0, 2).join(' | '));
await finish(browser);
