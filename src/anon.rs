//! Anonymous mode: for showing the program - screenshots, recordings, a
//! talk - without showing what is on the disks. Every name a person could
//! read is shown through here: file and folder names, paths, island titles,
//! hosts, users, the saved connections, the machine's own strings.
//!
//! Two styles: [`Style::Hide`] shows no names at all (a neutral word: "folder",
//! "image", "file"), [`Style::Replace`] shows a made-up name for each - the
//! same name every time in a session (labels do not change while you fly),
//! made from the real one with a key drawn at random for the session
//! (HMAC-SHA-256), so it cannot be worked back from the name alone; a key
//! can be pinned with a seed (the same made-up names in the next session).
//! A made-up file name keeps its kind - the colour and the legend still mean
//! what they say - as the common type of its kind (a `.heic` is shown as a
//! `.jpg`), and about its length.
//!
//! It is a way of showing, not encryption: the walk cache, the settings and
//! the saved spots on the disk keep the real names, and Open, the preview
//! and the search are off while it is on (they would show or find the real
//! names).

use std::ffi::OsStr;
use std::sync::RwLock;

/// How names are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// The real names.
    #[default]
    Off,
    /// No names: a neutral word for each.
    Hide,
    /// A made-up name for each.
    Replace,
}

impl Style {
    /// `hide`, `replace` (any case); None for anything else.
    pub fn parse(text: &str) -> Option<Style> {
        match text.trim().to_ascii_lowercase().as_str() {
            "hide" => Some(Style::Hide),
            "replace" => Some(Style::Replace),
            _ => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Style::Off => "off",
            Style::Hide => "hide",
            Style::Replace => "replace",
        }
    }
}

struct State {
    style: Style,
    key: Option<ring::hmac::Key>,
}

static STATE: RwLock<State> = RwLock::new(State {
    style: Style::Off,
    key: None,
});

/// Switches the mode (for the whole program: every name shown goes
/// A seed to pin the made-up names with: 64 bits of the system's
/// randomness - or none when it gives none (never a seed of zeros, nor of
/// the clock: a guessable seed lets one known name give the key away).
pub fn random_seed() -> Option<u64> {
    use ring::rand::SecureRandom;
    seed_from(|b| ring::rand::SystemRandom::new().fill(b).map_err(|_| ()))
}

fn seed_from(fill: impl FnOnce(&mut [u8]) -> Result<(), ()>) -> Option<u64> {
    let mut b = [0u8; 8];
    fill(&mut b).ok()?;
    let v = u64::from_le_bytes(b);
    (v != 0).then_some(v)
}

/// through here). A key is drawn at random unless a `seed` pins it; the
/// key of a session stays while the mode is switched off and on again.
pub fn set(style: Style, seed: Option<u64>) {
    let Ok(mut s) = STATE.write() else { return };
    s.style = style;
    if let Some(seed) = seed {
        s.key = Some(ring::hmac::Key::new(
            ring::hmac::HMAC_SHA256,
            &[
                b"axross-files-matrix anonymous".as_slice(),
                &seed.to_le_bytes(),
            ]
            .concat(),
        ));
    } else if s.key.is_none() {
        use ring::rand::SecureRandom;
        let mut k = [0u8; 32];
        let rng = ring::rand::SystemRandom::new();
        if rng.fill(&mut k).is_err() {
            // (no system randomness: the clock's nanoseconds and the
            // process's address space - still never the name itself)
            let t = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let here = &k as *const _ as usize as u128;
            k[..16].copy_from_slice(&(t ^ here.rotate_left(64)).to_le_bytes());
        }
        s.key = Some(ring::hmac::Key::new(ring::hmac::HMAC_SHA256, &k));
    }
}

/// The style now.
pub fn style() -> Style {
    STATE.read().map(|s| s.style).unwrap_or(Style::Off)
}

/// Whether names are hidden or replaced now.
pub fn on() -> bool {
    style() != Style::Off
}

