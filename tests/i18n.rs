//! The four languages (de, en, pl, es): the catalogs complete, every
//! character drawn by the program's own fonts, no text written into the
//! code, the language chosen the ways the owner's rule says, and the
//! window - the bar, Settings, Teleport, Sources, the keys - fitting its
//! default size in every language.
//!
//! The runtime's catalog is process-wide: every test that changes it takes
//! `LANG_LOCK` (and puts English back), so these tests never race each
//! other; the other test files run in processes of their own.

mod support;

use axross_files_matrix::CATALOGS;
use axross_files_matrix::i18n::testing::*;
use axross_files_matrix::i18n::{self, Lang};
use std::sync::Mutex;

static LANG_LOCK: Mutex<()> = Mutex::new(());

fn pairs() -> Vec<(Lang, &'static str)> {
    CATALOGS.to_vec()
}

fn allow() -> Vec<(String, String)> {
    parse_allow(include_str!("../i18n/allow.txt"))
}

#[test]
fn the_catalogs_are_complete_in_all_four_languages() {
    let rep = check(&pairs(), &allow());
    assert!(rep.errors.is_empty(), "{:#?}", rep.errors);
    assert!(rep.warnings.is_empty(), "{:#?}", rep.warnings);
}

/// The kit's scan finds `t!("key"`; rustfmt may put the key on the next line,
/// so this one skips the blanks between `t!(` and the quote.
fn used_keys_multiline(dir: &std::path::Path) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs")
                && p.file_name().is_some_and(|n| n != "i18n.rs")
            {
                let text = std::fs::read_to_string(&p).unwrap();
                for pat in ["t!(", "tr("] {
                    let mut rest = text.as_str();
                    while let Some(at) = rest.find(pat) {
                        let before = rest[..at].chars().next_back();
                        rest = &rest[at + pat.len()..];
                        if before.is_some_and(|c| c.is_alphanumeric() && c != 'm' || c == '_') {
                            continue;
                        }
                        let t = rest.trim_start();
                        if let Some(k) = t.strip_prefix('"')
                            && let Some(end) = k.find('"')
                        {
                            out.insert(k[..end].to_string());
                        }
                    }
                }
            }
        }
    }
    out
}

#[test]
fn every_key_is_used_and_every_used_key_exists() {
    let used = used_keys_multiline(std::path::Path::new("src"));
    let unused = unused_keys(&pairs(), &used, &allow());
    assert!(unused.is_empty(), "keys no code uses: {unused:#?}");
}

/// The program's own fonts, no system font to hide a gap (the README's
/// recipe: the characters of the catalogs and of the required set).
#[test]
fn every_character_of_the_catalogs_is_in_the_programs_fonts() {
    let ctx = egui::Context::default();
    ctx.set_fonts(egui::FontDefinitions::default());
    // (the output holds a texture delta that is never applied: not dropped)
    std::mem::forget(ctx.run_ui(Default::default(), |_| {}));
    let has = |c: char| {
        ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::proportional(14.0), c))
            && ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::monospace(14.0), c))
            || ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::proportional(14.0), c))
    };
    // (the arrows and the command sign were in the English texts before: the
    // symbol fonts found on the system draw them - src/fonts.rs - and egui's
    // own two do not)
    let has = |c: char| has(c) || matches!(c, '\u{2190}' | '\u{2192}' | '\u{2318}' | '\u{2325}');
    let missing = missing_glyphs(&pairs(), &has);
    assert!(missing.is_empty(), "no glyph for: {missing:?}");
}

