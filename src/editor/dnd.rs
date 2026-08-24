//! Mecanica de arraste do canvas.
//!
//! O arraste nunca move o DOM: ele resolve um *indice de insercao* a partir da
//! geometria da tela e o restante e' uma mutacao no documento, que o Leptos
//! re-renderiza. Mexer nos nos diretamente — como faz o componente de
//! drag-and-drop do rust-ui — brigaria com o sistema reativo, que considera
//! esses nos seus.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::state::{DragPayload, EditorState};

/// Atributo que marca um filho do canvas como bloco posicionavel.
pub const BLOCK_ATTR: &str = "data-pb-block";

/// Em que posicao da lista o bloco cairia, dado o Y do cursor.
///
/// Percorre os filhos marcados e devolve o indice do primeiro cujo meio esta'
/// abaixo do cursor; se nenhum estiver, o destino e' o fim da lista.
pub fn insertion_index(container: &web_sys::Element, client_y: f64) -> usize {
    let children = container.children();
    let mut index = 0usize;

    for i in 0..children.length() {
        let Some(child) = children.item(i) else { continue };
        if !child.has_attribute(BLOCK_ATTR) {
            continue;
        }
        let rect = child.get_bounding_client_rect();
        if client_y < rect.top() + rect.height() / 2.0 {
            return index;
        }
        index += 1;
    }

    index
}

/// Inicia um arraste, registrando o payload no estado.
///
/// O `set_data` e' obrigatorio mesmo sem uso: sem ele o Firefox nao dispara o
/// arraste. O valor em si e' irrelevante — quem carrega a informacao e' o signal.
pub fn start_drag(state: EditorState, ev: &web_sys::DragEvent, payload: DragPayload) {
    if let Some(dt) = ev.data_transfer() {
        let _ = dt.set_data("text/plain", "pb");
        dt.set_effect_allowed("move");
    }
    state.drag.set(Some(payload));
}

pub fn end_drag(state: EditorState) {
    state.drag.set(None);
    state.drop_index.set(None);
}

/// Trata `dragover` sobre o canvas: marca a posicao de insercao.
pub fn over_canvas(state: EditorState, ev: &web_sys::DragEvent) {
    if state.drag.get_untracked().is_none() {
        return;
    }
    // Sem `prevent_default` o navegador recusa o drop.
    ev.prevent_default();
    if let Some(dt) = ev.data_transfer() {
        dt.set_drop_effect("move");
    }

    let Some(container) = current_target_element(ev) else { return };
    let index = insertion_index(&container, f64::from(ev.client_y()));
    if state.drop_index.get_untracked() != Some(index) {
        state.drop_index.set(Some(index));
    }
}

/// Sai do canvas de verdade?
///
/// `dragleave` borbulha dos filhos, entao mover o cursor de um bloco para o
/// vizinho dispara o evento no container. Limpar o indicador nesses casos o
/// faria piscar a cada bloco atravessado.
pub fn leave_canvas(state: EditorState, ev: &web_sys::DragEvent) {
    let Some(container) = current_target_element(ev) else { return };
    let still_inside = ev
        .related_target()
        .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
        .is_some_and(|node| container.contains(Some(&node)));

    if !still_inside {
        state.drop_index.set(None);
    }
}

/// Trata `drop` sobre o canvas: aplica a mutacao no documento.
pub fn drop_on_canvas(state: EditorState, ev: &web_sys::DragEvent) {
    ev.prevent_default();
    let Some(payload) = state.drag.get_untracked() else { return };

    // Prefere o indice que o indicador mostrou. Recalcular aqui pela posicao do
    // cursor pode divergir do que o usuario viu — basta o ponteiro se mover
    // entre o ultimo `dragover` e o `drop`, e o bloco cai num lugar diferente
    // daquele que a linha azul prometia.
    let index = state.drop_index.get_untracked().or_else(|| {
        current_target_element(ev).map(|c| insertion_index(&c, f64::from(ev.client_y())))
    });
    let Some(index) = index else {
        end_drag(state);
        return;
    };

    match payload {
        DragPayload::New(kind) => {
            let mut new_id = None;
            state.edit(|doc| new_id = Some(doc.insert(index, kind.default_props())));
            if let Some(id) = new_id {
                state.select(id);
            }
        }
        DragPayload::Move(id) => {
            state.edit(|doc| doc.move_to(id, index));
            state.select(id);
        }
    }

    end_drag(state);
}

fn current_target_element(ev: &web_sys::DragEvent) -> Option<web_sys::Element> {
    ev.current_target()?.dyn_into::<web_sys::Element>().ok()
}
