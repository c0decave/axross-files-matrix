//! The window driven by keys and clicks (no GPU needed: the 3D view is left
//! black without one): the camera's modes, search, the teleport menu and
//! the saved spots, the read-only badge, a settings file that is no JSON.

mod support;

use axross_files_matrix::app::App;
use axross_files_matrix::camera::Mode;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::time::Duration;
use support::{Scratch, options};

fn window(s: &Scratch, files: usize) -> Harness<'static, App> {
    let mut opts = options(s);
    opts.synthetic = Some(files);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1100.0, 700.0))
        .with_max_steps(32)
        .build_eframe(move |cc| App::new(cc, opts));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(3);
    h
}

/// A key that opens or closes a window: pressed, and the frames until its
/// turn (a window opens or closes at most every half second, on the
/// window's one clock - a key pressed sooner waits).
fn window_key(h: &mut Harness<'static, App>, key: Key) {
    h.key_press(key);
    for _ in 0..20 {
        h.step();
    }
}

#[test]
fn keys_switch_the_camera_and_open_the_menus() {
    let s = Scratch::new("keys");
    let mut h = window(&s, 2000);
    assert_eq!(h.state_mut().camera.mode, Mode::Orbit);
    h.key_press(Key::F);
    h.run_steps(2);
    assert_eq!(h.state_mut().camera.mode, Mode::Fly);
    window_key(&mut h, Key::T);
    assert!(h.state_mut().teleport_open);
    h.get_by_label("Islands");
    // T puts the keyboard in the menu's filter: typed letters filter
    h.event(egui::Event::Text("sql".into()));
    h.run_steps(2);
    assert_eq!(h.state_mut().teleport_filter, "sql");
    assert!(!h.state_mut().help_open, "letters typed are no shortcuts");
    // Esc lets the filter go, Esc again closes the menu
    h.key_press(Key::Escape);
    h.run_steps(1);
    window_key(&mut h, Key::Escape);
    assert!(!h.state_mut().teleport_open);
    // Esc closes Settings, Sources and Help too
    h.state_mut().settings_open = true;
    h.run_steps(1);
    // (closed in its turn, on the window's one clock)
    window_key(&mut h, Key::Escape);
    assert!(!h.state_mut().settings_open);
    window_key(&mut h, Key::H);
    h.get_by_label_contains("capture the mouse");
    // the badge and the write mode, visibly off
    h.get_by_label_contains("READ-ONLY");
    let write = h.get_by_label("write mode");
    assert!(write.accesskit_node().is_disabled());
}

#[test]
fn the_teleport_menu_goes_whole_by_keyboard() {
    let s = Scratch::new("tp-keys");
    let mut h = window(&s, 2000);
    window_key(&mut h, Key::T);
    let rows = |h: &mut Harness<'static, App>| h.state_mut().teleport_rows_go();
    let all = rows(&mut h);
    assert!(all.len() >= 3, "{all:?}");
    // the arrow keys are the menu's while it is open: the camera stays
    let before = h.state_mut().camera.pos;
    h.key_down(Key::ArrowUp);
    h.run_steps(10);
    h.key_up(Key::ArrowUp);
    h.run_steps(1);
    assert!(
        (h.state_mut().camera.pos - before).length() < 0.01,
        "the arrows flew"
    );
    // Down from the filter: the first row, Down again: the second;
    // Enter takes it
    h.key_press(Key::ArrowDown);
    h.run_steps(1);
    assert_eq!(h.state_mut().tp_cursor, Some(0));
    h.key_press(Key::ArrowDown);
    h.run_steps(1);
    assert_eq!(h.state_mut().tp_cursor, Some(1));
    // (Up and Down past the ends stay on the rows; Up from the first is
    // back in the filter)
    h.key_press(Key::ArrowUp);
    h.run_steps(1);
    h.key_press(Key::ArrowUp);
    h.run_steps(1);
    assert_eq!(h.state_mut().tp_cursor, None);
    // Tab from the filter goes to the rows, not to the bar above
    h.key_press(Key::Tab);
    h.run_steps(1);
    assert_eq!(h.state_mut().tp_cursor, Some(0));
    assert!(!h.state_mut().help_open);
    h.key_press(Key::Tab);
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.run_steps(2);
    assert!(
        h.state_mut().last_teleport_target().as_ref() == Some(&all[1]),
        "Enter took the second row: {:?} of {all:?}",
        h.state_mut().last_teleport_target()
    );
    // a filter and Enter: its first row (the first T may go to the field
    // that still has the keyboard: then once more)
    window_key(&mut h, Key::T);
    if !h.state_mut().teleport_open {
        window_key(&mut h, Key::T);
    }
    h.event(egui::Event::Text("synthetic".into()));
    h.run_steps(2);
    let first = rows(&mut h)[0].clone();
    h.key_press(Key::Enter);
    h.run_steps(2);
    assert_eq!(h.state_mut().last_teleport_target(), Some(first));
    // closed and opened again, the old filter is selected: typing replaces it
    h.state_mut().teleport_open = false;
    h.run_steps(1);
    window_key(&mut h, Key::T);
    assert!(h.state_mut().teleport_open);
    h.event(egui::Event::Text("zz".into()));
    h.run_steps(2);
    assert_eq!(h.state_mut().teleport_filter, "zz");
}

