//! Brazilian Portuguese.

use pb_model::FontChoice;
use pb_model::blocks::*;

use crate::Messages;

pub static PT_BR: Messages = Messages {
    /* Page */
    loading: "Carregando…",
    page_not_found: "Página não encontrada",
    open_failed: |error| format!("Não foi possível abrir o editor: {error}"),

    /* Toolbar */
    language: "Idioma da interface",
    page_name: "Nome da página",
    switch_page: "Trocar de página",
    new_page: "Nova",
    new_page_hint: "Criar uma nova página",
    desktop: "Desktop",
    tablet: "Tablet",
    mobile: "Celular",
    saved: "Salvo",
    unsaved: "Não salvo",
    draft: "Ainda não salva",
    kept: "Rascunho neste navegador",
    saving: "Salvando…",
    save_failed: |error| format!("Falha ao salvar: {error}"),
    page_open_failed: |error| format!("Não foi possível abrir a página: {error}"),
    export_failed: |error| format!("Não foi possível exportar: {error}"),
    delete_page: "Apagar",
    delete_page_hint: "Apagar esta página",
    delete_page_confirm: |name| format!("Apagar “{name}”?"),
    delete_page_warning: "A página é apagada para sempre. Não dá para desfazer.",
    delete_page_failed: |error| format!("Não foi possível apagar a página: {error}"),
    undo: "Desfazer",
    undo_hint: "Desfazer (Ctrl+Z)",
    redo: "Refazer",
    redo_hint: "Refazer (Ctrl+Shift+Z)",
    deploy_configs: "configs de deploy",
    deploy_configs_hint: "Inclui Dockerfile, docker-compose e fly.toml no zip",
    export: "Exportar",

    /* Account */
    sign_in: "Entrar com GitHub",
    guest_notice: "Este rascunho está só neste navegador. Entre para salvar na sua conta e abrir em qualquer lugar.",
    sign_in_cancelled: "Você cancelou a entrada. Seu rascunho continua aqui.",
    sign_in_expired: "A entrada expirou ou foi aberta em outra aba. Tente de novo.",
    sign_in_unavailable: "Não foi possível falar com o GitHub para você entrar. Tente de novo em alguns minutos.",
    account: "Conta",
    signed_in_as: |login| format!("Você entrou como {login}, com o GitHub."),
    sign_out: "Sair",
    sign_out_everywhere: "Sair de todos os aparelhos",
    delete_account: "Apagar conta",
    delete_account_warning: |login| {
        format!(
            "Isto apaga sua conta e todas as páginas dela para sempre. Exporte antes as que quiser guardar. Para confirmar, digite {login}."
        )
    },
    delete_account_confirm: "Apagar tudo",
    cancel: "Cancelar",
    account_failed: |error| format!("Não deu certo: {error}"),
    recover_failed: |error| {
        format!(
            "O que você não salvou continua neste navegador, mas não foi possível salvar na sua conta: {error}"
        )
    },

    /* Limits and errors */
    error_not_found: "esta página não existe mais.",
    error_signed_out: "sua sessão terminou. Suas edições ficam neste navegador até você entrar de novo.",
    error_wrong_confirmation: "o nome não confere com o da sua conta.",
    error_invalid_page: "a página tem um valor que não pode ser guardado.",
    error_newer_format: "uma versão mais nova do Itzamna salvou esta página, então nada foi alterado. O servidor precisa ser atualizado. Se já foi, recarregue esta aba.",
    error_too_many_pages: |limit| {
        format!("você chegou ao limite de {limit} páginas. Apague uma que não usa mais.")
    },
    error_page_too_large: |limit_kb| {
        format!(
            "a página passa do limite de {limit_kb} KB. Use URLs de imagem em vez de imagens coladas."
        )
    },
    error_page_too_complex: "esta página tem itens demais. Remova alguns ou divida em duas páginas.",
    error_storage_full: "o servidor está sem espaço. Exporte a página para não perder o trabalho.",
    error_not_an_image: "este arquivo não é uma imagem PNG, JPEG, GIF ou WebP.",
    error_image_too_large: |limit_kb| {
        format!("a imagem é grande demais. O limite é {}.", size(limit_kb))
    },
    error_too_many_pixels: |limit_mp| {
        format!("a imagem tem pixels demais. O limite é {limit_mp} megapixels.")
    },
    error_too_many_images: |limit| {
        format!(
            "sua conta chegou ao limite de {limit} imagens. Uma imagem que nenhuma página usa é apagada depois de um tempo."
        )
    },
    error_image_space_full: |limit_mb| {
        format!(
            "as imagens da sua conta ocupam todos os {limit_mb} MB dela. Uma imagem que nenhuma página usa é apagada depois de um tempo."
        )
    },
    error_no_room_for_images: "o servidor não tem espaço para mais imagens. Você ainda pode usar o endereço de uma imagem.",
    error_images_off: "este servidor não recebe imagens. Use o endereço de uma imagem.",
    error_export_too_large: |limit_mb| {
        format!("as imagens desta página passam dos {limit_mb} MB de uma exportação.")
    },
    error_rate_limited: |seconds| {
        format!(
            "muitas requisições. Tente de novo em {}.",
            duration(seconds)
        )
    },
    error_internal: "o servidor teve um problema. Tente de novo em instantes.",
    error_browser_storage: "este navegador não guardou o rascunho. Exporte a página ou entre para não perder o trabalho.",
    error_unreachable: "o servidor não respondeu. Confira sua conexão e tente de novo.",

    /* Palette and canvas */
    blocks: "Blocos",
    close: "Fechar",
    add_block_hint: "Toque para adicionar ao fim da página, ou arraste para uma posição",
    empty_page_title: "Comece escolhendo um bloco",
    empty_page_body: "Abra a paleta e toque num bloco. No computador também dá para arrastar até aqui.",
    drag_to_reorder: "Arraste para reordenar",
    move_up: "Mover para cima",
    move_down: "Mover para baixo",
    edit_block: "Editar no painel",
    duplicate: "Duplicar",
    remove: "Remover",
    image_missing: "Defina a URL da imagem no painel lateral",
    block_name,
    block_description,
    block_group,

    /* Inspector */
    settings: "Ajustes",
    block_tab: "Bloco",
    theme_tab: "Tema",
    nothing_selected: "Toque num bloco da página para editar as propriedades dele. Os textos você edita direto na página.",
    layout: "Layout",
    variant: "Variante",
    alignment: "Alinhamento",
    columns: "Colunas",
    orientation: "Orientação",
    ratio: "Proporção",
    icon: "Ícone",
    actions: "Ações",
    action: "Ação",
    button: "Botão",
    secondary_button: "Botão secundário",
    link_target: "Destino",
    link_target_of: |label| format!("Destino · {label}"),
    button_target: "Destino do botão",
    primary_target: "Destino do botão principal",
    secondary_target: "Destino do botão secundário",
    cta_target: "Destino do CTA",
    sticky: "Fixa no topo (na página publicada)",
    logo_url: "URL do logo",
    image_url: "URL da imagem",
    photo_url: "URL da foto",
    cover_url: "URL da capa",
    hero_image_url: "URL da imagem (variante Texto + imagem)",
    upload_image: "Enviar imagem",
    uploading: "Enviando…",
    upload_needs_account: "Entre para enviar imagens. Sem conta, use o endereço de uma imagem.",
    upload_failed: |error| format!("Não foi possível enviar a imagem: {error}"),
    image_not_placed: "O bloco mudou enquanto a imagem era enviada. Escolha a imagem de novo.",
    image: "Imagem",
    images: "Imagens",
    side: "Lado",
    alt_text: "Texto alternativo",
    links: "Links",
    link_columns: "Colunas de links",
    items: "Itens",
    included_items: "Itens inclusos",
    questions: "Perguntas",
    stats: "Números",
    paragraphs: "Parágrafos",
    steps: "Etapas",
    tabs: "Abas",
    paragraph_number: |n| format!("Parágrafo {n}"),
    column_number: |n| format!("Coluna {n}"),
    column_count: |n| {
        if n == 1 {
            "1 coluna".into()
        } else {
            format!("{n} colunas")
        }
    },
    tab_limit: |n| {
        if n == 1 {
            "Máximo de 1 aba.".into()
        } else {
            format!("Máximo de {n} abas.")
        }
    },
    tab_label: "Rótulo da aba",
    highlighted_column: "Coluna em destaque",
    no_column: "Nenhuma",
    headers: "Cabeçalhos",
    rows: "Linhas",
    author: "Autor",
    plans: "Planos",
    highlighted: "Em destaque",
    fields: "Campos",
    field_type: "Tipo",
    required: "Obrigatório",
    newsletter_note: "Aqui ele não envia nada. A página exportada envia, e o servidor dela guarda os e-mails em data/forms.jsonl. Ninguém é avisado.",
    form_note: "Aqui ele não envia nada. A página exportada envia, e o servidor dela guarda as mensagens em data/forms.jsonl. Ninguém é avisado.",
    testimonials: "Depoimentos",
    stars: "Estrelas",
    logos: "Logos",
    desaturate_logos: "Dessaturar os logos",
    people: "Pessoas",
    network: "Rede",
    address: "Endereço",
    remove_network: "Remover rede",
    video: "Vídeo",
    embed_url: "URL de incorporação",
    embed_url_help: "Use o endereço de incorporação (com /embed/), não o da barra do navegador. Ele começa com https://. Vazio, o bloco mostra a capa com o botão de play.",

    /* Inspector: buttons that add to a list */
    add_item: "+ Item",
    add_link: "+ Link",
    add_column: "+ Coluna",
    add_row: "+ Linha",
    add_question: "+ Pergunta",
    add_stat: "+ Número",
    add_paragraph: "+ Parágrafo",
    add_tab: "+ Aba",
    add_step: "+ Etapa",
    add_plan: "+ Plano",
    add_field: "+ Campo",
    add_testimonial: "+ Depoimento",
    add_logo: "+ Logo",
    add_person: "+ Pessoa",
    add_network: "+ Rede social",
    add_image: "+ Imagem",

    /* Theme */
    page: "Página",
    page_language: "Idioma da página",
    page_language_help: "Define o idioma que a página exportada informa a navegadores e buscadores. Não traduz os seus textos.",
    brand_color: "Cor de marca",
    hue: "Matiz",
    saturation: "Saturação",
    lightness: "Luminosidade",
    neutrals_and_shape: "Neutros e forma",
    neutral_hue: "Matiz dos neutros",
    rounding: "Arredondamento",
    font: "Fonte",
    dark_mode: "Modo escuro",
    presets: "Predefinições",
    violet: "Violeta",
    emerald: "Esmeralda",
    amber: "Âmbar",
    blue: "Azul",
    pink: "Rosa",
    graphite: "Grafite",

    /* Names of the choices each block offers */
    align,
    icon_name,
    ratio_name,
    font_name,
    navbar_variant,
    hero_variant,
    cta_variant,
    footer_variant,
    faq_variant,
    newsletter_variant,
    testimonials_variant,
    steps_orientation,
    image_side,
    cell_mark,
    field_kind,

    /* Copy given to what the inspector and the toolbar create */
    new_page_name: "Nova página",
    new_link: "Novo link",
    learn_more: "Saiba mais",
    talk_to_someone: "Falar com alguém",
    get_started: "Começar agora",
    new_item: "Novo item",
    first_item: "Primeiro item",
    new_column: "Nova coluna",
    new_benefit: "Novo benefício",
    new_benefit_description: "Descreva o benefício em uma frase.",
    new_question: "Nova pergunta?",
    new_answer: "A resposta vai aqui.",
    new_stat_label: "descreva a métrica",
    new_paragraph: "Novo parágrafo. Clique nele na página para editar.",
    new_tab: "Nova aba",
    new_tab_title: "Título da aba",
    new_tab_description: "Descreva o recurso em uma frase ou duas.",
    new_step: "Nova etapa",
    new_step_description: "O que acontece nesta etapa.",
    new_plan: "Novo plano",
    new_plan_price: "R$ 0",
    new_plan_period: "/mês",
    new_plan_description: "Para quem precisa de…",
    subscribe: "Assinar",
    new_field: "Novo campo",
    new_quote: "Escreva aqui o que a pessoa disse.",
    person_name: "Nome",
    person_role: "Cargo",
    person_role_city: "Cargo, cidade",
    customer: "Cliente",
    new_image_alt: "Imagem",
};

