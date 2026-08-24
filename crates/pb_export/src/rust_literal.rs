//! Emissao de literais Rust a partir do modelo.
//!
//! O projeto exportado precisa conter *codigo* — structs de props escritas por
//! extenso, que a pessoa possa ler e editar — e nao um blob JSON desserializado
//! em runtime. Cada tipo do modelo sabe se escrever como um literal Rust.
//!
//! Os tipos saem prefixados com `model::` porque o arquivo gerado importa
//! `pb_model::blocks as model`: sem o prefixo, `HeroProps` do modelo colidiria
//! com o `HeroProps` que o `#[component]` do Leptos gera para o bloco `Hero`.
//!
//! O escape de strings sai do `Debug` de `str`, que ja' produz exatamente um
//! literal Rust valido; e o resultado inteiro passa por `syn::parse_file` nos
//! testes, entao um literal malformado quebra o build do builder, e nao o do
//! usuario.

use pb_model::blocks::*;
use pb_model::{FontChoice, Oklch, Theme};

/// Acumula codigo com indentacao.
pub struct Writer {
    out: String,
    indent: usize,
}

impl Writer {
    pub fn new(indent: usize) -> Self {
        Self { out: String::new(), indent }
    }

    pub fn finish(self) -> String {
        self.out
    }

    fn pad(&mut self) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
    }

    pub fn push(&mut self, s: &str) {
        self.out.push_str(s);
    }

    /// Abre um literal de struct: `Nome {`.
    pub fn open(&mut self, name: &str) {
        self.out.push_str(name);
        self.out.push_str(" {\n");
        self.indent += 1;
    }

    pub fn close(&mut self) {
        self.indent -= 1;
        self.pad();
        self.out.push('}');
    }

    /// Escreve `nome: valor,` numa linha propria.
    pub fn field(&mut self, name: &str, value: &impl Rust) {
        self.pad();
        self.out.push_str(name);
        self.out.push_str(": ");
        value.rust(self);
        self.out.push_str(",\n");
    }
}

/// Um valor que sabe se escrever como literal Rust.
pub trait Rust {
    fn rust(&self, w: &mut Writer);
}

impl Rust for String {
    fn rust(&self, w: &mut Writer) {
        // O Debug de `str` ja' e' um literal Rust valido, com escapes corretos.
        w.push(&format!("{self:?}.into()"));
    }
}

impl Rust for bool {
    fn rust(&self, w: &mut Writer) {
        w.push(if *self { "true" } else { "false" });
    }
}

impl Rust for f32 {
    fn rust(&self, w: &mut Writer) {
        w.push(&format!("{self:?}"));
    }
}

impl<T: Rust> Rust for Option<T> {
    fn rust(&self, w: &mut Writer) {
        match self {
            None => w.push("None"),
            Some(v) => {
                w.push("Some(");
                v.rust(w);
                w.push(")");
            }
        }
    }
}

impl<T: Rust> Rust for Vec<T> {
    fn rust(&self, w: &mut Writer) {
        if self.is_empty() {
            w.push("Vec::new()");
            return;
        }
        w.push("vec![\n");
        w.indent += 1;
        for item in self {
            w.pad();
            item.rust(w);
            w.push(",\n");
        }
        w.indent -= 1;
        w.pad();
        w.push("]");
    }
}

/// Enums sem dados: `Tipo::Variante`.
macro_rules! rust_enum {
    ($ty:ident { $($variant:ident),* $(,)? }) => {
        impl Rust for $ty {
            fn rust(&self, w: &mut Writer) {
                w.push(match self {
                    $(
                        $ty::$variant => concat!(
                            "model::", stringify!($ty), "::", stringify!($variant)
                        )
                    ),*
                });
            }
        }
    };
}

/// Structs com campos publicos, na ordem de declaracao.
macro_rules! rust_struct {
    ($ty:ident { $($field:ident),* $(,)? }) => {
        impl Rust for $ty {
            fn rust(&self, w: &mut Writer) {
                w.open(concat!("model::", stringify!($ty)));
                $( w.field(stringify!($field), &self.$field); )*
                w.close();
            }
        }
    };
}

rust_enum!(Align { Left, Center });
rust_enum!(Columns { Two, Three, Four });
rust_enum!(ChecklistColumns { One, Two });
rust_enum!(NavbarVariant { Simple, WithCta });
rust_enum!(HeroVariant { Centered, Split, WithEyebrow });
rust_enum!(CtaVariant { Band, Card });
rust_enum!(FooterVariant { Columns, Minimal });
rust_enum!(FaqVariant { Plain, Card });
rust_enum!(FontChoice { System, Inter, Serif, Mono });
rust_enum!(IconName {
    Check, Shield, Heart, Zap, Star, Clock, Users, MessageCircle,
    TrendingUp, Sparkles, Bell, Mail, Lock, Rocket, Target, ThumbsUp,
});

rust_struct!(Link { label, href });
rust_struct!(Oklch { l, c, h });
rust_struct!(Theme { primary, neutral_hue, radius_rem, font, dark });
rust_struct!(NavbarProps { variant, brand, logo_url, links, cta, sticky });
rust_struct!(HeroProps {
    variant, eyebrow, title, subtitle, primary_cta, secondary_cta, image_url, align
});
rust_struct!(FeatureItem { icon, title, description });
rust_struct!(FeaturesProps { eyebrow, title, subtitle, columns, items });
rust_struct!(CtaProps { variant, title, subtitle, primary_cta, secondary_cta });
rust_struct!(FooterColumn { title, links });
rust_struct!(FooterProps { variant, brand, tagline, columns, copyright });
rust_struct!(FaqItem { question, answer });
rust_struct!(FaqProps { variant, eyebrow, title, subtitle, items });
rust_struct!(ChecklistProps { eyebrow, title, subtitle, icon, columns, items });
rust_struct!(StatItem { value, label });
rust_struct!(StatsProps { title, subtitle, columns, items });
rust_struct!(RichTextProps { title, paragraphs, align });
