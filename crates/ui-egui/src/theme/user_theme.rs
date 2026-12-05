// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! A dark theme written as data: a TOML file naming the palette it starts from and the colours
//! it changes. `themes/slate.toml` is Slate as such a file.
//!
//! The colours are named as [`Tokens`]' own fields (`title_bar`, `panel`, `surface`, ...). A
//! few colours follow from others when the file names the others but not them: `group_label` is
//! `text_dim`, `field_edge` is `input_border`, `ribbon_edge` is `border`, and the three hover and
//! sunken shades are worked out from `hover`, `panel` and `surface`.

use egui::{Color32, Stroke};

use super::{Tokens, parse_hex_color};

/// The palette a theme file starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Neutral,
    Blue,
}

/// A theme file that has been read and checked: a name, a base and the colours it sets.
#[derive(Clone, Debug)]
pub struct UserTheme {
    pub name: String,
    pub base: Base,
    colours: Vec<(&'static str, Color32)>,
}

/// Sets the colour of the field named `key`; false when no field has that name. Colours that
/// follow from others (see the module's comment) are in [`UserTheme::tokens`].
macro_rules! fields {
    ($($name:ident),* $(,)?) => {
        const KEYS: &[&str] = &[$(stringify!($name)),*, "ribbon_edge"];

        fn set(t: &mut Tokens, key: &str, c: Color32) -> bool {
            match key {
                $(stringify!($name) => t.$name = c,)*
                "ribbon_edge" => t.ribbon_edge = Stroke::new(1.0, c),
                _ => return false,
            }
            true
        }
    };
}

fields!(
    title_bar,
    ribbon,
    tab_strip,
    nav,
    canvas,
    panel,
    surface,
    border,
    border_strong,
    text,
    text_dim,
    text_disabled,
    icon,
    hover,
    pressed,
    checked,
    input,
    input_border,
    group_label,
    status_bar,
    selection,
    find_highlight,
    flagged_row,
    overdue,
    off_hours,
    today,
    menu,
    blue,
    red,
    green,
    orange,
    icon_red,
    icon_yellow,
    icon_green,
    icon_purple,
    text_selection,
    selection_unfocused,
    group_header,
    selection_edge,
    selection_edge_unfocused,
    accent_soft,
    accent_soft_text,
    pill_quiet,
    border_faint,
    selection_pill,
    hover_subtle,
    hover_nav,
    surface_sunken,
    focus_ring,
    rule,
    track,
    lane,
    field_edge,
    backstage_column,
    backstage_ink,
    backstage_mark,
    band_chosen,
    band_meeting,
);

impl UserTheme {
    /// Reads a theme file's text. Every problem found is returned, not only the first.
    pub fn parse(text: &str) -> Result<UserTheme, Vec<String>> {
        let table: toml::Table = text.parse().map_err(|e: toml::de::Error| vec![format!("not valid TOML: {e}")])?;
        let mut problems = Vec::new();
        for key in table.keys() {
            if !["name", "base", "colours"].contains(&key.as_str()) {
                problems.push(format!("unknown setting `{key}`"));
            }
        }
        let name = match table.get("name").and_then(|v| v.as_str()).map(str::trim) {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => {
                problems.push("`name` is missing".into());
                String::new()
            }
        };
        let base = match table.get("base").and_then(|v| v.as_str()).map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            None | Some("blue") => Base::Blue,
            Some("neutral") => Base::Neutral,
            Some(other) => {
                problems.push(format!("`base` is neutral or blue, not `{other}`"));
                Base::Blue
            }
        };
        let mut colours = Vec::new();
        match table.get("colours") {
            None => {}
            Some(toml::Value::Table(list)) => {
                for (key, value) in list {
                    let Some(known) = KEYS.iter().find(|k| **k == key.as_str()) else {
                        problems.push(format!("`{key}` is not a colour of the interface"));
                        continue;
                    };
                    match value.as_str().and_then(parse_hex_color) {
                        Some(c) => colours.push((*known, c)),
                        None => problems.push(format!("`{key}` is not a colour like \"#rrggbb\"")),
                    }
                }
            }
            Some(_) => problems.push("`colours` is a table of `name = \"#rrggbb\"` lines".into()),
        }
        if problems.is_empty() { Ok(UserTheme { name, base, colours }) } else { Err(problems) }
    }