#[test]
fn saved_spots_jump_back() {
    let s = Scratch::new("spots");
    let mut h = window(&s, 2000);
    h.state_mut().overview(false);
    h.run_steps(2);
    let here = h.state_mut().camera.pos;
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num3);
    h.run_steps(2);
    assert!(h.state_mut().settings.bookmarks[2].is_some());
    // elsewhere, then 3: back (a teleport)
    h.state_mut().look_from(
        here + axross_files_matrix::math::vec3(500.0, 50.0, 0.0),
        here,
    );
    h.run_steps(2);
    h.key_press(Key::Num3);
    h.run_steps(30);
    let back = h.state_mut().camera.pos;
    assert!((back - here).length() < 1.0, "{back:?} vs {here:?}");
    // saved in the settings file
    let text = std::fs::read_to_string(s.0.join("config/settings.json")).unwrap();
    assert!(text.contains("bookmarks"));
}

#[test]
fn typing_a_search_finds_and_next_flies() {
    let s = Scratch::new("search-keys");
    let mut h = window(&s, 5000);
    h.key_press(Key::Slash);
    h.run_steps(2);
    let field = h.get_by_role(egui::accesskit::Role::TextInput);
    field.type_text("*.flac");
    h.run_steps(4);
    h.state_mut().finish_search();
    h.run_steps(2);
    let hits = h.state_mut().search.as_ref().unwrap().hits.len();
    assert!(hits > 20, "{hits}");
    h.get_by_label_contains(&format!("{hits} hits"));
    // N (out of the field): fly to the first hit, chosen
    h.state_mut().next_hit(false);
    h.run_steps(5);
    assert!(h.state_mut().selected.is_some());
    assert!(h.state_mut().camera.flying());
}

#[test]
fn a_settings_file_that_is_no_json_is_set_aside() {
    let s = Scratch::new("corrupt");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), b"{{{ not json \x00").unwrap();
    let mut h = window(&s, 500);
    h.get_by_label_contains("set aside");
    assert!(s.0.join("config/settings.json.corrupt").exists());
    assert!(h.state_mut().settings.read_only);
}

