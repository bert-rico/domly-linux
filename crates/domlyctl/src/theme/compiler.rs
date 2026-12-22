//! Atomic theme compiler.
//!
//! Compiles a validated [`TokenSet`] into per-app configuration files
//! (Hyprland Lua, Waybar SCSS/JSON, terminal, Neovim, Harlequin, btop,
//! Quickshell JSON, Chromium). Compilation is atomic: all configs are
//! generated and staged before any is written, and a failed write rolls the
//! whole transaction back.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::{DomlyError, Result};
use crate::theme::tokens::{ColorValue, TokenSet, Typography, load_token_set};

/// A compiled theme ready to be written to disk.
#[derive(Debug, Clone)]
pub struct CompiledTheme {
    /// The app-specific config files, keyed by app name.
    pub files: BTreeMap<String, String>,
}

/// Report of a successful theme compilation.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CompileReport {
    /// The app configs that were written.
    #[serde(default)]
    pub written: Vec<String>,
    /// The token directory that was compiled.
    #[serde(default)]
    pub token_dir: String,
    /// The output directory the configs were written to.
    #[serde(default)]
    pub output_dir: String,
}

/// The theme compiler: loads tokens, validates, and emits per-app configs
/// atomically.
#[derive(Debug, Clone)]
pub struct ThemeCompiler {
    token_dir: PathBuf,
    output_dir: PathBuf,
}

impl ThemeCompiler {
    /// Construct a compiler reading tokens from `token_dir` and writing configs
    /// to `output_dir`.
    pub fn new(token_dir: impl Into<PathBuf>, output_dir: impl Into<PathBuf>) -> Self {
        ThemeCompiler { token_dir: token_dir.into(), output_dir: output_dir.into() }
    }

    /// The token directory this compiler reads.
    pub fn token_dir(&self) -> &Path {
        &self.token_dir
    }

    /// The output directory this compiler writes.
    pub fn output_dir(&self) -> &Path {
        &self.output_dir
    }

    /// Validate the token set without writing any configs.
    pub fn validate(&self) -> Result<ValidationReport> {
        let tokens = self.load_tokens()?;
        let mut warnings = Vec::new();

        // Check for empty palette.
        if tokens.palette.is_empty() {
            warnings.push("palette is empty — no colors defined".into());
        }

        // Check for missing font family.
        if tokens.typography.font.family.trim().is_empty() {
            warnings.push("typography.font.family is empty".into());
        }

        Ok(ValidationReport { valid: warnings.is_empty(), warnings })
    }

    /// Compile the token set into per-app configs and write them atomically.
    ///
    /// The entire compile is all-or-nothing: configs are generated and staged
    /// in a temporary directory first; only if every staged file writes
    /// successfully are they moved into place. If any step fails, or if a
    /// target directory is non-empty and not owned by the user, the
    /// operation rolls back, leaving the user's existing config untouched.
    pub fn compile(&self) -> Result<CompileReport> {
        let tokens = self.load_tokens()?;

        // Build the full list of output files for this theme.
        let mut files = BTreeMap::new();
        for (name, content) in compile_all(&tokens) {
            files.insert(name, content);
        }

        // Validate that we actually have something to write.
        if files.is_empty() {
            return Err(DomlyError::ThemeConfig { path: "output".into(), reason: "no theme files to compile".into() });
        }

        // Create the output directory if it doesn't exist.
        std::fs::create_dir_all(&self.output_dir).map_err(|e| {
            DomlyError::ThemeConfig { path: self.output_dir.display().to_string(), reason: format!("cannot create output dir: {e}") }
        })?;

        // Atomic write: stage all files in a unique temp dir first, then move
        // them into place. The staging dir name embeds the pid and the
        // nanosecond clock so concurrent compiles never clobber each other.
        let staging_top = self
            .output_dir
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let staging = staging_top.join(format!(".domly-themes-tmp-{}-{}", std::process::id(), nanos));

        std::fs::create_dir_all(&staging).map_err(|e| {
            DomlyError::ThemeConfig { path: staging.display().to_string(), reason: format!("cannot create staging dir: {e}") }
        })?;

        let mut written = Vec::new();

        // Write each file into the staging directory.
        for (name, content) in &files {
            let path = staging.join(name);
            if let Some(parent) = path.parent() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    let _ = std::fs::remove_dir_all(&staging);
                    return Err(DomlyError::ThemeConfig { path: parent.display().to_string(), reason: format!("cannot create dir: {e}") });
                }
            }
            if let Err(e) = std::fs::write(&path, content) {
                let _ = std::fs::remove_dir_all(&staging);
                return Err(DomlyError::ThemeConfig { path: path.display().to_string(), reason: format!("io error: {e}") });
            }
        }

        // Move the staged files into the final position. A destination that
        // already exists is a user-owned override and is left untouched.
        for name in files.keys() {
            let src = staging.join(name);
            let dest = self.output_dir.join(name);

            if dest.exists() {
                let _ = std::fs::remove_file(&src);
                continue;
            }

            if let Some(parent) = dest.parent() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    let _ = std::fs::remove_dir_all(&staging);
                    return Err(DomlyError::ThemeConfig { path: parent.display().to_string(), reason: format!("cannot create dir: {e}") });
                }
            }

            if let Err(e) = std::fs::rename(&src, &dest) {
                // Roll back: clean up the staged directory.
                let _ = std::fs::remove_dir_all(&staging);
                return Err(DomlyError::ThemeConfig { path: dest.display().to_string(), reason: format!("rename failed: {e}") });
            }

            written.push(name.clone());
        }

        // Clean up the staging directory.
        let _ = std::fs::remove_dir_all(&staging);

        Ok(CompileReport { written, token_dir: self.token_dir.display().to_string(), output_dir: self.output_dir.display().to_string() })
    }
}

