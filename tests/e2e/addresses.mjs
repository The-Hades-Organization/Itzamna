// The addresses people type: which ones each field takes, and a player inside the page.
import http from 'node:http';
import { URL, check, finish, launch, settle } from './browser.mjs';

// A stand-in for the site of a video, which tells what it managed to do.
const told = new Set();
const player = http.createServer((request, response) => {
  told.add(request.url);
  response.setHeader('content-type', 'text/html');
  response.end(request.url !== '/embed/1' ? '' : `<button style="width:100%;height:100%">Play</button><script>
    const tell = what => fetch('/' + what);
    localStorage.setItem('volume', '1');
    tell('kept-' + localStorage.getItem('volume'));
    document.querySelector('button').onclick = async () => {
      await document.documentElement.requestFullscreen().then(() => tell('fullscreen'), () => {});
      await document.exitFullscreen().catch(() => {});
      window.open('/watch', '_blank');
    };
  </script>`);
});
await new Promise(ready => player.listen(0, '127.0.0.1', ready));
const video = `http://127.0.0.1:${player.address().port}/embed/1`;
const heard = async what => {
  for (let i = 0; i < 40 && !told.has(what); i++) await settle(100);
  return told.has(what);
};

const browser = await launch();
const page = await browser.newPage();
await page.setViewport({ width: 1600, height: 1200 });
const errors = [];
page.on('pageerror', e => errors.push(String(e)));
await page.goto(URL, { waitUntil: 'networkidle0' });

const saved = async () => {
  await settle(200);
  await page.waitForSelector('[data-pb-save="saved"]', { timeout: 20000 });
};
const type = async (field, value) => {
  await page.$eval(`aside ${field}`, (input, text) => {
    input.value = text;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, value);
  await saved();
};
const add = async kind => {
  await page.click(`[data-pb-palette="${kind}"]`);
  await settle();
  await page.click(`.pb-canvas > [data-pb-kind="${kind}"]`);
  await settle();
};
const block = '.pb-canvas > [data-pb-kind="video"]';
const frames = () => page.$$eval(`${block} iframe`, all => all.map(f => f.getAttribute('src')));
const embed = 'input[placeholder^="https://www.youtube.com/embed/"]';

await add('video');
check('without an address there is a cover', (await frames()).length === 0);

await type(embed, video);
check('the player is shown', (await frames()).join() === video, (await frames()).join());
check('it runs and keeps its settings', await heard('/kept-1'));
await (await page.$(`${block} iframe`)).evaluate(f => f.scrollIntoView({ block: 'center' }));
const inside = page.frames().find(f => f.url() === video);
await (await inside.$('button')).click();
check('it goes full screen', await heard('/fullscreen'));
check('it opens its site in another tab', await heard('/watch'));
await page.bringToFront();
const allowed = await page.$eval(`${block} iframe`, f => f.getAttribute('sandbox') ?? '');
check('it cannot take the place of the page', allowed !== '' && !allowed.includes('top-navigation'), allowed);

for (const address of ['data:text/plain,hello', ' DATA:text/plain,hello', 'da\tta:text/plain,hello', 'other:thing', ' ']) {
  await type(embed, address);
  check(`${JSON.stringify(address)} shows the cover`, (await frames()).length === 0, (await frames()).join());
}

// The same page, now as the server writes it.
await type(embed, 'data:text/plain,hello');
await page.reload({ waitUntil: 'networkidle0' });
check('and also after it was saved', await page.$(block) !== null && (await frames()).length === 0);
const html = await page.evaluate(() => fetch('/').then(r => r.text()));
check('the server writes no player for it', html.includes('data-pb-kind="video"') && !html.includes('<iframe'));
await page.click(block);
await settle();
check('the panel keeps what was typed',
  await page.$eval(`aside ${embed}`, input => input.value) === 'data:text/plain,hello');

check('no errors in the page', errors.length === 0, errors.slice(0, 2).join(' | '));
player.close();
player.closeAllConnections();
await finish(browser);