#[test]
fn the_read_only_question_before_the_flight() {
    let s = Scratch::new("ask");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(
        s.0.join("config/settings.json"),
        br#"{"ask_mode_before_flight": true}"#,
    )
    .unwrap();
    let mut h = window(&s, 500);
    assert!(h.state_mut().ask_mode_open);
    h.get_by_label("How do you want to fly?");
    assert!(
        h.get_by_label("Read and write")
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_label("Read-only").click();
    h.run_steps(3);
    assert!(!h.state_mut().ask_mode_open);
}

#[test]
fn home_z_and_the_frame_button_see_an_island_whole() {
    let s = support::Scratch::new("frame-island");
    let mut o = support::options(&s);
    o.synthetic = Some(3000);
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1200.0, 800.0))
        .with_max_steps(32)
        .build_eframe(move |cc| axross_files_matrix::app::App::new(cc, o));
    assert!(h.state_mut().settle(std::time::Duration::from_secs(60)));
    h.run_steps(3);
    let corners_in_view = |app: &axross_files_matrix::app::App, i: usize| {
        let b = app.islands[i].city.as_ref().unwrap().aabb();
        [b.min.x + 2.0, b.max.x - 2.0].iter().all(|&x| {
            [b.min.z + 2.0, b.max.z - 2.0]
                .iter()
                .all(|&z| app.in_view(axross_files_matrix::math::vec3(x, 0.0, z)))
        })
    };
    let city = h
        .state_mut()
        .islands
        .iter()
        .position(|i| i.hw.is_none())
        .unwrap();
    let machine = h
        .state_mut()
        .islands
        .iter()
        .position(|i| i.hw.is_some())
        .unwrap();
    // the first view: the city whole, 15 degrees down
    assert!(corners_in_view(h.state_mut(), city));
    let pitch = -h.state_mut().camera.pitch.to_degrees();
    assert!((14.0..=16.0).contains(&pitch), "{pitch}");
    // away, then Z on the machine's island (chosen): it whole
    h.state_mut().look_from(
        axross_files_matrix::math::vec3(5000.0, 300.0, 5000.0),
        axross_files_matrix::math::vec3(5100.0, 0.0, 5100.0),
    );
    h.state_mut().select(machine, 0);
    h.key_press(egui::Key::Z);
    for _ in 0..150 {
        h.step();
    }
    assert!(
        corners_in_view(h.state_mut(), machine),
        "Z framed the machine"
    );
    // the inspect panel's button: the city's island
    h.state_mut().select(city, 0);
    h.run_steps(2);
    h.get_by_label("Frame island").click();
    for _ in 0..150 {
        h.step();
    }
    assert!(
        corners_in_view(h.state_mut(), city),
        "the button framed the city"
    );
    // Home: back to the first view (the biggest city), not the map
    h.state_mut().look_from(
        axross_files_matrix::math::vec3(5000.0, 3000.0, 5000.0),
        axross_files_matrix::math::vec3(0.0, 0.0, 0.0),
    );
    h.key_press(egui::Key::Home);
    for _ in 0..150 {
        h.step();
    }
    assert!(corners_in_view(h.state_mut(), city), "Home");
    let pitch = -h.state_mut().camera.pitch.to_degrees();
    assert!((14.0..=16.0).contains(&pitch), "Home is low: {pitch}");
}

/// Far towers drawn higher than they are: the pointer on the raised part
/// picks the tower (or something drawn in front of it) - never nothing.
fn raised_towers_are_picked(files: usize) {
    use axross_files_matrix::math::vec3;
    let s = Scratch::new(&format!("pick-raised-{files}"));
    let mut o = options(&s);
    o.synthetic = Some(files);
    o.hardware = false;
    o.fixed_lod = false;
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(32)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(300)));
    let (c, side) = {
        let city = h.state_mut().islands[0].city.as_ref().unwrap();
        (city.center(), city.side())
    };
    h.state_mut()
        .look_from(c + vec3(side * 1.15, side * 0.3, side * 0.35), c);
    h.run_steps(3);
    let app = h.state_mut();
    let raise = app.raise();
    let city = app.islands[0].city.as_ref().unwrap();
    let off = vec3(city.offset[0], 0.0, city.offset[1]);
    // the far buildings drawn: towers over far blocks and opened far ones
    let mut far: Vec<u32> = city.towers_drawn.clone();
    far.sort_by(|a, b| {
        let ha = city.boxes[*a as usize].max.y - city.boxes[*a as usize].min.y;
        let hb = city.boxes[*b as usize].max.y - city.boxes[*b as usize].min.y;
        hb.total_cmp(&ha)
    });
    let px = |ndc: [f32; 2]| ndc[1] * 0.5 * 739.0;
    let (mut tried, mut tower, mut nothing) = (0, 0, 0);
    for &b in far.iter().take(400) {
        let mut real = city.boxes[b as usize];
        real.min += off;
        real.max += off;
        let drawn = raise.aabb(0, false, real);
        let top_mid = |y: f32| {
            vec3(
                (drawn.min.x + drawn.max.x) * 0.5,
                y,
                (drawn.min.z + drawn.max.z) * 0.5,
            )
        };
        let (Some(drawn_top), Some(real_top)) = (
            app.to_ndc(top_mid(drawn.max.y)),
            app.to_ndc(top_mid(real.max.y)),
        ) else {
            continue;
        };
        // (only where the drawn top stands 6 pixels or more over the real one)
        if px(drawn_top) - px(real_top) < 6.0
            || drawn_top[0].abs() > 0.95
            || drawn_top[1].abs() > 0.95
        {
            continue;
        }
        // a point on the raised part, a little under the drawn top
        let y = drawn.max.y - (drawn.max.y - real.max.y) * 0.25;
        let Some(at) = app.to_ndc(top_mid(y)) else {
            continue;
        };
        tried += 1;
        match app.pick_ndc(at) {
            Some((_, n)) if n == city.layout.buildings[b as usize].node => tower += 1,
            Some(_) => {}
            None => nothing += 1,
        }
        if tried >= 150 {
            break;
        }
    }
    eprintln!("{files}: {tried} raised towers tried: {tower} picked themselves, {nothing} nothing");
    assert!(tried >= 20, "{tried}");
    assert_eq!(
        nothing, 0,
        "the pointer on a drawn tower always picks something"
    );
    assert!(
        tower * 2 >= tried,
        "most pick the tower itself: {tower} of {tried}"
    );
}

