// Sending an image from the panel of a block, in the shared mode.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import zlib from 'node:zlib';
import { URL, check, finish, launch, settle } from './browser.mjs';

/** A PNG of one color. */
function png(width, height, color) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const out = Buffer.alloc(body.length + 8);
    out.writeUInt32BE(data.length, 0);
    body.copy(out, 4);
    out.writeUInt32BE(zlib.crc32(body), body.length + 4);
    return out;
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const row = Buffer.concat([Buffer.from([0]), Buffer.alloc(width * 3, Buffer.from(color))]);
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', header),
    chunk('IDAT', zlib.deflateSync(Buffer.concat(Array(height).fill(row)))),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'itzamna-images-'));
const file = (name, bytes) => {
  const at = path.join(dir, name);
  fs.writeFileSync(at, bytes);
  return at;
};
// The names lie on purpose: only the content counts.
const blue = file('photo.txt', png(120, 80, [30, 90, 220]));
const fake = file('fake.png', '<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"/>');
const huge = file('huge.png', Buffer.concat([png(1, 1, [0, 0, 0]), Buffer.alloc(3 * 1024 * 1024)]));

const browser = await launch();
const page = await browser.newPage();
await page.setViewport({ width: 1600, height: 1200 });
await page.goto(URL, { waitUntil: 'networkidle0' });

await page.click('[data-pb-palette="split_content"]');
await settle();
const block = '.pb-canvas > [data-pb-kind="split_content"]';
await page.click(block);
await settle();

const choose = async at => {
  await (await page.$('aside input[data-pb="image-upload"]')).uploadFile(at);
  await settle(1200);
};
const problem = () => page.$eval('[data-pb="image-error"]', e => e.textContent.trim()).catch(() => '');
const shown = () => page.$eval(`${block} img`, async img => {
  await img.decode().catch(() => {});
  return { src: img.getAttribute('src'), width: img.naturalWidth };
}).catch(() => null);

await choose(fake);
check('a file that is not an image is refused by its content', (await problem()).includes('not a PNG'), await problem());
await choose(huge);
check('a file over the limit is refused', (await problem()).includes('2 MB'), await problem());
check('the block has no image yet', (await shown()) === null);

await choose(blue);
const image = await shown();
check('the image shows up in the block', image?.width === 120, JSON.stringify(image));
check('its address is in the field', await page.evaluate(src => [...document.querySelectorAll('aside input')]
  .some(input => input.value === src), image?.src));
check('the error is gone', (await problem()) === '');

await settle(1800);
await page.reload({ waitUntil: 'networkidle0' });
check('it is still there after a reload', (await shown())?.width === 120);

// Two images on their way to the same block: neither may push the other out.
await page.click('[data-pb-palette="gallery"]');
await settle();
await page.$eval('.pb-canvas > [data-pb-kind="gallery"]', el => el.click());
await settle();
const red = file('red.png', png(50, 40, [220, 30, 30]));
const green = file('green.png', png(60, 40, [30, 220, 30]));
await page.evaluate(() => {
  const real = window.fetch;
  window.fetch = async (...args) => {
    const response = await real(...args);
    if ((args[0].url ?? String(args[0])).includes('/images')) await new Promise(r => setTimeout(r, 1000));
    return response;
  };
});
const inputs = await page.$$('aside input[data-pb="image-upload"]');
await inputs[0].uploadFile(red);
await inputs[1].uploadFile(green);
await settle(3500);
// Read from the server, because the block only loads its images when they are in sight.
const both = await page.$$eval('.pb-canvas > [data-pb-kind="gallery"] img', els => Promise.all(els.slice(0, 2)
  .map(async img => (img.src.includes('/images/')
    ? (await createImageBitmap(await (await fetch(img.src)).blob())).width
    : img.src))));
check('two images sent together are both placed', both.join() === '50,60', both.join());

const direct = await browser.newPage();
const reply = await direct.goto(new globalThis.URL(image.src, URL).href);
check('a link to it opens nothing', reply.status() === 404, `${reply.status()}`);

if (process.env.OUT) {
  await page.bringToFront();
  await page.click(block);
  await settle();
  await page.screenshot({ path: path.join(process.env.OUT, 'images.png') });
}
fs.rmSync(dir, { recursive: true });
await finish(browser);
