//! Quit on the desktop: the bar's *Quit* (the narrow window: *Menu →
//! Quit*) and Ctrl+Q (⌘Q on macOS), also from the search box - the window
//! closes as by its close button. While a download asked for in the
//! Updates window runs, the question comes first and nothing closes until
//! "Quit now" - also for the window's close button, and while the new
//! version's start is watched after *Restart now*; an ask whose update ends
//! while it is open goes on to quit. Q alone still turns the camera; with
//! Ctrl held it turns nothing; typed in the search box it is a letter;
//! Ctrl+Shift+Q and Ctrl+Alt+Q ("@" on a German keyboard under Windows)
//! are not Quit.

mod support;

use axross_files_matrix::app::App;
use axross_files_matrix::camera::Mode;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::time::Duration;
use support::{Scratch, options};

fn window(s: &Scratch, width: f32) -> Harness<'static, App> {
    let mut opts = options(s);
    opts.synthetic = Some(500);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(width, 700.0))
        .with_max_steps(32)
        .build_eframe(move |cc| App::new(cc, opts));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(3);
    h
}

/// Whether the last frame asked the window to close.
fn closed(h: &Harness<'static, App>) -> bool {
    h.output().viewport_output.values().any(|v| {
        v.commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::Close))
    })
}

/// Whether the window was asked to close within `steps` frames.
fn closes_within(h: &mut Harness<'static, App>, steps: usize) -> bool {
    (0..steps).any(|_| {
        h.step();
        closed(h)
    })
}

/// One event, one frame (the harness runs a frame per event queued and
/// keeps the last one's output only): whether that frame closed.
fn send(h: &mut Harness<'static, App>, event: egui::Event) -> bool {
    h.event(event);
    h.step();
    closed(h)
}

fn q(pressed: bool, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key: Key::Q,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

/// Ctrl+Q (⌘Q on macOS) as the desktop sends it; whether it closed.
fn ctrl_q(h: &mut Harness<'static, App>) -> bool {
    q_with(h, Modifiers::COMMAND)
}

/// Q pressed and let go with `m` held; whether it closed.
fn q_with(h: &mut Harness<'static, App>, m: Modifiers) -> bool {
    let down = send(h, egui::Event::ModifiersChanged(m));
    let pressed = send(h, q(true, m));
    let released = send(h, q(false, m));
    let up = send(h, egui::Event::ModifiersChanged(Modifiers::NONE));
    down | pressed | released | up | closes_within(h, 2)
}

/// Whether the last frame held the window's close (the question instead).
fn close_held(h: &Harness<'static, App>) -> bool {
    h.output().viewport_output.values().any(|v| {
        v.commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::CancelClose))
    })
}

/// The window's close button (or the desktop) asks the window to close:
/// the frame that sees it.
fn close_button(h: &mut Harness<'static, App>) {
    h.input_mut()
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    h.step();
}

/// A click on the middle of `rect`, a frame per event; whether it closed.
fn click(h: &mut Harness<'static, App>, rect: egui::Rect) -> bool {
    let pos = rect.center();
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    send(h, egui::Event::PointerMoved(pos))
        | send(h, button(true))
        | send(h, button(false))
        | closes_within(h, 2)
}

/// The button whose name starts with Quit; `keys`: its keys follow ("Quit
/// Ctrl+Q", Menu's - the bar's has them in its tooltip).
fn quit_button(h: &Harness<'static, App>, keys: bool) -> egui::Rect {
    let node = h
        .query_all_by_role(egui::accesskit::Role::Button)
        .find(|n| {
            let label = n.accesskit_node().label().unwrap_or_default();
            label.starts_with("Quit") && label != "Quit now"
        })
        .expect("no Quit");
    let label = node.accesskit_node().label().unwrap_or_default();
    assert!(
        !keys || label.contains("Ctrl+Q") || label.contains("⌘Q") || label.contains("Cmd+Q"),
        "Quit shows no keys: {label}"
    );
    node.rect()
}

#[test]
fn the_bars_quit_closes_the_window() {
    let s = Scratch::new("quit-bar");
    let mut h = window(&s, 1280.0);
    assert!(!closes_within(&mut h, 2), "closed by itself");
    let at = quit_button(&h, false);
    assert!(click(&mut h, at), "Quit closed nothing");
    assert!(!h.state_mut().quit_ask);
}

#[test]
fn the_narrow_windows_menu_has_quit() {
    let s = Scratch::new("quit-menu");
    let mut h = window(&s, 900.0);
    h.get_by_label("Menu").click();
    h.run_steps(3);
    let at = quit_button(&h, true);
    assert!(click(&mut h, at), "Menu → Quit closed nothing");
}

