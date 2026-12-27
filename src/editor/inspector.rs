//! Properties panel of the selected block, and theme editor.
//!
//! Inline editing on the canvas already covers all the *text*. What is left for
//! this panel is what has no textual representation: variants, column counts,
//! icons, link targets, images and the composition of lists.
//!
//! The editors take the catalog (`m`) as an argument instead of reading it from
//! context: they all run inside the panel's reactive closure, which already
//! rebuilds them when the language changes.

use leptos::prelude::*;
use pb_blocks::icon::Icon;
use pb_i18n::{Locale, Messages};
use pb_model::blocks::*;
use pb_model::{BlockId, BlockProps, FontChoice, Oklch};

use crate::editor::fields::*;
use crate::editor::focus::{FocusKeeper, leave_panel};
use crate::editor::images::ImageInput;
use crate::i18n::use_i18n;
use crate::state::{EditorState, Panel, use_editor};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Block,
    Theme,
}

#[component]
pub fn Inspector() -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    let tab = RwSignal::new(Tab::Block);
    let fields = NodeRef::new();
    let focus = FocusKeeper::new(fields);

    let open = move || state.panel.get() == Some(Panel::Inspector);

    view! {
        <aside data-pb="inspector" aria-label=i18n.text(|m| m.settings) class=move || {
            format!(
                "fixed inset-y-0 right-0 z-40 flex w-80 max-w-[85vw] flex-col border-l \
                 border-border bg-card transition-transform duration-200 lg:static lg:z-auto \
                 lg:max-w-none lg:shrink-0 lg:translate-x-0 {}",
                if open() { "translate-x-0" } else { "invisible translate-x-full lg:visible" },
            )
        }>
            <div class="flex shrink-0 gap-1 border-b border-border p-2">
                {[(Tab::Block, i18n.text(|m| m.block_tab)), (Tab::Theme, i18n.text(|m| m.theme_tab))]
                    .into_iter()
                    .map(|(t, label)| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (tab.get() == t).to_string()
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
                    aria-label=i18n.text(|m| m.close)
                    on:click=move |_| leave_panel(state)
                >
                    "✕"
                </button>
            </div>

            <div
                node_ref=fields
                class="flex flex-col gap-4 overflow-y-auto p-4"
                on:keydown=move |ev| focus.on_key(&ev)
            >
                {move || {
                    focus.restore();
                    match tab.get() {
                    Tab::Theme => theme_editor(i18n.t(), state),
                    Tab::Block => {
                        match state.selected.get() {
                            None => empty_hint(i18n.t()),
                            Some(id) => {
                                match state.doc.with(|d| d.get(id).map(|b| b.props.clone())) {
                                    None => empty_hint(i18n.t()),
                                    Some(props) => block_editor(i18n.t(), state, id, props),
                                }
                            }
                        }
                    }
                }}}
            </div>
        </aside>
    }
}

fn empty_hint(m: &'static Messages) -> AnyView {
    view! {
        <p class="text-sm text-muted-foreground">
            {m.nothing_selected}
        </p>
    }
    .into_any()
}

/* ------------------------------ helpers -------------------------------- */

fn edit_block(state: EditorState, id: BlockId, f: impl FnOnce(&mut BlockProps) + 'static) {
    state.edit(move |doc| {
        if let Some(block) = doc.get_mut(id) {
            f(&mut block.props);
        }
    });
}

/// Edits the typed props of a block, silently ignoring the case where the block
/// changed type between the panel's render and the click.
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

/// The options of a [`Choice`], named by one function of the catalog.
fn names<T, const N: usize>(all: [T; N], name: fn(T) -> &'static str) -> Vec<String> {
    all.into_iter().map(|v| name(v).to_string()).collect()
}

/// Moves a list item one position, staying within bounds.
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

fn block_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    props: BlockProps,
) -> AnyView {
    let kind = props.kind();
    let body = match props {
        BlockProps::Navbar(p) => navbar_editor(m, state, id, p),
        BlockProps::Hero(p) => hero_editor(m, state, id, p),
        BlockProps::Features(p) => features_editor(m, state, id, p),
        BlockProps::Cta(p) => cta_editor(m, state, id, p),
        BlockProps::Footer(p) => footer_editor(m, state, id, p),
        BlockProps::Faq(p) => faq_editor(m, state, id, p),
        BlockProps::Checklist(p) => checklist_editor(m, state, id, p),
        BlockProps::Stats(p) => stats_editor(m, state, id, p),
        BlockProps::RichText(p) => rich_text_editor(m, state, id, p),
        BlockProps::Comparison(p) => comparison_editor(m, state, id, p),
        BlockProps::FeatureTabs(p) => feature_tabs_editor(m, state, id, p),
        BlockProps::Steps(p) => steps_editor(m, state, id, p),
        BlockProps::SplitContent(p) => split_content_editor(m, state, id, p),
        BlockProps::Quote(p) => quote_editor(m, state, id, p),
        BlockProps::Pricing(p) => pricing_editor(m, state, id, p),
        BlockProps::Newsletter(p) => newsletter_editor(m, state, id, p),
        BlockProps::ContactForm(p) => contact_form_editor(m, state, id, p),
        BlockProps::Testimonials(p) => testimonials_editor(m, state, id, p),
        BlockProps::LogoCloud(p) => logo_cloud_editor(m, state, id, p),
        BlockProps::Team(p) => team_editor(m, state, id, p),
        BlockProps::Gallery(p) => gallery_editor(m, state, id, p),
        BlockProps::Video(p) => video_editor(m, state, id, p),
    };

    view! {
        <div class="flex flex-col gap-5">
            <header class="flex flex-col gap-0.5">
                <span class="text-sm font-semibold">{(m.block_name)(kind)}</span>
                <span class="text-xs text-muted-foreground">{(m.block_description)(kind)}</span>
            </header>
            {body}
        </div>
    }
    .into_any()
}

