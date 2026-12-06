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

use super::{Accent, Tokens, contrast, parse_hex_color};

/// The palette a theme file starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Neutral,
    Blue,
}

/// Which of the program's rows of accent colours (blue, teal, violet, graphite and the custom
/// colour) suit a theme's greys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rows {
    Neutral,
    Blue,
    Slate,
}

/// A theme file that has been read and checked: a name, a base, the accent rows and the colours
/// it sets.
#[derive(Clone, Debug)]
pub struct UserTheme {
    pub name: String,
    pub base: Base,
    pub accents: Rows,
    /// The title bar and tab strip are a darker shade of the accent when the owner has the coloured
    /// title bar on (the default); false keeps the colours the file gives them.
    pub accent_bar: bool,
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
            if !["name", "base", "accents", "accent_title_bar", "colours"].contains(&key.as_str()) {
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
        let accents = match table.get("accents").and_then(|v| v.as_str()).map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            None => match base {
                Base::Neutral => Rows::Neutral,
                Base::Blue => Rows::Blue,
            },
            Some("neutral") => Rows::Neutral,
            Some("blue") => Rows::Blue,
            Some("slate") => Rows::Slate,
            Some(other) => {
                problems.push(format!("`accents` is neutral, blue or slate, not `{other}`"));
                Rows::Blue
            }
        };
        let accent_bar = match table.get("accent_title_bar") {
            None => true,
            Some(toml::Value::Boolean(b)) => *b,
            Some(_) => {
                problems.push("`accent_title_bar` is true or false".into());
                false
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
        if problems.is_empty() { Ok(UserTheme { name, base, accents, accent_bar, colours }) } else { Err(problems) }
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
pub fn load_dir(dir: &std::path::Path) -> Vec<(std::path::PathBuf, Result<UserTheme, Vec<String>>)> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let theme = match std::fs::read_to_string(&path) {
                Ok(text) => UserTheme::parse(&text),
                Err(e) => Err(vec![format!("cannot be read: {e}")]),
            };
            (path, theme)
        })
        .collect()
}

/// The folder the owner's theme files are in: `MAILCRAFT_THEMES` when it is set, otherwise
/// `themes` in the settings folder (`$XDG_CONFIG_HOME/mailcraft` or `~/.config/mailcraft`, on
/// Windows `%APPDATA%\MailCraft`, on macOS `~/Library/Application Support/MailCraft`).
#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(test, allow(dead_code))]
pub fn theme_dir() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    if let Some(dir) = std::env::var_os("MAILCRAFT_THEMES").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let settings = if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support/MailCraft"))
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("MailCraft"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|c| c.join("mailcraft"))
    };
    settings.map(|d| d.join("themes"))
}

/// A theme file that was read: the code it is saved under (`user:` and the file's name without
/// `.toml`) and its name as the picker shows it. Both live as long as the program. `contrast` is
/// every rule of the interface's contrast the theme's colours fall short of, in each of the four
/// accents; `note` says so in a few lines for the picker, and is None for a theme that passes.
#[derive(Debug)]
pub struct Entry {
    pub code: &'static str,
    pub name: &'static str,
    pub theme: UserTheme,
    #[cfg_attr(not(test), allow(dead_code))]
    pub contrast: Vec<String>,
    pub note: Option<&'static str>,
}

/// The contrast rules `theme` falls short of in the normal colours, with the accents it does so in
/// named when it is not all four. (High contrast draws a theme as its base is drawn.)
fn contrast_problems(theme: &UserTheme) -> Vec<String> {
    let mut found: Vec<(String, Vec<&str>)> = Vec::new();
    for (label, accent) in [("Blue", Accent::Blue), ("Teal", Accent::Teal), ("Violet", Accent::Violet), ("Graphite", Accent::Graphite)] {
        for message in contrast::failures(&Tokens::build_user(theme, accent, None, false), false) {
            match found.iter_mut().find(|(m, _)| *m == message) {
                Some((_, accents)) => accents.push(label),
                None => found.push((message, vec![label])),
            }
        }
    }
    found.into_iter().map(|(m, accents)| if accents.len() == 4 { m } else { format!("{m} ({})", accents.join(", ")) }).collect()
}

/// What the picker says of a theme that falls short: the first few rules, and how many more.
fn note_of(problems: &[String]) -> Option<&'static str> {
    if problems.is_empty() {
        return None;
    }
    let mut text = format!("Falls short of the contrast rules:\n{}", problems.iter().take(4).map(|p| format!("• {p}")).collect::<Vec<_>>().join("\n"));
    if problems.len() > 4 {
        text.push_str(&format!("\n…and {} more (see mailcraft.log)", problems.len() - 4));
    }
    Some(Box::leak(text.into_boxed_str()))
}

/// The owner's themes, in the order of their file names, and the files that could not be read.
#[derive(Debug, Default)]
pub struct Registry {
    pub entries: Vec<Entry>,
    pub problems: Vec<(std::path::PathBuf, Vec<String>)>,
}

