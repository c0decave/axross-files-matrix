//! The Updates window (*Options › Check for updates…*): the check, the
//! download with a plain bar, *Restart now* - the work on threads of its
//! own (src/update.rs), the window calm: no spinner, no blinking, the bar
//! fills and nothing else moves.

use crate::update::{self, Fetch, Install, Installed, Release, UpdateMode, Version, Web};
use egui::{RichText, Ui};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};

/// An updater's error as shown and logged: in anonymous mode only what
/// kind of trouble it is - its words name the folder the program is
/// installed in, the one it keeps a download in (a home folder).
fn shown(e: &str) -> String {
    crate::app::shown_reason(e)
}

#[derive(Clone, Debug)]
pub enum Stage {
    Idle,
    Checking,
    UpToDate(Version),
    Available(Release),
    Downloading(Version),
    Ready(Installed),
    /// *Restart now*: the new program started, its start watched.
    Restarting(Installed),
    /// Checked, but the program's folder cannot be written: the file there.
    Saved(PathBuf, Version),
    Failed(String),
}

enum Done {
    Checked(Result<Release, String>),
    /// A check in the background not made: offline, or a metered network.
    NotNow(String),
    Downloaded(Result<Result<Installed, (PathBuf, Version)>, String>),
    /// The new program's window is up (Ok), or it ended at its start and
    /// the old one was put back (Err: what happened).
    Restarted(Result<(), String>),
}

pub struct Updater {
    pub open: bool,
    pub stage: Stage,
    install: Install,
    rx: Option<Receiver<Done>>,
    cancel: Arc<AtomicBool>,
    done: Arc<AtomicU64>,
    total: Arc<AtomicU64>,
    /// The check at the start found something (for the status line).
    notice: Option<String>,
    quiet: bool,
    cleaned: bool,
    /// When this program started (the old one is removed only after it
    /// has run a while: [`update::KEEP_PREVIOUS_SECS`]), and whether its
    /// download leftovers were looked for.
    started: std::time::Instant,
    swept: bool,
    /// Where releases come from and how they are checked (tests: a fake
    /// GitHub, their own key and self-test).
    source: Source,
    /// The last check in the background (when, by the wall clock - a
    /// machine asleep keeps the day - and whether it could
    /// not be made), and whether what it finds is put in place by itself.
    last_check: Option<(std::time::SystemTime, bool)>,
    auto: bool,
    /// The mode as the last frame had it (a check's answer coming after
    /// *Off* was chosen does nothing).
    mode: UpdateMode,
    /// Why what is found is not put in place by itself though that is
    /// chosen (the program's folder cannot be written).
    not_by_itself: Option<String>,
    /// Frames seen (the first start's watch ends after the first).
    frames: u32,
    /// The new program's window is up: this one closes.
    close: bool,
    /// ... and nothing is left to watch: its close is no question.
    handed_over: bool,
    /// The program in place was replaced while this one ran (said once).
    replaced: bool,
    /// The user said "Immer": the automatic checks need no question.
    always: bool,
    /// "Ja": the next automatic check is allowed, this one only.
    once: bool,
    /// "Nein": no automatic check and no question until the next start.
    declined: bool,
    /// A check is due and the user has not been asked yet.
    question: bool,
}

/// What the user answers to "may it ask GitHub?".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Immer: from now on without asking (saved).
    Always,
    /// Ja: this time.
    Once,
    /// Nein: not now.
    No,
}

impl Default for Updater {
    fn default() -> Self {
        Updater::new(Install::current())
    }
}

/// Where releases come from, how they are checked, what the network is.
#[derive(Clone)]
pub struct Source {
    pub web: Arc<dyn Fetch>,
    pub keys: Vec<[u8; 32]>,
    pub cache: PathBuf,
    pub self_test: fn(&std::path::Path, Version) -> Result<(), String>,
    pub network: fn() -> update::Network,
    /// The version running (tests: an older one).
    pub current: Version,
}

impl Default for Source {
    fn default() -> Self {
        Source {
            web: Arc::new(Web::default()),
            keys: update::TRUSTED_KEYS.to_vec(),
            cache: update::cache_dir(),
            self_test: update::self_test,
            network: update::network,
            current: Version::current(),
        }
    }
}

impl Updater {
    pub fn new(install: Install) -> Updater {
        Updater::with_source(install, Source::default())
    }