/* ------------------------------- essentials -------------------------------- */

fn navbar_editor(m: &'static Messages, state: EditorState, id: BlockId, p: NavbarProps) -> AnyView {
    let links = p.links.clone();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.variant
                options=names(NavbarVariant::ALL, m.navbar_variant)
                selected=index_of(&NavbarVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Navbar, move |p: &mut NavbarProps| p.variant = NavbarVariant::ALL[i])
                }
            />
            <Toggle
                label=m.sticky
                value=p.sticky
                on_toggle=move |v| edit_as!(state, id, Navbar, move |p: &mut NavbarProps| p.sticky = v)
            />
            <ImageInput
                block=id
                label=m.logo_url
                value=p.logo_url.clone().unwrap_or_default()
                on_input=move |v| {
                    edit_as!(
                        state, id, Navbar, move |p: &mut NavbarProps| p
                            .logo_url = (!v.is_empty()).then_some(v)
                    )
                }
            />
            <TextInput
                label=m.cta_target
                value=p.cta.href.clone()
                on_input=move |v| edit_as!(state, id, Navbar, move |p: &mut NavbarProps| p.cta.href = v)
            />
        </Group>
        <Group title=m.links>
            {links
                .into_iter()
                .enumerate()
                .map(|(i, link)| {
                    view! {
                        <div class="flex flex-col gap-1.5 rounded-md border border-border p-2">
                            <ItemActions
                                index=i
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
                                label=m.link_target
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
                label=m.add_link
                on_click=move || {
                    edit_as!(state, id, Navbar, move |p: &mut NavbarProps| p.links.push(Link::new(m.new_link, "#")))
                }
            />
        </Group>
    }
        .into_any()
}

fn hero_editor(m: &'static Messages, state: EditorState, id: BlockId, p: HeroProps) -> AnyView {
    let has_secondary = p.secondary_cta.is_some();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.variant
                options=names(HeroVariant::ALL, m.hero_variant)
                selected=index_of(&HeroVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Hero, move |p: &mut HeroProps| p.variant = HeroVariant::ALL[i])
                }
            />
            <Choice
                label=m.alignment
                options=names(Align::ALL, m.align)
                selected=index_of(&Align::ALL, p.align)
                on_select=move |i| edit_as!(state, id, Hero, move |p: &mut HeroProps| p.align = Align::ALL[i])
            />
            <ImageInput
                block=id
                label=m.hero_image_url
                value=p.image_url.clone().unwrap_or_default()
                on_input=move |v| {
                    edit_as!(
                        state, id, Hero, move |p: &mut HeroProps| p
                            .image_url = (!v.is_empty()).then_some(v)
                    )
                }
            />
        </Group>
        <Group title=m.actions>
            <TextInput
                label=m.primary_target
                value=p.primary_cta.href.clone()
                on_input=move |v| edit_as!(state, id, Hero, move |p: &mut HeroProps| p.primary_cta.href = v)
            />
            <Toggle
                label=m.secondary_button
                value=has_secondary
                on_toggle=move |v| {
                    edit_as!(
                        state, id, Hero, move |p: &mut HeroProps| p
                            .secondary_cta = v.then(|| Link::new(m.learn_more, "#"))
                    )
                }
            />
            {p
                .secondary_cta
                .map(|cta| {
                    view! {
                        <TextInput
                            label=m.secondary_target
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

fn features_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: FeaturesProps,
) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.columns
                options=Columns::ALL.map(|c| (m.column_count)(c.count())).to_vec()
                selected=index_of(&Columns::ALL, p.columns)
                on_select=move |i| {
                    edit_as!(state, id, Features, move |p: &mut FeaturesProps| p.columns = Columns::ALL[i])
                }
            />
        </Group>
        <Group title=m.items>
            {items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    view! {
                        <div class="flex flex-col gap-2 rounded-md border border-border p-2">
                            <ItemActions
                                index=i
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
                label=m.add_item
                on_click=move || {
                    edit_as!(state, id, Features, move |p: &mut FeaturesProps| p.items.push(FeatureItem {
                        icon: IconName::Star,
                        title: m.new_benefit.into(),
                        description: m.new_benefit_description.into(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn cta_editor(m: &'static Messages, state: EditorState, id: BlockId, p: CtaProps) -> AnyView {
    let has_secondary = p.secondary_cta.is_some();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.variant
                options=names(CtaVariant::ALL, m.cta_variant)
                selected=index_of(&CtaVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Cta, move |p: &mut CtaProps| p.variant = CtaVariant::ALL[i])
                }
            />
        </Group>
        <Group title=m.actions>
            <TextInput
                label=m.primary_target
                value=p.primary_cta.href.clone()
                on_input=move |v| edit_as!(state, id, Cta, move |p: &mut CtaProps| p.primary_cta.href = v)
            />
            <Toggle
                label=m.secondary_button
                value=has_secondary
                on_toggle=move |v| {
                    edit_as!(
                        state, id, Cta, move |p: &mut CtaProps| p
                            .secondary_cta = v.then(|| Link::new(m.talk_to_someone, "#"))
                    )
                }
            />
        </Group>
    }
        .into_any()
}

fn footer_editor(m: &'static Messages, state: EditorState, id: BlockId, p: FooterProps) -> AnyView {
    let columns = p.columns.clone();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.variant
                options=names(FooterVariant::ALL, m.footer_variant)
                selected=index_of(&FooterVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Footer, move |p: &mut FooterProps| p.variant = FooterVariant::ALL[i])
                }
            />
        </Group>
        <Group title=m.link_columns>
            {columns
                .into_iter()
                .enumerate()
                .map(|(ci, col)| {
                    let links = col.links.clone();
                    view! {
                        <div class="flex flex-col gap-2 rounded-md border border-border p-2">
                            <ItemActions
                                index=ci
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
                                            label=(m.link_target_of)(&link.label)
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
                                label=m.add_link
                                on_click=move || {
                                    edit_as!(state, id, Footer, move |p: &mut FooterProps| {
                                        if let Some(c) = p.columns.get_mut(ci) {
                                            c.links.push(Link::new(m.new_link, "#"))
                                        }
                                    })
                                }
                            />
                        </div>
                    }
                })
                .collect_view()}
            <AddButton
                label=m.add_column
                on_click=move || {
                    edit_as!(state, id, Footer, move |p: &mut FooterProps| p.columns.push(FooterColumn {
                        title: m.new_column.into(),
                        links: vec![Link::new(m.new_link, "#")],
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

/* -------------------------------- content --------------------------------- */

fn faq_editor(m: &'static Messages, state: EditorState, id: BlockId, p: FaqProps) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.variant
                options=names(FaqVariant::ALL, m.faq_variant)
                selected=index_of(&FaqVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Faq, move |p: &mut FaqProps| p.variant = FaqVariant::ALL[i])
                }
            />
        </Group>
        <Group title=m.questions>
            {items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    view! {
                        <ItemActions
                            index=i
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
                label=m.add_question
                on_click=move || {
                    edit_as!(state, id, Faq, move |p: &mut FaqProps| p.items.push(FaqItem {
                        question: m.new_question.into(),
                        answer: m.new_answer.into(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn checklist_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: ChecklistProps,
) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.columns
                options=ChecklistColumns::ALL.map(|c| (m.column_count)(c.count())).to_vec()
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
        <Group title=m.items>
            {items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    view! {
                        <ItemActions
                            index=i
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
                label=m.add_item
                on_click=move || {
                    edit_as!(state, id, Checklist, move |p: &mut ChecklistProps| p.items.push(m.new_item.into()))
                }
            />
        </Group>
    }
        .into_any()
}

fn stats_editor(m: &'static Messages, state: EditorState, id: BlockId, p: StatsProps) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.columns
                options=Columns::ALL.map(|c| (m.column_count)(c.count())).to_vec()
                selected=index_of(&Columns::ALL, p.columns)
                on_select=move |i| {
                    edit_as!(state, id, Stats, move |p: &mut StatsProps| p.columns = Columns::ALL[i])
                }
            />
        </Group>
        <Group title=m.stats>
            {items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    view! {
                        <ItemActions
                            index=i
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
                label=m.add_stat
                on_click=move || {
                    edit_as!(state, id, Stats, move |p: &mut StatsProps| p.items.push(StatItem {
                        value: "100%".into(),
                        label: m.new_stat_label.into(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn rich_text_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: RichTextProps,
) -> AnyView {
    let count = p.paragraphs.len();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.alignment
                options=names(Align::ALL, m.align)
                selected=index_of(&Align::ALL, p.align)
                on_select=move |i| {
                    edit_as!(state, id, RichText, move |p: &mut RichTextProps| p.align = Align::ALL[i])
                }
            />
        </Group>
        <Group title=m.paragraphs>
            {(0..count)
                .map(|i| {
                    view! {
                        <ItemActions
                            index=i
                            title=(m.paragraph_number)(i + 1)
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
                label=m.add_paragraph
                on_click=move || {
                    edit_as!(state, id, RichText, move |p: &mut RichTextProps| p
                        .paragraphs
                        .push(m.new_paragraph.into()))
                }
            />
        </Group>
    }
        .into_any()
}

/* ------------------------------- icon and theme ------------------------------ */

#[component]
fn IconPicker(
    current: IconName,
    on_pick: impl Fn(IconName) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let m = use_i18n().t();
    view! {
        <Field label=m.icon>
            <div class="grid grid-cols-8 gap-1">
                {IconName::ALL
                    .into_iter()
                    .map(|icon| {
                        let active = icon == current;
                        view! {
                            <button
                                type="button"
                                title=(m.icon_name)(icon) aria-label=(m.icon_name)(icon)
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

fn theme_editor(m: &'static Messages, state: EditorState) -> AnyView {
    let (theme, lang) = state.doc.with(|d| (d.theme, d.lang));

    view! {
        <Group title=m.page>
            <Choice
                label=m.page_language
                options=names(Locale::ALL, Locale::native_name)
                selected=index_of(&Locale::ALL, lang)
                on_select=move |i| state.edit(move |d| d.lang = Locale::ALL[i])
            />
            <p class="text-xs text-muted-foreground">{m.page_language_help}</p>
        </Group>

        <Group title=m.brand_color>
            <Slider
                label=m.hue
                value=theme.primary.h
                min=0.0
                max=360.0
                step=1.0
                suffix="°"
                on_input=move |v| state.edit(move |d| d.theme.primary.h = v)
            />
            <Slider
                label=m.saturation
                value=theme.primary.c
                min=0.0
                max=0.32
                step=0.005
                on_input=move |v| state.edit(move |d| d.theme.primary.c = v)
            />
            <Slider
                label=m.lightness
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

        <Group title=m.neutrals_and_shape>
            <Slider
                label=m.neutral_hue
                value=theme.neutral_hue
                min=0.0
                max=360.0
                step=1.0
                suffix="°"
                on_input=move |v| state.edit(move |d| d.theme.neutral_hue = v)
            />
            <Slider
                label=m.rounding
                value=theme.radius_rem
                min=0.0
                max=1.5
                step=0.025
                suffix="rem"
                on_input=move |v| state.edit(move |d| d.theme.radius_rem = v)
            />
            <Choice
                label=m.font
                options=names(FontChoice::ALL, m.font_name)
                selected=index_of(&FontChoice::ALL, theme.font)
                on_select=move |i| state.edit(move |d| d.theme.font = FontChoice::ALL[i])
            />
            <Toggle
                label=m.dark_mode
                value=theme.dark
                on_toggle=move |v| state.edit(move |d| d.theme.dark = v)
            />
        </Group>

        <Group title=m.presets>
            <div class="grid grid-cols-3 gap-2">
                {[
                    (m.violet, Oklch::new(55.0, 0.18, 285.0), 270.0),
                    (m.emerald, Oklch::new(58.0, 0.15, 162.0), 160.0),
                    (m.amber, Oklch::new(70.0, 0.16, 70.0), 60.0),
                    (m.blue, Oklch::new(55.0, 0.17, 255.0), 250.0),
                    (m.pink, Oklch::new(60.0, 0.20, 5.0), 340.0),
                    (m.graphite, Oklch::new(40.0, 0.02, 270.0), 270.0),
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

/* --------------------------------- content -------------------------------- */

fn comparison_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: ComparisonProps,
) -> AnyView {
    let columns = p.columns.clone();
    let rows = p.rows.clone();
    let n = columns.len();
    // The highlight is chosen by column name, not by a raw index: "With us" says
    // what is getting the colored band, "0" says nothing.
    let mut highlight_options = columns.clone();
    highlight_options.push(m.no_column.into());
    let highlight_selected = if p.highlight < n { p.highlight } else { n };

    view! {
        <Group title=m.columns>
            <Choice
                label=m.highlighted_column
                options=highlight_options
                selected=highlight_selected
                on_select=move |i| {
                    edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| p.highlight = i)
                }
            />
        </Group>
        <StringList
            title=m.headers
            add_label=m.add_column
            items=columns
            on_move=move |i, d| {
                edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| shift(&mut p.columns, i, d))
            }
            on_remove=move |i| {
                edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| {
                    p.columns.remove(i);
                    // The cells follow: a row with more cells than columns would
                    // leave invisible data stuck in the document.
                    for row in &mut p.rows {
                        if i < row.cells.len() {
                            row.cells.remove(i);
                        }
                    }
                })
            }
            on_add=move || {
                edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| {
                    p.columns.push(m.new_column.into());
                    for row in &mut p.rows {
                        row.cells.push(ComparisonCell { mark: CellMark::No, text: String::new() });
                    }
                })
            }
        />
        <Group title=m.rows>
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
                                            label=(m.column_number)(c + 1)
                                            options=names(CellMark::ALL, m.cell_mark)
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
                label=m.add_row
                on_click=move || {
                    edit_as!(state, id, Comparison, move |p: &mut ComparisonProps| {
                        let cells = (0..p.columns.len())
                            .map(|_| ComparisonCell { mark: CellMark::Yes, text: String::new() })
                            .collect();
                        p.rows.push(ComparisonRow { label: m.new_item.into(), cells });
                    })
                }
            />
        </Group>
    }
        .into_any()
}

fn feature_tabs_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: FeatureTabsProps,
) -> AnyView {
    let tabs = p.tabs.clone();
    let full = tabs.len() >= MAX_TABS;

    view! {
        <Group title=m.tabs>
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
                            // The tab label is edited here, not on the canvas:
                            // clicking it switches tabs, and the same click could
                            // not also place the cursor for typing.
                            <TextInput
                                label=m.tab_label
                                value=tab.label.clone()
                                on_input=move |v| {
                                    edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| {
                                        if let Some(t) = p.tabs.get_mut(t) { t.label = v }
                                    })
                                }
                            />
                            <ImageInput
                                block=id
                                label=m.image_url
                                value=tab.image_url.clone().unwrap_or_default()
                                on_input=move |v| {
                                    edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| {
                                        if let Some(t) = p.tabs.get_mut(t) {
                                            t.image_url = (!v.is_empty()).then_some(v);
                                        }
                                    })
                                }
                            />
                            <StringList
                                title=m.items
                                add_label=m.add_item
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
                                        if let Some(t) = p.tabs.get_mut(t) { t.bullets.push(m.new_item.into()) }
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
                        {(m.tab_limit)(MAX_TABS)}
                    </p>
                }
                    .into_any()
            } else {
                view! {
                    <AddButton
                        label=m.add_tab
                        on_click=move || {
                            edit_as!(state, id, FeatureTabs, move |p: &mut FeatureTabsProps| p.tabs.push(FeatureTab {
                                label: m.new_tab.into(),
                                title: m.new_tab_title.into(),
                                description: m.new_tab_description.into(),
                                bullets: vec![m.first_item.into()],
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

fn steps_editor(m: &'static Messages, state: EditorState, id: BlockId, p: StepsProps) -> AnyView {
    let titles: Vec<String> = p.items.iter().map(|i| i.title.clone()).collect();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.orientation
                options=names(StepsOrientation::ALL, m.steps_orientation)
                selected=index_of(&StepsOrientation::ALL, p.orientation)
                on_select=move |i| {
                    edit_as!(state, id, Steps, move |p: &mut StepsProps| p.orientation = StepsOrientation::ALL[i])
                }
            />
        </Group>
        <StringList
            title=m.steps
            add_label=m.add_step
            items=titles
            on_move=move |i, d| {
                edit_as!(state, id, Steps, move |p: &mut StepsProps| shift(&mut p.items, i, d))
            }
            on_remove=move |i| {
                edit_as!(state, id, Steps, move |p: &mut StepsProps| { p.items.remove(i); })
            }
            on_add=move || {
                edit_as!(state, id, Steps, move |p: &mut StepsProps| p.items.push(StepItem {
                    title: m.new_step.into(),
                    description: m.new_step_description.into(),
                }))
            }
        />
    }
        .into_any()
}

fn split_content_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: SplitContentProps,
) -> AnyView {
    let paragraphs: Vec<String> = (1..=p.paragraphs.len()).map(m.paragraph_number).collect();
    let bullets = p.bullets.clone();
    let has_cta = p.cta.is_some();

    view! {
        <Group title=m.image>
            <Choice
                label=m.side
                options=names(ImageSide::ALL, m.image_side)
                selected=index_of(&ImageSide::ALL, p.image_side)
                on_select=move |i| {
                    edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| p.image_side = ImageSide::ALL[i])
                }
            />
            <Choice
                label=m.ratio
                options=names(Ratio::ALL, m.ratio_name)
                selected=index_of(&Ratio::ALL, p.ratio)
                on_select=move |i| {
                    edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| p.ratio = Ratio::ALL[i])
                }
            />
            <ImageInput
                block=id
                label=m.image_url
                value=p.image_url.clone().unwrap_or_default()
                on_input=move |v| {
                    edit_as!(
                        state, id, SplitContent, move |p: &mut SplitContentProps| p
                            .image_url = (!v.is_empty()).then_some(v)
                    )
                }
            />
            <TextInput
                label=m.alt_text
                value=p.image_alt.clone()
                on_input=move |v| {
                    edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| p.image_alt = v)
                }
            />
        </Group>
        <Group title=m.action>
            <Toggle
                label=m.button
                value=has_cta
                on_toggle=move |v| {
                    edit_as!(
                        state, id, SplitContent, move |p: &mut SplitContentProps| p
                            .cta = v.then(|| Link::new(m.get_started, "#"))
                    )
                }
            />
            {p
                .cta
                .map(|cta| {
                    view! {
                        <TextInput
                            label=m.link_target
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
            title=m.paragraphs
            add_label=m.add_paragraph
            items=paragraphs
            on_move=move |i, d| {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| shift(&mut p.paragraphs, i, d))
            }
            on_remove=move |i| {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| { p.paragraphs.remove(i); })
            }
            on_add=move || {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| p
                    .paragraphs
                    .push(m.new_paragraph.into()))
            }
        />
        <StringList
            title=m.items
            add_label=m.add_item
            items=bullets
            on_move=move |i, d| {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| shift(&mut p.bullets, i, d))
            }
            on_remove=move |i| {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| { p.bullets.remove(i); })
            }
            on_add=move || {
                edit_as!(state, id, SplitContent, move |p: &mut SplitContentProps| p.bullets.push(m.new_item.into()))
            }
        />
    }
        .into_any()
}

fn quote_editor(m: &'static Messages, state: EditorState, id: BlockId, p: QuoteProps) -> AnyView {
    view! {
        <Group title=m.author>
            <ImageInput
                block=id
                label=m.photo_url
                value=p.avatar_url.clone().unwrap_or_default()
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

/* -------------------------------- conversion -------------------------------- */

fn pricing_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: PricingProps,
) -> AnyView {
    let plans = p.plans.clone();
    view! {
        <Group title=m.plans>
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
                                label=m.highlighted
                                value=plan.highlight
                                on_toggle=move |v| {
                                    edit_as!(state, id, Pricing, move |p: &mut PricingProps| {
                                        // Only one plan is highlighted: two would
                                        // defeat the purpose of highlighting.
                                        for (j, plan) in p.plans.iter_mut().enumerate() {
                                            plan.highlight = v && j == pi;
                                        }
                                    })
                                }
                            />
                            <TextInput
                                label=m.button_target
                                value=plan.cta.href.clone()
                                on_input=move |v| {
                                    edit_as!(state, id, Pricing, move |p: &mut PricingProps| {
                                        if let Some(plan) = p.plans.get_mut(pi) { plan.cta.href = v }
                                    })
                                }
                            />
                            <StringList
                                title=m.included_items
                                add_label=m.add_item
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
                                        if let Some(plan) = p.plans.get_mut(pi) { plan.features.push(m.new_item.into()) }
                                    })
                                }
                            />
                        </ItemBox>
                    }
                })
                .collect_view()}
            <AddButton
                label=m.add_plan
                on_click=move || {
                    edit_as!(state, id, Pricing, move |p: &mut PricingProps| p.plans.push(PricingPlan {
                        name: m.new_plan.into(),
                        price: m.new_plan_price.into(),
                        period: m.new_plan_period.into(),
                        description: m.new_plan_description.into(),
                        features: vec![m.first_item.into()],
                        cta: Link::new(m.subscribe, "#"),
                        highlight: false,
                        badge: String::new(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn newsletter_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: NewsletterProps,
) -> AnyView {
    view! {
        <Group title=m.layout>
            <Choice
                label=m.variant
                options=names(NewsletterVariant::ALL, m.newsletter_variant)
                selected=index_of(&NewsletterVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Newsletter, move |p: &mut NewsletterProps| p.variant = NewsletterVariant::ALL[i])
                }
            />
            <p class="text-xs text-muted-foreground">
                {m.newsletter_note}
            </p>
        </Group>
    }
        .into_any()
}

fn contact_form_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: ContactFormProps,
) -> AnyView {
    let fields = p.fields.clone();
    view! {
        <Group title=m.fields>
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
                                label=m.field_type
                                options=names(FieldKind::ALL, m.field_kind)
                                selected=index_of(&FieldKind::ALL, field.kind)
                                on_select=move |i| {
                                    edit_as!(state, id, ContactForm, move |p: &mut ContactFormProps| {
                                        if let Some(fd) = p.fields.get_mut(f) { fd.kind = FieldKind::ALL[i] }
                                    })
                                }
                            />
                            <Toggle
                                label=m.required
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
                label=m.add_field
                on_click=move || {
                    edit_as!(state, id, ContactForm, move |p: &mut ContactFormProps| p.fields.push(FormField {
                        label: m.new_field.into(),
                        placeholder: String::new(),
                        kind: FieldKind::Text,
                        required: false,
                    }))
                }
            />
            <p class="text-xs text-muted-foreground">
                {m.form_note}
            </p>
        </Group>
    }
        .into_any()
}

/* ------------------------------- social proof ------------------------------ */

fn testimonials_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: TestimonialsProps,
) -> AnyView {
    let items = p.items.clone();
    let grid = matches!(p.variant, TestimonialsVariant::Grid);

    view! {
        <Group title=m.layout>
            <Choice
                label=m.variant
                options=names(TestimonialsVariant::ALL, m.testimonials_variant)
                selected=index_of(&TestimonialsVariant::ALL, p.variant)
                on_select=move |i| {
                    edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| p.variant = TestimonialsVariant::ALL[i])
                }
            />
            {grid
                .then(|| {
                    view! {
                        <Choice
                            label=m.columns
                            options=Columns::ALL.map(|c| (m.column_count)(c.count())).to_vec()
                            selected=index_of(&Columns::ALL, p.columns)
                            on_select=move |i| {
                                edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| p.columns = Columns::ALL[i])
                            }
                        />
                    }
                })}
        </Group>
        <Group title=m.testimonials>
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
                                label=m.stars
                                options=(0..=5).map(|n| n.to_string()).collect()
                                selected=item.rating.min(5) as usize
                                on_select=move |i| {
                                    edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| {
                                        if let Some(it) = p.items.get_mut(t) { it.rating = i as u8 }
                                    })
                                }
                            />
                            <ImageInput
                                block=id
                                label=m.photo_url
                                value=item.avatar_url.clone().unwrap_or_default()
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
                label=m.add_testimonial
                on_click=move || {
                    edit_as!(state, id, Testimonials, move |p: &mut TestimonialsProps| p.items.push(Testimonial {
                        quote: m.new_quote.into(),
                        name: m.person_name.into(),
                        role: m.person_role_city.into(),
                        avatar_url: None,
                        rating: 5,
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn logo_cloud_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: LogoCloudProps,
) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title=m.layout>
            <Toggle
                label=m.desaturate_logos
                value=p.grayscale
                on_toggle=move |v| {
                    edit_as!(state, id, LogoCloud, move |p: &mut LogoCloudProps| p.grayscale = v)
                }
            />
        </Group>
        <Group title=m.logos>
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
                            <ImageInput
                                block=id
                                label=m.logo_url
                                value=item.image_url.clone()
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
                label=m.add_logo
                on_click=move || {
                    edit_as!(state, id, LogoCloud, move |p: &mut LogoCloudProps| p.items.push(LogoItem {
                        alt: m.customer.into(),
                        image_url: String::new(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn team_editor(m: &'static Messages, state: EditorState, id: BlockId, p: TeamProps) -> AnyView {
    let members = p.members.clone();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.columns
                options=Columns::ALL.map(|c| (m.column_count)(c.count())).to_vec()
                selected=index_of(&Columns::ALL, p.columns)
                on_select=move |i| {
                    edit_as!(state, id, Team, move |p: &mut TeamProps| p.columns = Columns::ALL[i])
                }
            />
        </Group>
        <Group title=m.people>
            {members
                .into_iter()
                .enumerate()
                .map(|(at, member)| {
                    let socials = member.socials.clone();
                    view! {
                        <ItemBox
                            title=member.name.clone()
                            index=at
                            on_move=move |i, d| {
                                edit_as!(state, id, Team, move |p: &mut TeamProps| shift(&mut p.members, i, d))
                            }
                            on_remove=move |i| {
                                edit_as!(state, id, Team, move |p: &mut TeamProps| { p.members.remove(i); })
                            }
                        >
                            <ImageInput
                                block=id
                                label=m.photo_url
                                value=member.photo_url.clone().unwrap_or_default()
                                on_input=move |v| {
                                    edit_as!(state, id, Team, move |p: &mut TeamProps| {
                                        if let Some(mm) = p.members.get_mut(at) {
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
                                                label=m.network
                                                options=SocialNetwork::ALL.map(|n| n.label().to_string()).to_vec()
                                                selected=index_of(&SocialNetwork::ALL, social.network)
                                                on_select=move |i| {
                                                    edit_as!(state, id, Team, move |p: &mut TeamProps| {
                                                        if let Some(l) = p.members.get_mut(at).and_then(|mm| mm.socials.get_mut(s)) {
                                                            l.network = SocialNetwork::ALL[i];
                                                        }
                                                    })
                                                }
                                            />
                                            <TextInput
                                                label=m.address
                                                value=social.href.clone()
                                                placeholder="https://…"
                                                on_input=move |v| {
                                                    edit_as!(state, id, Team, move |p: &mut TeamProps| {
                                                        if let Some(l) = p.members.get_mut(at).and_then(|mm| mm.socials.get_mut(s)) {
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
                                                        if let Some(mm) = p.members.get_mut(at) { mm.socials.remove(s); }
                                                    })
                                                }
                                            >
                                                {m.remove_network}
                                            </button>
                                        </div>
                                    }
                                })
                                .collect_view()}
                            <AddButton
                                label=m.add_network
                                on_click=move || {
                                    edit_as!(state, id, Team, move |p: &mut TeamProps| {
                                        if let Some(mm) = p.members.get_mut(at) {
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
                label=m.add_person
                on_click=move || {
                    edit_as!(state, id, Team, move |p: &mut TeamProps| p.members.push(TeamMember {
                        name: m.person_name.into(),
                        role: m.person_role.into(),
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

/* ---------------------------------- media ---------------------------------- */

fn gallery_editor(
    m: &'static Messages,
    state: EditorState,
    id: BlockId,
    p: GalleryProps,
) -> AnyView {
    let items = p.items.clone();
    view! {
        <Group title=m.layout>
            <Choice
                label=m.columns
                options=Columns::ALL.map(|c| (m.column_count)(c.count())).to_vec()
                selected=index_of(&Columns::ALL, p.columns)
                on_select=move |i| {
                    edit_as!(state, id, Gallery, move |p: &mut GalleryProps| p.columns = Columns::ALL[i])
                }
            />
            <Choice
                label=m.ratio
                options=names(Ratio::ALL, m.ratio_name)
                selected=index_of(&Ratio::ALL, p.ratio)
                on_select=move |i| {
                    edit_as!(state, id, Gallery, move |p: &mut GalleryProps| p.ratio = Ratio::ALL[i])
                }
            />
        </Group>
        <Group title=m.images>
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
                            <ImageInput
                                block=id
                                label=m.image_url
                                value=item.image_url.clone()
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
                label=m.add_image
                on_click=move || {
                    edit_as!(state, id, Gallery, move |p: &mut GalleryProps| p.items.push(GalleryItem {
                        image_url: String::new(),
                        alt: m.new_image_alt.into(),
                        caption: String::new(),
                    }))
                }
            />
        </Group>
    }
        .into_any()
}

fn video_editor(m: &'static Messages, state: EditorState, id: BlockId, p: VideoProps) -> AnyView {
    view! {
        <Group title=m.video>
            <TextInput
                label=m.embed_url
                value=p.embed_url.clone()
                placeholder="https://www.youtube.com/embed/…"
                on_input=move |v| {
                    edit_as!(state, id, Video, move |p: &mut VideoProps| p.embed_url = v)
                }
            />
            <p class="text-xs text-muted-foreground">
                {m.embed_url_help}
            </p>
            <ImageInput
                block=id
                label=m.cover_url
                value=p.thumbnail_url.clone().unwrap_or_default()
                on_input=move |v| {
                    edit_as!(
                        state, id, Video, move |p: &mut VideoProps| p
                            .thumbnail_url = (!v.is_empty()).then_some(v)
                    )
                }
            />
            <Choice
                label=m.ratio
                options=names(Ratio::ALL, m.ratio_name)
                selected=index_of(&Ratio::ALL, p.ratio)
                on_select=move |i| {
                    edit_as!(state, id, Video, move |p: &mut VideoProps| p.ratio = Ratio::ALL[i])
                }
            />
        </Group>
    }
    .into_any()
}
