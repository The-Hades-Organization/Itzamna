use serde::{Deserialize, Serialize};

/// A color in the OKLCH space, the way Tailwind v4 and shadcn use it.
///
/// `l` is lightness in percent (0..100), `c` is chroma (0..~0.4) and `h` is the
/// hue in degrees (0..360).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
}

impl Oklch {
    pub const fn new(l: f32, c: f32, h: f32) -> Self {
        Self { l, c, h }
    }

    /// Serializes as a CSS `oklch(...)` value.
    pub fn to_css(self) -> String {
        format!("oklch({:.2}% {:.4} {:.2})", self.l, self.c, self.h)
    }

    /// Readable text over this color: light over dark colors, dark over light ones.
    ///
    /// The cutoff at 62% lightness is empirical and covers the range of brand
    /// colors well; it does not replace a real WCAG contrast check.
    fn readable_on(self, neutral_hue: f32) -> Self {
        if self.l > 62.0 {
            Self::new(15.0, 0.02, neutral_hue)
        } else {
            Self::new(98.0, 0.005, neutral_hue)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontChoice {
    System,
    Inter,
    Serif,
    Mono,
}

impl FontChoice {
    pub fn stack(self) -> &'static str {
        match self {
            Self::System => {
                "ui-sans-serif, system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif"
            }
            Self::Inter => "Inter, ui-sans-serif, system-ui, sans-serif",
            Self::Serif => "ui-serif, Georgia, Cambria, 'Times New Roman', serif",
            Self::Mono => "ui-monospace, SFMono-Regular, Menlo, monospace",
        }
    }

    /// Google Fonts URL, when the font is not native to the system.
    pub fn google_fonts_href(self) -> Option<&'static str> {
        match self {
            Self::Inter => Some(
                "https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap",
            ),
            _ => None,
        }
    }

    pub const ALL: [Self; 4] = [Self::System, Self::Inter, Self::Serif, Self::Mono];
}

/// Theme of the document.
///
/// We only expose what makes a real visual difference: the brand color, the hue
/// of the neutrals, the rounding, the font and dark mode. Every other shadcn
/// token is *derived* from these values in [`Theme::css_block`], so that the
/// editor cannot produce an incoherent palette.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub primary: Oklch,
    pub neutral_hue: f32,
    pub radius_rem: f32,
    pub font: FontChoice,
    pub dark: bool,
}

impl Default for Theme {
    /// Default palette: violet at hue 285 over neutrals at 270.
    fn default() -> Self {
        Self {
            primary: Oklch::new(55.0, 0.18, 285.0),
            neutral_hue: 270.0,
            radius_rem: 0.625,
            font: FontChoice::Inter,
            dark: false,
        }
    }
}

impl Theme {
    /// The primary in dark mode: lighter and less saturated, otherwise it vibrates
    /// against the dark background (55%/.18 becomes 65%/.15).
    pub fn primary_dark(&self) -> Oklch {
        Oklch::new(
            (self.primary.l + 10.0).min(90.0),
            self.primary.c * 0.85,
            self.primary.h,
        )
    }

    /// Generates the token declarations for a CSS selector.
    pub fn css_block(&self, selector: &str, dark: bool) -> String {
        let h = self.neutral_hue;
        let primary = if dark {
            self.primary_dark()
        } else {
            self.primary
        };
        let primary_fg = primary.readable_on(h);

        let vars: Vec<(&str, String)> = if dark {
            vec![
                ("--background", Oklch::new(8.0, 0.02, h).to_css()),
                ("--foreground", Oklch::new(95.0, 0.005, h).to_css()),
                ("--card", Oklch::new(12.0, 0.02, h).to_css()),
                ("--card-foreground", Oklch::new(95.0, 0.005, h).to_css()),
                ("--popover", Oklch::new(12.0, 0.02, h).to_css()),
                ("--popover-foreground", Oklch::new(95.0, 0.005, h).to_css()),
                ("--primary", primary.to_css()),
                ("--primary-foreground", primary_fg.to_css()),
                ("--secondary", Oklch::new(18.0, 0.02, h).to_css()),
                (
                    "--secondary-foreground",
                    Oklch::new(95.0, 0.005, h).to_css(),
                ),
                ("--muted", Oklch::new(18.0, 0.02, h).to_css()),
                ("--muted-foreground", Oklch::new(65.0, 0.015, h).to_css()),
                ("--accent", Oklch::new(20.0, 0.02, h).to_css()),
                ("--accent-foreground", Oklch::new(95.0, 0.005, h).to_css()),
                ("--destructive", Oklch::new(62.0, 0.20, 27.0).to_css()),
                (
                    "--destructive-foreground",
                    Oklch::new(98.0, 0.0, 0.0).to_css(),
                ),
                ("--border", Oklch::new(24.0, 0.015, h).to_css()),
                ("--input", Oklch::new(24.0, 0.015, h).to_css()),
                ("--ring", primary.to_css()),
            ]
        } else {
            vec![
                ("--background", Oklch::new(98.0, 0.005, h).to_css()),
                ("--foreground", Oklch::new(15.0, 0.02, h).to_css()),
                ("--card", Oklch::new(100.0, 0.0, 0.0).to_css()),
                ("--card-foreground", Oklch::new(15.0, 0.02, h).to_css()),
                ("--popover", Oklch::new(100.0, 0.0, 0.0).to_css()),
                ("--popover-foreground", Oklch::new(15.0, 0.02, h).to_css()),
                ("--primary", primary.to_css()),
                ("--primary-foreground", primary_fg.to_css()),
                ("--secondary", Oklch::new(95.0, 0.01, h).to_css()),
                ("--secondary-foreground", Oklch::new(15.0, 0.02, h).to_css()),
                ("--muted", Oklch::new(96.0, 0.008, h).to_css()),
                ("--muted-foreground", Oklch::new(50.0, 0.02, h).to_css()),
                ("--accent", Oklch::new(95.0, 0.01, h).to_css()),
                ("--accent-foreground", Oklch::new(15.0, 0.02, h).to_css()),
                ("--destructive", Oklch::new(58.0, 0.22, 27.0).to_css()),
                (
                    "--destructive-foreground",
                    Oklch::new(98.0, 0.0, 0.0).to_css(),
                ),
                ("--border", Oklch::new(90.0, 0.01, h).to_css()),
                ("--input", Oklch::new(90.0, 0.01, h).to_css()),
                ("--ring", primary.to_css()),
            ]
        };

        let mut out = format!("{selector} {{\n");
        for (name, value) in vars {
            out.push_str(&format!("  {name}: {value};\n"));
        }
        out.push_str(&format!("  --radius: {:.3}rem;\n", self.radius_rem));
        out.push_str(&format!("  --pb-font: {};\n", self.font.stack()));
        out.push_str("}\n");
        out
    }

    /// Complete CSS block (light + dark) for a given root selector.
    ///
    /// `root` is `:root` on the exported page and `.pb-canvas` inside the editor,
    /// where the document's theme must not leak into the builder's UI.
    pub fn to_css(&self, root: &str) -> String {
        let dark_selector = if root == ":root" {
            ".dark".to_string()
        } else {
            format!("{root}.dark")
        };
        format!(
            "{}{}",
            self.css_block(root, false),
            self.css_block(&dark_selector, true)
        )
    }
}
