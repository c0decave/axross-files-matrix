//! The window's shell: the App in eframe's window - its start with eframe's
//! GPU (the city's renderer installed in egui's, the device watched for
//! loss), the frame eframe asks for (the bars, the panels, the view, the
//! windows, the overlay handed to the city's renderer), the end, and the
//! signals that close it. Everything else of the App - the islands, their
//! walks and layouts, the cache, the machine, the search, the inspector's
//! and the viewer's state - is the App's core, which needs no eframe
//! window: a headset drives the same core (src/app/headset.rs).

use super::*;

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, opts: StartOptions) -> App {
        let ctx = cc.egui_ctx.clone();
        let render_stats = cc.wgpu_render_state.as_ref().map(render::Renderer::install);
        let mut app = App::with_context(&ctx, opts, render_stats);
        app.render_state = cc.wgpu_render_state.clone();
        if let Some(rs) = &cc.wgpu_render_state {
            device_lost::watch(&rs.device, app.device_lost.clone(), ctx.clone());
        }
        app.say_restarted_after_loss();
        app
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        // (the GUI-stall watchdog's heartbeat: src/diag.rs)
        let _frame = crate::diag::heartbeat();
        let _phase = crate::diag::phase("ui");
        // (a font the checks let through that still fails while a glyph is
        // drawn: the frame is caught, the fonts found are dropped for the
        // built-in ones, said so, and the window goes on)
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.frame_ui(ui, frame)));
        if let Err(e) = r {
            if !self.fonts_ready {
                std::panic::resume_unwind(e);
            }
            self.drop_fonts(ui.ctx());
        }
    }

    /// Also while the window is minimised (`ui` is not called then): its
    /// close is held while an update is written.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // (the GUI-stall watchdog's heartbeat, also while minimised)
        let _frame = crate::diag::heartbeat();
        let _phase = crate::diag::phase("logic");
        self.hold_close(ctx);
    }

    fn on_exit(&mut self) {
        // (the window closes: the stall watchdog stops - src/diag.rs)
        crate::diag::gui_closed();
        self.save_all();
    }
}

impl App {
    /// The fonts found are given up for egui's own (a frame failed while
    /// they were in use).
    pub fn drop_fonts(&mut self, ctx: &egui::Context) {
        ctx.set_fonts(egui::FontDefinitions::default());
        self.fonts_ready = false;
        self.fonts_dropped = true;
        self.toast(t!("toast.font_failed"));
        eprintln!("axross-files-matrix: a font failed while drawing; the built-in fonts are used");
        ctx.request_repaint();
    }

