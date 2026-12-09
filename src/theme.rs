//! Mint/GTK theme-settings model — `index.theme` metadata, `gtk.css`
//! rule extraction, color-scheme resolution, theme inheritance,
//! and contrast checks.

use std::collections::BTreeMap;

/// Parsed `index.theme` (ini-style `Key=Value` under `[X-GNOME-Metadata]`).
#[derive(Debug, Clone, Default)]
pub struct IndexTheme {
    /// All keys (lowercased) → value.
    pub kv: BTreeMap<String, String>,
}

/// Parse index.theme text (`[X-GNOME-Metadata]` section, `Key=Value`).
pub fn parse_index_theme(text: &str) -> IndexTheme {
    let mut t = IndexTheme::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        if let Some(eq) = line.find('=') {
            let k = line[..eq].trim().to_lowercase();
            let v = line[eq + 1..].trim().to_string();
            t.kv.insert(k, v);
        }
    }
    t
}

impl IndexTheme {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.kv.get(&key.to_lowercase()).map(String::as_str)
    }
    /// `Name=` display name.
    pub fn name(&self) -> Option<&str> {
        self.get("name")
    }
    /// `Comment=`.
    pub fn comment(&self) -> Option<&str> {
        self.get("comment")
    }
    /// `Inherits=` parent theme(s), comma-separated.
    pub fn inherits(&self) -> Vec<String> {
        self.get("inherits")
            .map(|v| {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }
    /// `Directories=` icon subdirs.
    pub fn directories(&self) -> Vec<String> {
        self.get("directories")
            .map(|v| {
                v.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }
    /// GTK engine (`metacity-1`, `muffin`, `adwaita`).
    pub fn gtk_engine(&self) -> Option<&str> {
        self.get("gtk-engine")
    }
    /// `X-GNOME-Color-Name=`.
    pub fn color_name(&self) -> Option<&str> {
        self.get("x-gnome-color-name")
    }
}

// ---------- colors ----------

/// An RGB color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Parse `#rrggbb`, `#rgb`, or `rgb(r,g,b)`.
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if let Some(hex) = s.strip_prefix('#') {
            match hex.len() {
                6 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                    Some(Self { r, g, b })
                }
                3 => {
                    let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
                    let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
                    let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
                    Some(Self { r, g, b })
                }
                _ => None,
            }
        } else if let Some(rest) = s.strip_prefix("rgb(") {
            let inner = rest.strip_suffix(')')?;
            let parts: Vec<&str> = inner.split(',').collect();
            if parts.len() != 3 {
                return None;
            }
            Some(Self {
                r: parts[0].trim().parse().ok()?,
                g: parts[1].trim().parse().ok()?,
                b: parts[2].trim().parse().ok()?,
            })
        } else {
            None
        }
    }
    /// CSS hex form.
    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
    /// Relative luminance (WCAG).
    pub fn luminance(&self) -> f64 {
        fn lin(c: u8) -> f64 {
            let v = c as f64 / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }
    /// WCAG contrast ratio vs another color (1..21).
    pub fn contrast(&self, other: &Rgb) -> f64 {
        let (l1, l2) = (self.luminance(), other.luminance());
        let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }
    pub fn is_dark(&self) -> bool {
        self.luminance() < 0.5
    }
}

/// Mint/GTK color scheme names used in mint-themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ColorRole {
    /// Window background.
    BgColor,
    /// Window text.
    TextColor,
    /// Selected items bg.
    SelectedBgColor,
    /// Selected items text.
    SelectedTextColor,
    /// Tooltip bg.
    TooltipBgColor,
    TooltipTextColor,
    /// Menu bg.
    MenuBgColor,
    MenuTextColor,
    /// Panel bg (panel).
    PanelBgColor,
    /// Panel text.
    PanelTextColor,
    /// Titlebar bg.
    TitlebarBgColor,
    TitlebarTextColor,
}

