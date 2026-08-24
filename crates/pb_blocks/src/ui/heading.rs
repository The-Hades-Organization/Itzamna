//! Cabecalho de secao: sobrelinha, titulo e subtitulo.
//!
//! Aparece em quase todo bloco de conteudo, sempre com a mesma hierarquia
//! tipografica. Campos vazios nao sao renderizados — o painel de propriedades
//! e' o caminho para preencher um campo que ainda nao existe na tela.

use leptos::prelude::*;
use pb_model::BlockId;
use tw_merge::tw_merge;

use crate::editable::Text;

#[component]
pub fn SectionHeading(
    block: BlockId,
    #[prop(into)] eyebrow: String,
    #[prop(into)] title: String,
    #[prop(into)] subtitle: String,
    #[prop(optional)] centered: bool,
    /// Prefixo dos caminhos de edicao, quando o cabecalho nao esta' na raiz do bloco.
    #[prop(into, optional, default = String::new())]
    path_prefix: String,
) -> impl IntoView {
    let p = move |field: &str| format!("{path_prefix}{field}");
    let align = if centered { "text-center items-center" } else { "text-left items-start" };

    view! {
        <div class=tw_merge!("flex flex-col gap-3", align)>
            {(!eyebrow.is_empty())
                .then(|| {
                    view! {
                        <span class="inline-flex items-center rounded-full border border-primary/25 bg-primary/10 px-3 py-1 text-xs font-medium tracking-wide text-primary uppercase">
                            <Text block=block path=p("eyebrow") value=eyebrow />
                        </span>
                    }
                })}
            {(!title.is_empty())
                .then(|| {
                    view! {
                        <h2 class="text-3xl font-semibold tracking-tight text-balance @3xl:text-4xl">
                            <Text block=block path=p("title") value=title />
                        </h2>
                    }
                })}
            {(!subtitle.is_empty())
                .then(|| {
                    view! {
                        <p class="max-w-2xl text-base text-pretty text-muted-foreground">
                            <Text block=block path=p("subtitle") value=subtitle />
                        </p>
                    }
                })}
        </div>
    }
}
