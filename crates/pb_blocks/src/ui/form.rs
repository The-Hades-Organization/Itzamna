//! Campos de formulario.
//!
//! Sao *visuais*: renderizam com a aparencia certa e nao enviam nada. Nenhum
//! bloco monta um `<form action=…>`, e o botao e' sempre `type="button"` — ligar
//! um destino de verdade e' decisao de quem publica a pagina, e exigiria um
//! backend que o projeto exportado nao tem.
//!
//! Dentro do editor os campos ficam `readonly`: digitar no canvas daria a
//! impressao de que o texto seria salvo, e ele nao seria.

use leptos::prelude::*;
use tw_merge::tw_merge;

const FIELD: &str = "w-full rounded-md border border-input bg-background px-3 py-2 text-sm \
                     shadow-xs outline-none transition-[color,box-shadow] \
                     placeholder:text-muted-foreground focus-visible:border-ring \
                     focus-visible:ring-[3px] focus-visible:ring-ring/50";

#[component]
pub fn TextField(
    #[prop(into)] input_type: String,
    #[prop(into)] placeholder: String,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    view! {
        <input
            type=input_type
            placeholder=placeholder
            readonly=cfg!(feature = "editable")
            class=tw_merge!(FIELD, "h-10", class)
        />
    }
}

#[component]
pub fn TextArea(
    #[prop(into)] placeholder: String,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    view! {
        <textarea
            placeholder=placeholder
            rows="4"
            readonly=cfg!(feature = "editable")
            class=tw_merge!(FIELD, "resize-y", class)
        ></textarea>
    }
}
