//! Primitivas de layout compartilhadas pelos blocos.

use leptos::prelude::*;
use tw_merge::tw_merge;

/// Faixa de largura total.
///
/// Carrega `@container`, e nao breakpoints de viewport: e' isso que faz o
/// seletor de dispositivo do editor funcionar sem iframe — os blocos respondem
/// a' largura do canvas, nao a' da janela. A pagina exportada herda a mesma
/// propriedade, o que a torna reutilizavel dentro de qualquer coluna.
#[component]
pub fn Section(
    #[prop(into, optional)] id: String,
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <section id=id class=tw_merge!("@container w-full", class)>
            {children()}
        </section>
    }
}

/// Limita a largura da linha de leitura e aplica o respiro lateral.
#[component]
pub fn Container(
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=tw_merge!("mx-auto w-full max-w-6xl px-6", class)>{children()}</div>
    }
}

/// Classes de grade para uma contagem de colunas.
///
/// Os cortes sao em `@xl` (576px) e `@5xl` (1024px) para que a previa de tablet
/// (768px) caia em duas colunas e a de desktop no numero cheio.
pub fn grid_cols(columns: usize) -> &'static str {
    match columns {
        1 => "grid-cols-1",
        2 => "grid-cols-1 @xl:grid-cols-2",
        4 => "grid-cols-1 @xl:grid-cols-2 @5xl:grid-cols-4",
        _ => "grid-cols-1 @xl:grid-cols-2 @5xl:grid-cols-3",
    }
}