/// 32 bytes made from `what` and `raw` with the session's key.
fn mac(what: &str, raw: &[u8]) -> [u8; 32] {
    let s = STATE.read();
    let key = s
        .as_ref()
        .ok()
        .and_then(|s| s.key.clone())
        .unwrap_or_else(|| {
            ring::hmac::Key::new(ring::hmac::HMAC_SHA256, b"axross-files-matrix no key")
        });
    let mut ctx = ring::hmac::Context::with_key(&key);
    ctx.update(what.as_bytes());
    ctx.update(&[0]);
    ctx.update(raw);
    let tag = ctx.sign();
    let mut out = [0u8; 32];
    out.copy_from_slice(tag.as_ref());
    out
}

const ONSETS: [&str; 24] = [
    "b", "c", "d", "f", "g", "h", "k", "l", "m", "n", "p", "r", "s", "t", "v", "w", "z", "br",
    "st", "tr", "pl", "gr", "sh", "ch",
];
const VOWELS: [&str; 8] = ["a", "e", "i", "o", "u", "ai", "ea", "ou"];
const CODAS: [&str; 8] = ["", "", "n", "r", "s", "l", "t", "m"];

/// A made-up word about `len` letters long, from `bytes`.
fn word(bytes: &[u8], len: usize) -> String {
    let len = len.clamp(3, 20);
    let mut out = String::new();
    let mut k = 0usize;
    let mut take = |n: usize| {
        let b = bytes[k % bytes.len()] as usize;
        k += 1;
        b % n
    };
    while out.len() < len {
        out.push_str(ONSETS[take(ONSETS.len())]);
        out.push_str(VOWELS[take(VOWELS.len())]);
        out.push_str(CODAS[take(CODAS.len())]);
        if out.len() + 3 < len && take(5) == 0 {
            out.push(['-', '_'][take(2)]);
        }
    }
    out.truncate(len);
    while out.ends_with(['-', '_']) {
        out.pop();
    }
    out
}

/// The common extension of a kind of file (a rare or telling one is not
/// kept).
fn common_ext(t: crate::tree::FileType) -> Option<&'static str> {
    use crate::tree::FileType as T;
    Some(match t {
        T::Folder | T::Other => return None,
        T::Code => "py",
        T::Document => "pdf",
        T::Image => "jpg",
        T::Video => "mp4",
        T::Audio => "mp3",
        T::Archive => "zip",
        T::Binary => "so",
        T::Data => "csv",
        T::Config => "toml",
    })
}

/// A file or folder name as shown (`dir`: a folder - known or not).
pub fn name(raw: &OsStr, dir: Option<bool>) -> String {
    let t = crate::tree::FileType::of_name(raw);
    match style() {
        Style::Off => crate::tree::display_name(raw, usize::MAX),
        Style::Hide => match (dir, t) {
            (Some(true), _) => "folder".into(),
            (_, crate::tree::FileType::Other | crate::tree::FileType::Folder) => "file".into(),
            (_, t) => t.label().split(' ').next().unwrap_or("file").to_string(),
        },
        Style::Replace => {
            let bytes = crate::tree::os_to_bytes(raw);
            let m = mac("name", &bytes);
            let ext = if dir == Some(true) {
                None
            } else {
                common_ext(t)
            };
            // (about the length of the name's stem, in steps: the exact
            // length is not shown)
            let stem = bytes
                .iter()
                .rposition(|&b| b == b'.')
                .filter(|&d| d > 0 && ext.is_some())
                .unwrap_or(bytes.len());
            let len = [3usize, 5, 7, 9, 12, 16, 20]
                .into_iter()
                .find(|&l| l >= stem)
                .unwrap_or(20);
            let w = word(&m, len);
            match ext {
                Some(e) => format!("{w}.{e}"),
                None => w,
            }
        }
    }
}

