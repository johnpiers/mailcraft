// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dark theme's three styles: neutral greys (the default, #1242), the blue-tinted greys the
//! dark theme had before them (#1384), and Slate, a lighter blue-grey (#1203). The greys differ,
//! and Slate also brightens the status colours to read on them. Each accent has a row of its own
//! for each style, checked by `theme_contrast_tests.rs` like the others. Slate has greys of its
//! own in high contrast too. The owner's own themes (`user_theme.rs`) are further styles, read
//! from files.

use egui::{Color32, Stroke};

use super::Tokens;
use super::accent::{Accent, AccentInk, DEFAULT_CUSTOM_COLOR, custom_ink};
use super::user_theme::{self, Base, Rows, UserTheme};

fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Which greys the dark theme is drawn in. The light theme is the same for both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DarkStyle {
    /// Neutral greys, as in the other Craft programs.
    #[default]
    Neutral,
    /// Greys with a cool, blue tint.
    Blue,
    /// A mid-tone blue-grey, lighter than the other two.
    Slate,
    /// One of the owner's theme files: its place in [`user_theme::registry`].
    User(u8),
}

impl DarkStyle {
    /// The styles the program has, in picker order.
    pub const ALL: [DarkStyle; 3] = [DarkStyle::Neutral, DarkStyle::Blue, DarkStyle::Slate];

    /// Every style the owner can pick, in picker order: the program's, then their theme files.
    pub fn all() -> Vec<DarkStyle> {
        let mine = (0..user_theme::registry().entries.len()).filter_map(|i| u8::try_from(i).ok()).map(DarkStyle::User);
        DarkStyle::ALL.into_iter().chain(mine).collect()
    }

    /// The value used in `ui.json` and by the `ui.darkStyle` command.
    pub fn code(self) -> &'static str {
        match self {
            DarkStyle::Neutral => "neutral",
            DarkStyle::Blue => "blue",
            DarkStyle::Slate => "slate",
            DarkStyle::User(i) => user_theme::registry().entries.get(usize::from(i)).map_or("neutral", |e| e.code),
        }
    }

    /// Whether the style has the coloured title bar when the owner has it on: every one does,
    /// but for a theme file that says `accent_title_bar = false`.
    pub fn coloured_bar(self) -> bool {
        match self {
            DarkStyle::User(i) => user_theme::registry().entries.get(usize::from(i)).is_none_or(|e| e.theme.accent_bar),
            _ => true,
        }
    }

    /// What the picker says of a style of the owner's that falls short of the contrast rules.
    pub fn note(self) -> Option<&'static str> {
        match self {
            DarkStyle::User(i) => user_theme::registry().entries.get(usize::from(i)).and_then(|e| e.note),
            _ => None,
        }
    }

    pub fn from_code(code: &str) -> Option<DarkStyle> {
        DarkStyle::all().into_iter().find(|s| s.code().eq_ignore_ascii_case(code.trim()))
    }

    /// The English name (translated with `tl!` where shown).
    pub fn label(self) -> &'static str {
        match self {
            DarkStyle::Neutral => "Neutral grey",
            DarkStyle::Blue => "Blue grey",
            DarkStyle::Slate => "Slate",
            DarkStyle::User(i) => user_theme::registry().entries.get(usize::from(i)).map_or("Theme", |e| e.name),
        }
    }
}

/// An unknown saved value reads as the default rather than discarding the whole `ui.json`.
impl<'de> serde::Deserialize<'de> for DarkStyle {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = <serde_json::Value as serde::Deserialize>::deserialize(d)?;
        Ok(v.as_str().and_then(DarkStyle::from_code).unwrap_or_default())
    }
}

impl serde::Serialize for DarkStyle {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.code())
    }
}

