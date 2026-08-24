//! Blocos de conteudo: FAQ, checklist, estatisticas e texto livre.

use serde::{Deserialize, Serialize};

use super::common::{Align, Columns, IconName, Link, Ratio};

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
                    question: "Preciso mudar meu código?".into(),
                    answer: "Não. Lemos o seu Dockerfile, ou detectamos a stack sozinhos \
                             quando não há um."
                        .into(),
                },
                FaqItem {
                    question: "Funciona com a minha nuvem?".into(),
                    answer: "Sim. Você conecta a sua conta e os recursos continuam sendo seus."
                        .into(),
                },
                FaqItem {
                    question: "E se eu quiser sair?".into(),
                    answer: "Você exporta tudo como código e leva para onde quiser. \
                             Sem multa e sem período mínimo."
                        .into(),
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
                "Deploy automático a cada push".into(),
                "Ambiente de preview por pull request".into(),
                "Rollback para qualquer versão anterior".into(),
                "Logs e métricas com 30 dias de retenção".into(),
                "Certificado TLS renovado sozinho".into(),
                "Alertas no Slack e por e-mail".into(),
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
                    value: "-72%".into(),
                    label: "no tempo entre o commit e a produção".into(),
                },
                StatItem {
                    value: "3 min".into(),
                    label: "do primeiro push ao ar".into(),
                },
                StatItem {
                    value: "99,95%".into(),
                    label: "de disponibilidade nos últimos 12 meses".into(),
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

/* -------------------------------- comparativo ------------------------------- */

/// O que uma celula da tabela mostra.
///
/// `Text` usa o campo `text` da celula; as outras tres desenham um simbolo e
/// ignoram o texto. Separar marca de texto — em vez de `Yes | Text(String)` —
/// mantem o enum sem dados, que e' o que o codegen sabe emitir sozinho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellMark {
    Yes,
    No,
    Partial,
    Text,
}

