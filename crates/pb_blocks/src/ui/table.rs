//! Tabela.
//!
//! O `overflow-x-auto` no envoltorio nao e' cosmetico: uma tabela com quatro
//! colunas nao cabe num celular, e sem ele a pagina inteira ganharia rolagem
//! horizontal em vez de so' a tabela.

use leptos::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn Table(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class="w-full overflow-x-auto rounded-xl border border-border">
            <table class=tw_merge!("w-full caption-bottom text-sm", class)>{children()}</table>
        </div>
    }
}
