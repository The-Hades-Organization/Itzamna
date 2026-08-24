//! Edicao inline de texto.
//!
//! O mesmo `pb_blocks` renderiza o canvas do editor e a pagina exportada. A
//! diferenca esta' na feature `editable`: com ela ligada, [`Text`] vira um
//! `contenteditable`; sem ela, vira um no' de texto comum e nenhum codigo de
//! edicao chega ao wasm publicado.

use leptos::prelude::*;
use pb_model::BlockId;

/// Uma edicao de texto concluida, pronta para ser aplicada ao documento.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub block: BlockId,
    /// Caminho do campo, no formato aceito por `BlockProps::set_text`.
    pub path: String,
    pub value: String,
}

/// Fornecido pelo editor via contexto. Ausente na pagina exportada.
#[derive(Clone, Copy)]
pub struct EditContext {
    pub on_commit: Callback<TextEdit>,
}

/// Um trecho de texto de um bloco.
///
/// Renderiza sempre um no' inline; a tipografia fica no elemento pai, para que
/// o mesmo componente sirva a um `<h1>` e a um `<p>`.
#[component]
pub fn Text(
    block: BlockId,
    #[prop(into)] path: String,
    #[prop(into)] value: String,
) -> impl IntoView {
    #[cfg(not(feature = "editable"))]
    {
        let _ = (block, path);
        value.into_any()
    }

    #[cfg(feature = "editable")]
    {
        editable_span(block, path, value)
    }
}

#[cfg(feature = "editable")]
fn editable_span(block: BlockId, path: String, value: String) -> AnyView {
    use wasm_bindgen::JsCast;

    let Some(ctx) = use_context::<EditContext>() else {
        // Feature ligada mas sem editor por perto: renderiza como texto puro.
        return value.into_any();
    };

    /// Le o texto atual de um alvo de evento.
    fn current_text(target: Option<web_sys::EventTarget>) -> Option<(web_sys::HtmlElement, String)> {
        let el = target?.dyn_into::<web_sys::HtmlElement>().ok()?;
        let text = el.text_content().unwrap_or_default();
        Some((el, text))
    }

    let original = value.clone();

    // O commit acontece no blur, nunca a cada tecla. Escrever no documento
    // durante a digitacao re-renderizaria o bloco e destruiria o caret — o
    // `contenteditable` e' a fonte da verdade enquanto tem foco.
    let on_blur = {
        let original = original.clone();
        let path = path.clone();
        move |ev: web_sys::FocusEvent| {
            let Some((_, text)) = current_text(ev.target()) else { return };
            if text != original {
                ctx.on_commit.run(TextEdit {
                    block,
                    path: path.clone(),
                    value: text,
                });
            }
        }
    };

    let on_keydown = {
        let original = original.clone();
        move |ev: web_sys::KeyboardEvent| match ev.key().as_str() {
            // Enter confirma em vez de inserir quebra de linha: cada campo e'
            // uma linha de texto, e paragrafos sao campos separados.
            "Enter" => {
                ev.prevent_default();
                if let Some((el, _)) = current_text(ev.target()) {
                    let _ = el.blur();
                }
            }
            "Escape" => {
                ev.prevent_default();
                if let Some((el, _)) = current_text(ev.target()) {
                    // Restaura antes de sair: o handler de blur compara com o
                    // valor original e, sendo iguais, nao emite commit.
                    el.set_text_content(Some(&original));
                    let _ = el.blur();
                }
            }
            _ => {}
        }
    };

    view! {
        <span
            class="pb-editable"
            contenteditable="plaintext-only"
            spellcheck="false"
            data-pb-path=path
            on:blur=on_blur
            on:keydown=on_keydown
        >
            {value}
        </span>
    }
    .into_any()
}