impl ColorRole {
    /// Canonical mint color key.
    pub fn key(self) -> &'static str {
        match self {
            Self::BgColor => "bg_color",
            Self::TextColor => "text_color",
            Self::SelectedBgColor => "selected_bg_color",
            Self::SelectedTextColor => "selected_text_color",
            Self::TooltipBgColor => "tooltip_bg_color",
            Self::TooltipTextColor => "tooltip_text_color",
            Self::MenuBgColor => "menu_bg_color",
            Self::MenuTextColor => "menu_text_color",
            Self::PanelBgColor => "panel_bg_color",
            Self::PanelTextColor => "panel_text_color",
            Self::TitlebarBgColor => "titlebar_bg_color",
            Self::TitlebarTextColor => "titlebar_text_color",
        }
    }
    /// Parse from mint key or gtk name.
    pub fn parse(s: &str) -> Option<Self> {
        let norm = s.to_lowercase().replace('-', "_");
        Some(match norm.as_str() {
            "bg_color" | "background_color" => Self::BgColor,
            "text_color" | "foreground_color" => Self::TextColor,
            "selected_bg_color" => Self::SelectedBgColor,
            "selected_text_color" => Self::SelectedTextColor,
            "tooltip_bg_color" => Self::TooltipBgColor,
            "tooltip_text_color" => Self::TooltipTextColor,
            "menu_bg_color" => Self::MenuBgColor,
            "menu_text_color" => Self::MenuTextColor,
            "panel_bg_color" => Self::PanelBgColor,
            "panel_text_color" => Self::PanelTextColor,
            "titlebar_bg_color" => Self::TitlebarBgColor,
            "titlebar_text_color" => Self::TitlebarTextColor,
            _ => return None,
        })
    }
}

/// A color scheme: role → color.
#[derive(Debug, Clone, Default)]
pub struct ColorScheme {
    pub colors: BTreeMap<ColorRole, Rgb>,
}

impl ColorScheme {
    pub fn get(&self, role: ColorRole) -> Option<Rgb> {
        self.colors.get(&role).copied()
    }
    pub fn set(&mut self, role: ColorRole, color: Rgb) {
        self.colors.insert(role, color);
    }
    /// Minimum contrast across fg/bg pairs.
    pub fn worst_contrast(&self) -> Option<f64> {
        let pairs = [
            (ColorRole::BgColor, ColorRole::TextColor),
            (ColorRole::SelectedBgColor, ColorRole::SelectedTextColor),
            (ColorRole::TooltipBgColor, ColorRole::TooltipTextColor),
            (ColorRole::MenuBgColor, ColorRole::MenuTextColor),
            (ColorRole::PanelBgColor, ColorRole::PanelTextColor),
            (ColorRole::TitlebarBgColor, ColorRole::TitlebarTextColor),
        ];
        pairs
            .iter()
            .filter_map(|(bg, fg)| match (self.get(*bg), self.get(*fg)) {
                (Some(b), Some(f)) => Some(b.contrast(&f)),
                _ => None,
            })
            .reduce(f64::min)
    }
    /// Is this a dark scheme?
    pub fn is_dark(&self) -> bool {
        self.get(ColorRole::BgColor)
            .map(|c| c.is_dark())
            .unwrap_or(false)
    }
}

/// Parse a mint `*.color` file (`[Color]` section or plain `key=#hex`).
pub fn parse_color_scheme(text: &str) -> ColorScheme {
    let mut cs = ColorScheme::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        if let Some(eq) = line.find('=') {
            let key = line[..eq].trim();
            let val = line[eq + 1..].trim();
            if let (Some(role), Some(color)) = (ColorRole::parse(key), Rgb::parse(val)) {
                cs.set(role, color);
            }
        }
    }
    cs
}

// ---------- gtk.css ----------

/// A CSS rule: selectors + declarations.
#[derive(Debug, Clone, PartialEq)]
pub struct CssRule {
    /// Selector list (comma-separated kept as one string).
    pub selectors: Vec<String>,
    /// Property → value map.
    pub declarations: BTreeMap<String, String>,
    /// Line number.
    pub line: usize,
}

