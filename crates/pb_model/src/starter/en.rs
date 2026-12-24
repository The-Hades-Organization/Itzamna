//! Starter copy in English.

use crate::blocks::*;

pub const PAGE_NAME: &str = "My landing page";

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
        brand: "Your Brand".into(),
        logo_url: None,
        links: vec![
            Link::new("Features", "#recursos"),
            Link::new("Benefits", "#beneficios"),
            Link::new("FAQ", "#faq"),
        ],
        cta: Link::new("Get started", "#cta"),
        sticky: true,
    }
}

fn hero() -> HeroProps {
    HeroProps {
        variant: HeroVariant::WithEyebrow,
        eyebrow: "New".into(),
        title: "A headline that says exactly what you deliver".into(),
        subtitle: "One short line on who it's for, what problem it solves, and why it's worth \
                   the click."
            .into(),
        primary_cta: Link::new("Get started", "#cta"),
        secondary_cta: Some(Link::new("See how it works", "#recursos")),
        image_url: None,
        align: Align::Center,
    }
}

fn features() -> FeaturesProps {
    FeaturesProps {
        eyebrow: "Benefits".into(),
        title: "What makes this different".into(),
        subtitle: "Three reasons your team ships faster.".into(),
        columns: Columns::Three,
        items: vec![
            FeatureItem {
                icon: IconName::Zap,
                title: "Continuous delivery".into(),
                description: "From commit to live in minutes, with no manual steps.".into(),
            },
            FeatureItem {
                icon: IconName::Shield,
                title: "Secure by default".into(),
                description: "Auto-renewing TLS, versioned secrets, and per-team access.".into(),
            },
            FeatureItem {
                icon: IconName::TrendingUp,
                title: "Scales without surprises".into(),
                description: "Your infrastructure keeps up with traffic, and nobody has to be \
                              on call for it."
                    .into(),
            },
        ],
    }
}

fn cta() -> CtaProps {
    CtaProps {
        variant: CtaVariant::Band,
        title: "Ready to get started?".into(),
        subtitle: "From repository to first deploy in under two minutes.".into(),
        primary_cta: Link::new("Create my account", "#"),
        secondary_cta: None,
    }
}

fn footer() -> FooterProps {
    FooterProps {
        variant: FooterVariant::Columns,
        brand: "Your Brand".into(),
        tagline: "Infrastructure that stays out of your team's way.".into(),
        columns: vec![
            FooterColumn {
                title: "Product".into(),
                links: vec![
                    Link::new("Features", "#recursos"),
                    Link::new("Benefits", "#beneficios"),
                ],
            },
            FooterColumn {
                title: "Legal".into(),
                links: vec![
                    Link::new("Terms of use", "/terms"),
                    Link::new("Privacy", "/privacy"),
                ],
            },
        ],
        copyright: "© 2026 Your Brand. All rights reserved.".into(),
    }
}

fn faq() -> FaqProps {
    FaqProps {
        variant: FaqVariant::Plain,
        eyebrow: "FAQ".into(),
        title: "Frequently asked questions".into(),
        subtitle: String::new(),
        items: vec![
            FaqItem {
                question: "Do I need to change my code?".into(),
                answer: "No. We read your Dockerfile, or detect the stack for you when there \
                         isn't one."
                    .into(),
            },
            FaqItem {
                question: "Does it work with my cloud?".into(),
                answer: "Yes. You connect your own account, and the resources stay yours.".into(),
            },
            FaqItem {
                question: "What if I want to leave?".into(),
                answer: "Export everything as code and take it anywhere. No exit fee, no \
                         minimum term."
                    .into(),
            },
        ],
    }
}

fn checklist() -> ChecklistProps {
    ChecklistProps {
        eyebrow: "Included".into(),
        title: "Everything you get".into(),
        subtitle: "No extra cost and no fine print.".into(),
        icon: IconName::Check,
        columns: ChecklistColumns::Two,
        items: vec![
            "Automatic deploy on every push".into(),
            "Preview environment for every pull request".into(),
            "Rollback to any previous version".into(),
            "Logs and metrics kept for 30 days".into(),
            "Auto-renewing TLS certificate".into(),
            "Alerts on Slack and by email".into(),
        ],
    }
}

fn stats() -> StatsProps {
    StatsProps {
        title: "Numbers that matter".into(),
        subtitle: String::new(),
        columns: Columns::Three,
        items: vec![
            StatItem {
                value: "-72%".into(),
                label: "time from commit to production".into(),
            },
            StatItem {
                value: "3 min".into(),
                label: "from first push to live".into(),
            },
            StatItem {
                value: "99.95%".into(),
                label: "uptime over the last 12 months".into(),
            },
        ],
    }
}

