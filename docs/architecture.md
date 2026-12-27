# Architecture

Itzamna is one Leptos application, rendered on the server and hydrated in the browser, plus four internal crates. The editor and the exported page render their blocks from the same crate, and most of the design follows from that.

## Components

| Path | Role |
|---|---|
| `crates/pb_model` | `Document`, `Theme` and the typed props of each block. No Leptos dependency; compiles natively and to wasm. |
| `crates/pb_blocks` | The block components and the UI primitives. Used by the canvas and copied into every exported project. |
| `crates/pb_export` | Generates `src/page.rs` and builds the zip. Compiled only into the server. |
| `crates/pb_i18n` | The strings of the editor in each language, and the choice of language for a request. |
| `src/editor` | Palette, canvas, drag and drop, inspector and toolbar. |
| `src/state` | `EditorState` and the undo history. |
| `src/api` | Server functions and the errors they return. |
| `src/server` | Routes, access control, sign-in, the SQLite database and its backups. |

The `itzamna` package builds twice: the server binary with the `ssr` feature, and the wasm library with `hydrate`.

## Path of an edit

1. The editor route loads the most recently updated page during server rendering, so the first paint already shows it. Without one, it shows a starter page in the language of the interface. In the shared mode that page is stored right away; with accounts it is stored at the first edit, so that crawlers and people who only look write nothing.
2. Every change to the document goes through `EditorState::edit`, which records the previous document for undo and then applies the change. A direct write to the document would leave a gap in the history.
3. The same call queues the page, under its id, to be saved once changes pause. Switching pages saves what is waiting first, and a failed save keeps the page open. Saves run one at a time, so an older version cannot overwrite a newer one. The toolbar shows whether the page is saved, pending, saving or failed.
4. The server stores the whole document as JSON in one row of the `documents` table. The last write wins: two tabs editing the same page overwrite each other.

## Accounts

`AUTH_MODE` chooses between two modes. In `shared`, the default, everybody works on the same pages and there is no login. In `accounts`, each page has an owner. The rest of this section is about the second.

**Every page is reached through its owner.** The database pool is private to `src/server/store`. The only way out is `Pages`, which holds the owner and puts it in each query, and `Pages` for an account can only be made from a `User`, which only a valid session yields. A new server function therefore has no way to forget the check. The page of somebody else gives the same answer as one that does not exist.

**The owner is the account, not the session.** `users` holds an id and nothing else. `identities` says which external users lead to it, by provider and by an id the provider never reassigns; a GitHub login can change hands. One account can have several identities, which leaves room for other ways to sign in. `sessions` holds the hash of a random token whose value only exists in a cookie, and can be thrown away at any time without touching a page.

**Drafts live in the browser.** Without an account the page is kept in `localStorage`, one entry per page, so that two tabs do not erase each other. The same place keeps edits the server refused, for example because the session ended, labeled with the account they belong to. After signing in the browser sends them to `recover_document`, which never overwrites: edits go back to their page only if it did not change since, and become a page of their own otherwise. Two tabs that each made a draft leave two pages, because neither edit can be told to be the wrong one.

**The browser never chooses an id.** The id of a draft is mixed with the account into the id of the stored page. Sending the same draft twice finds the same page, and proposing the id of somebody else's page neither reaches nor reveals it.

**The sign-in** is the OAuth web flow of GitHub with PKCE and no scope. The state is random, works once, expires in ten minutes and has to match a cookie. `src/server/github.rs` is the only file that knows about GitHub; it returns an `Identity`. Tests replace GitHub through the `fake-github` feature, which does not compile in release.

## Export

`POST /export` receives a document and returns a cargo-leptos project. The button of the editor uses it with what is on screen, so exporting works without an account and when the server has no room to save the page. `GET /export/{id}.zip` does the same with a stored page. Both are ordinary Axum routes, not server functions, so the zip travels as it is.

The generator writes no block markup. It writes the page composition and the props of each block as Rust literals, and copies the `pb_model` and `pb_blocks` sources, which are embedded in the server binary. There is no second implementation of the blocks that could drift from the canvas.

The `editable` feature of `pb_blocks` is the difference between the two sides. The editor turns it on and text becomes `contenteditable`. The exported project leaves it off, so text is plain text nodes and no editing code reaches the published wasm.