    pub fn with_source(install: Install, source: Source) -> Updater {
        Updater {
            open: false,
            stage: Stage::Idle,
            install,
            rx: None,
            cancel: Arc::new(AtomicBool::new(false)),
            done: Arc::new(AtomicU64::new(0)),
            total: Arc::new(AtomicU64::new(0)),
            notice: None,
            quiet: false,
            cleaned: false,
            started: std::time::Instant::now(),
            swept: false,
            close: false,
            handed_over: false,
            source,
            last_check: None,
            auto: false,
            mode: UpdateMode::Off,
            not_by_itself: None,
            frames: 0,
            replaced: false,
            always: false,
            once: false,
            declined: false,
            question: false,
        }
    }

    /// Whether the automatic checks may run without asking (the setting
    /// "Immer"; without it each is asked for first).
    pub fn set_always(&mut self, always: bool) {
        self.always = always;
        if always {
            self.question = false;
        }
    }

    pub fn always(&self) -> bool {
        self.always
    }

    /// Whether the question is to be shown: an automatic check is due and
    /// nothing goes out before [`Updater::answer`].
    pub fn asking(&self) -> bool {
        self.question
    }

    pub fn answer(&mut self, ctx: &egui::Context, answer: Answer) {
        self.question = false;
        match answer {
            Answer::Always => self.always = true,
            Answer::Once => self.once = true,
            Answer::No => {
                self.declined = true;
                log::info!("network: update check refused by the user, nothing sent");
            }
        }
        ctx.request_repaint();
    }

    /// The checks in the background, as `mode` asks (each frame): at the
    /// start, then every [`update::CHECK_EVERY`] - on a thread of its own,
    /// never on an offline or metered network, never a restart (the
    /// window and the flight go on as they are). AXROSS_FILES_MATRIX_NO_UPDATE_CHECK
    /// turns them off.
    pub fn tick(&mut self, ctx: &egui::Context, mode: UpdateMode) {
        self.mode = mode;
        self.question = false;
        // (no usable release key pinned: nothing could be verified - no
        // check; a weak key is none - update::weak_key)
        if !update::usable_key(&self.source.keys) {
            return;
        }
        // (by themselves no more: a download of theirs under way stops)
        if mode != UpdateMode::Install && self.quiet && matches!(self.stage, Stage::Downloading(_))
        {
            self.cancel.store(true, Ordering::Relaxed);
        }
        let env = std::env::var(update::NO_CHECK_ENV).ok();
        if mode == UpdateMode::Off
            || !update::start_check_allowed(true, env.as_deref())
            || !self.install.can_update()
        {
            return;
        }
        let since = self
            .last_check
            .map(|(at, _)| at.elapsed().unwrap_or(std::time::Duration::MAX));
        let failed = self.last_check.is_some_and(|(_, f)| f);
        if self.busy() || matches!(self.stage, Stage::Ready(_) | Stage::Saved(..)) {
            return;
        }
        if !update::check_due(since, failed) {
            // (an idle window wakes for the next one)
            let every = if failed {
                update::CHECK_AGAIN
            } else {
                update::CHECK_EVERY
            };
            ctx.request_repaint_after(every.saturating_sub(since.unwrap_or_default()));
            return;
        }
        // (nothing goes out before the answer)
        if !self.always && !self.once && !self.install.replaced() {
            self.question = !self.declined;
            return;
        }
        self.last_check = Some((std::time::SystemTime::now(), false));
        // (another copy - a second one, --new-instance - put the new
        // program in place: downloaded in full and refused every day after,
        // "changed since this program started")
        if self.install.replaced() {
            if !std::mem::replace(&mut self.replaced, true) {
                crate::ensure_catalogs();
                self.notice = Some(t!("update.replaced"));
            }
            return;
        }
        self.once = false;
        log::info!("network: automatic update check, host api.github.com");
        self.quiet = true;
        // (by themselves only where the program's folder can be written:
        // else downloaded at every start and never put in place - said)
        self.not_by_itself = None;
        if mode == UpdateMode::Install {
            self.not_by_itself = self.install.unwritable();
        }
        self.auto = mode == UpdateMode::Install && self.not_by_itself.is_none();
        self.stage = Stage::Checking;
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let (ctx, source) = (ctx.clone(), self.source.clone());
        std::thread::spawn(move || {
            let net = (source.network)();
            let done = if update::network_allows(net) {
                Done::Checked(update::latest(&*source.web))
            } else {
                Done::NotNow(if net.offline == Some(true) {
                    "offline".into()
                } else {
                    "a metered network".into()
                })
            };
            let _ = tx.send(done);
            ctx.request_repaint();
        });
    }

