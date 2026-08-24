//! Painel de propriedades do bloco selecionado, e editor de tema.
//!
//! A edicao inline no canvas ja' cobre todo o *texto*. O que sobra para este
//! painel e' o que nao tem representacao textual: variantes, contagem de
//! colunas, icones, destinos de link, imagens e a composicao das listas.

use leptos::prelude::*;
use pb_blocks::icon::Icon;
use pb_model::blocks::*;
use pb_model::{BlockId, BlockProps, FontChoice, Oklch};

use crate::editor::fields::*;
use crate::state::{EditorState, use_editor};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Block,
    Theme,
}

#[component]
pub fn Inspector() -> impl IntoView {
    let state = use_editor();
    let tab = RwSignal::new(Tab::Block);

    view! {
        <aside class="flex w-80 shrink-0 flex-col border-l border-border bg-card">
            <div class="flex shrink-0 gap-1 border-b border-border p-2">
                {[(Tab::Block, "Bloco"), (Tab::Theme, "Tema")]
                    .into_iter()
                    .map(|(t, label)| {
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    format!(
                                        "flex-1 rounded-md px-3 py-1.5 text-xs font-medium transition-colors {}",
                                        if tab.get() == t {
                                            "bg-accent text-accent-foreground"
                                        } else {
                                            "text-muted-foreground hover:bg-accent/60"
                                        },
                                    )
                                }
                                on:click=move |_| tab.set(t)
                            >
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="flex flex-col gap-4 overflow-y-auto p-4">
                {move || match tab.get() {
                    Tab::Theme => theme_editor(state),
                    Tab::Block => {
                        match state.selected.get() {
                            None => empty_hint(),
                            Some(id) => {
                                match state.doc.with(|d| d.get(id).map(|b| b.props.clone())) {
                                    None => empty_hint(),
                                    Some(props) => block_editor(state, id, props),
                                }
                            }
                        }
                    }
                }}
            </div>
        </aside>
    }
}

fn empty_hint() -> AnyView {
    view! {
        <p class="text-sm text-muted-foreground">
            "Selecione um bloco no canvas para editar suas propriedades. Os textos você edita direto na página."
        </p>
    }
        .into_any()
}

/* ------------------------------ utilitarios -------------------------------- */

fn edit_block(state: EditorState, id: BlockId, f: impl FnOnce(&mut BlockProps) + 'static) {
    state.edit(move |doc| {
        if let Some(block) = doc.get_mut(id) {
            f(&mut block.props);
        }
    });
}

/// Edita as props tipadas de um bloco, ignorando silenciosamente se o bloco
/// mudou de tipo entre a renderizacao do painel e o clique.
macro_rules! edit_as {
    ($state:expr, $id:expr, $variant:ident, $f:expr) => {{
        let f = $f;
        edit_block($state, $id, move |props| {
            if let BlockProps::$variant(p) = props {
                f(p);
            }
        })
    }};
}

/// Move um item de lista uma posicao, sem sair dos limites.
fn shift<T>(items: &mut Vec<T>, index: usize, delta: isize) {
    let to = index as isize + delta;
    if to < 0 || to as usize >= items.len() {
        return;
    }
    let item = items.remove(index);
    items.insert(to as usize, item);
}

fn index_of<T: PartialEq + Copy>(all: &[T], value: T) -> usize {
    all.iter().position(|v| *v == value).unwrap_or(0)
}

/* --------------------------------- dispatch -------------------------------- */

fn block_editor(state: EditorState, id: BlockId, props: BlockProps) -> AnyView {
    let kind = props.kind();
    let body = match props {
        BlockProps::Navbar(p) => navbar_editor(state, id, p),
        BlockProps::Hero(p) => hero_editor(state, id, p),
        BlockProps::Features(p) => features_editor(state, id, p),
        BlockProps::Cta(p) => cta_editor(state, id, p),
        BlockProps::Footer(p) => footer_editor(state, id, p),
        BlockProps::Faq(p) => faq_editor(state, id, p),
        BlockProps::Checklist(p) => checklist_editor(state, id, p),
        BlockProps::Stats(p) => stats_editor(state, id, p),
        BlockProps::RichText(p) => rich_text_editor(state, id, p),
    };

    view! {
        <div class="flex flex-col gap-5">
            <header class="flex flex-col gap-0.5">
                <span class="text-sm font-semibold">{kind.label()}</span>
                <span class="text-xs text-muted-foreground">{kind.description()}</span>
            </header>
            {body}
        </div>
    }
        .into_any()
}

/* ------------------------------- essenciais -------------------------------- */

fn navbar_editor(state: EditorState, id: BlockId, p: NavbarProps) -> AnyView {
    let links = p.links.clone();
    view! {
        <Group title="Layout">
            <Choice
                label="Variante"
                options=NavbarVariant::ALL.map(|v| v.label()).to_vec()
                selected=index_of(&NavbarVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Navbar, move |p: &mut NavbarProps| p.variant = NavbarVariant::ALL[i])
                }
            />
            <Toggle
                label="Fixa no topo (na página publicada)"
                value=p.sticky
                on_toggle=move |v| edit_as!(state, id, Navbar, move |p: &mut NavbarProps| p.sticky = v)
            />
            <TextInput
                label="URL do logo"
                value=p.logo_url.clone().unwrap_or_default()
                placeholder="https://…"
                on_input=move |v| {
                    edit_as!(
                        state, id, Navbar, move |p: &mut NavbarProps| p
                            .logo_url = (!v.is_empty()).then_some(v)
                    )
                }
            />
            <TextInput
                label="Destino do CTA"
                value=p.cta.href.clone()
                on_input=move |v| edit_as!(state, id, Navbar, move |p: &mut NavbarProps| p.cta.href = v)
            />
        </Group>
        <Group title="Links">
            {links
                .into_iter()
                .enumerate()
                .map(|(i, link)| {
                    view! {
                        <div class="flex flex-col gap-1.5 rounded-md border border-border p-2">
                            <ItemActions
                                title=link.label.clone()
                                on_up=move || {
                                    edit_as!(state, id, Navbar, move |p: &mut NavbarProps| shift(&mut p.links, i, -1))
                                }
                                on_down=move || {
                                    edit_as!(state, id, Navbar, move |p: &mut NavbarProps| shift(&mut p.links, i, 1))
                                }
                                on_remove=move || {
                                    edit_as!(state, id, Navbar, move |p: &mut NavbarProps| { p.links.remove(i); })
                                }
                            />
                            <TextInput
                                label="Destino"
                                value=link.href.clone()
                                on_input=move |v| {
                                    edit_as!(state, id, Navbar, move |p: &mut NavbarProps| {
                                        if let Some(l) = p.links.get_mut(i) { l.href = v }
                                    })
                                }
                            />
                        </div>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Link"
                on_click=move || {
                    edit_as!(state, id, Navbar, |p: &mut NavbarProps| p.links.push(Link::new("Novo link", "#")))
                }
            />
        </Group>
    }
        .into_any()
}

fn hero_editor(state: EditorState, id: BlockId, p: HeroProps) -> AnyView {
    let has_secondary = p.secondary_cta.is_some();
    view! {
        <Group title="Layout">
            <Choice
                label="Variante"
                options=HeroVariant::ALL.map(|v| v.label()).to_vec()
                selected=index_of(&HeroVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Hero, move |p: &mut HeroProps| p.variant = HeroVariant::ALL[i])
                }
            />
            <Choice
                label="Alinhamento"
                options=Align::ALL.map(|a| a.label()).to_vec()
                selected=index_of(&Align::ALL, p.align)
                on_select=move |i| edit_as!(state, id, Hero, move |p: &mut HeroProps| p.align = Align::ALL[i])
            />
            <TextInput
                label="URL da imagem (variante Texto + imagem)"
                value=p.image_url.clone().unwrap_or_default()
                placeholder="https://…"
                on_input=move |v| {
                    edit_as!(
                        state, id, Hero, move |p: &mut HeroProps| p
                            .image_url = (!v.is_empty()).then_some(v)
                    )
                }
            />
        </Group>
        <Group title="Ações">
            <TextInput
                label="Destino do botão principal"
                value=p.primary_cta.href.clone()
                on_input=move |v| edit_as!(state, id, Hero, move |p: &mut HeroProps| p.primary_cta.href = v)
            />
            <Toggle
                label="Botão secundário"
                value=has_secondary
                on_toggle=move |v| {
                    edit_as!(
                        state, id, Hero, move |p: &mut HeroProps| p
                            .secondary_cta = v.then(|| Link::new("Saiba mais", "#"))
                    )
                }
            />
            {p
                .secondary_cta
                .map(|cta| {
                    view! {
                        <TextInput
                            label="Destino do botão secundário"
                            value=cta.href.clone()
                            on_input=move |v| {
                                edit_as!(state, id, Hero, move |p: &mut HeroProps| {
                                    if let Some(c) = p.secondary_cta.as_mut() { c.href = v }
                                })
                            }
                        />
                    }
                })}
        </Group>
    }
        .into_any()
}

fn features_editor(state: EditorState, id: BlockId, p: FeaturesProps) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title="Layout">
            <Choice
                label="Colunas"
                options=Columns::ALL.map(|c| c.label()).to_vec()
                selected=index_of(&Columns::ALL, p.columns)
                on_select=move |i| {
                    edit_as!(state, id, Features, move |p: &mut FeaturesProps| p.columns = Columns::ALL[i])
                }
            />
        </Group>
        <Group title="Itens">
            {items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    view! {
                        <div class="flex flex-col gap-2 rounded-md border border-border p-2">
                            <ItemActions
                                title=item.title.clone()
                                on_up=move || {
                                    edit_as!(state, id, Features, move |p: &mut FeaturesProps| shift(&mut p.items, i, -1))
                                }
                                on_down=move || {
                                    edit_as!(state, id, Features, move |p: &mut FeaturesProps| shift(&mut p.items, i, 1))
                                }
                                on_remove=move || {
                                    edit_as!(state, id, Features, move |p: &mut FeaturesProps| { p.items.remove(i); })
                                }
                            />
                            <IconPicker
                                current=item.icon
                                on_pick=move |icon| {
                                    edit_as!(state, id, Features, move |p: &mut FeaturesProps| {
                                        if let Some(it) = p.items.get_mut(i) { it.icon = icon }
                                    })
                                }
                            />
                        </div>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Item"
                on_click=move || {
                    edit_as!(state, id, Features, |p: &mut FeaturesProps| p.items.push(FeatureItem {
                        icon: IconName::Star,
                        title: "Novo benefício".into(),
                        description: "Descreva o benefício em uma frase.".into(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn cta_editor(state: EditorState, id: BlockId, p: CtaProps) -> AnyView {
    let has_secondary = p.secondary_cta.is_some();
    view! {
        <Group title="Layout">
            <Choice
                label="Variante"
                options=CtaVariant::ALL.map(|v| v.label()).to_vec()
                selected=index_of(&CtaVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Cta, move |p: &mut CtaProps| p.variant = CtaVariant::ALL[i])
                }
            />
        </Group>
        <Group title="Ações">
            <TextInput
                label="Destino do botão principal"
                value=p.primary_cta.href.clone()
                on_input=move |v| edit_as!(state, id, Cta, move |p: &mut CtaProps| p.primary_cta.href = v)
            />
            <Toggle
                label="Botão secundário"
                value=has_secondary
                on_toggle=move |v| {
                    edit_as!(
                        state, id, Cta, move |p: &mut CtaProps| p
                            .secondary_cta = v.then(|| Link::new("Falar com alguém", "#"))
                    )
                }
            />
        </Group>
    }
        .into_any()
}

fn footer_editor(state: EditorState, id: BlockId, p: FooterProps) -> AnyView {
    let columns = p.columns.clone();
    view! {
        <Group title="Layout">
            <Choice
                label="Variante"
                options=FooterVariant::ALL.map(|v| v.label()).to_vec()
                selected=index_of(&FooterVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Footer, move |p: &mut FooterProps| p.variant = FooterVariant::ALL[i])
                }
            />
        </Group>
        <Group title="Colunas de links">
            {columns
                .into_iter()
                .enumerate()
                .map(|(ci, col)| {
                    let links = col.links.clone();
                    view! {
                        <div class="flex flex-col gap-2 rounded-md border border-border p-2">
                            <ItemActions
                                title=col.title.clone()
                                on_up=move || {
                                    edit_as!(state, id, Footer, move |p: &mut FooterProps| shift(&mut p.columns, ci, -1))
                                }
                                on_down=move || {
                                    edit_as!(state, id, Footer, move |p: &mut FooterProps| shift(&mut p.columns, ci, 1))
                                }
                                on_remove=move || {
                                    edit_as!(state, id, Footer, move |p: &mut FooterProps| { p.columns.remove(ci); })
                                }
                            />
                            {links
                                .into_iter()
                                .enumerate()
                                .map(|(li, link)| {
                                    view! {
                                        <TextInput
                                            label=format!("Destino · {}", link.label)
                                            value=link.href.clone()
                                            on_input=move |v| {
                                                edit_as!(state, id, Footer, move |p: &mut FooterProps| {
                                                    if let Some(l) = p.columns.get_mut(ci)
                                                        .and_then(|c| c.links.get_mut(li)) { l.href = v }
                                                })
                                            }
                                        />
                                    }
                                })
                                .collect_view()}
                            <AddButton
                                label="+ Link"
                                on_click=move || {
                                    edit_as!(state, id, Footer, move |p: &mut FooterProps| {
                                        if let Some(c) = p.columns.get_mut(ci) {
                                            c.links.push(Link::new("Novo link", "#"))
                                        }
                                    })
                                }
                            />
                        </div>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Coluna"
                on_click=move || {
                    edit_as!(state, id, Footer, |p: &mut FooterProps| p.columns.push(FooterColumn {
                        title: "Nova coluna".into(),
                        links: vec![Link::new("Novo link", "#")],
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

/* -------------------------------- conteudo --------------------------------- */

fn faq_editor(state: EditorState, id: BlockId, p: FaqProps) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title="Layout">
            <Choice
                label="Variante"
                options=FaqVariant::ALL.map(|v| v.label()).to_vec()
                selected=index_of(&FaqVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Faq, move |p: &mut FaqProps| p.variant = FaqVariant::ALL[i])
                }
            />
        </Group>
        <Group title="Perguntas">
            {items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    view! {
                        <ItemActions
                            title=item.question.clone()
                            on_up=move || edit_as!(state, id, Faq, move |p: &mut FaqProps| shift(&mut p.items, i, -1))
                            on_down=move || edit_as!(state, id, Faq, move |p: &mut FaqProps| shift(&mut p.items, i, 1))
                            on_remove=move || {
                                edit_as!(state, id, Faq, move |p: &mut FaqProps| { p.items.remove(i); })
                            }
                        />
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Pergunta"
                on_click=move || {
                    edit_as!(state, id, Faq, |p: &mut FaqProps| p.items.push(FaqItem {
                        question: "Nova pergunta?".into(),
                        answer: "A resposta vai aqui.".into(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn checklist_editor(state: EditorState, id: BlockId, p: ChecklistProps) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title="Layout">
            <Choice
                label="Colunas"
                options=ChecklistColumns::ALL.map(|c| c.label()).to_vec()
                selected=index_of(&ChecklistColumns::ALL, p.columns)
                on_select=move |i| {
                    edit_as!(state, id, Checklist, move |p: &mut ChecklistProps| p
                        .columns = ChecklistColumns::ALL[i])
                }
            />
            <IconPicker
                current=p.icon
                on_pick=move |icon| edit_as!(state, id, Checklist, move |p: &mut ChecklistProps| p.icon = icon)
            />
        </Group>
        <Group title="Itens">
            {items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    view! {
                        <ItemActions
                            title=item.clone()
                            on_up=move || {
                                edit_as!(state, id, Checklist, move |p: &mut ChecklistProps| shift(&mut p.items, i, -1))
                            }
                            on_down=move || {
                                edit_as!(state, id, Checklist, move |p: &mut ChecklistProps| shift(&mut p.items, i, 1))
                            }
                            on_remove=move || {
                                edit_as!(state, id, Checklist, move |p: &mut ChecklistProps| { p.items.remove(i); })
                            }
                        />
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Item"
                on_click=move || {
                    edit_as!(state, id, Checklist, |p: &mut ChecklistProps| p.items.push("Novo item".into()))
                }
            />
        </Group>
    }
        .into_any()
}

fn stats_editor(state: EditorState, id: BlockId, p: StatsProps) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title="Layout">
            <Choice
                label="Colunas"
                options=Columns::ALL.map(|c| c.label()).to_vec()
                selected=index_of(&Columns::ALL, p.columns)
                on_select=move |i| {
                    edit_as!(state, id, Stats, move |p: &mut StatsProps| p.columns = Columns::ALL[i])
                }
            />
        </Group>
        <Group title="Números">
            {items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    view! {
                        <ItemActions
                            title=format!("{} · {}", item.value, item.label)
                            on_up=move || edit_as!(state, id, Stats, move |p: &mut StatsProps| shift(&mut p.items, i, -1))
                            on_down=move || edit_as!(state, id, Stats, move |p: &mut StatsProps| shift(&mut p.items, i, 1))
                            on_remove=move || {
                                edit_as!(state, id, Stats, move |p: &mut StatsProps| { p.items.remove(i); })
                            }
                        />
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Número"
                on_click=move || {
                    edit_as!(state, id, Stats, |p: &mut StatsProps| p.items.push(StatItem {
                        value: "100%".into(),
                        label: "descreva a métrica".into(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn rich_text_editor(state: EditorState, id: BlockId, p: RichTextProps) -> AnyView {
    let count = p.paragraphs.len();
    view! {
        <Group title="Layout">
            <Choice
                label="Alinhamento"
                options=Align::ALL.map(|a| a.label()).to_vec()
                selected=index_of(&Align::ALL, p.align)
                on_select=move |i| {
                    edit_as!(state, id, RichText, move |p: &mut RichTextProps| p.align = Align::ALL[i])
                }
            />
        </Group>
        <Group title="Parágrafos">
            {(0..count)
                .map(|i| {
                    view! {
                        <ItemActions
                            title=format!("Parágrafo {}", i + 1)
                            on_up=move || {
                                edit_as!(state, id, RichText, move |p: &mut RichTextProps| shift(&mut p.paragraphs, i, -1))
                            }
                            on_down=move || {
                                edit_as!(state, id, RichText, move |p: &mut RichTextProps| shift(&mut p.paragraphs, i, 1))
                            }
                            on_remove=move || {
                                edit_as!(state, id, RichText, move |p: &mut RichTextProps| { p.paragraphs.remove(i); })
                            }
                        />
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Parágrafo"
                on_click=move || {
                    edit_as!(state, id, RichText, |p: &mut RichTextProps| p
                        .paragraphs
                        .push("Novo parágrafo. Clique no canvas para editar.".into()))
                }
            />
        </Group>
    }
        .into_any()
}

/* ------------------------------- icone e tema ------------------------------ */

#[component]
fn IconPicker(current: IconName, on_pick: impl Fn(IconName) + Copy + Send + Sync + 'static) -> impl IntoView {
    view! {
        <Field label="Ícone">
            <div class="grid grid-cols-8 gap-1">
                {IconName::ALL
                    .into_iter()
                    .map(|icon| {
                        let active = icon == current;
                        view! {
                            <button
                                type="button"
                                title=icon.label()
                                class=format!(
                                    "grid aspect-square place-items-center rounded border transition-colors {}",
                                    if active {
                                        "border-primary bg-primary/10 text-primary"
                                    } else {
                                        "border-transparent text-muted-foreground hover:bg-accent"
                                    },
                                )
                                on:click=move |_| on_pick(icon)
                            >
                                <Icon name=icon class="size-4" />
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </Field>
    }
}

fn theme_editor(state: EditorState) -> AnyView {
    let theme = state.doc.with(|d| d.theme);

    view! {
        <Group title="Cor de marca">
            <Slider
                label="Matiz"
                value=theme.primary.h
                min=0.0
                max=360.0
                step=1.0
                suffix="°"
                on_input=move |v| state.edit(move |d| d.theme.primary.h = v)
            />
            <Slider
                label="Saturação"
                value=theme.primary.c
                min=0.0
                max=0.32
                step=0.005
                on_input=move |v| state.edit(move |d| d.theme.primary.c = v)
            />
            <Slider
                label="Luminosidade"
                value=theme.primary.l
                min=25.0
                max=85.0
                step=1.0
                suffix="%"
                on_input=move |v| state.edit(move |d| d.theme.primary.l = v)
            />
            <div
                class="h-8 rounded-md border border-border"
                style=format!("background: {}", theme.primary.to_css())
            ></div>
        </Group>

        <Group title="Neutros e forma">
            <Slider
                label="Matiz dos neutros"
                value=theme.neutral_hue
                min=0.0
                max=360.0
                step=1.0
                suffix="°"
                on_input=move |v| state.edit(move |d| d.theme.neutral_hue = v)
            />
            <Slider
                label="Arredondamento"
                value=theme.radius_rem
                min=0.0
                max=1.5
                step=0.025
                suffix="rem"
                on_input=move |v| state.edit(move |d| d.theme.radius_rem = v)
            />
            <Choice
                label="Fonte"
                options=FontChoice::ALL.map(|f| f.label()).to_vec()
                selected=index_of(&FontChoice::ALL, theme.font)
                on_select=move |i| state.edit(move |d| d.theme.font = FontChoice::ALL[i])
            />
            <Toggle
                label="Modo escuro"
                value=theme.dark
                on_toggle=move |v| state.edit(move |d| d.theme.dark = v)
            />
        </Group>

        <Group title="Predefinições">
            <div class="grid grid-cols-3 gap-2">
                {[
                    ("Violeta", Oklch::new(55.0, 0.18, 285.0), 270.0),
                    ("Esmeralda", Oklch::new(58.0, 0.15, 162.0), 160.0),
                    ("Âmbar", Oklch::new(70.0, 0.16, 70.0), 60.0),
                    ("Azul", Oklch::new(55.0, 0.17, 255.0), 250.0),
                    ("Rosa", Oklch::new(60.0, 0.20, 5.0), 340.0),
                    ("Grafite", Oklch::new(40.0, 0.02, 270.0), 270.0),
                ]
                    .into_iter()
                    .map(|(name, color, hue)| {
                        view! {
                            <button
                                type="button"
                                class="flex flex-col items-center gap-1 rounded-md border border-border p-2 transition-colors hover:bg-accent"
                                on:click=move |_| {
                                    state
                                        .edit(move |d| {
                                            d.theme.primary = color;
                                            d.theme.neutral_hue = hue;
                                        })
                                }
                            >
                                <span
                                    class="h-5 w-full rounded"
                                    style=format!("background: {}", color.to_css())
                                ></span>
                                <span class="text-[10px] text-muted-foreground">{name}</span>
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </Group>
    }
        .into_any()
}
