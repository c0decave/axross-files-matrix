//! Which GPU draws the city: the dedicated one by default (high
//! performance), the integrated one when the setting says low power, never
//! a software renderer while a real GPU is there. `WGPU_ADAPTER_NAME` (a
//! part of the adapter's name) picks one by name, `WGPU_BACKEND` (`vulkan`,
//! `metal`, `dx12`, `gl`) the API, `WGPU_POWER_PREF` (`high`, `low`) the
//! preference when the setting is *auto*. Vendor-neutral: whatever wgpu
//! reaches.

use eframe::egui_wgpu::{self, wgpu};
use std::sync::Arc;

/// The setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preference {
    /// High performance unless `WGPU_POWER_PREF` says otherwise.
    Auto,
    HighPerformance,
    LowPower,
}

impl Preference {
    pub fn from_key(key: &str) -> Preference {
        match key {
            "high" => Preference::HighPerformance,
            "low" => Preference::LowPower,
            _ => Preference::Auto,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Preference::Auto => "auto",
            Preference::HighPerformance => "high",
            Preference::LowPower => "low",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Preference::Auto => "Automatic (the fastest GPU)",
            Preference::HighPerformance => "High performance (a dedicated GPU)",
            Preference::LowPower => "Low power (an integrated GPU)",
        }
    }
    /// Whether it asks for the dedicated GPU (`env`: WGPU_POWER_PREF).
    pub fn wants_dedicated(self, env: Option<&str>) -> bool {
        self.resolved(env) == Preference::HighPerformance
    }

    /// What it comes to (the environment taken into account).
    fn resolved(self, env: Option<&str>) -> Preference {
        match self {
            Preference::Auto => match env.map(|v| v.trim().to_ascii_lowercase()) {
                Some(v) if v == "low" => Preference::LowPower,
                _ => Preference::HighPerformance,
            },
            p => p,
        }
    }
}

/// Whether an adapter is a software renderer (llvmpipe, lavapipe,
/// SwiftShader, WARP).
pub fn is_software(name: &str, device_type: wgpu::DeviceType) -> bool {
    let n = name.to_ascii_lowercase();
    device_type == wgpu::DeviceType::Cpu
        || [
            "llvmpipe",
            "lavapipe",
            "softpipe",
            "swiftshader",
            "microsoft basic render",
        ]
        .iter()
        .any(|s| n.contains(s))
}

/// How well an adapter fits the preference (higher is better).
pub fn rank(name: &str, device_type: wgpu::DeviceType, pref: Preference) -> u32 {
    use wgpu::DeviceType as D;
    if is_software(name, device_type) {
        return 0;
    }
    match (pref, device_type) {
        (Preference::LowPower, D::IntegratedGpu) => 4,
        (Preference::LowPower, D::DiscreteGpu) => 3,
        (_, D::DiscreteGpu) => 4,
        (_, D::IntegratedGpu) => 3,
        (_, D::VirtualGpu) => 2,
        _ => 1,
    }
}

/// The adapter to use among `adapters`: by `WGPU_ADAPTER_NAME` when set
/// (and one matches), else the best ranked that can draw to `surface`.
pub fn choose(
    adapters: &[wgpu::Adapter],
    surface: Option<&wgpu::Surface<'_>>,
    pref: Preference,
    name: Option<&str>,
    power_env: Option<&str>,
) -> Result<wgpu::Adapter, String> {
    let usable: Vec<&wgpu::Adapter> = adapters
        .iter()
        .filter(|a| surface.is_none_or(|s| a.is_surface_supported(s)))
        .collect();
    if usable.is_empty() {
        return Err(if surface.is_some() {
            "no GPU adapter can draw to this window".into()
        } else {
            "no GPU adapter was found".into()
        });
    }
    if let Some(want) = name
        .map(|n| n.trim().to_ascii_lowercase())
        .filter(|n| !n.is_empty())
        && let Some(a) = usable
            .iter()
            .find(|a| a.get_info().name.to_ascii_lowercase().contains(&want))
    {
        return Ok((*a).clone());
    }
    let pref = pref.resolved(power_env);
    let best = usable
        .iter()
        .enumerate()
        .max_by_key(|(i, a)| {
            let info = a.get_info();
            // (ties: Vulkan, Metal or DirectX 12 before OpenGL, then the
            // first listed)
            let api = match info.backend {
                wgpu::Backend::Vulkan | wgpu::Backend::Metal | wgpu::Backend::Dx12 => 2,
                wgpu::Backend::Gl => 1,
                _ => 0,
            };
            (
                rank(&info.name, info.device_type, pref),
                api,
                usize::MAX - i,
            )
        })
        .map(|(_, a)| (*a).clone());
    best.ok_or_else(|| "no GPU adapter".into())
}

