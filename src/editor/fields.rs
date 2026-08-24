//! Controles do painel de propriedades.
//!
//! Sao deliberadamente pequenos e nao-genericos: as escolhas viajam por indice
//! e o chamador faz o mapeamento para o enum do modelo. Um `Select<T>` generico
//! renderizaria igual e custaria bem mais atrito com o sistema de props do Leptos.

use leptos::prelude::*;

/// Rotulo + controle.
#[component]
pub fn Field(#[prop(into)] label: String, children: Children) -> impl IntoView {
    view! {
        <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">{label}</span>
            {children()}
        </label>
    }
}

const INPUT: &str = "h-8 w-full rounded-md border border-input bg-background px-2.5 text-sm \
                     outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50";

#[component]
pub fn TextInput(
    #[prop(into)] label: String,
    #[prop(into)] value: String,
    #[prop(into, optional)] placeholder: String,
    on_input: impl Fn(String) + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <Field label=label>
            <input
                class=INPUT
                prop:value=value
                placeholder=placeholder
                on:change=move |ev| on_input(event_target_value(&ev))
            />
        </Field>
    }
}

/// Escolha entre poucas opcoes, como botoes segmentados.
#[component]
pub fn Choice(
    #[prop(into)] label: String,
    options: Vec<&'static str>,
    selected: usize,
    on_select: impl Fn(usize) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <Field label=label>
            <div class="flex flex-wrap gap-1 rounded-md border border-input p-0.5">
                {options
                    .into_iter()
                    .enumerate()
                    .map(|(i, opt)| {
                        let active = i == selected;
                        view! {
                            <button
                                type="button"
                                class=format!(
                                    "flex-1 rounded px-2 py-1 text-xs font-medium whitespace-nowrap transition-colors {}",
                                    if active {
                                        "bg-primary text-primary-foreground"
                                    } else {
                                        "text-muted-foreground hover:bg-accent"
                                    },
                                )
                                on:click=move |_| on_select(i)
                            >
                                {opt}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </Field>
    }
}

#[component]
pub fn Toggle(
    #[prop(into)] label: String,
    value: bool,
    on_toggle: impl Fn(bool) + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <label class="flex cursor-pointer items-center justify-between gap-3 py-1">
            <span class="text-xs font-medium text-muted-foreground">{label}</span>
            <input
                type="checkbox"
                class="size-4 accent-[var(--color-primary)]"
                prop:checked=value
                on:change=move |ev| on_toggle(event_target_checked(&ev))
            />
        </label>
    }
}

#[component]
pub fn Slider(
    #[prop(into)] label: String,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    #[prop(into, optional)] suffix: String,
    on_input: impl Fn(f32) + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <Field label=format!("{label}  ·  {value:.2}{suffix}")>
            <input
                type="range"
                class="w-full accent-[var(--color-primary)]"
                min=min.to_string()
                max=max.to_string()
                step=step.to_string()
                prop:value=value.to_string()
                on:input=move |ev| {
                    if let Ok(v) = event_target_value(&ev).parse::<f32>() {
                        on_input(v);
                    }
                }
            />
        </Field>
    }
}

/// Cabecalho de um grupo de campos.
#[component]
pub fn Group(#[prop(into)] title: String, children: Children) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-3 border-t border-border pt-4 first:border-0 first:pt-0">
            <h3 class="text-xs font-semibold tracking-wide uppercase">{title}</h3>
            {children()}
        </section>
    }
}

/// Barra de acoes de um item de lista: subir, descer, remover.
#[component]
pub fn ItemActions(
    #[prop(into)] title: String,
    on_up: impl Fn() + Send + Sync + 'static,
    on_down: impl Fn() + Send + Sync + 'static,
    on_remove: impl Fn() + Send + Sync + 'static,
) -> impl IntoView {
    let btn = "grid size-6 place-items-center rounded text-xs text-muted-foreground \
               transition-colors hover:bg-accent hover:text-foreground";
    view! {
        <div class="flex items-center justify-between gap-2">
            <span class="truncate text-xs font-medium">{title}</span>
            <div class="flex shrink-0 items-center gap-0.5">
                <button type="button" class=btn title="Subir" on:click=move |_| on_up()>
                    "↑"
                </button>
                <button type="button" class=btn title="Descer" on:click=move |_| on_down()>
                    "↓"
                </button>
                <button
                    type="button"
                    class=format!("{btn} hover:bg-destructive hover:text-destructive-foreground")
                    title="Remover"
                    on:click=move |_| on_remove()
                >
                    "✕"
                </button>
            </div>
        </div>
    }
}

/// Botao de "adicionar item" ao fim de uma lista.
#[component]
pub fn AddButton(#[prop(into)] label: String, on_click: impl Fn() + Send + Sync + 'static) -> impl IntoView {
    view! {
        <button
            type="button"
            class="h-8 rounded-md border border-dashed border-input text-xs font-medium text-muted-foreground transition-colors hover:border-primary/50 hover:text-foreground"
            on:click=move |_| on_click()
        >
            {label}
        </button>
    }
}
