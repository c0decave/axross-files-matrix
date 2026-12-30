//! The weak Ed25519 keys (0.2.1, axross-shared release-spec SPEC.md R6):
//! the updater's verifier (`update::verify_signature`) skips a weak key and
//! refuses when none is left; the updater does not check at all with no
//! usable key pinned (`update::usable_key`) and its window offers none, and
//! the signer (`scripts/sign_release.py`) refuses pins holding a weak or a
//! release-spec test key. With such a
//! key anyone can forge a signature without a private key (`R` a
//! small-order point, `S` = 0), and ring accepts it: only all-zero was
//! skipped before.
//!
//! The vectors are release-spec's (tests/data/release-spec/vectors.json,
//! copied byte for byte from axross-shared 99e14e8): every signature
//! vector and every Ed25519 vector, among them the forged signature of each
//! weak key - refused alone ("no usable key") and beside a real key (that
//! one does not verify the forgery). No pinned key is weak.

use axross_files_matrix::update::{
    self, TRUSTED_KEYS, UPDATE_PUBLIC_KEY, UpdateMode, Version, usable_key, verify_signature,
    weak_key,
};
use axross_files_matrix::update_ui::{Source, Stage, Updater};
use serde_json::Value;
use std::sync::Arc;

const VECTORS: &str = include_str!("data/release-spec/vectors.json");

/// SHA-256 of axross-shared 99e14e8's release-spec/vectors/vectors.json.
const VECTORS_SHA256: &str = "bbec6afb258ef32e77fb5dfdebcbcdc82d764937e61c572147793d650705327d";

fn hex(s: &str) -> [u8; 32] {
    let v: Vec<u8> = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect();
    v.try_into().unwrap()
}

/// The reviewed list: the 8 small-order points (canonical encodings) and
/// the 6 non-canonical encodings of small-order points.
const FOURTEEN: [&str; 14] = [
    // small order, canonical
    "0100000000000000000000000000000000000000000000000000000000000000",
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000080",
    "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
    "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc85",
    "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
    "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
    // non-canonical
    "0100000000000000000000000000000000000000000000000000000000000080",
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
];

fn vectors() -> Value {
    serde_json::from_str(VECTORS).unwrap()
}

fn key_named(v: &Value, name: &str) -> [u8; 32] {
    let b = base64_decode(v["keys"][name].as_str().unwrap()).unwrap();
    b.try_into().unwrap()
}

#[test]
fn the_vectors_are_release_specs_byte_for_byte() {
    let digest = ring::digest::digest(&ring::digest::SHA256, VECTORS.as_bytes());
    assert_eq!(
        update::hex(digest.as_ref()),
        VECTORS_SHA256,
        "tests/data/release-spec/vectors.json is not axross-shared 99e14e8's: copy it again"
    );
}

#[test]
fn the_fourteen_and_every_vector_weak_key_are_weak_and_real_keys_are_not() {
    for h in FOURTEEN {
        assert!(weak_key(&hex(h)), "{h} not weak");
    }
    let v = vectors();
    for (name, _) in v["keys"].as_object().unwrap() {
        let k = key_named(&v, name);
        let weak = name == "zero" || name.starts_with("weak-");
        assert_eq!(weak_key(&k), weak, "{name}");
    }
    // every y >= p, either sign
    for low in 0xedu8..=0xff {
        let mut k = [0xffu8; 32];
        k[0] = low;
        k[31] = 0x7f;
        assert!(weak_key(&k));
        k[31] = 0xff;
        assert!(weak_key(&k));
    }
    // y = p - 20, below p and not of small order: usable
    let mut k = [0xffu8; 32];
    k[0] = 0xd9;
    k[31] = 0x7f;
    assert!(!weak_key(&k));
}

/// The pins: today's key is real, not weak and no release-spec test key.
#[test]
fn the_real_pin_is_accepted_and_no_pinned_key_is_weak_or_a_test_key() {
    let v = vectors();
    let test_keys: Vec<[u8; 32]> = ["test", "other"].iter().map(|n| key_named(&v, n)).collect();
    assert!(!TRUSTED_KEYS.is_empty());
    for k in TRUSTED_KEYS {
        assert!(!weak_key(k), "a weak key is pinned");
        assert!(!test_keys.contains(k), "a release-spec test key is pinned");
    }
    assert!(!weak_key(&UPDATE_PUBLIC_KEY));
    assert!(usable_key(TRUSTED_KEYS));
}

