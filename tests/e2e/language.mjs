// Language of the interface: negotiation, switching, and what switching must
// leave alone. Creates pages, so run it against a scratch database.
import { URL, check, finish, launch, phone, settle } from './browser.mjs';

// --- what the server sends, before any script runs ---
const html = async headers => (await fetch(URL, { headers })).text();
const lang = page => page.match(/<html[^>]*\blang="?([\w-]+)/)?.[1];

check('no preference gets English', lang(await html({ 'accept-language': '' })) === 'en');
check('an unsupported language gets English', lang(await html({ 'accept-language': 'fr' })) === 'en');
const fromHeader = await html({ 'accept-language': 'pt-BR,pt;q=0.9,en;q=0.8' });
check('Accept-Language picks Portuguese', lang(fromHeader) === 'pt-BR');
check('SSR text is already translated', fromHeader.includes('Exportar'));
const fromCookie = await html({ 'accept-language': 'pt-BR', cookie: 'itzamna_locale=en' });
check('the saved choice wins over Accept-Language', lang(fromCookie) === 'en');

// --- in the browser ---
const browser = await launch();
const page = await browser.newPage();
await page.setExtraHTTPHeaders({ 'accept-language': 'en-US,en;q=0.9' });
await page.setViewport({ width: 1600, height: 1000 });
const errors = [];
page.on('pageerror', e => errors.push(String(e)));
// Leptos reports hydration mismatches as console warnings.
page.on('console', m => {
  if (m.type() === 'error' || /hydrat/i.test(m.text())) errors.push(m.text());
});
await page.goto(URL, { waitUntil: 'networkidle0' });

const undo = () => page.$eval('[data-pb="undo"]', e => e.textContent.trim());
const htmlLang = () => page.evaluate(() => document.documentElement.lang);
const canvas = () => page.$eval('.pb-canvas', el => el.lang + '\n'
  + [...el.querySelectorAll('.pb-editable')].map(e => e.textContent).join('\n'));
const savedAs = () => page.$eval('[data-pb-save]', e => e.dataset.pbSave);

check('starts in English', (await undo()) === 'Undo' && (await htmlLang()) === 'en');
const written = await canvas();

await page.select('[data-pb="language"]', 'pt-BR');
await settle();
check('switching translates the interface', (await undo()) === 'Desfazer', await undo());
check('switching updates <html lang>', (await htmlLang()) === 'pt-BR');
check('switching leaves the page text alone', (await canvas()) === written);
check('switching is not an edit',
  (await savedAs()) === 'saved' && await page.$eval('[data-pb="undo"]', e => e.disabled));

// --- a new block is born in the interface language, the old ones stay ---
await page.evaluate(() => document.querySelector('[data-pb-palette="quote"]').click());
await settle();
const added = await page.$$eval('.pb-canvas > [data-pb-kind="quote"]', els => els.at(-1).textContent);
check('a new block uses the interface language', added.includes('medo de entregar'));
await settle(2500);

// --- the choice survives a reload, with matching hydration ---
await page.reload({ waitUntil: 'networkidle0' });
check('the choice survives a reload', (await undo()) === 'Desfazer');
check('the reloaded page keeps its original text',
  (await canvas()).startsWith(written));

// --- a new page is born in the interface language, and declares it ---
await page.evaluate(() => document.querySelector('[data-pb="new-page"]').click());
await settle(1200);
const fresh = await canvas();
check('a new page starts in Portuguese', fresh.startsWith('pt-BR\n') && fresh.includes('Sua Marca'));
const name = await page.$eval('[data-pb="page-name"]', e => e.value);
check('a new page is named in Portuguese', name === 'Nova página', name);

await page.select('[data-pb="language"]', 'en');
await settle();
check('switching back leaves the new page in Portuguese', (await canvas()) === fresh);

// --- phone ---
await page.setViewport(phone);
await settle();
const box = await page.$eval('[data-pb="language"]', el => {
  const r = el.getBoundingClientRect();
  return { left: r.left, right: r.right, page: document.documentElement.scrollWidth };
});
check('the selector is on screen on a phone',
  box.left >= 0 && box.right <= 390 && box.page <= 391, JSON.stringify(box));

check('no console errors or hydration warnings', errors.length === 0, errors.slice(0, 2).join(' | '));

await finish(browser);