fn block_name(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Navbar => "Navegação",
        BlockKind::Hero => "Hero",
        BlockKind::Features => "Benefícios",
        BlockKind::Cta => "Chamada para ação",
        BlockKind::Footer => "Rodapé",
        BlockKind::Faq => "Perguntas frequentes",
        BlockKind::Checklist => "Lista de itens",
        BlockKind::Stats => "Números",
        BlockKind::RichText => "Texto",
        BlockKind::Comparison => "Comparativo",
        BlockKind::FeatureTabs => "Abas de recursos",
        BlockKind::Steps => "Passo a passo",
        BlockKind::SplitContent => "Texto + imagem",
        BlockKind::Quote => "Citação",
        BlockKind::Pricing => "Planos",
        BlockKind::Newsletter => "Captura de e-mail",
        BlockKind::ContactForm => "Formulário de contato",
        BlockKind::Testimonials => "Depoimentos",
        BlockKind::LogoCloud => "Logos de clientes",
        BlockKind::Team => "Equipe",
        BlockKind::Gallery => "Galeria",
        BlockKind::Video => "Vídeo",
    }
}

fn block_description(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Navbar => "Barra superior com logo, links e CTA",
        BlockKind::Hero => "Primeira dobra: título, subtítulo e ação",
        BlockKind::Features => "Grade de benefícios com ícone",
        BlockKind::Cta => "Faixa de conversão",
        BlockKind::Footer => "Rodapé com colunas de links",
        BlockKind::Faq => "Accordion de perguntas e respostas",
        BlockKind::Checklist => "Lista com marcadores de check",
        BlockKind::Stats => "Métricas em destaque",
        BlockKind::RichText => "Bloco de texto corrido",
        BlockKind::Comparison => "Tabela de recursos por coluna",
        BlockKind::FeatureTabs => "Abas com texto e imagem por recurso",
        BlockKind::Steps => "Etapas numeradas de um processo",
        BlockKind::SplitContent => "Texto de um lado, imagem do outro",
        BlockKind::Quote => "Citação grande com autor",
        BlockKind::Pricing => "Cards de planos com preço e CTA",
        BlockKind::Newsletter => "Campo de e-mail e botão",
        BlockKind::ContactForm => "Campos de contato e envio",
        BlockKind::Testimonials => "Depoimentos com avatar e nota",
        BlockKind::LogoCloud => "Faixa de logos de clientes",
        BlockKind::Team => "Grade de pessoas com foto e cargo",
        BlockKind::Gallery => "Mosaico de imagens com legenda",
        BlockKind::Video => "Player incorporado ou capa com play",
    }
}