/// A path as shown: each part as [`name`] (the last a file's or a
/// folder's), `/` between them. Hidden whole in [`Style::Hide`].
pub fn path(raw: &OsStr) -> String {
    match style() {
        Style::Off => crate::tree::display_text(raw),
        Style::Hide => "(a path, hidden)".into(),
        Style::Replace => {
            let bytes = crate::tree::os_to_bytes(raw);
            let parts: Vec<&[u8]> = bytes.split(|&b| b == b'/').collect();
            let n = parts.len();
            let mut out = String::new();
            for (k, p) in parts.into_iter().enumerate() {
                if k > 0 {
                    out.push('/');
                }
                if !p.is_empty() {
                    let last = k + 1 == n;
                    out.push_str(&name(
                        &crate::tree::os_from_bytes(p),
                        if last { None } else { Some(true) },
                    ));
                }
            }
            out
        }
    }
}

/// Anything else that names a person's things - a host, a user, a saved
/// connection, an island, a machine's part: `what` it is ("host",
/// "system", "disk") and, made up or hidden, a word for it.
pub fn text(raw: &str, what: &str) -> String {
    match style() {
        Style::Off => crate::wire::shown(raw, 200),
        Style::Hide => what.to_string(),
        Style::Replace => {
            if raw.trim().is_empty() {
                return String::new();
            }
            let m = mac(what, raw.as_bytes());
            let len = [4usize, 6, 8, 10]
                .into_iter()
                .find(|&l| l >= raw.len())
                .unwrap_or(10);
            format!("{}-{}", what, word(&m, len))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    // (the state is the program's: one test runs every case in turn)
    #[test]
    fn names_are_hidden_or_replaced_stably_keeping_their_kind() {
        crate::ensure_catalogs();
        set(Style::Off, None);
        assert_eq!(name(&OsString::from("secret.png"), None), "secret.png");
        set(Style::Hide, None);
        assert_eq!(name(&OsString::from("secret.png"), None), "image");
        assert_eq!(name(&OsString::from("Secret"), Some(true)), "folder");
        assert_eq!(name(&OsString::from("x.weird"), None), "file");
        assert!(!path(&OsString::from("/home/secret/a.txt")).contains("secret"));
        assert_eq!(text("secret-host", "host"), "host");
        set(Style::Replace, Some(7));
        let a = name(&OsString::from("CANARY-holiday.heic"), None);
        let b = name(&OsString::from("CANARY-holiday.heic"), None);
        assert_eq!(a, b, "stable");
        assert!(a.ends_with(".jpg"), "{a}: the kind's common type");
        assert!(!a.to_lowercase().contains("canary") && !a.contains("holiday"));
        let other = name(&OsString::from("CANARY-holidaz.heic"), None);
        assert_ne!(a, other);
        // another key, other names (a session's own)
        set(Style::Replace, Some(8));
        assert_ne!(name(&OsString::from("CANARY-holiday.heic"), None), a);
        // a path: every part
        let p = path(&OsString::from("/home/CANARY/photos/CANARY.png"));
        assert!(
            !p.contains("CANARY") && !p.contains("home") && p.ends_with(".jpg"),
            "{p}"
        );
        assert_eq!(p.matches('/').count(), 4);
        // no UTF-8, control characters: never shown
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let raw = OsStr::from_bytes(b"CANARY\xff\n.txt");
            let n = name(raw, None);
            assert!(
                !n.contains("CANARY") && !n.contains('\\') && n.ends_with(".pdf"),
                "{n}"
            );
        }
        let t = text("CANARY.example.org", "host");
        assert!(t.starts_with("host-") && !t.contains("CANARY"), "{t}");
        // a random key without a seed: still stable in the session
        set(Style::Off, None);
        set(Style::Replace, None);
        let r = name(&OsString::from("CANARY"), Some(true));
        assert_eq!(r, name(&OsString::from("CANARY"), Some(true)));
        set(Style::Off, None);
    }

    #[test]
    fn a_seed_is_pinned_only_when_randomness_gives_one() {
        // (review 8: a failing SystemRandom pinned the seed 0)
        assert_eq!(seed_from(|_| Err(())), None);
        assert_eq!(
            seed_from(|b| {
                b.fill(0);
                Ok(())
            }),
            None
        );
        assert_eq!(
            seed_from(|b| {
                b.copy_from_slice(&7u64.to_le_bytes());
                Ok(())
            }),
            Some(7)
        );
        assert!(random_seed().is_some());
    }
}
