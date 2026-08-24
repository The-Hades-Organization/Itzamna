//! Blocos de conteudo: FAQ, checklist, estatisticas e texto livre.

use serde::{Deserialize, Serialize};

use super::common::{Align, Columns, IconName};

/* ------------------------------------ faq ---------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FaqVariant {
    /// Itens separados por linha, sem moldura.
    Plain,
    /// Cada item dentro de um card.
    Card,
}

impl FaqVariant {
    pub fn label(self) -> &'static str {
        match self {
            Self::Plain => "Lista",
            Self::Card => "Cards",
        }
    }
    pub const ALL: [Self; 2] = [Self::Plain, Self::Card];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaqItem {
    pub question: String,
    pub answer: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaqProps {
    pub variant: FaqVariant,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub items: Vec<FaqItem>,
}

impl Default for FaqProps {
    fn default() -> Self {
        Self {
            variant: FaqVariant::Plain,
            eyebrow: "Dúvidas".into(),
            title: "Perguntas frequentes".into(),
            subtitle: String::new(),
            items: vec![
                FaqItem {
                    question: "Como funciona na prática?".into(),
                    answer: "Você configura uma vez e o restante acontece sozinho, \
                             sem precisar de acompanhamento manual."
                        .into(),
                },
                FaqItem {
                    question: "Preciso instalar alguma coisa?".into(),
                    answer: "Não. Tudo roda no navegador e a configuração leva poucos minutos."
                        .into(),
                },
                FaqItem {
                    question: "Posso cancelar quando quiser?".into(),
                    answer: "Sim, sem multa e sem período mínimo de permanência.".into(),
                },
            ],
        }
    }
}

/* --------------------------------- checklist -------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChecklistColumns {
    One,
    Two,
}

impl ChecklistColumns {
    pub fn count(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::One => "1 coluna",
            Self::Two => "2 colunas",
        }
    }
    pub const ALL: [Self; 2] = [Self::One, Self::Two];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChecklistProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub icon: IconName,
    pub columns: ChecklistColumns,
    pub items: Vec<String>,
}

impl Default for ChecklistProps {
    fn default() -> Self {
        Self {
            eyebrow: "Incluso".into(),
            title: "Tudo o que você recebe".into(),
            subtitle: "Sem custo adicional e sem letras miúdas.".into(),
            icon: IconName::Check,
            columns: ChecklistColumns::Two,
            items: vec![
                "Mensagem de boas-vindas automática".into(),
                "Lembretes antes do vencimento".into(),
                "Mensagem de aniversário".into(),
                "Pesquisa de satisfação".into(),
                "Conteúdo educativo mensal".into(),
                "Relatório de engajamento".into(),
            ],
        }
    }
}

/* ----------------------------------- stats ---------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatItem {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatsProps {
    pub title: String,
    pub subtitle: String,
    pub columns: Columns,
    pub items: Vec<StatItem>,
}

impl Default for StatsProps {
    fn default() -> Self {
        Self {
            title: "Números que importam".into(),
            subtitle: String::new(),
            columns: Columns::Three,
            items: vec![
                StatItem {
                    value: "+38%".into(),
                    label: "de retenção no primeiro ano".into(),
                },
                StatItem {
                    value: "3 min".into(),
                    label: "para configurar do zero".into(),
                },
                StatItem {
                    value: "24/7".into(),
                    label: "funcionando sem intervenção".into(),
                },
            ],
        }
    }
}

/* --------------------------------- rich text -------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextProps {
    pub title: String,
    pub paragraphs: Vec<String>,
    pub align: Align,
}

impl Default for RichTextProps {
    fn default() -> Self {
        Self {
            title: "Sobre".into(),
            paragraphs: vec![
                "Escreva aqui o texto que dá contexto para a oferta. Este bloco aceita \
                 vários parágrafos e é o lugar certo para explicações mais longas."
                    .into(),
                "Um segundo parágrafo, para quando a explicação não cabe em um só.".into(),
            ],
            align: Align::Left,
        }
    }
}