fn block_group(group: BlockGroup) -> &'static str {
    match group {
        BlockGroup::Essentials => "Essenciais",
        BlockGroup::Content => "Conteúdo",
        BlockGroup::Conversion => "Conversão",
        BlockGroup::SocialProof => "Prova social",
        BlockGroup::Media => "Mídia",
    }
}

fn align(choice: Align) -> &'static str {
    match choice {
        Align::Left => "Esquerda",
        Align::Center => "Centro",
    }
}

fn icon_name(icon: IconName) -> &'static str {
    match icon {
        IconName::Check => "Check",
        IconName::Shield => "Escudo",
        IconName::Heart => "Coração",
        IconName::Zap => "Raio",
        IconName::Star => "Estrela",
        IconName::Clock => "Relógio",
        IconName::Users => "Pessoas",
        IconName::MessageCircle => "Mensagem",
        IconName::TrendingUp => "Crescimento",
        IconName::Sparkles => "Brilho",
        IconName::Bell => "Sino",
        IconName::Mail => "E-mail",
        IconName::Lock => "Cadeado",
        IconName::Rocket => "Foguete",
        IconName::Target => "Alvo",
        IconName::ThumbsUp => "Curtida",
    }
}

fn ratio_name(choice: Ratio) -> &'static str {
    match choice {
        Ratio::Square => "Quadrado",
        Ratio::Video => "16:9",
        Ratio::Portrait => "Retrato",
    }
}