/// No text of the window or the command line is written into the code: a
/// string literal as the argument of a call that puts text on the screen
/// is found in the source (the tests' part cut off).
#[test]
fn no_text_is_written_into_the_code() {
    // (call, what may stand as a literal without a key: symbols and
    // separators the languages share)
    const CALLS: &[&str] = &[
        ".label(\"",
        ".button(\"",
        ".small_button(\"",
        ".heading(\"",
        ".on_hover_text(\"",
        ".on_disabled_hover_text(\"",
        ".hint_text(\"",
        ".selectable_label(",
        ".menu_button(\"",
        ".hyperlink_to(\"",
        "RichText::new(\"",
        "Window::new(\"",
        "CollapsingHeader::new(\"",
        "egui::Button::new(\"",
        "Checkbox::new(&mut",
    ];
    const SHARED: &[&str] = &[
        "",
        " ",
        "?",
        "×",
        "◀",
        "▶",
        "-",
        "…",
        "·",
        "VR",
        "axross",
        "OK",
        // (the product's name, a link's own text)
        "axross files matrix",
        "github.com/c0decave/axross",
    ];
    let files = [
        "src/app.rs",
        "src/app/viewer_ui.rs",
        "src/app/headset.rs",
        "src/app/overlay.rs",
        "src/app/window.rs",
        "src/update_ui.rs",
        "src/vr/desk.rs",
        "src/settings.rs",
        "src/keys.rs",
    ];
    let mut found = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(f).unwrap();
        let code = &text[..text.find("#[cfg(test)]").unwrap_or(text.len())];
        for (n, line) in code.lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with("//") {
                continue;
            }
            for call in CALLS {
                let mut rest = line;
                while let Some(p) = rest.find(call) {
                    let after = &rest[p + call.len()..];
                    rest = after;
                    // (`.selectable_label(x, "` and `Checkbox::new(&mut x, "`: the literal is the
                    // last argument; found by the first quote after the call)
                    let lit = if call.ends_with('"') {
                        Some(after)
                    } else {
                        after.find(", \"").map(|q| &after[q + 3..])
                    };
                    let Some(lit) = lit else { continue };
                    if let Some(end) = lit.find('"') {
                        let s = &lit[..end];
                        if !SHARED.contains(&s) && s.chars().any(|c| c.is_alphabetic()) {
                            found.push(format!("{f}:{}: {s:?}", n + 1));
                        }
                    }
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "text written into the code:\n{}",
        found.join("\n")
    );
}

#[test]
fn polish_counts_have_their_four_forms() {
    let _g = LANG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    i18n::load(CATALOGS, Lang::Pl);
    let say = |n: u64| axross_files_matrix::app::files_n(n);
    assert_eq!(say(1), "1 plik");
    assert_eq!(say(2), "2 pliki");
    assert_eq!(say(5), "5 plików");
    assert_eq!(say(12), "12 plików");
    assert_eq!(say(22), "22 pliki");
    i18n::load(CATALOGS, Lang::De);
    assert_eq!(say(1), "1 Datei");
    assert_eq!(say(2), "2 Dateien");
    i18n::load(CATALOGS, Lang::Es);
    assert_eq!(say(1), "1 archivo");
    i18n::load(CATALOGS, Lang::En);
    assert_eq!(say(0), "0 files");
}

#[test]
fn the_language_comes_from_the_flag_the_setting_the_environment_then_german() {
    let none = |_: &str| None;
    let no_sys = || Vec::new();
    // (--lang / the setting: the override)
    assert_eq!(i18n::detect_with(Some("pl"), &none, &no_sys).0, Lang::Pl);
    let env = |k: &str| (k == "AXROSS_LANG").then(|| "es".to_string());
    assert_eq!(i18n::detect_with(None, &env, &no_sys).0, Lang::Es);
    assert_eq!(i18n::detect_with(Some("auto"), &env, &no_sys).0, Lang::Es);
    let lang = |k: &str| (k == "LANG").then(|| "pl_PL.UTF-8".to_string());
    assert_eq!(i18n::detect_with(None, &lang, &no_sys).0, Lang::Pl);
    // (not one of the four, or nothing: German)
    let fr = |k: &str| (k == "LANG").then(|| "fr_FR.UTF-8".to_string());
    assert_eq!(i18n::detect_with(None, &fr, &no_sys).0, Lang::De);
    assert_eq!(i18n::detect_with(None, &none, &no_sys).0, Lang::De);
    // (`--lang` on the command line, both spellings; a wrong one is an error)
    let args =
        |a: &[&str]| i18n::lang_from_args(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(args(&["x", "--lang", "pl"]), Ok(Some(Lang::Pl)));
    assert_eq!(args(&["--lang=es"]), Ok(Some(Lang::Es)));
    assert!(args(&["--lang", "fr"]).is_err());
    assert_eq!(args(&["--demo"]), Ok(None));
}

#[test]
fn help_and_the_command_line_speak_every_language() {
    let _g = LANG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for l in Lang::ALL {
        i18n::load(CATALOGS, l);
        let help = axross_files_matrix::cli::help();
        assert!(help.contains("--lang"), "{l:?}");
        assert!(help.contains("AXROSS_LANG"), "{l:?}");
        assert!(help.contains("--dump-city"), "{l:?}");
        assert!(!help.contains("cli.help"), "a key shows in {l:?}: {help}");
        let err = axross_files_matrix::cli::parse(&["--frobnicate".into()])
            .unwrap_err()
            .0;
        assert!(
            err.contains("--frobnicate") && !err.contains("cli.msg"),
            "{l:?}: {err}"
        );
    }
    i18n::load(CATALOGS, Lang::En);
}

#[test]
fn the_flag_is_taken_out_before_the_arguments_are_read() {
    let _g = LANG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    i18n::load(CATALOGS, Lang::En);
    let a = |v: &[&str]| v.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
    assert!(axross_files_matrix::cli::parse(&a(&["--lang", "de", "--demo"])).is_ok());
    assert!(axross_files_matrix::cli::parse(&a(&["--lang=pl", "--version"])).is_ok());
}

/// Every visible text of the last frame that reaches past the window's left
/// or right edge (a text clipped away above or below - a list scrolled - is
/// none), and how many texts were looked at.
fn cut_texts(
    h: &mut egui_kittest::Harness<'static, axross_files_matrix::app::App>,
    width: f32,
) -> (Vec<String>, usize) {
    fn go(s: &egui::Shape, clip: egui::Rect, width: f32, out: &mut (Vec<String>, usize)) {
        match s {
            egui::Shape::Text(t) if !t.galley.text().trim().is_empty() => {
                let r = t.visual_bounding_rect();
                if r.bottom() <= clip.top() || r.top() >= clip.bottom() {
                    return;
                }
                out.1 += 1;
                if r.left() < -1.0 || r.right() > width + 1.0 {
                    out.0.push(format!(
                        "{:?} from {:.0} to {:.0}",
                        t.galley.text(),
                        r.left(),
                        r.right()
                    ));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| go(s, clip, width, out)),
            _ => {}
        }
    }
    let mut out = (Vec::new(), 0);
    for c in &h.output().shapes {
        go(&c.shape, c.clip_rect, width, &mut out);
    }
    // (what the city's renderer draws for egui: the output holds no text)
    for c in h.state_mut().drawn() {
        go(&c.shape, c.clip_rect, width, &mut out);
    }
    out
}

/// The window in `lang` (loaded before), without the city's own labels
/// (they lie where their buildings are, also half outside).
fn fit_window(
    name: &str,
    size: egui::Vec2,
) -> (
    support::Scratch,
    egui_kittest::Harness<'static, axross_files_matrix::app::App>,
) {
    let scratch = support::Scratch::new(name);
    let mut h = support::harness(support::options(&scratch), size);
    support::settle(&mut h);
    h.state_mut().settings.labels = false;
    for _ in 0..4 {
        h.step();
    }
    (scratch, h)
}

/// The window at its default and its smallest size, in every language:
/// no text reaches past an edge - the bar, the key hint, the windows.
#[test]
fn the_window_fits_in_every_language() {
    if !support::gpu_available() {
        return;
    }
    let _g = LANG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = Vec::new();
    for size in [egui::vec2(1280.0, 800.0), egui::vec2(640.0, 420.0)] {
        for lang in Lang::ALL {
            // (the language before the window: the machine island's and the
            // islands' names are made at the start, in it)
            i18n::load(CATALOGS, lang);
            let (_scratch, mut h) = fit_window(&format!("i18n-{}-{}", lang.code(), size.x), size);
            for step in 0..5 {
                {
                    let app = h.state_mut();
                    app.settings_open = step == 1;
                    app.teleport_open = step == 2;
                    app.sources_open = step == 3;
                    app.help_open = step == 4;
                }
                for _ in 0..4 {
                    h.step();
                }
                let name = ["main", "settings", "teleport", "sources", "keys"][step];
                if let Ok(dir) = std::env::var("AFM_SHOTS") {
                    let _ = std::fs::create_dir_all(&dir);
                    if let Ok(img) = h.render() {
                        let _ = img.save(format!("{dir}/{name}-{}-{}.png", size.x, lang.code()));
                    }
                }
                let (over, seen) = cut_texts(&mut h, size.x);
                assert!(seen > 5, "{}: {name}: only {seen} texts seen", lang.code());
                all.extend(
                    over.into_iter()
                        .map(|t| format!("{} {} {name}: {t}", size.x, lang.code())),
                );
            }
        }
    }
    i18n::load(CATALOGS, Lang::En);
    assert!(all.is_empty(), "text past an edge:\n{}", all.join("\n"));
}

/// The test above does find a cut: with every English text eight times as
/// long, texts reach past the smallest window's edges.
#[test]
fn a_text_that_is_too_long_is_found() {
    if !support::gpu_available() {
        return;
    }
    let _g = LANG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let long: String = include_str!("../i18n/en.tsv")
        .lines()
        .map(|l| match l.split_once('\t') {
            Some((key, text)) => format!("{key}\t{}\n", [text; 8].join(" ")),
            None => format!("{l}\n"),
        })
        .collect();
    let catalogs: &'static [(Lang, &'static str)] =
        Box::leak(Box::new([(Lang::En, &*long.leak())]));
    i18n::load(catalogs, Lang::En);
    let size = egui::vec2(640.0, 420.0);
    let (_scratch, mut h) = fit_window("i18n-long", size);
    let (over, _) = cut_texts(&mut h, size.x);
    i18n::load(CATALOGS, Lang::En);
    assert!(!over.is_empty(), "the check finds nothing");
}

/// A language chosen in Settings is the window's at the next frame.
#[test]
fn the_language_switches_live() {
    if !support::gpu_available() {
        return;
    }
    let _g = LANG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let scratch = support::Scratch::new("i18n-live");
    let mut h = support::harness(support::options(&scratch), egui::vec2(1280.0, 800.0));
    i18n::load(CATALOGS, Lang::En);
    support::settle(&mut h);
    assert!(
        support::painted_texts(&mut h)
            .iter()
            .any(|t| t.contains("Settings"))
    );
    i18n::set_lang(Lang::Pl);
    h.step();
    h.step();
    let texts = support::painted_texts(&mut h);
    assert!(texts.iter().any(|t| t.contains("Ustawienia")), "{texts:?}");
    assert!(!texts.iter().any(|t| t == "Settings"));
    i18n::load(CATALOGS, Lang::En);
}
