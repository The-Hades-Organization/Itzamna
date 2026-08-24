# __NAME__

Landing page em Rust + [Leptos](https://leptos.dev), gerada pelo Page Builder.
Daqui em diante e' um projeto comum: `src/page.rs` e' a pagina, e os blocos sao
componentes normais em `crates/pb_blocks`.

## Rodar

Requer a toolchain fixada em `rust-toolchain.toml` (nightly) e Node, para o
Tailwind.

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked cargo-leptos
npm install

cargo leptos watch     # desenvolvimento, em http://127.0.0.1:3000
cargo leptos build --release
```

O binario de release fica em `target/release/landing` e os assets em
`target/site`. Para rodar fora do diretorio do projeto:

```bash
LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_ADDR=0.0.0.0:3000 ./target/release/landing
```

## Estrutura

| Caminho | O que e' |
|---|---|
| `src/page.rs` | A pagina: um componente por bloco, com as props por extenso |
| `src/app.rs` | Shell HTML, `<Title>`, rotas |
| `style/main.css` | Tailwind v4 e os tokens de cor do tema |
| `crates/pb_blocks` | Os blocos (hero, features, FAQ…) e as primitivas de UI |
| `crates/pb_model` | Os tipos de dados dos blocos |

Para mudar um texto, edite `src/page.rs`. Para mudar a aparencia de um bloco em
toda a pagina, edite o componente em `crates/pb_blocks/src/blocks/`.
/*__FONT__*/
Os blocos usam **container queries** do Tailwind, e nao breakpoints de viewport:
eles se adaptam a' largura do container em que forem colocados.
/*__HOSTING__*/