fn font_name(font: FontChoice) -> &'static str {
    match font {
        FontChoice::System => "Sistema",
        FontChoice::Inter => "Inter",
        FontChoice::Serif => "Serifada",
        FontChoice::Mono => "Monoespaçada",
    }
}

fn navbar_variant(choice: NavbarVariant) -> &'static str {
    match choice {
        NavbarVariant::Simple => "Simples",
        NavbarVariant::WithCta => "Com CTA",
    }
}

fn hero_variant(choice: HeroVariant) -> &'static str {
    match choice {
        HeroVariant::Centered => "Centralizado",
        HeroVariant::Split => "Texto + imagem",
        HeroVariant::WithEyebrow => "Com destaque",
    }
}

fn cta_variant(choice: CtaVariant) -> &'static str {
    match choice {
        CtaVariant::Band => "Faixa",
        CtaVariant::Card => "Card",
    }
}

fn footer_variant(choice: FooterVariant) -> &'static str {
    match choice {
        FooterVariant::Columns => "Colunas",
        FooterVariant::Minimal => "Minimalista",
    }
}

fn faq_variant(choice: FaqVariant) -> &'static str {
    match choice {
        FaqVariant::Plain => "Lista",
        FaqVariant::Card => "Cards",
    }
}

fn newsletter_variant(choice: NewsletterVariant) -> &'static str {
    match choice {
        NewsletterVariant::Band => "Faixa",
        NewsletterVariant::Card => "Card",
    }
}

