//! English. The reference catalog, and the fallback.

use pb_model::FontChoice;
use pb_model::blocks::*;

use crate::Messages;

pub static EN: Messages = Messages {
    /* Page */
    loading: "Loading…",
    page_not_found: "Page not found",
    open_failed: |error| format!("Could not open the editor: {error}"),

    /* Toolbar */
    language: "Interface language",
    page_name: "Page name",
    switch_page: "Switch page",
    new_page: "New",
    new_page_hint: "Create a new page",
    desktop: "Desktop",
    tablet: "Tablet",
    mobile: "Mobile",
    saved: "Saved",
    unsaved: "Unsaved",
    draft: "Not saved yet",
    kept: "Draft in this browser",
    saving: "Saving…",
    save_failed: |error| format!("Could not save: {error}"),
    page_open_failed: |error| format!("Could not open the page: {error}"),
    export_failed: |error| format!("Could not export: {error}"),
    delete_page: "Delete",
    delete_page_hint: "Delete this page",
    delete_page_confirm: |name| format!("Delete “{name}”?"),
    delete_page_warning: "The page is deleted for good. This cannot be undone.",
    delete_page_failed: |error| format!("Could not delete the page: {error}"),
    undo: "Undo",
    undo_hint: "Undo (Ctrl+Z)",
    redo: "Redo",
    redo_hint: "Redo (Ctrl+Shift+Z)",
    deploy_configs: "deploy configs",
    deploy_configs_hint: "Adds a Dockerfile, docker-compose and fly.toml to the zip",
    export: "Export",

    /* Account */
    sign_in: "Sign in with GitHub",
    guest_notice: "This draft is only in this browser. Sign in to save it to your account and open it anywhere.",
    sign_in_cancelled: "You cancelled the sign-in. Your draft is still here.",
    sign_in_expired: "The sign-in expired or was opened in another tab. Try again.",
    sign_in_unavailable: "Could not reach GitHub to sign you in. Try again in a few minutes.",
    account: "Account",
    signed_in_as: |login| format!("Signed in as {login}, with GitHub."),
    sign_out: "Sign out",
    sign_out_everywhere: "Sign out of all devices",
    delete_account: "Delete account",
    delete_account_warning: |login| {
        format!(
            "This deletes your account and all its pages for good. Export the ones you want to keep first. To confirm, type {login}."
        )
    },
    delete_account_confirm: "Delete everything",
    cancel: "Cancel",
    account_failed: |error| format!("That did not work: {error}"),
    recover_failed: |error| {
        format!(
            "Your unsaved work is still in this browser, but could not be saved to your account: {error}"
        )
    },

    /* Limits and errors */
    error_not_found: "this page no longer exists.",
    error_signed_out: "your session ended. Your edits stay in this browser until you sign in again.",
    error_wrong_confirmation: "the name does not match your account.",
    error_invalid_page: "the page has a value that cannot be stored.",
    error_newer_format: "a newer version of Itzamna saved this page, so nothing was changed. The server needs an update. If it already got one, reload this tab.",
    error_too_many_pages: |limit| {
        format!("you reached the limit of {limit} pages. Delete one you no longer need.")
    },
    error_page_too_large: |limit_kb| {
        format!(
            "the page is over the limit of {limit_kb} KB. Use image URLs instead of pasted images."
        )
    },
    error_page_too_complex: "this page has too many items. Remove some, or split it into two pages.",
    error_storage_full: "the server is out of space. Export the page to keep your work.",
    error_not_an_image: "this file is not a PNG, JPEG, GIF or WebP image.",
    error_image_too_large: |limit_kb| {
        format!("the image is too large. The limit is {}.", size(limit_kb))
    },
    error_too_many_pixels: |limit_mp| {
        format!("the image has too many pixels. The limit is {limit_mp} megapixels.")
    },
    error_too_many_images: |limit| {
        format!(
            "your account reached the limit of {limit} images. An image that no page uses is deleted after a while."
        )
    },
    error_image_space_full: |limit_mb| {
        format!(
            "the images in your account take all of its {limit_mb} MB. An image that no page uses is deleted after a while."
        )
    },
    error_no_room_for_images: "the server has no room for more images. You can still use the address of an image.",
    error_images_off: "this server does not take images. Use the address of an image.",
    error_export_too_large: |limit_mb| {
        format!("the images of this page are over the {limit_mb} MB of an export.")
    },
    error_rate_limited: |seconds| format!("too many requests. Try again in {}.", duration(seconds)),
    error_internal: "the server had a problem. Try again in a moment.",
    error_browser_storage: "this browser did not keep the draft. Export the page or sign in to keep your work.",
    error_unreachable: "the server did not answer. Check your connection and try again.",

    /* Palette and canvas */
    blocks: "Blocks",
    close: "Close",
    add_block_hint: "Tap to add to the end of the page, or drag it into place",
    empty_page_title: "Start by choosing a block",
    empty_page_body: "Open the palette and tap a block. On a computer you can also drag one here.",
    drag_to_reorder: "Drag to reorder",
    move_up: "Move up",
    move_down: "Move down",
    edit_block: "Edit in the panel",
    duplicate: "Duplicate",
    remove: "Remove",
    image_missing: "Set the image URL in the side panel",
    block_name,
    block_description,
    block_group,

    /* Inspector */
    settings: "Settings",
    block_tab: "Block",
    theme_tab: "Theme",
    nothing_selected: "Tap a block on the page to edit its properties. You edit the text right on the page.",
    layout: "Layout",
    variant: "Variant",
    alignment: "Alignment",
    columns: "Columns",
    orientation: "Orientation",
    ratio: "Aspect ratio",
    icon: "Icon",
    actions: "Actions",
    action: "Action",
    button: "Button",
    secondary_button: "Secondary button",
    link_target: "Link",
    link_target_of: |label| format!("Link · {label}"),
    button_target: "Button link",
    primary_target: "Primary button link",
    secondary_target: "Secondary button link",
    cta_target: "CTA link",
    sticky: "Sticks to the top (on the published page)",
    logo_url: "Logo URL",
    image_url: "Image URL",
    photo_url: "Photo URL",
    cover_url: "Cover URL",
    hero_image_url: "Image URL (Text + image variant)",
    upload_image: "Upload image",
    uploading: "Uploading…",
    upload_needs_account: "Sign in to upload images. Without an account, use the address of an image.",
    upload_failed: |error| format!("Could not upload the image: {error}"),
    image_not_placed: "The block changed while the image was being uploaded. Choose the image again.",
    image: "Image",
    images: "Images",
    side: "Side",
    alt_text: "Alt text",
    links: "Links",
    link_columns: "Link columns",
    items: "Items",
    included_items: "What's included",
    questions: "Questions",
    stats: "Numbers",
    paragraphs: "Paragraphs",
    steps: "Steps",
    tabs: "Tabs",
    paragraph_number: |n| format!("Paragraph {n}"),
    column_number: |n| format!("Column {n}"),
    column_count: |n| {
        if n == 1 {
            "1 column".into()
        } else {
            format!("{n} columns")
        }
    },
    tab_limit: |n| {
        if n == 1 {
            "Up to 1 tab.".into()
        } else {
            format!("Up to {n} tabs.")
        }
    },
    tab_label: "Tab label",
    highlighted_column: "Highlighted column",
    no_column: "None",
    headers: "Headers",
    rows: "Rows",
    author: "Author",
    plans: "Plans",
    highlighted: "Highlighted",
    fields: "Fields",
    field_type: "Type",
    required: "Required",
    newsletter_note: "It does not send anything here. The exported page does, and its server keeps the emails in data/forms.jsonl. Nobody is notified.",
    form_note: "It does not send anything here. The exported page does, and its server keeps the messages in data/forms.jsonl. Nobody is notified.",
    testimonials: "Testimonials",
    stars: "Stars",
    logos: "Logos",
    desaturate_logos: "Desaturate the logos",
    people: "People",
    network: "Network",
    address: "Address",
    remove_network: "Remove network",
    video: "Video",
    embed_url: "Embed URL",
    embed_url_help: "Use the embed address (with /embed/), not the one in the browser's address bar. It starts with https://. While it is empty, the block shows the cover with a play button.",

    /* Inspector: buttons that add to a list */
    add_item: "+ Item",
    add_link: "+ Link",
    add_column: "+ Column",
    add_row: "+ Row",
    add_question: "+ Question",
    add_stat: "+ Number",
    add_paragraph: "+ Paragraph",
    add_tab: "+ Tab",
    add_step: "+ Step",
    add_plan: "+ Plan",
    add_field: "+ Field",
    add_testimonial: "+ Testimonial",
    add_logo: "+ Logo",
    add_person: "+ Person",
    add_network: "+ Social network",
    add_image: "+ Image",

    /* Theme */
    page: "Page",
    page_language: "Page language",
    page_language_help: "Sets the language the exported page declares to browsers and search engines. It does not translate your text.",
    brand_color: "Brand color",
    hue: "Hue",
    saturation: "Saturation",
    lightness: "Lightness",
    neutrals_and_shape: "Neutrals and shape",
    neutral_hue: "Neutral hue",
    rounding: "Rounding",
    font: "Font",
    dark_mode: "Dark mode",
    presets: "Presets",
    violet: "Violet",
    emerald: "Emerald",
    amber: "Amber",
    blue: "Blue",
    pink: "Pink",
    graphite: "Graphite",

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
    new_page_name: "New page",
    new_link: "New link",
    learn_more: "Learn more",
    talk_to_someone: "Talk to someone",
    get_started: "Get started",
    new_item: "New item",
    first_item: "First item",
    new_column: "New column",
    new_benefit: "New benefit",
    new_benefit_description: "Describe the benefit in one sentence.",
    new_question: "New question?",
    new_answer: "The answer goes here.",
    new_stat_label: "describe the metric",
    new_paragraph: "New paragraph. Click it on the page to edit.",
    new_tab: "New tab",
    new_tab_title: "Tab title",
    new_tab_description: "Describe the feature in a sentence or two.",
    new_step: "New step",
    new_step_description: "What happens in this step.",
    new_plan: "New plan",
    new_plan_price: "$0",
    new_plan_period: "/month",
    new_plan_description: "For anyone who needs…",
    subscribe: "Subscribe",
    new_field: "New field",
    new_quote: "Write what the person said here.",
    person_name: "Name",
    person_role: "Role",
    person_role_city: "Role, city",
    customer: "Customer",
    new_image_alt: "Image",
};

