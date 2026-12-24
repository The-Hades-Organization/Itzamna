//! Addressing of text fields by path.
//!
//! Inline editing on the canvas needs to say "the user changed *this* text"
//! without the editor knowing the shape of each block. The contract is a string
//! path — `"title"`, `"items.2.question"`, `"columns.0.links.1.label"` — that the
//! block emits when rendering and the model resolves here.

use crate::blocks::*;

/// Splits the first segment from the rest of the path.
fn split(path: &str) -> (&str, Option<&str>) {
    match path.split_once('.') {
        Some((head, rest)) => (head, Some(rest)),
        None => (path, None),
    }
}

/// Resolves `head` as an index into `items` and delegates the rest to `f`.
fn at<T, R>(
    items: &mut [T],
    head: &str,
    rest: Option<&str>,
    f: impl FnOnce(&mut T, &str) -> R,
) -> Option<R> {
    let index: usize = head.parse().ok()?;
    let rest = rest?;
    let item = items.get_mut(index)?;
    Some(f(item, rest))
}

fn at_ref<'a, T, R>(
    items: &'a [T],
    head: &str,
    rest: Option<&str>,
    f: impl FnOnce(&'a T, &str) -> R,
) -> Option<R> {
    let index: usize = head.parse().ok()?;
    let rest = rest?;
    let item = items.get(index)?;
    Some(f(item, rest))
}

/// A list of loose texts, addressed by index alone: `"bullets.2"`.
fn str_at(items: &mut [String], rest: &str, value: String) -> bool {
    let (i, _) = split(rest);
    i.parse::<usize>()
        .ok()
        .and_then(|i| items.get_mut(i))
        .map(|slot| set(slot, value))
        .unwrap_or(false)
}

fn str_at_ref<'a>(items: &'a [String], rest: &str) -> Option<&'a str> {
    let (i, _) = split(rest);
    i.parse::<usize>()
        .ok()
        .and_then(|i| items.get(i))
        .map(String::as_str)
}

fn link_set(link: &mut Link, path: &str, value: String) -> bool {
    match path {
        "label" => {
            link.label = value;
            true
        }
        "href" => {
            link.href = value;
            true
        }
        _ => false,
    }
}

fn link_get<'a>(link: &'a Link, path: &str) -> Option<&'a str> {
    match path {
        "label" => Some(&link.label),
        "href" => Some(&link.href),
        _ => None,
    }
}

