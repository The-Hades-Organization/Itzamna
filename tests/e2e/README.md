# Browser tests

These tests drive a real browser to cover what Rust tests cannot: wasm hydration, HTML5 drag and drop, `contenteditable`, autosave and language switching.

## Run

Every script expects the starter page, so start the server with a new database before each one. The server creates the schema only when it starts.

```sh
# Terminal 1, at the repository root
cargo leptos build
DATABASE_URL="sqlite://$(mktemp -d)/e2e.db" \
  LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_ADDR=127.0.0.1:3000 ./target/debug/itzamna

# Terminal 2; restart the server between scripts
cd tests/e2e
npm install
node editor.mjs
node drag-and-drop.mjs
node persistence.mjs
node saving.mjs
node language.mjs
```

`persistence.mjs`, `saving.mjs` and `language.mjs` create pages, so never point them at a database you care about. `language.mjs` is the only one that also accepts a database another script has used, for example right after `persistence.mjs`.

These variables choose the server and the browser:

| Variable | Default | Purpose |
|---|---|---|
| `URL` | `http://127.0.0.1:3000/` | Address of the server |
| `BROWSER` | `chrome` | `firefox` runs the scripts in Firefox |
| `CHROME` | `/usr/bin/google-chrome-stable` | Path to Chrome or Chromium |
| `FIREFOX` | `/usr/bin/firefox` | Path to Firefox |

`mobile-shot.mjs` is not a test. It captures the editor at phone and desktop widths, opens each drawer and reports whether the page scrolls horizontally. It writes to `OUT` (default `/tmp`).

```sh
OUT=/tmp node mobile-shot.mjs
```

## Drag and drop in Puppeteer

HTML5 drag and drop does not respond to synthetic mouse events. The tests call `page.setDragInterception(true)` and the `drag`, `dragEnter`, `dragOver` and `drop` methods of *ElementHandle*. The equivalents on `page.mouse` do not fire `drop` reliably.

Firefox has none of these methods. There the mouse starts a real drag and moves it over the canvas, but headless Firefox never fires `drop`, so the script dispatches that event itself. A pass in Firefox covers `dragstart` and `dragover` as the browser fires them, not the delivery of `drop`.

The *ElementHandle* methods always dispatch at the center of the element, so the tests do not try to control exact coordinates. They read which `[data-pb-slot]` was active and check that the block landed where the indicator showed.
