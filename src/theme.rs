//! The look: a theme - a *design* - is a set of tokens - the window's
//! chrome (as axross-amp's themes: ground, surfaces, text, accent,
//! states) and the city's own (the sky, the fog, the rain, the building
//! colours by file type, the glow) - and a mode: how the city's shader
//! draws the buildings, floors, sea and sky ([`Style`]) and how the
//! camera flies between places ([`FlightStyle`]). Three: Matrix (the
//! default), Datastream (a 90s film cyberspace: towers of glowing text in
//! deep blue space) and Lightgrid (a neon grid: edge-lit blocks on a dark
//! glossy floor). The rest of the spec's themes (night city, blueprint,
//! clay, amber CRT) slot in here as further entries of [`THEMES`].
//!
//! The chrome's text, muted text and accent are checked against the
//! surfaces they lie on (WCAG AA: 4.5 : 1) by the tests below, for every
//! design.

use crate::tree::{Access, FileType, Kind, Owner, Perm, Special};
use egui::{Color32, CornerRadius, Stroke};

/// How the city's shader draws a design (city.wgsl's `design.x`/`y`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Green glass towers with lit windows under the digital rain.
    Matrix = 0,
    /// Towers of text lines in the type's colour, slow streams of light
    /// rising through them, deep blue space with faint vertical streams.
    Datastream = 1,
    /// Dark matte blocks traced by crisp light lines, a dark glossy floor
    /// with an emissive grid.
    Lightgrid = 2,
}

/// How the camera flies to a place (a search hit, a district clicked, the
/// tour): the classic flight up, across and down, or a curved fly-through
/// (the path swings aside in a smooth curve, the view leans into it and
/// the camera banks a little). Reduce motion takes the classic flight,
/// without the bank.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightStyle {
    /// How far the path swings aside (a share of the way; 0: straight).
    pub swing: f32,
    /// The most the view banks into the curve (radians; 0: never).
    pub bank: f32,
    /// How much longer a flight takes than the classic one.
    pub slow: f32,
    /// How low over the roofs it cruises (metres over the highest roof on
    /// the way, at the least; the classic flight keeps 6).
    pub clearance: f32,
}

impl FlightStyle {
    /// Up, across, down: no swing, no bank.
    pub const CLASSIC: FlightStyle = FlightStyle {
        swing: 0.0,
        bank: 0.0,
        slow: 1.0,
        clearance: 6.0,
    };

