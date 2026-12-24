<p align="center">
  <img src="assets/banner.svg" alt="Itzamna: drag the blocks, keep the code. Visual page builder that exports a complete Leptos + Axum project." width="100%">
</p>

# Itzamna

Gerador visual de landing pages, inteiro em Rust. Você arrasta blocos para o
canvas, edita os textos direto na página, ajusta o tema — e exporta um projeto
**cargo-leptos + Axum completo e hospedável**.

São 22 blocos em cinco grupos: essenciais (navegação, hero, benefícios, CTA,
rodapé), conteúdo (FAQ, lista, números, texto, comparativo, abas, passo a passo,
texto + imagem, citação), conversão (planos, captura de e-mail, formulário),
prova social (depoimentos, logos, equipe) e mídia (galeria, vídeo).

Stack: [Leptos](https://leptos.dev) 0.8 (SSR + hydration), Axum, SQLite,
Tailwind CSS v4. Os componentes seguem a linguagem visual do
[rust-ui](https://rust-ui.com) (MIT).

## Rodar

Requer Node (para o Tailwind) e a toolchain fixada em `rust-toolchain.toml`.

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked cargo-leptos
npm install

cargo leptos watch     # http://127.0.0.1:3000
```

O banco (`data/page-builder.db`) é criado sozinho na primeira execução.

## A decisão que sustenta o resto

O markup dos blocos existe **uma única vez**. O crate `pb_blocks` é renderizado
no canvas do editor *e* vai vendorizado dentro do projeto exportado — o codegen
não emite nenhum `view!` em string, só a composição e as props por extenso. É
isso que impede o editor e o export de divergirem, e o teste
`generated_project_compiles` é o que mantém a promessa honesta.

A diferença entre os dois lados é a feature `editable` de `pb_blocks`: ligada, os
textos viram `contenteditable`; desligada, viram nós de texto comuns e nenhuma
linha de código de edição chega ao wasm publicado.

## Estrutura

| Caminho | O que é |
|---|---|
| `crates/pb_model` | `Document`, `Theme`, props dos blocos. Sem dependência de UI. |
| `crates/pb_blocks` | Os 22 blocos e as primitivas de UI. Compartilhado com o export. |
| `crates/pb_export` | Codegen do `src/page.rs` e montagem do zip. Só servidor. |
| `src/editor` | Paleta, canvas, drag-and-drop, inspetor, barra superior. |
| `src/state` | `EditorState`, histórico de undo/redo. |
| `src/api` | Server functions de persistência (SQLite). |

## Quatro detalhes que não são óbvios

**A edição inline só grava no `blur`.** Escrever no signal a cada tecla
re-renderizaria o bloco e destruiria o caret — um debounce não resolveria, só
adiaria. Enquanto o campo tem foco, o DOM é a fonte da verdade. De quebra, o
undo fica com uma entrada por edição, e não por caractere.

**O drop usa o índice que o indicador mostrou**, e não um recalculado na hora do
`drop`. Recalcular abre a chance de o bloco cair num lugar diferente daquele que
a linha azul prometia.

**Os blocos usam container queries (`@container`), não breakpoints de viewport.**
É o que faz a prévia de tablet/celular funcionar só estreitando o canvas, sem
iframe — e deixa a página exportada reutilizável dentro de qualquer coluna.

**As abas de recursos trocam por CSS, não por JavaScript.** Um `<input
type="radio">` escondido por aba e as variantes `peer-checked/tabN:` do Tailwind
dão conta — o que mantém a página exportada inteiramente estática. O preço é o
teto de cinco abas em `MAX_TABS`: o Tailwind só enxerga classes escritas
literalmente no fonte, então cada aba possível tem a sua linha em
`tab_classes()`. Um `format!("peer/tab{i}")` compilaria e não geraria CSS nenhum.

## Testes

```bash
cargo test -p pb_model -p pb_export           # modelo e codegen
cargo test -p pb_export -- --ignored          # compila o projeto exportado (~1 min)
```

Hidratação, drag-and-drop, `contenteditable` e autosave não dão para testar em
Rust; ficam em `tests/e2e/` (Puppeteer). Veja o README de lá.

## No celular

O editor é usável no telefone. Abaixo de `lg` a paleta e o inspetor deixam de
ser colunas e viram gavetas sobrepostas, abertas pelos dois botões que ficam
presos nas pontas da barra superior; o canvas ocupa a largura toda. Como
arrastar não existe em touch, a paleta adiciona o bloco ao fim ao toque, e a
reordenação fica com os botões ↑/↓ da moldura do bloco.

Vale reparar que aqui os cortes são de **viewport** (`lg:`), ao contrário dos
blocos, que respondem à largura do canvas por container query. São duas coisas
diferentes no mesmo projeto: o chrome do editor reage ao aparelho, o conteúdo da
página reage ao espaço em que está desenhado.

## Deploy

Há um `Dockerfile` e um `render.yaml` prontos na raiz — o serviço sobe no Render
como blueprint, sem formulário a preencher. Passo a passo, persistência do
SQLite e como testar a imagem localmente: [`DEPLOY.md`](DEPLOY.md).

## Licença dos componentes

As classes Tailwind dos componentes de UI vêm do rust-ui (MIT), os ícones do
[Lucide](https://lucide.dev) (ISC) e as marcas das redes sociais do
[Simple Icons](https://simpleicons.org) (CC0).
