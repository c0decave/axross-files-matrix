//! The system's own trees as islands (/dev, /proc, /sys): fixture trees
//! read as the rules say - links listed and never followed, a process one
//! building as high as its memory, /sys three levels deep, a pipe never
//! opened - and this sandbox's own /dev, /proc and /sys read within a
//! time budget, the window never waiting.

mod support;

use axross_files_matrix::app::App;
use axross_files_matrix::systree::{self, PreviewRule, SysKind};
use axross_files_matrix::tree::{Kind, Listing};
use egui_kittest::Harness;
use std::path::Path;
use std::time::{Duration, Instant};
use support::{Scratch, options};

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// A system root with /dev, /proc and /sys as Linux has them (the parts
/// that matter: devices, a pipe, processes with their links, a deep and
/// looped /sys).
fn fixture(s: &Scratch) -> std::path::PathBuf {
    let root = s.0.join("sysroot");
    // /dev: folders, a pipe (opened for reading it would wait for ever),
    // links, a regular file in /dev/shm
    put(&root, "dev/shm/note", "hello");
    std::fs::create_dir_all(root.join("dev/disk/by-id/deeper/deepest/too-deep")).unwrap();
    #[cfg(unix)]
    {
        let fifo = std::ffi::CString::new(root.join("dev/initctl").as_os_str().as_encoded_bytes())
            .unwrap();
        // SAFETY: a path we made
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        std::os::unix::fs::symlink("/proc/self/fd", root.join("dev/fd")).unwrap();
        std::os::unix::fs::symlink("../../sda", root.join("dev/disk/by-id/ata-disk")).unwrap();
    }
    // /proc: two processes, self, a table folder, files that lie about
    // their size
    put(&root, "proc/1/comm", "init\n");
    put(&root, "proc/1/statm", "1000 250 100 1 0 50 0\n");
    put(&root, "proc/42/comm", "bash\n");
    put(&root, "proc/42/statm", "5000 1500 300 1 0 200 0\n");
    put(&root, "proc/42/environ", "SECRET=1");
    put(&root, "proc/cpuinfo", "processor : 0\n");
    put(&root, "proc/sys/kernel/hostname", "box\n");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("42", root.join("proc/self")).unwrap();
        // (a process's root: the whole disk - never followed)
        std::os::unix::fs::symlink("/", root.join("proc/42/root")).unwrap();
        std::fs::create_dir_all(root.join("proc/42/fd")).unwrap();
        std::os::unix::fs::symlink("/", root.join("proc/42/fd/0")).unwrap();
    }
    // /sys: deeper than three levels, links in a loop
    put(&root, "sys/class/block/sda/size", "2048\n");
    put(&root, "sys/devices/a/b/c/d/e/attr", "1\n");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("../../devices", root.join("sys/class/block/loop")).unwrap();
        std::os::unix::fs::symlink("..", root.join("sys/devices/a/up")).unwrap();
    }
    root
}

fn names(r: &systree::Reading) -> Vec<String> {
    r.found
        .iter()
        .map(|f| f.name.to_string_lossy().into_owned())
        .collect()
}

