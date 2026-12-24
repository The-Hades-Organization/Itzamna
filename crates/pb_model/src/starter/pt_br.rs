//! Starter copy in Brazilian Portuguese.

use crate::blocks::*;

pub const PAGE_NAME: &str = "Minha landing page";

pub fn block(kind: BlockKind) -> BlockProps {
    match kind {
        BlockKind::Navbar => BlockProps::Navbar(navbar()),
        BlockKind::Hero => BlockProps::Hero(hero()),
        BlockKind::Features => BlockProps::Features(features()),
        BlockKind::Cta => BlockProps::Cta(cta()),
        BlockKind::Footer => BlockProps::Footer(footer()),
        BlockKind::Faq => BlockProps::Faq(faq()),
        BlockKind::Checklist => BlockProps::Checklist(checklist()),
        BlockKind::Stats => BlockProps::Stats(stats()),
        BlockKind::RichText => BlockProps::RichText(rich_text()),
        BlockKind::Comparison => BlockProps::Comparison(comparison()),
        BlockKind::FeatureTabs => BlockProps::FeatureTabs(feature_tabs()),
        BlockKind::Steps => BlockProps::Steps(steps()),
        BlockKind::SplitContent => BlockProps::SplitContent(split_content()),
        BlockKind::Quote => BlockProps::Quote(quote()),
        BlockKind::Pricing => BlockProps::Pricing(pricing()),
        BlockKind::Newsletter => BlockProps::Newsletter(newsletter()),
        BlockKind::ContactForm => BlockProps::ContactForm(contact_form()),
        BlockKind::Testimonials => BlockProps::Testimonials(testimonials()),
        BlockKind::LogoCloud => BlockProps::LogoCloud(logo_cloud()),
        BlockKind::Team => BlockProps::Team(team()),
        BlockKind::Gallery => BlockProps::Gallery(gallery()),
        BlockKind::Video => BlockProps::Video(video()),
    }
}

