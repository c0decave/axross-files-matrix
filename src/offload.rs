//! A laptop with two GPUs (Optimus, PRIME): the integrated one draws the
//! desktop, the dedicated one sleeps - and an OpenGL or EGL program sees
//! only the first. When the setting prefers the dedicated GPU and one is
//! there, the program asks for it the way the drivers want to be asked -
//! PRIME render offload - before any graphics start: NVIDIA's own driver
//! with `__NV_PRIME_RENDER_OFFLOAD=1` (and its GLX, EGL and Vulkan vendor),
//! a Mesa driver (nouveau, amdgpu, radeon) with `DRI_PRIME=1`. Variables
//! the user set already are left as they are. If the window cannot be
//! made that way, it is made again without them (see `main`).
//!
//! The decision is a pure function of what /sys, /proc and the vendor
//! files say ([`System`]) and the environment ([`decide`]).

use std::path::{Path, PathBuf};

/// A GPU as /sys/class/drm tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gpu {
    /// The PCI vendor (0x8086 Intel, 0x10de NVIDIA, 0x1002 AMD).
    pub vendor: u32,
    /// The kernel driver (i915, xe, nvidia, nouveau, amdgpu, radeon, ...).
    pub driver: String,
    /// It draws the boot screen (the integrated one, on a laptop).
    pub boot_vga: bool,
    /// Its own memory, where the driver tells it (amdgpu's
    /// `mem_info_vram_total`): an APU's is a small carve-out of the
    /// system's, a discrete card's its own gigabytes.
    pub vram: Option<u64>,
}

impl Gpu {
    pub fn vendor_name(&self) -> &'static str {
        match self.vendor {
            0x8086 => "Intel",
            0x10de => "NVIDIA",
            0x1002 => "AMD",
            0x1af4 | 0x1234 | 0x15ad => "a virtual GPU",
            _ => "a GPU",
        }
    }
}

/// What the machine has.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct System {
    pub gpus: Vec<Gpu>,
    /// NVIDIA's own driver is loaded (/proc/driver/nvidia).
    pub nvidia_driver: bool,
    /// NVIDIA's EGL vendor file (glvnd), if there is one.
    pub nvidia_egl: Option<PathBuf>,
    /// A Vulkan loader is installed (libvulkan).
    pub vulkan_loader: bool,
    /// The session is Wayland's (EGL) rather than X11's (GLX).
    pub wayland: bool,
}

/// Reads the machine (Linux; elsewhere nothing: Windows and macOS choose
/// the GPU themselves).
pub fn system() -> System {
    if !cfg!(target_os = "linux") {
        return System::default();
    }
    system_at(Path::new("/"))
}

/// [`system`] under `root` (the tests' fixture trees).
pub fn system_at(root: &Path) -> System {
    let drm = root.join("sys/class/drm");
    let mut gpus = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&drm) {
        let mut names: Vec<String> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            // (card0, card1 - not their connectors, card0-HDMI-A-1)
            .filter(|n| n.starts_with("card") && n[4..].chars().all(|c| c.is_ascii_digit()))
            .collect();
        names.sort();
        for n in names {
            let dev = drm.join(&n).join("device");
            let read = |f: &str| std::fs::read_to_string(dev.join(f)).unwrap_or_default();
            let vendor = u32::from_str_radix(read("vendor").trim().trim_start_matches("0x"), 16)
                .unwrap_or(0);
            let driver = std::fs::read_link(dev.join("driver"))
                .ok()
                .and_then(|p| p.file_name().map(|f| f.to_string_lossy().into_owned()))
                .unwrap_or_default();
            let boot_vga = read("boot_vga").trim() == "1";
            let vram = read("mem_info_vram_total").trim().parse::<u64>().ok();
            if vendor != 0 {
                gpus.push(Gpu {
                    vendor,
                    driver,
                    boot_vga,
                    vram,
                });
            }
        }
    }
    let nvidia_egl = [
        "usr/share/glvnd/egl_vendor.d/10_nvidia.json",
        "etc/glvnd/egl_vendor.d/10_nvidia.json",
    ]
    .iter()
    .map(|p| root.join(p))
    .find(|p| p.exists());
    let vulkan_loader = [
        "usr/lib/x86_64-linux-gnu/libvulkan.so.1",
        "usr/lib64/libvulkan.so.1",
        "usr/lib/libvulkan.so.1",
        "usr/lib/aarch64-linux-gnu/libvulkan.so.1",
    ]
    .iter()
    .any(|p| root.join(p).exists());
    System {
        gpus,
        nvidia_driver: root.join("proc/driver/nvidia/version").exists(),
        nvidia_egl,
        vulkan_loader,
        wayland: false,
    }
}