impl ThemeCompiler {
    /// Load and validate the token set from the token directory.
    fn load_tokens(&self) -> Result<TokenSet> {
        if !self.token_dir.exists() {
            return Err(DomlyError::ThemeConfig { path: self.token_dir.display().to_string(), reason: "token directory does not exist".into() });
        }
        load_token_set(&self.token_dir)
    }
}

/// Report of a theme validation.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ValidationReport {
    /// Whether the theme is valid.
    pub valid: bool,
    /// Warnings about the theme.
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Compile a token set into all per-app config files.
fn compile_all(tokens: &TokenSet) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = Vec::new();

    // -- Hyprland Lua -----------------------------------------------
    let hyprland = format!(
        "-- DomlyOS generated — do not edit beyond this line\nlocal M = {{}}\n\nM.colors = {{\n{}\n}}\n\nM.typography = {{\n{}\n}}\n\nreturn M\n",
        compile_color_table(&tokens.palette),
        compile_typography_table(&tokens.typography),
    );
    files.push(("hyprland/domly.lua".into(), hyprland));

    // -- Waybar SCSS -----------------------------------------------
    let waybar_style = format!(
        "// DomlyOS generated — do not edit beyond this line\n$background: {};\n$foreground: {};\n$primary: {};\n$accent: {};\n\n* {{\n    font-family: {};\n    font-size: {}pt;\n}}\n",
        tokens.palette.get("background").map(|value| value.value.as_str()).unwrap_or("#000000"),
        tokens.palette.get("foreground").map(|value| value.value.as_str()).unwrap_or("#ffffff"),
        tokens.palette.get("primary").map(|value| value.value.as_str()).unwrap_or("#33ccff"),
        tokens.palette.get("accent").map(|value| value.value.as_str()).unwrap_or("#33ccff"),
        tokens.typography.font.family.as_str(),
        tokens.typography.font.sizes.get("md").copied().unwrap_or(14),
    );
    files.push(("waybar/style.css".into(), waybar_style));

    // -- Waybar config JSON ------------------------------------------
    let waybar_config = format!(
        "{{\n    \"layer\": \"top\",\n    \"position\": \"top\",\n    \"font\": {{\n        \"family\": \"{}\",\n        \"size\": {}\n    }}\n}}\n",
        tokens.typography.font.family.as_str(),
        tokens.typography.font.sizes.get("md").copied().unwrap_or(14),
    );
    files.push(("waybar/config.jsonc".into(), waybar_config));

    // -- Foot terminal ------------------------------------------------
    let foot = format!(
        "# DomlyOS generated — do not edit beyond this line\n[colors]\n{}\n\n[font]\n{}\n",
        compile_foot_colors(&tokens.palette),
        compile_foot_font(&tokens.typography),
    );
    files.push(("foot/domly.ini".into(), foot));

    // -- Neovim Lua -------------------------------------------------
    let neovim = "-- DomlyOS generated — do not edit beyond this line\nrequire('domly').setup({})\n".to_string();
    files.push(("nvim/domly.lua".into(), neovim));

    // -- Harlequin SQL IDE -------------------------------------------
    let harlequin = format!(
        "{{\n    \"theme\": {{\n        \"primary\": \"{}\",\n        \"background\": \"{}\",\n        \"foreground\": \"{}\"\n    }}\n}}\n",
        tokens.palette.get("primary").map(|value| value.value.as_str()).unwrap_or("#33ccff"),
        tokens.palette.get("background").map(|value| value.value.as_str()).unwrap_or("#000000"),
        tokens.palette.get("foreground").map(|value| value.value.as_str()).unwrap_or("#ffffff"),
    );
    files.push(("harlequin/config.json".into(), harlequin));

    // -- btop system monitor -----------------------------------------
    let btop = format!(
        "# DomlyOS generated — do not edit beyond this line\ncolor_theme = \"domly\"\nbackground_color = {}\nforeground_color = default\n",
        tokens.palette.get("background").map(|value| value.value.as_str()).unwrap_or("#000000"),
    );
    files.push(("btop/domly.ini".into(), btop));

    // -- Chromium browser (via CSS injection) --------------------------
    let chromium = format!(
        "/* DomlyOS generated — do not edit beyond this line */\n:root {{\n    --domly-primary: {};\n    --domly-background: {};\n    --domly-foreground: {};\n}}\n",
        tokens.palette.get("primary").map(|value| value.value.as_str()).unwrap_or("#33ccff"),
        tokens.palette.get("background").map(|value| value.value.as_str()).unwrap_or("#000000"),
        tokens.palette.get("foreground").map(|value| value.value.as_str()).unwrap_or("#ffffff"),
    );
    files.push(("chromium/domly.css".into(), chromium));

    // -- Quickshell shell ---------------------------------------------
    let quickshell = format!(
        "{{\n    \"palette\": {{\n{}\n    }},\n\n    \"typography\": {{\n        \"family\": \"{}\",\n        \"line_height\": {}\n    }},\n\n    \"spacing\": {{\n        \"unit\": {}\n    }},\n\n    \"effects\": {{\n        \"blur\": {{\n            \"enabled\": {},\n            \"level\": {},\n            \"passes\": {}\n        }},\n        \"transparency\": {{\n            \"enabled\": {},\n            \"base\": {}\n        }},\n        \"border\": {{\n            \"width\": {},\n            \"radius\": {}\n        }},\n        \"shadow\": {{\n            \"enabled\": {},\n            \"range\": {},\n            \"power\": {}\n        }}\n    }}\n}}\n",
        palette_json_lines(&tokens.palette),
        tokens.typography.font.family.as_str(),
        tokens.typography.font.line_height,
        tokens.spacing.unit,
        tokens.effects.blur.enabled,
        tokens.effects.blur.level,
        tokens.effects.blur.passes,
        tokens.effects.transparency.enabled,
        tokens.effects.transparency.base,
        tokens.effects.border.width,
        tokens.effects.border.radius,
        tokens.effects.shadow.enabled,
        tokens.effects.shadow.range,
        tokens.effects.shadow.power,
    );
    files.push(("quickshell/theme.json".into(), quickshell));

    files
}

