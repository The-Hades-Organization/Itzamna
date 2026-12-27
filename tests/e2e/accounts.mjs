// Accounts: drafts without one, signing in and out, what each person sees and what
// survives a session that ends. Needs a server with accounts; see README.md.
import { URL, check, finish, launch, phone, settle } from './browser.mjs';
import { github, startGitHub } from './fake-github.mjs';

const ana = { id: 1, login: 'ana' };
const bia = { id: 2, login: 'bia' };
await startGitHub();
const browser = await launch();
const errors = [];

/** A browser of its own: cookies and storage shared with no other. */
async function person() {
  const context = await browser.createBrowserContext();
  return { context, open: () => open(context) };
}

async function open(context) {
  const page = await context.newPage();
  await page.setViewport({ width: 1600, height: 1000 });
  page.on('pageerror', e => errors.push(String(e)));
  page.on('console', m => {
    if (/hydrat/i.test(m.text())) errors.push(m.text());
  });
  await page.goto(URL, { waitUntil: 'networkidle0' });
  return page;
}

const click = (page, selector) => page.$eval(selector, el => el.click());
const has = (page, selector) => page.$(selector).then(el => el !== null);
const add = (page, kind) => click(page, `[data-pb-palette="${kind}"]`);
const blocks = page => page.$$eval('.pb-canvas > [data-pb-block]', els => els.length);
const kinds = page => page.$$eval('.pb-canvas > [data-pb-block]', els => els.map(e => e.dataset.pbKind));
const saveState = page => page.$eval('[data-pb-save]', e => e.dataset.pbSave);
const text = (page, selector) => page.$eval(selector, e => e.textContent).catch(() => '');
const pages = page => page.$$eval('[data-pb="page-switcher"] option', els => els.map(e => e.textContent.trim()));
const rename = (page, name) => page.$eval('[data-pb="page-name"]', (el, value) => {
  el.value = value;
  el.dispatchEvent(new Event('change', { bubbles: true }));
}, name);
const kept = page => page.evaluate(() =>
  Object.keys(localStorage).filter(k => k.startsWith('itzamna_page:')).length);
const cookies = async context => (await context.cookies()).map(c => c.name);
async function signIn(page, who) {
  github.who = who;
  await Promise.all([
    page.waitForNavigation({ waitUntil: 'networkidle0' }),
    click(page, '[data-pb="sign-in"]'),
  ]);
  await settle(1000);
}
async function leave(page, button) {
  await click(page, '[data-pb="account"]');
  await settle(200);
  await Promise.all([
    page.waitForNavigation({ waitUntil: 'networkidle0' }),
    click(page, `[data-pb="${button}"]`),
  ]);
}

// --- without an account ---
const laptop = await person();
let a = await laptop.open();
check('a visit leaves no cookie', (await cookies(laptop.context)).length === 0,
  (await cookies(laptop.context)).join());
check('and nothing in the browser', (await kept(a)) === 0);
check('the starter page is not called saved', (await saveState(a)) === 'draft', await saveState(a));
check('the notice says where the draft is', (await text(a, '[data-pb="guest-notice"]')).includes('only in this browser'));
await add(a, 'stats');
await settle(1700);
check('an edit stays in the browser, and says so', (await saveState(a)) === 'kept' && (await kept(a)) === 1);
await a.reload({ waitUntil: 'networkidle0' });
await settle(500);
check('the draft survives a reload', (await blocks(a)) === 9, `${await blocks(a)} blocks`);

await a.click('.pb-canvas > [data-pb-kind="hero"]');
await settle();
await click(a, 'aside button[data-pb="image-upload"]');
await settle(200);
check('sending an image asks for an account', (await text(a, 'aside')).includes('Sign in to upload images'));

// --- exporting without an account ---
await a.evaluate(() => {
  const real = window.URL.createObjectURL;
  window.URL.createObjectURL = blob => { window.zip = { size: blob.size, type: blob.type }; return real.call(window.URL, blob); };
});
await click(a, '[data-pb="export"]');
await settle(1500);
const zip = await a.evaluate(() => window.zip);
check('a draft can be exported', zip?.type === 'application/zip' && zip.size > 10_000, JSON.stringify(zip));