/// What to do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Decision {
    /// Variables to set before the graphics start (none: nothing to do).
    pub set: Vec<(&'static str, String)>,
    /// What is said (the help window, `--adapters`).
    pub note: Option<String>,
}

/// The offload variables a user may have set already (then they stand).
const OURS: [&str; 5] = [
    "__NV_PRIME_RENDER_OFFLOAD",
    "__GLX_VENDOR_LIBRARY_NAME",
    "__EGL_VENDOR_LIBRARY_FILENAMES",
    "__VK_LAYER_NV_optimus",
    "DRI_PRIME",
];

/// Set beside the offload variables by the program itself: a process
/// started from it (the copy that goes to the background, a start again)
/// knows they are the program's, not the user's - and keeps its way back
/// to the integrated GPU.
pub const MARK: &str = "AXROSS_FILES_MATRIX_OFFLOAD";

/// The decision: `dedicated` whether the setting prefers the dedicated GPU,
/// `env(name)` the environment.
pub fn decide(sys: &System, dedicated: bool, env: &dyn Fn(&str) -> Option<String>) -> Decision {
    // (the boot GPU draws the screen: offload only away from an
    // integrated one - an Intel GPU, or an AMD APU beside an NVIDIA card;
    // a discrete card drawing the screen with the processor's GPU still
    // on is left alone)
    let Some(boot) = sys.gpus.iter().find(|g| g.boot_vga) else {
        return Decision::default();
    };
    let other = sys
        .gpus
        .iter()
        .find(|g| *g != boot && matches!(g.vendor, 0x10de | 0x1002 | 0x8086));
    let Some(dgpu) = other else {
        // (one GPU, a virtual one, or none told: nothing to choose)
        return Decision::default();
    };
    let igpu = boot;
    // (an AMD APU beside an AMD card - both amdgpu - is told by its memory:
    // a carve-out smaller than the card's own)
    let amd_apu = boot.vendor == 0x1002
        && dgpu.vendor == 0x1002
        && matches!((boot.vram, dgpu.vram), (Some(a), Some(b)) if a < b);
    let boot_integrated =
        boot.vendor == 0x8086 || (boot.vendor == 0x1002 && dgpu.vendor == 0x10de) || amd_apu;
    if !boot_integrated {
        return Decision {
            set: Vec::new(),
            note: Some({
                crate::ensure_catalogs();
                t!(
                    "offload.boot_draws",
                    vendor = boot.vendor_name().to_string()
                )
            }),
        };
    }
    // (the program's own, from the process it was started by: not the
    // user's)
    let ours = env(MARK).is_some();
    let user_set: Vec<&str> = OURS
        .iter()
        .copied()
        .filter(|n| !ours && env(n).is_some())
        .collect();
    if !user_set.is_empty() {
        return Decision {
            set: Vec::new(),
            note: Some({
                crate::ensure_catalogs();
                t!(
                    "offload.environment",
                    first = igpu.vendor_name().to_string(),
                    second = dgpu.vendor_name().to_string(),
                    set = user_set.join(", ")
                )
            }),
        };
    }
    if !dedicated {
        return Decision {
            set: Vec::new(),
            note: Some({
                crate::ensure_catalogs();
                t!("offload.low_power", vendor = igpu.vendor_name().to_string())
            }),
        };
    }
    if dgpu.vendor == 0x10de && dgpu.driver == "nvidia"
        || dgpu.vendor == 0x10de && sys.nvidia_driver
    {
        let mut set = vec![
            (MARK, "1".to_string()),
            ("__NV_PRIME_RENDER_OFFLOAD", "1".to_string()),
            ("__GLX_VENDOR_LIBRARY_NAME", "nvidia".to_string()),
            ("__VK_LAYER_NV_optimus", "NVIDIA_only".to_string()),
        ];
        // (OpenGL through EGL - wgpu's, and Wayland's - asks glvnd for
        // NVIDIA's EGL vendor by its file)
        if let Some(f) = &sys.nvidia_egl {
            set.push((
                "__EGL_VENDOR_LIBRARY_FILENAMES",
                f.to_string_lossy().into_owned(),
            ));
        }
        crate::ensure_catalogs();
        let mut note = t!("offload.nvidia");
        if sys.nvidia_egl.is_none() {
            note.push_str(" - ");
            note.push_str(&t!("offload.no_egl"));
        }
        if !sys.vulkan_loader {
            note.push_str("; ");
            note.push_str(&t!("offload.no_loader"));
        }
        return Decision {
            set,
            note: Some(note),
        };
    }
    // a Mesa driver for the dedicated GPU (nouveau, amdgpu, radeon): DRI_PRIME
    Decision {
        set: vec![(MARK, "1".to_string()), ("DRI_PRIME", "1".to_string())],
        note: Some({
            crate::ensure_catalogs();
            t!(
                "offload.mesa",
                vendor = dgpu.vendor_name().to_string(),
                driver = if dgpu.driver.is_empty() {
                    t!("offload.unknown_driver")
                } else {
                    dgpu.driver.to_string()
                }
            )
        }),
    }
}