fn block_name(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Navbar => "Navigation",
        BlockKind::Hero => "Hero",
        BlockKind::Features => "Benefits",
        BlockKind::Cta => "Call to action",
        BlockKind::Footer => "Footer",
        BlockKind::Faq => "FAQ",
        BlockKind::Checklist => "Checklist",
        BlockKind::Stats => "Numbers",
        BlockKind::RichText => "Text",
        BlockKind::Comparison => "Comparison",
        BlockKind::FeatureTabs => "Feature tabs",
        BlockKind::Steps => "Step by step",
        BlockKind::SplitContent => "Text + image",
        BlockKind::Quote => "Quote",
        BlockKind::Pricing => "Pricing",
        BlockKind::Newsletter => "Email capture",
        BlockKind::ContactForm => "Contact form",
        BlockKind::Testimonials => "Testimonials",
        BlockKind::LogoCloud => "Customer logos",
        BlockKind::Team => "Team",
        BlockKind::Gallery => "Gallery",
        BlockKind::Video => "Video",
    }
}

fn block_description(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Navbar => "Top bar with logo, links and CTA",
        BlockKind::Hero => "Above the fold: title, subtitle and action",
        BlockKind::Features => "Grid of benefits with icons",
        BlockKind::Cta => "Conversion band",
        BlockKind::Footer => "Footer with columns of links",
        BlockKind::Faq => "Accordion of questions and answers",
        BlockKind::Checklist => "List with check marks",
        BlockKind::Stats => "Metrics that stand out",
        BlockKind::RichText => "Running text",
        BlockKind::Comparison => "Table of features by column",
        BlockKind::FeatureTabs => "Tabs with text and image per feature",
        BlockKind::Steps => "Numbered steps of a process",
        BlockKind::SplitContent => "Text on one side, image on the other",
        BlockKind::Quote => "Large quote with its author",
        BlockKind::Pricing => "Plan cards with price and CTA",
        BlockKind::Newsletter => "Email field and button",
        BlockKind::ContactForm => "Contact fields and submit",
        BlockKind::Testimonials => "Testimonials with avatar and rating",
        BlockKind::LogoCloud => "Strip of customer logos",
        BlockKind::Team => "Grid of people with photo and role",
        BlockKind::Gallery => "Mosaic of images with captions",
        BlockKind::Video => "Embedded player, or a cover with play",
    }
}

