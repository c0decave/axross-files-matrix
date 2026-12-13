//! axross-files-matrix: the data on your mountpoints as a 3D city you fly
//! through, Matrix style - `axross-files-matrix [FOLDER ...]`.
//!
//! Every mountpoint is an island (and every backend of axross's MCP
//! server, when axross is installed), folders are districts, files are
//! buildings; the machine itself is an island in the middle. Read-only.

// (a GUI program on Windows: no console window opened beside it; started in
// a terminal it attaches to that one for --help and what it says)
#![cfg_attr(windows, windows_subsystem = "windows")]

use axross_files_matrix::{app, cli, dump, update};

const USAGE: &str = "axross-files-matrix [OPTIONS] [--] [FOLDER ...]
       axross-files-matrix --dump-city FOLDER [--json] [--depth N] [--anonymous[=hide|replace]]
       axross-files-matrix --benchmark [FILES] [--frames N] [--size WxH] [--all] [--flat] [--no-msaa]
                           [--no-bloom] [--no-guard] [--no-sky] [--no-post] [--path P]
                           [--design D] [--low-detail] [--json]
       axross-files-matrix --help | --version | --self-test | --adapters

Without folders every mountpoint the system shows is an island (pseudo file
systems hidden), with axross's remote backends when axross-headless-mcp or
axross is installed, and the machine's own island in the middle. With
folders: islands of those alone. After `--` everything is a folder, even
a name that starts with a dash.

  --synthetic N     a made-up city of N files (to look at, to measure)
  --no-mcp          do not look for axross's MCP server
  --no-hardware     no island of the machine
  --no-cache        neither read nor write the walk cache
  --frame-stats     times of the frames drawn to stderr, at most once a
                    second (it makes no frames itself: an idle window
                    reports nothing until something moves)
  --fixed-lod       no adaptive level of detail (measurements)
  --debug-lod       the level of detail's state over the view and once a
                    second on stderr: districts changing form a second,
                    boxes, the eye's height, the near plane and the depth,
                    MSAA, the adapter and its API - to capture a flicker
  --demo            the demo: a made-up town (a home folder, a NAS, a phone,
                    a cloud bucket, a web server) and computer - nothing of
                    this machine's is read, no MCP server started;
                    --demo-scale F makes it F times as big
  --anonymous[=hide|replace]
                    every name made up (replace, the default) or hidden
                    (hide) - for screenshots and showing the program (F9 in
                    the window; --dump-city takes it too)
  --foreground, -F  stay in the terminal (else it goes to the background;
                    --debug, --frame-stats and --debug-lod stay there too)
  --debug           more in the log file, and on stderr. The log, and
                    crash.log beside it: ~/.local/state/axross-files-matrix/
                    logs (macOS ~/Library/Logs/axross-files-matrix, Windows
                    %LOCALAPPDATA%\\axross-files-matrix\\logs). kill -USR1
                    <pid> writes every thread (the window's with its stack) to crash.log; a window
                    that stops answering for 5 s writes one by itself
  --dump-city DIR   walk DIR, lay it out, print the city (text, or --json),
                    down to --depth N levels (default 3); no window
  --benchmark [N]   a city of N files (default 200000) flown through for
                    --frames frames (600) at --size (1920x1080), offscreen,
                    no vsync: the adapter, boxes and draw calls per frame,
                    CPU and whole-frame times (median, p95, p99) and
                    where the CPU's time goes, the city's making, the peak
                    memory; --all draws every building (no level of
                    detail), --flat puts the files in one folder,
                    --no-msaa draws without smooth edges, --no-bloom
                    without the bloom, --no-guard without the flash
                    guard's measuring, --no-sky without the sky and its
                    rain, --no-post without all three (what each costs);
                    --path spiral|fly|orbit|teleport the camera's way;
                    --design matrix|datastream|lightgrid the design
                    drawn, --low-detail with its low detail (one
                    sample a pixel, the designs' detail as its mean);
                    --json. Each frame is drawn into a texture (no window,
                    no vsync) and waited for; the GPU's own time is said
                    where the backend has timestamp queries
  --adapters        every GPU adapter found, API by API, and the one used

The GPU: a dedicated one by default (Settings > GPU); WGPU_ADAPTER_NAME
picks one by a part of its name, WGPU_BACKEND the API (vulkan, metal,
dx12, gl), WGPU_POWER_PREF (high, low) the preference.

Keys: W A S D fly (faster the higher), Q / E turn left and right, Space /
C up and down (Page Up / Page Down, Ctrl alone down too), Shift faster,
the wheel a speed factor, right drag or M looks around, F switches free
flight and orbit, / searches, N the next hit, T teleports, 1-9 saved spots
(Ctrl saves), Home back to the first view, Z frames the chosen island, O
opens in axross, L the legend, H the help. Read-only: nothing on any disk
is changed.";

fn main() -> eframe::Result {
    // (first, before any thread: SIGUSR1 - the thread dump - goes to diag's
    // own thread only, never to a library's: src/diag.rs)
    axross_files_matrix::diag::early();
    // (the viewer's readers in a process of their own: no window, no
    // terminal, its limits set there)
    if std::env::args_os()
        .nth(1)
        .is_some_and(|a| a == axross_files_matrix::viewer::child::FLAG)
    {
        axross_files_matrix::viewer::child::main();
    }
    #[cfg(windows)]
    attach_to_the_terminal();
    // (macOS: the window's event loop looked at - no menu item takes ⌘Q;
    // tests/macos_menu.rs)
    #[cfg(target_os = "macos")]
    if std::env::var_os(axross_files_matrix::macos_menu::CHECK_ENV).is_some() {
        match axross_files_matrix::macos_menu::items_with_cmd_q() {
            Ok(n) => {
                println!("menu items with cmd-Q: {n}");
                std::process::exit(if n == 0 { 0 } else { 1 });
            }
            Err(e) => {
                println!("the menu could not be looked at: {e}");
                std::process::exit(2);
            }
        }
    }
    // (an empty WGPU_BACKEND is "no API at all" to wgpu - no window, no
    // adapter: taken as unset, and said)
    if axross_files_matrix::gpu::empty_backend(std::env::var_os("WGPU_BACKEND").as_deref()) {
        eprintln!("axross-files-matrix: WGPU_BACKEND is empty: taken as unset (any API)");
        // SAFETY: at the very start of main, before any thread of this
        // program exists
        unsafe { std::env::remove_var("WGPU_BACKEND") };
    }
    let all: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // (VR: `--vr ...`, the `vr` feature - src/vr/; the runtime picks the
    // GPU the headset is on)
    if all.first().is_some_and(|a| a == "--vr") {
        #[cfg(feature = "vr")]
        {
            // (the log, crash.log and kill -USR1 for the VR loop too; it
            // draws no egui frames, so the stall watchdog stays idle)
            let mut diag = axross_files_matrix::diag::Config::new(
                "axross-files-matrix",
                env!("CARGO_PKG_VERSION"),
            );
            diag.targets = vec!["axross_files_matrix"];
            axross_files_matrix::diag::init(diag);
            let code = axross_files_matrix::vr::run::main(&all[1..]);
            axross_files_matrix::diag::gui_closed();
            std::process::exit(code);
        }
        #[cfg(not(feature = "vr"))]
        {
            eprintln!(
                "axross-files-matrix: this build has no VR (it was built without the `vr` feature)"
            );
            std::process::exit(2);
        }
    }
    let command = match cli::parse(&all) {
        Ok(c) => c,
        Err(cli::Error(e)) => {
            eprintln!("axross-files-matrix: {e}");
            std::process::exit(2);
        }
    };
    let args: Vec<String> = all
        .iter()
        .map(|a| axross_files_matrix::fspath::os_to_string(a))
        .collect();
    // (a laptop with two GPUs: the dedicated one asked for before any
    // graphics start - and before any thread does: the environment is
    // still this thread's alone)
    let offloaded = if matches!(
        command,
        cli::Command::Window(_) | cli::Command::Benchmark(_) | cli::Command::Adapters
    ) {
        prefer_dedicated_gpu()
    } else {
        false
    };
    let w = match command {
        cli::Command::Help => {
            println!("{USAGE}");
            return Ok(());
        }
        cli::Command::Version => {
            println!("axross-files-matrix {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        cli::Command::SelfTest => {
            #[cfg(target_os = "linux")]
            if let Some(missing) = window_library_missing() {
                eprintln!("axross-files-matrix: the window cannot be opened: {missing}");
                std::process::exit(1);
            }
            println!("{}", update::self_test_answer(update::Version::current()));
            return Ok(());
        }
        cli::Command::Adapters => {
            let settings_path = axross_files_matrix::settings::config_dir()
                .join(axross_files_matrix::settings::FILE);
            print!(
                "{}",
                axross_files_matrix::gpu::adapters_report(
                    axross_files_matrix::gpu::Preference::from_key(
                        &axross_files_matrix::settings::load(&settings_path).0.gpu,
                    )
                )
            );
            return Ok(());
        }
        cli::Command::Benchmark(b) => {
            let settings_path = axross_files_matrix::settings::config_dir()
                .join(axross_files_matrix::settings::FILE);
            let opts = axross_files_matrix::bench::BenchOptions {
                files: b.files,
                frames: b.frames,
                size: b.size,
                all: b.all,
                flat: b.flat,
                msaa: b.msaa,
                bloom: b.bloom,
                guard: b.guard,
                sky: b.sky,
                path: b.path.clone(),
                design: b.design.clone(),
                low_detail: b.low_detail,
                preference: axross_files_matrix::gpu::Preference::from_key(
                    &axross_files_matrix::settings::load(&settings_path).0.gpu,
                ),
            };
            match axross_files_matrix::bench::run(&opts) {
                Ok(r) if b.json => {
                    println!("{}", serde_json::to_string_pretty(&r).unwrap_or_default())
                }
                Ok(r) => print!("{}", r.text()),
                Err(e) => {
                    eprintln!("axross-files-matrix: the benchmark cannot run: {e}");
                    std::process::exit(3);
                }
            }
            return Ok(());
        }
        cli::Command::DumpCity(d) => {
            if let Some(style) = d.anonymous {
                axross_files_matrix::anon::set(style, None);
            }
            let dir = d.dir.unwrap_or_default();
            let opts = dump::DumpOptions {
                json: d.json,
                depth: d.depth,
                ..Default::default()
            };
            let (tree, layout, status, w, l) = dump::city_of(&dir, d.synthetic);
            print!("{}", dump::render(&tree, &layout, &status, &opts, w, l));
            if status.error.is_some() && d.synthetic.is_none() {
                std::process::exit(1);
            }
            return Ok(());
        }
        cli::Command::Window(w) => w,
    };
    // (the viewer reads hostile files in a process of its own: this one)
    if let Ok(exe) = std::env::current_exe() {
        axross_files_matrix::viewer::child::isolate_with(exe);
    }
    let opts = app::StartOptions {
        paths: w.paths.clone(),
        anonymous: w.anonymous,
        demo: w.demo,
        demo_scale: w.demo_scale,
        synthetic: w.synthetic,
        mcp: w.mcp,
        hardware: w.hardware,
        use_cache: w.cache,
        frame_stats: w.frame_stats,
        fixed_lod: w.fixed_lod,
        debug_lod: w.debug_lod,
        ..app::StartOptions::default()
    };
    // (from a terminal: to the background)
    if axross_files_matrix::detach::wanted(&args) {
        match axross_files_matrix::detach::spawn(&all) {
            axross_files_matrix::detach::Start::Exit(0) => return Ok(()),
            axross_files_matrix::detach::Start::Exit(code) => std::process::exit(code),
            axross_files_matrix::detach::Start::Run => {}
        }
    }
    // (the first start of a program the updater put in place: watched -
    // where the one before never drew its window, the old one is put back)
    {
        use update::{FirstStart, Install, Version, first_start};
        let install = Install::current();
        if install.can_update()
            && let FirstStart::RolledBack(old) = first_start(&install.target, Version::current())
        {
            eprintln!(
                "axross-files-matrix: {} did not start here; the program it replaced is back",
                Version::current()
            );
            let mut command = std::process::Command::new(&old);
            command.args(std::env::args_os().skip(1));
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                let e = command.exec();
                eprintln!("axross-files-matrix: {}: {e}", old.display());
                std::process::exit(1);
            }
            #[cfg(not(unix))]
            std::process::exit(command.status().ok().and_then(|s| s.code()).unwrap_or(1));
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(missing) = window_library_missing() {
        eprintln!("axross-files-matrix: the window cannot be opened: {missing}");
        std::process::exit(1);
    }
    // the log file, crash.log (a header for this start, every panic), a
    // dump of every thread on kill -USR1 and the GUI-stall watchdog - in the
    // process that opens the window (src/diag.rs)
    {
        let mut diag = axross_files_matrix::diag::Config::new(
            "axross-files-matrix",
            env!("CARGO_PKG_VERSION"),
        );
        diag.debug = w.debug;
        diag.targets = vec!["axross_files_matrix"];
        axross_files_matrix::diag::init(diag);
    }
    let settings_path =
        axross_files_matrix::settings::config_dir().join(axross_files_matrix::settings::FILE);
    let saved = axross_files_matrix::settings::load(&settings_path).0;
    let size = saved.window.unwrap_or([1280.0, 800.0]);
    // (macOS: no default app menu - its Quit took ⌘Q past the question;
    // src/macos_menu.rs)
    let mut options = axross_files_matrix::macos_menu::window_options(
        egui::ViewportBuilder::default()
            .with_title("axross files matrix")
            .with_app_id("axross-files-matrix")
            .with_inner_size(size)
            .with_min_inner_size([640.0, 420.0]),
    );
    // (the dedicated GPU unless the settings say otherwise)
    options.wgpu_options = axross_files_matrix::gpu::configuration(
        axross_files_matrix::gpu::Preference::from_key(&saved.gpu),
    );
    let result = eframe::run_native(
        "axross-files-matrix",
        options,
        Box::new(move |cc| {
            let app = app::App::new(cc, opts);
            // (the GUI-stall watchdog asks for a frame this way)
            let ctx = cc.egui_ctx.clone();
            axross_files_matrix::diag::set_waker(move || ctx.request_repaint());
            #[cfg(unix)]
            app::close_on_signals(&cc.egui_ctx);
            axross_files_matrix::detach::signal_ready();
            Ok(Box::new(app))
        }),
    );
    // (the window is gone: a slow end is no stall)
    axross_files_matrix::diag::gui_closed();
    if result.is_err() && offloaded {
        // (the dedicated GPU asked for, and no window came of it: once
        // more without asking - never no window at all)
        eprintln!(
            "axross-files-matrix: the window could not be made on the dedicated GPU; again on the integrated one"
        );
        let mut command = std::process::Command::new(
            std::env::current_exe().unwrap_or_else(|_| "axross-files-matrix".into()),
        );
        command.args(std::env::args_os().skip(1));
        // (still the first start of an update put in place: watched there)
        let install = update::Install::current();
        if install.can_update() {
            update::first_start_again(&install.target, update::Version::current());
        }
        command.env(NO_OFFLOAD, "1");
        command.env_remove(axross_files_matrix::offload::MARK);
        for (name, _) in &OFFLOAD_SET {
            command.env_remove(name);
        }
        let code = command.status().ok().and_then(|s| s.code()).unwrap_or(1);
        std::process::exit(code);
    }
    if let Err(e) = &result {
        // (said as the program says it - the API asked for, what there
        // is - not as wgpu's error's debug form)
        eprintln!(
            "axross-files-matrix: the window could not be made: {}",
            axross_files_matrix::gpu::window_error(e)
        );
        std::process::exit(1);
    }
    result
}

use axross_files_matrix::offload::NO_OFFLOAD;

/// The variables [`prefer_dedicated_gpu`] may set.
const OFFLOAD_SET: [(&str, ()); 5] = [
    ("__NV_PRIME_RENDER_OFFLOAD", ()),
    ("__GLX_VENDOR_LIBRARY_NAME", ()),
    ("__EGL_VENDOR_LIBRARY_FILENAMES", ()),
    ("__VK_LAYER_NV_optimus", ()),
    ("DRI_PRIME", ()),
];

/// On a laptop with two GPUs, when the setting prefers the dedicated one:
/// PRIME render offload asked for in this process's environment (see
/// [`axross_files_matrix::offload`]). Whether anything was set.
fn prefer_dedicated_gpu() -> bool {
    let settings_path =
        axross_files_matrix::settings::config_dir().join(axross_files_matrix::settings::FILE);
    let pref = axross_files_matrix::gpu::Preference::from_key(
        &axross_files_matrix::settings::load(&settings_path).0.gpu,
    );
    let power = std::env::var("WGPU_POWER_PREF").ok();
    let mut sys = axross_files_matrix::offload::system();
    sys.wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let decision = axross_files_matrix::offload::decide(
        &sys,
        pref.wants_dedicated(power.as_deref()) && std::env::var_os(NO_OFFLOAD).is_none(),
        &|name| std::env::var(name).ok(),
    );
    let set = !decision.set.is_empty();
    for (name, value) in &decision.set {
        // SAFETY: at the very start of main, before any thread of this
        // program exists (no other thread reads the environment)
        unsafe { std::env::set_var(name, value) };
    }
    let note = if std::env::var_os(NO_OFFLOAD).is_some() && sys.gpus.len() > 1 {
        Some("the dedicated GPU did not give a window: the integrated one is used".to_string())
    } else {
        decision.note
    };
    let _ = axross_files_matrix::offload::NOTE.set(note);
    set
}

/// The first library the window needs (winit loads them as it starts, by
/// name) that cannot be loaded, said with the packages that carry it.
#[cfg(target_os = "linux")]
fn window_library_missing() -> Option<String> {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    let wayland =
        set("WAYLAND_DISPLAY") && std::env::var("WINIT_UNIX_BACKEND").map_or(true, |b| b != "x11");
    let mut needed = vec![(
        "libxkbcommon.so.0",
        ["libxkbcommon0", "libxkbcommon", "libxkbcommon"],
    )];
    if wayland {
        needed.push((
            "libwayland-client.so.0",
            ["libwayland-client0", "libwayland-client", "wayland"],
        ));
    } else {
        needed.extend([
            (
                "libxkbcommon-x11.so.0",
                ["libxkbcommon-x11-0", "libxkbcommon-x11", "libxkbcommon-x11"],
            ),
            ("libX11.so.6", ["libx11-6", "libX11", "libx11"]),
            ("libX11-xcb.so.1", ["libx11-xcb1", "libX11-xcb", "libx11"]),
            (
                "libXcursor.so.1",
                ["libxcursor1", "libXcursor", "libxcursor"],
            ),
            ("libXi.so.6", ["libxi6", "libXi", "libxi"]),
        ]);
    }
    needed.into_iter().find_map(|(library, packages)| {
        let name = std::ffi::CString::new(library).ok()?;
        // SAFETY: a library name as the toolkit opens it, closed again at
        // once; nothing of it is used
        let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL) };
        if handle.is_null() {
            let [debian, fedora, arch] = packages;
            Some(format!("{library} is not installed (Debian and Ubuntu: {debian}, Fedora: {fedora}, Arch: {arch})"))
        } else {
            // SAFETY: the handle dlopen just gave
            unsafe { libc::dlclose(handle) };
            None
        }
    })
}

/// A GUI program on Windows has no console; started from one it writes to
/// that one (--help, --version, a start that fails).
#[cfg(windows)]
fn attach_to_the_terminal() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: no arguments but a constant; fails harmlessly without a parent
    // console
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}
