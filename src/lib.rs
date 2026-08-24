// A arvore de views do editor aninha `View<View<...>>` fundo o bastante para
// estourar o limite padrao de 128 ao computar layouts. So' aparece em `--release`:
// em dev o rustc nao chega a monomorfizar essas camadas todas.
#![recursion_limit = "512"]

pub mod api;
pub mod app;
pub mod editor;
pub mod state;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(app::App);
}
