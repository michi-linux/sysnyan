//! Named colour themes: built in, or TOML files in `$XDG_CONFIG_HOME/sysnyan/themes`.
//!
//! A theme gives a name, a base mode and any of the colour tokens of [`Theme`]; the tokens it leaves out keep
//! the base mode's values.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use gpui::{Hsla, rgba};
use gpui_component::ThemeMode;
use serde::Deserialize;

use super::theme::{TextSize, Theme};

#[derive(Debug, Clone, Deserialize)]
pub struct Palette {
    pub name: String,
    mode: Mode,
    #[serde(default)]
    colors: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Dark,
    Light,
}

const BUILT_IN: [&str; 1] = [include_str!("themes/michi-carbonfox.toml")];

/// `#RRGGBB` or `#RRGGBBAA`.
fn colour(text: &str) -> Option<Hsla> {
    let hex = text.strip_prefix('#')?;
    let value = u32::from_str_radix(hex, 16).ok()?;
    match hex.len() {
        6 => Some(rgba(value << 8 | 0xFF).into()),
        8 => Some(rgba(value).into()),
        _ => None,
    }
}

impl Palette {
    pub fn mode(&self) -> ThemeMode {
        match self.mode {
            Mode::Dark => ThemeMode::Dark,
            Mode::Light => ThemeMode::Light,
        }
    }

    pub fn build(&self, size: TextSize) -> Theme {
        let mut t = Theme::at(self.mode(), size);
        for (key, value) in &self.colors {
            let Some(c) = colour(value) else {
                eprintln!("sysnyan: theme {}: bad colour for {key}: {value}", self.name);
                continue;
            };
            let slot = match key.as_str() {
                "window" => &mut t.window,
                "panel" => &mut t.panel,
                "card" => &mut t.card,
                "card_hover" => &mut t.card_hover,
                "hairline" => &mut t.hairline,
                "tooltip" => &mut t.tooltip,
                "selection" => &mut t.selection,
                "row_selected" => &mut t.row_selected,
                "strip" => &mut t.strip,
                "strip_border" => &mut t.strip_border,
                "strip_active" => &mut t.strip_active,
                "control" => &mut t.control,
                "control_border" => &mut t.control_border,
                "text" => &mut t.text,
                "text_secondary" => &mut t.text_secondary,
                "text_tertiary" => &mut t.text_tertiary,
                "wash" => &mut t.wash,
                "scrim" => &mut t.scrim,
                "green" => &mut t.green,
                "orange" => &mut t.orange,
                "red" => &mut t.red,
                "blue" => &mut t.blue,
                "accent" => &mut t.accent,
                "on_accent" => &mut t.on_accent,
                "teal" => &mut t.teal,
                "purple" => &mut t.purple,
                "pink" => &mut t.pink,
                "indigo" => &mut t.indigo,
                _ => {
                    eprintln!("sysnyan: theme {}: unknown token {key}", self.name);
                    continue;
                }
            };
            *slot = c;
        }
        t
    }
}

/// The built-in themes, then the user's files by name; a user file with a built-in's name replaces it.
/// Read once, at startup.
pub fn all() -> &'static [Palette] {
    static ALL: OnceLock<Vec<Palette>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut found: Vec<Palette> = BUILT_IN.iter().filter_map(|t| toml::from_str(t).ok()).collect();
        let dir = sysnyan_config::config_path().with_file_name("themes");
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "toml"))
            .collect();
        files.sort();
        for path in files {
            match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| toml::from_str::<Palette>(&t).map_err(|e| e.to_string())) {
                Ok(p) => {
                    found.retain(|b| b.name != p.name);
                    found.push(p);
                }
                Err(e) => eprintln!("sysnyan: skipped theme {}: {e}", path.display()),
            }
        }
        found
    })
}

/// The theme Sysnyan starts with.
pub const DEFAULT: &str = "Michi Carbonfox";

pub fn default() -> &'static Palette {
    find(DEFAULT).unwrap_or(&all()[0])
}

pub fn find(name: &str) -> Option<&'static Palette> {
    all().iter().find(|p| p.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_take_six_or_eight_hex_digits() {
        assert_eq!(colour("#161616"), Some(Hsla::from(rgba(0x161616FF))));
        assert_eq!(colour("#FF9F4333"), Some(Hsla::from(rgba(0xFF9F4333))));
        assert_eq!(colour("161616"), None);
        assert_eq!(colour("#12345"), None);
        assert_eq!(colour("#GGGGGG"), None);
    }

    #[test]
    fn michi_carbonfox_is_built_in_and_sets_its_window() {
        let p = find("Michi Carbonfox").expect("built in");
        let t = p.build(TextSize::Regular);
        assert_eq!(t.mode, ThemeMode::Dark);
        assert_eq!(t.window, Hsla::from(rgba(0x161616FF)));
        assert_eq!(t.orange, Hsla::from(rgba(0xFF9F43FF)));
    }

    #[test]
    fn the_accent_follows_the_theme_and_defaults_to_blue() {
        let t = find("Michi Carbonfox").unwrap().build(TextSize::Regular);
        assert_eq!(t.accent, Hsla::from(rgba(0xFF9F43FF)), "Michi Carbonfox accents in orange");
        assert_eq!(t.on_accent, Hsla::from(rgba(0x161616FF)));
        assert_eq!(t.blue, Hsla::from(rgba(0x78A9FFFF)), "blue stays blue for data");
        for t in [Theme::dark_at(TextSize::Regular), Theme::light_at(TextSize::Regular)] {
            assert_eq!(t.accent, t.blue, "the built-in modes keep their blue accent");
        }
    }

    #[test]
    fn michi_carbonfox_is_the_default_theme() {
        assert_eq!(default().name, "Michi Carbonfox");
        assert!(find("no such theme").is_none(), "an unknown saved name falls back to the default");
    }

    #[test]
    fn a_token_left_out_keeps_the_base_mode_value() {
        let p: Palette = toml::from_str("name = \"x\"\nmode = \"light\"\n[colors]\nwindow = \"#010203\"\nbogus = \"#000000\"\n").unwrap();
        let t = p.build(TextSize::Regular);
        assert_eq!(t.window, Hsla::from(rgba(0x010203FF)));
        assert_eq!(t.panel, Theme::light_at(TextSize::Regular).panel);
    }
}
