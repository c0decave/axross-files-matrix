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
            if vendor != 0 {
                gpus.push(Gpu {
                    vendor,
                    driver,
                    boot_vga,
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

/// The decision: `dedicated` whether the setting prefers the dedicated GPU,
/// `env(name)` the environment.
pub fn decide(sys: &System, dedicated: bool, env: &dyn Fn(&str) -> Option<String>) -> Decision {
    let integrated = sys
        .gpus
        .iter()
        .find(|g| g.boot_vga && g.vendor == 0x8086)
        .or_else(|| sys.gpus.iter().find(|g| g.boot_vga));
    let other = sys
        .gpus
        .iter()
        .find(|g| Some(*g) != integrated && matches!(g.vendor, 0x10de | 0x1002 | 0x8086));
    let (Some(igpu), Some(dgpu)) = (integrated, other) else {
        // (one GPU, a virtual one, or none told: nothing to choose)
        return Decision::default();
    };
    let user_set: Vec<&str> = OURS.iter().copied().filter(|n| env(n).is_some()).collect();
    if !user_set.is_empty() {
        return Decision {
            set: Vec::new(),
            note: Some(format!(
                "Two GPUs ({} and {}): the environment chooses ({} set) - left as it is",
                igpu.vendor_name(),
                dgpu.vendor_name(),
                user_set.join(", ")
            )),
        };
    }
    if !dedicated {
        return Decision {
            set: Vec::new(),
            note: Some(format!(
                "Two GPUs: the integrated one ({}) is used, as the setting says (low power)",
                igpu.vendor_name()
            )),
        };
    }
    if dgpu.vendor == 0x10de && dgpu.driver == "nvidia"
        || dgpu.vendor == 0x10de && sys.nvidia_driver
    {
        let mut set = vec![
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
        let mut note = format!(
            "Dedicated GPU found (NVIDIA, its own driver): asked for through PRIME render offload{}",
            if sys.nvidia_egl.is_none() {
                " - NVIDIA's EGL vendor file was not found, OpenGL may stay on the integrated GPU"
            } else {
                ""
            }
        );
        if !sys.vulkan_loader {
            note.push_str(
                "; no Vulkan loader is installed (Debian and Ubuntu: libvulkan1, Fedora: vulkan-loader, Arch: vulkan-icd-loader) - Vulkan would see both GPUs",
            );
        }
        return Decision {
            set,
            note: Some(note),
        };
    }
    // a Mesa driver for the dedicated GPU (nouveau, amdgpu, radeon): DRI_PRIME
    Decision {
        set: vec![("DRI_PRIME", "1".to_string())],
        note: Some(format!(
            "Dedicated GPU found ({}, driver {}): asked for through DRI_PRIME",
            dgpu.vendor_name(),
            if dgpu.driver.is_empty() {
                "unknown"
            } else {
                &dgpu.driver
            }
        )),
    }
}

/// The note of the decision taken at the start (the help window,
/// `--adapters`).
pub static NOTE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu(vendor: u32, driver: &str, boot: bool) -> Gpu {
        Gpu {
            vendor,
            driver: driver.into(),
            boot_vga: boot,
        }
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
            vec![("DRI_PRIME", "1".to_string())]
        );
        // AMD + AMD (an APU and a dedicated card)
        sys.gpus = vec![gpu(0x1002, "amdgpu", true), gpu(0x1002, "amdgpu", false)];
        assert_eq!(
            decide(&sys, true, &none).set,
            vec![("DRI_PRIME", "1".to_string())]
        );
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
}