fn testimonials_variant(choice: TestimonialsVariant) -> &'static str {
    match choice {
        TestimonialsVariant::Grid => "Grade",
        TestimonialsVariant::Single => "Destaque",
    }
}

fn steps_orientation(choice: StepsOrientation) -> &'static str {
    match choice {
        StepsOrientation::Vertical => "Vertical",
        StepsOrientation::Horizontal => "Horizontal",
    }
}

fn image_side(choice: ImageSide) -> &'static str {
    match choice {
        ImageSide::Left => "Imagem à esquerda",
        ImageSide::Right => "Imagem à direita",
    }
}

fn cell_mark(choice: CellMark) -> &'static str {
    match choice {
        CellMark::Yes => "Sim",
        CellMark::No => "Não",
        CellMark::Partial => "Parcial",
        CellMark::Text => "Texto",
    }
}

fn field_kind(choice: FieldKind) -> &'static str {
    match choice {
        FieldKind::Text => "Texto",
        FieldKind::Email => "E-mail",
        FieldKind::Phone => "Telefone",
        FieldKind::LongText => "Texto longo",
    }
}

/// A limit in the unit people know it by.
fn size(kb: u32) -> String {
    match kb % 1024 {
        0 => format!("{} MB", kb / 1024),
        _ => format!("{kb} KB"),
    }
}

fn duration(seconds: u32) -> String {
    let (n, one, many) = if seconds < 60 {
        (seconds, "segundo", "segundos")
    } else {
        (seconds.div_ceil(60), "minuto", "minutos")
    };
    format!("{n} {}", if n == 1 { one } else { many })
}