    /// Whether this window is to close (*Restart now*'s new program up):
    /// never by itself (tests).
    #[doc(hidden)]
    pub fn closing(&self) -> bool {
        self.close
    }

    /// What quitting now would cut off - the window's close (Quit, Ctrl+Q,
    /// its close button) asks first: a download asked for in the Updates
    /// window, its progress shown there, or the new program's start still
    /// watched after *Restart now*. None otherwise: a download in the
    /// background by itself is no question (it comes again at the next
    /// start; putting it in place is one rename on Linux and macOS, two on
    /// Windows - the old one aside first, a moment's work).
    pub fn quit_cuts_off(&self) -> Option<String> {
        match self.stage {
            _ if self.handed_over => None,
            Stage::Downloading(_) if !self.quiet => Some(t!("update.quit.downloading")),
            Stage::Restarting(_) => Some(t!("update.quit.restarting")),
            _ => None,
        }
    }

    /// A download asked for in the Updates window under way (tests: the
    /// question before quitting).
    #[doc(hidden)]
    pub fn pretend_downloading(&mut self) {
        self.quiet = false;
        self.stage = Stage::Downloading(Version::current());
    }

    /// The new version's start watched after *Restart now* (tests).
    #[doc(hidden)]
    pub fn pretend_restarting(&mut self) {
        let here = std::env::temp_dir().join("axross-files-matrix-restart-test");
        self.stage = Stage::Restarting(Installed {
            path: here.clone(),
            previous: here,
            sha256: [0; 32],
            version: Version::current(),
        });
    }

    /// Nothing under way (tests: an update's work over).
    #[doc(hidden)]
    pub fn pretend_idle(&mut self) {
        self.stage = Stage::Idle;
    }