impl Accent {
    /// The accent's colours on the blue-tinted dark greys, high contrast or not: its washes are
    /// tinted to sit on them. A custom accent is worked out from `custom` against this palette.
    pub fn ink_on_blue(self, high_contrast: bool, custom: Option<egui::Color32>) -> AccentInk {
        let row = |a, at, oa, soft, st, sel, today| AccentInk {
            accent: hex(a),
            text: hex(at),
            on_accent: hex(oa),
            soft: hex(soft),
            soft_text: hex(st),
            selection: hex(sel),
            today: hex(today),
        };
        match (self, high_contrast) {
            (Accent::Blue, false) => row(0x5AA2FF, 0x8FBFFF, 0x08132B, 0x1F3358, 0xCFE0FF, 0x1F2B40, 0x1B2B45),
            (Accent::Teal, false) => row(0x3FD1C0, 0x7DE3D6, 0x04201D, 0x123A38, 0xC4F5EF, 0x15292C, 0x143036),
            (Accent::Violet, false) => row(0xA593FF, 0xC2B6FF, 0x150C3D, 0x2B2358, 0xDDD5FF, 0x221E40, 0x262050),
            (Accent::Graphite, false) => row(0x9AA8BB, 0xC0CAD8, 0x0F1722, 0x2A3342, 0xDDE3EC, 0x202733, 0x232B38),
            (Accent::Blue, true) => row(0x8CC0FF, 0xB5D5FF, 0x051022, 0x1A3A6E, 0xE4EEFF, 0x1A2E4E, 0x183059),
            (Accent::Teal, true) => row(0x6FE8DA, 0x9FF2E8, 0x03201C, 0x0F4440, 0xE0FAF7, 0x123B3A, 0x10403F),
            (Accent::Violet, true) => row(0xC2B6FF, 0xDAD2FF, 0x120A35, 0x352A72, 0xEFEBFF, 0x2A2552, 0x2E2865),
            (Accent::Graphite, true) => row(0xC0CCDB, 0xDCE3EC, 0x0C131D, 0x344055, 0xF0F3F7, 0x2A3342, 0x2E3849),
            (Accent::Custom, high_contrast) => {
                let base = Tokens::dark_blue();
                let base = if high_contrast { base.high_contrast().high_contrast_blue() } else { base };
                custom_ink(custom.unwrap_or(DEFAULT_CUSTOM_COLOR), &base)
            }
        }
    }

    /// The accent's colours on the Slate greys. High contrast uses Blue grey's, as its greys do,
    /// and a custom accent is worked out from `custom` against this palette.
    pub fn ink_on_slate(self, high_contrast: bool, custom: Option<egui::Color32>) -> AccentInk {
        let row = |a, at, oa, soft, st, sel, today| AccentInk {
            accent: hex(a),
            text: hex(at),
            on_accent: hex(oa),
            soft: hex(soft),
            soft_text: hex(st),
            selection: hex(sel),
            today: hex(today),
        };
        match (self, high_contrast) {
            (Accent::Blue, false) => row(0x7AB6FF, 0xA8D0FF, 0x08132B, 0x263B63, 0xDCEAFF, 0x28364F, 0x243654),
            (Accent::Teal, false) => row(0x52E0CF, 0x8CECE0, 0x04201D, 0x184542, 0xD2F8F3, 0x1D363A, 0x1B3E44),
            (Accent::Violet, false) => row(0xB8A8FF, 0xD2C8FF, 0x150C3D, 0x352C68, 0xE6E0FF, 0x2D2850, 0x312A60),
            (Accent::Graphite, false) => row(0xB0BDCE, 0xD2DBE6, 0x0F1722, 0x343F50, 0xE6ECF2, 0x2B3442, 0x2E3848),
            (Accent::Custom, false) => custom_ink(custom.unwrap_or(DEFAULT_CUSTOM_COLOR), &Tokens::dark_slate()),
            (_, true) => self.ink_on_blue(true, custom),
        }
    }
}

impl Tokens {
    /// The tokens for a dark window in `style`, in `accent`, with high contrast on or off.
    pub fn build_dark(style: DarkStyle, accent: Accent, high_contrast: bool) -> Tokens {
        Self::build_dark_choice(style, accent, None, high_contrast)
    }