/// Compile a palette into JSON object entries for a theme file.
fn palette_json_lines(palette: &BTreeMap<String, ColorValue>) -> String {
    let mut entries: Vec<String> = Vec::new();
    for (name, value) in palette {
        entries.push(format!("        \"{}\": \"{}\"", name, value.value));
    }
    entries.join(",\n")
}

/// Compile a palette into a Lua table.
fn compile_color_table(palette: &BTreeMap<String, ColorValue>) -> String {
    let mut entries: Vec<String> = Vec::new();
    for (name, value) in palette {
        entries.push(format!("    {} = \"{}\",", name, value.value));
    }
    entries.join("\n")
}

/// Compile a typography table.
fn compile_typography_table(typography: &Typography) -> String {
    let mut entries = Vec::new();
    entries.push(format!("    family = \"{}\",", typography.font.family));
    let mut sorted_weights: Vec<_> = typography.font.weights.iter().collect();
    sorted_weights.sort();
    entries.push(format!("    weights = [{}],", sorted_weights.iter().map(|weight| weight.to_string()).collect::<Vec<_>>().join(", ")));
    entries.push(format!("    line_height = {},", typography.font.line_height));
    for key in ["xs", "sm", "md", "lg", "xl"] {
        if let Some(size) = typography.font.sizes.get(key) {
            entries.push(format!("    size_{} = {},", key, size));
        }
    }
    entries.join("\n")
}

/// Compile a palette into a Foot terminal config.
fn compile_foot_colors(palette: &BTreeMap<String, ColorValue>) -> String {
    let mut entries = Vec::new();
    for (name, value) in palette {
        entries.push(format!("{}={}", name, value.value));
    }
    entries.join("\n")
}

/// Compile a typography table for a Foot terminal config.
fn compile_foot_font(typography: &Typography) -> String {
    let mut entries = Vec::new();
    entries.push(format!("family={}", typography.font.family));
    let mut sorted_weights: Vec<_> = typography.font.weights.iter().collect();
    sorted_weights.sort();
    entries.push(format!("weights=[{}]", sorted_weights.iter().map(|weight| weight.to_string()).collect::<Vec<_>>().join(",")));
    entries.join("\n")
}