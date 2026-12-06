// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dark theme's two styles (#1384): neutral greys by default, or the blue-tinted greys of
//! before #1242; the command, `ui.json`, what the window shows, and that the accent and high
//! contrast still apply to both.

use mailcraft_engine::Session;
use serde_json::{Value, json};

use crate::theme::{Accent, DarkStyle, Tokens};
use crate::{MailApp, Services, UiState};

const NOW: i64 = 1_791_993_600;

fn app() -> MailApp {
    let mut a = MailApp::new(Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
    a.autosave = false;
    a
}

/// The tokens the window is drawn with after a frame.
fn shown(a: &mut MailApp, ctx: &egui::Context) -> Tokens {
    a.logic(ctx);
    Tokens::get(ctx)
}

#[test]
fn neutral_is_the_default_and_the_command_refuses_anything_else() {
    let mut a = app();
    assert_eq!(a.ui.dark_style, DarkStyle::Neutral);
    assert_eq!(a.execute("ui.darkStyle", json!({"value": "blue"})).unwrap()["value"], "blue");
    assert_eq!(a.ui.dark_style, DarkStyle::Blue);
    for junk in [json!({}), json!(null), json!([]), json!("blue"), json!({"value": 1}), json!({"value": "green"}), json!({"value": null})] {
        assert!(a.execute("ui.darkStyle", junk).is_err());
    }
    assert_eq!(a.ui.dark_style, DarkStyle::Blue);
    assert_eq!(a.execute("ui.darkStyle", json!({"value": " Neutral "})).unwrap()["value"], "neutral");
}

#[test]
fn the_style_is_saved_and_a_missing_or_unreadable_one_is_neutral() {
    let ui = UiState { dark_style: DarkStyle::Blue, ..UiState::default() };
    let saved: Value = serde_json::to_value(&ui).unwrap();
    assert_eq!(saved["darkStyle"], "blue");
    let back: UiState = serde_json::from_value(saved).unwrap();
    assert_eq!(back.dark_style, DarkStyle::Blue);
    let old: UiState = serde_json::from_value(json!({"theme": "dark", "accent": "teal"})).unwrap();
    assert_eq!((old.dark_style, old.accent), (DarkStyle::Neutral, Accent::Teal));
    for junk in [json!("mauve"), json!(5), json!(null), json!([1]), json!({"a": 1})] {
        let bad: UiState = serde_json::from_value(json!({"theme": "dark", "darkStyle": junk, "accent": "violet"})).unwrap();
        assert_eq!((bad.dark_style, bad.accent), (DarkStyle::Neutral, Accent::Violet));
    }
}

#[test]
fn the_window_shows_the_style_in_dark_only_with_the_accent_and_high_contrast() {
    let mut a = app();
    let ctx = egui::Context::default();
    a.execute("ui.theme", json!({"value": "dark"})).unwrap();
    let neutral = shown(&mut a, &ctx);
    assert_eq!(neutral.canvas, Tokens::dark().canvas);

    a.execute("ui.darkStyle", json!({"value": "blue"})).unwrap();
    let blue = shown(&mut a, &ctx);
    assert_eq!(blue.canvas, Tokens::dark_blue().canvas);
    assert_ne!(blue.canvas, neutral.canvas);
    // Blue-tinted: more blue than red in the window's grey.
    assert!(blue.canvas.b() > blue.canvas.r());
    assert_eq!(blue.accent, Accent::Blue.ink_on_blue(false, None).accent);

    // The accent and high contrast apply to it as to the neutral greys.
    a.execute("ui.accent", json!({"accent": "teal"})).unwrap();
    a.execute("ui.highContrast", json!({"on": true})).unwrap();
    let strong = shown(&mut a, &ctx);
    assert!(strong.high_contrast && strong.dark);
    assert_eq!(strong.accent, Accent::Teal.ink_on_blue(true, None).accent);
    assert_eq!(strong.selection, Accent::Teal.ink_on_blue(true, None).selection);
    assert!(strong.canvas.b() > strong.canvas.r());
    assert_ne!(strong.canvas, Tokens::build(true, Accent::Teal, true).canvas);

    // The light theme is the same in both styles.
    a.execute("ui.theme", json!({"value": "light"})).unwrap();
    let light_blue = shown(&mut a, &ctx);
    a.execute("ui.darkStyle", json!({"value": "neutral"})).unwrap();
    let light_neutral = shown(&mut a, &ctx);
    assert_eq!(light_blue.canvas, light_neutral.canvas);
    assert_eq!(light_blue.canvas, Tokens::build(false, Accent::Teal, true).canvas);
}

/// The blue style is the palette that shipped before #1242.
#[test]
fn the_blue_style_is_the_palette_from_before() {
    let t = Tokens::build_dark(DarkStyle::Blue, Accent::Blue, false);
    let c = egui::Color32::from_rgb;
    assert_eq!((t.canvas, t.panel, t.surface, t.ribbon), (c(0x12, 0x16, 0x1D), c(0x16, 0x1B, 0x23), c(0x1B, 0x21, 0x2B), c(0x20, 0x27, 0x33)));
    assert_eq!((t.text, t.text_dim, t.border), (c(0xF1, 0xF4, 0xF9), c(0xB4, 0xBC, 0xCB), c(0x2C, 0x34, 0x42)));
    assert_eq!((t.accent_soft, t.selection, t.today), (c(0x1F, 0x33, 0x58), c(0x1F, 0x2B, 0x40), c(0x1B, 0x2B, 0x45)));
    // Neutral is what `Tokens::build` gives, as before.
    assert_eq!(Tokens::build_dark(DarkStyle::Neutral, Accent::Violet, true).canvas, Tokens::build(true, Accent::Violet, true).canvas);
}

/// Slate (#1203) is chosen by its code, is lighter than Blue grey, sets the greys it would
/// otherwise inherit from it, and in high contrast is drawn the same as it.
#[test]
fn the_slate_style_is_a_lighter_blue_grey() {
    assert_eq!(DarkStyle::from_code("slate"), Some(DarkStyle::Slate));
    let mut a = app();
    let ctx = egui::Context::default();
    a.execute("ui.theme", json!({"value": "dark"})).unwrap();
    a.execute("ui.darkStyle", json!({"value": "slate"})).unwrap();
    let slate = shown(&mut a, &ctx);
    assert_eq!(slate.canvas, Tokens::dark_slate().canvas);
    assert_eq!(slate.accent, Accent::Blue.ink_on_slate(false, None).accent);

    let (s, b) = (Tokens::dark_slate(), Tokens::dark_blue());
    assert!(s.surface.r() > b.surface.r() && s.surface.b() > b.surface.b());
    assert_ne!(s.track, b.track);
    assert_ne!(s.border_faint, b.border_faint);
    assert_ne!(s.selection_unfocused, b.selection_unfocused);
    assert_ne!(s.selection_edge_unfocused, b.selection_edge_unfocused);

    for accent in [Accent::Blue, Accent::Teal, Accent::Violet, Accent::Graphite] {
        let slate = Tokens::build_dark(DarkStyle::Slate, accent, true);
        let blue = Tokens::build_dark(DarkStyle::Blue, accent, true);
        // High contrast keeps Slate's own mid-tone greys, lighter than Blue grey's, and its accent rows.
        assert!(slate.surface.r() > blue.surface.r() && slate.canvas.r() > blue.canvas.r());
        assert_eq!(slate.accent, blue.accent);
    }
}

/// The coloured title bar: the title bar and tab strip are the accent's own darker shade, with the
/// text on them readable (4.5:1), in every dark style; the owner can turn it off, and high
/// contrast keeps the window's colour.
#[test]
fn the_title_bar_is_a_shade_of_the_accent_and_its_text_reads() {
    fn lum(c: egui::Color32) -> f32 {
        let channel = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    let ratio = |a: egui::Color32, b: egui::Color32| (lum(a).max(lum(b)) + 0.05) / (lum(a).min(lum(b)) + 0.05);
    for style in DarkStyle::ALL {
        for accent in [Accent::Blue, Accent::Teal, Accent::Violet, Accent::Graphite] {
            let choice = crate::theme::ThemeChoice { appearance: crate::theme::Appearance::Dark, accent, dark_style: style, ..Default::default() };
            let plain_look = Tokens::build_dark(style, accent, false);
            let t = choice.palette().dark;
            assert_eq!(t.title_bar, t.tab_strip);
            assert_ne!(t.title_bar, plain_look.title_bar, "{style:?} {accent:?}: the bar has the accent's shade");
            assert!(ratio(t.text, t.title_bar) >= 4.5, "{style:?} {accent:?}: text on the title bar is {:.2}", ratio(t.text, t.title_bar));
            // Nothing but the bar changes.
            assert_eq!((t.canvas, t.ribbon, t.surface), (plain_look.canvas, plain_look.ribbon, plain_look.surface));
            // Turned off, it is the style's own colour; in high contrast it is the window's.
            let off = crate::theme::ThemeChoice { plain_bar: true, ..choice }.palette().dark;
            assert_eq!((off.title_bar, off.tab_strip), (plain_look.title_bar, plain_look.tab_strip));
            let hc = crate::theme::ThemeChoice { high_contrast: true, ..choice }.palette().dark;
            assert_eq!(hc.title_bar, hc.canvas, "{style:?} {accent:?}: high contrast keeps the window's colour");
        }
    }
}

/// The coloured title bar in the Light theme: the accent's shade with white text that reads, drawn
/// on by `Tokens::on_bar`; off, in high contrast and in Classic Light it is the window's colour.
#[test]
fn the_light_themes_title_bar_is_a_shade_of_the_accent_under_white_text() {
    use crate::theme::{Appearance, ThemeChoice};
    fn lum(c: egui::Color32) -> f32 {
        let channel = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    let ratio = |a: egui::Color32, b: egui::Color32| (lum(a).max(lum(b)) + 0.05) / (lum(a).min(lum(b)) + 0.05);
    for accent in [Accent::Blue, Accent::Teal, Accent::Violet, Accent::Graphite] {
        let choice = ThemeChoice { appearance: Appearance::Light, accent, ..Default::default() };
        let plain_look = Tokens::build(false, accent, false).warm();
        let t = choice.palette().light;
        assert_eq!(t.title_bar, t.tab_strip);
        assert_ne!(t.title_bar, plain_look.title_bar, "{accent:?}: the bar has the accent's shade");
        assert!(ratio(egui::Color32::WHITE, t.title_bar) >= 4.5, "{accent:?}: white on the bar is {:.2}", ratio(egui::Color32::WHITE, t.title_bar));
        // What is drawn on the bar is white, and the rest of the window is as it was.
        let on = t.on_bar();
        assert_eq!((on.text, on.icon, on.accent_text), (egui::Color32::WHITE, egui::Color32::WHITE, egui::Color32::WHITE));
        // A disabled button on the bar still shows.
        assert!(ratio(on.text_disabled, t.title_bar) >= 3.0, "{accent:?}: disabled on the bar is {:.2}", ratio(on.text_disabled, t.title_bar));
        assert_eq!((t.canvas, t.ribbon, t.surface, t.text), (plain_look.canvas, plain_look.ribbon, plain_look.surface, plain_look.text));
        // Off, in high contrast, and in Classic Light, it is the window's colour and nothing is changed.
        for other in [
            ThemeChoice { plain_bar: true, ..choice },
            ThemeChoice { high_contrast: true, ..choice },
            ThemeChoice { appearance: Appearance::ClassicLight, ..choice },
        ] {
            let p = other.palette().light;
            assert_eq!(p.title_bar, p.canvas);
            assert_eq!(format!("{:?}", p.on_bar()), format!("{p:?}"));
        }
    }
    // A dark palette's words are light already: only what is disabled is moved, so that it shows.
    for accent in [Accent::Blue, Accent::Teal, Accent::Violet, Accent::Graphite] {
        let dark = ThemeChoice { appearance: Appearance::Dark, accent, ..Default::default() }.palette().dark;
        let on = dark.on_bar();
        assert_eq!((on.text, on.icon, on.accent_text), (dark.text, dark.icon, dark.accent_text));
        assert!(ratio(on.text_disabled, dark.title_bar) >= 3.0, "{accent:?}: disabled on the dark bar is {:.2}", ratio(on.text_disabled, dark.title_bar));
    }
}

/// Slate written as a theme file is drawn like the built-in Slate, in every accent, with high
/// contrast on or off.
#[test]
fn a_theme_file_is_drawn_like_the_built_in_style_it_copies() {
    let theme = crate::theme::user_theme::UserTheme::parse(include_str!("theme/themes/slate.toml")).unwrap();
    for accent in [Accent::Blue, Accent::Teal, Accent::Violet, Accent::Graphite] {
        let built = Tokens::build_dark(DarkStyle::Slate, accent, false).with_accent_bar();
        let file = Tokens::build_user(&theme, accent, None, false).with_accent_bar();
        assert_eq!((file.canvas, file.surface, file.ribbon, file.text_dim), (built.canvas, built.surface, built.ribbon, built.text_dim));
        assert_eq!((file.accent, file.accent_text, file.on_accent, file.accent_soft), (built.accent, built.accent_text, built.on_accent, built.accent_soft));
        assert_eq!((file.title_bar, file.tab_strip), (built.title_bar, built.tab_strip));
        assert_ne!(file.title_bar, file.canvas);
        // High contrast draws a theme as its base is drawn in high contrast.
        let hc = Tokens::build_user(&theme, accent, None, true);
        let blue = Tokens::build_dark(DarkStyle::Blue, accent, true);
        assert_eq!((hc.canvas, hc.surface, hc.border), (blue.canvas, blue.surface, blue.border));
    }
    assert!(DarkStyle::all().starts_with(&DarkStyle::ALL));
    assert_eq!(DarkStyle::from_code("slate"), Some(DarkStyle::Slate));
    assert_eq!(DarkStyle::from_code("user:nothing-here"), None);
}

/// The coloured title bar is on by default, the command and the saved setting turn it off, and the
/// window draws what was chosen.
#[test]
fn the_coloured_title_bar_is_on_until_turned_off() {
    let mut a = app();
    let ctx = egui::Context::default();
    a.execute("ui.theme", json!({"value": "dark"})).unwrap();
    let on = shown(&mut a, &ctx);
    assert!(!a.ui.plain_title_bar);
    assert_ne!(on.title_bar, on.canvas);
    assert_eq!(on.title_bar, on.tab_strip);

    assert_eq!(a.execute("ui.titleBar", json!({"coloured": false})).unwrap()["coloured"], false);
    let off = shown(&mut a, &ctx);
    assert!(a.ui.plain_title_bar);
    assert_eq!((off.title_bar, off.tab_strip), (on.canvas, on.canvas).clone());
    for junk in [json!({}), json!(null), json!({"coloured": "yes"}), json!({"on": true})] {
        assert!(a.execute("ui.titleBar", junk).is_err());
    }
    assert!(a.ui.plain_title_bar);

    a.execute("ui.titleBar", json!({"coloured": true})).unwrap();
    a.execute("ui.highContrast", json!({"on": true})).unwrap();
    let strong = shown(&mut a, &ctx);
    assert_eq!(strong.title_bar, strong.canvas, "high contrast keeps the window's colour");

    let saved: Value = serde_json::to_value(UiState { plain_title_bar: true, ..UiState::default() }).unwrap();
    assert_eq!(saved["plainTitleBar"], true);
    let old: UiState = serde_json::from_value(json!({"theme": "dark"})).unwrap();
    assert!(!old.plain_title_bar, "a setting saved before this one has the coloured bar");
}

/// The Light theme is a soft warm paper, not white: the layers keep their order (window darker than
/// the panes, those darker than the sheets) and the words keep their contrast. Classic Light stays
/// white, and so does High contrast.
#[test]
fn the_light_theme_is_warm_paper_and_classic_light_stays_white() {
    use crate::theme::{Appearance, ThemeChoice};
    let sum = |c: egui::Color32| u32::from(c.r()) + u32::from(c.g()) + u32::from(c.b());
    for accent in [Accent::Blue, Accent::Teal, Accent::Violet, Accent::Graphite] {
        let l = ThemeChoice { appearance: Appearance::Light, accent, plain_bar: true, ..Default::default() }.palette().light;
        assert!(sum(l.canvas) < sum(l.panel) && sum(l.panel) < sum(l.surface), "{accent:?}: layers out of order");
        assert_ne!(l.ribbon, egui::Color32::WHITE, "{accent:?}: the ribbon is still white");
        assert!(l.surface.r() > l.surface.b(), "{accent:?}: the paper has no warmth");
    }
    let classic = ThemeChoice { appearance: Appearance::ClassicLight, ..Default::default() }.palette().light;
    assert_eq!(classic.ribbon, egui::Color32::WHITE);
    let high = ThemeChoice { appearance: Appearance::Light, high_contrast: true, ..Default::default() }.palette().light;
    assert_eq!(high.ribbon, egui::Color32::WHITE);
}

/// The main window's frame is dark under the Light theme's coloured bar, and left to follow the
/// interface otherwise (Classic Light, a plain bar, High contrast, Dark).
#[test]
fn the_window_frame_is_dark_only_under_the_light_themes_coloured_bar() {
    use crate::theme::{Appearance, ThemeChoice, dark_frame_on_light};
    let light = ThemeChoice { appearance: Appearance::Light, ..Default::default() };
    let pref = |a: Appearance| a.preference(None);
    assert!(dark_frame_on_light(pref(Appearance::Light), &light));
    assert!(!dark_frame_on_light(pref(Appearance::Light), &ThemeChoice { plain_bar: true, ..light }));
    assert!(!dark_frame_on_light(pref(Appearance::Light), &ThemeChoice { high_contrast: true, ..light }));
    assert!(!dark_frame_on_light(pref(Appearance::ClassicLight), &ThemeChoice { appearance: Appearance::ClassicLight, ..light }));
    assert!(!dark_frame_on_light(pref(Appearance::Dark), &ThemeChoice { appearance: Appearance::Dark, ..light }));
    // egui's own sync is off only then.
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx, pref(Appearance::Light), &light);
    assert!(!ctx.options(|o| o.sync_window_theme));
    crate::theme::apply(&ctx, pref(Appearance::Dark), &ThemeChoice { appearance: Appearance::Dark, ..light });
    assert!(ctx.options(|o| o.sync_window_theme));
}
