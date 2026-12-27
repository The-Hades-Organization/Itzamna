// The editor with the keyboard alone, and what a screen reader finds in it.
import { URL, check, finish, launch, phone, settle } from './browser.mjs';

const browser = await launch();
const page = await browser.newPage();
await page.setViewport({ width: 1600, height: 1000 });
await page.goto(URL, { waitUntil: 'networkidle0' });

const press = async (key, times = 1) => {
  for (let i = 0; i < times; i++) await page.keyboard.press(key);
};
const focused = () => page.evaluate(() => {
  const el = document.activeElement;
  return {
    tag: el.tagName,
    action: el.dataset.pbAct ?? el.dataset.pb ?? el.dataset.pbPalette ?? '',
    block: el.closest('[data-pb-block]')?.dataset.pbBlock ?? '',
  };
});
const kinds = () => page.$$eval('.pb-canvas > [data-pb-block]', els => els.map(e => e.dataset.pbKind));

// --- names ---
/** Every control in sight without a name for a screen reader. */
const nameless = () => page.evaluate(() => {
  const named = el => {
    if (el.getAttribute('aria-label')?.trim()) return true;
    if (el.labels?.length && [...el.labels].some(l => l.textContent.trim())) return true;
    return el.tagName === 'BUTTON' || el.tagName === 'A' ? Boolean(el.textContent.trim()) : false;
  };
  return [...document.querySelectorAll('button, a[href], input, select, textarea')]
    .filter(el => !el.closest('.pb-canvas') || el.dataset.pbAct)
    .filter(el => el.checkVisibility({ visibilityProperty: true }) && !named(el))
    .map(el => el.outerHTML.slice(0, 120));
});
check('every control of the bar and the palette has a name', (await nameless()).length === 0, (await nameless()).join('\n'));
const unnamed = [];
for (const kind of [...new Set(await kinds()), 'gallery', 'team', 'contact_form', 'testimonials']) {
  if (!(await page.$(`.pb-canvas > [data-pb-kind="${kind}"]`))) {
    await page.$eval(`[data-pb-palette="${kind}"]`, el => el.click());
    await settle(150);
  }
  await page.$eval(`.pb-canvas > [data-pb-kind="${kind}"]`, el => el.click());
  await settle(150);
  unnamed.push(...(await nameless()).map(html => `${kind}: ${html}`));
}
check('and of the panel of each block', unnamed.length === 0, unnamed.slice(0, 5).join('\n'));
const symbols = await page.$$eval('button', els => els
  .filter(e => /^[^\p{L}\p{N}]+$/u.test(e.textContent.trim()) && !e.getAttribute('aria-label'))
  .map(e => e.outerHTML.slice(0, 120)));
check('no button is only a symbol', symbols.length === 0, symbols.join('\n'));
const landmarks = await page.evaluate(() => ({
  main: document.querySelectorAll('main').length,
  asides: [...document.querySelectorAll('body aside')].filter(a => !a.closest('.pb-canvas')).map(a => a.getAttribute('aria-label')),
}));
check('the regions of the page have names', landmarks.main === 1 && landmarks.asides.length === 2
  && landmarks.asides.every(Boolean), JSON.stringify(landmarks));

// --- the canvas ---
await page.reload({ waitUntil: 'networkidle0' });
const before = await kinds();
await page.focus('[data-pb-palette="stats"]');
await press('Enter');
await settle();
check('Enter in the palette adds a block', (await kinds()).length === before.length + 1);

const second = await page.$eval('.pb-canvas > [data-pb-block]:nth-of-type(4)', el => el.dataset.pbBlock);
const order = () => page.$$eval('.pb-canvas > [data-pb-block]', els => els.map(e => e.dataset.pbBlock));
const start = (await order()).indexOf(second);
await page.focus(`[data-pb-block="${second}"] [data-pb-act="up"]`);
await settle(200);
const tools = await page.$eval(`[data-pb-block="${second}"] [data-pb-act="up"]`,
  el => getComputedStyle(el.parentElement).opacity);