/// The note of the decision taken at the start (the help window,
/// `--adapters`).
pub static NOTE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();

/// [`NOTE`] as the help window shows it: in anonymous mode without the
/// vendors, the driver and the variables (parts of the machine, as its
/// GPU's model is).
pub fn shown_note() -> Option<String> {
    let note = NOTE.get()?.as_ref()?;
    if crate::anon::on() {
        // (the two notes of a dedicated GPU name PRIME in every language)
        crate::ensure_catalogs();
        return Some(if note.contains("PRIME") {
            t!("offload.hidden_dedicated")
        } else {
            t!("offload.hidden")
        });
    }
    Some(note.clone())
}

/// Set when the window is made again without asking for the dedicated GPU
/// (by the program, after the dedicated one gave no window; or by hand).
pub const NO_OFFLOAD: &str = "AXROSS_FILES_MATRIX_NO_OFFLOAD";

/// What the program set in its own environment for itself, which the
/// programs it starts for the user - one opened from the city, axross's
/// server - are not to have (`env`: this process's environment): the
/// offload variables when the program set them (its [`MARK`] beside them;
/// the user's own stay), the mark itself, and its marks for the copies it
/// starts of itself. (On a laptop with two GPUs every file opened would
/// otherwise wake the dedicated one.)
pub fn own_variables(env: &dyn Fn(&str) -> Option<String>) -> Vec<&'static str> {
    let mut out = vec![
        MARK,
        NO_OFFLOAD,
        crate::detach::CHILD,
        crate::detach::READY_FD,
    ];
    if env(MARK).is_some() {
        out.extend(OURS);
    }
    out
}