    fn frame_ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        if std::mem::take(&mut self.test_font_failure) {
            // (the tests' stand-in for a glyph that fails while drawn)
            panic!("a font failed while drawing (test)");
        }
        let t0 = Instant::now();
        if self.device_lost.load(std::sync::atomic::Ordering::Relaxed) && !self.device_lost_handled
        {
            self.device_lost_handled = true;
            self.gpu_lost(ui.ctx());
        }
        if let Some(r) = ui.ctx().input(|i| i.viewport().inner_rect) {
            self.window_size = Some([r.width(), r.height()]);
        }
        let ctx = ui.ctx().clone();
        let (focused, hidden) = ctx.input(|i| {
            let v = i.viewport();
            let lost = i
                .events
                .iter()
                .any(|e| matches!(e, egui::Event::WindowFocused(false)));
            (
                i.focused && v.focused != Some(false) && !lost,
                v.minimized == Some(true) || v.occluded == Some(true),
            )
        });
        self.focused = focused;
        self.hidden = hidden;
        if let Some(sm) = &self.sampler {
            // (resting: the load is not worth a frame)
            let rest =
                hidden || !focused || self.settings.idle_fps == 0 || self.settings.reduce_motion;
            sm.quiet.store(rest, std::sync::atomic::Ordering::Relaxed);
        }
        if !focused && self.captured {
            // (another window has the keyboard: the mouse is let go)
            self.set_capture(&ctx, false);
        }
        self.pump(Duration::from_millis(6));
        if self.opts.settle_reads {
            self.settle_reads(Duration::from_secs(2));
        }
        // (before anything is drawn: a preview's texture never goes in the
        // middle of a frame that drew it)
        self.show_waiting_preview();
        // (a window asked open or closed before its turn)
        self.windows_in_turn(&ctx);
        // (another design: egui's colours with it - the window's drawing
        // cross-fades into them - and frames while its change runs)
        if self.visuals_key != self.theme.key {
            self.visuals_key = self.theme.key;
            ctx.set_visuals(theme::visuals(self.theme));
        }
        self.step_design();
        if self.design_blend() < 1.0 {
            ctx.request_repaint();
        }
        self.say_unsaved();
        let t_pump = t0.elapsed();
        self.step_search(Duration::from_millis(3));
        self.teleport_keys(&ctx);
        self.keys(&ctx);
        let mode = UpdateMode::from_key(&self.settings.update_mode).unwrap_or(UpdateMode::Notify);
        if self.opts.updates {
            if !self.asked_updates {
                self.asked_updates = true;
                self.note_asked(Asked::Updates);
            }
            self.updater
                .set_always(self.settings.update_consent == "always");
            self.updater.background(&ctx, mode);
        }
        // (what the check found - one is out, put in place, refused: said)
        if let Some(notice) = self.updater.take_notice() {
            self.toast(notice);
        }
        let t = self.theme;
        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(t.ground)
                    .inner_margin(egui::Margin::symmetric(8, 5)),
            )
            .show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(t.ground)
                    .inner_margin(egui::Margin::symmetric(8, 3)),
            )
            .show(ui, |ui| self.status_bar(ui));
        // (a strip of its own above the status bar: it covers nothing and
        // blocks nothing)
        if self.updater.asking() {
            egui::Panel::bottom("update-question")
                .frame(
                    egui::Frame::new()
                        .fill(t.surface)
                        .stroke((1.0, t.accent))
                        .inner_margin(egui::Margin::symmetric(8, 5)),
                )
                .show(ui, |ui| self.update_question(ui));
        }
        let full = ctx.content_rect();
        if self.selected.is_some() {
            let side = (full.width() * 0.4).clamp(200.0, 340.0);
            egui::Panel::right("inspect")
                .default_size(side)
                .max_size((full.width() * 0.6).max(220.0))
                .frame(
                    egui::Frame::new()
                        .fill(t.surface)
                        .inner_margin(egui::Margin::same(10)),
                )
                .show(ui, |ui| {
                    ui.set_min_width(side.min(260.0));
                    egui::ScrollArea::vertical()
                        .id_salt("inspect-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.inspect_panel(ui));
                });
        }
        let t_panels = t0.elapsed();
        // (no fill of its own where the city is drawn: the city lies under
        // everything egui draws, in one guarded frame)
        let central = if self.has_gpu {
            Color32::TRANSPARENT
        } else {
            Color32::BLACK
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(central))
            .show(ui, |ui| self.view(ui));
        let t_view = t0.elapsed();
        self.teleport_window(&ctx);
        self.sources_window(&ctx);
        self.settings_window(&ctx);
        self.vivid_dialog(&ctx);
        self.quit_dialog(&ctx);
        self.help_window(&ctx);
        self.ask_mode_window(&ctx);
        self.open_ask_window(&ctx);
        let mut mode = mode;
        if self.updater.window(&ctx, &mut mode) {
            self.settings.update_mode = mode.key().to_string();
            self.settings.update_consent = consent_key(self.updater.always()).into();
            let _ = self.save_settings();
        }
        // a window opened or closed, a view come or gone, anonymous mode
        // changed - however (a key, a click): what is shown cross-fades
        let state = self.ui_state_now();
        if state != self.ui_state {
            if self.ui_state != 0 {
                self.cross_fade();
            }
            self.ui_state = state;
        }
        // another file chosen: the inspector is laid out anew - its preview
        // and lines move at once; cross-faded as any other change (a click
        // or N picks at once still: nothing waits)
        if self.selected != self.faded_selected {
            self.faded_selected = self.selected;
            self.cross_fade();
        }
        // what egui drew: to the city's renderer, guarded with the city
        self.route_overlay(&ctx);
        // the adaptive level of detail: fewer boxes when frames are slow
        let work = t0.elapsed().as_secs_f32();
        if self.opts.frame_stats && work > 0.025 {
            // (a slow frame: where its time went)
            eprintln!(
                "slow frame {:.1} ms: pump {:.1}, bars and panels {:.1}, view {:.1}, windows {:.1}",
                work * 1000.0,
                t_pump.as_secs_f32() * 1000.0,
                (t_panels - t_pump).as_secs_f32() * 1000.0,
                (t_view - t_panels).as_secs_f32() * 1000.0,
                work * 1000.0 - t_view.as_secs_f32() * 1000.0
            );
        }
        self.times.push(work);
        // (only while the view moves: a still picture never changes its
        // detail - a district flipping between a block and its buildings
        // while one looks at it is a flicker)
        if !self.opts.fixed_lod && self.times.frames.len() >= 30 && self.view_moving() {
            let ms = self
                .opts
                .lod_frame_ms
                .unwrap_or_else(|| FrameTimes::mean_ms(&self.times.frames));
            if ms > 20.0 && self.last_frame_instances > 20_000 {
                self.lod.collapse = (self.lod.collapse * 1.04).min(0.2);
            } else if ms < 13.0 {
                self.lod.collapse = (self.lod.collapse * 0.99).max(0.02);
            }
        }
        if self.opts.frame_stats {
            let due = self
                .times
                .reported
                .is_none_or(|r| r.elapsed() >= Duration::from_secs(1));
            if due {
                self.times.reported = Some(Instant::now());
                let max_work = self.times.work.iter().copied().fold(0.0f32, f32::max) * 1000.0;
                eprintln!(
                    "frame {:.2} ms (p95 {:.2}), work {:.2} ms (max {max_work:.2}), {} boxes, lod {:.3}",
                    FrameTimes::mean_ms(&self.times.frames),
                    FrameTimes::p95_ms(&self.times.frames),
                    FrameTimes::mean_ms(&self.times.work),
                    self.last_frame_instances,
                    self.lod.collapse
                );
            }
            // (no repaint asked for here: the frames measured are the ones
            // the window draws anyway - an idle window stays idle)
        }
    }
}