    /// The tokens for a dark window in `style`, in `accent` — with `custom` as the colour when the
    /// accent is a custom one, fitted to the style's own greys — and high contrast on or off.
    pub fn build_dark_choice(style: DarkStyle, accent: Accent, custom: Option<egui::Color32>, high_contrast: bool) -> Tokens {
        match style {
            DarkStyle::Neutral => Tokens::build_choice(true, accent, custom, high_contrast),
            DarkStyle::User(i) => match user_theme::registry().entries.get(usize::from(i)) {
                Some(entry) => Tokens::build_user(&entry.theme, accent, custom, high_contrast),
                None => Tokens::build_choice(true, accent, custom, high_contrast),
            },
            DarkStyle::Blue | DarkStyle::Slate => {
                let slate = style == DarkStyle::Slate;
                let base = if slate { Tokens::dark_slate() } else { Tokens::dark_blue() };
                let base = match (high_contrast, slate) {
                    (true, true) => base.high_contrast().high_contrast_slate(),
                    (true, false) => base.high_contrast().high_contrast_blue(),
                    (false, _) => base,
                };
                let ink = match accent {
                    Accent::Custom => custom_ink(custom.unwrap_or(DEFAULT_CUSTOM_COLOR), &base),
                    a if slate => a.ink_on_slate(high_contrast, custom),
                    a => a.ink_on_blue(high_contrast, custom),
                };
                base.with_accent(ink)
            }
        }
    }

    /// The tokens for one of the owner's themes in `accent`. High contrast draws it as the
    /// theme's base is drawn in high contrast, since a theme file sets only the normal colours;
    /// the title bar and tab strip are the theme's own colours.
    pub fn build_user(theme: &UserTheme, accent: Accent, custom: Option<egui::Color32>, high_contrast: bool) -> Tokens {
        let base = theme.tokens();
        let base = match (high_contrast, theme.base) {
            (false, _) => base,
            (true, Base::Neutral) => base.high_contrast(),
            (true, Base::Blue) => base.high_contrast().high_contrast_blue(),
        };
        let ink = match accent {
            Accent::Custom => custom_ink(custom.unwrap_or(DEFAULT_CUSTOM_COLOR), &base),
            a => match theme.accents {
                Rows::Neutral => a.ink(true, high_contrast, custom),
                Rows::Blue => a.ink_on_blue(high_contrast, custom),
                Rows::Slate => a.ink_on_slate(high_contrast, custom),
            },
        };
        base.with_accent(ink)
    }

    /// The title bar and tab strip in a darker shade of the accent, so that the text on them
    /// reads (4.6:1 or better): the palette's own text in a dark one, white in a light one (which
    /// [`Tokens::on_bar`] draws on it). Not in high contrast, which keeps the window's own colour
    /// (see [`ThemeChoice::palette`]).
    pub fn with_accent_bar(mut self) -> Tokens {
        let ink = if self.dark { self.text } else { Color32::WHITE };
        let bar = slate_title_bar(self.accent, ink);
        self.title_bar = bar;
        self.tab_strip = bar;
        self
    }