#[test]
fn ctrl_q_quits_and_q_alone_turns() {
    let s = Scratch::new("quit-keys");
    let mut h = window(&s, 1100.0);
    h.state_mut().camera.set_mode(Mode::Fly);
    h.run_steps(3);
    // Q held alone: the camera turns, nothing closes
    let yaw = h.state_mut().camera.yaw;
    let mut shut = send(&mut h, q(true, Modifiers::NONE));
    for _ in 0..20 {
        h.step();
        shut |= closed(&h);
    }
    shut |= send(&mut h, q(false, Modifiers::NONE));
    assert!(!shut, "Q alone closed the window");
    let turned = (h.state_mut().camera.yaw - yaw).abs();
    assert!(turned > 0.01, "Q alone did not turn ({turned})");
    for _ in 0..30 {
        h.step();
    }
    // Ctrl+Q: the window closes, and the camera turns no further
    let yaw = h.state_mut().camera.yaw;
    assert!(ctrl_q(&mut h), "Ctrl+Q closed nothing");
    let turned = (h.state_mut().camera.yaw - yaw).abs();
    assert!(turned < 0.001, "Ctrl+Q turned the camera ({turned})");
}

#[test]
fn q_typed_in_the_search_box_is_a_letter_and_ctrl_q_still_quits() {
    let s = Scratch::new("quit-search");
    let mut h = window(&s, 1100.0);
    h.state_mut().camera.set_mode(Mode::Fly);
    h.key_press(Key::Slash);
    h.run_steps(3);
    let yaw = h.state_mut().camera.yaw;
    let mut shut = send(&mut h, q(true, Modifiers::NONE));
    shut |= send(&mut h, egui::Event::Text("q".into()));
    for _ in 0..10 {
        h.step();
        shut |= closed(&h);
    }
    shut |= send(&mut h, q(false, Modifiers::NONE));
    assert!(!shut, "Q typed in the search box closed the window");
    assert_eq!(h.state_mut().search_text, "q");
    let turned = (h.state_mut().camera.yaw - yaw).abs();
    assert!(
        turned < 0.001,
        "Q typed in the search box turned ({turned})"
    );
    // (no field takes Ctrl+Q: it quits from there too)
    assert!(ctrl_q(&mut h), "Ctrl+Q in the search box closed nothing");
    assert_eq!(h.state_mut().search_text, "q");
}

#[test]
fn quitting_during_an_update_download_asks_first() {
    let s = Scratch::new("quit-update");
    let mut h = window(&s, 1280.0);
    h.state_mut().pretend_update_download();
    // Ctrl+Q: the question, nothing closed
    assert!(!ctrl_q(&mut h), "closed during the download");
    assert!(h.state_mut().quit_ask, "no question");
    h.get_by_label("An update is under way");
    // Keep waiting: the question gone, the window stays
    let at = h.get_by_label("Keep waiting").rect();
    assert!(!click(&mut h, at));
    assert!(!h.state_mut().quit_ask);
    // the bar's Quit: asked again; Quit now closes
    let at = quit_button(&h, false);
    assert!(!click(&mut h, at), "Quit closed during the download");
    assert!(h.state_mut().quit_ask);
    let at = h.get_by_label("Quit now").rect();
    assert!(click(&mut h, at), "Quit now closed nothing");
}

#[test]
fn ctrl_shift_q_and_ctrl_alt_q_are_not_quit() {
    let s = Scratch::new("quit-exact");
    let mut h = window(&s, 1280.0);
    for (what, m) in [
        ("Ctrl+Shift+Q", Modifiers::COMMAND | Modifiers::SHIFT),
        ("Ctrl+Alt+Q", Modifiers::COMMAND | Modifiers::ALT),
    ] {
        assert!(!q_with(&mut h, m), "{what} closed the window");
        assert!(!h.state_mut().quit_asked(), "{what} asked");
    }
    assert!(ctrl_q(&mut h), "Ctrl+Q itself closed nothing");
}

#[test]
fn the_close_button_is_held_while_an_update_is_written_or_its_start_watched() {
    for watched in [false, true] {
        let s = Scratch::new(&format!("quit-close-{watched}"));
        let mut h = window(&s, 1280.0);
        // (nothing under way: the close goes as it is)
        close_button(&mut h);
        assert!(!close_held(&h), "a close held with nothing under way");
        h.run_steps(2);
        if watched {
            h.state_mut().pretend_restart_watch();
        } else {
            h.state_mut().pretend_update_download();
        }
        close_button(&mut h);
        assert!(close_held(&h), "watched {watched}: the close was not held");
        assert!(h.state_mut().quit_asked(), "watched {watched}: no question");
        h.run_steps(2);
        let at = h.get_by_label("Quit now").rect();
        assert!(
            click(&mut h, at),
            "watched {watched}: Quit now closed nothing"
        );
        close_button(&mut h);
        assert!(!close_held(&h), "watched {watched}: held after Quit now");
    }
}

#[test]
fn ctrl_q_while_the_new_version_s_start_is_watched_asks_first() {
    let s = Scratch::new("quit-restart");
    let mut h = window(&s, 1280.0);
    h.state_mut().pretend_restart_watch();
    assert!(!ctrl_q(&mut h), "closed while the start is watched");
    assert!(h.state_mut().quit_asked());
    h.get_by_label_contains("The new version is starting");
}

#[test]
fn a_quit_asked_goes_on_when_the_update_ends_meanwhile() {
    let s = Scratch::new("quit-goes-on");
    let mut h = window(&s, 1280.0);
    h.state_mut().pretend_update_download();
    assert!(!ctrl_q(&mut h));
    assert!(h.state_mut().quit_asked());
    h.state_mut().pretend_update_over();
    assert!(closes_within(&mut h, 4), "the quit asked for was dropped");
    assert!(!h.state_mut().quit_asked());
}