/// What to say when no adapter was found: the API asked for in
/// `WGPU_BACKEND` and what there is instead (the driver to install).
pub fn no_adapter(why: &str) -> String {
    let forced = std::env::var("WGPU_BACKEND")
        .ok()
        .filter(|v| !v.trim().is_empty());
    let found = adapter_lines(wgpu::Backends::all());
    let available = if found.is_empty() {
        "none".to_string()
    } else {
        found.join("; ")
    };
    match forced {
        Some(b) => format!(
            "WGPU_BACKEND={b}: no {b} adapter was found (is its driver installed? for Vulkan with \
             Mesa: mesa-vulkan-drivers, or vulkan-intel / vulkan-radeon). Available: {available}"
        ),
        None => format!("no GPU adapter ({why}). Available: {available}"),
    }
}

/// One line for each adapter wgpu finds among `backends`: the API, the
/// name, the kind of device, the driver.
fn adapter_lines(backends: wgpu::Backends) -> Vec<String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    pollster::block_on(instance.enumerate_adapters(backends))
        .iter()
        .map(|a| {
            let i = a.get_info();
            let driver = [i.driver.trim(), i.driver_info.trim()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            format!(
                "{:?} - {} ({:?}{}{})",
                i.backend,
                i.name,
                i.device_type,
                if driver.is_empty() { "" } else { ", driver " },
                driver
            )
        })
        .collect()
}

/// `--adapters`: every adapter wgpu finds, API by API, and the one this
/// program would draw with - to paste into a bug report.
pub fn adapters_report(pref: Preference) -> String {
    let mut s = String::new();
    for (name, b) in [
        ("Vulkan", wgpu::Backends::VULKAN),
        ("Metal", wgpu::Backends::METAL),
        ("DirectX 12", wgpu::Backends::DX12),
        ("OpenGL", wgpu::Backends::GL),
    ] {
        let lines = adapter_lines(b);
        s.push_str(&format!(
            "{name}: {}\n",
            if lines.is_empty() { "none found" } else { "" }
        ));
        for l in lines {
            s.push_str(&format!("  {l}\n"));
        }
    }
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let all = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    let name = std::env::var("WGPU_ADAPTER_NAME").ok();
    let power = std::env::var("WGPU_POWER_PREF").ok();
    // (as the window chooses: the saved preference)
    let setting = pref.label().to_lowercase();
    match choose(&all, None, pref, name.as_deref(), power.as_deref()) {
        Ok(a) => s.push_str(&format!(
            "chosen ({setting}): {}\n",
            chosen_line(&a.get_info())
        )),
        Err(e) => s.push_str(&format!("chosen ({setting}): none - {}\n", no_adapter(&e))),
    }
    if let Some(Some(note)) = crate::offload::NOTE.get() {
        s.push_str(&format!("two GPUs: {note}\n"));
    }
    if let Some(hint) = better_backend(
        &all.iter().map(|a| a.get_info()).collect::<Vec<_>>(),
        &choose(&all, None, pref, name.as_deref(), power.as_deref())
            .map(|a| a.get_info())
            .ok(),
    ) {
        s.push_str(&format!("note: {hint}\n"));
    }
    s
}

/// The chosen adapter's line of `--adapters`: a software renderer said so.
pub fn chosen_line(info: &wgpu::AdapterInfo) -> String {
    if is_software(&info.name, info.device_type) {
        format!(
            "{} (a software renderer: drawn by the processor)",
            describe(info)
        )
    } else {
        describe(info)
    }
}

/// Whether WGPU_BACKEND is set but says nothing (to wgpu: no API at all).
pub fn empty_backend(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|v| v.to_string_lossy().trim().is_empty())
}

/// The window's start failing, said as [`no_adapter`] says it - the API
/// asked for in WGPU_BACKEND, what there is - when it is the graphics'
/// (no surface, no adapter, no device); as eframe says it otherwise.
pub fn window_error(err: &eframe::Error) -> String {
    match err {
        eframe::Error::Wgpu(e) => no_adapter(&e.to_string()),
        e => e.to_string(),
    }
}

