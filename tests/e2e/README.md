# Testes de navegador

O que estes testes cobrem nao da' para cobrir em Rust: hidratacao do wasm,
drag-and-drop HTML5, `contenteditable` e o ciclo de autosave. Eles dirigem um
Chrome de verdade.

## Rodar

```bash
# 1. suba o servidor
cargo leptos build && \
  LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_ADDR=127.0.0.1:3000 ./target/debug/page_builder &

# 2. instale o driver e rode
cd tests/e2e && npm install
node editor.mjs && node drag-and-drop.mjs && node persistence.mjs
```

`persistence.mjs` assume um banco limpo (`rm data/page-builder.db` antes).

`mobile-shot.mjs` nao e' um teste: captura o editor a 390px e a 1440px, abre
cada gaveta e relata se a pagina ganhou rolagem horizontal. Serve para conferir
o layout do celular sem ter um na mao.

```bash
OUT=/tmp node mobile-shot.mjs
```

## Notas sobre o Puppeteer e drag-and-drop

Arraste HTML5 nao responde a eventos de mouse sinteticos; e' preciso
`page.setDragInterception(true)` e os metodos `drag`/`dragEnter`/`dragOver`/
`drop` do *ElementHandle*. Os metodos equivalentes de `page.mouse` nao
disparam o `drop` de forma confiavel, e os do ElementHandle sempre despacham no
centro do elemento — por isso os testes verificam o invariante "o bloco cai
onde o indicador prometia", lendo qual `[data-pb-slot]` estava ativo, em vez de
tentar controlar coordenadas exatas.
