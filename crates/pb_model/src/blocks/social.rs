//! Prova social: depoimentos, logos de clientes e equipe.

use serde::{Deserialize, Serialize};

use super::common::{Columns, SocialLink};

/* ------------------------------- depoimentos -------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestimonialsVariant {
    /// Grade de cards.
    Grid,
    /// Um depoimento so', grande, centralizado.
    Single,
}

impl TestimonialsVariant {
    pub fn label(self) -> &'static str {
        match self {
            Self::Grid => "Grade",
            Self::Single => "Destaque",
        }
    }
    pub const ALL: [Self; 2] = [Self::Grid, Self::Single];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Testimonial {
    pub quote: String,
    pub name: String,
    pub role: String,
    pub avatar_url: Option<String>,
    /// 0 esconde as estrelas; acima disso, satura em 5.
    pub rating: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TestimonialsProps {
    pub variant: TestimonialsVariant,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub columns: Columns,
    pub items: Vec<Testimonial>,
}

impl Default for TestimonialsProps {
    fn default() -> Self {
        Self {
            variant: TestimonialsVariant::Grid,
            eyebrow: "Depoimentos".into(),
            title: "Quem já usa, conta".into(),
            subtitle: String::new(),
            columns: Columns::Three,
            items: vec![
                Testimonial {
                    quote: "Configurei numa tarde e no mês seguinte já dava para ver \
                            diferença na renovação."
                        .into(),
                    name: "Ana Duarte".into(),
                    role: "Corretora, Recife".into(),
                    avatar_url: None,
                    rating: 5,
                },
                Testimonial {
                    quote: "O que mais pesou foi parar de esquecer de dar retorno. \
                            Isso sozinho já pagou."
                        .into(),
                    name: "Marcos Rebouças".into(),
                    role: "Sócio, MR Seguros".into(),
                    avatar_url: None,
                    rating: 5,
                },
                Testimonial {
                    quote: "Minha carteira é pequena e mesmo assim fez sentido. \
                            Não precisa ter time grande."
                        .into(),
                    name: "Juliana Nery".into(),
                    role: "Corretora autônoma".into(),
                    avatar_url: None,
                    rating: 4,
                },
            ],
        }
    }
}

/* ------------------------------ logos de clientes --------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogoItem {
    pub alt: String,
    pub image_url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogoCloudProps {
    pub title: String,
    /// Dessatura os logos para que a faixa nao concorra com o resto da pagina.
    pub grayscale: bool,
    pub items: Vec<LogoItem>,
}

impl Default for LogoCloudProps {
    fn default() -> Self {
        Self {
            title: "Empresas que confiam na gente".into(),
            grayscale: true,
            items: vec![
                LogoItem { alt: "Cliente 1".into(), image_url: String::new() },
                LogoItem { alt: "Cliente 2".into(), image_url: String::new() },
                LogoItem { alt: "Cliente 3".into(), image_url: String::new() },
                LogoItem { alt: "Cliente 4".into(), image_url: String::new() },
                LogoItem { alt: "Cliente 5".into(), image_url: String::new() },
            ],
        }
    }
}

/* ---------------------------------- equipe ---------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamMember {
    pub name: String,
    pub role: String,
    pub bio: String,
    pub photo_url: Option<String>,
    pub socials: Vec<SocialLink>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub columns: Columns,
    pub members: Vec<TeamMember>,
}

impl Default for TeamProps {
    fn default() -> Self {
        Self {
            eyebrow: "Time".into(),
            title: "Quem está por trás".into(),
            subtitle: String::new(),
            columns: Columns::Three,
            members: vec![
                TeamMember {
                    name: "Ana Duarte".into(),
                    role: "Fundadora".into(),
                    bio: "Quinze anos de mercado segurador.".into(),
                    photo_url: None,
                    socials: Vec::new(),
                },
                TeamMember {
                    name: "Marcos Rebouças".into(),
                    role: "Produto".into(),
                    bio: "Cuida para que nada precise de manual.".into(),
                    photo_url: None,
                    socials: Vec::new(),
                },
                TeamMember {
                    name: "Juliana Nery".into(),
                    role: "Atendimento".into(),
                    bio: "Responde antes de você perguntar de novo.".into(),
                    photo_url: None,
                    socials: Vec::new(),
                },
            ],
        }
    }
}
