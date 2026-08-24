import puppeteer from 'puppeteer-core';
const results = [];
const check = (n, p, d='') => { results.push(p); console.log(`${p?'PASS':'FAIL'}  ${n}${d?'  — '+d:''}`); };

const browser = await puppeteer.launch({ executablePath: process.env.CHROME || '/usr/bin/google-chrome-stable', headless:true,
  args:['--no-sandbox','--disable-gpu','--window-size=1600,1200'] });
const page = await browser.newPage();
await page.setViewport({ width:1600, height:1200 });
const notFound = [];
page.on('response', r => { if (r.status() === 404) notFound.push(r.url()); });
await page.goto('http://127.0.0.1:3000/', { waitUntil:'networkidle0' });
await page.setDragInterception(true);

const settle = (ms=350) => new Promise(r => setTimeout(r, ms));
const kinds = () => page.$$eval('.pb-canvas > [data-pb-block]',
  els => els.map(e => e.querySelector('[draggable="true"]')?.textContent.trim()));
const frames = () => page.$$('.pb-canvas > [data-pb-block]');
/** Indice do slot atualmente marcado como destino, ou null. */
const activeSlot = () => page.evaluate(() => {
  const el = [...document.querySelectorAll('.pb-canvas > [data-pb-slot]')]
    .find(e => e.className.includes('bg-primary'));
  return el ? Number(el.dataset.pbSlot) : null;
});

/**
 * Arrasta `src` e solta sobre `target`.
 * Devolve o indice que o indicador marcava no instante do drop — o invariante
 * que importa e' que o bloco caia exatamente ali, e nao numa posicao
 * recalculada depois.
 */
async function dragOnto(src, target) {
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

const palette = k => page.evaluateHandle(kk =>
  [...document.querySelectorAll('aside button')].find(b => b.textContent.includes(kk)), k)
  .then(h => h.asElement());

const start = await kinds();
check('estado inicial tem 8 blocos', start.length === 8, start.join(','));

// --- inserir da paleta ---
let promised = await dragOnto(await palette('Números'), (await frames())[2]);
check('indicador marca uma posicao durante o arraste', promised !== null, `slot ${promised}`);
let now = await kinds();
check('bloco novo foi inserido', now.length === 9, `${now.length} blocos`);
check('bloco caiu exatamente onde o indicador prometia',
      now[promised] === 'Números', `slot ${promised} -> ${now[promised]}`);
check('indicador some depois do drop', (await activeSlot()) === null);

// --- reordenar ---
const from = now.indexOf('Números');
const handle = (await frames())[from].$('[draggable="true"]').then(h => h) ;
const h = await (await frames())[from].$('[draggable="true"]');
promised = await dragOnto(h, (await frames())[6]);
now = await kinds();
check('reordenar nao duplica nem perde blocos', now.length === 9, `${now.length} blocos`);
check('bloco reordenado caiu onde o indicador prometia',
      now[promised] === 'Números' || now[promised - 1] === 'Números',
      `slot ${promised} -> ${now.slice(Math.max(0,promised-1), promised+1).join(',')}`);

// --- fallback acessivel ---
const first = (await kinds())[0];
await page.evaluate(() => document.querySelector('.pb-canvas > [data-pb-block]').click());
await settle(200);
await page.evaluate(() => [...document.querySelector('.pb-canvas > [data-pb-block]')
  .querySelectorAll('button')].find(b => b.textContent.trim() === '↓').click());
await settle();
check('botao ↓ move o bloco uma posicao', (await kinds())[1] === first, (await kinds()).slice(0,3).join(','));

// --- duplicar e remover ---
const n = (await kinds()).length;
await page.evaluate(() => [...document.querySelector('.pb-canvas > [data-pb-block]')
  .querySelectorAll('button')].find(b => b.textContent.trim() === '⧉').click());
await settle();
check('botao ⧉ duplica', (await kinds()).length === n + 1, `${n} -> ${(await kinds()).length}`);
await page.evaluate(() => [...document.querySelector('.pb-canvas > [data-pb-block]')
  .querySelectorAll('button')].find(b => b.textContent.trim() === '✕').click());
await settle();
check('botao ✕ remove', (await kinds()).length === n);

check('sem 404', notFound.length === 0, notFound.join(','));

await browser.close();
const fails = results.filter(r => !r).length;
console.log(`\n${results.length - fails}/${results.length} passaram`);
process.exit(fails ? 1 : 0);
