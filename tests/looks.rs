//! How the city looks: the heights (skyline, logarithmic, true size)
//! grown into each other, picked and scaled as drawn; the colours by type
//! or by access, with the finds of the access view and the inspector's
//! words; `--debug-lod`'s numbers. AFM_SHOTS=DIR keeps the pictures.

mod support;

use axross_files_matrix::app::App;
use axross_files_matrix::city::ColorMode;
use axross_files_matrix::layout::SizeMode;
#[cfg(unix)]
use axross_files_matrix::tree::Kind;
use egui_kittest::Harness;
#[cfg(unix)]
use egui_kittest::kittest::Queryable;
use std::time::{Duration, Instant};
use support::{Scratch, options};

fn plain(o: axross_files_matrix::app::StartOptions) -> Harness<'static, App> {
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(3);
    h
}

/// Frames until the look's change is done (the window's clock: a frame a
/// thirtieth of a second).
fn until_done(h: &mut Harness<'static, App>) {
    let start = Instant::now();
    loop {
        h.state_mut().pump(Duration::from_millis(5));
        h.run_steps(1);
        let app = h.state_mut();
        let pending = app
            .islands
            .iter()
            .any(|i| i.layout_pending || i.morph_next || i.dirty);
        if !pending && !app.morphing() {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "the change never ended"
        );
    }
}

fn island(h: &mut Harness<'static, App>) -> usize {
    h.state_mut()
        .islands
        .iter()
        .position(|i| i.hw.is_none() && i.city.is_some())
        .unwrap()
}

#[test]
fn the_heights_grow_into_true_size_picked_and_raised_as_drawn() {
    let s = Scratch::new("looks-size");
    let mut o = options(&s);
    o.synthetic = Some(20_000);
    let mut h = plain(o);
    let i = island(&mut h);
    let skyline_top = h.state_mut().islands[i].city.as_ref().unwrap().layout.top;
    h.state_mut().set_size_mode(SizeMode::True);
    // a frame later: between the two (no jump)
    let mut between = false;
    let start = Instant::now();
    while !between && start.elapsed() < Duration::from_secs(30) {
        h.state_mut().pump(Duration::from_millis(5));
        h.run_steps(1);
        between = h.state_mut().morphing();
    }
    assert!(between, "the heights morph");
    until_done(&mut h);
    let app = h.state_mut();
    let c = app.islands[i].city.as_ref().unwrap();
    assert_eq!(c.layout.size_mode, SizeMode::True);
    let tallest = c.layout.tallest.unwrap() as usize;
    let b = c.layout.buildings[tallest];
    let side = c.layout.side;
    assert!((b.height - side * axross_files_matrix::layout::TALLEST).abs() < 1e-2);
    assert!(
        c.layout.top > skyline_top,
        "{} {}",
        c.layout.top,
        skyline_top
    );
    // no far roof raised at the true scale (picking follows: nothing
    // raised either)
    assert_eq!(app.raise().look[0], 0.0);
    // the tallest is picked where it stands, at its top
    let (cx, cz) = b.rect.center();
    let off = c.offset;
    let top = axross_files_matrix::math::vec3(off[0] + cx, b.base + b.height * 0.98, off[1] + cz);
    let eye = top + axross_files_matrix::math::vec3(0.0, 40.0, 60.0);
    app.look_from(eye, top);
    let node = b.node;
    h.run_steps(2);
    let hit = h.state_mut().pick_ndc([0.0, 0.0]);
    assert_eq!(hit, Some((i, node)));
    // the scale in words
    let words = h.state_mut().scale_words();
    assert!(words.contains("tallest"), "{words}");
    // and back
    h.state_mut().set_size_mode(SizeMode::Skyline);
    until_done(&mut h);
    let app = h.state_mut();
    let c = app.islands[i].city.as_ref().unwrap();
    assert!((c.layout.top - skyline_top).abs() < 1e-3);
    assert!(app.raise().look[0] > 0.0 || c.layout.top < 1.0);
}