    /// The dark palette in blue-tinted greys: one cool ramp, window to folder pane to list to
    /// ribbon. Everything that is not a grey is the neutral palette's ([`Tokens::dark`]).
    pub fn dark_blue() -> Tokens {
        let t = Tokens::dark();
        let window = hex(0x12161D);
        let panel = hex(0x161B23);
        let surface = hex(0x1B212B);
        let text = hex(0xF1F4F9);
        let hover = hex(0x2A3240);
        let soft = hex(0x1F3358);
        let input_border = hex(0x7D889C);
        let ribbon = hex(0x202733);
        let dim = hex(0xB4BCCB);
        Tokens {
            title_bar: window,
            ribbon,
            tab_strip: window,
            nav: window,
            canvas: window,
            panel,
            surface,
            border: hex(0x2C3442),
            border_strong: hex(0x4A5568),
            text,
            text_dim: dim,
            text_disabled: hex(0x6E788C),
            icon: hex(0xDFE4EC),
            hover,
            pressed: hex(0x364052),
            checked: soft,
            input: surface,
            input_border,
            group_label: dim,
            status_bar: window,
            selection: hex(0x1F2B40),
            flagged_row: hex(0x34262C),
            off_hours: hex(0x171C24),
            today: hex(0x1B2B45),
            menu: ribbon,
            selection_unfocused: hex(0x1A2230),
            selection_edge_unfocused: hex(0x4A5872),
            selection_pill: soft,
            accent_soft: soft,
            pill_quiet: hex(0x262E3B),
            hover_subtle: hover.linear_multiply(0.6),
            hover_nav: panel.lerp_to_gamma(hover, 0.7),
            surface_sunken: surface.linear_multiply(0.55),
            rule: hex(0x3A4353),
            border_faint: hex(0x222934),
            track: hex(0x364052),
            lane: panel,
            ribbon_edge: Stroke::new(1.0, hex(0x2A3240)),
            field_edge: input_border,
            backstage_column: panel,
            backstage_ink: text,
            ink_on_dark: text,
            ink_on_light: surface,
            ..t
        }
    }

    /// The Slate palette: [`Tokens::dark_blue`] lifted to mid-tone greys, with lighter dim text
    /// and status colours to read on them.
    pub fn dark_slate() -> Tokens {
        let mut t = Tokens::dark_blue();
        let window = hex(0x252A34);
        let panel = hex(0x2B313D);
        let surface = hex(0x323846);
        let ribbon = hex(0x3A4151);
        let hover = hex(0x41495B);
        let dim = hex(0xCBD2DF);
        t.title_bar = window;
        t.tab_strip = window;
        t.nav = window;
        t.canvas = window;
        t.status_bar = window;
        t.panel = panel;
        t.lane = panel;
        t.backstage_column = panel;
        t.surface = surface;
        t.input = surface;
        t.ribbon = ribbon;
        t.menu = ribbon;
        t.hover = hover;
        t.pressed = hex(0x4D576B);
        t.border = hex(0x454E61);
        t.border_strong = hex(0x647089);
        t.border_faint = hex(0x3A4252);
        t.rule = hex(0x525C72);
        t.track = hex(0x525C72);
        t.input_border = hex(0x939FB4);
        t.field_edge = t.input_border;
        t.ribbon_edge = Stroke::new(1.0, t.border);
        t.text_dim = dim;
        t.group_label = dim;
        t.text_disabled = hex(0x9BA4B8);
        t.red = hex(0xFF9494);
        t.green = hex(0x72D49E);
        t.orange = hex(0xF7B267);
        t.blue = hex(0x8FB8FF);
        t.overdue = hex(0xFFB3B3);
        t.icon_red = hex(0xFF9494);
        t.icon_yellow = hex(0xF2C65A);
        t.icon_green = hex(0x72D49E);
        t.icon_purple = hex(0xC6AEFF);
        t.selection = hex(0x28364F);
        t.selection_unfocused = hex(0x2D3544);
        t.selection_edge_unfocused = hex(0x7A87A3);
        t.flagged_row = hex(0x49353D);
        t.off_hours = hex(0x2D3340);
        t.today = hex(0x243654);
        t.pill_quiet = hex(0x3C4455);
        t.hover_subtle = hover.linear_multiply(0.6);
        t.hover_nav = panel.lerp_to_gamma(hover, 0.7);
        t.surface_sunken = surface.linear_multiply(0.55);
        t
    }