check('getting to a block shows its buttons', tools === '1', tools);
await press('Enter');
await settle();
let at = await focused();
check('after moving it the focus is still on it', at.block === second && at.action === 'up', JSON.stringify(at));
await press('Enter');
await settle();
check('so the same key moves it again', (await order()).indexOf(second) === start - 2, `${start} -> ${(await order()).indexOf(second)}`);

// From a block to its panel and back, without passing through the other blocks.
await page.focus(`[data-pb-block="${second}"] [data-pb-act="edit"]`);
await press('Enter');
await settle();
const inPanel = await page.evaluate(id => ({
  panel: Boolean(document.activeElement.closest('[data-pb="inspector"]')),
  selected: document.querySelector(`[data-pb-block="${id}"]`).className.includes('ring-2'),
}), second);
check('the button to edit a block goes to its panel', inPanel.panel && inPanel.selected, JSON.stringify(inPanel));
await press('Escape');
await settle();
at = await focused();
check('and Escape goes back to the block', at.block === second && at.action === 'edit', JSON.stringify(at));

const ring = async selector => {
  await page.focus(selector);
  await press('Shift');
  return page.$eval(selector, el => {
    const style = getComputedStyle(el);
    return style.boxShadow !== 'none' || style.outlineStyle !== 'none';
  });
};
const dull = [];
for (const selector of ['[data-pb="page-name"]', '[data-pb="page-switcher"]', '[data-pb="language"]',
  '[data-pb="new-page"]', '[data-pb="export"]', '[data-pb-palette="hero"]', '[data-pb-viewport="390"]']) {
  if (!(await ring(selector))) dull.push(selector);
}
check('the focus can be seen', dull.length === 0, dull.join(', '));

// --- the panel ---
await page.$eval('.pb-canvas > [data-pb-kind="hero"]', el => el.click());
await settle();
const panel = '[data-pb="inspector"]';
const fields = await page.$$(`${panel} input:not([type])`);
await fields[0].focus();
await page.keyboard.type('https://example.org/a.png');
await press('Tab');
await settle();
const place = () => page.evaluate(side => [...document.querySelector(side)
  .querySelectorAll('button, input, select, textarea')].indexOf(document.activeElement), panel);
const after = await place();
await fields[0].evaluate(el => el.isConnected && el.focus());
const was = await place();
check('after changing a field, Tab goes on in the panel', was >= 0 && after === was + 1, `${was} -> ${after}`);

// Items of a list move as many times as the key is pressed.
await page.$eval('.pb-canvas > [data-pb-kind="stats"]', el => el.click());
await settle();
const items = () => page.$$eval(`${panel} [data-pb-item]`, els => els.map(e => e.textContent.replace(/[↑↓✕]/g, '').trim()));
const [third] = (await items()).slice(2, 3);
await page.focus(`${panel} [data-pb-item="2"] [data-pb-act="up"]`);
await press('Enter');
await settle();
await press('Enter');
await settle();
check('an item goes up twice', (await items())[0] === third, (await items()).join(' | '));

// --- the question before deleting ---
await page.focus('[data-pb="delete-page"]');
await press('Enter');
await settle();
at = await focused();
check('the question starts at the answer that deletes nothing', at.action === 'confirm-no', JSON.stringify(at));
await press('Escape');
await settle();
at = await focused();
check('Escape closes it and gives the focus back', at.action === 'delete-page', JSON.stringify(at));

// --- the drawers of a small screen ---
await page.setViewport(phone);
await settle();
const hidden = await page.$$eval('[data-pb-palette]', els => els.every(e => !e.checkVisibility({ visibilityProperty: true })));
check('a closed drawer is out of the way of Tab', hidden);
await page.focus('[data-pb="open-palette"]');
await press('Enter');
await settle();
const open = () => page.$eval('[data-pb="open-palette"]', el => el.getAttribute('aria-expanded'));
check('the button says that it opened', (await open()) === 'true');
await press('Escape');
await settle();
check('Escape closes it', (await open()) === 'false');
await page.focus('[data-pb="open-palette"]');
await press('Enter');
await settle();
await page.focus('[data-pb-palette="hero"]');
await press('Escape');
await settle();
at = await focused();
check('and gives the focus back to its button', at.action === 'open-palette', JSON.stringify(at));

await finish(browser);