#[test]
fn true_size_is_one_scale_over_the_city_unless_each_island_has_its_own() {
    // two folders, one of small files, one of big ones: by default a
    // height is the same number of bytes on both (the city compared);
    // Shift+B gives each island its own scale - and the legend says which
    let s = Scratch::new("looks-scale");
    for (dir, size, n) in [("small", 2_000usize, 40), ("big", 400_000, 40)] {
        let d = s.0.join(dir);
        std::fs::create_dir_all(&d).unwrap();
        for k in 0..n {
            std::fs::write(d.join(format!("f{k}.bin")), vec![7u8; size + k * 10]).unwrap();
        }
    }
    let mut o = options(&s);
    o.paths = vec![s.0.join("small"), s.0.join("big")];
    o.hardware = false;
    let mut h = plain(o);
    h.state_mut().set_size_mode(SizeMode::True);
    until_done(&mut h);
    let scales = |h: &mut Harness<'static, App>| -> Vec<f64> {
        h.state_mut()
            .islands
            .iter()
            .filter_map(|i| i.city.as_ref())
            .filter_map(|c| c.layout.scale.map(|s| s.max_bytes / s.height as f64))
            .collect()
    };
    let one = scales(&mut h);
    assert_eq!(one.len(), 2, "{one:?}");
    assert!(
        (one[0] - one[1]).abs() < one[0] * 1e-6,
        "one scale: {one:?}"
    );
    assert!(h.state_mut().city_scale().is_some());
    assert!(
        h.state_mut()
            .scale_words()
            .starts_with("one scale for the city")
    );
    // each its own (a change of look takes its turn, two a second at most:
    // in free flight new heights are there at once, so the turn is not
    // over yet)
    // (half a second of the window's clock: a thirtieth a frame here)
    h.run_steps(16);
    h.state_mut().set_size_per_island(true);
    until_done(&mut h);
    let own = scales(&mut h);
    assert_eq!(own.len(), 2);
    assert!(
        (own[0] - own[1]).abs() > own[0].min(own[1]) * 0.5,
        "own scales: {own:?}"
    );
    assert!(h.state_mut().city_scale().is_none());
    assert!(
        h.state_mut()
            .scale_words()
            .starts_with("this island's own scale")
    );
    h.state_mut().set_size_per_island(false);
}

/// Folders of several owners (yours, a daemon's, another person's,
/// nobody's) and modes - owners given where the test may (as root).
fn owners_tree(s: &Scratch) -> std::path::PathBuf {
    let root = s.0.join("owners");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for (dir, uid, files) in [
            ("mine", None, 60usize),
            ("www-data", Some(33u32), 40),
            ("colleague", Some(1001), 50),
            ("nobody", Some(65534), 20),
        ] {
            let d = root.join(dir);
            std::fs::create_dir_all(&d).unwrap();
            for k in 0..files {
                let f = d.join(format!("f{k}.dat"));
                std::fs::write(&f, vec![0u8; 500 + k * 300]).unwrap();
                let mode = match k % 9 {
                    0 => 0o4755,
                    1 => 0o666,
                    2 => 0o600,
                    3 => 0o444,
                    _ => 0o644,
                };
                std::fs::set_permissions(&f, std::fs::Permissions::from_mode(mode)).unwrap();
                if let Some(u) = uid {
                    let _ = std::os::unix::fs::chown(&f, Some(u), Some(u));
                }
            }
            if let Some(u) = uid {
                let _ = std::os::unix::fs::chown(&d, Some(u), Some(u));
            }
        }
    }
    root
}

#[cfg(unix)]
fn access_tree(s: &Scratch) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let root = s.0.join("acc");
    for (name, mode) in [
        ("mine.txt", 0o644),
        ("private.key", 0o000),
        ("tool", 0o4755),
        ("everyone.log", 0o666),
    ] {
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(name), vec![b'x'; 4000]).unwrap();
        std::fs::set_permissions(root.join(name), std::fs::Permissions::from_mode(mode)).unwrap();
    }
    std::fs::create_dir_all(root.join("shared")).unwrap();
    std::fs::set_permissions(root.join("shared"), std::fs::Permissions::from_mode(0o1777)).unwrap();
    for k in 0..40 {
        std::fs::write(
            root.join(format!("shared/f{k}.dat")),
            vec![0u8; 100 + k * 50],
        )
        .unwrap();
    }
    root
}

