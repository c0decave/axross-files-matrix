//! The keys, in one table: what moves the camera, and what every key and
//! mouse gesture does. The camera's input is read from [`MOVES`]; the
//! first-start hint and the Help window are made from [`HINT`] and
//! [`HELP`]; a test holds the table of controls (docs/KEYS.md) to [`HELP`].

use egui::Key;

/// A way the camera moves while its keys are held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Forward,
    Back,
    Left,
    Right,
    Up,
    Down,
    /// The heading in flight; round the pivot in orbit.
    TurnLeft,
    TurnRight,
}

/// The keys held for each motion (any one of them). Ctrl held alone moves
/// down too ([`CTRL_IS_DOWN`]: egui does not tell the left Ctrl from the
/// right one, so both do; with another key Ctrl is a shortcut's - Ctrl+F,
/// Ctrl+1 - and moves nothing).
pub const MOVES: [(Move, &[Key]); 8] = [
    (Move::Forward, &[Key::W, Key::ArrowUp]),
    (Move::Back, &[Key::S, Key::ArrowDown]),
    (Move::Left, &[Key::A, Key::ArrowLeft]),
    (Move::Right, &[Key::D, Key::ArrowRight]),
    (Move::Up, &[Key::Space, Key::PageUp]),
    (Move::Down, &[Key::C, Key::PageDown]),
    (Move::TurnLeft, &[Key::Q]),
    (Move::TurnRight, &[Key::E]),
];

/// Quit: Ctrl+Q (⌘Q on macOS). Q alone turns left ([`MOVES`]); with
/// Ctrl (or ⌘) held it is this shortcut's and turns nothing.
pub const QUIT: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, Key::Q);

/// Quit's keys pressed this frame, taken from the events: Ctrl+Q (⌘Q)
/// exactly - not with Shift or Alt as well (egui's `consume_shortcut`
/// takes those too, and Ctrl+Alt+Q is how "@" is typed on a German
/// keyboard under Windows: review of quit-menu, L1).
pub fn take_quit(i: &mut egui::InputState) -> bool {
    let mut found = false;
    i.events.retain(|e| {
        let quit = matches!(
            e,
            egui::Event::Key { key: Key::Q, pressed: true, modifiers, .. }
                if modifiers.matches_exact(QUIT.modifiers)
        );
        found |= quit;
        !quit
    });
    found
}

/// Ctrl held alone is [`Move::Down`].
pub const CTRL_IS_DOWN: bool = true;

/// The arrow keys (the Teleport menu's while it is open).
pub fn is_arrow(k: Key) -> bool {
    matches!(
        k,
        Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
    )
}

/// Which motions are held: `down(key)` says whether a key is held,
/// `ctrl_alone` whether Ctrl is held with no other key; `arrows` whether
/// the arrow keys are the camera's now.
pub fn held(down: impl Fn(Key) -> bool, ctrl_alone: bool, arrows: bool) -> [bool; 8] {
    let mut out = [false; 8];
    for (k, (m, keys)) in MOVES.iter().enumerate() {
        out[k] = keys
            .iter()
            .any(|&key| (arrows || !is_arrow(key)) && down(key))
            || (*m == Move::Down && CTRL_IS_DOWN && ctrl_alone);
    }
    out
}

/// The held motions as the camera's input: right, up, forward (-1..1
/// each) and the turn (-1 left .. 1 right).
pub fn axes(held: [bool; 8]) -> ([f32; 3], f32) {
    let on = |m: Move| {
        MOVES
            .iter()
            .position(|(x, _)| *x == m)
            .is_some_and(|k| held[k]) as i32
    };
    (
        [
            (on(Move::Right) - on(Move::Left)) as f32,
            (on(Move::Up) - on(Move::Down)) as f32,
            (on(Move::Forward) - on(Move::Back)) as f32,
        ],
        (on(Move::TurnRight) - on(Move::TurnLeft)) as f32,
    )
}

/// The first start's hint (and the Help window's first line).
pub fn hint() -> String {
    t!("keys.hint")
}

