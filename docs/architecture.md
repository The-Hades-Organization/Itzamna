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
| `src/api` | Server functions and the SQLite pool. |

The `itzamna` package builds twice: the server binary with the `ssr` feature, and the wasm library with `hydrate`.

## Path of an edit

1. The editor route loads the most recently updated page during server rendering, so the first paint already shows it. An empty database gets a starter page in the language of the interface.
2. Every change to the document goes through `EditorState::edit`, which records the previous document for undo and then applies the change. A direct write to the document would leave a gap in the history.
3. The same call queues the page, under its id, to be saved once changes pause. Switching pages saves what is waiting first, and a failed save keeps the page open. Saves run one at a time, so an older version cannot overwrite a newer one. The toolbar shows whether the page is saved, pending, saving or failed.
4. The server stores the whole document as JSON in one row of the `documents` table. The last write wins: two tabs editing the same page overwrite each other.

There is no authentication or authorization at any step. See [SECURITY.md](../SECURITY.md).

## Export

`GET /export/{id}.zip` reads the saved document and returns a cargo-leptos project. It is an ordinary Axum route, not a server function, so the browser downloads the file directly.

The generator writes no block markup. It writes the page composition and the props of each block as Rust literals, and copies the `pb_model` and `pb_blocks` sources, which are embedded in the server binary. There is no second implementation of the blocks that could drift from the canvas.

The `editable` feature of `pb_blocks` is the difference between the two sides. The editor turns it on and text becomes `contenteditable`. The exported project leaves it off, so text is plain text nodes and no editing code reaches the published wasm.

The ignored test `generated_project_compiles` runs `cargo check` on an exported project that contains every block. It catches what the syntax tests cannot, such as a block that needs a dependency missing from the exported `Cargo.toml`.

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

### The interface and the page have separate languages

The language of the interface comes from the `itzamna_locale` cookie, then from `Accept-Language`, then falls back to English. The server decides it and writes it to `<html lang>`, and the browser reads it from there, so the hydrated text always matches the one received. New pages and new blocks start in that language; changing it never touches text already written.

The page has a `lang` of its own, which the export writes to its HTML. The names in the catalog are fields of a struct, so a language that misses one does not compile.

### The toolchain is a pinned nightly

The workspace enables the `nightly` feature of Leptos. `rust-toolchain.toml` pins the nightly by date so that a new compiler does not break the build unannounced. The exported project carries its own `rust-toolchain.toml`.
