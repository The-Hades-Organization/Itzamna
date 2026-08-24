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
use crate::state::{EditorState, Panel, use_editor};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Block,
    Theme,
}

#[component]
pub fn Inspector() -> impl IntoView {
    let state = use_editor();
    let tab = RwSignal::new(Tab::Block);

    let open = move || state.panel.get() == Some(Panel::Inspector);

    view! {
        <aside class=move || {
            format!(
                "fixed inset-y-0 right-0 z-40 flex w-80 max-w-[85vw] flex-col border-l \
                 border-border bg-card transition-transform duration-200 lg:static lg:z-auto \
                 lg:max-w-none lg:shrink-0 lg:translate-x-0 {}",
                if open() { "translate-x-0" } else { "translate-x-full" },
            )
        }>
            <div class="flex shrink-0 gap-1 border-b border-border p-2">
                {[(Tab::Block, "Bloco"), (Tab::Theme, "Tema")]
                    .into_iter()
                    .map(|(t, label)| {
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    format!(
                                        "min-h-9 flex-1 rounded-md px-3 py-1.5 text-xs font-medium transition-colors lg:min-h-0 {}",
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
                <button
                    type="button"
                    class="grid size-9 shrink-0 place-items-center rounded-md text-muted-foreground transition-colors hover:bg-accent lg:hidden"
                    aria-label="Fechar"
                    on:click=move |_| state.close_panel()
                >
                    "✕"
                </button>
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
            "Toque num bloco da página para editar as propriedades dele. Os textos você edita direto na página."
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
        BlockProps::Comparison(p) => comparison_editor(state, id, p),
        BlockProps::FeatureTabs(p) => feature_tabs_editor(state, id, p),
        BlockProps::Steps(p) => steps_editor(state, id, p),
        BlockProps::SplitContent(p) => split_content_editor(state, id, p),
        BlockProps::Quote(p) => quote_editor(state, id, p),
        BlockProps::Pricing(p) => pricing_editor(state, id, p),
        BlockProps::Newsletter(p) => newsletter_editor(state, id, p),
        BlockProps::ContactForm(p) => contact_form_editor(state, id, p),
        BlockProps::Testimonials(p) => testimonials_editor(state, id, p),
        BlockProps::LogoCloud(p) => logo_cloud_editor(state, id, p),
        BlockProps::Team(p) => team_editor(state, id, p),
        BlockProps::Gallery(p) => gallery_editor(state, id, p),
        BlockProps::Video(p) => video_editor(state, id, p),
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
                options=NavbarVariant::ALL.map(|v| v.label().to_string()).to_vec()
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
                options=HeroVariant::ALL.map(|v| v.label().to_string()).to_vec()
                selected=index_of(&HeroVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Hero, move |p: &mut HeroProps| p.variant = HeroVariant::ALL[i])
                }
            />
            <Choice
                label="Alinhamento"
                options=Align::ALL.map(|a| a.label().to_string()).to_vec()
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
                options=Columns::ALL.map(|c| c.label().to_string()).to_vec()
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
                options=CtaVariant::ALL.map(|v| v.label().to_string()).to_vec()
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
                options=FooterVariant::ALL.map(|v| v.label().to_string()).to_vec()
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
                options=FaqVariant::ALL.map(|v| v.label().to_string()).to_vec()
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
                options=ChecklistColumns::ALL.map(|c| c.label().to_string()).to_vec()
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
                options=Columns::ALL.map(|c| c.label().to_string()).to_vec()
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
                options=Align::ALL.map(|a| a.label().to_string()).to_vec()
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
                options=FontChoice::ALL.map(|f| f.label().to_string()).to_vec()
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

/* --------------------------------- conteudo -------------------------------- */

fn comparison_editor(state: EditorState, id: BlockId, p: ComparisonProps) -> AnyView {
    let columns = p.columns.clone();
    let rows = p.rows.clone();
    let n = columns.len();
    // O destaque e' escolhido pelo nome da coluna, e nao por um indice cru:
    // "Com a gente" diz o que vai ganhar a faixa colorida, "0" nao diz nada.
    let mut highlight_options = columns.clone();
    highlight_options.push("Nenhuma".into());
    let highlight_selected = if p.highlight < n { p.highlight } else { n };

    view! {
        <Group title="Colunas">
            <Choice
                label="Coluna em destaque"
                options=highlight_options
                selected=highlight_selected
                on_select=move |i| {
                    edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| p.highlight = i)
                }
            />
        </Group>
        <StringList
            title="Cabeçalhos"
            add_label="+ Coluna"
            items=columns
            on_move=move |i, d| {
                edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| shift(&mut p.columns, i, d))
            }
            on_remove=move |i| {
                edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| {
                    p.columns.remove(i);
                    // As celulas acompanham: uma linha com mais celulas do que
                    // colunas deixaria dados invisiveis presos no documento.
                    for row in &mut p.rows {
                        if i < row.cells.len() {
                            row.cells.remove(i);
                        }
                    }
                })
            }
            on_add=move || {
                edit_as!(state, id, Comparison, |p: &mut ComparisonProps| {
                    p.columns.push("Nova coluna".into());
                    for row in &mut p.rows {
                        row.cells.push(ComparisonCell { mark: CellMark::No, text: String::new() });
                    }
                })
            }
        />
        <Group title="Linhas">
            {rows
                .into_iter()
                .enumerate()
                .map(|(r, row)| {
                    view! {
                        <ItemBox
                            title=row.label.clone()
                            index=r
                            on_move=move |i, d| {
                                edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| shift(&mut p.rows, i, d))
                            }
                            on_remove=move |i| {
                                edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| { p.rows.remove(i); })
                            }
                        >
                            {(0..n)
                                .map(|c| {
                                    let current = row
                                        .cells
                                        .get(c)
                                        .map(|cell| index_of(&CellMark::ALL, cell.mark))
                                        .unwrap_or(1);
                                    view! {
                                        <Choice
                                            label=format!("Coluna {}", c + 1)
                                            options=CellMark::ALL.map(|m| m.label().to_string()).to_vec()
                                            selected=current
                                            on_select=move |i| {
                                                edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| {
                                                    if let Some(row) = p.rows.get_mut(r) {
                                                        while row.cells.len() <= c {
                                                            row.cells
                                                                .push(ComparisonCell {
                                                                    mark: CellMark::No,
                                                                    text: String::new(),
                                                                });
                                                        }
                                                        row.cells[c].mark = CellMark::ALL[i];
                                                    }
                                                })
                                            }
                                        />
                                    }
                                })
                                .collect_view()}
                        </ItemBox>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Linha"
                on_click=move || {
                    edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| {
                        let cells = (0..p.columns.len())
                            .map(|_| ComparisonCell { mark: CellMark::Yes, text: String::new() })
                            .collect();
                        p.rows.push(ComparisonRow { label: "Novo item".into(), cells });
                    })
                }
            />
        </Group>
    }
        .into_any()
}

fn feature_tabs_editor(state: EditorState, id: BlockId, p: FeatureTabsProps) -> AnyView {
    let tabs = p.tabs.clone();
    let full = tabs.len() >= MAX_TABS;

    view! {
        <Group title="Abas">
            {tabs
                .into_iter()
                .enumerate()
                .map(|(t, tab)| {
                    let bullets = tab.bullets.clone();
                    view! {
                        <ItemBox
                            title=tab.label.clone()
                            index=t
                            on_move=move |i, d| {
                                edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| shift(&mut p.tabs, i, d))
                            }
                            on_remove=move |i| {
                                edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| { p.tabs.remove(i); })
                            }
                        >
                            // O rotulo da aba se edita aqui, e nao no canvas:
                            // clicar nele troca de aba, e o mesmo clique nao
                            // poderia tambem posicionar o cursor para digitar.
                            <TextInput
                                label="Rótulo da aba"
                                value=tab.label.clone()
                                on_input=move |v| {
                                    edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| {
                                        if let Some(t) = p.tabs.get_mut(t) { t.label = v }
                                    })
                                }
                            />
                            <TextInput
                                label="URL da imagem"
                                value=tab.image_url.clone().unwrap_or_default()
                                placeholder="https://…"
                                on_input=move |v| {
                                    edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| {
                                        if let Some(t) = p.tabs.get_mut(t) {
                                            t.image_url = (!v.is_empty()).then_some(v);
                                        }
                                    })
                                }
                            />
                            <StringList
                                title="Itens"
                                add_label="+ Item"
                                items=bullets
                                on_move=move |i, d| {
                                    edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| {
                                        if let Some(t) = p.tabs.get_mut(t) { shift(&mut t.bullets, i, d) }
                                    })
                                }
                                on_remove=move |i| {
                                    edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| {
                                        if let Some(t) = p.tabs.get_mut(t) { t.bullets.remove(i); }
                                    })
                                }
                                on_add=move || {
                                    edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| {
                                        if let Some(t) = p.tabs.get_mut(t) { t.bullets.push("Novo item".into()) }
                                    })
                                }
                            />
                        </ItemBox>
                    }
                })
                .collect_view()}
            {if full {
                view! {
                    <p class="text-xs text-muted-foreground">
                        {format!("Máximo de {MAX_TABS} abas.")}
                    </p>
                }
                    .into_any()
            } else {
                view! {
                    <AddButton
                        label="+ Aba"
                        on_click=move || {
                            edit_as!(state, id, FeatureTabs, |p: &mut FeatureTabsProps| p.tabs.push(FeatureTab {
                                label: "Nova aba".into(),
                                title: "Título da aba".into(),
                                description: "Descreva o recurso em uma frase ou duas.".into(),
                                bullets: vec!["Primeiro item".into()],
                                image_url: None,
                            }))
                        }
                    />
                }
                    .into_any()
            }}
        </Group>
    }
        .into_any()
}

