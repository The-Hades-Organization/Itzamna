//! Blocos de conversao: planos, captura de e-mail e formulario de contato.
//!
//! Os dois blocos de formulario sao *visuais*. Renderizam os campos com a
//! aparencia certa e nao enviam nada — a pagina exportada continua estatica, e
//! ligar um destino de verdade e' uma decisao de quem publica, nao do builder.

use serde::{Deserialize, Serialize};

use super::common::Link;

/* ---------------------------------- planos ---------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PricingPlan {
    pub name: String,
    /// Escrito por extenso ("R$ 89", "Sob consulta") em vez de numero: o preco
    /// de uma landing page e' texto de marketing, nao aritmetica.
    pub price: String,
    pub period: String,
    pub description: String,
    pub features: Vec<String>,
    pub cta: Link,
    /// Destaca o plano com moldura e sombra. E' responsabilidade do editor
    /// manter no maximo um — mas nada quebra se houver dois.
    pub highlight: bool,
    pub badge: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PricingProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub plans: Vec<PricingPlan>,
    pub note: String,
}

impl Default for PricingProps {
    fn default() -> Self {
        Self {
            eyebrow: "Planos".into(),
            title: "Escolha como começar".into(),
            subtitle: "Sem fidelidade. Você muda de plano ou cancela quando quiser.".into(),
            plans: vec![
                PricingPlan {
                    name: "Essencial".into(),
                    price: "R$ 89".into(),
                    period: "/mês".into(),
                    description: "Para quem está começando agora.".into(),
                    features: vec![
                        "Até 3 projetos".into(),
                        "Deploy automático a cada push".into(),
                        "Logs por 7 dias".into(),
                    ],
                    cta: Link::new("Começar", "#"),
                    highlight: false,
                    badge: String::new(),
                },
                PricingPlan {
                    name: "Profissional".into(),
                    price: "R$ 189".into(),
                    period: "/mês".into(),
                    description: "O plano que a maioria escolhe.".into(),
                    features: vec![
                        "Projetos ilimitados".into(),
                        "Ambientes de preview".into(),
                        "Logs e métricas por 30 dias".into(),
                        "Suporte prioritário".into(),
                    ],
                    cta: Link::new("Assinar", "#"),
                    highlight: true,
                    badge: "Mais escolhido".into(),
                },
                PricingPlan {
                    name: "Empresarial".into(),
                    price: "Sob consulta".into(),
                    period: String::new(),
                    description: "Para operações com time e volume.".into(),
                    features: vec![
                        "Tudo do Profissional".into(),
                        "SSO e permissão por time".into(),
                        "Roda na sua conta de nuvem".into(),
                    ],
                    cta: Link::new("Falar com vendas", "#"),
                    highlight: false,
                    badge: String::new(),
                },
            ],
            note: "Os valores já incluem impostos.".into(),
        }
    }
}

/* ------------------------------- newsletter --------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NewsletterVariant {
    /// Faixa de largura total, com fundo de destaque.
    Band,
    /// Card centralizado sobre o fundo da pagina.
    Card,
}

impl NewsletterVariant {
    pub fn label(self) -> &'static str {
        match self {
            Self::Band => "Faixa",
            Self::Card => "Card",
        }
    }
    pub const ALL: [Self; 2] = [Self::Band, Self::Card];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewsletterProps {
    pub variant: NewsletterVariant,
    pub title: String,
    pub subtitle: String,
    pub placeholder: String,
    pub button_label: String,
    pub note: String,
}

impl Default for NewsletterProps {
    fn default() -> Self {
        Self {
            variant: NewsletterVariant::Band,
            title: "Receba as novidades".into(),
            subtitle: "Um e-mail por mês, com o que mudou na plataforma.".into(),
            placeholder: "seu@email.com".into(),
            button_label: "Quero receber".into(),
            note: "Sem spam. Você cancela quando quiser.".into(),
        }
    }
}

/* ----------------------------- formulario ----------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    Text,
    Email,
    Phone,
    LongText,
}

impl FieldKind {
    /// Valor do atributo `type`. `LongText` vira `<textarea>` e nao usa isto.
    pub fn input_type(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Phone => "tel",
            Self::LongText => "text",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Texto",
            Self::Email => "E-mail",
            Self::Phone => "Telefone",
            Self::LongText => "Texto longo",
        }
    }
    pub const ALL: [Self; 4] = [Self::Text, Self::Email, Self::Phone, Self::LongText];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormField {
    pub label: String,
    pub placeholder: String,
    pub kind: FieldKind,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContactFormProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub fields: Vec<FormField>,
    pub button_label: String,
    pub note: String,
}

impl Default for ContactFormProps {
    fn default() -> Self {
        Self {
            eyebrow: "Contato".into(),
            title: "Fale com a gente".into(),
            subtitle: "Respondemos em até um dia útil.".into(),
            fields: vec![
                FormField {
                    label: "Nome".into(),
                    placeholder: "Como podemos te chamar".into(),
                    kind: FieldKind::Text,
                    required: true,
                },
                FormField {
                    label: "E-mail".into(),
                    placeholder: "seu@email.com".into(),
                    kind: FieldKind::Email,
                    required: true,
                },
                FormField {
                    label: "Telefone".into(),
                    placeholder: "(00) 00000-0000".into(),
                    kind: FieldKind::Phone,
                    required: false,
                },
                FormField {
                    label: "Mensagem".into(),
                    placeholder: "Conte o que você precisa".into(),
                    kind: FieldKind::LongText,
                    required: true,
                },
            ],
            button_label: "Enviar".into(),
            note: "Ao enviar, você concorda em ser contatado sobre esta solicitação.".into(),
        }
    }
}
