<p align="center">
  <img src="assets/banner.svg" alt="Itzamna: drag the blocks, keep the code. Visual page builder that exports a complete Leptos + Axum project." width="100%">
</p>

# Itzamna

[![CI](https://github.com/The-Hades-Organization/Itzamna/actions/workflows/ci.yml/badge.svg)](https://github.com/The-Hades-Organization/Itzamna/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust nightly](https://img.shields.io/badge/rust-nightly-orange.svg)

**English** · [Português (Brasil)](README.pt-BR.md)

Itzamna is a visual landing page builder written in Rust. You drag blocks onto a canvas, edit the text in place, adjust the theme, and export a complete [Leptos](https://leptos.dev) + Axum project that you can build, change and host yourself.

It is for Rust developers who want to assemble a page visually and still own ordinary code at the end. The exported project does not depend on a running Itzamna.

[Architecture](docs/architecture.md) · [Deploy](docs/deploy.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

> [!WARNING]
> **Itzamna has no authentication.** Anyone who can reach the server can read, change, delete and export every page. Run it on your own machine, or put access control in front of it (a VPN, an SSH tunnel, or a reverse proxy that requires login). Setting `PORT` makes the server listen on every network interface instead of `127.0.0.1`; add `HOST=127.0.0.1` to keep it local.

> [!NOTE]
> Itzamna is pre-1.0 and has no published release: you run it from source, and the format of saved pages can still change.
>
> - **Works today:** the 22 blocks, inline text editing, drag and drop, themes, undo and redo, autosave to SQLite, several pages, desktop, tablet and phone previews, and project export.
> - **Still open:** user accounts, deleting a page from the editor, and image upload (images are referenced by URL). The newsletter and contact form blocks are visual only: they do not send anything until you connect them in the exported code.

## Quick start

You need [rustup](https://rustup.rs) and Node.js 20 or newer (for Tailwind CSS). `rust-toolchain.toml` pins the nightly toolchain and the wasm target.

```sh
rustup toolchain install     # installs what rust-toolchain.toml pins
cargo install --locked cargo-leptos
npm install
cargo leptos watch           # http://127.0.0.1:3000
```

The database, `data/page-builder.db`, is created on the first run. Set `DATABASE_URL` to keep it somewhere else, for example `sqlite:///var/data/page-builder.db`.

## Blocks

| Group | Blocks |
|---|---|
| Essentials | Navigation, hero, features, call to action, footer |
| Content | FAQ, checklist, stats, rich text, comparison, feature tabs, steps, text with image, quote |
| Conversion | Pricing, newsletter, contact form |
| Social proof | Testimonials, client logos, team |
| Media | Gallery, video |

## What you export

The export button downloads a zip with a cargo-leptos project. `src/page.rs` holds your page as one component per block with its props written out, and `crates/pb_blocks` holds the source of the blocks. A checkbox adds a `Dockerfile`, a `docker-compose.yml` and a `fly.toml`.

The canvas and the exported page render the same `pb_blocks` crate, so the block markup exists only once. [Architecture](docs/architecture.md) explains this and the other design decisions.

## Languages

The editor is available in English and Brazilian Portuguese. It uses the language you picked in the toolbar, then the one your browser asks for, then English.

New pages and new blocks start in the language of the interface. Changing it does not translate text already written. Each page also has a language of its own, set in the Theme tab and declared in the exported HTML. Pages saved before this option existed open as Brazilian Portuguese.

## Project layout

| Path | What it holds |
|---|---|
| `crates/pb_model` | The document, the theme and the props of each block. No UI dependency. |
| `crates/pb_blocks` | The blocks and the UI primitives, shared with the exported project. |
| `crates/pb_export` | Generation of `src/page.rs` and of the zip. Server only. |
| `crates/pb_i18n` | The strings of the editor in each language. |
| `src/editor` | Palette, canvas, drag and drop, inspector, toolbar. |
| `src/state` | Editor state and undo history. |
| `src/api` | Server functions and SQLite persistence. |
| `tests/e2e` | Browser tests (Puppeteer). |

## Tests

```sh
cargo test -p pb_model -p pb_blocks -p pb_export -p pb_i18n
cargo test -p itzamna --no-default-features --features ssr   # server and editor state
cargo test -p pb_export -- --ignored     # type-checks an exported project; takes minutes
```

Hydration, drag and drop, inline editing, autosave and language switching need a real browser: see [tests/e2e](tests/e2e/README.md).

## Deploy

The repository has a script that builds a single self-contained binary, a `Dockerfile` and a Render blueprint. [Deploy](docs/deploy.md) covers hosting and how to keep the SQLite file between deploys. Read the authentication warning at the top of this page first.

## Contributing

Issues and pull requests are welcome in English or Brazilian Portuguese. Read [CONTRIBUTING.md](CONTRIBUTING.md) first, and report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## License and credits

Itzamna is released under the [MIT License](LICENSE), including the crates copied into exported projects.

The Tailwind classes of some UI components come from [rust-ui](https://rust-ui.com) (MIT), the icons from [Lucide](https://lucide.dev) (ISC) and the social network logos from [Simple Icons](https://simpleicons.org) (CC0). Their notices are in [docs/third-party.md](docs/third-party.md).