    /// The blue-tinted dark palette made stronger: the greys [`Tokens::high_contrast`] gives the
    /// neutral one, in the same cool ramp. Called on tokens that are already high contrast.
    pub(super) fn high_contrast_blue(mut self) -> Tokens {
        let window = hex(0x080A0E);
        let panel = hex(0x0C0F14);
        let surface = hex(0x10141A);
        let ribbon = hex(0x161B23);
        let hover = hex(0x262F3D);
        self.title_bar = window;
        self.tab_strip = window;
        self.nav = window;
        self.canvas = window;
        self.status_bar = window;
        self.panel = panel;
        self.lane = panel;
        self.surface = surface;
        self.input = surface;
        self.ribbon = ribbon;
        self.menu = ribbon;
        self.text_dim = hex(0xE0E6F0);
        self.group_label = hex(0xE0E6F0);
        self.text_disabled = hex(0x9AA5B8);
        self.border = hex(0x9AA6BA);
        self.border_strong = hex(0xC8D0DE);
        self.input_border = hex(0xC0C9D8);
        self.field_edge = self.input_border;
        self.rule = hex(0x667286);
        self.border_faint = hex(0x667286);
        self.ribbon_edge = Stroke::new(1.0, self.border);
        self.hover = hover;
        self.pressed = hex(0x3A4556);
        self.track = hex(0x5A6578);
        self.pill_quiet = hex(0x2A3342);
        self.selection_unfocused = hex(0x1A2230);
        self.selection_edge_unfocused = hex(0xA0AEC6);
        self.flagged_row = hex(0x3E2830);
        self.off_hours = hex(0x0E1218);
        self.backstage_column = panel;
        self.ink_on_light = surface;
        self.hover_subtle = hover.linear_multiply(0.6);
        self.hover_nav = panel.lerp_to_gamma(hover, 0.7);
        self.surface_sunken = surface.linear_multiply(0.55);
        self
    }

    /// Slate made stronger: its own mid-tone greys, a notch deeper, with white text and firm
    /// borders. Called on tokens that are already high contrast.
    pub(super) fn high_contrast_slate(mut self) -> Tokens {
        let window = hex(0x1C2029);
        let panel = hex(0x20252F);
        let surface = hex(0x262B37);
        let ribbon = hex(0x2D3341);
        let hover = hex(0x3C455A);
        self.title_bar = window;
        self.tab_strip = window;
        self.nav = window;
        self.canvas = window;
        self.status_bar = window;
        self.panel = panel;
        self.lane = panel;
        self.surface = surface;
        self.input = surface;
        self.ribbon = ribbon;
        self.menu = ribbon;
        self.text_dim = hex(0xE8ECF4);
        self.group_label = hex(0xE8ECF4);
        self.text_disabled = hex(0xA9B2C4);
        self.border = hex(0xBDC7DA);
        self.border_strong = hex(0xCDD5E3);
        self.input_border = hex(0xC6CEDC);
        self.field_edge = self.input_border;
        self.rule = hex(0x7A86A0);
        self.border_faint = hex(0x7A86A0);
        self.ribbon_edge = Stroke::new(1.0, self.border);
        self.hover = hover;
        self.pressed = hex(0x535E75);
        self.track = hex(0x66718A);
        self.pill_quiet = hex(0x384052);
        self.selection_unfocused = hex(0x2A3242);
        self.selection_edge_unfocused = hex(0xB0BCD2);
        self.flagged_row = hex(0x432E35);
        self.red = hex(0xFFA3A3);
        self.overdue = hex(0xFFBABA);
        self.off_hours = hex(0x20252E);
        self.backstage_column = panel;
        self.ink_on_light = surface;
        self.hover_subtle = hover.linear_multiply(0.6);
        self.hover_nav = panel.lerp_to_gamma(hover, 0.7);
        self.surface_sunken = surface.linear_multiply(0.55);
        self
    }
}

/// The accent darkened step by step, towards black, until `text` reads on it at 4.6:1: the colour
/// of Slate's title bar and tab strip.
fn slate_title_bar(accent: Color32, text: Color32) -> Color32 {
    fn lum(c: Color32) -> f32 {
        let channel = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    let ratio = |a: Color32, b: Color32| (lum(a).max(lum(b)) + 0.05) / (lum(a).min(lum(b)) + 0.05);
    let mut bar = accent;
    for step in 0_u8..=90 {
        bar = accent.lerp_to_gamma(Color32::BLACK, f32::from(step) / 100.0);
        if ratio(text, bar) >= 4.6 {
            break;
        }
    }
    bar
}