impl BlockProps {
    /// Writes `value` to the text field at `path`.
    ///
    /// Returns `false` if the path does not exist in this block — which happens
    /// legitimately when the block's type changes while an inline edit was open,
    /// and that is why it is a return value and not a panic.
    pub fn set_text(&mut self, path: &str, value: String) -> bool {
        let (head, rest) = split(path);
        match self {
            Self::Navbar(p) => match (head, rest) {
                ("brand", None) => set(&mut p.brand, value),
                ("cta", Some(r)) => link_set(&mut p.cta, r, value),
                ("links", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.links, i, r, |l, r| link_set(l, r, value)).unwrap_or(false)
                }
                _ => false,
            },
            Self::Hero(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("primary_cta", Some(r)) => link_set(&mut p.primary_cta, r, value),
                ("secondary_cta", Some(r)) => p
                    .secondary_cta
                    .as_mut()
                    .is_some_and(|l| link_set(l, r, value)),
                _ => false,
            },
            Self::Features(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.items, i, r, |item, r| match r {
                        "title" => set(&mut item.title, value),
                        "description" => set(&mut item.description, value),
                        _ => false,
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::Cta(p) => match (head, rest) {
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("primary_cta", Some(r)) => link_set(&mut p.primary_cta, r, value),
                ("secondary_cta", Some(r)) => p
                    .secondary_cta
                    .as_mut()
                    .is_some_and(|l| link_set(l, r, value)),
                _ => false,
            },
            Self::Footer(p) => match (head, rest) {
                ("brand", None) => set(&mut p.brand, value),
                ("tagline", None) => set(&mut p.tagline, value),
                ("copyright", None) => set(&mut p.copyright, value),
                ("columns", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.columns, i, r, |col, r| {
                        let (head, rest) = split(r);
                        match (head, rest) {
                            ("title", None) => set(&mut col.title, value),
                            ("links", Some(r)) => {
                                let (i, r) = split(r);
                                at(&mut col.links, i, r, |l, r| link_set(l, r, value))
                                    .unwrap_or(false)
                            }
                            _ => false,
                        }
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::Faq(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.items, i, r, |item, r| match r {
                        "question" => set(&mut item.question, value),
                        "answer" => set(&mut item.answer, value),
                        _ => false,
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::Checklist(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("items", Some(r)) => str_at(&mut p.items, r, value),
                _ => false,
            },
            Self::Stats(p) => match (head, rest) {
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.items, i, r, |item, r| match r {
                        "value" => set(&mut item.value, value),
                        "label" => set(&mut item.label, value),
                        _ => false,
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::RichText(p) => match (head, rest) {
                ("title", None) => set(&mut p.title, value),
                ("paragraphs", Some(r)) => str_at(&mut p.paragraphs, r, value),
                _ => false,
            },
            Self::Comparison(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("note", None) => set(&mut p.note, value),
                ("columns", Some(r)) => str_at(&mut p.columns, r, value),
                ("rows", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.rows, i, r, |row, r| {
                        let (head, rest) = split(r);
                        match (head, rest) {
                            ("label", None) => set(&mut row.label, value),
                            ("cells", Some(r)) => {
                                let (j, r) = split(r);
                                at(&mut row.cells, j, r, |cell, r| match r {
                                    "text" => set(&mut cell.text, value),
                                    _ => false,
                                })
                                .unwrap_or(false)
                            }
                            _ => false,
                        }
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::FeatureTabs(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("tabs", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.tabs, i, r, |tab, r| {
                        let (head, rest) = split(r);
                        match (head, rest) {
                            ("label", None) => set(&mut tab.label, value),
                            ("title", None) => set(&mut tab.title, value),
                            ("description", None) => set(&mut tab.description, value),
                            ("bullets", Some(r)) => str_at(&mut tab.bullets, r, value),
                            _ => false,
                        }
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::Steps(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.items, i, r, |item, r| match r {
                        "title" => set(&mut item.title, value),
                        "description" => set(&mut item.description, value),
                        _ => false,
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::SplitContent(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("paragraphs", Some(r)) => str_at(&mut p.paragraphs, r, value),
                ("bullets", Some(r)) => str_at(&mut p.bullets, r, value),
                ("cta", Some(r)) => p.cta.as_mut().is_some_and(|l| link_set(l, r, value)),
                _ => false,
            },
            Self::Quote(p) => match (head, rest) {
                ("quote", None) => set(&mut p.quote, value),
                ("author", None) => set(&mut p.author, value),
                ("role", None) => set(&mut p.role, value),
                _ => false,
            },
            Self::Pricing(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("note", None) => set(&mut p.note, value),
                ("plans", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.plans, i, r, |plan, r| {
                        let (head, rest) = split(r);
                        match (head, rest) {
                            ("name", None) => set(&mut plan.name, value),
                            ("price", None) => set(&mut plan.price, value),
                            ("period", None) => set(&mut plan.period, value),
                            ("description", None) => set(&mut plan.description, value),
                            ("badge", None) => set(&mut plan.badge, value),
                            ("features", Some(r)) => str_at(&mut plan.features, r, value),
                            ("cta", Some(r)) => link_set(&mut plan.cta, r, value),
                            _ => false,
                        }
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::Newsletter(p) => match (head, rest) {
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("placeholder", None) => set(&mut p.placeholder, value),
                ("button_label", None) => set(&mut p.button_label, value),
                ("note", None) => set(&mut p.note, value),
                _ => false,
            },
            Self::ContactForm(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("button_label", None) => set(&mut p.button_label, value),
                ("note", None) => set(&mut p.note, value),
                ("fields", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.fields, i, r, |field, r| match r {
                        "label" => set(&mut field.label, value),
                        "placeholder" => set(&mut field.placeholder, value),
                        _ => false,
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::Testimonials(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.items, i, r, |item, r| match r {
                        "quote" => set(&mut item.quote, value),
                        "name" => set(&mut item.name, value),
                        "role" => set(&mut item.role, value),
                        _ => false,
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::LogoCloud(p) => match (head, rest) {
                ("title", None) => set(&mut p.title, value),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.items, i, r, |item, r| match r {
                        "alt" => set(&mut item.alt, value),
                        _ => false,
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::Team(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("members", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.members, i, r, |m, r| match r {
                        "name" => set(&mut m.name, value),
                        "role" => set(&mut m.role, value),
                        "bio" => set(&mut m.bio, value),
                        _ => false,
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::Gallery(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at(&mut p.items, i, r, |item, r| match r {
                        "caption" => set(&mut item.caption, value),
                        "alt" => set(&mut item.alt, value),
                        _ => false,
                    })
                    .unwrap_or(false)
                }
                _ => false,
            },
            Self::Video(p) => match (head, rest) {
                ("eyebrow", None) => set(&mut p.eyebrow, value),
                ("title", None) => set(&mut p.title, value),
                ("subtitle", None) => set(&mut p.subtitle, value),
                ("caption", None) => set(&mut p.caption, value),
                _ => false,
            },
        }
    }

    /// Reads the text field at `path`. Mirrors [`BlockProps::set_text`].
    pub fn get_text(&self, path: &str) -> Option<&str> {
        let (head, rest) = split(path);
        match self {
            Self::Navbar(p) => match (head, rest) {
                ("brand", None) => Some(&p.brand),
                ("cta", Some(r)) => link_get(&p.cta, r),
                ("links", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.links, i, r, link_get).flatten()
                }
                _ => None,
            },
            Self::Hero(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("primary_cta", Some(r)) => link_get(&p.primary_cta, r),
                ("secondary_cta", Some(r)) => p.secondary_cta.as_ref().and_then(|l| link_get(l, r)),
                _ => None,
            },
            Self::Features(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.items, i, r, |item, r| match r {
                        "title" => Some(item.title.as_str()),
                        "description" => Some(item.description.as_str()),
                        _ => None,
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::Cta(p) => match (head, rest) {
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("primary_cta", Some(r)) => link_get(&p.primary_cta, r),
                ("secondary_cta", Some(r)) => p.secondary_cta.as_ref().and_then(|l| link_get(l, r)),
                _ => None,
            },
            Self::Footer(p) => match (head, rest) {
                ("brand", None) => Some(&p.brand),
                ("tagline", None) => Some(&p.tagline),
                ("copyright", None) => Some(&p.copyright),
                ("columns", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.columns, i, r, |col, r| {
                        let (head, rest) = split(r);
                        match (head, rest) {
                            ("title", None) => Some(col.title.as_str()),
                            ("links", Some(r)) => {
                                let (i, r) = split(r);
                                at_ref(&col.links, i, r, link_get).flatten()
                            }
                            _ => None,
                        }
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::Faq(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.items, i, r, |item, r| match r {
                        "question" => Some(item.question.as_str()),
                        "answer" => Some(item.answer.as_str()),
                        _ => None,
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::Checklist(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("items", Some(r)) => str_at_ref(&p.items, r),
                _ => None,
            },
            Self::Stats(p) => match (head, rest) {
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.items, i, r, |item, r| match r {
                        "value" => Some(item.value.as_str()),
                        "label" => Some(item.label.as_str()),
                        _ => None,
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::RichText(p) => match (head, rest) {
                ("title", None) => Some(&p.title),
                ("paragraphs", Some(r)) => str_at_ref(&p.paragraphs, r),
                _ => None,
            },
            Self::Comparison(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("note", None) => Some(&p.note),
                ("columns", Some(r)) => str_at_ref(&p.columns, r),
                ("rows", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.rows, i, r, |row, r| {
                        let (head, rest) = split(r);
                        match (head, rest) {
                            ("label", None) => Some(row.label.as_str()),
                            ("cells", Some(r)) => {
                                let (j, r) = split(r);
                                at_ref(&row.cells, j, r, |cell, r| match r {
                                    "text" => Some(cell.text.as_str()),
                                    _ => None,
                                })
                                .flatten()
                            }
                            _ => None,
                        }
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::FeatureTabs(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("tabs", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.tabs, i, r, |tab, r| {
                        let (head, rest) = split(r);
                        match (head, rest) {
                            ("label", None) => Some(tab.label.as_str()),
                            ("title", None) => Some(tab.title.as_str()),
                            ("description", None) => Some(tab.description.as_str()),
                            ("bullets", Some(r)) => str_at_ref(&tab.bullets, r),
                            _ => None,
                        }
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::Steps(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.items, i, r, |item, r| match r {
                        "title" => Some(item.title.as_str()),
                        "description" => Some(item.description.as_str()),
                        _ => None,
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::SplitContent(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("paragraphs", Some(r)) => str_at_ref(&p.paragraphs, r),
                ("bullets", Some(r)) => str_at_ref(&p.bullets, r),
                ("cta", Some(r)) => p.cta.as_ref().and_then(|l| link_get(l, r)),
                _ => None,
            },
            Self::Quote(p) => match (head, rest) {
                ("quote", None) => Some(&p.quote),
                ("author", None) => Some(&p.author),
                ("role", None) => Some(&p.role),
                _ => None,
            },
            Self::Pricing(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("note", None) => Some(&p.note),
                ("plans", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.plans, i, r, |plan, r| {
                        let (head, rest) = split(r);
                        match (head, rest) {
                            ("name", None) => Some(plan.name.as_str()),
                            ("price", None) => Some(plan.price.as_str()),
                            ("period", None) => Some(plan.period.as_str()),
                            ("description", None) => Some(plan.description.as_str()),
                            ("badge", None) => Some(plan.badge.as_str()),
                            ("features", Some(r)) => str_at_ref(&plan.features, r),
                            ("cta", Some(r)) => link_get(&plan.cta, r),
                            _ => None,
                        }
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::Newsletter(p) => match (head, rest) {
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("placeholder", None) => Some(&p.placeholder),
                ("button_label", None) => Some(&p.button_label),
                ("note", None) => Some(&p.note),
                _ => None,
            },
            Self::ContactForm(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("button_label", None) => Some(&p.button_label),
                ("note", None) => Some(&p.note),
                ("fields", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.fields, i, r, |field, r| match r {
                        "label" => Some(field.label.as_str()),
                        "placeholder" => Some(field.placeholder.as_str()),
                        _ => None,
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::Testimonials(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.items, i, r, |item, r| match r {
                        "quote" => Some(item.quote.as_str()),
                        "name" => Some(item.name.as_str()),
                        "role" => Some(item.role.as_str()),
                        _ => None,
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::LogoCloud(p) => match (head, rest) {
                ("title", None) => Some(&p.title),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.items, i, r, |item, r| match r {
                        "alt" => Some(item.alt.as_str()),
                        _ => None,
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::Team(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("members", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.members, i, r, |m, r| match r {
                        "name" => Some(m.name.as_str()),
                        "role" => Some(m.role.as_str()),
                        "bio" => Some(m.bio.as_str()),
                        _ => None,
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::Gallery(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("items", Some(r)) => {
                    let (i, r) = split(r);
                    at_ref(&p.items, i, r, |item, r| match r {
                        "caption" => Some(item.caption.as_str()),
                        "alt" => Some(item.alt.as_str()),
                        _ => None,
                    })
                    .flatten()
                }
                _ => None,
            },
            Self::Video(p) => match (head, rest) {
                ("eyebrow", None) => Some(&p.eyebrow),
                ("title", None) => Some(&p.title),
                ("subtitle", None) => Some(&p.subtitle),
                ("caption", None) => Some(&p.caption),
                _ => None,
            },
        }
    }
}

fn set(slot: &mut String, value: String) -> bool {
    *slot = value;
    true
}