/// Parse a subset of CSS: `selector { prop: value; ... }`, `/* */`
/// comments stripped. Does not handle @media nesting (flattens).
pub fn parse_css(text: &str) -> Vec<CssRule> {
    // strip comments
    let mut clean = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
        } else {
            clean.push(bytes[i] as char);
            i += 1;
        }
    }
    let mut rules = Vec::new();
    let mut rest = clean.as_str();
    let mut line = 1usize;
    while let Some(brace) = rest.find('{') {
        let selector_part = &rest[..brace];
        // line of this rule
        let rule_line = line + selector_part.matches('\n').count();
        let after = &rest[brace + 1..];
        let Some(close) = after.find('}') else { break };
        let body = &after[..close];
        let selectors: Vec<String> = selector_part
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let mut declarations = BTreeMap::new();
        for decl in body.split(';') {
            if let Some(colon) = decl.find(':') {
                let prop = decl[..colon].trim().to_lowercase();
                let val = decl[colon + 1..].trim().to_string();
                if !prop.is_empty() {
                    declarations.insert(prop, val);
                }
            }
        }
        if !selectors.is_empty() {
            rules.push(CssRule {
                selectors,
                declarations,
                line: rule_line,
            });
        }
        line += body.matches('\n').count() + selector_part.matches('\n').count() + 1;
        rest = &after[close + 1..];
    }
    rules
}

/// Find rules whose selector list contains `target` (exact component match).
pub fn rules_for<'a>(rules: &'a [CssRule], target: &str) -> Vec<&'a CssRule> {
    rules
        .iter()
        .filter(|r| {
            r.selectors.iter().any(|sel| {
                sel.split_whitespace().any(|part| part == target)
                    || sel == target
                    || sel.split(',').any(|s| s.trim() == target)
            })
        })
        .collect()
}