// --- cancelling, and GitHub down ---
github.cancel = true;
await signIn(a, ana);
check('cancelling explains itself and keeps the draft',
  (await text(a, '[data-pb="page-error"]')).includes('cancelled') && (await blocks(a)) === 9);
github.cancel = false;
github.down = true;
await signIn(a, ana);
check('GitHub being down explains itself and keeps the draft',
  (await text(a, '[data-pb="page-error"]')).includes('Could not reach GitHub') && (await blocks(a)) === 9);
github.down = false;

// --- the draft goes to the account, with an edit made right before leaving ---
await rename(a, 'Draft of Ana');
const second = await laptop.open();
await signIn(a, ana);
check('signing in shows the account', (await text(a, '[data-pb="account"]')).trim() === 'ana');
check('the draft became a page of the account', (await blocks(a)) === 9
  && (await saveState(a)) === 'saved' && (await pages(a)).join() === 'Draft of Ana', (await pages(a)).join());
check('and left the browser', (await kept(a)) === 0);
await second.reload({ waitUntil: 'networkidle0' });
await settle(700);
check('another tab does not adopt it again', (await pages(second)).join() === 'Draft of Ana', (await pages(second)).join());
const names = await cookies(laptop.context);
check('there is one cookie, and scripts cannot read it', names.join() === 'itzamna_session'
  && !(await a.evaluate(() => document.cookie)).includes('session'), names.join());
await second.close();

// --- somebody else ---
const other = await person();
const b = await other.open();
await signIn(b, bia);
check('another account sees none of it', !(await pages(b)).includes('Draft of Ana') && (await blocks(b)) === 8);
await add(b, 'quote');
await settle(1800);
check('the first edit creates the page', (await saveState(b)) === 'saved' && (await pages(b)).length === 1,
  `${await saveState(b)}, ${(await pages(b)).join(' | ')}`);

// --- the same account elsewhere ---
const mobile = await person();
const c = await mobile.open();
await signIn(c, ana);
check('the same account finds its pages in another browser', (await pages(c)).join() === 'Draft of Ana' && (await blocks(c)) === 9);

// --- the session ends while editing ---
await leave(c, 'sign-out-everywhere');
check('signing out goes back to a guest', await has(c, '[data-pb="guest-notice"]'));
check('with no page of the account left on screen', (await blocks(c)) === 8 && (await kept(c)) === 0);
await add(a, 'faq');
await settle(1900);
check('the other browser is asked to sign in again', (await saveState(a)) === 'failed'
  && (await text(a, '[data-pb="save-error"]')).includes('session ended'), await text(a, '[data-pb="save-error"]'));
check('and keeps the edit', (await kept(a)) === 1);
await signIn(a, ana);
check('signing in again saves it to the same page', (await kinds(a)).at(-1) === 'faq'
  && (await pages(a)).length === 1 && (await saveState(a)) === 'saved' && (await kept(a)) === 0,
  `${(await pages(a)).join(' | ')} ${await kept(a)}`);

// --- edits left behind are not given to somebody else ---
await laptop.context.deleteCookie(...(await laptop.context.cookies()));
await add(a, 'steps');
await settle(1900);
check('losing the cookies while editing keeps the edit too', (await kept(a)) === 1);
await signIn(a, bia);
check('another account in the same browser does not get it',
  !(await kinds(a)).includes('steps') && (await pages(a)).length === 1 && (await kept(a)) === 1);
await leave(a, 'sign-out');
await signIn(a, ana);
check('its owner does', (await kinds(a)).at(-1) === 'steps' && (await kept(a)) === 0, (await kinds(a)).join());

// --- another tab changes account while this one is being edited ---
const tab = await laptop.open();
await leave(tab, 'sign-out');
await signIn(tab, bia);
await add(a, 'team');
await settle(1900);
check('a tab left open does not save into the next account', (await saveState(a)) === 'failed'
  && (await kept(a)) === 1, await saveState(a));
await tab.reload({ waitUntil: 'networkidle0' });
await settle(500);
check('which does not see the edit', (await pages(tab)).length === 1 && !(await kinds(tab)).includes('team'),
  (await pages(tab)).join(' | '));
await tab.close();
await signIn(a, ana);
check('and its owner gets it back', (await kinds(a)).at(-1) === 'team' && (await pages(a)).length === 1);