fn steps_editor(state: EditorState, id: BlockId, p: StepsProps) -> AnyView {
    let titles: Vec<String> = p.items.iter().map(|i| i.title.clone()).collect();
    view! {
        <Group title="Layout">
            <Choice
                label="Orientação"
                options=StepsOrientation::ALL.map(|o| o.label().to_string()).to_vec()
                selected=index_of(&StepsOrientation::ALL, p.orientation)
                on_select=move |i| {
                    edit_as!(state, id, Steps, move |p: &mut StepsProps| p.orientation = StepsOrientation::ALL[i])
                }
            />
        </Group>
        <StringList
            title="Etapas"
            add_label="+ Etapa"
            items=titles
            on_move=move |i, d| {
                edit_as!(state, id, Steps, move |p: &mut StepsProps| shift(&mut p.items, i, d))
            }
            on_remove=move |i| {
                edit_as!(state, id, Steps, move |p: &mut StepsProps| { p.items.remove(i); })
            }
            on_add=move || {
                edit_as!(state, id, Steps, |p: &mut StepsProps| p.items.push(StepItem {
                    title: "Nova etapa".into(),
                    description: "O que acontece nesta etapa.".into(),
                }))
            }
        />
    }
        .into_any()
}

fn split_content_editor(state: EditorState, id: BlockId, p: SplitContentProps) -> AnyView {
    let paragraphs: Vec<String> = (1..=p.paragraphs.len()).map(|i| format!("Parágrafo {i}")).collect();
    let bullets = p.bullets.clone();
    let has_cta = p.cta.is_some();

    view! {
        <Group title="Imagem">
            <Choice
                label="Lado"
                options=ImageSide::ALL.map(|s| s.label().to_string()).to_vec()
                selected=index_of(&ImageSide::ALL, p.image_side)
                on_select=move |i| {
                    edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| p.image_side = ImageSide::ALL[i])
                }
            />
            <Choice
                label="Proporção"
                options=Ratio::ALL.map(|r| r.label().to_string()).to_vec()
                selected=index_of(&Ratio::ALL, p.ratio)
                on_select=move |i| {
                    edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| p.ratio = Ratio::ALL[i])
                }
            />
            <TextInput
                label="URL da imagem"
                value=p.image_url.clone().unwrap_or_default()
                placeholder="https://…"
                on_input=move |v| {
                    edit_as!(
                        state, id, SplitContent, move |p: &mut SplitContentProps| p
                            .image_url = (!v.is_empty()).then_some(v)
                    )
                }
            />
            <TextInput
                label="Texto alternativo"
                value=p.image_alt.clone()
                on_input=move |v| {
                    edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| p.image_alt = v)
                }
            />
        </Group>
        <Group title="Ação">
            <Toggle
                label="Botão"
                value=has_cta
                on_toggle=move |v| {
                    edit_as!(
                        state, id, SplitContent, move |p: &mut SplitContentProps| p
                            .cta = v.then(|| Link::new("Começar agora", "#"))
                    )
                }
            />
            {p
                .cta
                .map(|cta| {
                    view! {
                        <TextInput
                            label="Destino"
                            value=cta.href.clone()
                            on_input=move |v| {
                                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| {
                                    if let Some(c) = p.cta.as_mut() { c.href = v }
                                })
                            }
                        />
                    }
                })}
        </Group>
        <StringList
            title="Parágrafos"
            add_label="+ Parágrafo"
            items=paragraphs
            on_move=move |i, d| {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| shift(&mut p.paragraphs, i, d))
            }
            on_remove=move |i| {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| { p.paragraphs.remove(i); })
            }
            on_add=move || {
                edit_as!(state, id, SplitContent, |p: &mut SplitContentProps| p
                    .paragraphs
                    .push("Novo parágrafo. Clique no canvas para editar.".into()))
            }
        />
        <StringList
            title="Itens"
            add_label="+ Item"
            items=bullets
            on_move=move |i, d| {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| shift(&mut p.bullets, i, d))
            }
            on_remove=move |i| {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| { p.bullets.remove(i); })
            }
            on_add=move || {
                edit_as!(state, id, SplitContent, |p: &mut SplitContentProps| p.bullets.push("Novo item".into()))
            }
        />
    }
        .into_any()
}

