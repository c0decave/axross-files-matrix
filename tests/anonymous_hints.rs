//! Anonymous mode, the program's own words that carry the machine: the
//! line about a better graphics API (it named the GPU model), the note
//! on two GPUs (the vendors, the driver) and the updater's errors (the
//! folder the program is installed in: a home folder). (Its own process:
//! the mode is the program's.)

use axross_files_matrix::anon::{self, Style};
use axross_files_matrix::update::{self, UpdateMode, Version};
use axross_files_matrix::update_ui::{Source, Stage, Updater};
use eframe::wgpu;
use std::sync::Arc;

const CANARY: &str = "CANARY";

fn texts(ctx: &egui::Context, ui: impl FnMut(&egui::Context)) -> Vec<String> {
    let mut ui = ui;
    let mut out = Vec::new();
    // (a window shows from its second frame)
    for _ in 0..3 {
        let mut o = ctx.run_pass(egui::RawInput::default(), &mut ui);
        o.textures_delta.clear();
        out.clear();
        fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        for c in &o.shapes {
            walk(&c.shape, &mut out);
        }
    }
    out
}

struct NoWeb;
impl update::Fetch for NoWeb {
    fn get(&self, _: &str) -> Result<update::Reply, String> {
        Err("offline".into())
    }
}

#[test]
fn the_machine_is_not_in_the_programs_own_words() {
    anon::set(Style::Replace, None);
    // the better API: named by its API alone
    let mut gl = wgpu::AdapterInfo::new(wgpu::DeviceType::IntegratedGpu, wgpu::Backend::Gl);
    gl.name = "Mesa Intel Graphics".into();
    let mut vk = wgpu::AdapterInfo::new(wgpu::DeviceType::DiscreteGpu, wgpu::Backend::Vulkan);
    vk.name = format!("{CANARY} GeForce RTX 9000");
    let hint =
        axross_files_matrix::gpu::better_backend(&[gl.clone(), vk.clone()], &Some(gl.clone()))
            .unwrap();
    assert!(!hint.contains(CANARY), "{hint}");
    assert!(hint.contains("Vulkan"), "still says what to do: {hint}");
    anon::set(Style::Off, None);
    let named = axross_files_matrix::gpu::better_backend(&[gl.clone(), vk], &Some(gl)).unwrap();
    assert!(named.contains(CANARY), "named again when off: {named}");
    anon::set(Style::Replace, None);
    // the note on two GPUs
    let _ = axross_files_matrix::offload::NOTE.set(Some(format!(
        "Dedicated GPU found (NVIDIA, driver {CANARY}-nouveau): asked for through DRI_PRIME"
    )));
    let note = axross_files_matrix::offload::shown_note().unwrap_or_default();
    assert!(!note.contains(CANARY) && !note.contains("NVIDIA"), "{note}");
    anon::set(Style::Off, None);
    assert!(
        axross_files_matrix::offload::shown_note()
            .unwrap_or_default()
            .contains(CANARY),
        "said in full when off"
    );
    anon::set(Style::Replace, None);
    // the updater's errors: the folder it is installed in
    let home = std::env::temp_dir().join(format!("{CANARY}-home-{}", std::process::id()));
    let install = update::detect(
        "linux",
        "x86_64",
        &home.join("bin/axross-files-matrix"),
        None,
        None,
    );
    assert!(install.can_update(), "{install:?}");
    let mut u = Updater::with_source(
        install,
        Source {
            web: Arc::new(NoWeb),
            keys: vec![[1u8; 32]],
            cache: home.join("cache"),
            self_test: |_, _| Ok(()),
            network: update::Network::default,
            current: Version::current(),
        },
    );
    u.open = true;
    u.stage = Stage::Failed(format!(
        "{}: permission denied (os error 13)",
        home.join("bin/axross-files-matrix.new").display()
    ));
    axross_files_matrix::ensure_catalogs();
    let ctx = egui::Context::default();
    let shown = texts(&ctx, |ctx| {
        let mut mode = UpdateMode::Notify;
        u.window(ctx, &mut mode);
    });
    assert!(
        shown.iter().any(|t| t.contains("update failed")),
        "the failure is said: {shown:?}"
    );
    let leaked: Vec<&String> = shown.iter().filter(|t| t.contains(CANARY)).collect();
    assert!(leaked.is_empty(), "the install folder shown: {leaked:?}");
}
