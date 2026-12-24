//! Signing in and out, and deleting the account.

use leptos::prelude::*;
use leptos::task::spawn_local;
use pb_blocks::icon::Social;
use pb_model::blocks::SocialNetwork;

use crate::api::account::{Account, SIGN_IN_PATH, Viewer, delete_account, sign_out};
use crate::i18n::use_i18n;
use crate::state::{EditorState, Failure, SaveState, forget_account, use_editor};

const BUTTON: &str = "h-9 shrink-0 rounded-md border border-input bg-background px-3 text-xs \
    font-medium text-foreground transition-colors hover:bg-accent disabled:pointer-events-none \
    disabled:opacity-40 lg:h-8";

/// Leads to GitHub. `rel="external"` keeps the router from treating it as a page of
/// its own.
#[component]
pub fn SignInLink() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <a
            href=SIGN_IN_PATH
            rel="external"
            data-pb="sign-in"
            class="inline-flex h-9 shrink-0 items-center gap-1.5 rounded-md bg-primary px-3 text-xs font-medium whitespace-nowrap text-primary-foreground transition-colors hover:bg-primary/90 lg:h-8"
        >
            <Social network=SocialNetwork::Github />
            {i18n.text(|m| m.sign_in)}
        </a>
    }
}

/// Name of the account, which opens and closes [`AccountPanel`]. Shows nothing
/// without one.
#[component]
pub fn AccountButton() -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    account(state).map(|account| {
        view! {
            <button
                type="button"
                title=i18n.text(|m| m.account)
                aria-expanded=move || state.account_open.get().to_string()
                data-pb="account"
                class=format!("{BUTTON} max-w-32 truncate")
                on:click=move |_| state.account_open.update(|open| *open = !*open)
            >
                {account.login}
            </button>
        }
    })
}

fn account(state: EditorState) -> Option<Account> {
    match state.viewer.get_value() {
        Viewer::Account(account) => Some(account),
        Viewer::Guest | Viewer::Everybody => None,
    }
}

/// Loads the editor again, now as somebody else.
fn start_over() {
    let _ = window().location().set_href("/");
}

/// A strip below the toolbar and not a menu, because the toolbar scrolls sideways
/// on a phone and would cut a menu.
#[component]
pub fn AccountPanel() -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    let deleting = RwSignal::new(false);
    let typed = RwSignal::new(String::new());

    let leave = move |everywhere: bool| {
        state.failure.set(None);
        spawn_local(async move {
            // What is waiting goes first. If it cannot, it has to be in the browser
            // before the session ends.
            let left_behind = !state.flush().await;
            let safe = state.save_state.with_untracked(SaveState::is_safe_to_leave);
            if left_behind && !safe {
                return;
            }
            match sign_out(everywhere).await {
                Ok(()) => start_over(),
                Err(e) => state.failure.set(Some(Failure::Account(e))),
            }
        });
    };
    let delete = move |id: String| {
        state.failure.set(None);
        spawn_local(async move {
            match delete_account(typed.get_untracked()).await {
                Ok(()) => {
                    state.forget_everything();
                    forget_account(&id);
                    start_over();
                }
                Err(e) => state.failure.set(Some(Failure::Account(e))),
            }
        });
    };

    account(state).map(|Account { id, login }| {
        let (id, login) = (StoredValue::new(id), StoredValue::new(login));
        view! {
            <Show when=move || state.account_open.get()>
                <section
                    aria-label=i18n.text(|m| m.account)
                    data-pb="account-panel"
                    class="flex shrink-0 flex-col gap-2 border-b border-border bg-card px-3 py-2 text-xs text-muted-foreground lg:px-4"
                >
                    <div class="flex flex-wrap items-center gap-2">
                        <p class="mr-auto min-w-0 break-words">
                            {move || login.with_value(|login| (i18n.t().signed_in_as)(login))}
                        </p>
                        <button type="button" class=BUTTON data-pb="sign-out" on:click=move |_| leave(false)>
                            {i18n.text(|m| m.sign_out)}
                        </button>
                        <button
                            type="button"
                            class=BUTTON
                            data-pb="sign-out-everywhere"
                            on:click=move |_| leave(true)
                        >
                            {i18n.text(|m| m.sign_out_everywhere)}
                        </button>
                        <button
                            type="button"
                            class=format!("{BUTTON} text-destructive")
                            data-pb="delete-account"
                            on:click=move |_| deleting.set(true)
                        >
                            {i18n.text(|m| m.delete_account)}
                        </button>
                    </div>
                    <Show when=move || deleting.get()>
                        <form
                            class="flex flex-wrap items-center gap-2"
                            on:submit=move |ev| {
                                ev.prevent_default();
                                delete(id.get_value());
                            }
                        >
                            <label class="flex min-w-0 flex-wrap items-center gap-2 text-destructive">
                                <span>
                                    {move || {
                                        login.with_value(|login| (i18n.t().delete_account_warning)(login))
                                    }}
                                </span>
                                <input
                                    class="h-9 w-44 rounded-md border border-input bg-background px-2.5 text-sm text-foreground outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 lg:h-8"
                                    autocomplete="off"
                                    autocapitalize="off"
                                    data-pb="delete-account-name"
                                    prop:value=typed
                                    on:input=move |ev| typed.set(event_target_value(&ev))
                                />
                            </label>
                            <button
                                type="submit"
                                class=format!("{BUTTON} text-destructive")
                                data-pb="delete-account-confirm"
                                disabled=move || {
                                    login
                                        .with_value(|login| {
                                            typed.with(|t| !t.trim().eq_ignore_ascii_case(login))
                                        })
                                }
                            >
                                {i18n.text(|m| m.delete_account_confirm)}
                            </button>
                            <button
                                type="button"
                                class=BUTTON
                                on:click=move |_| {
                                    deleting.set(false);
                                    typed.set(String::new());
                                }
                            >
                                {i18n.text(|m| m.cancel)}
                            </button>
                        </form>
                    </Show>
                </section>
            </Show>
        }
    })
}