    pub fn curved(&self) -> bool {
        self.swing > 0.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub key: &'static str,
    pub name: &'static str,

    pub style: Style,
    pub flight: FlightStyle,
    // the window's chrome
    pub ground: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub text: Color32,
    pub strong: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub border: Color32,
    pub selection: Color32,
    pub warn: Color32,
    pub bad: Color32,
    // the city (linear-ish RGB 0..1 for the shaders)
    pub sky_top: [f32; 3],
    pub sky_horizon: [f32; 3],
    pub fog: [f32; 3],
    pub rain: [f32; 3],
    pub grid: [f32; 3],
    pub edge: [f32; 3],
    pub highlight: [f32; 3],
    /// A building's colour by file type (index: [`FileType`] as u8).
    pub types: [Color32; 11],
    /// The labels above the city.
    pub label: Color32,
    pub label_dim: Color32,
    /// Bloom strength, scanline depth (0..1), how much the rain shows.
    pub bloom: f32,
    pub scanlines: f32,
    pub rain_amount: f32,
    /// The windows' shadow (a tint of the ground; RGBA, unmultiplied).
    pub shadow: [u8; 4],
    /// The plates under the names over the city: a building's or a
    /// scale's, an island's title (RGB; laid at 200 - 210 and 190 of 255).
    pub plate: [u8; 3],
    pub title_plate: [u8; 3],
}

impl Theme {
    /// What it is, in a few words (Settings), in the language chosen.
    pub fn words(&self) -> String {
        match self.key {
            "matrix" => t!("theme.matrix.words"),
            "datastream" => t!("theme.datastream.words"),
            _ => t!("theme.lightgrid.words"),
        }
    }
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const MATRIX: Theme = Theme {
    key: "matrix",
    name: "Matrix",

    style: Style::Matrix,
    flight: FlightStyle::CLASSIC,
    ground: rgb(0x020803),
    surface: rgb(0x061208),
    raised: rgb(0x0b1f0f),
    hover: rgb(0x123019),
    pressed: rgb(0x1a4424),
    text: rgb(0x9cf5ae),
    strong: rgb(0xd8ffe0),
    muted: rgb(0x5fb874),
    accent: rgb(0x33ff66),
    border: rgb(0x1f5a2c),
    selection: rgb(0x145c26),
    warn: rgb(0xd6e85a),
    bad: rgb(0xff8a6a),
    sky_top: [0.0, 0.0006, 0.0001],
    sky_horizon: [0.0005, 0.0045, 0.0016],
    fog: [0.0003, 0.0028, 0.001],
    rain: [0.25, 1.0, 0.45],
    grid: [0.05, 0.55, 0.18],
    edge: [0.35, 1.0, 0.5],
    highlight: [0.85, 1.0, 0.9],
    types: [
        rgb(0x1d7a3a), // folder
        rgb(0x39ff6a), // code
        rgb(0x8cf0aa), // document
        rgb(0x2fe0b4), // image
        rgb(0xa6f53c), // video
        rgb(0x62f7b8), // audio
        rgb(0xd4e05a), // archive
        rgb(0x1fae4a), // binary
        rgb(0x44c8e0), // data
        rgb(0x6fd88a), // config
        rgb(0x46a35e), // other
    ],
    label: rgb(0xb8ffc8),
    label_dim: rgb(0x58b06c),
    bloom: 0.5,
    scanlines: 0.10,
    rain_amount: 1.0,
    shadow: [0, 40, 10, 90],
    plate: [0, 20, 8],
    title_plate: [0, 12, 4],
};

/// A 90s film cyberspace: folders and files stand as towers of glowing
/// text lines (their light in the type's colour, slow streams of light
/// rising through them) in a deep blue-black space with faint vertical
/// streams; flights curve through the city and bank a little. Its own
/// look, its own name - nothing of any film's.
pub const DATASTREAM: Theme = Theme {
    key: "datastream",
    name: "Datastream",

    style: Style::Datastream,
    flight: FlightStyle {
        swing: 0.2,
        bank: 8.0 * std::f32::consts::PI / 180.0,
        slow: 1.3,
        clearance: 4.0,
    },
    ground: rgb(0x03040c),
    surface: rgb(0x070a1a),
    raised: rgb(0x0d1330),
    hover: rgb(0x152050),
    pressed: rgb(0x1c2a66),
    text: rgb(0xb4c8ff),
    strong: rgb(0xe6ecff),
    muted: rgb(0x8494cc),
    accent: rgb(0x5fd0ff),
    border: rgb(0x2a3a7a),
    selection: rgb(0x1e3070),
    warn: rgb(0xffd75a),
    bad: rgb(0xff9a7a),
    sky_top: [0.0003, 0.0005, 0.0032],
    sky_horizon: [0.0018, 0.0028, 0.0135],
    fog: [0.0012, 0.0018, 0.0085],
    rain: [0.3, 0.55, 1.0],
    grid: [0.12, 0.28, 0.85],
    edge: [0.55, 0.75, 1.0],
    highlight: [0.9, 0.95, 1.0],
    types: [
        rgb(0x3550b8), // folder
        rgb(0x4fa8ff), // code
        rgb(0xc9d6ff), // document
        rgb(0x8a7cff), // image
        rgb(0xb88cff), // video
        rgb(0x3fd0e0), // audio
        rgb(0xffc35a), // archive
        rgb(0x3a68d0), // binary
        rgb(0x47e0c0), // data
        rgb(0x8fb4ff), // config
        rgb(0x6a7ab8), // other
    ],
    label: rgb(0xd4e0ff),
    label_dim: rgb(0x8496d4),
    bloom: 0.55,
    scanlines: 0.05,
    rain_amount: 1.0,
    shadow: [4, 10, 60, 90],
    plate: [4, 8, 30],
    title_plate: [2, 5, 20],
};

/// A neon grid world: dark matte blocks whose edges are traced by crisp
/// light lines (cyan, orange, white by type), a dark glossy floor with an
/// emissive grid, clean geometry, a soft glow; flights glide in gentle
/// curves. Its own look, its own name - nothing of any film's.
pub const LIGHTGRID: Theme = Theme {
    key: "lightgrid",
    name: "Lightgrid",

    style: Style::Lightgrid,
    flight: FlightStyle {
        swing: 0.12,
        bank: 6.0 * std::f32::consts::PI / 180.0,
        slow: 1.2,
        clearance: 5.0,
    },
    ground: rgb(0x05080b),
    surface: rgb(0x0a1016),
    raised: rgb(0x111b24),
    hover: rgb(0x182a38),
    pressed: rgb(0x203a4c),
    text: rgb(0xc8f4ff),
    strong: rgb(0xffffff),
    muted: rgb(0x7fb4c4),
    accent: rgb(0x3fe6ff),
    border: rgb(0x24546a),
    selection: rgb(0x1a4a5e),
    warn: rgb(0xffb347),
    bad: rgb(0xff9a7a),
    sky_top: [0.0002, 0.0005, 0.001],
    sky_horizon: [0.0016, 0.0058, 0.0105],
    fog: [0.0009, 0.0026, 0.0052],
    rain: [0.4, 0.9, 1.0],
    grid: [0.12, 0.7, 1.0],
    edge: [0.6, 0.95, 1.0],
    highlight: [1.0, 1.0, 1.0],
    types: [
        rgb(0x1f7590), // folder
        rgb(0x3fe6ff), // code
        rgb(0xf0f6ff), // document
        rgb(0x6fd0ff), // image
        rgb(0xff9a2e), // video
        rgb(0xffc06a), // audio
        rgb(0xff8f3a), // archive
        rgb(0x2fa3c8), // binary
        rgb(0x9af0ff), // data
        rgb(0xd0e8ff), // config
        rgb(0x5f8fa0), // other
    ],
    label: rgb(0xe8fbff),
    label_dim: rgb(0x86c4d6),
    bloom: 0.6,
    scanlines: 0.0,
    rain_amount: 0.0,
    shadow: [0, 24, 34, 90],
    plate: [2, 14, 20],
    title_plate: [1, 8, 12],
};

/// The themes, the first the default.
pub static THEMES: [Theme; 3] = [MATRIX, DATASTREAM, LIGHTGRID];

pub fn find(key: &str) -> &'static Theme {
    THEMES.iter().find(|t| t.key == key).unwrap_or(&THEMES[0])
}

/// The access view's colours: the fill says whose (yours green, root's
/// blue, a system user's teal, another person's violet, not known grey),
/// its strength what you may (read and write full, read only half, nothing
/// dim - and an amber edge), amber what runs with another's rights
/// (set-user-id, set-group-id), pale amber what anyone may change. No red
/// (the flash rules).
pub const ACCESS_OWNERS: [(Owner, Color32); 5] = [
    (Owner::Me, rgb(0x39ff6a)),
    (Owner::Root, rgb(0x3f8cff)),
    (Owner::System, rgb(0x45c0e8)),
    (Owner::Other, rgb(0xb98cff)),
    (Owner::Unknown, rgb(0x7a8a80)),
];
pub const ACCESS_SETID: Color32 = rgb(0xffa526);
/// The system's own trees' colours (/dev, /proc, /sys).
pub const SYSTEM_DEVICE: Color32 = rgb(0x3fd6c8);
pub const SYSTEM_PROCESS: Color32 = rgb(0x9b7bff);
pub const SYSTEM_FILE: Color32 = rgb(0x6f9fd8);
pub const SYSTEM_LINK: Color32 = rgb(0x7a8a80);
pub const ACCESS_WORLD: Color32 = rgb(0xffe08a);

/// How strong the fill is for what you may.
pub fn access_strength(a: Access) -> f32 {
    match a {
        Access::ReadWrite => 1.0,
        Access::ReadOnly => 0.5,
        Access::None => 0.26,
        Access::Unknown => 0.6,
    }
}

/// The access view's classes (a far block takes the one that covers most
/// of it): owner x what you may, then the two specials.
pub const ACCESS_CLASSES: usize = 5 * 4 + 2;

pub fn access_class(perm: Perm, kind: Kind) -> usize {
    match perm.special(kind) {
        Special::SetId => 20,
        Special::WorldWritable if kind != Kind::Dir => 21,
        _ => {
            let a = match perm.access(kind) {
                Access::Unknown => 0,
                Access::ReadWrite => 1,
                Access::ReadOnly => 2,
                Access::None => 3,
            };
            perm.owner() as usize * 4 + a
        }
    }
}

/// The colour of an access class.
pub fn access_class_color(class: usize) -> Color32 {
    match class {
        20 => ACCESS_SETID,
        21 => ACCESS_WORLD,
        _ => {
            let owner = Owner::from_u8((class / 4) as u8);
            let a = match class % 4 {
                1 => Access::ReadWrite,
                2 => Access::ReadOnly,
                3 => Access::None,
                _ => Access::Unknown,
            };
            let base = ACCESS_OWNERS
                .iter()
                .find(|(o, _)| *o == owner)
                .map_or(ACCESS_OWNERS[4].1, |(_, c)| *c);
            let k = access_strength(a);
            Color32::from_rgb(
                (base.r() as f32 * k) as u8,
                (base.g() as f32 * k) as u8,
                (base.b() as f32 * k) as u8,
            )
        }
    }
}

impl Theme {
    pub fn type_color(&self, t: FileType) -> Color32 {
        self.types[t as usize]
    }
}

/// egui's look for a theme.
pub fn visuals(t: &Theme) -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.override_text_color = Some(t.text);
    v.panel_fill = t.ground;
    v.window_fill = t.surface;
    v.extreme_bg_color = t.ground;
    v.faint_bg_color = t.raised;
    v.code_bg_color = t.ground;
    v.hyperlink_color = t.accent;
    v.warn_fg_color = t.warn;
    v.error_fg_color = t.bad;
    v.window_stroke = Stroke::new(1.0, t.border);
    v.window_corner_radius = CornerRadius::same(4);
    v.menu_corner_radius = CornerRadius::same(4);
    v.selection.bg_fill = t.selection;
    v.selection.stroke = Stroke::new(1.0, t.strong);
    v.window_shadow = egui::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(t.shadow[0], t.shadow[1], t.shadow[2], t.shadow[3]),
    };
    v.popup_shadow = v.window_shadow;
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = t.surface;
    w.noninteractive.weak_bg_fill = t.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, t.text);
    w.inactive.bg_fill = t.raised;
    w.inactive.weak_bg_fill = t.raised;
    w.inactive.bg_stroke = Stroke::new(1.0, t.border);
    w.inactive.fg_stroke = Stroke::new(1.0, t.text);
    w.hovered.bg_fill = t.hover;
    w.hovered.weak_bg_fill = t.hover;
    w.hovered.bg_stroke = Stroke::new(1.0, t.accent);
    w.hovered.fg_stroke = Stroke::new(1.5, t.strong);
    w.active.bg_fill = t.pressed;
    w.active.weak_bg_fill = t.pressed;
    w.active.bg_stroke = Stroke::new(1.0, t.accent);
    w.active.fg_stroke = Stroke::new(1.5, t.strong);
    w.open.bg_fill = t.pressed;
    w.open.weak_bg_fill = t.pressed;
    w.open.fg_stroke = Stroke::new(1.0, t.strong);
    for s in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        s.corner_radius = CornerRadius::same(3);
    }
    v
}