/// The most themes the picker lists.
const MOST: usize = 200;

/// Reads the theme files of `dir` into a registry.
#[cfg(not(target_arch = "wasm32"))]
pub fn build_registry(dir: Option<&std::path::Path>) -> Registry {
    let mut registry = Registry::default();
    for (path, theme) in dir.map(load_dir).unwrap_or_default() {
        match theme {
            Ok(theme) if registry.entries.len() < MOST => {
                let stem = path.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
                let contrast = contrast_problems(&theme);
                if !contrast.is_empty() {
                    log::warn!("theme file {}: falls short of the contrast rules: {}", path.display(), contrast.join("; "));
                }
                registry.entries.push(Entry {
                    code: Box::leak(format!("user:{stem}").into_boxed_str()),
                    name: Box::leak(theme.name.clone().into_boxed_str()),
                    note: note_of(&contrast),
                    contrast,
                    theme,
                });
            }
            Ok(_) => registry.problems.push((path, vec![format!("only the first {MOST} themes are used")])),
            Err(problems) => registry.problems.push((path, problems)),
        }
    }
    for (path, problems) in &registry.problems {
        log::warn!("theme file {}: {}", path.display(), problems.join("; "));
    }
    registry
}

/// The owner's themes, read from the themes folder the first time they are asked for. (Under
/// test, and in the browser, there are none.)
pub fn registry() -> &'static Registry {
    static REGISTRY: std::sync::OnceLock<Registry> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| {
        #[cfg(all(not(test), not(target_arch = "wasm32")))]
        {
            build_registry(theme_dir().as_deref())
        }
        #[cfg(any(test, target_arch = "wasm32"))]
        {
            Registry::default()
        }
    })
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
        assert_eq!(found[0].1.as_ref().unwrap().name, "Slate");
        assert!(found[1].1.as_ref().unwrap_err()[0].contains("nope"));
        assert!(load_dir(&dir.path().join("missing")).is_empty());
    }

    #[test]
    fn the_registry_names_a_theme_by_its_file_and_keeps_the_bad_files_apart() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("My-Slate.toml"), SLATE).unwrap();
        std::fs::write(dir.path().join("bad.toml"), "name = \"Bad\"\nbase = \"pink\"\n").unwrap();
        let registry = build_registry(Some(dir.path()));
        assert_eq!(registry.entries.len(), 1);
        assert_eq!((registry.entries[0].code, registry.entries[0].name), ("user:my-slate", "Slate"));
        assert_eq!(registry.problems.len(), 1);
        assert!(build_registry(None).entries.is_empty());
        // Slate passes the contrast rules, as the program's own does.
        assert!(registry.entries[0].contrast.is_empty() && registry.entries[0].note.is_none(), "{:?}", registry.entries[0].contrast);
    }

    /// A theme whose colours fall short is still listed, with the rules it misses.
    #[test]
    fn a_theme_that_misses_the_contrast_rules_says_which() {
        let dir = tempfile::tempdir().unwrap();
        let grey = SLATE.replace("ribbon = \"#3A4151\"", "ribbon = \"#707070\"");
        assert_ne!(grey, SLATE);
        std::fs::write(dir.path().join("grey.toml"), grey).unwrap();
        let registry = build_registry(Some(dir.path()));
        let entry = &registry.entries[0];
        assert!(entry.contrast.iter().any(|p| p.starts_with("text on ribbon is")), "{:?}", entry.contrast);
        let note = entry.note.expect("a note for the picker");
        assert!(note.starts_with("Falls short of the contrast rules:") && note.contains("text on ribbon"), "{note}");
    }

    #[test]
    fn the_title_bar_is_the_accents_unless_the_file_says_not() {
        let bar = |text: &str| UserTheme::parse(text).map(|t| t.accent_bar);
        assert_eq!(bar("name = \"A\"\n"), Ok(true));
        assert_eq!(bar("name = \"A\"\naccent_title_bar = false\n"), Ok(false));
        assert!(bar("name = \"A\"\naccent_title_bar = \"yes\"\n").is_err());
        assert_eq!(bar(SLATE), Ok(true));
    }

    #[test]
    fn the_accent_rows_follow_the_base_unless_the_file_says() {
        let rows = |text: &str| UserTheme::parse(text).unwrap().accents;
        assert_eq!(rows("name = \"A\"\n"), Rows::Blue);
        assert_eq!(rows("name = \"A\"\nbase = \"neutral\"\n"), Rows::Neutral);
        assert_eq!(rows("name = \"A\"\naccents = \"slate\"\n"), Rows::Slate);
        assert!(UserTheme::parse("name = \"A\"\naccents = \"red\"\n").is_err());
        assert_eq!(UserTheme::parse(SLATE).unwrap().accents, Rows::Slate);
    }
}