fn navbar() -> NavbarProps {
    NavbarProps {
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

fn hero() -> HeroProps {
    HeroProps {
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

fn features() -> FeaturesProps {
    FeaturesProps {
        eyebrow: "Benefícios".into(),
        title: "O que torna isso diferente".into(),
        subtitle: "Três razões pelas quais seu time entrega mais rápido.".into(),
        columns: Columns::Three,
        items: vec![
            FeatureItem {
                icon: IconName::Zap,
                title: "Entrega contínua".into(),
                description: "Do commit ao ar em minutos, sem nenhum passo manual.".into(),
            },
            FeatureItem {
                icon: IconName::Shield,
                title: "Seguro por padrão".into(),
                description: "TLS renovado sozinho, segredos versionados e acesso por time.".into(),
            },
            FeatureItem {
                icon: IconName::TrendingUp,
                title: "Escala sem susto".into(),
                description: "A infraestrutura acompanha o tráfego sem alguém de plantão.".into(),
            },
        ],
    }
}

fn cta() -> CtaProps {
    CtaProps {
        variant: CtaVariant::Band,
        title: "Pronto para começar?".into(),
        subtitle: "Do repositório ao primeiro deploy em menos de dois minutos.".into(),
        primary_cta: Link::new("Criar minha conta", "#"),
        secondary_cta: None,
    }
}

fn footer() -> FooterProps {
    FooterProps {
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

fn faq() -> FaqProps {
    FaqProps {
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
                answer: "Sim. Você conecta a sua conta e os recursos continuam sendo seus.".into(),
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

fn checklist() -> ChecklistProps {
    ChecklistProps {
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

fn stats() -> StatsProps {
    StatsProps {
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

fn rich_text() -> RichTextProps {
    RichTextProps {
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

fn comparison() -> ComparisonProps {
    let yes = || ComparisonCell {
        mark: CellMark::Yes,
        text: String::new(),
    };
    let no = || ComparisonCell {
        mark: CellMark::No,
        text: String::new(),
    };
    let partial = || ComparisonCell {
        mark: CellMark::Partial,
        text: String::new(),
    };
    ComparisonProps {
        eyebrow: "Comparativo".into(),
        title: "Como nos comparamos".into(),
        subtitle: String::new(),
        columns: vec!["Com a gente".into(), "Do jeito antigo".into()],
        highlight: 0,
        rows: vec![
            ComparisonRow {
                label: "Deploy a cada push".into(),
                cells: vec![yes(), no()],
            },
            ComparisonRow {
                label: "Preview por pull request".into(),
                cells: vec![yes(), no()],
            },
            ComparisonRow {
                label: "Rollback em um clique".into(),
                cells: vec![yes(), partial()],
            },
            ComparisonRow {
                label: "Custo mensal".into(),
                cells: vec![
                    ComparisonCell {
                        mark: CellMark::Text,
                        text: "A partir de R$ 89".into(),
                    },
                    ComparisonCell {
                        mark: CellMark::Text,
                        text: "Horas do seu time em YAML".into(),
                    },
                ],
            },
        ],
        note: String::new(),
    }
}

fn feature_tabs() -> FeatureTabsProps {
    FeatureTabsProps {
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
                bullets: vec![
                    "Webhooks de entrada e saída".into(),
                    "CLI e API com paridade".into(),
                ],
                image_url: None,
            },
        ],
    }
}

fn steps() -> StepsProps {
    StepsProps {
        eyebrow: "Como funciona".into(),
        title: "Três passos e está no ar".into(),
        subtitle: String::new(),
        orientation: StepsOrientation::Horizontal,
        items: vec![
            StepItem {
                title: "Conecte o repositório".into(),
                description: "Um clique no GitHub ou no GitLab. A stack a gente detecta.".into(),
            },
            StepItem {
                title: "Escolha a região".into(),
                description: "E as variáveis de ambiente, se houver. O resto vem com \
                              padrão sensato."
                    .into(),
            },
            StepItem {
                title: "Dê push".into(),
                description: "A partir daí, cada commit na main vira uma versão no ar.".into(),
            },
        ],
    }
}

fn split_content() -> SplitContentProps {
    SplitContentProps {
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

fn quote() -> QuoteProps {
    QuoteProps {
        quote: "A diferença não foi entregar mais rápido. Foi parar de ter medo de entregar."
            .into(),
        author: "Ana Duarte".into(),
        role: "Tech lead, Recife".into(),
        avatar_url: None,
    }
}

fn pricing() -> PricingProps {
    PricingProps {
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

fn newsletter() -> NewsletterProps {
    NewsletterProps {
        variant: NewsletterVariant::Band,
        title: "Receba as novidades".into(),
        subtitle: "Um e-mail por mês, com o que mudou na plataforma.".into(),
        placeholder: "seu@email.com".into(),
        button_label: "Quero receber".into(),
        note: "Sem spam. Você cancela quando quiser.".into(),
    }
}

fn contact_form() -> ContactFormProps {
    ContactFormProps {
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

fn testimonials() -> TestimonialsProps {
    TestimonialsProps {
        variant: TestimonialsVariant::Grid,
        eyebrow: "Depoimentos".into(),
        title: "Quem já usa, conta".into(),
        subtitle: String::new(),
        columns: Columns::Three,
        items: vec![
            Testimonial {
                quote: "Configurei numa tarde. Na semana seguinte o time já estava \
                        entregando duas vezes por dia."
                    .into(),
                name: "Ana Duarte".into(),
                role: "Tech lead, Recife".into(),
                avatar_url: None,
                rating: 5,
            },
            Testimonial {
                quote: "O que mais pesou foi o preview por pull request. Revisar \
                        olhando a coisa de pé muda a conversa."
                    .into(),
                name: "Marcos Rebouças".into(),
                role: "Head de engenharia".into(),
                avatar_url: None,
                rating: 5,
            },
            Testimonial {
                quote: "Somos três pessoas e mesmo assim fez sentido. \
                        Não precisa ter time de plataforma."
                    .into(),
                name: "Juliana Nery".into(),
                role: "Desenvolvedora".into(),
                avatar_url: None,
                rating: 4,
            },
        ],
    }
}

fn logo_cloud() -> LogoCloudProps {
    LogoCloudProps {
        title: "Empresas que confiam na gente".into(),
        grayscale: true,
        items: vec![
            LogoItem {
                alt: "Cliente 1".into(),
                image_url: String::new(),
            },
            LogoItem {
                alt: "Cliente 2".into(),
                image_url: String::new(),
            },
            LogoItem {
                alt: "Cliente 3".into(),
                image_url: String::new(),
            },
            LogoItem {
                alt: "Cliente 4".into(),
                image_url: String::new(),
            },
            LogoItem {
                alt: "Cliente 5".into(),
                image_url: String::new(),
            },
        ],
    }
}

fn team() -> TeamProps {
    TeamProps {
        eyebrow: "Time".into(),
        title: "Quem está por trás".into(),
        subtitle: String::new(),
        columns: Columns::Three,
        members: vec![
            TeamMember {
                name: "Ana Duarte".into(),
                role: "Fundadora".into(),
                bio: "Quinze anos construindo plataforma.".into(),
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

fn gallery() -> GalleryProps {
    GalleryProps {
        eyebrow: String::new(),
        title: "Galeria".into(),
        subtitle: String::new(),
        columns: Columns::Three,
        ratio: Ratio::Square,
        items: (1..=6)
            .map(|i| GalleryItem {
                image_url: String::new(),
                alt: format!("Imagem {i}"),
                caption: String::new(),
            })
            .collect(),
    }
}

fn video() -> VideoProps {
    VideoProps {
        eyebrow: String::new(),
        title: "Veja como funciona".into(),
        subtitle: "Dois minutos, sem enrolação.".into(),
        embed_url: String::new(),
        thumbnail_url: None,
        ratio: Ratio::Video,
        caption: String::new(),
    }
}