    /// The palette: the base with this theme's colours set, and the colours that follow from
    /// others worked out unless the theme names them.
    pub fn tokens(&self) -> Tokens {
        let mut t = match self.base {
            Base::Neutral => Tokens::dark(),
            Base::Blue => Tokens::dark_blue(),
        };
        let named = |key: &str| self.colours.iter().any(|(k, _)| *k == key);
        for (key, c) in &self.colours {
            set(&mut t, key, *c);
        }
        // A colour that follows from others is worked out when the file names one of them and
        // not the colour itself; otherwise the base's stands.
        let follows = |key: &str, from: &[&str]| !named(key) && from.iter().any(|f| named(f));
        if follows("group_label", &["text_dim"]) {
            t.group_label = t.text_dim;
        }
        if follows("field_edge", &["input_border"]) {
            t.field_edge = t.input_border;
        }
        if follows("ribbon_edge", &["border"]) {
            t.ribbon_edge = Stroke::new(1.0, t.border);
        }
        if follows("hover_subtle", &["hover"]) {
            t.hover_subtle = t.hover.linear_multiply(0.6);
        }
        if follows("hover_nav", &["panel", "hover"]) {
            t.hover_nav = t.panel.lerp_to_gamma(t.hover, 0.7);
        }
        if follows("surface_sunken", &["surface"]) {
            t.surface_sunken = t.surface.linear_multiply(0.55);
        }
        t
    }
}

/// The theme files in `dir` (those ending in `.toml`, by name), each read and checked; a file
/// that has a problem is returned with the list of them, so the owner can be told.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_dir(dir: &std::path::Path) -> Vec<Result<UserTheme, (std::path::PathBuf, Vec<String>)>> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    files.sort();
    files
        .into_iter()
        .map(|path| match std::fs::read_to_string(&path) {
            Ok(text) => UserTheme::parse(&text).map_err(|problems| (path, problems)),
            Err(e) => Err((path, vec![format!("cannot be read: {e}")])),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLATE: &str = include_str!("themes/slate.toml");

    /// Slate as a file is exactly the palette the program builds for Slate.
    #[test]
    fn the_slate_file_is_the_slate_palette() {
        let theme = UserTheme::parse(SLATE).expect("slate.toml is a valid theme");
        assert_eq!(theme.name, "Slate");
        assert_eq!(format!("{:?}", theme.tokens()), format!("{:?}", Tokens::dark_slate()));
    }

    #[test]
    fn a_theme_with_nothing_set_is_its_base() {
        let theme = UserTheme::parse("name = \"Plain\"\nbase = \"neutral\"\n").unwrap();
        assert_eq!(format!("{:?}", theme.tokens()), format!("{:?}", Tokens::dark()));
    }

    #[test]
    fn every_problem_in_a_file_is_reported() {
        let text = "name = \"\"\nbase = \"pink\"\nsize = 3\n[colours]\nsurface = \"#12\"\nsurfce = \"#323846\"\n";
        let problems = UserTheme::parse(text).unwrap_err();
        assert_eq!(problems.len(), 5, "{problems:?}");
        assert!(problems.iter().any(|p| p.contains("surfce")));
        assert!(UserTheme::parse("name = ").is_err());
    }

    #[test]
    fn a_colour_named_in_the_file_is_not_worked_out() {
        let text = "name = \"X\"\n[colours]\nhover = \"#111111\"\nhover_subtle = \"#222222\"\n";
        let t = UserTheme::parse(text).unwrap().tokens();
        assert_eq!(t.hover_subtle, Color32::from_rgb(0x22, 0x22, 0x22));
        assert_eq!(t.hover_nav, t.panel.lerp_to_gamma(t.hover, 0.7));
    }

    #[test]
    fn a_folder_of_theme_files_is_read_and_a_bad_one_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a-slate.toml"), SLATE).unwrap();
        std::fs::write(dir.path().join("b-bad.toml"), "name = \"Bad\"\n[colours]\nnope = \"#000000\"\n").unwrap();
        std::fs::write(dir.path().join("notes.txt"), "not a theme").unwrap();
        let found = load_dir(dir.path());
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].as_ref().unwrap().name, "Slate");
        assert!(found[1].as_ref().unwrap_err().1[0].contains("nope"));
        assert!(load_dir(&dir.path().join("missing")).is_empty());
    }
}