    /// What the start check found, once.
    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }

    fn busy(&self) -> bool {
        matches!(
            self.stage,
            Stage::Checking | Stage::Downloading(_) | Stage::Restarting(_)
        )
    }

    pub fn check(&mut self, ctx: &egui::Context) {
        // (no usable release key pinned - none, or only weak ones,
        // update::weak_key: nothing could be verified, nothing is fetched)
        if self.busy() || !update::usable_key(&self.source.keys) {
            return;
        }
        // (asked by the user: never a question, and what was due is done)
        self.last_check = Some((std::time::SystemTime::now(), false));
        self.question = false;
        log::info!("network: update check asked for by the user, host api.github.com");
        self.stage = Stage::Checking;
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let (ctx, web) = (ctx.clone(), self.source.web.clone());
        std::thread::spawn(move || {
            let _ = tx.send(Done::Checked(update::latest(&*web)));
            ctx.request_repaint();
        });
    }

    fn download(&mut self, ctx: &egui::Context, release: Release) {
        self.stage = Stage::Downloading(release.version);
        self.cancel.store(false, Ordering::Relaxed);
        self.done.store(0, Ordering::Relaxed);
        self.total.store(0, Ordering::Relaxed);
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let (install, cancel, done, total, source) = (
            self.install.clone(),
            self.cancel.clone(),
            self.done.clone(),
            self.total.clone(),
            self.source.clone(),
        );
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut last = 0u64;
            let result = update::download(
                &release,
                &install,
                source.current,
                &*source.web,
                &source.keys,
                &source.cache,
                &mut |d, t| {
                    done.store(d, Ordering::Relaxed);
                    total.store(t, Ordering::Relaxed);
                    // (a repaint per half per cent at most: the bar fills calmly)
                    if t > 0 && (d - last) * 200 >= t {
                        last = d;
                        ctx.request_repaint();
                    }
                },
                &cancel,
            )
            .and_then(|got| {
                if got.in_place {
                    update::install(&got, source.self_test).map(|installed| {
                        // (its first start watched, whenever it comes)
                        update::mark_first_start(&installed);
                        Ok(installed)
                    })
                } else {
                    Ok(Err((got.path, got.version)))
                }
            });
            let _ = tx.send(Done::Downloaded(result));
            ctx.request_repaint();
        });
    }

    /// *Restart now*: the new program started, its start watched on a
    /// thread; ended at its start, the old one is put back (and this one,
    /// still running, says so).
    fn restart(&mut self, ctx: &egui::Context, installed: Installed) {
        self.stage = Stage::Restarting(installed.clone());
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = update::restart(
                &installed.path,
                &installed.sha256,
                std::time::Duration::from_secs(10),
            )
            .map_err(|why| match update::roll_back(&installed) {
                Ok(()) => t!(
                    "update.rolled_back",
                    why = why.to_string(),
                    version = Version::current().to_string()
                ),
                Err(e) => t!(
                    "update.not_rolled_back",
                    why = why.to_string(),
                    reason = e.to_string(),
                    path = crate::anon::path(installed.previous.as_os_str())
                ),
            });
            let _ = tx.send(Done::Restarted(result));
            ctx.request_repaint();
        });
    }

    /// What the threads said.
    pub fn poll(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.rx else { return };
        let Ok(done) = rx.try_recv() else { return };
        self.rx = None;
        let quiet = std::mem::take(&mut self.quiet);
        let auto = std::mem::take(&mut self.auto);
        self.stage = match done {
            Done::NotNow(why) => {
                self.last_check = Some((std::time::SystemTime::now(), true));
                eprintln!(
                    "axross-files-matrix: the update check waits ({})",
                    shown(&why)
                );
                Stage::Idle
            }
            // (Off chosen while it was asked: nothing more)
            Done::Checked(_) if quiet && self.mode == UpdateMode::Off => Stage::Idle,
            Done::Checked(Ok(release)) if release.version > self.source.current => {
                // (one that did not start here before: never put in place
                // by itself again)
                let refused = update::refused(&self.install.target).contains(&release.version);
                if quiet && auto && self.mode == UpdateMode::Install && !refused {
                    // (put in place by itself: checked, run once, renamed -
                    // and nothing restarted)
                    self.download(ctx, release);
                    self.quiet = true;
                    return;
                }
                if quiet {
                    let v = release.version;
                    self.notice = Some(if refused {
                        t!("update.notice.refused", version = v.to_string())
                    } else if let Some(why) = self
                        .not_by_itself
                        .as_ref()
                        .filter(|_| self.mode == UpdateMode::Install)
                    {
                        t!(
                            "update.notice.not_by_itself",
                            version = v.to_string(),
                            why = shown(why)
                        )
                    } else {
                        t!("update.notice.out", version = v.to_string())
                    });
                }
                Stage::Available(release)
            }
            Done::Checked(Ok(release)) => Stage::UpToDate(release.version),
            Done::Checked(Err(e)) if quiet => {
                self.last_check = Some((std::time::SystemTime::now(), true));
                eprintln!(
                    "axross-files-matrix: the update check failed: {}",
                    shown(&e)
                );
                Stage::Idle
            }
            Done::Checked(Err(e)) => Stage::Failed(e),
            Done::Downloaded(Ok(Ok(installed))) => {
                // (the old program now is this one: kept until the new runs)
                self.cleaned = true;
                if quiet {
                    self.notice = Some(t!(
                        "update.notice.installed",
                        version = installed.version.to_string()
                    ));
                }
                Stage::Ready(installed)
            }
            Done::Downloaded(Err(e)) if quiet => {
                eprintln!(
                    "axross-files-matrix: the update was not installed: {}",
                    shown(&e)
                );
                self.notice = Some(t!("update.notice.failed", reason = shown(&e)));
                Stage::Failed(e)
            }
            Done::Restarted(Ok(())) => {
                self.close = true;
                self.handed_over = true;
                return;
            }
            Done::Restarted(Err(e)) => Stage::Failed(e),
            Done::Downloaded(Ok(Err((path, version)))) => {
                if quiet {
                    self.notice = Some(t!(
                        "update.notice.kept",
                        version = version.to_string(),
                        path = crate::anon::path(path.as_os_str())
                    ));
                }
                Stage::Saved(path, version)
            }
            Done::Downloaded(Err(e)) => Stage::Failed(e),
        };
    }

    /// The menu's entries; true when the setting changed.
    pub fn menu(&mut self, ui: &mut Ui, mode: &mut UpdateMode) -> bool {
        if ui.button(t!("settings.updates.check")).clicked() {
            self.open = true;
            if !self.busy() && self.install.can_update() {
                self.check(ui.ctx());
            }
            ui.close();
        }
        let changed = mode_choice(ui, mode, &mut self.always);
        if changed {
            // (a new setting: looked for at once)
            self.last_check = None;
        }
        changed
    }

    /// The work in the background, each frame - from the window's logic,
    /// which runs also while it is minimised or hidden (from its drawing, a
    /// program left minimised would never look): the checks as
    /// `mode` asks, the leftovers swept, the old program let go, what the
    /// threads said.
    pub fn background(&mut self, ctx: &egui::Context, mode: UpdateMode) {
        self.frames = self.frames.saturating_add(1);
        if self.frames == 2 && self.install.can_update() {
            // (the first frame drawn: a first start, watched, went well)
            update::first_start_done(&self.install.target);
        }
        self.tick(ctx, mode);
        if !self.swept {
            self.swept = true;
            // (only an old program there at the start is this one's to
            // remove: not the one an update made of this one meanwhile)
            self.cleaned = !update::previous_of(&self.install.target).exists();
            if self.install.can_update() {
                if let Some(folder) = self.install.target.parent() {
                    update::cleanup_downloads(folder);
                }
                update::cleanup_downloads(&update::cache_dir());
            }
        }
        if !self.cleaned {
            // (this program has run a while - not only drawn a frame: the
            // one it replaced may go; until then it is there to be put back)
            let ran = self.started.elapsed().as_secs();
            if ran >= update::KEEP_PREVIOUS_SECS {
                self.cleaned = true;
                if self.install.can_update() {
                    update::cleanup_previous(&self.install.target);
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs(
                    update::KEEP_PREVIOUS_SECS - ran,
                ));
            }
        }
        self.poll(ctx);
        if std::mem::take(&mut self.close) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// The window; true when the setting changed.
    pub fn window(&mut self, ctx: &egui::Context, mode: &mut UpdateMode) -> bool {
        if !self.open {
            return false;
        }
        let mut open = true;
        let mut changed = false;
        egui::Window::new(t!("update.title"))
            .id(egui::Id::unique("afm-win-updates"))
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_max_width(420.0);
                ui.label(t!(
                    "update.this_is",
                    version = Version::current().to_string()
                ));
                if let Some(why) = self.install.why_not() {
                    ui.label(t!("update.not_here", why = shown(&why)));
                    ui.hyperlink_to(t!("update.releases"), update::RELEASES_PAGE);
                    return;
                }
                if !update::usable_key(&self.source.keys) {
                    // (no usable release key is pinned - none, or only weak
                    // ones: nothing could be verified, so nothing is fetched)
                    ui.label(t!("update.no_key"));
                    ui.hyperlink_to(t!("update.releases"), update::RELEASES_PAGE);
                    return;
                }
                ui.add_space(6.0);
                self.stage_ui(ui);
                ui.add_space(6.0);
                changed = mode_choice(ui, mode, &mut self.always);
            });
        if changed {
            // (a new setting: looked for at once - as from the menu)
            self.last_check = None;
        }
        if !open {
            self.open = false;
            // (a download asked for here stops with its window; one by
            // itself goes on)
            if matches!(self.stage, Stage::Downloading(_)) && !self.quiet {
                self.cancel.store(true, Ordering::Relaxed);
            }
        }
        changed
    }

    fn stage_ui(&mut self, ui: &mut Ui) {
        match self.stage.clone() {
            Stage::Idle | Stage::Failed(_) | Stage::UpToDate(_) => {
                match &self.stage {
                    Stage::UpToDate(v) => {
                        ui.label(t!("update.latest", version = v.to_string()));
                    }
                    Stage::Failed(e) => {
                        ui.label(RichText::new(t!("update.failed", reason = shown(e))).strong());
                        ui.label(t!("update.as_it_was"));
                    }
                    _ => {}
                }
                if ui.button(t!("update.check_now")).clicked() {
                    self.check(ui.ctx());
                }
            }
            Stage::Checking => {
                ui.label(t!("update.asking"));
            }
            Stage::Available(release) => {
                ui.label(
                    RichText::new(t!("update.is_out", version = release.version.to_string()))
                        .strong(),
                );
                if !release.notes.is_empty() {
                    egui::ScrollArea::vertical()
                        .max_height(160.0)
                        .show(ui, |ui| ui.label(&release.notes));
                }
                ui.label(t!("update.explain"));
                ui.horizontal(|ui| {
                    if ui.button(t!("update.download")).clicked() {
                        self.download(ui.ctx(), release.clone());
                    }
                    ui.hyperlink_to(t!("update.release_page"), release.page());
                });
            }
            Stage::Downloading(version) => {
                let (done, total) = (
                    self.done.load(Ordering::Relaxed),
                    self.total.load(Ordering::Relaxed),
                );
                ui.label(t!("update.downloading", version = version.to_string()));
                let part = if total > 0 {
                    done as f32 / total as f32
                } else {
                    0.0
                };
                ui.add(egui::ProgressBar::new(part).text(t!(
                    "update.progress",
                    done = done >> 20,
                    total = total >> 20
                )));
                if ui.button(t!("ask.cancel")).clicked() {
                    self.cancel.store(true, Ordering::Relaxed);
                }
            }
            Stage::Ready(installed) => {
                ui.label(t!(
                    "update.in_place",
                    version = installed.version.to_string()
                ));
                ui.label(t!(
                    "update.old_kept",
                    previous = installed
                        .previous
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    path = crate::anon::path(installed.path.as_os_str())
                ));
                if ui.button(t!("update.restart")).clicked() {
                    self.restart(ui.ctx(), installed.clone());
                }
            }
            Stage::Restarting(installed) => {
                ui.label(t!(
                    "update.starting",
                    version = installed.version.to_string()
                ));
            }
            Stage::Saved(path, version) => {
                ui.label(t!(
                    "update.saved",
                    version = version.to_string(),
                    path = crate::anon::path(path.as_os_str())
                ));
            }
        }
    }
}