fn quote_editor(state: EditorState, id: BlockId, p: QuoteProps) -> AnyView {
    view! {
        <Group title="Autor">
            <TextInput
                label="URL da foto"
                value=p.avatar_url.clone().unwrap_or_default()
                placeholder="https://…"
                on_input=move |v| {
                    edit_as!(
                        state, id, Quote, move |p: &mut QuoteProps| p
                            .avatar_url = (!v.is_empty()).then_some(v)
                    )
                }
            />
        </Group>
    }
        .into_any()
}

/* -------------------------------- conversao -------------------------------- */

fn pricing_editor(state: EditorState, id: BlockId, p: PricingProps) -> AnyView {
    let plans = p.plans.clone();
    view! {
        <Group title="Planos">
            {plans
                .into_iter()
                .enumerate()
                .map(|(pi, plan)| {
                    let features = plan.features.clone();
                    view! {
                        <ItemBox
                            title=plan.name.clone()
                            index=pi
                            on_move=move |i, d| {
                                edit_as!(state, id, Pricing, move |p: &mut PricingProps| shift(&mut p.plans, i, d))
                            }
                            on_remove=move |i| {
                                edit_as!(state, id, Pricing, move |p: &mut PricingProps| { p.plans.remove(i); })
                            }
                        >
                            <Toggle
                                label="Em destaque"
                                value=plan.highlight
                                on_toggle=move |v| {
                                    edit_as!(state, id, Pricing, move |p: &mut PricingProps| {
                                        // So' um plano fica em destaque: dois
                                        // anulariam o proprio sentido do destaque.
                                        for (j, plan) in p.plans.iter_mut().enumerate() {
                                            plan.highlight = v && j == pi;
                                        }
                                    })
                                }
                            />
                            <TextInput
                                label="Destino do botão"
                                value=plan.cta.href.clone()
                                on_input=move |v| {
                                    edit_as!(state, id, Pricing, move |p: &mut PricingProps| {
                                        if let Some(plan) = p.plans.get_mut(pi) { plan.cta.href = v }
                                    })
                                }
                            />
                            <StringList
                                title="Itens inclusos"
                                add_label="+ Item"
                                items=features
                                on_move=move |i, d| {
                                    edit_as!(state, id, Pricing, move |p: &mut PricingProps| {
                                        if let Some(plan) = p.plans.get_mut(pi) { shift(&mut plan.features, i, d) }
                                    })
                                }
                                on_remove=move |i| {
                                    edit_as!(state, id, Pricing, move |p: &mut PricingProps| {
                                        if let Some(plan) = p.plans.get_mut(pi) { plan.features.remove(i); }
                                    })
                                }
                                on_add=move || {
                                    edit_as!(state, id, Pricing, move |p: &mut PricingProps| {
                                        if let Some(plan) = p.plans.get_mut(pi) { plan.features.push("Novo item".into()) }
                                    })
                                }
                            />
                        </ItemBox>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Plano"
                on_click=move || {
                    edit_as!(state, id, Pricing, |p: &mut PricingProps| p.plans.push(PricingPlan {
                        name: "Novo plano".into(),
                        price: "R$ 0".into(),
                        period: "/mês".into(),
                        description: "Para quem precisa de…".into(),
                        features: vec!["Primeiro item".into()],
                        cta: Link::new("Assinar", "#"),
                        highlight: false,
                        badge: String::new(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn newsletter_editor(state: EditorState, id: BlockId, p: NewsletterProps) -> AnyView {
    view! {
        <Group title="Layout">
            <Choice
                label="Variante"
                options=NewsletterVariant::ALL.map(|v| v.label().to_string()).to_vec()
                selected=index_of(&NewsletterVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Newsletter, move |p: &mut NewsletterProps| p.variant = NewsletterVariant::ALL[i])
                }
            />
            <p class="text-xs text-muted-foreground">
                "O campo é visual: a página exportada não envia o e-mail para lugar nenhum."
            </p>
        </Group>
    }
        .into_any()
}

fn contact_form_editor(state: EditorState, id: BlockId, p: ContactFormProps) -> AnyView {
    let fields = p.fields.clone();
    view! {
        <Group title="Campos">
            {fields
                .into_iter()
                .enumerate()
                .map(|(f, field)| {
                    view! {
                        <ItemBox
                            title=field.label.clone()
                            index=f
                            on_move=move |i, d| {
                                edit_as!(state, id, ContactForm, move |p: &mut ContactFormProps| shift(&mut p.fields, i, d))
                            }
                            on_remove=move |i| {
                                edit_as!(state, id, ContactForm, move |p: &mut ContactFormProps| { p.fields.remove(i); })
                            }
                        >
                            <Choice
                                label="Tipo"
                                options=FieldKind::ALL.map(|k| k.label().to_string()).to_vec()
                                selected=index_of(&FieldKind::ALL, field.kind)
                                on_select=move |i| {
                                    edit_as!(state, id, ContactForm, move |p: &mut ContactFormProps| {
                                        if let Some(fd) = p.fields.get_mut(f) { fd.kind = FieldKind::ALL[i] }
                                    })
                                }
                            />
                            <Toggle
                                label="Obrigatório"
                                value=field.required
                                on_toggle=move |v| {
                                    edit_as!(state, id, ContactForm, move |p: &mut ContactFormProps| {
                                        if let Some(fd) = p.fields.get_mut(f) { fd.required = v }
                                    })
                                }
                            />
                        </ItemBox>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Campo"
                on_click=move || {
                    edit_as!(state, id, ContactForm, |p: &mut ContactFormProps| p.fields.push(FormField {
                        label: "Novo campo".into(),
                        placeholder: String::new(),
                        kind: FieldKind::Text,
                        required: false,
                    }))
                }
            />
            <p class="text-xs text-muted-foreground">
                "Os campos são visuais: a página exportada não envia o formulário."
            </p>
        </Group>
    }
        .into_any()
}

/* ------------------------------- prova social ------------------------------ */

fn testimonials_editor(state: EditorState, id: BlockId, p: TestimonialsProps) -> AnyView {
    let items = p.items.clone();
    let grid = matches!(p.variant, TestimonialsVariant::Grid);

    view! {
        <Group title="Layout">
            <Choice
                label="Variante"
                options=TestimonialsVariant::ALL.map(|v| v.label().to_string()).to_vec()
                selected=index_of(&TestimonialsVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| p.variant = TestimonialsVariant::ALL[i])
                }
            />
            {grid
                .then(|| {
                    view! {
                        <Choice
                            label="Colunas"
                            options=Columns::ALL.map(|c| c.label().to_string()).to_vec()
                            selected=index_of(&Columns::ALL, p.columns)
                            on_select=move |i| {
                                edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| p.columns = Columns::ALL[i])
                            }
                        />
                    }
                })}
        </Group>
        <Group title="Depoimentos">
            {items
                .into_iter()
                .enumerate()
                .map(|(t, item)| {
                    view! {
                        <ItemBox
                            title=item.name.clone()
                            index=t
                            on_move=move |i, d| {
                                edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| shift(&mut p.items, i, d))
                            }
                            on_remove=move |i| {
                                edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| { p.items.remove(i); })
                            }
                        >
                            <Choice
                                label="Estrelas"
                                options=(0..=5).map(|n| n.to_string()).collect()
                                selected=item.rating.min(5) as usize
                                on_select=move |i| {
                                    edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| {
                                        if let Some(it) = p.items.get_mut(t) { it.rating = i as u8 }
                                    })
                                }
                            />
                            <TextInput
                                label="URL da foto"
                                value=item.avatar_url.clone().unwrap_or_default()
                                placeholder="https://…"
                                on_input=move |v| {
                                    edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| {
                                        if let Some(it) = p.items.get_mut(t) {
                                            it.avatar_url = (!v.is_empty()).then_some(v);
                                        }
                                    })
                                }
                            />
                        </ItemBox>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Depoimento"
                on_click=move || {
                    edit_as!(state, id, Testimonials, |p: &mut TestimonialsProps| p.items.push(Testimonial {
                        quote: "Escreva aqui o que a pessoa disse.".into(),
                        name: "Nome".into(),
                        role: "Cargo, cidade".into(),
                        avatar_url: None,
                        rating: 5,
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn logo_cloud_editor(state: EditorState, id: BlockId, p: LogoCloudProps) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title="Layout">
            <Toggle
                label="Dessaturar os logos"
                value=p.grayscale
                on_toggle=move |v| {
                    edit_as!(state, id, LogoCloud, move |p: &mut LogoCloudProps| p.grayscale = v)
                }
            />
        </Group>
        <Group title="Logos">
            {items
                .into_iter()
                .enumerate()
                .map(|(l, item)| {
                    view! {
                        <ItemBox
                            title=item.alt.clone()
                            index=l
                            on_move=move |i, d| {
                                edit_as!(state, id, LogoCloud, move |p: &mut LogoCloudProps| shift(&mut p.items, i, d))
                            }
                            on_remove=move |i| {
                                edit_as!(state, id, LogoCloud, move |p: &mut LogoCloudProps| { p.items.remove(i); })
                            }
                        >
                            <TextInput
                                label="URL do logo"
                                value=item.image_url.clone()
                                placeholder="https://…"
                                on_input=move |v| {
                                    edit_as!(state, id, LogoCloud, move |p: &mut LogoCloudProps| {
                                        if let Some(it) = p.items.get_mut(l) { it.image_url = v }
                                    })
                                }
                            />
                        </ItemBox>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Logo"
                on_click=move || {
                    edit_as!(state, id, LogoCloud, |p: &mut LogoCloudProps| p.items.push(LogoItem {
                        alt: "Cliente".into(),
                        image_url: String::new(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn team_editor(state: EditorState, id: BlockId, p: TeamProps) -> AnyView {
    let members = p.members.clone();
    view! {
        <Group title="Layout">
            <Choice
                label="Colunas"
                options=Columns::ALL.map(|c| c.label().to_string()).to_vec()
                selected=index_of(&Columns::ALL, p.columns)
                on_select=move |i| {
                    edit_as!(state, id, Team, move |p: &mut TeamProps| p.columns = Columns::ALL[i])
                }
            />
        </Group>
        <Group title="Pessoas">
            {members
                .into_iter()
                .enumerate()
                .map(|(m, member)| {
                    let socials = member.socials.clone();
                    view! {
                        <ItemBox
                            title=member.name.clone()
                            index=m
                            on_move=move |i, d| {
                                edit_as!(state, id, Team, move |p: &mut TeamProps| shift(&mut p.members, i, d))
                            }
                            on_remove=move |i| {
                                edit_as!(state, id, Team, move |p: &mut TeamProps| { p.members.remove(i); })
                            }
                        >
                            <TextInput
                                label="URL da foto"
                                value=member.photo_url.clone().unwrap_or_default()
                                placeholder="https://…"
                                on_input=move |v| {
                                    edit_as!(state, id, Team, move |p: &mut TeamProps| {
                                        if let Some(mm) = p.members.get_mut(m) {
                                            mm.photo_url = (!v.is_empty()).then_some(v);
                                        }
                                    })
                                }
                            />
                            {socials
                                .into_iter()
                                .enumerate()
                                .map(|(s, social)| {
                                    view! {
                                        <div class="flex flex-col gap-1.5 rounded border border-border p-1.5">
                                            <Choice
                                                label="Rede"
                                                options=SocialNetwork::ALL.map(|n| n.label().to_string()).to_vec()
                                                selected=index_of(&SocialNetwork::ALL, social.network)
                                                on_select=move |i| {
                                                    edit_as!(state, id, Team, move |p: &mut TeamProps| {
                                                        if let Some(l) = p.members.get_mut(m).and_then(|mm| mm.socials.get_mut(s)) {
                                                            l.network = SocialNetwork::ALL[i];
                                                        }
                                                    })
                                                }
                                            />
                                            <TextInput
                                                label="Endereço"
                                                value=social.href.clone()
                                                placeholder="https://…"
                                                on_input=move |v| {
                                                    edit_as!(state, id, Team, move |p: &mut TeamProps| {
                                                        if let Some(l) = p.members.get_mut(m).and_then(|mm| mm.socials.get_mut(s)) {
                                                            l.href = v;
                                                        }
                                                    })
                                                }
                                            />
                                            <button
                                                type="button"
                                                class="self-end text-xs text-muted-foreground hover:text-destructive"
                                                on:click=move |_| {
                                                    edit_as!(state, id, Team, move |p: &mut TeamProps| {
                                                        if let Some(mm) = p.members.get_mut(m) { mm.socials.remove(s); }
                                                    })
                                                }
                                            >
                                                "Remover rede"
                                            </button>
                                        </div>
                                    }
                                })
                                .collect_view()}
                            <AddButton
                                label="+ Rede social"
                                on_click=move || {
                                    edit_as!(state, id, Team, move |p: &mut TeamProps| {
                                        if let Some(mm) = p.members.get_mut(m) {
                                            mm.socials.push(SocialLink {
                                                network: SocialNetwork::Linkedin,
                                                href: "#".into(),
                                            });
                                        }
                                    })
                                }
                            />
                        </ItemBox>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Pessoa"
                on_click=move || {
                    edit_as!(state, id, Team, |p: &mut TeamProps| p.members.push(TeamMember {
                        name: "Nome".into(),
                        role: "Cargo".into(),
                        bio: String::new(),
                        photo_url: None,
                        socials: Vec::new(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

/* ---------------------------------- midia ---------------------------------- */

fn gallery_editor(state: EditorState, id: BlockId, p: GalleryProps) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title="Layout">
            <Choice
                label="Colunas"
                options=Columns::ALL.map(|c| c.label().to_string()).to_vec()
                selected=index_of(&Columns::ALL, p.columns)
                on_select=move |i| {
                    edit_as!(state, id, Gallery, move |p: &mut GalleryProps| p.columns = Columns::ALL[i])
                }
            />
            <Choice
                label="Proporção"
                options=Ratio::ALL.map(|r| r.label().to_string()).to_vec()
                selected=index_of(&Ratio::ALL, p.ratio)
                on_select=move |i| {
                    edit_as!(state, id, Gallery, move |p: &mut GalleryProps| p.ratio = Ratio::ALL[i])
                }
            />
        </Group>
        <Group title="Imagens">
            {items
                .into_iter()
                .enumerate()
                .map(|(g, item)| {
                    view! {
                        <ItemBox
                            title=item.alt.clone()
                            index=g
                            on_move=move |i, d| {
                                edit_as!(state, id, Gallery, move |p: &mut GalleryProps| shift(&mut p.items, i, d))
                            }
                            on_remove=move |i| {
                                edit_as!(state, id, Gallery, move |p: &mut GalleryProps| { p.items.remove(i); })
                            }
                        >
                            <TextInput
                                label="URL da imagem"
                                value=item.image_url.clone()
                                placeholder="https://…"
                                on_input=move |v| {
                                    edit_as!(state, id, Gallery, move |p: &mut GalleryProps| {
                                        if let Some(it) = p.items.get_mut(g) { it.image_url = v }
                                    })
                                }
                            />
                        </ItemBox>
                    }
                })
                .collect_view()}
            <AddButton
                label="+ Imagem"
                on_click=move || {
                    edit_as!(state, id, Gallery, |p: &mut GalleryProps| p.items.push(GalleryItem {
                        image_url: String::new(),
                        alt: "Imagem".into(),
                        caption: String::new(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn video_editor(state: EditorState, id: BlockId, p: VideoProps) -> AnyView {
    view! {
        <Group title="Vídeo">
            <TextInput
                label="URL de incorporação"
                value=p.embed_url.clone()
                placeholder="https://www.youtube.com/embed/…"
                on_input=move |v| {
                    edit_as!(state, id, Video, move |p: &mut VideoProps| p.embed_url = v)
                }
            />
            <p class="text-xs text-muted-foreground">
                "Use o endereço de incorporação (com /embed/), não o da barra do navegador. Vazio, o bloco mostra a capa com o botão de play."
            </p>
            <TextInput
                label="URL da capa"
                value=p.thumbnail_url.clone().unwrap_or_default()
                placeholder="https://…"
                on_input=move |v| {
                    edit_as!(
                        state, id, Video, move |p: &mut VideoProps| p
                            .thumbnail_url = (!v.is_empty()).then_some(v)
                    )
                }
            />
            <Choice
                label="Proporção"
                options=Ratio::ALL.map(|r| r.label().to_string()).to_vec()
                selected=index_of(&Ratio::ALL, p.ratio)
                on_select=move |i| {
                    edit_as!(state, id, Video, move |p: &mut VideoProps| p.ratio = Ratio::ALL[i])
                }
            />
        </Group>
    }
        .into_any()
}
