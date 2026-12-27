//! Top bar: open page, history, preview, save state, interface language.

use leptos::prelude::*;
use leptos::task::spawn_local;
use pb_i18n::{Locale, Messages};

use crate::api::account::Viewer;
use crate::api::documents::{create_document, list_documents, load_document, open_latest};
use crate::editor::account::AccountButton;
use crate::editor::confirm::ConfirmDialog;
use crate::editor::download::download_project;
use crate::editor::icons::{Glyph, ToolbarIcon};
use crate::i18n::use_i18n;
use crate::state::{Failure, Panel, SaveState, Viewport, use_editor};

fn viewport_name(m: &'static Messages, viewport: Viewport) -> &'static str {
    match viewport {
        Viewport::Desktop => m.desktop,
        Viewport::Tablet => m.tablet,
        Viewport::Mobile => m.mobile,
    }
}

/// Why a save failed is too long for the bar: [`Notices`](super::Notices) shows it.
fn save_state_text(m: &'static Messages, state: &SaveState) -> &'static str {
    match state {
        SaveState::Saved => m.saved,
        SaveState::Draft => m.draft,
        SaveState::Kept => m.kept,
        SaveState::Pending | SaveState::Failed { .. } => m.unsaved,
        SaveState::Saving => m.saving,
    }
}

/// Name of the state for the end-to-end tests, the same in every language.
fn save_state_slug(state: &SaveState) -> &'static str {
    match state {
        SaveState::Saved => "saved",
        SaveState::Draft => "draft",
        SaveState::Kept => "kept",
        SaveState::Pending => "pending",
        SaveState::Saving => "saving",
        SaveState::Failed { .. } => "failed",
    }
}

#[component]
pub fn Toolbar() -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    let refresh = state.list_changes;
    let failure = state.failure;
    // Without an account there is a single page, the draft.
    let has_pages = state.viewer.with_value(|v| *v != Viewer::Guest);
    let docs = Resource::new(move || refresh.get(), |_| list_documents());

    // The list comes from the database, so a new name only shows up in it after
    // the save. Reloading when the field changes would bring the old one back.
    Effect::new(move |known: Option<(String, String, bool)>| {
        let saved = state.save_state.with(|s| *s == SaveState::Saved);
        if let Some(known) = &known
            && !saved
        {
            return known.clone();
        }
        let now = (
            state.doc_id.get_untracked(),
            state.doc.with_untracked(|d| d.name.clone()),
            // The first save is what puts a draft in the list.
            saved,
        );
        if known.is_some_and(|known| known != now) {
            refresh.update(|n| *n += 1);
        }
        now
    });

    let open_doc = move |select: web_sys::HtmlSelectElement| {
        let id = select.value();
        if id == state.doc_id.get_untracked() {
            return;
        }
        failure.set(None);
        spawn_local(async move {
            // Saving first means that coming back to this page finds its last
            // edit. If that fails the page stays open: its edits are only here.
            if state.flush().await {
                match load_document(id).await {
                    Ok(opened) => return state.open(opened),
                    Err(e) => failure.set(Some(Failure::OpenPage(e))),
                }
            }
            select.set_value(&state.doc_id.get_untracked());
        });
    };

    let new_doc = move || {
        let (name, locale) = (i18n.t_untracked().new_page_name, i18n.locale_untracked());
        failure.set(None);
        spawn_local(async move {
            if !state.flush().await {
                return;
            }
            match create_document(name.into(), locale).await {
                Ok(opened) => {
                    state.open(opened);
                    refresh.update(|n| *n += 1);
                }
                Err(e) => failure.set(Some(Failure::OpenPage(e))),
            }
        });
    };

    let confirming = RwSignal::new(false);
    let delete_page = move || {
        let locale = i18n.locale_untracked();
        failure.set(None);
        spawn_local(async move {
            if let Err(e) = state.delete_open_page().await {
                return failure.set(Some(Failure::DeletePage(e)));
            }
            match open_latest(locale).await {
                Ok(session) => state.open(session.page),
                Err(e) => failure.set(Some(Failure::OpenPage(e))),
            }
            refresh.update(|n| *n += 1);
        });
    };

    view! {
        // On narrow screens the bar stacks into two rows and each one scrolls
        // horizontally. From `lg` up it is a single row, and what does not fit goes to
        // a second one: names, languages and accounts vary too much in length for a
        // fixed width, and a group that shrinks spills over the next.
        <header class="flex shrink-0 flex-col gap-2 border-b border-border bg-card px-3 py-2 lg:min-h-14 lg:flex-row lg:flex-wrap lg:items-center lg:justify-between lg:gap-x-4 lg:px-4">
            // The two drawer buttons stay pinned to the edges and only the middle
            // scrolls: with everything in the same scrolling strip, "Settings" left
            // the screen and the inspector became unreachable on a phone.
            <div class="flex items-center gap-2 lg:contents">
                <PanelToggle panel=Panel::Palette label=i18n.text(|m| m.blocks)>"☰"</PanelToggle>
                <div class="flex min-w-0 flex-1 items-center gap-2 overflow-x-auto lg:flex-none lg:overflow-visible">
                // Where space is short only the icon shows; the name stays for screen
                // readers.
                <img src="/icon.svg" alt="" width="28" height="28" class="size-7 shrink-0" />
                <span class="sr-only text-sm font-semibold tracking-tight min-[1700px]:not-sr-only">
                    "Itzamna"
                </span>
                <input
                    class="h-9 w-44 shrink-0 rounded-md border border-input bg-background px-2.5 text-sm outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 lg:h-8 lg:w-40 min-[1700px]:w-52"
                    prop:value=move || state.doc.with(|d| d.name.clone())
                    aria-label=i18n.text(|m| m.page_name)
                    data-pb="page-name"
                    on:change=move |ev| {
                        let name = event_target_value(&ev);
                        state.edit(move |doc| doc.name = name);
                    }
                />
                <Transition fallback=|| ()>
                    {move || {
                        docs.get()
                            .and_then(Result::ok)
                            .filter(|_| has_pages)
                            .map(|list| {
                                // A draft is in no list, and neither is the oldest of
                                // very many pages.
                                let ids: Vec<_> = list.iter().map(|d| d.id.clone()).collect();
                                let unlisted = move || {
                                    let id = state.doc_id.get();
                                    (!ids.contains(&id))
                                        .then(|| {
                                            view! {
                                                <option value=id prop:selected=true>
                                                    {move || state.doc.with(|d| d.name.clone())}
                                                </option>
                                            }
                                        })
                                };
                                view! {
                                    <select
                                        class="h-9 max-w-32 shrink-0 rounded-md border border-input bg-background px-2 text-xs outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 lg:h-8 min-[1700px]:max-w-44"
                                        aria-label=i18n.text(|m| m.switch_page)
                                        data-pb="page-switcher"
                                        on:change:target=move |ev| open_doc(ev.target())
                                    >
                                        {unlisted}
                                        {list
                                            .into_iter()
                                            .map(|d| {
                                                let id = d.id.clone();
                                                let selected = move || state.doc_id.get() == id;
                                                view! {
                                                    <option value=d.id prop:selected=selected>{d.name}</option>
                                                }
                                            })
                                            .collect_view()}
                                    </select>
                                }
                            })
                    }}
                </Transition>
                {has_pages
                    .then(|| {
                        view! {
                            <ToolbarButton
                                label=i18n.text(|m| m.new_page_hint)
                                action="new-page"
                                disabled=false
                                on_click=new_doc
                            >
                                <ToolbarIcon glyph=Glyph::Plus />
                                {i18n.text(|m| m.new_page)}
                            </ToolbarButton>
                            <ToolbarButton
                                label=i18n.text(|m| m.delete_page_hint)
                                action="delete-page"
                                disabled=Signal::derive(move || {
                                    state.save_state.with(|s| *s == SaveState::Draft)
                                })
                                on_click=move || confirming.set(true)
                            >
                                <ToolbarIcon glyph=Glyph::Trash />
                                {i18n.text(|m| m.delete_page)}
                            </ToolbarButton>
                            <ConfirmDialog
                                open=confirming
                                title=Signal::derive(move || {
                                    state.doc.with(|d| (i18n.t().delete_page_confirm)(&d.name))
                                })
                                body=i18n.text(|m| m.delete_page_warning)
                                action=i18n.text(|m| m.delete_page)
                                on_confirm=delete_page
                            />
                        }
                    })}
                </div>
                <PanelToggle panel=Panel::Inspector label=i18n.text(|m| m.settings)>"⚙"</PanelToggle>
            </div>

            <div class="hidden items-center gap-1 rounded-lg border border-border p-0.5 lg:flex">
                {Viewport::ALL
                    .into_iter()
                    .map(|vp| {
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || (state.viewport.get() == vp).to_string()
                                class=move || {
                                    format!(
                                        "rounded-md px-3 py-1 text-xs font-medium transition-colors {}",
                                        if state.viewport.get() == vp {
                                            "bg-primary text-primary-foreground"
                                        } else {
                                            "text-muted-foreground hover:bg-accent"
                                        },
                                    )
                                }
                                data-pb-viewport=vp.width().map_or("full".into(), |w| w.to_string())
                                on:click=move |_| state.viewport.set(vp)
                            >
                                {move || viewport_name(i18n.t(), vp)}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            // The export button stays out of the strip that scrolls: it is how people
            // take their work with them, so it has to be in sight.
            <div class="flex min-w-0 items-center gap-2 lg:ml-auto lg:shrink-0">
                <div class="flex min-w-0 flex-1 items-center gap-2 overflow-x-auto lg:flex-none lg:overflow-visible">
                <span role="status" data-pb-save=move || save_state_slug(&state.save_state.get()) class=move || {
                    let s = state.save_state.get();
                    format!(
                        "shrink-0 text-xs whitespace-nowrap lg:min-w-16 lg:text-right {}",
                        if s.is_error() { "text-destructive" } else { "text-muted-foreground" },
                    )
                }>{move || state.save_state.with(|s| save_state_text(i18n.t(), s))}</span>
                <ToolbarButton
                    label=i18n.text(|m| m.undo_hint)
                    action="undo"
                    disabled=Signal::derive(move || !state.can_undo())
                    on_click=move || state.undo()
                >
                    <ToolbarIcon glyph=Glyph::Undo />
                    <span class="sr-only min-[1700px]:not-sr-only">{i18n.text(|m| m.undo)}</span>
                </ToolbarButton>
                <ToolbarButton
                    label=i18n.text(|m| m.redo_hint)
                    action="redo"
                    disabled=Signal::derive(move || !state.can_redo())
                    on_click=move || state.redo()
                >
                    <ToolbarIcon glyph=Glyph::Redo />
                    <span class="sr-only min-[1700px]:not-sr-only">{i18n.text(|m| m.redo)}</span>
                </ToolbarButton>
                <LanguageSelect />
                <AccountButton />
                </div>
                <ExportButton />
            </div>
        </header>
    }
}

/// Language of the interface. Shows short codes because the bar has no room to
/// spare on a phone; the full name is in each option's tooltip and label.
#[component]
fn LanguageSelect() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <select
            class="h-9 shrink-0 rounded-md border border-input bg-background px-2 text-xs outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 lg:h-8"
            title=i18n.text(|m| m.language)
            aria-label=i18n.text(|m| m.language)
            data-pb="language"
            on:change=move |ev| {
                if let Some(locale) = Locale::from_tag(&event_target_value(&ev)) {
                    i18n.set(locale);
                }
            }
        >
            {Locale::ALL
                .into_iter()
                .map(|locale| {
                    let code = match locale {
                        Locale::En => "EN",
                        Locale::PtBr => "PT",
                    };
                    view! {
                        <option
                            value=locale.tag()
                            title=locale.native_name()
                            aria-label=locale.native_name()
                            selected=move || i18n.locale() == locale
                        >
                            {code}
                        </option>
                    }
                })
                .collect_view()}
        </select>
    }
}

/// Downloads the Leptos project generated from the open document.
///
/// Sends the document as it is on screen instead of asking for the stored one, so
/// it always works: without an account, with edits still waiting, or when the
/// server refuses to save.
#[component]
fn ExportButton() -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    let hosting = RwSignal::new(true);
    let busy = RwSignal::new(false);
    let export = move || {
        busy.set(true);
        state.failure.set(None);
        spawn_local(async move {
            let doc = state.doc.get_untracked();
            if let Err(e) = download_project(&doc, hosting.get_untracked()).await {
                state.failure.set(Some(Failure::Export(e)));
            }
            busy.set(false);
        });
    };

    view! {
        <div class="flex shrink-0 items-center gap-2 border-l border-border pl-2">
            <label
                class="hidden cursor-pointer items-center gap-1.5 text-xs whitespace-nowrap text-muted-foreground sm:flex"
                title=i18n.text(|m| m.deploy_configs_hint)
            >
                <input
                    type="checkbox"
                    class="size-3.5 accent-[var(--color-primary)]"
                    prop:checked=move || hosting.get()
                    on:change=move |ev| hosting.set(event_target_checked(&ev))
                />
                {i18n.text(|m| m.deploy_configs)}
            </label>
            <button
                type="button"
                class="inline-flex h-9 shrink-0 items-center gap-1.5 rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground transition-colors hover:bg-primary/90 disabled:opacity-40 lg:h-8"
                data-pb="export"
                disabled=busy
                on:click=move |_| export()
            >
                <ToolbarIcon glyph=Glyph::Download />
                {i18n.text(|m| m.export)}
            </button>
        </div>
    }
}

