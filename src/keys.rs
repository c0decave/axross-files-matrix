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
pub const HINT: &str =
    "WASD fly · Q/E turn · Space/C up/down · F orbit · / search · T teleport · Home back · H help";

/// The Help window's rows: the keys, what they do (docs/KEYS.md's table of
/// controls says the same).
pub const HELP: &[(&str, &str)] = &[
    ("W A S D", "fly forward, left, back, right (arrows too)"),
    ("Q / E", "turn left / right (orbit: round the point)"),
    (
        "Space / C",
        "up / down (Page Up / Page Down, Ctrl alone down too)",
    ),
    (
        "Shift",
        "five times as fast, turns faster (flight is faster the higher it flies)",
    ),
    ("wheel", "flight speed factor; in orbit: zoom"),
    ("right drag", "look around (fly) / turn (orbit)"),
    ("M", "capture the mouse to look (Esc lets go)"),
    ("F", "free flight / orbit and map"),
    ("drag", "orbit: turn; Shift+drag or middle: pan"),
    (
        "click",
        "choose (orbit: and fly there); double-click: fly there",
    ),
    (
        "/ or Ctrl+F",
        "search (text, a glob like *.iso, or by access: is:setuid, is:unreadable, is:world-writable, owner:root ...)",
    ),
    ("N / Enter", "fly to the next hit (Shift: teleport)"),
    (
        "T",
        "teleport: other systems, islands, districts, spots, hits (Down/Up, Enter)",
    ),
    ("1 - 9", "jump to a saved spot"),
    ("Ctrl+1 - 9", "save this spot"),
    ("Home", "back to the first view (the biggest city, low)"),
    ("Z", "frame the chosen island whole (kept while it grows)"),
    (
        "Overview",
        "the map: the whole world from above (the bar's button)",
    ),
    (
        "O / Shift+O",
        "open in axross / with the default program (asks first for programs)",
    ),
    ("L", "the colour legend"),
    (
        "B",
        "heights: skyline / logarithmic / true size (Shift+B: each island its own scale)",
    ),
    (
        "P",
        "colours: by type / by access (whose, what you may, set-id)",
    ),
    (
        "V",
        "view the chosen file here: pictures, text, PDF pages, sounds, archives, SQLite (Esc closes; arrows scroll, Left/Right turn pages)",
    ),
    (
        "Esc",
        "let the mouse go, close the menu and windows, give a connect up, then clear the choice",
    ),
    // (Quit's keys in this row's words, not a row of their own: a row
    // more made the Help window's list longer - its scroll bar another
    // picture - and the flash tests' random input read otherwise)
    ("H / F1", "this help (Ctrl+Q quits; ⌘Q on macOS)"),
    (
        "F9",
        "anonymous mode: every name made up or hidden (screenshots, showing the program)",
    ),
];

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
        for (keys, _) in HELP {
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
