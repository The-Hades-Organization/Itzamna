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
  asides: [...document.querySelectorAll('body aside')].filter(a => !a.closest('main')).map(a => a.getAttribute('aria-label')),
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
await page.focus(`[data-pb-block="${second}"] [data-pb-act="up"]`);
await settle(200);
const shown = await page.$eval(`[data-pb-block="${second}"]`, el => ({
  selected: el.className.includes('ring-2'),
  tools: getComputedStyle(el.querySelector('[data-pb-act="up"]').parentElement).opacity,
}));
check('getting to a block selects it and shows its buttons', shown.selected && shown.tools === '1', JSON.stringify(shown));
await press('Enter');
await settle();
let at = await focused();
check('after moving it the focus is still on it', at.block === second && at.tag === 'BUTTON', JSON.stringify(at));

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
const panel = 'aside:last-of-type';
const fields = await page.$$(`${panel} input:not([type])`);
await fields[0].focus();
await page.keyboard.type('https://example.org/a.png');
await press('Tab');
await settle();
const next = await page.evaluate(side => {
  const aside = [...document.querySelectorAll('aside')].filter(a => !a.closest('main')).at(-1);
  return aside.contains(document.activeElement) && document.activeElement !== document.body;
}, panel);
check('after changing a field, Tab goes on in the panel', next, JSON.stringify(await focused()));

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

await finish(browser);