/// A word when the adapter drawn with is OpenGL while the same device has
/// a Vulkan, Metal or DirectX 12 one (left unused), or when OpenGL is all
/// there is on a system that would have Vulkan with its driver. In
/// anonymous mode the device is named by its API alone.
pub fn better_backend(
    all: &[wgpu::AdapterInfo],
    used: &Option<wgpu::AdapterInfo>,
) -> Option<String> {
    better_backend_as(all, used, crate::anon::on())
}

/// [`better_backend`], the device named (`anonymous`: not).
fn better_backend_as(
    all: &[wgpu::AdapterInfo],
    used: &Option<wgpu::AdapterInfo>,
    anonymous: bool,
) -> Option<String> {
    let used = used.as_ref()?;
    if used.backend != wgpu::Backend::Gl || is_software(&used.name, used.device_type) {
        return None;
    }
    let modern = all.iter().find(|a| {
        matches!(
            a.backend,
            wgpu::Backend::Vulkan | wgpu::Backend::Metal | wgpu::Backend::Dx12
        ) && !is_software(&a.name, a.device_type)
    });
    Some(match modern {
        Some(m) => format!(
            "Drawn with OpenGL although {:?} is there{}: unset WGPU_BACKEND, or set it to {}",
            m.backend,
            if anonymous {
                String::new()
            } else {
                format!(" ({})", m.name)
            },
            format!("{:?}", m.backend).to_lowercase()
        ),
        None => "Drawn with OpenGL: no Vulkan driver was found - installing it (Mesa: \
                 mesa-vulkan-drivers; or vulkan-intel, vulkan-radeon) usually draws faster"
            .to_string(),
    })
}

/// The hint, as it is and as anonymous mode shows it.
static HINT: std::sync::OnceLock<Option<(String, String)>> = std::sync::OnceLock::new();

/// What the help window says about the API the window draws with (a
/// better one there, or to be had with its driver), if anything - in
/// anonymous mode without the device's model.
pub fn backend_hint() -> Option<&'static str> {
    let (named, anonymous) = HINT.get()?.as_ref()?;
    Some(if crate::anon::on() { anonymous } else { named })
}

/// eframe's wgpu setup with this preference.
pub fn configuration(pref: Preference) -> egui_wgpu::WgpuConfiguration {
    let mut setup = egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    setup.native_adapter_selector = Some(Arc::new(move |adapters, surface| {
        let name = std::env::var("WGPU_ADAPTER_NAME").ok();
        let power = std::env::var("WGPU_POWER_PREF").ok();
        let chosen = choose(adapters, surface, pref, name.as_deref(), power.as_deref());
        // (for the help window: a better API that was not used)
        let infos: Vec<wgpu::AdapterInfo> = adapters.iter().map(|a| a.get_info()).collect();
        let used = chosen.as_ref().ok().map(|a| a.get_info());
        let _ = HINT.set(
            better_backend_as(&infos, &used, false).zip(better_backend_as(&infos, &used, true)),
        );
        chosen
    }));
    egui_wgpu::WgpuConfiguration {
        wgpu_setup: egui_wgpu::WgpuSetup::CreateNew(setup),
        ..Default::default()
    }
}

