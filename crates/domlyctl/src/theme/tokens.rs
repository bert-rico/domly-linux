//! Theme token model and validation.
//!
//! Tokens are the data-only primitives (palette, typography, spacing,
//! effects) that themes are compiled from. They live as JSON under
//! `config/themes/tokens/` and are strictly validated before use.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::{DomlyError, Result};

/// A single color token value (OKLCH or hex) with an optional description.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ColorValue {
    /// The color value, e.g. `oklch(0.55 0.18 255)` or `#33ccff`.
    pub value: String,
    /// Human-readable description of the token's role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// The palette group: named color roles (primary, background, foreground, …).
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Palette {
    /// Named color roles mapped to their values.
    #[serde(default)]
    pub primary: Option<ColorValue>,
    /// Background color role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<ColorValue>,
    /// Foreground (text) color role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreground: Option<ColorValue>,
    /// Accent color role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<ColorValue>,
}

/// Font configuration tokens.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct FontConfig {
    /// Primary font family.
    pub family: String,
    /// Allowed font weights.
    #[serde(default)]
    pub weights: Vec<u32>,
    /// Line height multiplier.
    #[serde(default)]
    pub line_height: f32,
    /// Named font sizes (xs, sm, md, lg, xl).
    #[serde(default)]
    pub sizes: BTreeMap<String, u32>,
}

/// Weight configuration tokens.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WeightConfig {
    /// Normal weight value.
    #[serde(default)]
    pub normal: u32,
    /// Medium weight value.
    #[serde(default)]
    pub medium: u32,
    /// Semibold weight value.
    #[serde(default)]
    pub semibold: u32,
    /// Bold weight value.
    #[serde(default)]
    pub bold: u32,
}

/// Typography tokens: font family, weights, sizes, and line height.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Typography {
    /// Font configuration.
    #[serde(default)]
    pub font: FontConfig,
    /// Weight configuration.
    #[serde(default)]
    pub weight: WeightConfig,
}

/// Spacing and radius tokens.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Spacing {
    /// Base spacing unit in pixels.
    #[serde(default)]
    pub unit: u32,
    /// Allowed spacing multipliers.
    #[serde(default)]
    pub scale: Vec<u32>,
    /// Named corner radius values.
    #[serde(default)]
    pub radius: BTreeMap<String, u32>,
}

/// Blur effect tokens.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Blur {
    /// Whether blur is enabled.
    #[serde(default)]
    pub enabled: bool,
    /// Blur level (intensity).
    #[serde(default)]
    pub level: u32,
    /// Number of blur passes.
    #[serde(default)]
    pub passes: u32,
}

/// Transparency effect tokens.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Transparency {
    /// Whether transparency is enabled.
    #[serde(default)]
    pub enabled: bool,
    /// Base transparency value (0.0–1.0).
    #[serde(default)]
    pub base: f32,
}

/// Border effect tokens.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Border {
    /// Border width in pixels.
    #[serde(default)]
    pub width: u32,
    /// Border radius in pixels.
    #[serde(default)]
    pub radius: u32,
}

/// Shadow effect tokens.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Shadow {
    /// Whether shadow is enabled.
    #[serde(default)]
    pub enabled: bool,
    /// Shadow range in pixels.
    #[serde(default)]
    pub range: u32,
    /// Shadow power (falloff).
    #[serde(default)]
    pub power: f32,
}

/// Effect tokens: blur, transparency, border, and shadow.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Effects {
    /// Blur configuration.
    #[serde(default)]
    pub blur: Blur,
    /// Transparency configuration.
    #[serde(default)]
    pub transparency: Transparency,
    /// Border configuration.
    #[serde(default)]
    pub border: Border,
    /// Shadow configuration.
    #[serde(default)]
    pub shadow: Shadow,
}

