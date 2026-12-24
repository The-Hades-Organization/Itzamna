import { URL, check, finish, launch, settle } from './browser.mjs';

const b = await launch();
const p = await b.newPage();
await p.setViewport({width:1800,height:1100});
const errs = [];
p.on('pageerror', e => errs.push(String(e)));
p.on('response', r => { if (r.status() >= 400) errs.push(`${r.status()} ${r.url()}`); });

await p.goto(URL, {waitUntil:'networkidle0'});
const blocks = () => p.$$eval('.pb-canvas > [data-pb-block]', e => e.length);
const saveState = () => p.$eval('[data-pb-save]', e => e.dataset.pbSave);

check('SSR already delivers the document from the database', await blocks() === 8, `${await blocks()} blocks`);
check('the initial state is saved', (await saveState()) === 'saved', await saveState());

// change something -> it must become pending and then save
await p.evaluate(() => document.querySelector('[data-pb-palette="stats"]').click());
await settle(150);
const pending = await saveState();
check('marks pending changes', pending === 'pending' || pending === 'saving', pending);
await settle(2500);
check('saves by itself after the delay', (await saveState()) === 'saved', await saveState());

// rename
await p.focus('[data-pb="page-name"]');
await p.keyboard.down('Control'); await p.keyboard.press('KeyA'); await p.keyboard.up('Control');
await p.keyboard.type('Test page');
await p.keyboard.press('Tab');
await settle(2500);

// reload: the state has to come back from the database
await p.reload({waitUntil:'networkidle0'});
check('reloading keeps the blocks', await blocks() === 9, `${await blocks()} blocks`);
const name = await p.$eval('[data-pb="page-name"]', e => e.value);
check('reloading keeps the name', name === 'Test page', name);

// create a second page
await p.evaluate(() => document.querySelector('[data-pb="new-page"]').click());
await settle(900);
check('a new page starts with the starter document', await blocks() === 8, `${await blocks()} blocks`);
const options = await p.$$eval('[data-pb="page-switcher"] option', els => els.map(e => e.textContent.trim()));
check('both pages show up in the switcher', options.length === 2, options.join(' | '));

// back to the first one
await p.select('[data-pb="page-switcher"]', await p.$$eval('[data-pb="page-switcher"] option', els =>
  els.find(e => e.textContent.trim() === 'Test page').value));
await settle(900);
check('switching pages loads the other document', await blocks() === 9, `${await blocks()} blocks`);
const undoDisabled = await p.$eval('[data-pb="undo"]', e => e.disabled);
check('the history is cleared when switching pages', undoDisabled === true);

check('no errors', errs.length === 0, errs.slice(0,3).join(' | '));
await finish(b);