fn rich_text() -> RichTextProps {
    RichTextProps {
        title: "About".into(),
        paragraphs: vec![
            "Write the text that puts your offer in context. This block takes as many \
             paragraphs as you need and is the right place for longer explanations."
                .into(),
            "A second paragraph, for when one isn't enough.".into(),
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
        eyebrow: "Comparison".into(),
        title: "How we compare".into(),
        subtitle: String::new(),
        columns: vec!["With us".into(), "The old way".into()],
        highlight: 0,
        rows: vec![
            ComparisonRow {
                label: "Deploy on every push".into(),
                cells: vec![yes(), no()],
            },
            ComparisonRow {
                label: "Preview for every pull request".into(),
                cells: vec![yes(), no()],
            },
            ComparisonRow {
                label: "One-click rollback".into(),
                cells: vec![yes(), partial()],
            },
            ComparisonRow {
                label: "Monthly cost".into(),
                cells: vec![
                    ComparisonCell {
                        mark: CellMark::Text,
                        text: "From $19".into(),
                    },
                    ComparisonCell {
                        mark: CellMark::Text,
                        text: "Your team's hours spent on \
                                                                  YAML"
                            .into(),
                    },
                ],
            },
        ],
        note: String::new(),
    }
}

fn feature_tabs() -> FeatureTabsProps {
    FeatureTabsProps {
        eyebrow: "Features".into(),
        title: "Everything in one place".into(),
        subtitle: String::new(),
        tabs: vec![
            FeatureTab {
                label: "Deploys".into(),
                title: "From push to live, hands off".into(),
                description: "Connect your repository and every merge to main becomes a version \
                              in production."
                    .into(),
                bullets: vec![
                    "Preview environment for every pull request".into(),
                    "Rollback to any previous version".into(),
                ],
                image_url: None,
            },
            FeatureTab {
                label: "Observability".into(),
                title: "See what happened without logging into a server".into(),
                description: "Logs, metrics, and traces on one screen, already linked by \
                              request ID."
                    .into(),
                bullets: vec![
                    "30-day retention".into(),
                    "Slack alert when errors spike".into(),
                ],
                image_url: None,
            },
            FeatureTab {
                label: "Integrations".into(),
                title: "Works with what you already use".into(),
                description: "GitHub, GitLab, Slack, and your cloud provider, with no plugins \
                              and no glue code."
                    .into(),
                bullets: vec![
                    "Inbound and outbound webhooks".into(),
                    "Full parity between CLI and API".into(),
                ],
                image_url: None,
            },
        ],
    }
}

fn steps() -> StepsProps {
    StepsProps {
        eyebrow: "How it works".into(),
        title: "Three steps and you're live".into(),
        subtitle: String::new(),
        orientation: StepsOrientation::Horizontal,
        items: vec![
            StepItem {
                title: "Connect your repository".into(),
                description: "One click on GitHub or GitLab. We detect the stack.".into(),
            },
            StepItem {
                title: "Pick a region".into(),
                description: "Add environment variables if you have any. Everything else has a \
                              sensible default."
                    .into(),
            },
            StepItem {
                title: "Push".into(),
                description: "From then on, every commit to main goes live as a new version."
                    .into(),
            },
        ],
    }
}

fn split_content() -> SplitContentProps {
    SplitContentProps {
        eyebrow: String::new(),
        title: "Built to fit your workflow".into(),
        paragraphs: vec![
            "This block pairs a short explanation with an image beside it. It's the most \
             reusable layout on the page: introduce a feature, tell your company's story, or \
             walk through a step."
                .into(),
        ],
        bullets: vec![
            "Runs in your own cloud account".into(),
            "Full parity between CLI and API".into(),
            "Cancel anytime".into(),
        ],
        image_url: None,
        image_alt: String::new(),
        image_side: ImageSide::Right,
        ratio: Ratio::Video,
        cta: Some(Link::new("Get started", "#")),
    }
}

fn quote() -> QuoteProps {
    QuoteProps {
        quote: "The difference wasn't shipping faster. We stopped being afraid to ship.".into(),
        author: "Maya Collins".into(),
        role: "Tech lead, Austin".into(),
        avatar_url: None,
    }
}

fn pricing() -> PricingProps {
    PricingProps {
        eyebrow: "Pricing".into(),
        title: "Choose how to start".into(),
        subtitle: "No lock-in. Switch plans or cancel whenever you like.".into(),
        plans: vec![
            PricingPlan {
                name: "Starter".into(),
                price: "$19".into(),
                period: "/month".into(),
                description: "For teams just getting started.".into(),
                features: vec![
                    "Up to 3 projects".into(),
                    "Automatic deploy on every push".into(),
                    "7 days of logs".into(),
                ],
                cta: Link::new("Get started", "#"),
                highlight: false,
                badge: String::new(),
            },
            PricingPlan {
                name: "Pro".into(),
                price: "$49".into(),
                period: "/month".into(),
                description: "The plan most teams choose.".into(),
                features: vec![
                    "Unlimited projects".into(),
                    "Preview environments".into(),
                    "30 days of logs and metrics".into(),
                    "Priority support".into(),
                ],
                cta: Link::new("Subscribe", "#"),
                highlight: true,
                badge: "Most popular".into(),
            },
            PricingPlan {
                name: "Enterprise".into(),
                price: "Contact us".into(),
                period: String::new(),
                description: "For larger teams running at scale.".into(),
                features: vec![
                    "Everything in Pro".into(),
                    "SSO and team permissions".into(),
                    "Runs in your own cloud account".into(),
                ],
                cta: Link::new("Talk to sales", "#"),
                highlight: false,
                badge: String::new(),
            },
        ],
        note: "Prices include taxes.".into(),
    }
}

fn newsletter() -> NewsletterProps {
    NewsletterProps {
        variant: NewsletterVariant::Band,
        title: "Get the latest updates".into(),
        subtitle: "One email a month with what changed on the platform.".into(),
        placeholder: "you@example.com".into(),
        button_label: "Sign me up".into(),
        note: "No spam. Unsubscribe anytime.".into(),
    }
}

fn contact_form() -> ContactFormProps {
    ContactFormProps {
        eyebrow: "Contact".into(),
        title: "Get in touch".into(),
        subtitle: "We reply within one business day.".into(),
        fields: vec![
            FormField {
                label: "Name".into(),
                placeholder: "What should we call you?".into(),
                kind: FieldKind::Text,
                required: true,
            },
            FormField {
                label: "Email".into(),
                placeholder: "you@example.com".into(),
                kind: FieldKind::Email,
                required: true,
            },
            FormField {
                label: "Phone".into(),
                placeholder: "(555) 555-0100".into(),
                kind: FieldKind::Phone,
                required: false,
            },
            FormField {
                label: "Message".into(),
                placeholder: "Tell us what you need".into(),
                kind: FieldKind::LongText,
                required: true,
            },
        ],
        button_label: "Send".into(),
        note: "By sending this, you agree to be contacted about your request.".into(),
    }
}

fn testimonials() -> TestimonialsProps {
    TestimonialsProps {
        variant: TestimonialsVariant::Grid,
        eyebrow: "Testimonials".into(),
        title: "Hear it from our customers".into(),
        subtitle: String::new(),
        columns: Columns::Three,
        items: vec![
            Testimonial {
                quote: "I set it up in an afternoon. A week later the team was shipping twice a \
                        day."
                    .into(),
                name: "Maya Collins".into(),
                role: "Tech lead, Austin".into(),
                avatar_url: None,
                rating: 5,
            },
            Testimonial {
                quote: "Pull request previews were what won us over. Reviews change when you \
                        can see the thing running."
                    .into(),
                name: "Marcus Reed".into(),
                role: "Head of engineering".into(),
                avatar_url: None,
                rating: 5,
            },
            Testimonial {
                quote: "There are only three of us and it still made sense. You don't need a \
                        platform team."
                    .into(),
                name: "Julia Novak".into(),
                role: "Developer".into(),
                avatar_url: None,
                rating: 4,
            },
        ],
    }
}

fn logo_cloud() -> LogoCloudProps {
    LogoCloudProps {
        title: "Companies that trust us".into(),
        grayscale: true,
        items: vec![
            LogoItem {
                alt: "Customer 1".into(),
                image_url: String::new(),
            },
            LogoItem {
                alt: "Customer 2".into(),
                image_url: String::new(),
            },
            LogoItem {
                alt: "Customer 3".into(),
                image_url: String::new(),
            },
            LogoItem {
                alt: "Customer 4".into(),
                image_url: String::new(),
            },
            LogoItem {
                alt: "Customer 5".into(),
                image_url: String::new(),
            },
        ],
    }
}

fn team() -> TeamProps {
    TeamProps {
        eyebrow: "Team".into(),
        title: "The people behind it".into(),
        subtitle: String::new(),
        columns: Columns::Three,
        members: vec![
            TeamMember {
                name: "Maya Collins".into(),
                role: "Founder".into(),
                bio: "Fifteen years building platforms.".into(),
                photo_url: None,
                socials: Vec::new(),
            },
            TeamMember {
                name: "Marcus Reed".into(),
                role: "Product".into(),
                bio: "Makes sure nothing needs a manual.".into(),
                photo_url: None,
                socials: Vec::new(),
            },
            TeamMember {
                name: "Julia Novak".into(),
                role: "Support".into(),
                bio: "Answers before you have to ask twice.".into(),
                photo_url: None,
                socials: Vec::new(),
            },
        ],
    }
}

fn gallery() -> GalleryProps {
    GalleryProps {
        eyebrow: String::new(),
        title: "Gallery".into(),
        subtitle: String::new(),
        columns: Columns::Three,
        ratio: Ratio::Square,
        items: (1..=6)
            .map(|i| GalleryItem {
                image_url: String::new(),
                alt: format!("Image {i}"),
                caption: String::new(),
            })
            .collect(),
    }
}

fn video() -> VideoProps {
    VideoProps {
        eyebrow: String::new(),
        title: "See how it works".into(),
        subtitle: "Two minutes, straight to the point.".into(),
        embed_url: String::new(),
        thumbnail_url: None,
        ratio: Ratio::Video,
        caption: String::new(),
    }
}