/// The complete token set loaded from a theme's token directory.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TokenSet {
    /// Color palette tokens.
    #[serde(default)]
    pub palette: BTreeMap<String, ColorValue>,
    /// Typography tokens.
    #[serde(default)]
    pub typography: Typography,
    /// Spacing tokens.
    #[serde(default)]
    pub spacing: Spacing,
    /// Effect tokens.
    #[serde(default)]
    pub effects: Effects,
}

/// Load and validate a token set from a directory of JSON token files.
///
/// The directory must contain `colors.json`, `typography.json`, `spacing.json`,
/// and `effects.json`. Each file is parsed and merged into a [`TokenSet`].
pub fn load_token_set(dir: &Path) -> Result<TokenSet> {
    let colors_path = dir.join("colors.json");
    let typography_path = dir.join("typography.json");
    let spacing_path = dir.join("spacing.json");
    let effects_path = dir.join("effects.json");

    let colors = load_json_file::<ColorsFile>(&colors_path, "colors")?;
    let typography = load_json_file::<TypographyFile>(&typography_path, "typography")?;
    let spacing = load_json_file::<SpacingFile>(&spacing_path, "spacing")?;
    let effects = load_json_file::<EffectsFile>(&effects_path, "effects")?;

    let mut palette = BTreeMap::new();
    if let Some(p) = colors.palette.as_ref() {
        if let Some(v) = p.primary.as_ref() {
            palette.insert("primary".into(), v.clone());
        }
        if let Some(v) = p.background.as_ref() {
            palette.insert("background".into(), v.clone());
        }
        if let Some(v) = p.foreground.as_ref() {
            palette.insert("foreground".into(), v.clone());
        }
    }
    if let Some(accent) = colors.accent.as_ref() {
        palette.insert("accent".into(), accent.clone());
    }

    Ok(TokenSet {
        palette,
        typography: Typography {
            font: typography.font.unwrap_or_default(),
            weight: WeightConfig::default(),
        },
        spacing: spacing.spacing.unwrap_or_default(),
        effects: effects.effects.unwrap_or_default(),
    })
}

// -- Internal file-loading helpers -----------------------------------------

#[derive(Debug, serde::Deserialize)]
struct ColorsFile {
    #[serde(default)]
    palette: Option<Palette>,
    #[serde(default)]
    accent: Option<ColorValue>,
}

#[derive(Debug, serde::Deserialize)]
struct TypographyFile {
    #[serde(default)]
    font: Option<FontConfig>,
}

#[derive(Debug, serde::Deserialize)]
struct SpacingFile {
    #[serde(default)]
    spacing: Option<Spacing>,
}

#[derive(Debug, serde::Deserialize)]
struct EffectsFile {
    #[serde(default)]
    effects: Option<Effects>,
}

fn load_json_file<T: for<'de> serde::Deserialize<'de>>(path: &Path, label: &str) -> Result<T> {
    let content = std::fs::read_to_string(path).map_err(|e| {
        DomlyError::ThemeConfig { path: path.display().to_string(), reason: format!("cannot read: {e}") }
    })?;
    serde_json::from_str(&content).map_err(|e| {
        DomlyError::ThemeConfig { path: path.display().to_string(), reason: format!("invalid {label} file: {e}") }
    })
}

/// Validate that a color value is present and non-empty.
pub fn validate_color(value: &ColorValue, label: &str) -> Result<()> {
    if value.value.trim().is_empty() {
        return Err(DomlyError::ThemeConfig { path: label.to_string(), reason: "color value is empty".into() });
    }
    Ok(())
}

/// Validate that a font family is present and non-empty.
pub fn validate_font(font: &FontConfig) -> Result<()> {
    if font.family.trim().is_empty() {
        return Err(DomlyError::ThemeConfig { path: "typography".into(), reason: "font family is empty".into() });
    }
    if font.weights.is_empty() {
        return Err(DomlyError::ThemeConfig { path: "typography".into(), reason: "at least one font weight is required".into() });
    }
    Ok(())
}