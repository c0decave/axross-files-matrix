//! The program from the outside: --version, --self-test, --help, an unknown
//! option, and --dump-city (text and JSON) on a folder with odd names.

use std::process::Command;

fn exe() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_axross-files-matrix"));
    // (never to the background, never an update check)
    c.env("AXROSS_FILES_MATRIX_NO_UPDATE_CHECK", "1");
    // (the texts asserted here are the English ones; tests/i18n.rs has the rest)
    c.env("AXROSS_LANG", "en");
    c
}

#[test]
fn version_self_test_and_help() {
    let v = exe().arg("--version").output().unwrap();
    assert!(v.status.success());
    assert_eq!(
        String::from_utf8_lossy(&v.stdout).trim(),
        format!("axross-files-matrix {}", env!("CARGO_PKG_VERSION"))
    );
    let h = exe().arg("--help").output().unwrap();
    let help = String::from_utf8_lossy(&h.stdout).into_owned();
    assert!(help.contains("--dump-city"));
    // --frame-stats says it makes no frames of its own
    assert!(help.contains("it makes no frames itself"), "{help}");
    let bad = exe().arg("--frobnicate").output().unwrap();
    assert_eq!(bad.status.code(), Some(2));
    // (the self-test needs the window's libraries; where they are, it answers)
    let st = exe().arg("--self-test").output().unwrap();
    if st.status.success() {
        assert_eq!(
            String::from_utf8_lossy(&st.stdout).trim(),
            format!("axross-files-matrix {} ok", env!("CARGO_PKG_VERSION"))
        );
    }
}

#[test]
fn dumps_a_city_as_json() {
    let dir = std::env::temp_dir().join(format!("afm-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("docs/deep")).unwrap();
    std::fs::write(dir.join("docs/readme.md"), "hello").unwrap();
    std::fs::write(dir.join("docs/deep/data.bin"), vec![0u8; 4096]).unwrap();
    std::fs::write(dir.join("tab\tname.txt"), "x").unwrap();
    let out = exe()
        .arg("--dump-city")
        .arg(&dir)
        .arg("--json")
        .arg("--depth")
        .arg("5")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["city"]["files"], 3);
    assert_eq!(v["city"]["bytes"], 4096 + 5 + 1);
    let names: Vec<String> = v["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["name"].as_str().unwrap().to_string())
        .collect();
    // (exact: JSON escapes the tab itself; a script gets the name back)
    assert!(names.contains(&"tab\tname.txt".to_string()), "{names:?}");
    let data = v["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["name"] == "data.bin")
        .unwrap();
    assert_eq!(data["path"], "docs/deep/data.bin");
    assert!(data["rect"].is_array());
    // after `--` a name is a folder, whatever it looks like - and an
    // option there is no option
    std::fs::create_dir_all(dir.join("-x")).unwrap();
    std::fs::write(dir.join("-x/inside.txt"), "y").unwrap();
    let dashed = exe()
        .current_dir(&dir)
        .args(["--dump-city", "--json", "--", "-x"])
        .output()
        .unwrap();
    assert!(
        dashed.status.success(),
        "{}",
        String::from_utf8_lossy(&dashed.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&dashed.stdout).unwrap();
    assert_eq!(v["city"]["files"], 1);
    // (a folder named --help, after `--`: a folder, not the help)
    std::fs::create_dir_all(dir.join("--help")).unwrap();
    let not_help = exe()
        .current_dir(&dir)
        .args(["--dump-city", "--", "--help"])
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&not_help.stdout).starts_with("city of "),
        "{}",
        String::from_utf8_lossy(&not_help.stderr)
    );
    // (and a second folder is said to be one too many, code 2)
    let two = exe()
        .args(["--dump-city"])
        .arg(dir.join("-x"))
        .args(["--", "--help"])
        .output()
        .unwrap();
    assert_eq!(two.status.code(), Some(2));
    let text = exe().arg("--dump-city").arg(&dir).output().unwrap();
    assert!(String::from_utf8_lossy(&text.stdout).starts_with("city of "));
    let missing = exe()
        .arg("--dump-city")
        .arg(dir.join("nope"))
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(1));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_benchmark_runs_headless_on_a_small_city() {
    let out = exe()
        .args([
            "--benchmark",
            "3000",
            "--frames",
            "12",
            "--size",
            "320x200",
            "--json",
        ])
        .output()
        .unwrap();
    if out.status.code() == Some(3) {
        // (no GPU adapter at all: said so, exit status 3)
        let msg = "SKIPPED: no GPU adapter - the benchmark was not run";
        assert!(std::env::var_os("AFM_REQUIRE_GPU").is_none(), "{msg}");
        eprintln!("{msg}");
        return;
    }
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["files"], 3000);
    assert_eq!(v["frames"], 12);
    assert_eq!(v["size"], serde_json::json!([320, 200]));
    assert!(!v["adapter"].as_str().unwrap().is_empty());
    assert!(v["instances"]["max"].as_u64().unwrap() > 0);
    assert_eq!(v["instanced_draw_calls"], 1);
    assert!(v["draw_calls"].as_u64().unwrap() >= 10);
    for key in ["cpu_ms", "frame_ms"] {
        let s = &v[key];
        let (m, p95, p99) = (
            s["median"].as_f64().unwrap(),
            s["p95"].as_f64().unwrap(),
            s["p99"].as_f64().unwrap(),
        );
        assert!(m > 0.0 && m <= p95 && p95 <= p99, "{key}: {s}");
    }
    // and as text
    let text = exe()
        .args(["--benchmark", "1000", "--frames", "6", "--size", "160x100"])
        .output()
        .unwrap();
    let t = String::from_utf8_lossy(&text.stdout);
    assert!(
        t.contains("adapter: ") && t.contains("draw calls") && t.contains("p99"),
        "{t}"
    );
}

#[test]
fn the_release_container_is_pinned_or_says_how_to_pin_it() {
    let wf = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/release.yml"
    ))
    .unwrap();
    for line in wf
        .lines()
        .filter(|l| l.trim_start().starts_with("container:"))
    {
        let image = line.trim_start().trim_start_matches("container:").trim();
        if image.contains("@sha256:") {
            continue;
        }
        // not pinned: a marked TODO right above it, with the command
        assert!(
            wf.contains("TODO(pin)") && wf.contains("imagetools inspect"),
            "{image}: neither pinned by digest nor marked with how to pin it"
        );
    }
}

