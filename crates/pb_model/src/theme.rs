use serde::{Deserialize, Serialize};

/// Uma cor no espaco OKLCH, do jeito que o Tailwind v4 e o shadcn usam.
///
/// `l` e' luminosidade em porcento (0..100), `c` e' croma (0..~0.4) e `h` e' o
/// matiz em graus (0..360).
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

    /// Serializa como um valor CSS `oklch(...)`.
    pub fn to_css(self) -> String {
        format!("oklch({:.2}% {:.4} {:.2})", self.l, self.c, self.h)
    }

    /// Texto legivel sobre esta cor: claro sobre cores escuras, escuro sobre claras.
    ///
    /// O corte em 62% de luminosidade e' empirico e cobre bem o intervalo de cores
    /// de marca; nao substitui uma checagem real de contraste WCAG.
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

    /// URL do Google Fonts, quando a fonte nao e' nativa do sistema.
    pub fn google_fonts_href(self) -> Option<&'static str> {
        match self {
            Self::Inter => Some(
                "https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap",
            ),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Sistema",
            Self::Inter => "Inter",
            Self::Serif => "Serifada",
            Self::Mono => "Monoespacada",
        }
    }

    pub const ALL: [Self; 4] = [Self::System, Self::Inter, Self::Serif, Self::Mono];
}

/// Tema do documento.
///
/// So' expomos o que faz diferenca visual real: a cor de marca, o matiz dos
/// neutros, o arredondamento, a fonte e o modo escuro. Todo o resto do conjunto
/// de tokens shadcn e' *derivado* desses valores em [`Theme::css_block`], para
/// que nao seja possivel montar uma paleta incoerente pelo editor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub primary: Oklch,
    pub neutral_hue: f32,
    pub radius_rem: f32,
    pub font: FontChoice,
    pub dark: bool,
}

impl Default for Theme {
    /// Paleta padrao: violeta em
    /// matiz 285 sobre neutros em 270.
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
    /// A primaria no modo escuro: mais clara e menos saturada, senao ela vibra
    /// contra o fundo escuro. (55%/.18 -> 65%/.15)
    pub fn primary_dark(&self) -> Oklch {
        Oklch::new(
            (self.primary.l + 10.0).min(90.0),
            self.primary.c * 0.85,
            self.primary.h,
        )
    }

    /// Gera as declaracoes de token para um seletor CSS.
    pub fn css_block(&self, selector: &str, dark: bool) -> String {
        let h = self.neutral_hue;
        let primary = if dark { self.primary_dark() } else { self.primary };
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
                ("--secondary-foreground", Oklch::new(95.0, 0.005, h).to_css()),
                ("--muted", Oklch::new(18.0, 0.02, h).to_css()),
                ("--muted-foreground", Oklch::new(65.0, 0.015, h).to_css()),
                ("--accent", Oklch::new(20.0, 0.02, h).to_css()),
                ("--accent-foreground", Oklch::new(95.0, 0.005, h).to_css()),
                ("--destructive", Oklch::new(62.0, 0.20, 27.0).to_css()),
                ("--destructive-foreground", Oklch::new(98.0, 0.0, 0.0).to_css()),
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
                ("--destructive-foreground", Oklch::new(98.0, 0.0, 0.0).to_css()),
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

    /// Bloco CSS completo (claro + escuro) para um dado seletor raiz.
    ///
    /// `root` e' `:root` na pagina exportada e `.pb-canvas` dentro do editor,
    /// onde o tema do documento nao pode vazar para a UI do builder.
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
