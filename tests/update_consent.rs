//! No automatic update check goes out without the user's answer: "Immer",
//! "Ja" or "Nein" first; a check the user starts is never asked. GitHub is
//! a fake here that counts what it is asked.

mod support;

use axross_files_matrix::i18n::{self, Lang};
use axross_files_matrix::update::{self, Reply, UpdateMode, Version};
use axross_files_matrix::update_ui::{Answer, Source, Stage, Updater};
use axross_files_matrix::{CATALOGS, settings};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use support::{Scratch, options};

/// The window's language is the process's: one test at a time.
static LANG: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct Counted(Arc<AtomicUsize>);
impl update::Fetch for Counted {
    fn get(&self, _: &str) -> Result<Reply, String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        let body = br#"{"tag_name": "v99.0.0", "draft": false, "prerelease": false, "assets": []}"#;
        Ok(Reply {
            status: 200,
            location: None,
            length: Some(body.len() as u64),
            body: Box::new(&body[..]),
        })
    }
}

fn updater(s: &Scratch) -> (Updater, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let u = Updater::with_source(
        update::detect(
            "linux",
            "x86_64",
            &s.0.join("bin/axross-files-matrix"),
            None,
            None,
        ),
        Source {
            web: Arc::new(Counted(asked.clone())),
            keys: vec![[1u8; 32]],
            cache: s.0.join("cache"),
            self_test: |_, _| Ok(()),
            network: update::Network::default,
            current: Version(0, 0, 1),
        },
    );
    (u, asked)
}

/// Ticks and polls for a while, or until something was found.
fn run(u: &mut Updater, ctx: &egui::Context, mode: UpdateMode) {
    for _ in 0..50 {
        u.tick(ctx, mode);
        u.poll(ctx);
        if matches!(u.stage, Stage::Available(_)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn checks_are_off_here() -> bool {
    std::env::var_os(update::NO_CHECK_ENV).is_some()
}

#[test]
fn nothing_goes_out_before_the_answer() {
    if checks_are_off_here() {
        return;
    }
    let s = Scratch::new("consent");
    let ctx = egui::Context::default();
    for mode in [UpdateMode::Notify, UpdateMode::Install] {
        let (mut u, asked) = updater(&s);
        run(&mut u, &ctx, mode);
        assert!(u.asking());
        assert_eq!(asked.load(Ordering::SeqCst), 0);
        // Nein: nothing, and not asked again in this run
        u.answer(&ctx, Answer::No);
        run(&mut u, &ctx, mode);
        assert!(!u.asking());
        assert_eq!(asked.load(Ordering::SeqCst), 0);
    }
    // never: no question either
    let (mut u, asked) = updater(&s);
    run(&mut u, &ctx, UpdateMode::Off);
    assert!(!u.asking());
    assert_eq!(asked.load(Ordering::SeqCst), 0);
    // Ja: this once, the choice not kept
    let (mut u, asked) = updater(&s);
    run(&mut u, &ctx, UpdateMode::Notify);
    u.answer(&ctx, Answer::Once);
    run(&mut u, &ctx, UpdateMode::Notify);
    assert!(matches!(u.stage, Stage::Available(_)), "{:?}", u.stage);
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    assert!(!u.always() && !u.asking());
    // Immer
    let (mut u, asked) = updater(&s);
    run(&mut u, &ctx, UpdateMode::Notify);
    u.answer(&ctx, Answer::Always);
    run(&mut u, &ctx, UpdateMode::Notify);
    assert!(u.always());
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    // asked by the user: no question, and the due one is done with
    let (mut u, asked) = updater(&s);
    u.check(&ctx);
    run(&mut u, &ctx, UpdateMode::Notify);
    assert!(!u.asking());
    assert_eq!(asked.load(Ordering::SeqCst), 1);
}

#[test]
fn only_a_choice_the_user_made_counts_as_one() {
    let s = Scratch::new("consent-settings");
    let p = s.0.join("settings.json");
    for (file, want) in [
        (r#"{}"#, ""),
        (r#"{"update_mode": "notify"}"#, ""),
        (r#"{"update_mode": "off"}"#, ""),
        (r#"{"update_mode": "install"}"#, "always"),
        (r#"{"update_mode": "auto"}"#, "always"),
        (
            r#"{"update_mode": "install", "update_consent": "ask"}"#,
            "ask",
        ),
        (r#"{"update_consent": "perhaps"}"#, ""),
    ] {
        std::fs::write(&p, file).unwrap();
        let (got, _) = settings::load(&p);
        assert_eq!(got.update_consent, want, "{file}");
    }
}

/// The window: the question in every language, in the smallest window with
/// nothing cut; "Immer" is saved.
#[test]
fn the_window_asks_and_keeps_immer() {
    if !support::gpu_available() || checks_are_off_here() {
        return;
    }
    let _g = LANG.lock().unwrap_or_else(|e| e.into_inner());
    let size = egui::vec2(640.0, 420.0);
    for (lang, immer) in [
        (Lang::De, "Immer"),
        (Lang::En, "Always"),
        (Lang::Pl, "Zawsze"),
        (Lang::Es, "Siempre"),
    ] {
        i18n::load(CATALOGS, lang);
        let s = Scratch::new(&format!("consent-window-{}", lang.code()));
        let (u, asked) = updater(&s);
        let mut opts = options(&s);
        opts.updates = true;
        let mut h = support::harness(opts, size);
        h.state_mut().set_updater(u);
        support::settle(&mut h);
        let shown = support::painted_texts(&mut h);
        assert!(shown.iter().any(|t| t == immer), "{lang:?}: {shown:?}");
        assert_eq!(asked.load(Ordering::SeqCst), 0, "{lang:?}");
        for c in h.state_mut().drawn() {
            if let egui::Shape::Text(t) = &c.shape
                && t.galley.text().contains("api.github.com")
            {
                let r = t.visual_bounding_rect();
                assert!(r.left() >= 0.0 && r.right() <= size.x, "{lang:?}: {r:?}");
            }
        }
        if let Ok(dir) = std::env::var("AFM_SHOTS")
            && let Ok(img) = h.render()
        {
            let _ = img.save(format!("{dir}/question-{}.png", lang.code()));
        }
        use egui_kittest::kittest::Queryable;
        h.get_by_label(immer).click();
        for _ in 0..4 {
            h.step();
        }
        assert_eq!(h.state().settings.update_consent, "always", "{lang:?}");
        let end = std::time::Instant::now() + Duration::from_secs(10);
        while asked.load(Ordering::SeqCst) == 0 && std::time::Instant::now() < end {
            h.step();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(asked.load(Ordering::SeqCst), 1, "{lang:?}");
    }
    i18n::load(CATALOGS, Lang::En);
}