/// "Vulkan · NVIDIA GeForce …".
pub fn describe(info: &wgpu::AdapterInfo) -> String {
    format!("{:?} · {}", info.backend, info.name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::DeviceType as D;

    /// The window's start failing on its graphics is said as no adapter
    /// is (what there is, the API asked for), not as wgpu's error.
    #[test]
    fn a_window_that_cannot_start_says_why_in_words() {
        let e = eframe::Error::Wgpu(egui_wgpu::WgpuError::NoSurfaceFormatsAvailable);
        let said = window_error(&e);
        assert!(said.contains("Available:"), "{said}");
        assert!(!said.starts_with("Wgpu("), "{said}");
        assert!(empty_backend(Some(std::ffi::OsStr::new(""))));
        assert!(empty_backend(Some(std::ffi::OsStr::new("  "))));
        assert!(!empty_backend(Some(std::ffi::OsStr::new("gl"))));
        assert!(!empty_backend(None));
    }

    #[test]
    fn a_software_renderer_is_said_and_a_model_hidden_when_asked() {
        let mut soft = wgpu::AdapterInfo::new(D::Cpu, wgpu::Backend::Vulkan);
        soft.name = "llvmpipe (LLVM 19.1.7, 256 bits)".into();
        assert!(chosen_line(&soft).contains("software renderer"));
        let mut hw = wgpu::AdapterInfo::new(D::DiscreteGpu, wgpu::Backend::Vulkan);
        hw.name = "Radeon".into();
        assert!(!chosen_line(&hw).contains("software"));
        let mut gl = wgpu::AdapterInfo::new(D::IntegratedGpu, wgpu::Backend::Gl);
        gl.name = "Mesa Intel".into();
        let hint = better_backend_as(&[gl.clone(), hw.clone()], &Some(gl.clone()), true).unwrap();
        assert!(
            !hint.contains("Radeon") && hint.contains("Vulkan"),
            "{hint}"
        );
        let hint = better_backend_as(&[gl.clone(), hw], &Some(gl), false).unwrap();
        assert!(hint.contains("Radeon"), "{hint}");
    }

    #[test]
    fn a_dedicated_gpu_first_a_software_one_last() {
        let p = Preference::HighPerformance;
        assert!(rank("NVIDIA RTX", D::DiscreteGpu, p) > rank("Intel Iris", D::IntegratedGpu, p));
        assert!(rank("Intel Iris", D::IntegratedGpu, p) > rank("llvmpipe (LLVM 15)", D::Cpu, p));
        // a software renderer that calls itself something else
        assert_eq!(rank("llvmpipe (LLVM 15.0.6, 256 bits)", D::Other, p), 0);
        assert_eq!(
            rank("Microsoft Basic Render Driver", D::IntegratedGpu, p),
            0
        );
        let low = Preference::LowPower;
        assert!(
            rank("Intel Iris", D::IntegratedGpu, low) > rank("NVIDIA RTX", D::DiscreteGpu, low)
        );
        assert!(rank("NVIDIA RTX", D::DiscreteGpu, low) > rank("lavapipe", D::Cpu, low));
    }

    #[test]
    fn auto_follows_the_environment() {
        assert_eq!(Preference::Auto.resolved(None), Preference::HighPerformance);
        assert_eq!(Preference::Auto.resolved(Some("low")), Preference::LowPower);
        assert_eq!(
            Preference::Auto.resolved(Some("high")),
            Preference::HighPerformance
        );
        assert_eq!(
            Preference::LowPower.resolved(Some("high")),
            Preference::LowPower
        );
        for p in [
            Preference::Auto,
            Preference::HighPerformance,
            Preference::LowPower,
        ] {
            assert_eq!(Preference::from_key(p.key()), p);
        }
        assert_eq!(Preference::from_key("nonsense"), Preference::Auto);
    }

    fn info(name: &str, backend: wgpu::Backend, t: D) -> wgpu::AdapterInfo {
        let mut i = wgpu::AdapterInfo::new(t, backend);
        i.name = name.into();
        i
    }

    #[test]
    fn opengl_is_said_when_vulkan_is_there_or_would_be_with_its_driver() {
        use wgpu::Backend as B;
        let gl = info(
            "Mesa Intel(R) Iris(R) Xe Graphics (RPL-P)",
            B::Gl,
            D::IntegratedGpu,
        );
        let vk = info(
            "Intel(R) Iris(R) Xe Graphics (RPL-P)",
            B::Vulkan,
            D::IntegratedGpu,
        );
        // Vulkan used: nothing to say
        assert_eq!(
            better_backend(&[gl.clone(), vk.clone()], &Some(vk.clone())),
            None
        );
        // OpenGL used while Vulkan is there (forced): said, with the fix
        let s = better_backend(&[gl.clone(), vk.clone()], &Some(gl.clone())).unwrap();
        assert!(s.contains("Vulkan") && s.contains("WGPU_BACKEND"), "{s}");
        // OpenGL alone: the driver to install
        let s = better_backend(std::slice::from_ref(&gl), &Some(gl.clone())).unwrap();
        assert!(s.contains("mesa-vulkan-drivers"), "{s}");
        // a software renderer's Vulkan does not count
        let lvp = info("llvmpipe (LLVM 15)", B::Vulkan, D::Cpu);
        assert!(
            better_backend(&[gl.clone(), lvp], &Some(gl))
                .unwrap()
                .contains("driver")
        );
    }

    #[test]
    fn software_renderers_are_known() {
        assert!(is_software("llvmpipe (LLVM 15.0.6, 256 bits)", D::Cpu));
        assert!(is_software("SwiftShader Device", D::Other));
        assert!(!is_software("AMD Radeon RX 7800 XT", D::DiscreteGpu));
    }
}
