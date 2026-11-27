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
        for name in OURS {
            std::env::set_var(name, "1");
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
                !env.lines().any(|l| l.starts_with(&format!("{name}="))),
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