/// Resolve effective declarations for a widget path by merging matching
/// rules in order (later wins).
pub fn resolve_declarations(rules: &[CssRule], widget: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for r in rules_for(rules, widget) {
        for (k, v) in &r.declarations {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

/// Theme inheritance chain: self first, then parents depth-first.
pub fn inheritance_chain<'a>(
    name: &'a str,
    lookup: &dyn Fn(&str) -> Option<IndexTheme>,
) -> Vec<String> {
    let mut chain = vec![name.to_string()];
    let mut seen = std::collections::BTreeSet::new();
    seen.insert(name.to_string());
    let mut stack: Vec<String> = lookup(name).map(|t| t.inherits()).unwrap_or_default();
    while let Some(parent) = stack.pop() {
        if seen.insert(parent.clone()) {
            chain.push(parent.clone());
            if let Some(t) = lookup(&parent) {
                for p in t.inherits().into_iter().rev() {
                    stack.push(p);
                }
            }
        }
    }
    chain
}

/// Validate a color scheme for WCAG-ish issues.
#[derive(Debug, Clone, PartialEq)]
pub enum ThemeIssue {
    /// Contrast below 3:1 for text pairs.
    LowContrast { pair: String, ratio: f64 },
    /// Missing essential roles.
    MissingRole { role: ColorRole },
    /// Theme name empty.
    EmptyName,
}

pub fn validate_scheme(cs: &ColorScheme, meta: Option<&IndexTheme>) -> Vec<ThemeIssue> {
    let mut issues = Vec::new();
    for role in [ColorRole::BgColor, ColorRole::TextColor] {
        if cs.get(role).is_none() {
            issues.push(ThemeIssue::MissingRole { role });
        }
    }
    if let Some(r) = cs.worst_contrast() {
        if r < 3.0 {
            issues.push(ThemeIssue::LowContrast {
                pair: "fg/bg".into(),
                ratio: r,
            });
        }
    }
    if let Some(m) = meta {
        if m.name().map(|n| n.is_empty()).unwrap_or(true) {
            issues.push(ThemeIssue::EmptyName);
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDEX: &str = "\
[X-GNOME-Metadata]
Name=SigmaOS-Dark
Comment=Default dark theme
Inherits=Adwaita-dark,gnome
Directories=16,22,24,32,48,64,96,128,192,256
GTK-Engine=muffin
X-GNOME-Color-Name=#1a1a2e
";

    #[test]
    fn index_theme() {
        let t = parse_index_theme(INDEX);
        assert_eq!(t.name(), Some("SigmaOS-Dark"));
        assert_eq!(
            t.inherits(),
            vec!["Adwaita-dark".to_string(), "gnome".to_string()]
        );
        assert_eq!(t.directories().len(), 10);
        assert_eq!(t.gtk_engine(), Some("muffin"));
        assert_eq!(t.color_name(), Some("#1a1a2e"));
    }

    #[test]
    fn colors() {
        let c = Rgb::parse("#336699").unwrap();
        assert_eq!(c.to_hex(), "#336699");
        assert_eq!(Rgb::parse("#369").unwrap().to_hex(), "#336699");
        assert_eq!(Rgb::parse("rgb(51,102,153)").unwrap().to_hex(), "#336699");
        assert!(Rgb::parse("bogus").is_none());
        // contrast black/white = 21
        let black = Rgb { r: 0, g: 0, b: 0 };
        let white = Rgb {
            r: 255,
            g: 255,
            b: 255,
        };
        assert!((black.contrast(&white) - 21.0).abs() < 0.01);
        assert!(black.is_dark());
        assert!(!white.is_dark());
    }

    #[test]
    fn color_scheme() {
        let cs = parse_color_scheme(
            "\
bg_color = #1e1e2e
text_color = #cdd6f4
selected_bg_color = #89b4fa
selected_text_color = #1e1e2e
",
        );
        assert_eq!(cs.get(ColorRole::BgColor).unwrap().to_hex(), "#1e1e2e");
        assert_eq!(cs.get(ColorRole::TextColor).unwrap().to_hex(), "#cdd6f4");
        assert!(cs.is_dark());
        let worst = cs.worst_contrast().unwrap();
        assert!(worst > 3.0);
        // missing roles flagged
        let issues = validate_scheme(&cs, Some(&parse_index_theme(INDEX)));
        assert!(!issues
            .iter()
            .any(|i| matches!(i, ThemeIssue::MissingRole { role } if *role == ColorRole::BgColor)));
    }

    #[test]
    fn css_parse() {
        let css = r#"
/* comment */
window {
  background-color: #1e1e2e;
  color: #cdd6f4;
}
button, .flat {
  background-image: none;
  border: none;
}
"#;
        let rules = parse_css(css);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].selectors, vec!["window".to_string()]);
        assert_eq!(
            rules[0]
                .declarations
                .get("background-color")
                .map(String::as_str),
            Some("#1e1e2e")
        );
        assert_eq!(rules[1].selectors.len(), 2);
        let decl = resolve_declarations(&rules, "button");
        assert_eq!(decl.get("border").map(String::as_str), Some("none"));
        let decl2 = resolve_declarations(&rules, "window");
        assert_eq!(decl2.get("color").map(String::as_str), Some("#cdd6f4"));
    }

    #[test]
    fn inheritance() {
        let themes: std::collections::BTreeMap<String, IndexTheme> = [
            ("A", parse_index_theme("Name=A\nInherits=B,C\n")),
            ("B", parse_index_theme("Name=B\nInherits=D\n")),
            ("C", parse_index_theme("Name=C\n")),
            ("D", parse_index_theme("Name=D\n")),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        let chain = inheritance_chain("A", &|n| themes.get(n).cloned());
        assert_eq!(chain[0], "A");
        assert!(chain.contains(&"B".to_string()));
        assert!(chain.contains(&"C".to_string()));
        assert!(chain.contains(&"D".to_string()));
        assert_eq!(chain.len(), 4);
    }
}