/// Whether SIGTERM or SIGINT asked the program to end (its close then
/// asks nothing).
pub(crate) fn ended_by_signal() -> bool {
    #[cfg(unix)]
    return ASKED_TO_END.load(std::sync::atomic::Ordering::SeqCst);
    #[cfg(not(unix))]
    false
}

#[cfg(unix)]
static ASKED_TO_END: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn asked_to_end(_: libc::c_int) {
    // (asked a second time - the window not closing: ended at once)
    if ASKED_TO_END.swap(true, std::sync::atomic::Ordering::SeqCst) {
        // SAFETY: _exit is async-signal-safe
        unsafe { libc::_exit(130) };
    }
}

/// SIGTERM and SIGINT (a logout, `kill`, Ctrl+C in the terminal it runs in)
/// close the window as its close button does: the walk caches and the
/// settings written, not the process cut off. (As axross-amp does; the
/// program's own start, not the tests'.)
#[cfg(unix)]
pub fn close_on_signals(ctx: &egui::Context) {
    let handler = asked_to_end as extern "C" fn(libc::c_int) as libc::sighandler_t;
    // SAFETY: the handler only stores to an atomic (or _exits)
    unsafe {
        libc::signal(libc::SIGTERM, handler);
        libc::signal(libc::SIGINT, handler);
    }
    let ctx = ctx.clone();
    let _ = std::thread::Builder::new()
        .name("afm-signals".into())
        .spawn(move || {
            loop {
                std::thread::sleep(Duration::from_millis(100));
                if ASKED_TO_END.load(std::sync::atomic::Ordering::SeqCst) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    ctx.request_repaint();
                    // (asked again each second, should a frame not come)
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        });
}
