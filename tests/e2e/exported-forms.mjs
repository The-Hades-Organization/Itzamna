// Sends the forms of an exported project that is running. `FORMS` is the file they go to.
import fs from 'node:fs';
import { URL, check, finish, launch } from './browser.mjs';

const browser = await launch();
const page = await browser.newPage();
await page.setViewport({ width: 1280, height: 900 });
const errors = [];
page.on('pageerror', e => errors.push(String(e)));
page.on('console', m => { if (/hydrat|panicked/i.test(m.text())) errors.push(m.text()); });
const kept = () => (fs.existsSync(process.env.FORMS)
  ? fs.readFileSync(process.env.FORMS, 'utf8').trim().split('\n').filter(Boolean).map(line => JSON.parse(line))
  : []);
const send = async form => {
  const [reply] = await Promise.all([
    page.waitForNavigation({ waitUntil: 'load' }),
    page.click(`${form} button`),
  ]);
  return { status: reply.status(), text: await page.$eval('h1', el => el.textContent) };
};

await page.goto(URL, { waitUntil: 'networkidle0' });
const players = await page.$$eval('iframe', all => all.map(f => `${f.getAttribute('src')} ${f.hasAttribute('sandbox')}`));
check('only the video with an address has a player', players.join() === 'http://127.0.0.1:9/embed/1 true', players.join());
const contact = '#contato form';
const required = await page.$eval(contact, form => form.checkValidity());
check('the browser asks for the required fields', required === false);
const values = ['Ana', 'ana@example.org', '555', 'Two lines\nwith "quotes"'];
for (const [i, value] of values.entries()) {
  await page.$eval(`${contact} [name="f${i}"]`, (el, text) => { el.value = text; }, value);
}
const sent = await send(contact);
check('the contact form is sent', sent.status === 200 && sent.text.includes('Thank you'), JSON.stringify(sent));
const [first] = kept();
check('with what was typed', first?.fields.map(f => f.value.replace(/\r/g, '')).join('|') === values.join('|'),
  JSON.stringify(first));

await page.goto(URL, { waitUntil: 'networkidle0' });
await page.type('#newsletter form [name="f0"]', 'bia@example.org');
const signed = await send('#newsletter form');
check('the newsletter is sent', signed.status === 200, JSON.stringify(signed));
check('and kept', kept().length === 2 && kept()[1].fields[0].value === 'bia@example.org');

// Without scripts too: it is an ordinary form.
await page.setJavaScriptEnabled(false);
await page.goto(URL, { waitUntil: 'load' });
await page.type('#newsletter form [name="f0"]', 'caio@example.org');
await page.click('#newsletter form button');
await page.waitForNavigation({ waitUntil: 'load' }).catch(() => {});
check('it works without scripts', kept().length === 3, `${kept().length} kept`);

check('no errors in the page', errors.length === 0, errors.slice(0, 2).join(' | '));
await finish(browser);