impl CellMark {
    pub fn label(self) -> &'static str {
        match self {
            Self::Yes => "Sim",
            Self::No => "Não",
            Self::Partial => "Parcial",
            Self::Text => "Texto",
        }
    }
    pub const ALL: [Self; 4] = [Self::Yes, Self::No, Self::Partial, Self::Text];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonCell {
    pub mark: CellMark,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonRow {
    pub label: String,
    /// Uma celula por coluna. Colunas sem celula correspondente saem vazias —
    /// o render nao assume que os tamanhos batem.
    pub cells: Vec<ComparisonCell>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub columns: Vec<String>,
    /// Indice da coluna em destaque. Fora do intervalo, ninguem e' destacado.
    pub highlight: usize,
    pub rows: Vec<ComparisonRow>,
    pub note: String,
}

impl Default for ComparisonProps {
    fn default() -> Self {
        let yes = || ComparisonCell { mark: CellMark::Yes, text: String::new() };
        let no = || ComparisonCell { mark: CellMark::No, text: String::new() };
        let partial = || ComparisonCell { mark: CellMark::Partial, text: String::new() };
        Self {
            eyebrow: "Comparativo".into(),
            title: "Como nos comparamos".into(),
            subtitle: String::new(),
            columns: vec!["Com a gente".into(), "Do jeito antigo".into()],
            highlight: 0,
            rows: vec![
                ComparisonRow { label: "Deploy a cada push".into(), cells: vec![yes(), no()] },
                ComparisonRow { label: "Preview por pull request".into(), cells: vec![yes(), no()] },
                ComparisonRow { label: "Rollback em um clique".into(), cells: vec![yes(), partial()] },
                ComparisonRow {
                    label: "Custo mensal".into(),
                    cells: vec![
                        ComparisonCell { mark: CellMark::Text, text: "A partir de R$ 89".into() },
                        ComparisonCell { mark: CellMark::Text, text: "Horas do seu time em YAML".into() },
                    ],
                },
            ],
            note: String::new(),
        }
    }
}

/* ------------------------------ abas de recursos ---------------------------- */

/// Numero maximo de abas.
///
/// O limite existe por causa do Tailwind: as abas trocam por CSS puro, com
/// `peer/tabN` e `peer-checked/tabN:`, e o scanner do Tailwind so' enxerga
/// classes escritas literalmente no fonte. Cada aba possivel precisa das suas
/// classes escritas a mao — por isso o teto.
pub const MAX_TABS: usize = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureTab {
    pub label: String,
    pub title: String,
    pub description: String,
    pub bullets: Vec<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureTabsProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub tabs: Vec<FeatureTab>,
}

impl Default for FeatureTabsProps {
    fn default() -> Self {
        Self {
            eyebrow: "Recursos".into(),
            title: "Tudo em um lugar só".into(),
            subtitle: String::new(),
            tabs: vec![
                FeatureTab {
                    label: "Deploys".into(),
                    title: "Do push ao ar, sem intervenção".into(),
                    description: "Você conecta o repositório e cada merge na main \
                                  vira uma versão em produção."
                        .into(),
                    bullets: vec![
                        "Ambiente de preview por pull request".into(),
                        "Rollback para qualquer versão anterior".into(),
                    ],
                    image_url: None,
                },
                FeatureTab {
                    label: "Observabilidade".into(),
                    title: "O que aconteceu, sem abrir a máquina".into(),
                    description: "Logs, métricas e traces na mesma tela, já ligados \
                                  pelo id da requisição."
                        .into(),
                    bullets: vec![
                        "Retenção de 30 dias".into(),
                        "Alerta no Slack quando o erro sobe".into(),
                    ],
                    image_url: None,
                },
                FeatureTab {
                    label: "Integrações".into(),
                    title: "Conversa com o que você já usa".into(),
                    description: "GitHub, GitLab, Slack e o seu provedor de nuvem, \
                                  sem plugin e sem cola no meio."
                        .into(),
                    bullets: vec!["Webhooks de entrada e saída".into(), "CLI e API com paridade".into()],
                    image_url: None,
                },
            ],
        }
    }
}

/* -------------------------------- passo a passo ----------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepsOrientation {
    /// Etapas empilhadas, ligadas por uma linha vertical.
    Vertical,
    /// Etapas lado a lado. Em telas estreitas volta a empilhar.
    Horizontal,
}

impl StepsOrientation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vertical => "Vertical",
            Self::Horizontal => "Horizontal",
        }
    }
    pub const ALL: [Self; 2] = [Self::Vertical, Self::Horizontal];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepItem {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepsProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub orientation: StepsOrientation,
    pub items: Vec<StepItem>,
}

impl Default for StepsProps {
    fn default() -> Self {
        Self {
            eyebrow: "Como funciona".into(),
            title: "Três passos e está no ar".into(),
            subtitle: String::new(),
            orientation: StepsOrientation::Horizontal,
            items: vec![
                StepItem {
                    title: "Conecte o repositório".into(),
                    description: "Um clique no GitHub ou no GitLab. A stack a gente detecta."
                        .into(),
                },
                StepItem {
                    title: "Escolha a região".into(),
                    description: "E as variáveis de ambiente, se houver. O resto vem com \
                                  padrão sensato."
                        .into(),
                },
                StepItem {
                    title: "Dê push".into(),
                    description: "A partir daí, cada commit na main vira uma versão no ar."
                        .into(),
                },
            ],
        }
    }
}

/* ------------------------------- texto + imagem ----------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageSide {
    Left,
    Right,
}

impl ImageSide {
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Imagem à esquerda",
            Self::Right => "Imagem à direita",
        }
    }
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplitContentProps {
    pub eyebrow: String,
    pub title: String,
    pub paragraphs: Vec<String>,
    pub bullets: Vec<String>,
    pub image_url: Option<String>,
    pub image_alt: String,
    pub image_side: ImageSide,
    pub ratio: Ratio,
    pub cta: Option<Link>,
}

impl Default for SplitContentProps {
    fn default() -> Self {
        Self {
            eyebrow: String::new(),
            title: "Feito para caber no seu fluxo".into(),
            paragraphs: vec![
                "Este bloco combina um texto explicativo com uma imagem ao lado. \
                 É o formato mais reaproveitável da página: serve para apresentar \
                 um recurso, contar a história da empresa ou detalhar uma etapa."
                    .into(),
            ],
            bullets: vec![
                "Roda na sua conta de nuvem".into(),
                "CLI e API com paridade".into(),
                "Cancele quando quiser".into(),
            ],
            image_url: None,
            image_alt: String::new(),
            image_side: ImageSide::Right,
            ratio: Ratio::Video,
            cta: Some(Link::new("Começar agora", "#")),
        }
    }
}

/* ----------------------------- citação em destaque -------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuoteProps {
    pub quote: String,
    pub author: String,
    pub role: String,
    pub avatar_url: Option<String>,
}

impl Default for QuoteProps {
    fn default() -> Self {
        Self {
            quote: "A diferença não foi entregar mais rápido. Foi parar de ter medo de entregar."
                .into(),
            author: "Ana Duarte".into(),
            role: "Tech lead, Recife".into(),
            avatar_url: None,
        }
    }
}