/// GitHub as no test may reach it: every fetch fails.
struct Never;
impl update::Fetch for Never {
    fn get(&self, url: &str) -> Result<update::Reply, String> {
        Err(format!("not fetched here: {url}"))
    }
}

/// An updater for a Linux program in *dir* pinning *keys*.
fn updater(dir: &std::path::Path, keys: Vec<[u8; 32]>) -> Updater {
    Updater::with_source(
        update::detect(
            "linux",
            "x86_64",
            &dir.join("bin/axross-files-matrix"),
            None,
            None,
        ),
        Source {
            web: Arc::new(Never),
            keys,
            cache: dir.join("cache"),
            self_test: |_, _| Ok(()),
            network: update::Network::default,
            current: Version(0, 0, 1),
        },
    )
}

fn scratch(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("afm-weak-keys-{name}-{}", std::process::id()))
}

/// Pin-load: a weak key pinned is no key - the updater checks nothing with
/// only weak keys, neither by itself nor asked (a usable one beside them:
/// the check starts).
#[test]
fn only_weak_keys_pinned_the_updater_checks_nothing() {
    let dir = scratch("tick");
    let ctx = egui::Context::default();
    let all: Vec<[u8; 32]> = FOURTEEN.iter().map(|h| hex(h)).collect();
    assert!(!usable_key(&all));
    assert!(!usable_key(&[]));
    for h in FOURTEEN {
        assert!(!usable_key(&[hex(h)]), "{h}");
        let mut u = updater(&dir, vec![hex(h)]);
        u.tick(&ctx, UpdateMode::Notify);
        assert!(matches!(u.stage, Stage::Idle), "{h}: {:?}", u.stage);
        // (asked from the menu: nothing fetched either)
        u.check(&ctx);
        assert!(matches!(u.stage, Stage::Idle), "{h}: {:?}", u.stage);
    }
    let mut u = updater(&dir, all.clone());
    u.tick(&ctx, UpdateMode::Notify);
    assert!(matches!(u.stage, Stage::Idle), "{:?}", u.stage);
    u.check(&ctx);
    assert!(matches!(u.stage, Stage::Idle), "{:?}", u.stage);
    let mut keys = all;
    keys.push([1u8; 32]);
    assert!(usable_key(&keys));
    // (the contrast: a usable key beside them starts the check - unless
    // checks are turned off where the test runs)
    if std::env::var_os(update::NO_CHECK_ENV).is_none() {
        let mut u = updater(&dir, keys.clone());
        u.set_always(true);
        u.tick(&ctx, UpdateMode::Notify);
        assert!(
            !matches!(u.stage, Stage::Idle),
            "no check with a usable key"
        );
    }
    let mut u = updater(&dir, keys);
    u.check(&ctx);
    assert!(
        !matches!(u.stage, Stage::Idle),
        "no check asked with a usable key"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The texts the Updates window paints for an updater pinning *keys*.
fn window_texts(keys: Vec<[u8; 32]>) -> Vec<String> {
    axross_files_matrix::ensure_catalogs();
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let dir = scratch("window");
    let mut u = updater(&dir, keys);
    u.open = true;
    let ctx = egui::Context::default();
    let mut mode = UpdateMode::Notify;
    let mut out = Vec::new();
    // (a window's first frame only measures it: the third is painted)
    for _ in 0..3 {
        let mut full = ctx.run_pass(egui::RawInput::default(), |ctx| {
            u.window(ctx, &mut mode);
        });
        full.textures_delta.clear();
        out.clear();
        for c in &full.shapes {
            walk(&c.shape, &mut out);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    out
}

/// The Updates window: only weak keys pinned, it says the build cannot
/// check and offers no check; a usable key beside them, it does not say so.
#[test]
fn only_weak_keys_pinned_the_updates_window_offers_no_check() {
    const NO_KEY: &str = "no release-signing key";
    let all: Vec<[u8; 32]> = FOURTEEN.iter().map(|h| hex(h)).collect();
    for keys in FOURTEEN.iter().map(|h| vec![hex(h)]).chain([all.clone()]) {
        let shown = window_texts(keys);
        assert!(
            shown.iter().any(|t| t.contains(NO_KEY)),
            "a weak key taken for usable: {shown:?}"
        );
        assert!(
            !shown.iter().any(|t| t.contains("Check")),
            "a check offered: {shown:?}"
        );
    }
    let mut keys = all;
    keys.push([1u8; 32]);
    let shown = window_texts(keys);
    assert!(
        shown
            .iter()
            .any(|t| t.contains("This is axross-files-matrix")),
        "the window not painted: {shown:?}"
    );
    assert!(
        !shown.iter().any(|t| t.contains(NO_KEY)),
        "a usable key taken for none: {shown:?}"
    );
}

fn keys_of(v: &Value, case: &Value) -> Vec<[u8; 32]> {
    case["keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| key_named(v, n.as_str().unwrap()))
        .collect()
}

/// Every signature vector of release-spec through the updater's verifier:
/// the signature classes (sig-length, no-usable-key, sig-invalid) as the
/// spec says, among them each weak key's forgery - alone "no usable key",
/// beside a real key "sig-invalid" - and every other case's signature
/// verifies (its class is a later check: the size bound before it,
/// MAX_SUMS_BYTES at the download, and the content after it).
#[test]
fn every_signature_vector_is_classed_as_the_spec_says() {
    let v = vectors();
    let (mut sig_cases, mut weak_cases, mut verified) = (0, 0, 0);
    for c in v["sums_cases"].as_array().unwrap() {
        let id = c["id"].as_str().unwrap();
        let keys = keys_of(&v, c);
        let sums = base64_decode(c["sums"].as_str().unwrap()).unwrap();
        let sig = base64_decode(c["sig"].as_str().unwrap()).unwrap();
        let r = verify_signature(&sums, &sig, &keys);
        let expect = c["expect"].as_str().unwrap();
        if id.starts_with("sig-weak-") || id.starts_with("sig-zero-") {
            weak_cases += 1;
        }
        match expect {
            "sig-length" => {
                sig_cases += 1;
                let e = r.expect_err(id);
                assert!(e.contains("not an Ed25519 signature"), "{id}: {e}");
            }
            "no-usable-key" => {
                sig_cases += 1;
                let e = r.expect_err(id);
                assert!(e.contains("no usable release key"), "{id}: {e}");
            }
            "sig-invalid" => {
                sig_cases += 1;
                let e = r.expect_err(id);
                assert!(e.contains("is not signed"), "{id}: {e}");
            }
            "too-large" => {
                assert!(sums.len() as u64 > update::MAX_SUMS_BYTES, "{id}");
            }
            _ => {
                verified += 1;
                assert!(r.is_ok(), "{id} ({expect}): {r:?}");
            }
        }
    }
    // (99e14e8: 3 sig-length, 14 no-usable-key, 19 sig-invalid; 27 of the
    // weak and zero keys; 89 whose signature verifies, 15 of them "ok")
    assert!(sig_cases >= 36, "only {sig_cases} signature vectors");
    assert!(weak_cases >= 27, "only {weak_cases} weak-key vectors");
    assert!(verified >= 89, "only {verified} vectors verified");
}

/// release-spec's Ed25519 cases (RFC 8032, S + L, non-canonical R, ...):
/// the updater's verifier takes exactly the valid ones.
#[test]
fn the_ed25519_vectors_verify_as_the_spec_says() {
    let v = vectors();
    let cases = v["ed25519_cases"].as_array().unwrap();
    assert!(cases.len() >= 10, "only {} Ed25519 vectors", cases.len());
    let bytes = |s: &Value| -> Vec<u8> {
        let s = s.as_str().unwrap();
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    };
    for c in cases {
        let id = c["id"].as_str().unwrap();
        let public: [u8; 32] = bytes(&c["public"]).try_into().unwrap();
        let r = verify_signature(&bytes(&c["msg"]), &bytes(&c["sig"]), &[public]);
        assert_eq!(r.is_ok(), c["valid"].as_bool().unwrap(), "{id}: {r:?}");
    }
}

/// Each of the 14: a forgery with `R` a small-order point and `S` = 0 is
/// refused, alone and beside a real key - and ring itself accepts such a
/// forgery for at least one of them (so the test refuses something real).
/// A real signature beside a weak key still verifies.
#[test]
fn a_forged_signature_for_each_of_the_fourteen_is_refused() {
    let data = b"0000000000000000000000000000000000000000000000000000000000000000  axross-files-matrix-9.9.9-linux-x86_64.tar.gz\n";
    let real: [u8; 32] = key_named(&vectors(), "test");
    let mut ring_fooled = 0;
    for h in FOURTEEN {
        let key = hex(h);
        for r in FOURTEEN {
            let mut sig = [0u8; 64];
            sig[..32].copy_from_slice(&hex(r));
            if ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, &key[..])
                .verify(data, &sig)
                .is_ok()
            {
                ring_fooled += 1;
            }
            let e = verify_signature(data, &sig, &[key]).expect_err(h);
            assert!(e.contains("no usable release key"), "{h}: {e}");
            assert!(verify_signature(data, &sig, &[key, real]).is_err(), "{h}");
            assert!(
                verify_signature(data, &sig, &[key, UPDATE_PUBLIC_KEY]).is_err(),
                "{h}"
            );
        }
    }
    assert!(
        ring_fooled > 0,
        "ring refused every forgery: the test forges nothing real"
    );
    // a real signature, a weak key beside the real one: verifies
    let v = vectors();
    let case = v["sums_cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "sig-zero-key-skipped")
        .unwrap();
    let sums = base64_decode(case["sums"].as_str().unwrap()).unwrap();
    let sig = base64_decode(case["sig"].as_str().unwrap()).unwrap();
    for h in FOURTEEN {
        assert!(
            verify_signature(&sums, &sig, &[hex(h), real]).is_ok(),
            "{h}"
        );
    }
}

/// The signer (SPEC.md R6): `scripts/sign_release.py` refuses pins holding
/// any of the 14 weak keys or a release-spec TEST key - beside the real key
/// too - and takes the real key alone.
#[test]
fn the_signer_refuses_pins_with_a_weak_or_a_test_key() {
    let python = ["/usr/bin/python3", "/usr/local/bin/python3"]
        .into_iter()
        .find(|p| std::path::Path::new(p).exists());
    let Some(python) = python else {
        eprintln!("SKIPPED: no python3");
        return;
    };
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/sign_release.py");
    let rust_array = |k: &[u8; 32]| {
        let bytes: Vec<String> = k.iter().map(|b| format!("0x{b:02x}")).collect();
        format!("[{}]", bytes.join(", "))
    };
    let pins = |keys: &[[u8; 32]]| {
        let mut text = String::from("pub const TRUSTED_KEYS: &[[u8; 32]] = &[\n");
        for k in keys {
            text += &format!("    {},\n", rust_array(k));
        }
        text + "];\n"
    };
    let v = vectors();
    let mut cases: Vec<(String, Vec<[u8; 32]>, &str)> = Vec::new();
    for h in FOURTEEN {
        cases.push((format!("{h} alone"), vec![hex(h)], "weak key"));
        cases.push((
            format!("{h} beside the real key"),
            vec![UPDATE_PUBLIC_KEY, hex(h)],
            "weak key",
        ));
    }
    for name in ["test", "other"] {
        let k = key_named(&v, name);
        cases.push((
            format!("test key {name}"),
            vec![UPDATE_PUBLIC_KEY, k],
            "TEST key",
        ));
    }
    cases.push(("the real key".into(), vec![UPDATE_PUBLIC_KEY], ""));
    let dir = scratch("signer");
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<std::path::PathBuf> = cases
        .iter()
        .enumerate()
        .map(|(i, (_, keys, _))| {
            let f = dir.join(format!("pins-{i}.rs"));
            std::fs::write(&f, pins(keys)).unwrap();
            f
        })
        .collect();
    // (one line per pins file: "refused <why>" or "keys <hex> ...")
    let code = "import importlib.util, sys\n\
                from pathlib import Path\n\
                spec = importlib.util.spec_from_file_location('sign_release', sys.argv[1])\n\
                m = importlib.util.module_from_spec(spec)\n\
                spec.loader.exec_module(m)\n\
                for f in sys.argv[2:]:\n\
                \x20   try:\n\
                \x20       print('keys', *(k.hex() for k in m.pinned_keys(Path(f))))\n\
                \x20   except SystemExit as e:\n\
                \x20       print('refused', e)\n";
    let out = std::process::Command::new(python)
        .args(["-I", "-c", code, script])
        .args(&files)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), cases.len(), "{text}");
    for ((what, _, why), line) in cases.iter().zip(&lines) {
        if why.is_empty() {
            assert_eq!(
                *line,
                format!("keys {}", update::hex(&UPDATE_PUBLIC_KEY)),
                "{what}"
            );
        } else {
            assert!(line.starts_with("refused "), "{what}: {line}");
            assert!(
                line.contains(why) && line.contains("refused"),
                "{what}: {line}"
            );
        }
    }
}

fn base64_decode(text: &str) -> Option<Vec<u8>> {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let text = text.trim_end_matches('=');
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let v = A.iter().position(|&a| a == c)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}
