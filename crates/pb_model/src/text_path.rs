//! Enderecamento de campos de texto por caminho.
//!
//! A edicao inline no canvas precisa dizer "o usuario mudou *este* texto" sem
//! que o editor conheca o formato de cada bloco. O contrato e' um caminho em
//! string — `"title"`, `"items.2.question"`, `"columns.0.links.1.label"` — que
//! o bloco emite ao renderizar e o modelo resolve aqui.

use crate::blocks::*;

/// Separa o primeiro segmento do resto do caminho.
fn split(path: &str) -> (&str, Option<&str>) {
    match path.split_once('.') {
        Some((head, rest)) => (head, Some(rest)),
        None => (path, None),
    }
}

/// Resolve `head` como indice de `items` e delega o resto para `f`.
fn at<T, R>(items: &mut [T], head: &str, rest: Option<&str>, f: impl FnOnce(&mut T, &str) -> R) -> Option<R> {
    let index: usize = head.parse().ok()?;
    let rest = rest?;
    let item = items.get_mut(index)?;
    Some(f(item, rest))
}

fn at_ref<'a, T, R>(items: &'a [T], head: &str, rest: Option<&str>, f: impl FnOnce(&'a T, &str) -> R) -> Option<R> {
    let index: usize = head.parse().ok()?;
    let rest = rest?;
    let item = items.get(index)?;
    Some(f(item, rest))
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
    /// Escreve `value` no campo de texto em `path`.
    ///
    /// Devolve `false` se o caminho nao existe neste bloco — o que acontece
    /// legitimamente quando o tipo do bloco muda enquanto uma edicao inline
    /// estava aberta, e por isso e' um retorno e nao um panic.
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
                ("secondary_cta", Some(r)) => {
                    p.secondary_cta.as_mut().is_some_and(|l| link_set(l, r, value))
                }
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
                ("secondary_cta", Some(r)) => {
                    p.secondary_cta.as_mut().is_some_and(|l| link_set(l, r, value))
                }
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
                ("items", Some(r)) => {
                    let (i, _) = split(r);
                    i.parse::<usize>()
                        .ok()
                        .and_then(|i| p.items.get_mut(i))
                        .map(|item| set(item, value))
                        .unwrap_or(false)
                }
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
                ("paragraphs", Some(r)) => {
                    let (i, _) = split(r);
                    i.parse::<usize>()
                        .ok()
                        .and_then(|i| p.paragraphs.get_mut(i))
                        .map(|para| set(para, value))
                        .unwrap_or(false)
                }
                _ => false,
            },
        }
    }

    /// Le o campo de texto em `path`. Espelha [`BlockProps::set_text`].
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
                ("items", Some(r)) => {
                    let (i, _) = split(r);
                    i.parse::<usize>().ok().and_then(|i| p.items.get(i)).map(String::as_str)
                }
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
                ("paragraphs", Some(r)) => {
                    let (i, _) = split(r);
                    i.parse::<usize>().ok().and_then(|i| p.paragraphs.get(i)).map(String::as_str)
                }
                _ => None,
            },
        }
    }
}

fn set(slot: &mut String, value: String) -> bool {
    *slot = value;
    true
}
