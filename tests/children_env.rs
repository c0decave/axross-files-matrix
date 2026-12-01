//! What the program set in its own environment for itself - the PRIME
//! offload variables asked for the dedicated GPU, its markers for the
//! copies it starts of itself - is not handed to the programs it opens
//! or the servers it starts (review 8: every file opened from the city ran
//! on the dedicated GPU). What the user set stays. (Its own process: the
//! environment is the program's.)
#![cfg(unix)]

use axross_files_matrix::mcp::Client;
use axross_files_matrix::open::{Launch, spawn};
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

const OURS: [&str; 7] = [
    "AXROSS_FILES_MATRIX_OFFLOAD",
    "__NV_PRIME_RENDER_OFFLOAD",
    "__GLX_VENDOR_LIBRARY_NAME",
    "__VK_LAYER_NV_optimus",
    "DRI_PRIME",
    "AXROSS_FILES_MATRIX_NO_OFFLOAD",
    "AXROSS_FILES_MATRIX_DETACHED",
];

fn env_written(path: &std::path::Path) -> String {
    let start = std::time::Instant::now();
    loop {
        if let Ok(t) = std::fs::read_to_string(path)
            && t.contains("AFM_USER_KEEPS=")
        {
            return t;
        }
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "no environment written"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn what_the_program_set_for_itself_stays_with_it() {
    // SAFETY: the only test of this process, before it starts any thread
    unsafe {
        // (a value of its own: a mark a child is given anew - the
        // restarted version's readiness - is no inherited one)
        for name in OURS {
            std::env::set_var(name, "inherited");
        }
        std::env::set_var("AFM_USER_KEEPS", "yes");
    }
    let dir: PathBuf = std::env::temp_dir().join(format!("afm-env-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // a program opened from the city
    let opened = dir.join("opened");
    let (tx, rx) = std::sync::mpsc::channel();
    spawn(
        &Launch {
            program: "/bin/sh".into(),
            args: vec![
                "-c".into(),
                OsString::from(format!("env > '{}'", opened.display())),
            ],
            label: "a test program".into(),
        },
        move |r| {
            let _ = tx.send(r);
        },
    );
    let _ = rx.recv_timeout(Duration::from_secs(10));
    // a server started for a source
    let served = dir.join("served");
    let cmd: Vec<OsString> = vec![
        "/bin/sh".into(),
        "-c".into(),
        format!("env > '{}'", served.display()).into(),
    ];
    let _ = Client::spawn(&cmd, Duration::from_secs(5));
    for (who, path) in [("the opened program", &opened), ("the server", &served)] {
        let env = env_written(path);
        for name in OURS {
            assert!(
                !env.lines().any(|l| l == format!("{name}=inherited")),
                "{who} has {name}"
            );
        }
        assert!(
            env.contains("AFM_USER_KEEPS=yes"),
            "{who}: the user's variable"
        );
    }
    // and the programs of its own it starts (review 9): axross asked for
    // its --help, the readers' process, the new version after an update
    let script = |name: &str, out: &std::path::Path, then: &str| -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join(name);
        std::fs::write(
            &p,
            format!("#!/bin/sh\nenv > '{}'\n{then}\n", out.display()),
        )
        .unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    };
    let asked = dir.join("asked");
    let ax = script(
        "axross",
        &asked,
        "echo 'usage: axross [--profile NAME] [PATH ...]'",
    );
    let _ = axross_files_matrix::open::axross_help(&ax);
    let reader = dir.join("reader");
    let child = script("readers", &reader, "exit 0");
    let _ = axross_files_matrix::viewer::child::open(
        &child,
        // (a picture: read in that process - text is read here)
        &axross_files_matrix::viewer::MemFile(
            axross_files_matrix::samples::png(4, 4, 1),
            "a.png".into(),
        ),
        "a.png",
        &axross_files_matrix::viewer::Progress::default(),
    );
    let restarted = dir.join("restarted");
    let new = script("new-version", &restarted, "exit 0");
    let bytes = std::fs::read(&new).unwrap();
    let mut sum = [0u8; 32];
    sum.copy_from_slice(ring::digest::digest(&ring::digest::SHA256, &bytes).as_ref());
    let _ = axross_files_matrix::update::restart(&new, &sum, Duration::from_secs(2));
    for (who, path) in [
        ("axross asked for its help", &asked),
        ("the readers' process", &reader),
        ("the new version", &restarted),
    ] {
        let env = env_written(path);
        for name in OURS {
            assert!(
                !env.lines().any(|l| l == format!("{name}=inherited")),
                "{who} has {name}"
            );
        }
        assert!(
            env.contains("AFM_USER_KEEPS=yes"),
            "{who}: the user's variable"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