/// The setting: whether the automatic check (at the start, then once a
/// day) asks first, runs by itself or never, and what is done with a
/// release that is out. True when something changed.
pub(crate) fn mode_choice(ui: &mut Ui, mode: &mut UpdateMode, always: &mut bool) -> bool {
    let before = (*mode, *always);
    ui.label(t!("update.consent.title"));
    let off = *mode == UpdateMode::Off;
    if ui
        .radio(!off && !*always, t!("update.consent.ask"))
        .clicked()
    {
        *always = false;
        if off {
            *mode = UpdateMode::Notify;
        }
    }
    if ui
        .radio(!off && *always, t!("update.consent.always"))
        .clicked()
    {
        *always = true;
        if off {
            *mode = UpdateMode::Notify;
        }
    }
    if ui
        .radio(off, t!("update.consent.never"))
        .on_hover_text(t!("update.mode.off.tip"))
        .clicked()
    {
        *mode = UpdateMode::Off;
        *always = false;
    }
    if *mode != UpdateMode::Off {
        ui.label(t!("update.mode.title"));
        for m in [UpdateMode::Notify, UpdateMode::Install] {
            let tip = match m {
                UpdateMode::Install => t!("update.mode.install.tip"),
                _ => t!("update.mode.notify.tip"),
            };
            if ui.radio(*mode == m, m.label()).on_hover_text(tip).clicked() {
                *mode = m;
            }
        }
    }
    before != (*mode, *always)
}

