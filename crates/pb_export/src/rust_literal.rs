//! Writes Rust literals from the model.
//!
//! The exported project has to contain *code*, prop structs spelled out that a
//! person can read and edit, and not a JSON blob deserialized at runtime. Each type
//! of the model knows how to write itself as a Rust literal.
//!
//! The types come out prefixed with `model::` because the generated file imports
//! `pb_model::blocks as model`: without the prefix, the model's `HeroProps` would
//! collide with the `HeroProps` that Leptos' `#[component]` generates for `Hero`.
//!
//! String escaping comes from the `Debug` of `str`, which already produces exactly a
//! valid Rust literal; and the tests run the whole result through `syn::parse_file`,
//! so a malformed literal breaks the builder's build, not the user's.

use pb_model::blocks::*;
use pb_model::{FontChoice, Oklch, Theme};

/// Accumulates code with indentation.
pub struct Writer {
    out: String,
    indent: usize,
}

impl Writer {
    pub fn new(indent: usize) -> Self {
        Self {
            out: String::new(),
            indent,
        }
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

    /// Opens a struct literal: `Name {`.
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

    /// Writes `name: value,` on its own line.
    pub fn field(&mut self, name: &str, value: &impl Rust) {
        self.pad();
        self.out.push_str(name);
        self.out.push_str(": ");
        value.rust(self);
        self.out.push_str(",\n");
    }
}

/// A value that knows how to write itself as a Rust literal.
pub trait Rust {
    fn rust(&self, w: &mut Writer);
}

impl Rust for String {
    fn rust(&self, w: &mut Writer) {
        // The `Debug` of `str` is already a valid Rust literal, correctly escaped.
        w.push(&format!("{self:?}.into()"));
    }
}

impl Rust for bool {
    fn rust(&self, w: &mut Writer) {
        w.push(if *self { "true" } else { "false" });
    }
}

impl Rust for usize {
    fn rust(&self, w: &mut Writer) {
        w.push(&self.to_string());
    }
}

impl Rust for u8 {
    fn rust(&self, w: &mut Writer) {
        w.push(&self.to_string());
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

/// Enums without data: `Type::Variant`.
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

/// Structs with public fields, in declaration order.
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
rust_enum!(HeroVariant {
    Centered,
    Split,
    WithEyebrow
});
rust_enum!(CtaVariant { Band, Card });
rust_enum!(FooterVariant { Columns, Minimal });
rust_enum!(FaqVariant { Plain, Card });
rust_enum!(CellMark {
    Yes,
    No,
    Partial,
    Text
});
rust_enum!(StepsOrientation {
    Vertical,
    Horizontal
});
rust_enum!(ImageSide { Left, Right });
rust_enum!(Ratio {
    Square,
    Video,
    Portrait
});
rust_enum!(NewsletterVariant { Band, Card });
rust_enum!(FieldKind {
    Text,
    Email,
    Phone,
    LongText
});
rust_enum!(TestimonialsVariant { Grid, Single });
rust_enum!(SocialNetwork {
    Linkedin,
    Github,
    X,
    Instagram,
    Website
});
rust_enum!(FontChoice {
    System,
    Inter,
    Serif,
    Mono
});
rust_enum!(IconName {
    Check,
    Shield,
    Heart,
    Zap,
    Star,
    Clock,
    Users,
    MessageCircle,
    TrendingUp,
    Sparkles,
    Bell,
    Mail,
    Lock,
    Rocket,
    Target,
    ThumbsUp,
});

rust_struct!(Link { label, href });
rust_struct!(Oklch { l, c, h });
rust_struct!(Theme {
    primary,
    neutral_hue,
    radius_rem,
    font,
    dark
});
rust_struct!(NavbarProps {
    variant,
    brand,
    logo_url,
    links,
    cta,
    sticky
});
rust_struct!(HeroProps {
    variant,
    eyebrow,
    title,
    subtitle,
    primary_cta,
    secondary_cta,
    image_url,
    align
});
rust_struct!(FeatureItem {
    icon,
    title,
    description
});
rust_struct!(FeaturesProps {
    eyebrow,
    title,
    subtitle,
    columns,
    items
});
rust_struct!(CtaProps {
    variant,
    title,
    subtitle,
    primary_cta,
    secondary_cta
});
rust_struct!(FooterColumn { title, links });
rust_struct!(FooterProps {
    variant,
    brand,
    tagline,
    columns,
    copyright
});
rust_struct!(FaqItem { question, answer });
rust_struct!(FaqProps {
    variant,
    eyebrow,
    title,
    subtitle,
    items
});
rust_struct!(ChecklistProps {
    eyebrow,
    title,
    subtitle,
    icon,
    columns,
    items
});
rust_struct!(StatItem { value, label });
rust_struct!(StatsProps {
    title,
    subtitle,
    columns,
    items
});
rust_struct!(RichTextProps {
    title,
    paragraphs,
    align
});

rust_struct!(ComparisonCell { mark, text });
rust_struct!(ComparisonRow { label, cells });
rust_struct!(ComparisonProps {
    eyebrow,
    title,
    subtitle,
    columns,
    highlight,
    rows,
    note
});
rust_struct!(FeatureTab {
    label,
    title,
    description,
    bullets,
    image_url
});
rust_struct!(FeatureTabsProps {
    eyebrow,
    title,
    subtitle,
    tabs
});
rust_struct!(StepItem { title, description });
rust_struct!(StepsProps {
    eyebrow,
    title,
    subtitle,
    orientation,
    items
});
rust_struct!(SplitContentProps {
    eyebrow,
    title,
    paragraphs,
    bullets,
    image_url,
    image_alt,
    image_side,
    ratio,
    cta
});
rust_struct!(QuoteProps {
    quote,
    author,
    role,
    avatar_url
});

rust_struct!(PricingPlan {
    name,
    price,
    period,
    description,
    features,
    cta,
    highlight,
    badge
});
rust_struct!(PricingProps {
    eyebrow,
    title,
    subtitle,
    plans,
    note
});
rust_struct!(NewsletterProps {
    variant,
    title,
    subtitle,
    placeholder,
    button_label,
    note
});
rust_struct!(FormField {
    label,
    placeholder,
    kind,
    required
});
rust_struct!(ContactFormProps {
    eyebrow,
    title,
    subtitle,
    fields,
    button_label,
    note
});

rust_struct!(Testimonial {
    quote,
    name,
    role,
    avatar_url,
    rating
});
rust_struct!(TestimonialsProps {
    variant,
    eyebrow,
    title,
    subtitle,
    columns,
    items
});
rust_struct!(LogoItem { alt, image_url });
rust_struct!(LogoCloudProps {
    title,
    grayscale,
    items
});
rust_struct!(SocialLink { network, href });
rust_struct!(TeamMember {
    name,
    role,
    bio,
    photo_url,
    socials
});
rust_struct!(TeamProps {
    eyebrow,
    title,
    subtitle,
    columns,
    members
});

rust_struct!(GalleryItem {
    image_url,
    alt,
    caption
});
rust_struct!(GalleryProps {
    eyebrow,
    title,
    subtitle,
    columns,
    ratio,
    items
});
rust_struct!(VideoProps {
    eyebrow,
    title,
    subtitle,
    embed_url,
    thumbnail_url,
    ratio,
    caption
});