fn block_group(group: BlockGroup) -> &'static str {
    match group {
        BlockGroup::Essentials => "Essentials",
        BlockGroup::Content => "Content",
        BlockGroup::Conversion => "Conversion",
        BlockGroup::SocialProof => "Social proof",
        BlockGroup::Media => "Media",
    }
}

fn align(choice: Align) -> &'static str {
    match choice {
        Align::Left => "Left",
        Align::Center => "Center",
    }
}

fn icon_name(icon: IconName) -> &'static str {
    match icon {
        IconName::Check => "Check",
        IconName::Shield => "Shield",
        IconName::Heart => "Heart",
        IconName::Zap => "Lightning",
        IconName::Star => "Star",
        IconName::Clock => "Clock",
        IconName::Users => "People",
        IconName::MessageCircle => "Message",
        IconName::TrendingUp => "Growth",
        IconName::Sparkles => "Sparkles",
        IconName::Bell => "Bell",
        IconName::Mail => "Email",
        IconName::Lock => "Lock",
        IconName::Rocket => "Rocket",
        IconName::Target => "Target",
        IconName::ThumbsUp => "Thumbs up",
    }
}

fn ratio_name(choice: Ratio) -> &'static str {
    match choice {
        Ratio::Square => "Square",
        Ratio::Video => "16:9",
        Ratio::Portrait => "Portrait",
    }
}