// --- deleting a page asks first ---
const asking = () => a.$eval('[data-pb="confirm"]', el => el.open);
let native = false;
a.on('dialog', async dialog => {
  native = true;
  await dialog.dismiss();
});
await rename(a, 'Kept page');
await settle(1800);
await click(a, '[data-pb="new-page"]');
await settle(900);
check('there are two pages', (await pages(a)).length === 2, (await pages(a)).join(' | '));
await click(a, '[data-pb="delete-page"]');
await settle(300);
const question = await text(a, '[data-pb="confirm"]');
check('deleting asks inside the app', (await asking()) && !native && question.includes('New page'), question);
check('the safe answer has the focus', await a.evaluate(() => document.activeElement.dataset.pb === 'confirm-no'));
await a.keyboard.press('Escape');
await settle(300);
check('Escape keeps the page', !(await asking()) && (await pages(a)).length === 2);
await click(a, '[data-pb="delete-page"]');
await settle(300);
await click(a, '[data-pb="confirm-no"]');
await settle(300);
check('saying no keeps the page', !(await asking()) && (await pages(a)).length === 2);
await click(a, '[data-pb="delete-page"]');
await settle(300);
await click(a, '[data-pb="confirm-yes"]');
await settle(1200);
check('saying yes deletes only that page', (await pages(a)).join() === 'Kept page', (await pages(a)).join(' | '));

// --- two tabs with drafts of their own ---
const twin = await person();
const [one, two] = await Promise.all([twin.open(), twin.open()]);
await add(one, 'stats');
await add(two, 'quote');
await settle(1800);
check('two tabs keep a draft each', (await kept(one)) === 2, `${await kept(one)}`);
await signIn(one, { id: 3, login: 'caio' });
check('and both become pages', (await pages(one)).length === 2 && (await kept(one)) === 0, (await pages(one)).join(' | '));

// --- deleting the account ---
// Loaded at phone size, so that no side panel is open over the strip.
await one.setViewport(phone);
await one.reload({ waitUntil: 'networkidle0' });
await settle(500);
await click(one, '[data-pb="account"]');
await settle(200);
await click(one, '[data-pb="delete-account"]');
await settle(200);
check('it cannot be deleted without typing its name',
  await one.$eval('[data-pb="delete-account-confirm"]', el => el.disabled));

// --- phone, in both languages ---
for (const language of ['en', 'pt-BR']) {
  await one.select('[data-pb="language"]', language);
  await settle(300);
  const box = await one.$eval('[data-pb="account-panel"]', el => ({
    right: Math.max(...[...el.querySelectorAll('*')].map(e => e.getBoundingClientRect().right)),
    page: document.documentElement.scrollWidth,
  }));
  check(`the account panel fits a phone (${language})`, box.right <= 390 && box.page <= 391, JSON.stringify(box));
  if (process.env.OUT) await one.screenshot({ path: `${process.env.OUT}/account-${language}.png` });
}
await one.focus('[data-pb="delete-account-name"]');
await one.keyboard.type('caio');
await Promise.all([
  one.waitForNavigation({ waitUntil: 'networkidle0' }),
  click(one, '[data-pb="delete-account-confirm"]'),
]);
check('typing the name deletes it', await has(one, '[data-pb="guest-notice"]'));
for (const language of ['en', 'pt-BR']) {
  await one.select('[data-pb="language"]', language);
  await settle(300);
  const box = await one.$eval('[data-pb="guest-notice"]', el => ({
    right: el.querySelector('a').getBoundingClientRect().right,
    height: el.getBoundingClientRect().height,
    page: document.documentElement.scrollWidth,
    exporting: document.querySelector('[data-pb="export"]').getBoundingClientRect().right,
  }));
  check(`the export button is in sight on a phone (${language})`, box.exporting <= 390, JSON.stringify(box));
  check(`the notice fits a phone (${language})`, box.right <= 390 && box.page <= 391 && box.height < 90, JSON.stringify(box));
  if (process.env.OUT) await one.screenshot({ path: `${process.env.OUT}/guest-${language}.png` });
}
await signIn(one, { id: 3, login: 'caio' });
check('the account starts empty if they come back', (await saveState(one)) === 'draft', await saveState(one));

check('no page errors or hydration warnings', errors.length === 0, errors.slice(0, 2).join(' | '));
await finish(browser);