#[cfg(unix)]
#[test]
fn the_access_view_colours_finds_and_says_what_you_may() {
    let s = Scratch::new("looks-access");
    let root = access_tree(&s);
    let mut o = options(&s);
    o.paths = vec![root.clone()];
    let mut h = plain(o);
    let i = island(&mut h);
    let before: Vec<u32> = h.state_mut().islands[i]
        .city
        .as_ref()
        .unwrap()
        .inst
        .buildings
        .iter()
        .map(|b| b.color)
        .collect();
    h.state_mut().set_color_mode(ColorMode::Access);
    until_done(&mut h);
    let after: Vec<u32> = h.state_mut().islands[i]
        .city
        .as_ref()
        .unwrap()
        .inst
        .buildings
        .iter()
        .map(|b| b.color)
        .collect();
    assert_eq!(before.len(), after.len());
    assert_ne!(before, after, "the colours changed");
    // the set-user-id program in amber
    let app = h.state_mut();
    let c = app.islands[i].city.as_ref().unwrap();
    let tool = app.islands[i]
        .tree
        .nodes
        .iter()
        .position(|n| &*n.name == std::ffi::OsStr::new("tool"))
        .unwrap();
    let axross_files_matrix::layout::Placed::Building(b) = c.layout.placed[tool] else {
        panic!()
    };
    assert_eq!(
        c.inst.buildings[b as usize].color,
        axross_files_matrix::city::pack_color(axross_files_matrix::theme::ACCESS_SETID)
    );
    // the finds
    for (q, want) in [
        ("is:setuid", vec!["tool"]),
        ("is:world-writable", vec!["everyone.log", "shared"]),
        ("is:sticky", vec!["shared"]),
    ] {
        h.state_mut().run_search(q);
        h.state_mut().finish_search();
        let app = h.state_mut();
        let mut got: Vec<String> = app
            .search
            .as_ref()
            .unwrap()
            .hits
            .iter()
            .map(|(k, n)| {
                app.islands[*k].tree.nodes[*n as usize]
                    .name
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        got.sort();
        assert_eq!(got, want, "{q}");
    }
    // the inspector says whose and what you may
    h.state_mut().select(i, tool as u32);
    let start = Instant::now();
    loop {
        h.state_mut().pump(Duration::from_millis(5));
        h.run_steps(1);
        if h.query_by_label_contains("set-user-id: runs with its owner's rights")
            .is_some()
        {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "no words on set-user-id"
        );
    }
    h.get_by_label_contains("you can");
    // what cannot be read: an amber edge in the type view too
    h.state_mut().set_color_mode(ColorMode::Type);
    until_done(&mut h);
    let app = h.state_mut();
    let c = app.islands[i].city.as_ref().unwrap();
    let private = app.islands[i]
        .tree
        .nodes
        .iter()
        .position(|n| &*n.name == std::ffi::OsStr::new("private.key"))
        .unwrap();
    let n = &app.islands[i].tree.nodes[private];
    assert_eq!(n.kind, Kind::File);
    let axross_files_matrix::layout::Placed::Building(b) = c.layout.placed[private] else {
        panic!()
    };
    let denied = c.inst.buildings[b as usize].info & axross_files_matrix::city::flags::DENIED != 0;
    assert_eq!(
        denied,
        n.perm.access(Kind::File) == axross_files_matrix::tree::Access::None
    );
    // (put back what the scratch folder needs to be removed)
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(
        root.join("private.key"),
        std::fs::Permissions::from_mode(0o644),
    )
    .ok();
    std::fs::set_permissions(root.join("shared"), std::fs::Permissions::from_mode(0o755)).ok();
}

#[test]
fn debug_lod_counts_and_logs_what_the_level_of_detail_does() {
    let s = Scratch::new("looks-debug");
    let mut o = options(&s);
    o.synthetic = Some(20_000);
    o.debug_lod = true;
    o.fixed_lod = false;
    let mut h = plain(o);
    let start = Instant::now();
    let mut k = 0;
    while h.state_mut().lod_debug_line().is_empty() {
        // (the camera moving: districts change form)
        let app = h.state_mut();
        app.camera.yaw += 0.02;
        app.camera.pos.y += 3.0;
        h.run_steps(1);
        k += 1;
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "no line after {k} frames"
        );
    }
    let line = h.state_mut().lod_debug_line().to_string();
    for word in ["changes/s", "near", "msaa", "adapter", "eye_y", "boxes"] {
        assert!(line.contains(word), "{line}");
    }
}

/// The pictures of the looks (AFM_SHOTS=DIR keeps them): skyline against
/// true size and logarithmic, the access view of the system's programs
/// and settings, the system's own trees beside the machine.
#[test]
fn pictures_of_the_looks() {
    if std::env::var_os("AFM_SHOTS").is_none() || !support::gpu_available() {
        eprintln!("SKIPPED: AFM_SHOTS=DIR (and a GPU) takes the pictures");
        return;
    }
    let s = Scratch::new("looks-pictures");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    // heights
    let mut o = options(&s);
    o.synthetic = Some(20_000);
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    h.state_mut().home();
    h.run_steps(60);
    support::shot(&mut h, "looks-skyline");
    for (mode, name) in [
        (SizeMode::True, "looks-true-size"),
        (SizeMode::Log, "looks-log"),
    ] {
        h.state_mut().set_size_mode(mode);
        until_done(&mut h);
        h.state_mut().overview(false);
        h.run_steps(4);
        support::shot(&mut h, name);
    }
    h.state_mut().set_size_mode(SizeMode::Skyline);
    until_done(&mut h);
    h.state_mut().overview(false);
    h.run_steps(4);
    support::shot(&mut h, "looks-skyline-overview");
    drop(h);
    // access: a tree of several owners and modes (owners given where the
    // test may - as root), and the system's programs
    let mut o = options(&s);
    let mixed = owners_tree(&s);
    o.paths = std::iter::once(mixed)
        .chain(
            ["/usr/sbin"]
                .iter()
                .map(std::path::PathBuf::from)
                .filter(|p| p.is_dir()),
        )
        .collect();
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    h.state_mut().set_color_mode(ColorMode::Access);
    until_done(&mut h);
    h.state_mut().overview(false);
    h.run_steps(4);
    support::shot(&mut h, "looks-access");
    h.state_mut().run_search("is:setid");
    h.state_mut().finish_search();
    h.run_steps(6);
    support::shot(&mut h, "looks-access-setid");
    drop(h);
    // the system's own trees beside the machine (in their own colours)
    let mut o = options(&s);
    o.system_root = Some("/".into());
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    h.state_mut().set_color_mode(ColorMode::Type);
    until_done(&mut h);
    h.state_mut().overview(false);
    h.run_steps(30);
    support::shot(&mut h, "looks-system-islands");
    let i = h
        .state_mut()
        .islands
        .iter()
        .position(|x| x.title.starts_with("/proc"));
    if let Some(i) = i {
        h.state_mut().frame_island(i);
        h.run_steps(90);
        support::shot(&mut h, "looks-proc");
        // and by access: whose processes, which devices anyone may use
        h.state_mut().set_color_mode(ColorMode::Access);
        until_done(&mut h);
        h.run_steps(4);
        support::shot(&mut h, "looks-proc-access");
    }
    drop(h);
    // the demo's home folder by access, from the street: what is yours to
    // read and change lit, the exceptions dimmer
    let s = Scratch::new("looks-pictures-demo");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let mut o = options(&s);
    o.demo = true;
    o.demo_scale = 0.3;
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    h.state_mut().tour = None;
    h.state_mut().home();
    h.run_steps(90);
    h.state_mut().set_color_mode(ColorMode::Access);
    until_done(&mut h);
    h.run_steps(4);
    support::shot(&mut h, "looks-demo-home-access");
}