/// A colour's linear RGB (0..1).
pub fn linear(c: Color32) -> [f32; 3] {
    let f = |v: u8| {
        let c = v as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    [f(c.r()), f(c.g()), f(c.b())]
}

/// WCAG relative luminance.
pub fn luminance(c: Color32) -> f32 {
    let l = linear(c);
    0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
}

pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_readable_on_every_surface() {
        for t in &THEMES {
            for surface in [
                t.ground,
                t.surface,
                t.raised,
                t.hover,
                t.pressed,
                t.selection,
            ] {
                assert!(
                    contrast(t.text, surface) >= 4.5,
                    "{} text on {surface:?}",
                    t.key
                );
                assert!(contrast(t.strong, surface) >= 4.5, "{} strong", t.key);
            }
            for surface in [t.ground, t.surface, t.raised] {
                assert!(
                    contrast(t.muted, surface) >= 4.5,
                    "{} muted on {surface:?}",
                    t.key
                );
                assert!(contrast(t.accent, surface) >= 4.5, "{} accent", t.key);
                assert!(contrast(t.warn, surface) >= 4.5 && contrast(t.bad, surface) >= 4.5);
            }
            // the labels float over a dark city
            assert!(contrast(t.label, Color32::BLACK) >= 7.0);
            assert!(contrast(t.label_dim, Color32::BLACK) >= 4.5);
        }
    }

    #[test]
    fn no_saturated_red_in_the_city() {
        // (WCAG 2.3.2's red flashes: no building colour is saturated red)
        for t in &THEMES {
            for c in t.types {
                let l = linear(c);
                let sum = l[0] + l[1] + l[2];
                assert!(sum <= 0.0 || l[0] / sum < 0.8, "{c:?}");
            }
        }
    }

    #[test]
    fn unknown_keys_fall_back_to_matrix() {
        assert_eq!(find("nope").key, "matrix");
    }

    /// sRGB colour of a linear city colour (0..1 each).
    fn shown(c: [f32; 3]) -> Color32 {
        let f = |v: f32| {
            let v = v.clamp(0.0, 1.0);
            let s = if v <= 0.0031308 {
                v * 12.92
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            };
            (s * 255.0).round() as u8
        };
        Color32::from_rgb(f(c[0]), f(c[1]), f(c[2]))
    }

    #[test]
    fn every_design_is_its_own_and_found_by_its_key() {
        for (k, t) in THEMES.iter().enumerate() {
            assert!(std::ptr::eq(find(t.key), &THEMES[k]));
            assert_eq!(t.style as usize, k, "{}: its shader's design", t.key);
            assert!(!t.words().is_empty());
            // (original names: no film's title, place or vehicle named in
            // what the window shows)
            let shown = format!("{} {} {}", t.key, t.name, t.words()).to_lowercase();
            for word in ["tron", "hacker", "gibson", "cycle", "1995", "1982"] {
                assert!(!shown.contains(word), "{}: {word}", t.key);
            }
        }
        assert_eq!(THEMES[0].key, "matrix", "the default first");
    }

    #[test]
    fn labels_and_overlays_are_readable_over_every_design_s_city() {
        for t in &THEMES {
            // (the labels float over the city's darkest and its haze - the
            // sky at the horizon as shown, its fog)
            for backdrop in [shown(t.sky_top), shown(t.sky_horizon), shown(t.fog)] {
                assert!(contrast(t.label, backdrop) >= 7.0, "{} label", t.key);
                assert!(
                    contrast(t.label_dim, backdrop) >= 4.5,
                    "{} dim label",
                    t.key
                );
            }
            // (the toasts, the tour's caption and the names' plates: strong
            // text on the surface at 90 % over the dark city)
            let plate = t.surface.gamma_multiply(0.9);
            let over = Color32::from_rgb(plate.r(), plate.g(), plate.b());
            assert!(contrast(t.strong, over) >= 7.0, "{} plate", t.key);
            assert!(contrast(t.muted, over) >= 4.5, "{} caption", t.key);
            // (the names' plates: the strongest text and the label on them,
            // the accent and border round them seen against the city)
            for p in [t.plate, t.title_plate] {
                let p = Color32::from_rgb(p[0], p[1], p[2]);
                assert!(contrast(t.strong, p) >= 7.0, "{} name plate", t.key);
                assert!(contrast(t.label, p) >= 7.0, "{} title plate", t.key);
                assert!(contrast(t.accent, p) >= 3.0, "{} plate outline", t.key);
            }
        }
    }

    #[test]
    fn the_designs_flights_are_gentle() {
        assert_eq!(MATRIX.flight, FlightStyle::CLASSIC);
        for t in &THEMES {
            let f = t.flight;
            // (a bank of a few degrees, never more than ten; never faster
            // than the classic flight; the swing a share of the way)
            assert!(f.bank >= 0.0 && f.bank <= 10f32.to_radians(), "{}", t.key);
            assert!(f.slow >= 1.0, "{}", t.key);
            assert!((0.0..=0.3).contains(&f.swing), "{}", t.key);
            assert!(f.clearance >= 2.0, "{}", t.key);
        }
    }
}