#[test]
fn raised_far_towers_are_picked_200k() {
    raised_towers_are_picked(200_000);
}

#[test]
fn raised_far_towers_are_picked_2m() {
    if std::env::var_os("AFM_BIG").is_none() {
        eprintln!("SKIPPED: AFM_BIG=1 picks the towers of two million files");
        return;
    }
    raised_towers_are_picked(2_000_000);
}

/// The far city's silhouette as rendered (the topmost lit pixel of every
/// fourth column, from the picture itself), the pointer put `below` rows
/// under it: how many of those name something.
fn silhouette_named(h: &mut Harness<'static, App>, below: u32) -> (usize, usize) {
    let img = h.render().expect("rendered");
    let app = h.state_mut();
    let r = app.view_rect();
    let lum = |x: u32, y: u32| {
        let p = img.get_pixel(x, y);
        (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0
    };
    let (top, bottom) = (
        r.top() as u32 + 4,
        (r.bottom() as u32).min(img.height()) - 4,
    );
    let (mut tried, mut named) = (0, 0);
    let mut marked = img.clone();
    let mut x = r.left() as u32 + 8;
    while x + 8 < r.right() as u32 {
        let sky = lum(x, top);
        // (the top of something standing: lit four pixels down - not an
        // island's rim, a line of a pixel or two)
        let lit = |y: u32| lum(x, y) > sky + 0.12;
        if let Some(y) = (top..bottom - 4).find(|&y| (0..4).all(|k| lit(y + k))) {
            let y = y + below;
            if y < bottom {
                let ndc = [
                    (x as f32 + 0.5 - r.left()) / r.width() * 2.0 - 1.0,
                    1.0 - (y as f32 + 0.5 - r.top()) / r.height() * 2.0,
                ];
                tried += 1;
                let hit = app.pick_ndc(ndc).is_some();
                if hit {
                    named += 1;
                }
                marked.put_pixel(
                    x,
                    y,
                    image::Rgba(if hit {
                        [0, 255, 0, 255]
                    } else {
                        [255, 0, 255, 255]
                    }),
                );
            }
        }
        x += 4;
    }
    if let Some(dir) = std::env::var_os("AFM_SHOTS") {
        let _ = std::fs::create_dir_all(&dir);
        let _ =
            marked.save(std::path::Path::new(&dir).join(format!("silhouette-{below}-{tried}.png")));
    }
    (tried, named)
}

#[test]
fn the_far_silhouette_is_picked_where_it_is_drawn() {
    use axross_files_matrix::math::vec3;
    if !support::gpu_available() {
        return;
    }
    let s = Scratch::new("pick-silhouette");
    let mut o = options(&s);
    o.synthetic = Some(200_000);
    o.hardware = false;
    o.fixed_lod = false;
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    {
        // (the city alone: no rain, no labels, legend or hint over it)
        let app = h.state_mut();
        app.settings.rain = false;
        app.settings.labels = false;
        app.settings.hint_seen = true;
        app.legend_open = false;
    }
    let (c, side) = {
        let city = h.state_mut().islands[0].city.as_ref().unwrap();
        (city.center(), city.side())
    };
    let mut bad = Vec::new();
    for (name, eye) in [
        ("home", None),
        ("far", Some(c + vec3(side * 1.15, side * 0.3, side * 0.35))),
    ] {
        match eye {
            None => h.state_mut().home(),
            Some(e) => h.state_mut().look_from(e, c),
        }
        for _ in 0..90 {
            h.step();
        }
        for (below, want) in [(1, 0.97), (3, 0.99)] {
            let (tried, named) = silhouette_named(&mut h, below);
            eprintln!("{name}, {below} rows under the silhouette: {named} of {tried} named");
            if tried < 50 || (named as f32) < want * tried as f32 {
                bad.push(format!("{name} +{below}: {named} of {tried}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