#[cfg(unix)]
#[test]
fn keygen_never_writes_a_private_key_into_a_checkout_or_an_open_folder() {
    use std::os::unix::fs::PermissionsExt;
    let Ok(python) = which_python() else {
        eprintln!("SKIPPED: no python3");
        return;
    };
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/sign_release.py");
    let inside = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("zz-test-key.pem");
    let out = Command::new(&python)
        .args([script, "keygen", "--key"])
        .arg(&inside)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("git work tree"));
    assert!(!inside.exists(), "nothing written into the checkout");
    // a folder others may read: refused too
    let open = std::env::temp_dir().join(format!("afm-keygen-{}", std::process::id()));
    std::fs::create_dir_all(&open).unwrap();
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new(&python)
        .args([script, "keygen", "--key"])
        .arg(open.join("k.pem"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("0700"));
    assert!(!open.join("k.pem").exists());
    let _ = std::fs::remove_dir_all(&open);
    // and .gitignore keeps keys out
    let ignore =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/.gitignore")).unwrap();
    assert!(ignore.lines().any(|l| l == "*.pem") && ignore.lines().any(|l| l == "*.key"));
}

#[cfg(unix)]
fn which_python() -> Result<std::path::PathBuf, ()> {
    for p in ["/usr/bin/python3", "/usr/local/bin/python3"] {
        if std::path::Path::new(p).exists() {
            return Ok(p.into());
        }
    }
    Err(())
}

/// `--adapters` (review 8): an empty WGPU_BACKEND ("no API at all" to
/// wgpu) is taken as unset, said; the chosen adapter is chosen as the
/// window chooses it (the saved preference), a software renderer said so.
#[test]
fn adapters_choose_as_the_window_does() {
    let dir = std::env::temp_dir().join(format!("afm-cli-adapters-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("axross-files-matrix")).unwrap();
    std::fs::write(
        dir.join("axross-files-matrix/settings.json"),
        r#"{"gpu": "low"}"#,
    )
    .unwrap();
    let out = exe()
        .arg("--adapters")
        .env("XDG_CONFIG_HOME", &dir)
        .env("WGPU_BACKEND", "")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let _ = std::fs::remove_dir_all(&dir);
    let chosen = text
        .lines()
        .find(|l| l.starts_with("chosen"))
        .unwrap_or_default();
    if text.matches("none found").count() >= 4 {
        // (no adapter on this machine at all: nothing more to say)
        return;
    }
    assert!(
        !chosen.contains("none"),
        "the empty WGPU_BACKEND hid them: {text}"
    );
    assert!(err.contains("WGPU_BACKEND"), "said: {err}");
    assert!(chosen.contains("low power"), "{chosen}");
    if ["llvmpipe", "lavapipe", "softpipe", "SwiftShader"]
        .iter()
        .any(|s| chosen.contains(s))
    {
        assert!(chosen.contains("software renderer"), "{chosen}");
    }
}

/// The language of the texts: `--lang`, then `AXROSS_LANG`, then the saved setting.
// (Windows asks the system for the settings folder: no test can point it elsewhere)
#[cfg(unix)]
#[test]
fn lang_then_axross_lang_then_the_saved_setting() {
    let home = std::env::temp_dir().join(format!("afm-cli-lang-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    // (the settings folder of Linux and of macOS)
    for dir in [
        "c/axross-files-matrix",
        "Library/Application Support/axross-files-matrix",
    ] {
        std::fs::create_dir_all(home.join(dir)).unwrap();
        std::fs::write(home.join(dir).join("settings.json"), r#"{"language":"pl"}"#).unwrap();
    }
    let help = |variable: Option<&str>, args: &[&str]| {
        let mut c = exe();
        c.args(args).arg("--help");
        c.env("HOME", &home).env("XDG_CONFIG_HOME", home.join("c"));
        c.env_remove("AXROSS_LANG")
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES");
        c.env("LANG", "de_DE.UTF-8");
        if let Some(v) = variable {
            c.env("AXROSS_LANG", v);
        }
        String::from_utf8_lossy(&c.output().unwrap().stdout).into_owned()
    };
    let said = [
        (help(None, &[]), "język: de"),
        (help(Some("fr"), &[]), "język: de"),
        (help(Some("es"), &[]), "el idioma: de"),
        (help(Some("es"), &["--lang=en"]), "the language: de"),
    ];
    let _ = std::fs::remove_dir_all(&home);
    for (text, want) in said {
        assert!(text.contains(want), "{want}: {text}");
    }
}