#[test]
fn the_fixture_trees_are_read_by_the_rules() {
    let s = Scratch::new("systree-fixture");
    let root = fixture(&s);
    assert_eq!(SysKind::present(&root), SysKind::ALL.to_vec());
    let t = Instant::now();
    // /dev: the pipe listed (never opened: else this would wait for ever),
    // links listed, four levels and no more
    let dev = systree::read(SysKind::Dev, &root);
    let n = names(&dev);
    assert!(n.contains(&"initctl".to_string()), "{n:?}");
    let fifo = dev.found.iter().find(|f| f.name == "initctl").unwrap();
    assert_eq!(fifo.kind, Kind::Other);
    let fd = dev.found.iter().find(|f| f.name == "fd").unwrap();
    assert_eq!(fd.kind, Kind::Link);
    assert!(!n.contains(&"too-deep".to_string()), "{n:?}");
    let deepest = dev.found.iter().find(|f| f.name == "deepest").unwrap();
    assert_eq!(deepest.listing, Some(Listing::NotEntered));
    // /proc: processes as buildings as high as their memory, self a link,
    // nothing inside a process walked, tables not entered
    let proc_ = systree::read(SysKind::Proc, &root);
    let n = names(&proc_);
    assert!(n.contains(&"init (1)".to_string()), "{n:?}");
    let bash = proc_.found.iter().find(|f| f.name == "bash (42)").unwrap();
    assert_eq!(bash.kind, Kind::File);
    assert_eq!(bash.size, 1500 * 4096);
    assert!(
        !n.iter().any(|x| x == "environ" || x == "fd" || x == "root"),
        "{n:?}"
    );
    let me = proc_.found.iter().find(|f| f.name == "self").unwrap();
    assert_eq!(me.kind, Kind::Link);
    let sys = proc_.found.iter().find(|f| f.name == "sys").unwrap();
    assert_eq!(sys.listing, Some(Listing::NotEntered));
    assert!(!n.contains(&"hostname".to_string()));
    let cpu = proc_.found.iter().find(|f| f.name == "cpuinfo").unwrap();
    assert_eq!(cpu.size, 0, "/proc's sizes mean nothing");
    // /sys: three levels, links listed not followed (no loop)
    let sys = systree::read(SysKind::Sys, &root);
    let n = names(&sys);
    assert!(n.contains(&"sda".to_string()), "{n:?}");
    assert!(
        !n.contains(&"size".to_string()),
        "past the third level: {n:?}"
    );
    assert!(!n.contains(&"attr".to_string()));
    let lp = sys.found.iter().find(|f| f.name == "loop").unwrap();
    assert_eq!(lp.kind, Kind::Link);
    assert!(t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
    // parents always come before their children
    for r in [&dev, &proc_, &sys] {
        for (k, f) in r.found.iter().enumerate() {
            assert!(f.parent <= k, "{f:?}");
        }
    }
}

#[test]
fn a_block_device_has_its_size_from_sys() {
    let s = Scratch::new("systree-block");
    let root = fixture(&s);
    assert_eq!(
        systree::block_size(&root, std::ffi::OsStr::new("sda")),
        Some(2048 * 512)
    );
    // (a real block node needs the right to make one: where it is there,
    // the walk gives it that size without opening it)
    #[cfg(unix)]
    {
        let p =
            std::ffi::CString::new(root.join("dev/sda").as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: a path we made; may well be refused
        let made =
            unsafe { libc::mknod(p.as_ptr(), libc::S_IFBLK | 0o600, libc::makedev(8, 0)) } == 0;
        if made {
            let dev = systree::read(SysKind::Dev, &root);
            let sda = dev.found.iter().find(|f| f.name == "sda").unwrap();
            assert_eq!(sda.kind, Kind::Other);
            assert_eq!(sda.size, 2048 * 512);
        } else {
            eprintln!("SKIPPED: no right to make a block device here");
        }
    }
}

#[test]
fn the_system_islands_stand_beside_the_machine() {
    let s = Scratch::new("systree-app");
    let root = fixture(&s);
    let mut o = options(&s);
    o.system_root = Some(root.clone());
    o.synthetic = Some(3000);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(4);
    let app = h.state_mut();
    let titles: Vec<String> = app.islands.iter().map(|i| i.title.clone()).collect();
    for want in ["/dev", "/proc", "/sys"] {
        assert!(titles.iter().any(|t| t.starts_with(want)), "{titles:?}");
    }
    // nearer the machine than the local disks
    let hw = app.islands.iter().position(|i| i.hw.is_some()).unwrap();
    let centre = |i: usize| app.islands[i].city.as_ref().unwrap().center();
    let dist = |i: usize| (centre(i) - centre(hw)).length();
    let system: Vec<usize> = (0..app.islands.len())
        .filter(|&i| app.islands[i].title.starts_with("/proc"))
        .collect();
    let local = app
        .islands
        .iter()
        .position(|i| i.title.contains("synthetic"))
        .unwrap();
    assert!(
        dist(system[0]) < dist(local),
        "{} {}",
        dist(system[0]),
        dist(local)
    );
    // a process is chosen: its path is its folder, its building named
    let p = system[0];
    let node = app.islands[p]
        .tree
        .nodes
        .iter()
        .position(|n| &*n.name == std::ffi::OsStr::new("bash (42)"))
        .unwrap() as u32;
    assert_eq!(
        axross_files_matrix::app::system_path(&app.islands[p], node),
        Some(root.join("proc/42"))
    );
    app.select(p, node);
    // Open is refused there (by the rule of its real place, below)
    h.run_steps(2);
}

#[test]
fn nothing_of_the_real_trees_is_opened_or_written() {
    for p in [
        "/dev/watchdog",
        "/dev/sda",
        "/proc/kmsg",
        "/sys/power/state",
    ] {
        let p = Path::new(p);
        assert!(systree::open_refused(p).is_some(), "{p:?}");
        assert!(systree::write_refused(p).is_some(), "{p:?}");
    }
    assert!(matches!(
        systree::preview_rule(Path::new("/dev/null")),
        PreviewRule::Off(_)
    ));
    assert!(matches!(
        systree::preview_rule(Path::new("/proc/kcore")),
        PreviewRule::Off(_)
    ));
    // a preview of a device: refused before anything is opened
    let pv = axross_files_matrix::preview::load(
        &axross_files_matrix::preview::Where::Local("/dev/zero".into()),
        "zero",
        0,
        false,
    );
    assert!(
        matches!(pv.content, axross_files_matrix::preview::Content::Error(_)),
        "{:?}",
        pv.content
    );
}

/// This sandbox's own trees, read live: within the time budget, the
/// window's thread never waiting (each read on a thread of its own with
/// a deadline).
#[test]
fn this_system_s_trees_are_read_in_time() {
    let present = SysKind::present(Path::new("/"));
    if present.is_empty() {
        eprintln!("SKIPPED: no /dev, /proc or /sys here");
        return;
    }
    for kind in present {
        let (tx, rx) = std::sync::mpsc::channel();
        let t = Instant::now();
        std::thread::spawn(move || {
            let _ = tx.send(systree::read(kind, Path::new("/")));
        });
        let r = rx
            .recv_timeout(systree::MAX_TIME + Duration::from_secs(4))
            .unwrap_or_else(|_| panic!("{kind:?} did not come in time"));
        eprintln!(
            "{kind:?}: {} entries in {:.0} ms{}",
            r.found.len(),
            t.elapsed().as_secs_f64() * 1000.0,
            r.note
                .as_deref()
                .map(|n| format!(" ({n})"))
                .unwrap_or_default()
        );
        assert!(!r.found.is_empty(), "{kind:?}");
        assert!(r.found.len() <= systree::MAX_ENTRIES);
        if kind == SysKind::Proc {
            // this process is there, as high as its memory
            let me = format!("({})", std::process::id());
            let mine = r
                .found
                .iter()
                .find(|f| f.name.to_string_lossy().ends_with(&me))
                .expect("this process");
            assert!(mine.size > 1 << 20, "{}", mine.size);
            // its summary comes within the deadline
            let t = Instant::now();
            let text =
                systree::process_summary(&Path::new("/proc").join(std::process::id().to_string()));
            assert!(text.contains("Name:"), "{text}");
            assert!(t.elapsed() < Duration::from_secs(2));
        }
    }
    // a /proc file's preview is bounded and in time
    let t = Instant::now();
    let pv = axross_files_matrix::preview::load(
        &axross_files_matrix::preview::Where::Local("/proc/cpuinfo".into()),
        "cpuinfo",
        0,
        false,
    );
    assert!(t.elapsed() < Duration::from_secs(2));
    if let axross_files_matrix::preview::Content::Text(text) = &pv.content {
        assert!(text.len() as u64 <= systree::PROC_PREVIEW_BYTES * 2);
    }
}

/// The window with this sandbox's own trees: it comes, settles and keeps
/// drawing frames quickly while they are read and read again.
#[test]
fn the_window_never_waits_for_this_system_s_trees() {
    if SysKind::present(Path::new("/")).is_empty() {
        eprintln!("SKIPPED: no /dev, /proc or /sys here");
        return;
    }
    let s = Scratch::new("systree-live");
    let mut o = options(&s);
    o.system_root = Some("/".into());
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    let t = Instant::now();
    assert!(h.state_mut().settle(Duration::from_secs(30)));
    assert!(t.elapsed() < Duration::from_secs(30));
    let mut slowest = Duration::ZERO;
    for _ in 0..60 {
        let f = Instant::now();
        h.state_mut().pump(Duration::from_millis(5));
        h.run_steps(1);
        slowest = slowest.max(f.elapsed());
    }
    assert!(slowest < Duration::from_millis(500), "{slowest:?}");
    let app = h.state_mut();
    assert!(
        app.islands
            .iter()
            .any(|i| i.title.starts_with("/proc") || i.title.starts_with("/dev"))
    );
}