/// [`own_variables`] taken out of a command for the user.
pub fn for_the_user(cmd: &mut std::process::Command) {
    for name in own_variables(&|n| std::env::var(n).ok()) {
        cmd.env_remove(name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_programs_own_variables_and_only_those_leave() {
        let ours = |n: &str| (n == MARK || n == "DRI_PRIME").then(|| "1".to_string());
        let v = own_variables(&ours);
        for n in OURS.iter().chain(&[MARK, NO_OFFLOAD, crate::detach::CHILD]) {
            assert!(v.contains(n), "{n}");
        }
        // (the user's DRI_PRIME, without the program's mark, stays)
        let users = |n: &str| (n == "DRI_PRIME").then(|| "1".to_string());
        let v = own_variables(&users);
        assert!(!v.contains(&"DRI_PRIME") && v.contains(&MARK));
    }

    fn gpu(vendor: u32, driver: &str, boot: bool) -> Gpu {
        Gpu {
            vendor,
            driver: driver.into(),
            boot_vga: boot,
            vram: None,
        }
    }

    #[test]
    fn an_amd_laptop_with_an_amd_card_asks_for_the_card() {
        // a Ryzen APU (512 MB carved out) draws the screen, a Radeon RX
        // (8 GB) sleeps: DRI_PRIME, as for any Mesa card
        let none = |_: &str| None;
        let apu = Gpu {
            vram: Some(512 << 20),
            ..gpu(0x1002, "amdgpu", true)
        };
        let card = Gpu {
            vram: Some(8 << 30),
            ..gpu(0x1002, "amdgpu", false)
        };
        let sys = System {
            gpus: vec![apu.clone(), card.clone()],
            ..System::default()
        };
        let d = decide(&sys, true, &none);
        assert_eq!(
            d.set,
            vec![(MARK, "1".to_string()), ("DRI_PRIME", "1".to_string())],
            "{:?}",
            d.note
        );
        // a desktop: the big card draws the screen, a small one beside it
        let sys = System {
            gpus: vec![
                Gpu {
                    boot_vga: false,
                    ..apu
                },
                Gpu {
                    boot_vga: true,
                    ..card
                },
            ],
            ..System::default()
        };
        assert!(decide(&sys, true, &none).set.is_empty());
        // (the memory read from /sys)
        let dir = crate::testdir::Scratch::new("offload-amd");
        for (card, vram, boot) in [("card0", "536870912", "1"), ("card1", "8589934592", "0")] {
            let dev = dir.path().join("sys/class/drm").join(card).join("device");
            std::fs::create_dir_all(&dev).unwrap();
            std::fs::write(dev.join("vendor"), "0x1002\n").unwrap();
            std::fs::write(dev.join("boot_vga"), format!("{boot}\n")).unwrap();
            std::fs::write(dev.join("mem_info_vram_total"), format!("{vram}\n")).unwrap();
        }
        let sys = system_at(dir.path());
        assert_eq!(sys.gpus[0].vram, Some(512 << 20));
        assert!(!decide(&sys, true, &none).set.is_empty());
    }

    #[test]
    fn a_hybrid_laptop_asks_for_its_dedicated_gpu_the_way_its_driver_wants() {
        let none = |_: &str| None;
        // Intel + NVIDIA's own driver: PRIME render offload, its EGL vendor
        let mut sys = System {
            gpus: vec![gpu(0x8086, "i915", true), gpu(0x10de, "nvidia", false)],
            nvidia_driver: true,
            nvidia_egl: Some(PathBuf::from(
                "/usr/share/glvnd/egl_vendor.d/10_nvidia.json",
            )),
            vulkan_loader: false,
            wayland: false,
        };
        let d = decide(&sys, true, &none);
        let names: Vec<&str> = d.set.iter().map(|(n, _)| *n).collect();
        assert_eq!(
            names,
            [
                MARK,
                "__NV_PRIME_RENDER_OFFLOAD",
                "__GLX_VENDOR_LIBRARY_NAME",
                "__VK_LAYER_NV_optimus",
                "__EGL_VENDOR_LIBRARY_FILENAMES"
            ]
        );
        assert!(d.note.as_deref().unwrap().contains("libvulkan1"));
        // the user's own variables stand
        let set = |n: &str| (n == "__NV_PRIME_RENDER_OFFLOAD").then(|| "0".to_string());
        let d = decide(&sys, true, &set);
        assert!(d.set.is_empty() && d.note.unwrap().contains("left as it is"));
        // low power: nothing
        assert!(decide(&sys, false, &none).set.is_empty());
        // Intel + NVIDIA with nouveau: DRI_PRIME
        sys.gpus = vec![gpu(0x8086, "i915", true), gpu(0x10de, "nouveau", false)];
        sys.nvidia_driver = false;
        assert_eq!(
            decide(&sys, true, &none).set,
            vec![(MARK, "1".to_string()), ("DRI_PRIME", "1".to_string())]
        );
        // a desktop: a discrete card draws the screen, the processor's GPU
        // still on - nothing is asked for (DRI_PRIME would choose the
        // integrated one)
        for (boot, other) in [
            (gpu(0x1002, "amdgpu", true), gpu(0x8086, "i915", false)),
            (gpu(0x10de, "nvidia", true), gpu(0x8086, "i915", false)),
            (gpu(0x1002, "amdgpu", true), gpu(0x1002, "amdgpu", false)),
        ] {
            sys.gpus = vec![other, boot];
            let d = decide(&sys, true, &none);
            assert!(d.set.is_empty(), "{d:?}");
            assert!(d.note.unwrap().contains("draws the screen already"));
        }
        // an AMD APU beside an NVIDIA card (a laptop): offloaded
        sys.gpus = vec![gpu(0x1002, "amdgpu", true), gpu(0x10de, "nouveau", false)];
        assert!(!decide(&sys, true, &none).set.is_empty());
        // one GPU, a virtual machine's: nothing
        sys.gpus = vec![gpu(0x8086, "i915", true)];
        assert_eq!(decide(&sys, true, &none), Decision::default());
        sys.gpus = vec![gpu(0x1af4, "virtio-pci", true)];
        assert_eq!(decide(&sys, true, &none), Decision::default());
    }

    #[test]
    fn the_machine_is_read_from_sys_and_proc() {
        let dir = crate::testdir::Scratch::new("offload-sys");
        let root = dir.path();
        for (card, vendor, driver, boot) in [
            ("card0", "0x8086", "i915", "1"),
            ("card1", "0x10de", "nvidia", "0"),
        ] {
            let dev = root.join("sys/class/drm").join(card).join("device");
            std::fs::create_dir_all(&dev).unwrap();
            std::fs::write(dev.join("vendor"), format!("{vendor}\n")).unwrap();
            std::fs::write(dev.join("boot_vga"), format!("{boot}\n")).unwrap();
            let drv = root.join("sys/bus/pci/drivers").join(driver);
            std::fs::create_dir_all(&drv).unwrap();
            #[cfg(unix)]
            std::os::unix::fs::symlink(&drv, dev.join("driver")).unwrap();
        }
        // (a connector is no GPU)
        std::fs::create_dir_all(root.join("sys/class/drm/card0-HDMI-A-1")).unwrap();
        std::fs::create_dir_all(root.join("proc/driver/nvidia")).unwrap();
        std::fs::write(root.join("proc/driver/nvidia/version"), "NVRM 550").unwrap();
        let sys = system_at(root);
        assert_eq!(sys.gpus.len(), 2);
        assert!(sys.gpus[0].boot_vga && sys.gpus[0].vendor == 0x8086);
        #[cfg(unix)]
        assert_eq!(sys.gpus[1].driver, "nvidia");
        assert!(sys.nvidia_driver && sys.nvidia_egl.is_none() && !sys.vulkan_loader);
    }

    #[test]
    fn the_copy_in_the_background_keeps_its_way_back() {
        // the owner's laptop: an Iris Xe draws the screen, NVIDIA's own
        // driver for the dedicated GPU, its EGL vendor file, no Vulkan
        let sys = System {
            gpus: vec![gpu(0x8086, "i915", true), gpu(0x10de, "nvidia", false)],
            nvidia_driver: true,
            nvidia_egl: Some(PathBuf::from(
                "/usr/share/glvnd/egl_vendor.d/10_nvidia.json",
            )),
            vulkan_loader: false,
            wayland: false,
        };
        // the program started from a terminal sets the variables ...
        let parent = decide(&sys, true, &|_| None);
        assert!(!parent.set.is_empty());
        let env: std::collections::HashMap<&str, String> = parent.set.iter().cloned().collect();
        // ... the copy that goes to the background inherits them, and
        // knows them as the program's: it sets them as its own again, so
        // a window that cannot be made on the NVIDIA GPU is made again on
        // the Intel one
        let child = decide(&sys, true, &|n| env.get(n).cloned());
        assert_eq!(child.set, parent.set, "{:?}", child.note);
        // a user's own variable (no mark) still stands
        let user = decide(&sys, true, &|n| {
            (n == "__NV_PRIME_RENDER_OFFLOAD").then(|| "1".to_string())
        });
        assert!(user.set.is_empty());
    }
}