#[component]
fn ToolbarButton(
    label: Signal<&'static str>,
    /// Marks the button for the end-to-end tests.
    action: &'static str,
    #[prop(into)] disabled: Signal<bool>,
    on_click: impl Fn() + Send + Sync + 'static,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            title=label
            data-pb=action
            disabled=disabled
            class="relative inline-flex h-9 shrink-0 items-center gap-1.5 rounded-md border border-input bg-background px-3 text-xs font-medium whitespace-nowrap transition-colors hover:bg-accent disabled:pointer-events-none disabled:opacity-40 lg:h-8"
            on:click=move |_| on_click()
        >
            {children()}
        </button>
    }
}

/// Opens and closes a side drawer. Only shows below `lg`, where the palette and
/// the inspector stop being fixed columns.
#[component]
fn PanelToggle(panel: Panel, label: Signal<&'static str>, children: Children) -> impl IntoView {
    let state = use_editor();

    view! {
        <button
            type="button"
            title=label
            aria-label=label
            aria-expanded=move || (state.panel.get() == Some(panel)).to_string()
            data-pb=match panel {
                Panel::Palette => "open-palette",
                Panel::Inspector => "open-inspector",
            }
            class=move || {
                format!(
                    "grid size-9 shrink-0 place-items-center rounded-md border text-sm transition-colors lg:hidden {}",
                    if state.panel.get() == Some(panel) {
                        "border-primary bg-primary/10 text-primary"
                    } else {
                        "border-input hover:bg-accent"
                    },
                )
            }
            on:click=move |_| state.toggle_panel(panel)
        >
            {children()}
        </button>
    }
}