#[cfg(test)]
mod anonymous_tests {
    /// Every path the update window or its notices show (where the
    /// program is installed, where the old one or a new one is kept)
    /// goes through anonymous mode's path (it may name a home folder):
    /// none is shown by its `display()`.
    #[test]
    fn no_path_is_shown_but_through_anonymous_mode() {
        let src = include_str!("update_ui.rs");
        let code = &src[..src.find("#[cfg(test)]").unwrap_or(src.len())];
        assert!(!code.contains(".display()"), "a path shown as it is");
        assert!(code.matches("crate::anon::path(").count() >= 4);
        // (and every error said or logged through `shown`: an error names
        // the folders too)
        for line in code.lines().filter(|l| l.contains("eprintln!")) {
            assert!(!line.contains("{e}") && !line.contains("{why}"), "{line}");
        }
        assert!(!code.contains("failed: {e}") && !code.contains("installed: {e}"));
    }
}

#[cfg(test)]
mod quit_tests {
    use super::*;

    /// *Restart now*'s new program up: its own close of this window is no
    /// question (review of quit-menu, M3) - and before it, the watch is.
    #[test]
    fn the_restart_handed_over_cuts_nothing_off() {
        let ctx = egui::Context::default();
        let mut u = Updater::default();
        u.pretend_restarting();
        assert!(u.quit_cuts_off().is_some(), "the watched start asks first");
        let (tx, rx) = channel();
        u.rx = Some(rx);
        tx.send(Done::Restarted(Ok(()))).unwrap();
        u.poll(&ctx);
        assert!(u.closing(), "the window is to close");
        assert!(u.quit_cuts_off().is_none(), "its close was held");
    }
}
