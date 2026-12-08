//! The weak Ed25519 keys (0.2.1, axross-shared release-spec SPEC.md R6):
//! the updater's verifier (`update::verify_signature`) skips a weak key and
//! refuses when none is left; the updater does not check at all with no
//! usable key pinned (`update::usable_key`), and the signer
//! (`scripts/sign_release.py`) takes no weak key from the pins. With such a
//! key anyone can forge a signature without a private key (`R` a
//! small-order point, `S` = 0), and ring accepts it: only all-zero was
//! skipped before.
//!
//! The vectors are release-spec's (tests/data/release-spec/vectors.json,
//! copied byte for byte from axross-shared 99e14e8): the forged signature
//! of each weak key is refused - alone ("no usable key") and beside a real
//! key (that one does not verify the forgery). No pinned key is weak.

use axross_files_matrix::update::{
    self, TRUSTED_KEYS, UPDATE_PUBLIC_KEY, UpdateMode, Version, signing_key_set, usable_key,
    verify_signature, weak_key,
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
    assert!(signing_key_set());
}

/// Pin-load: a weak key pinned is no key - the updater checks nothing with
/// only weak keys (a usable one beside it: the check starts).
#[test]
fn only_weak_keys_pinned_the_updater_checks_nothing() {
    struct Never;
    impl update::Fetch for Never {
        fn get(&self, url: &str) -> Result<update::Reply, String> {
            Err(format!("not fetched here: {url}"))
        }
    }
    let dir = std::env::temp_dir().join(format!("afm-weak-keys-{}", std::process::id()));
    let updater = |keys: Vec<[u8; 32]>| {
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
    };
    let ctx = egui::Context::default();
    let all: Vec<[u8; 32]> = FOURTEEN.iter().map(|h| hex(h)).collect();
    assert!(!usable_key(&all));
    for h in FOURTEEN {
        assert!(!usable_key(&[hex(h)]), "{h}");
        let mut u = updater(vec![hex(h)]);
        u.tick(&ctx, UpdateMode::Notify);
        assert!(matches!(u.stage, Stage::Idle), "{h}: {:?}", u.stage);
    }
    let mut u = updater(all.clone());
    u.tick(&ctx, UpdateMode::Notify);
    assert!(matches!(u.stage, Stage::Idle), "{:?}", u.stage);
    // (the contrast: a usable key beside them starts the check - unless
    // checks are turned off where the test runs)
    if std::env::var_os(update::NO_CHECK_ENV).is_none() {
        let mut keys = all;
        keys.push([1u8; 32]);
        assert!(usable_key(&keys));
        let mut u = updater(keys);
        u.tick(&ctx, UpdateMode::Notify);
        assert!(
            !matches!(u.stage, Stage::Idle),
            "no check with a usable key"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// release-spec's forgeries: each weak key's alone is "no usable key",
/// beside a real key "sig-invalid"; the zero key beside a real key that
/// signed is skipped and the signature verifies.
#[test]
fn the_vectors_forged_signatures_are_refused() {
    let v = vectors();
    let mut seen = 0;
    for c in v["sums_cases"].as_array().unwrap() {
        let id = c["id"].as_str().unwrap();
        if !(id.starts_with("sig-weak-") || id.starts_with("sig-zero-")) {
            continue;
        }
        seen += 1;
        let keys: Vec<[u8; 32]> = c["keys"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| key_named(&v, n.as_str().unwrap()))
            .collect();
        let sums = base64_decode(c["sums"].as_str().unwrap()).unwrap();
        let sig = base64_decode(c["sig"].as_str().unwrap()).unwrap();
        let r = verify_signature(&sums, &sig, &keys);
        match c["expect"].as_str().unwrap() {
            "ok" => assert!(r.is_ok(), "{id}: {r:?}"),
            "no-usable-key" => {
                let e = r.expect_err(id);
                assert!(e.contains("no usable release key"), "{id}: {e}");
            }
            "sig-invalid" => {
                let e = r.expect_err(id);
                assert!(e.contains("is not signed"), "{id}: {e}");
            }
            other => panic!("{id}: unexpected class {other}"),
        }
    }
    assert!(seen >= 25, "only {seen} weak-key vectors");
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

/// The signer: `scripts/sign_release.py`'s pinned keys leave every weak
/// key out (nothing is ever signed for one) and keep a real one.
#[test]
fn the_signer_takes_no_weak_key_from_the_pins() {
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
    let mut pins = String::from("pub const TRUSTED_KEYS: &[[u8; 32]] = &[\n");
    for h in FOURTEEN {
        pins += &format!("    {},\n", rust_array(&hex(h)));
    }
    pins += &format!("    {},\n];\n", rust_array(&UPDATE_PUBLIC_KEY));
    let file = std::env::temp_dir().join(format!("afm-weak-pins-{}.rs", std::process::id()));
    std::fs::write(&file, pins).unwrap();
    let code = "import importlib.util, sys\n\
                spec = importlib.util.spec_from_file_location('sign_release', sys.argv[1])\n\
                m = importlib.util.module_from_spec(spec)\n\
                spec.loader.exec_module(m)\n\
                from pathlib import Path\n\
                print(' '.join(k.hex() for k in m.pinned_keys(Path(sys.argv[2]))))\n\
                print(' '.join(h for h in sys.argv[3:] if not m.weak_key(bytes.fromhex(h))))\n";
    let out = std::process::Command::new(python)
        .args(["-I", "-c", code, script])
        .arg(&file)
        .args(FOURTEEN)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&file);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(update::hex(&UPDATE_PUBLIC_KEY).as_str()));
    assert_eq!(
        lines.next(),
        Some(""),
        "the signer takes a weak key for usable"
    );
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