/// The Help window's rows: the keys, what they do (docs/KEYS.md's table of
/// controls says the same). The keys' names stay as they are on a keyboard;
/// the words among them ("wheel", "drag") are translated.
pub fn help() -> Vec<(String, String)> {
    let key = |k: &str| k.to_string();
    vec![
        (key("W A S D"), t!("keys.help.fly")),
        (key("Q / E"), t!("keys.help.turn")),
        (key("Space / C"), t!("keys.help.updown")),
        (key("Shift"), t!("keys.help.shift")),
        (t!("keys.name.wheel"), t!("keys.help.wheel")),
        (t!("keys.name.right_drag"), t!("keys.help.right_drag")),
        (key("M"), t!("keys.help.capture")),
        (key("F"), t!("keys.help.orbit")),
        (t!("keys.name.drag"), t!("keys.help.drag")),
        (t!("keys.name.click"), t!("keys.help.click")),
        (t!("keys.name.search"), t!("keys.help.search")),
        (key("N / Enter"), t!("keys.help.next_hit")),
        (key("T"), t!("keys.help.teleport")),
        (key("1 - 9"), t!("keys.help.spot_jump")),
        (key("Ctrl+1 - 9"), t!("keys.help.spot_save")),
        (key("Home"), t!("keys.help.home")),
        (key("Z"), t!("keys.help.frame")),
        (t!("keys.name.overview"), t!("keys.help.overview")),
        (key("O / Shift+O"), t!("keys.help.open")),
        (key("L"), t!("keys.help.legend")),
        (key("B"), t!("keys.help.heights")),
        (key("P"), t!("keys.help.colours")),
        (key("V"), t!("keys.help.view")),
        (key("Esc"), t!("keys.help.escape")),
        // (Quit's keys in this row's words, not a row of their own: a row
        // more made the Help window's list longer - its scroll bar another
        // picture - and the flash tests' random input read otherwise)
        (key("H / F1"), t!("keys.help.help")),
        (key("F9"), t!("keys.help.anonymous")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_motion_has_its_keys_and_no_key_two_motions() {
        let mut seen = Vec::new();
        for (m, keys) in MOVES {
            assert!(!keys.is_empty(), "{m:?}");
            for k in keys {
                assert!(!seen.contains(k), "{k:?} twice");
                seen.push(*k);
            }
        }
        // (no motion key is a shortcut's: those are in the window's keys)
        for k in [
            Key::F,
            Key::T,
            Key::Home,
            Key::Z,
            Key::H,
            Key::F1,
            Key::Slash,
            Key::N,
            Key::O,
            Key::Escape,
            Key::M,
            Key::L,
            Key::B,
            Key::P,
            Key::V,
            Key::Enter,
            Key::F9,
        ] {
            assert!(!seen.contains(&k), "{k:?} moves and is a shortcut");
        }
    }

    #[test]
    fn keys_make_the_camera_s_input() {
        let only = |key: Key| move |k: Key| k == key;
        assert_eq!(axes(held(only(Key::Q), false, true)), ([0.0; 3], -1.0));
        assert_eq!(axes(held(only(Key::E), false, true)), ([0.0; 3], 1.0));
        assert_eq!(
            axes(held(only(Key::Space), false, true)),
            ([0.0, 1.0, 0.0], 0.0)
        );
        assert_eq!(
            axes(held(only(Key::C), false, true)),
            ([0.0, -1.0, 0.0], 0.0)
        );
        assert_eq!(
            axes(held(only(Key::PageUp), false, true)),
            ([0.0, 1.0, 0.0], 0.0)
        );
        assert_eq!(axes(held(|_| false, true, true)), ([0.0, -1.0, 0.0], 0.0));
        assert_eq!(
            axes(held(only(Key::W), false, true)),
            ([0.0, 0.0, 1.0], 0.0)
        );
        // the arrows only while they are the camera's
        assert_eq!(
            axes(held(only(Key::ArrowUp), false, false)),
            ([0.0; 3], 0.0)
        );
        assert_eq!(
            axes(held(only(Key::ArrowUp), false, true)),
            ([0.0, 0.0, 1.0], 0.0)
        );
    }

    #[test]
    fn the_readme_s_controls_say_what_help_says() {
        // (each Help row's keys stand in the table of controls, docs/KEYS.md)
        let readme = include_str!("../docs/KEYS.md");
        let table = &readme[readme.find("## Controls").expect("the controls")..];
        crate::i18n::load(crate::CATALOGS, crate::i18n::Lang::En);
        for (keys, _) in help() {
            let keys = keys.as_str();
            let first = keys.split(" / ").next().unwrap_or(keys);
            assert!(
                table
                    .lines()
                    .any(|l| l.starts_with('|') && l.contains(first)),
                "README's controls lack {keys}"
            );
        }
        assert!(table.contains("| Q / E |") && table.contains("| Space / C |"));
        assert!(!table.contains("| Q / E | down / up |"));
    }
}