The ignored test `generated_project_compiles_and_receives_forms` builds an exported project that contains every block, runs it and sends its forms. It catches what the syntax tests cannot, such as a block that needs a dependency missing from the exported `Cargo.toml`.

## Decisions

### Inline edits commit on blur

Writing to the document on each keystroke would re-render the block and destroy the caret; a debounce would only delay that. While a field has focus, the DOM is the source of truth. Undo therefore gets one entry per edit instead of one per character. Enter commits, and Escape restores the original text.

### A drop uses the index the indicator showed

The canvas computes the insertion index on `dragover` and shows it as a line. The drop reuses that index. Recomputing it from the pointer at drop time could place the block somewhere other than where the line was.

The dragged item lives in a signal rather than in `dataTransfer`, because browsers do not let a page read `dataTransfer` values during `dragover`.

### Blocks use container queries, the editor uses viewport breakpoints

A block adapts to the width of its container (`@container`). The tablet and phone previews therefore only narrow the canvas, with no iframe, and an exported block adapts to whatever column holds it.

The editor itself responds to the device. Below the `lg` breakpoint, the palette and the inspector become drawers over the canvas. HTML5 drag and drop does not work with touch, so tapping a palette item adds the block at the end of the page, and the arrow buttons on the block frame reorder it.

### Feature tabs switch with CSS

Each tab is a hidden radio input, and Tailwind's `peer-checked/tabN:` variants show its panel, so switching tabs needs no JavaScript. The cost is a fixed maximum, `MAX_TABS`. Tailwind only generates classes that appear literally in the source, so `tab_classes()` spells out one entry per possible tab. A class built with `format!("peer/tab{i}")` would compile and produce no CSS.

### Undo stores whole documents

The history keeps snapshots of the document, up to a fixed limit. A landing page has dozens of blocks, so copying it is cheap enough to avoid a system of reversible commands. Opening another page clears the history.

### A saved page says which format it has

The JSON of a page carries `format`, a number that `crates/pb_model/src/format.rs` defines. Reading a page is the only way to get a `Document`, so the database, the drafts in the browser and the pages sent to be exported all pass the same check. An older page is upgraded in memory, one version at a time, and written in the new format at its next save; opening it changes nothing on disk. Pages of release 0.1.0 have no number and count as format 1.

A page of a newer format is refused and left as it is. Reading what can be understood would drop the rest, and the next save would make the loss final.

The tables have a version of their own, in SQLite's `user_version`. The server does not start on a database whose number it does not know.

### Images are for the editor, not for the internet

Uploaded images are rows in SQLite, owned like the pages: `Images` can only be made from `Pages`, and every query has the owner. That keeps a backup in one file and lets an account go with everything it had.

The server tells the type from the first bytes and reads the dimensions, but does not decode the pixels. It serves the image with the type it found. An image is only sent to its owner, for a page of the same site: a link to it, or another site showing it, gets a 404. Sending needs an account when there are accounts, so nobody can host files here anonymously. Without accounts, uploads start off unless the server only listens on loopback.

Images are read from the database in pieces as they are sent. An export has to be whole in memory, so there is a limit for the images of all exports together, and each person has one of those exports at a time.

The address inside a page is `/images/<id>.<type>`. The export writes the file to `public/images`, which the exported project serves under that same path, so the page needs no rewriting.

Nothing records which page uses which image. Once an hour the server looks for the addresses in the text of the pages and notes the images without a page; a week later it deletes them. The wait covers undo and the edits a browser has not been able to save.

### The interface and the page have separate languages

The language of the interface comes from the `itzamna_locale` cookie, then from `Accept-Language`, then falls back to English. The server decides it and writes it to `<html lang>`, and the browser reads it from there, so the hydrated text always matches the one received. New pages and new blocks start in that language; changing it never touches text already written.

The page has a `lang` of its own, which the export writes to its HTML. The names in the catalog are fields of a struct, so a language that misses one does not compile.

### The toolchain is a pinned nightly

The workspace enables the `nightly` feature of Leptos. `rust-toolchain.toml` pins the nightly by date so that a new compiler does not break the build unannounced. The exported project carries its own `rust-toolchain.toml`.
