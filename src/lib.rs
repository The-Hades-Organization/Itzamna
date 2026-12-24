// The editor's view tree nests `View<View<...>>` deep enough to blow the default
// limit of 128 when computing layouts. It only shows up with `--release`: in dev
// rustc never monomorphizes that many layers.
#![recursion_limit = "512"]

pub mod api;
pub mod app;
pub mod editor;
pub mod i18n;
#[cfg(feature = "ssr")]
pub mod server;
pub mod state;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(app::App);
}
