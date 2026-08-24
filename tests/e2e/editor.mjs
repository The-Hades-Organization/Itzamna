import puppeteer from 'puppeteer-core';

const URL = 'http://127.0.0.1:3000/';
const results = [];
const check = (name, pass, detail = '') => {
  results.push({ name, pass, detail });
  console.log(`${pass ? 'PASS' : 'FAIL'}  ${name}${detail ? '  — ' + detail : ''}`);
};

const browser = await puppeteer.launch({
  executablePath: process.env.CHROME || '/usr/bin/google-chrome-stable',
  headless: true,
  args: ['--no-sandbox', '--disable-gpu', '--window-size=1600,1000'],
});
const page = await browser.newPage();
await page.setViewport({ width: 1600, height: 1000 });
const errors = [];
page.on('pageerror', e => errors.push(String(e)));
page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });

await page.goto(URL, { waitUntil: 'networkidle0' });

const sections = () => page.$$eval('.pb-canvas > [data-pb-block]', els => els.length);
const heroTitle = () => page.$eval('.pb-canvas h1', el => el.textContent.trim());

// --- hidratacao: so' um app hidratado responde a clique ---
const before = await sections();
check('SSR renderiza os 8 blocos iniciais', before === 8, `contou ${before}`);

await page.evaluate(() => {
  const btn = [...document.querySelectorAll('aside button')]
    .find(b => b.textContent.includes('Números'));
  btn.click();
});
await new Promise(r => setTimeout(r, 300));
const afterAdd = await sections();
check('clique na paleta adiciona bloco (wasm hidratado)', afterAdd === before + 1, `${before} -> ${afterAdd}`);

// --- undo ---
await page.keyboard.down('Control'); await page.keyboard.press('KeyZ'); await page.keyboard.up('Control');
await new Promise(r => setTimeout(r, 300));
const afterUndo = await sections();
check('Ctrl+Z desfaz a insercao', afterUndo === before, `${afterAdd} -> ${afterUndo}`);

// --- redo ---
await page.keyboard.down('Control'); await page.keyboard.down('Shift');
await page.keyboard.press('KeyZ');
await page.keyboard.up('Shift'); await page.keyboard.up('Control');
await new Promise(r => setTimeout(r, 300));
check('Ctrl+Shift+Z refaz', (await sections()) === before + 1);
await page.keyboard.down('Control'); await page.keyboard.press('KeyZ'); await page.keyboard.up('Control');
await new Promise(r => setTimeout(r, 300));

// --- selecao por clique ---
await page.click('.pb-canvas [data-pb-block]:nth-of-type(2)');
await new Promise(r => setTimeout(r, 200));
const ringed = await page.$$eval('.pb-canvas [data-pb-block]',
  els => els.filter(e => e.className.includes('ring-2')).length);
check('clique seleciona exatamente um bloco', ringed === 1, `${ringed} com ring-2`);

// --- edicao inline ---
const titleBefore = await heroTitle();
const span = await page.$('.pb-canvas h1 .pb-editable');
check('titulo do hero e editavel', span !== null);
if (span) {
  await span.click();
  await page.keyboard.press('End');
  await page.keyboard.type(' EDITADO');
  const duringTyping = await heroTitle();
  check('texto aparece enquanto digita', duringTyping.includes('EDITADO'), duringTyping.slice(-24));
  // blur: clicar fora
  await page.click('.pb-canvas h1', { offset: { x: 2, y: 2 } });
  await page.evaluate(() => document.activeElement.blur());
  await new Promise(r => setTimeout(r, 400));
  const committed = await heroTitle();
  check('valor persiste apos blur', committed.includes('EDITADO'), committed.slice(-24));

  await page.keyboard.down('Control'); await page.keyboard.press('KeyZ'); await page.keyboard.up('Control');
  await new Promise(r => setTimeout(r, 400));
  const reverted = await heroTitle();
  check('Ctrl+Z desfaz a edicao inteira de uma vez', reverted === titleBefore, `"${reverted.slice(-24)}"`);
}

// --- viewport ---
await page.evaluate(() => {
  [...document.querySelectorAll('header button')].find(b => b.textContent.trim() === 'Celular').click();
});
await new Promise(r => setTimeout(r, 400));
const w = await page.$eval('.pb-canvas', el => Math.round(el.getBoundingClientRect().width));
check('previa de celular estreita o canvas', w > 380 && w < 400, `${w}px`);

check('sem erros de console', errors.length === 0, errors.slice(0, 2).join(' | '));

await browser.close();
const failed = results.filter(r => !r.pass);
console.log(`\n${results.length - failed.length}/${results.length} passaram`);
process.exit(failed.length ? 1 : 0);
