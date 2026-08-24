import puppeteer from 'puppeteer-core';
const results = [];
const check = (n,p,d='') => { results.push(p); console.log(`${p?'PASS':'FAIL'}  ${n}${d?'  — '+d:''}`); };
const settle = (ms=400) => new Promise(r=>setTimeout(r,ms));

const b = await puppeteer.launch({executablePath: process.env.CHROME || '/usr/bin/google-chrome-stable',headless:true,args:['--no-sandbox','--disable-gpu']});
const p = await b.newPage();
await p.setViewport({width:1800,height:1100});
const errs = [];
p.on('pageerror', e => errs.push(String(e)));
p.on('response', r => { if (r.status() >= 400) errs.push(`${r.status()} ${r.url()}`); });

await p.goto('http://127.0.0.1:3000/', {waitUntil:'networkidle0'});
const blocks = () => p.$$eval('.pb-canvas > [data-pb-block]', e => e.length);
const saveLabel = () => p.$eval('header span.text-xs', e => e.textContent.trim());

check('SSR ja entrega o documento do banco', await blocks() === 8, `${await blocks()} blocos`);
check('estado inicial diz "Salvo"', (await saveLabel()) === 'Salvo', await saveLabel());

// muda alguma coisa -> deve marcar pendente e depois salvar
await p.evaluate(() => [...document.querySelectorAll('aside button')].find(x=>x.textContent.includes('Números')).click());
await settle(150);
const pending = await saveLabel();
check('marca alteracoes pendentes', pending === 'Alterações não salvas' || pending === 'Salvando…', pending);
await settle(2500);
check('salva sozinho depois do atraso', (await saveLabel()) === 'Salvo', await saveLabel());

// renomeia
await p.focus('header input[aria-label="Nome da página"]');
await p.keyboard.down('Control'); await p.keyboard.press('KeyA'); await p.keyboard.up('Control');
await p.keyboard.type('Página de testes');
await p.keyboard.press('Tab');
await settle(2500);

// recarrega: o estado tem que voltar do banco
await p.reload({waitUntil:'networkidle0'});
check('recarregar preserva os blocos', await blocks() === 9, `${await blocks()} blocos`);
const name = await p.$eval('header input[aria-label="Nome da página"]', e => e.value);
check('recarregar preserva o nome', name === 'Página de testes', name);

// cria uma segunda pagina
await p.evaluate(() => [...document.querySelectorAll('header button')].find(x=>x.textContent.trim()==='Nova').click());
await settle(900);
check('nova pagina comeca com o documento inicial', await blocks() === 8, `${await blocks()} blocos`);
const options = await p.$$eval('header select option', els => els.map(e => e.textContent.trim()));
check('as duas paginas aparecem no seletor', options.length === 2, options.join(' | '));

// volta para a primeira
await p.select('header select', await p.$$eval('header select option', els =>
  els.find(e => e.textContent.trim() === 'Página de testes').value));
await settle(900);
check('trocar de pagina carrega o outro documento', await blocks() === 9, `${await blocks()} blocos`);
const undoDisabled = await p.$eval('header button[title^="Desfazer"]', e => e.disabled);
check('historico e' + ' zerado ao trocar de pagina', undoDisabled === true);

check('sem erros', errs.length === 0, errs.slice(0,3).join(' | '));
await b.close();
const f = results.filter(r=>!r).length;
console.log(`\n${results.length-f}/${results.length} passaram`);
process.exit(f?1:0);
