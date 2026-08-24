//! Blocos essenciais: navbar, hero, features, CTA e footer.

use serde::{Deserialize, Serialize};

use super::common::{Align, Columns, IconName, Link};

/* ---------------------------------- navbar --------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NavbarVariant {
    Simple,
    WithCta,
}

impl NavbarVariant {
    pub fn label(self) -> &'static str {
        match self {
            Self::Simple => "Simples",
            Self::WithCta => "Com CTA",
        }
    }
    pub const ALL: [Self; 2] = [Self::Simple, Self::WithCta];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NavbarProps {
    pub variant: NavbarVariant,
    pub brand: String,
    pub logo_url: Option<String>,
    pub links: Vec<Link>,
    pub cta: Link,
    pub sticky: bool,
}

impl Default for NavbarProps {
    fn default() -> Self {
        Self {
            variant: NavbarVariant::WithCta,
            brand: "Sua Marca".into(),
            logo_url: None,
            links: vec![
                Link::new("Recursos", "#recursos"),
                Link::new("Benefícios", "#beneficios"),
                Link::new("Dúvidas", "#faq"),
            ],
            cta: Link::new("Começar agora", "#cta"),
            sticky: true,
        }
    }
}

/* ----------------------------------- hero ---------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeroVariant {
    /// Texto centralizado, sem imagem.
    Centered,
    /// Texto a esquerda, imagem a direita.
    Split,
    /// Centralizado com um badge acima do titulo.
    WithEyebrow,
}

impl HeroVariant {
    pub fn label(self) -> &'static str {
        match self {
            Self::Centered => "Centralizado",
            Self::Split => "Texto + imagem",
            Self::WithEyebrow => "Com destaque",
        }
    }
    pub const ALL: [Self; 3] = [Self::Centered, Self::Split, Self::WithEyebrow];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeroProps {
    pub variant: HeroVariant,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub primary_cta: Link,
    pub secondary_cta: Option<Link>,
    pub image_url: Option<String>,
    pub align: Align,
}

impl Default for HeroProps {
    fn default() -> Self {
        Self {
            variant: HeroVariant::WithEyebrow,
            eyebrow: "Novo".into(),
            title: "Um título que diz exatamente o que você entrega".into(),
            subtitle: "Uma frase curta que explica para quem é, qual problema resolve \
                       e por que vale o clique."
                .into(),
            primary_cta: Link::new("Começar agora", "#cta"),
            secondary_cta: Some(Link::new("Ver como funciona", "#recursos")),
            image_url: None,
            align: Align::Center,
        }
    }
}

/* --------------------------------- features -------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureItem {
    pub icon: IconName,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeaturesProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub columns: Columns,
    pub items: Vec<FeatureItem>,
}

impl Default for FeaturesProps {
    fn default() -> Self {
        Self {
            eyebrow: "Benefícios".into(),
            title: "O que torna isso diferente".into(),
            subtitle: "Três razões pelas quais seu time entrega mais rápido.".into(),
            columns: Columns::Three,
            items: vec![
                FeatureItem {
                    icon: IconName::Zap,
                    title: "Entrega contínua".into(),
                    description: "Do commit ao ar em minutos, sem nenhum passo manual."
                        .into(),
                },
                FeatureItem {
                    icon: IconName::Shield,
                    title: "Seguro por padrão".into(),
                    description: "TLS renovado sozinho, segredos versionados e acesso por time."
                        .into(),
                },
                FeatureItem {
                    icon: IconName::TrendingUp,
                    title: "Escala sem susto".into(),
                    description: "A infraestrutura acompanha o tráfego sem alguém de plantão."
                        .into(),
                },
            ],
        }
    }
}

/* ------------------------------------ cta ---------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CtaVariant {
    /// Faixa de largura total com cor de marca.
    Band,
    /// Card centralizado sobre o fundo da pagina.
    Card,
}

impl CtaVariant {
    pub fn label(self) -> &'static str {
        match self {
            Self::Band => "Faixa",
            Self::Card => "Card",
        }
    }
    pub const ALL: [Self; 2] = [Self::Band, Self::Card];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CtaProps {
    pub variant: CtaVariant,
    pub title: String,
    pub subtitle: String,
    pub primary_cta: Link,
    pub secondary_cta: Option<Link>,
}

impl Default for CtaProps {
    fn default() -> Self {
        Self {
            variant: CtaVariant::Band,
            title: "Pronto para começar?".into(),
            subtitle: "Do repositório ao primeiro deploy em menos de dois minutos.".into(),
            primary_cta: Link::new("Criar minha conta", "#"),
            secondary_cta: None,
        }
    }
}

/* ---------------------------------- footer --------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FooterVariant {
    Columns,
    Minimal,
}

impl FooterVariant {
    pub fn label(self) -> &'static str {
        match self {
            Self::Columns => "Colunas",
            Self::Minimal => "Minimalista",
        }
    }
    pub const ALL: [Self; 2] = [Self::Columns, Self::Minimal];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FooterColumn {
    pub title: String,
    pub links: Vec<Link>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FooterProps {
    pub variant: FooterVariant,
    pub brand: String,
    pub tagline: String,
    pub columns: Vec<FooterColumn>,
    pub copyright: String,
}

impl Default for FooterProps {
    fn default() -> Self {
        Self {
            variant: FooterVariant::Columns,
            brand: "Sua Marca".into(),
            tagline: "Infraestrutura que sai da frente do seu time.".into(),
            columns: vec![
                FooterColumn {
                    title: "Produto".into(),
                    links: vec![
                        Link::new("Recursos", "#recursos"),
                        Link::new("Benefícios", "#beneficios"),
                    ],
                },
                FooterColumn {
                    title: "Legal".into(),
                    links: vec![
                        Link::new("Termos de uso", "/termos"),
                        Link::new("Privacidade", "/privacidade"),
                    ],
                },
            ],
            copyright: "© 2026 Sua Marca. Todos os direitos reservados.".into(),
        }
    }
}