fn font_name(font: FontChoice) -> &'static str {
    match font {
        FontChoice::System => "System",
        FontChoice::Inter => "Inter",
        FontChoice::Serif => "Serif",
        FontChoice::Mono => "Monospace",
    }
}

fn navbar_variant(choice: NavbarVariant) -> &'static str {
    match choice {
        NavbarVariant::Simple => "Simple",
        NavbarVariant::WithCta => "With CTA",
    }
}

fn hero_variant(choice: HeroVariant) -> &'static str {
    match choice {
        HeroVariant::Centered => "Centered",
        HeroVariant::Split => "Text + image",
        HeroVariant::WithEyebrow => "With badge",
    }
}

fn cta_variant(choice: CtaVariant) -> &'static str {
    match choice {
        CtaVariant::Band => "Band",
        CtaVariant::Card => "Card",
    }
}

fn footer_variant(choice: FooterVariant) -> &'static str {
    match choice {
        FooterVariant::Columns => "Columns",
        FooterVariant::Minimal => "Minimal",
    }
}

fn faq_variant(choice: FaqVariant) -> &'static str {
    match choice {
        FaqVariant::Plain => "List",
        FaqVariant::Card => "Cards",
    }
}

fn newsletter_variant(choice: NewsletterVariant) -> &'static str {
    match choice {
        NewsletterVariant::Band => "Band",
        NewsletterVariant::Card => "Card",
    }
}

fn testimonials_variant(choice: TestimonialsVariant) -> &'static str {
    match choice {
        TestimonialsVariant::Grid => "Grid",
        TestimonialsVariant::Single => "Spotlight",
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
        ImageSide::Left => "Image on the left",
        ImageSide::Right => "Image on the right",
    }
}

fn cell_mark(choice: CellMark) -> &'static str {
    match choice {
        CellMark::Yes => "Yes",
        CellMark::No => "No",
        CellMark::Partial => "Partial",
        CellMark::Text => "Text",
    }
}

fn field_kind(choice: FieldKind) -> &'static str {
    match choice {
        FieldKind::Text => "Text",
        FieldKind::Email => "Email",
        FieldKind::Phone => "Phone",
        FieldKind::LongText => "Long text",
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
        (seconds, "second", "seconds")
    } else {
        (seconds.div_ceil(60), "minute", "minutes")
    };
    format!("{n} {}", if n == 1 { one } else { many })
}
