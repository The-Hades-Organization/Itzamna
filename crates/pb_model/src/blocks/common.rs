use serde::{Deserialize, Serialize};

/// Um link com rotulo, usado em navbar, footer e CTAs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub label: String,
    pub href: String,
}

impl Link {
    pub fn new(label: &str, href: &str) -> Self {
        Self {
            label: label.to_string(),
            href: href.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Left,
    Center,
}

impl Align {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Esquerda",
            Self::Center => "Centro",
        }
    }
    pub const ALL: [Self; 2] = [Self::Left, Self::Center];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Columns {
    Two,
    Three,
    Four,
}

impl Columns {
    pub fn count(self) -> usize {
        match self {
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Two => "2 colunas",
            Self::Three => "3 colunas",
            Self::Four => "4 colunas",
        }
    }
    pub const ALL: [Self; 3] = [Self::Two, Self::Three, Self::Four];
}

/// Icones disponiveis para os blocos.
///
/// E' um conjunto curado em vez do catalogo inteiro do crate `icons`: o painel
/// de propriedades precisa de uma lista navegavel, e o codegen precisa de nomes
/// que existam com certeza no crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IconName {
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
}

impl IconName {
    pub fn label(self) -> &'static str {
        match self {
            Self::Check => "Check",
            Self::Shield => "Escudo",
            Self::Heart => "Coracao",
            Self::Zap => "Raio",
            Self::Star => "Estrela",
            Self::Clock => "Relogio",
            Self::Users => "Pessoas",
            Self::MessageCircle => "Mensagem",
            Self::TrendingUp => "Crescimento",
            Self::Sparkles => "Brilho",
            Self::Bell => "Sino",
            Self::Mail => "E-mail",
            Self::Lock => "Cadeado",
            Self::Rocket => "Foguete",
            Self::Target => "Alvo",
            Self::ThumbsUp => "Curtida",
        }
    }

    pub const ALL: [Self; 16] = [
        Self::Check,
        Self::Shield,
        Self::Heart,
        Self::Zap,
        Self::Star,
        Self::Clock,
        Self::Users,
        Self::MessageCircle,
        Self::TrendingUp,
        Self::Sparkles,
        Self::Bell,
        Self::Mail,
        Self::Lock,
        Self::Rocket,
        Self::Target,
        Self::ThumbsUp,
    ];
}

/// Rede social de um link de perfil.
///
/// E' um enum, e nao uma URL solta, porque o desenho do icone tem de sair de
/// algum lugar: o bloco de equipe escolhe o traco a partir da rede.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SocialNetwork {
    Linkedin,
    Github,
    X,
    Instagram,
    Website,
}

impl SocialNetwork {
    pub fn label(self) -> &'static str {
        match self {
            Self::Linkedin => "LinkedIn",
            Self::Github => "GitHub",
            Self::X => "X",
            Self::Instagram => "Instagram",
            Self::Website => "Site",
        }
    }
    pub const ALL: [Self; 5] = [
        Self::Linkedin,
        Self::Github,
        Self::X,
        Self::Instagram,
        Self::Website,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocialLink {
    pub network: SocialNetwork,
    pub href: String,
}

/// Proporcao de uma caixa de imagem ou video.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ratio {
    Square,
    Video,
    Portrait,
}

impl Ratio {
    /// Classe Tailwind correspondente. Literal, para o scanner do Tailwind ver.
    ///
    /// O retrato usa a fracao nativa do Tailwind v4 (`aspect-3/4`) e nao o valor
    /// arbitrario `aspect-[3/4]`: dentro dos colchetes a barra e' lida como o
    /// separador de modificador, e a classe sai do build sem gerar regra nenhuma.
    pub fn class(self) -> &'static str {
        match self {
            Self::Square => "aspect-square",
            Self::Video => "aspect-video",
            Self::Portrait => "aspect-3/4",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Square => "Quadrado",
            Self::Video => "16:9",
            Self::Portrait => "Retrato",
        }
    }
    pub const ALL: [Self; 3] = [Self::Square, Self::Video, Self::Portrait];
}
