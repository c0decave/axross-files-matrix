//! The GPU's device lost - a driver reset, an external GPU taken away, a
//! hybrid laptop switching: nothing more can be drawn with it (the window
//! would stay black or frozen). The walk caches and the settings are
//! written, the program starts itself again on what the system offers now,
//! and this one ends; started again after a loss it does not start once
//! more (no loop), it says so and ends.

use super::*;

/// Set in the program started again (its window says why).
pub const RESTARTED: &str = "AXROSS_FILES_MATRIX_GPU_LOST";

/// Asks wgpu to say when `device` is lost: `flag` set, a frame asked for
/// (the window's thread handles it).
pub(super) fn watch(
    device: &eframe::wgpu::Device,
    flag: Arc<std::sync::atomic::AtomicBool>,
    ctx: egui::Context,
) {
    device.set_device_lost_callback(move |reason, message| {
        // (the program dropping its device as it ends: no loss)
        if matches!(reason, eframe::wgpu::DeviceLostReason::Destroyed) {
            return;
        }
        eprintln!(
            "axross-files-matrix: the GPU's device was lost ({reason:?}: {})",
            crate::wire::shown(&message, 300)
        );
        flag.store(true, std::sync::atomic::Ordering::Relaxed);
        ctx.request_repaint();
    });
}

/// Whether to start again after a loss: not when this program is itself
/// one started again after one.
pub fn restart_wanted(restarted: Option<&std::ffi::OsStr>) -> bool {
    restarted.is_none()
}

impl App {
    /// The device was lost: what is kept is written, the program starts
    /// again (once), this window closes.
    pub(super) fn gpu_lost(&mut self, ctx: &egui::Context) {
        self.save_all();
        let again = restart_wanted(std::env::var_os(RESTARTED).as_deref());
        if !again {
            eprintln!(
                "axross-files-matrix: the GPU was lost again just after a restart; not started once more"
            );
        } else if let Some(log) = &self.opts.restart_log {
            if let Ok(mut n) = log.lock() {
                *n += 1;
            }
        } else {
            let exe = std::env::current_exe().unwrap_or_else(|_| "axross-files-matrix".into());
            let mut command = std::process::Command::new(exe);
            command.args(std::env::args_os().skip(1));
            // (a start as anew: the GPU chosen again, none of this copy's
            // own marks)
            crate::offload::for_the_user(&mut command);
            command.env(RESTARTED, "1");
            match command.spawn() {
                Ok(_) => eprintln!("axross-files-matrix: started again on the GPU there is now"),
                Err(e) => eprintln!("axross-files-matrix: could not start again: {e}"),
            }
        }
        // (the new copy is up: this close asks nothing, an update or not)
        self.allow_quit = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Said once at the start of a program started again after a loss.
    pub(super) fn say_restarted_after_loss(&mut self) {
        if std::env::var_os(RESTARTED).is_some() {
            self.toast(
                "The GPU's device was lost (a driver reset, the GPU taken away): the program was started again"
                    .into(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loss_restarts_once_never_in_a_loop() {
        assert!(restart_wanted(None));
        assert!(!restart_wanted(Some(std::ffi::OsStr::new("1"))));
    }
}
