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

[Website](https://itzamna-hades.vercel.app) · [Architecture](docs/architecture.md) · [Deploy](docs/deploy.md) · [Compatibility](docs/compatibility.md) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md)

> [!WARNING]
> **By default Itzamna has no authentication** (`AUTH_MODE=shared`). Anyone who can reach the server can read, change, delete and export every page, so use that mode only on your own machine or a network you trust. Setting `PORT` makes the server listen on every network interface instead of `127.0.0.1`; add `HOST=127.0.0.1` to keep it local.
>
> To open it to the internet, set `AUTH_MODE=accounts`: people sign in with GitHub and only see their own pages. See [Accounts](#accounts).

> [!NOTE]
> Version 1.0.0 is the first stable one. Later 1.x versions keep opening your pages and your database: see [Compatibility](#compatibility). What it does not do, and what was not tested, is in [Limits](#limits).

If this tool is useful to you, consider leaving a ⭐: it helps other people find it.

## Quick start

### With the release binary

The [latest release](https://github.com/The-Hades-Organization/Itzamna/releases/latest) has one Linux x86_64 file with everything inside. It needs glibc 2.34 or newer, as in Debian 12 and Ubuntu 22.04.

```sh
base=https://github.com/The-Hades-Organization/Itzamna/releases/download/v1.0.0
curl -fL --remote-name-all "$base/itzamna-1.0.0-x86_64" "$base/SHA256SUMS"
sha256sum --check SHA256SUMS
chmod +x itzamna-1.0.0-x86_64
./itzamna-1.0.0-x86_64       # http://127.0.0.1:3000
```

This starts the default mode, which has no login and listens only on your machine. To use another port and stay local, set both variables: `HOST=127.0.0.1 PORT=8080 ./itzamna-1.0.0-x86_64`. Read the warning above before you open it to other people. To open it by a name or an address other than `localhost`, set `ALLOWED_HOSTS`: see [Host names](docs/deploy.md#host-names).

### From source

On other systems, or to change the code, you need [rustup](https://rustup.rs) and Node.js 20 or newer (for Tailwind CSS). `rust-toolchain.toml` pins the nightly toolchain and the wasm target.

```sh
rustup toolchain install     # installs what rust-toolchain.toml pins
cargo install --locked cargo-leptos
npm install
cargo leptos watch           # http://127.0.0.1:3000
```

### Your first page

The editor opens with a sample page. Drag a block from the left onto it, or click one to add it at the end. Click a text to change it: Enter confirms and Escape cancels. The panel on the right has the properties of the selected block and, in the Theme tab, the colors, the font and the dark mode. The page is saved by itself. **Export** downloads the project.

On a phone, the blocks and the panel open as drawers: tap a block to add it, and move it with its arrow buttons.

### Where the pages are

The database, `data/page-builder.db`, is created on the first run in the directory you start Itzamna from. Set `DATABASE_URL` to keep it somewhere else, for example `sqlite:///var/data/page-builder.db`.

## Blocks

| Group | Blocks |
|---|---|
| Essentials | Navigation, hero, features, call to action, footer |
| Content | FAQ, checklist, stats, rich text, comparison, feature tabs, steps, text with image, quote |
| Conversion | Pricing, newsletter, contact form |
| Social proof | Testimonials, client logos, team |
| Media | Gallery, video |

## What the editor does

- **Pages.** Several in one database, saved as you edit, with undo and redo.
- **Previews.** The page as it looks on a desktop, a tablet and a phone.
- **Theme.** Brand color, neutral tones, rounding, font and dark mode, with six color presets to start from.
- **Images.** PNG, JPEG, GIF and WebP, up to 2 MB each by default. They are stored in the database and go into the exported project. Uploads start off on a server without accounts that listens beyond its own machine: see [Images](docs/deploy.md#images).
- **Keyboard.** Each block has a button that goes to its panel, and the focus follows what you move.
- **Backups.** With `BACKUP_DIR` set, the server copies the database there by itself: see [Backups](docs/deploy.md#backups).

## What you export

The export button downloads a zip with a cargo-leptos project. `src/page.rs` holds your page as one component per block with its props written out, and `crates/pb_blocks` holds the source of the blocks. A checkbox, on by default, adds a `Dockerfile`, a `docker-compose.yml` and a `fly.toml`.

To run it you need rustup, cargo-leptos and Node.js 20 or newer, as in [From source](#from-source). The `README.md` in the zip has the commands.

What people send with the newsletter and contact form blocks is kept on your server, in `data/forms.jsonl`. The project sends no email and notifies nobody: you read the file, or change `src/forms.rs` to send the data somewhere else. On Fly.io, add a volume first, or the forms are lost: the README in the zip shows how. Projects exported by 0.2.2 or older have forms that send nothing, until you export the page again.

The canvas and the exported page render the same `pb_blocks` crate, so the block markup exists only once. [Architecture](docs/architecture.md) explains this and the other design decisions.

## Accounts

With `AUTH_MODE=accounts`, a page belongs to the account that created it and nobody else can open it. An account is a GitHub user: the same person finds the same pages in any browser. Itzamna asks GitHub for no permission and keeps only the user's numeric id and login.

Without signing in you can try the editor and export the result. That draft stays in your browser, and moves to your account when you sign in. Sending images needs an account. Pages are never deleted by themselves, only by their owner.

If you lose access to your GitHub user, you lose access to your pages here. Export the ones that matter.

[Deploy](docs/deploy.md#accounts-with-github) shows how to turn it on.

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
| `src/api` | Server functions: what the browser can ask of the server. |
| `src/server` | Routes, access control, sign-in, SQLite persistence and backups. |
| `tests/e2e` | Browser tests (Puppeteer). |
| `tests/release` | Scripts that try a release binary in CI. |

## Tests

```sh
cargo test -p pb_model -p pb_blocks -p pb_export -p pb_i18n
cargo test -p itzamna --no-default-features --features ssr   # server and editor state
cargo test -p pb_export -- --ignored     # builds and runs an exported project; takes minutes
```

Hydration, drag and drop, inline editing, autosave, accounts and language switching need a real browser: see [tests/e2e](tests/e2e/README.md).

## Deploy

You can host the release binary, on its own or with [Hephaestus](https://github.com/The-Hades-Organization/Hephaestus). The repository also has a `Dockerfile` and a Render blueprint, which CI does not build. [Deploy](docs/deploy.md) covers all of them, every environment variable, and how to update. Read the warning at the top of this page first.

## Limits

- The release binary is only for Linux x86_64. Other systems build from source.
- With accounts, GitHub is the only way to sign in.
- Two tabs or two people editing the same page overwrite each other: the last save wins.
- An exported project does not go back into the editor. Exporting again makes a new project, without the changes you made to the old one.
- Exported pages that use Inter, the default font, load it from Google Fonts. The other three options load nothing from outside.

**Not tested in 1.0.0:**

- Signing in through the real GitHub, or with the release binary. The tests use a stand-in for GitHub and a development build.
- The Docker image and the Render blueprint of this repository.
- The volume that keeps the forms of an exported project on Fly.io.
- The editor with a real screen reader.
- Vimeo videos with a password, and casting a video to a TV.

## Compatibility

[docs/compatibility.md](docs/compatibility.md) has the details. In short, every 1.x version:

- opens the pages and the database of any earlier release, 0.x included;
- keeps the names and the meaning of the environment variables;
- leaves alone the projects you exported, which need nothing from Itzamna.

Before you update, stop Itzamna and copy the database: see [Update](docs/deploy.md#update). Going back to an older version works while the database keeps its format, as from 1.0.0 to 0.2.2.

Security fixes go to the latest 1.x version only: see [SECURITY.md](SECURITY.md#supported-versions).

## Contributing

Issues and pull requests are welcome in English or Brazilian Portuguese. Read [CONTRIBUTING.md](CONTRIBUTING.md) first, and report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## License and credits

Itzamna is released under the [MIT License](LICENSE), including the crates copied into exported projects.

The Tailwind classes of some UI components come from [rust-ui](https://rust-ui.com) (MIT), the icons from [Lucide](https://lucide.dev) (ISC) and the social network logos from [Simple Icons](https://simpleicons.org) (CC0). Their notices are in [docs/third-party.md](docs/third-party.md).
