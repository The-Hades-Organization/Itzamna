use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{CellMark, ComparisonProps as ComparisonData, IconName};

use crate::editable::Text;
use crate::icon::{Close, Dash, Icon};
use crate::ui::{Container, Section, SectionHeading, Table};

#[component]
pub fn Comparison(block: BlockId, props: ComparisonData) -> impl IntoView {
    let ComparisonData { eyebrow, title, subtitle, columns, highlight, rows, note } = props;
    let n = columns.len();

    view! {
        <Section id="comparativo" class="bg-background py-20">
            <Container class="flex flex-col gap-10">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <Table>
                    <thead>
                        <tr class="border-b border-border">
                            // A primeira coluna nao tem cabecalho: e' o nome da
                            // linha, nao uma das alternativas comparadas.
                            <th class="px-4 py-3 text-left font-medium"></th>
                            {columns
                                .into_iter()
                                .enumerate()
                                .map(|(c, name)| {
                                    view! {
                                        <th class=format!(
                                            "px-4 py-3 text-center font-medium {}",
                                            if c == highlight { "bg-primary/5 text-primary" } else { "" },
                                        )>
                                            <Text
                                                block=block
                                                path=format!("columns.{c}")
                                                value=name
                                            />
                                        </th>
                                    }
                                })
                                .collect_view()}
                        </tr>
                    </thead>
                    <tbody>
                        {rows
                            .into_iter()
                            .enumerate()
                            .map(|(r, row)| {
                                view! {
                                    <tr class="border-b border-border last:border-0">
                                        <td class="px-4 py-3 text-left text-pretty">
                                            <Text
                                                block=block
                                                path=format!("rows.{r}.label")
                                                value=row.label
                                            />
                                        </td>
                                        // Uma celula por coluna declarada, mesmo
                                        // que a linha tenha menos: o cabecalho e o
                                        // corpo sao editados separadamente e podem
                                        // ficar temporariamente dessincronizados.
                                        {(0..n)
                                            .map(|c| {
                                                let cell = row.cells.get(c).cloned();
                                                view! {
                                                    <td class=format!(
                                                        "px-4 py-3 text-center {}",
                                                        if c == highlight { "bg-primary/5" } else { "" },
                                                    )>
                                                        {cell
                                                            .map(|cell| match cell.mark {
                                                                CellMark::Yes => {
                                                                    view! {
                                                                        <Icon
                                                                            name=IconName::Check
                                                                            class="mx-auto size-5 text-primary"
                                                                        />
                                                                    }
                                                                        .into_any()
                                                                }
                                                                CellMark::No => {
                                                                    view! {
                                                                        <Close class="mx-auto size-5 text-muted-foreground/60" />
                                                                    }
                                                                        .into_any()
                                                                }
                                                                CellMark::Partial => {
                                                                    view! {
                                                                        <Dash class="mx-auto size-5 text-muted-foreground" />
                                                                    }
                                                                        .into_any()
                                                                }
                                                                CellMark::Text => {
                                                                    view! {
                                                                        <span class="text-sm text-muted-foreground">
                                                                            <Text
                                                                                block=block
                                                                                path=format!("rows.{r}.cells.{c}.text")
                                                                                value=cell.text
                                                                            />
                                                                        </span>
                                                                    }
                                                                        .into_any()
                                                                }
                                                            })}
                                                    </td>
                                                }
                                            })
                                            .collect_view()}
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </Table>
                {(!note.is_empty())
                    .then(|| {
                        view! {
                            <p class="text-center text-xs text-muted-foreground">
                                <Text block=block path="note" value=note />
                            </p>
                        }
                    })}
            </Container>
        </Section>
    }
}
