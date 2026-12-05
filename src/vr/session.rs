//! The OpenXR session (Khronos OpenXR through the `openxr` crate; the
//! loader found at run time, no vendor SDK) on Vulkan through
//! `XR_KHR_vulkan_enable2`, with wgpu on top:
//!
//! 1. the runtime makes the Vulkan instance (`xrCreateVulkanInstanceKHR`)
//!    with the extensions wgpu wants, and wgpu takes it
//!    (`wgpu_hal::vulkan::Instance::from_raw`, then `wgpu::Instance::from_hal`);
//! 2. the runtime names the GPU (`xrGetVulkanGraphicsDevice2KHR`) and makes
//!    the device (`xrCreateVulkanDeviceKHR`) with wgpu's extensions and
//!    features and our graphics queue family (`Adapter::device_from_raw`,
//!    then `create_device_from_hal`);
//! 3. each eye's swapchain image is a wgpu texture
//!    (`Device::texture_from_raw`, memory the runtime's, never freed by
//!    wgpu; `create_texture_from_hal`). wgpu leaves it in
//!    COLOR_ATTACHMENT_OPTIMAL after the eye's last pass - as the spec
//!    wants it released.
//!
//! Session states: READY begins it, STOPPING ends it, EXITING and
//! LOSS_PENDING (the runtime gone) end the loop; focus lost (VISIBLE, not
//! FOCUSED) keeps drawing but takes no input. Every vendor extension is
//! asked for only when the runtime has it.

use super::profiles::Ext;
use eframe::wgpu;
use openxr as xr;

pub const VIEW: xr::ViewConfigurationType = xr::ViewConfigurationType::PRIMARY_STEREO;

/// What went wrong starting VR, said plainly.
#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn err(what: &str) -> impl Fn(xr::sys::Result) -> Error + '_ {
    move |e| Error(format!("{what}: {e}"))
}

/// The optional extensions the runtime has and we turned on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Enabled {
    pub hp_controller: bool,
    pub bd_controller: bool,
    pub fb_touch_pro: bool,
    pub meta_touch_plus: bool,
    /// The instance is OpenXR 1.1 (not 1.0).
    pub openxr_1_1: bool,
}

impl Enabled {
    pub fn has(&self, e: Ext) -> bool {
        match e {
            Ext::HpMixedReality => self.hp_controller,
            Ext::BdController => self.bd_controller,
            Ext::FbTouchPro => self.fb_touch_pro,
            Ext::MetaTouchPlus => self.meta_touch_plus,
            Ext::OpenXr11 => self.openxr_1_1,
        }
    }
}

/// One eye's swapchain and its images as wgpu textures. (The views and
/// textures are dropped before the swapchain: field order.)
pub struct EyeChain {
    pub views: Vec<wgpu::TextureView>,
    // (the views hold them too; kept to drop before the swapchain)
    _textures: Vec<wgpu::Texture>,
    pub size: (u32, u32),
    pub handle: xr::Swapchain<xr::Vulkan>,
}

/// The runtime, the GPU and the session. (Fields drop in order: the
/// swapchains and the session before the device and the instances.)
pub struct Xr {
    pub chains: Vec<EyeChain>,
    pub stage: xr::Space,
    pub view_space: xr::Space,
    /// The stage's floor lies this far below the reference space's origin
    /// (LOCAL without LOCAL_FLOOR or STAGE: the head's height assumed).
    pub floor_offset: f32,
    pub frame_stream: xr::FrameStream<xr::Vulkan>,
    pub frame_waiter: xr::FrameWaiter,
    pub session: xr::Session<xr::Vulkan>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: wgpu::Adapter,
    pub adapter_info: wgpu::AdapterInfo,
    pub format: wgpu::TextureFormat,
    pub blend: xr::EnvironmentBlendMode,
    pub system: xr::SystemId,
    pub enabled: Enabled,
    pub runtime: String,
    pub system_name: String,
    pub instance: xr::Instance,
    pub state: xr::SessionState,
    pub running: bool,
    _wgpu_instance: wgpu::Instance,
}

/// What the loop should do after the runtime's events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    /// Draw frames (the session runs).
    Run,
    /// Not running yet / paused: wait a little and poll again.
    Idle,
    /// The session ended (the user quit, the runtime asked us to, or the
    /// runtime is gone): leave the loop.
    Exit,
}

const PREFERRED: [(u32, wgpu::TextureFormat); 4] = [
    // (VK_FORMAT_R8G8B8A8_SRGB, B8G8R8A8_SRGB, then the UNORM ones: the
    // renderer writes linear into sRGB formats, sRGB-encoded otherwise)
    (43, wgpu::TextureFormat::Rgba8UnormSrgb),
    (50, wgpu::TextureFormat::Bgra8UnormSrgb),
    (37, wgpu::TextureFormat::Rgba8Unorm),
    (44, wgpu::TextureFormat::Bgra8Unorm),
];

impl Xr {
    /// Finds the runtime, makes the GPU through it and the session. Nothing
    /// here talks to a network: the loader and the runtime are local
    /// libraries the system names (XR_RUNTIME_JSON, the active runtime).
    /// `scale`: the eyes' pictures this much of the runtime's recommended
    /// size each way (the low detail: a fifth smaller; at most its
    /// maximum).
    pub fn start(app_name: &str, scale: f32) -> Result<Xr, Error> {
        // SAFETY: loading the Khronos loader (libopenxr_loader) by name.
        // (the desktop's: no platform data to pass)
        let entry = unsafe { xr::Entry::load(&()) }.map_err(|e| {
            Error(format!(
                "the OpenXR loader (libopenxr_loader) was not found ({e}) - install your runtime's (SteamVR, Monado, WiVRn) or the Khronos loader"
            ))
        })?;
        let available = entry
            .enumerate_extensions()
            .map_err(err("the runtime's extensions"))?;
        if !available.khr_vulkan_enable2 {
            return Err(Error(
                "the OpenXR runtime has no Vulkan (XR_KHR_vulkan_enable2)".into(),
            ));
        }
        let mut exts = xr::ExtensionSet::default();
        exts.khr_vulkan_enable2 = true;
        // (vendor controllers: only where the runtime has them)
        let mut enabled = Enabled {
            hp_controller: available.ext_hp_mixed_reality_controller,
            bd_controller: available.bd_controller_interaction,
            fb_touch_pro: available.fb_touch_controller_pro,
            meta_touch_plus: available.meta_touch_controller_plus,
            openxr_1_1: true,
        };
        exts.ext_hp_mixed_reality_controller = enabled.hp_controller;
        exts.bd_controller_interaction = enabled.bd_controller;
        exts.fb_touch_controller_pro = enabled.fb_touch_pro;
        exts.meta_touch_controller_plus = enabled.meta_touch_plus;
        let info = |v: xr::Version| xr::ApplicationInfo {
            application_name: app_name,
            application_version: 1,
            engine_name: "axross-files-matrix",
            engine_version: 1,
            api_version: v,
        };
        // (OpenXR 1.1 where the runtime has it; 1.0 else - Monado as
        // Ubuntu 24.04 packs it, older SteamVR)
        let instance =
            match entry.create_instance(&info(xr::Version::new(1, 1, 0)), &exts, &[], &()) {
                Ok(i) => i,
                // (1.1 refused - whatever the runtime calls it, not every
                // one says ERROR_API_VERSION_UNSUPPORTED: 1.0 tried; its
                // error said if that fails too - review 12, L-8)
                Err(first) => {
                    enabled.openxr_1_1 = false;
                    entry
                        .create_instance(&info(xr::Version::new(1, 0, 0)), &exts, &[], &())
                        .map_err(|e| Error(format!("the OpenXR instance: {e} (1.1: {first})")))?
                }
            };
        let props = instance.properties().map_err(err("the runtime"))?;
        let runtime = format!("{} {}", props.runtime_name, props.runtime_version);
        let system = instance
            .system(xr::FormFactor::HEAD_MOUNTED_DISPLAY)
            .map_err(|e| {
                Error(if e == xr::sys::Result::ERROR_FORM_FACTOR_UNAVAILABLE {
                    format!("no headset is connected ({runtime})")
                } else {
                    format!("the headset ({runtime}): {e}")
                })
            })?;
        let system_name = instance
            .system_properties(system)
            .map(|p| p.system_name)
            .unwrap_or_default();
        let blend = instance
            .enumerate_environment_blend_modes(system, VIEW)
            .map_err(err("the blend modes"))?
            .into_iter()
            .find(|b| *b == xr::EnvironmentBlendMode::OPAQUE)
            .ok_or_else(|| Error("the headset shows no opaque picture".into()))?;
        let reqs = instance
            .graphics_requirements::<xr::Vulkan>(system)
            .map_err(err("the runtime's Vulkan requirements"))?;
        let gpu = unsafe { make_gpu(&instance, system, reqs) }?;
        let Gpu {
            wgpu_instance,
            device,
            queue,
            adapter,
            info: adapter_info,
            vk_instance,
            vk_physical,
            vk_device,
            family,
        } = gpu;
        // SAFETY: the Vulkan handles are the ones the runtime made for this
        // system; the queue (family, 0) is the one wgpu submits to.
        let (session, frame_waiter, frame_stream) = unsafe {
            instance.create_session::<xr::Vulkan>(
                system,
                &xr::vulkan::SessionCreateInfo {
                    instance: vk_instance,
                    physical_device: vk_physical,
                    device: vk_device,
                    queue_family_index: family,
                    queue_index: 0,
                },
            )
        }
        .map_err(err("the OpenXR session"))?;
        // the reference space: the floor where there is one
        let spaces = session
            .enumerate_reference_spaces()
            .map_err(err("the reference spaces"))?;
        let (ty, floor_offset) = if spaces.contains(&xr::ReferenceSpaceType::STAGE) {
            (xr::ReferenceSpaceType::STAGE, 0.0)
        } else if spaces.contains(&xr::ReferenceSpaceType::LOCAL_FLOOR) {
            (xr::ReferenceSpaceType::LOCAL_FLOOR, 0.0)
        } else {
            (xr::ReferenceSpaceType::LOCAL, 1.6)
        };
        let stage = session
            .create_reference_space(ty, xr::Posef::IDENTITY)
            .map_err(err("the reference space"))?;
        let view_space = session
            .create_reference_space(xr::ReferenceSpaceType::VIEW, xr::Posef::IDENTITY)
            .map_err(err("the view space"))?;
        // the eyes' swapchains, at the runtime's recommended size (scaled)
        let formats = session
            .enumerate_swapchain_formats()
            .map_err(err("the swapchain formats"))?;
        let (vk_format, format) = PREFERRED
            .iter()
            .copied()
            .find(|(f, _)| formats.contains(f))
            .ok_or_else(|| Error("the runtime offers no 8-bit RGBA swapchain".into()))?;
        let views = instance
            .enumerate_view_configuration_views(system, VIEW)
            .map_err(err("the views"))?;
        if views.len() != 2 {
            return Err(Error(format!("{} views, not two eyes", views.len())));
        }
        let mut chains = Vec::new();
        for v in &views {
            let scaled = |n: u32, most: u32| {
                ((n as f32 * scale.clamp(0.25, 1.0)).round() as u32)
                    .min(most.max(16))
                    .clamp(16, 8192)
            };
            let size = (
                scaled(v.recommended_image_rect_width, v.max_image_rect_width),
                scaled(v.recommended_image_rect_height, v.max_image_rect_height),
            );
            let handle = session
                .create_swapchain(&xr::SwapchainCreateInfo {
                    create_flags: xr::SwapchainCreateFlags::EMPTY,
                    usage_flags: xr::SwapchainUsageFlags::COLOR_ATTACHMENT,
                    format: vk_format,
                    sample_count: 1,
                    width: size.0,
                    height: size.1,
                    face_count: 1,
                    array_size: 1,
                    mip_count: 1,
                })
                .map_err(err("an eye's swapchain"))?;
            let images = handle
                .enumerate_images()
                .map_err(err("the swapchain's images"))?;
            let textures: Vec<wgpu::Texture> = images
                .into_iter()
                .map(|img| unsafe { wrap_image(&device, img, size, format) })
                .collect::<Result<_, _>>()?;
            let views = textures
                .iter()
                .map(|t| t.create_view(&wgpu::TextureViewDescriptor::default()))
                .collect();
            chains.push(EyeChain {
                views,
                _textures: textures,
                size,
                handle,
            });
        }
        Ok(Xr {
            chains,
            stage,
            view_space,
            floor_offset,
            frame_stream,
            frame_waiter,
            session,
            device,
            queue,
            adapter,
            adapter_info,
            format,
            blend,
            system,
            enabled,
            runtime,
            system_name,
            instance,
            state: xr::SessionState::IDLE,
            running: false,
            _wgpu_instance: wgpu_instance,
        })
    }

    /// The runtime's events: the session begun, ended, or left.
    pub fn poll(&mut self, quit: bool) -> Flow {
        let mut buf = xr::EventDataBuffer::new();
        if quit && self.running {
            // (the runtime may fade out first: it says when we are done)
            if self.session.request_exit().is_err() {
                return Flow::Exit;
            }
        } else if quit {
            return Flow::Exit;
        }
        loop {
            let ev = match self.instance.poll_event(&mut buf) {
                Ok(Some(ev)) => ev,
                Ok(None) => break,
                // (the runtime gone)
                Err(_) => return Flow::Exit,
            };
            use xr::Event::*;
            match ev {
                SessionStateChanged(e) => {
                    self.state = e.state();
                    match e.state() {
                        xr::SessionState::READY => {
                            if self.session.begin(VIEW).is_err() {
                                return Flow::Exit;
                            }
                            self.running = true;
                        }
                        xr::SessionState::STOPPING => {
                            let _ = self.session.end();
                            self.running = false;
                        }
                        xr::SessionState::EXITING | xr::SessionState::LOSS_PENDING => {
                            self.running = false;
                            return Flow::Exit;
                        }
                        _ => {}
                    }
                }
                InstanceLossPending(_) => {
                    self.running = false;
                    return Flow::Exit;
                }
                // (said, so a report tells what happened - review 12, I-5:
                // the stage recentred shows as one jump of the view, drawn
                // and measured as every frame is; a controller changed
                // keeps its actions, the runtime rebinds them)
                EventsLost(e) => {
                    eprintln!(
                        "axross-files-matrix --vr: the runtime lost {} of its events",
                        e.lost_event_count()
                    );
                }
                ReferenceSpaceChangePending(e) => {
                    eprintln!(
                        "axross-files-matrix --vr: the runtime moves its {:?} space (recentred)",
                        e.reference_space_type()
                    );
                }
                InteractionProfileChanged(_) => {
                    eprintln!("axross-files-matrix --vr: the controllers changed");
                }
                _ => {}
            }
        }
        if self.running { Flow::Run } else { Flow::Idle }
    }

    /// Whether the program has the input focus (the runtime's own menu
    /// over it: no).
    pub fn focused(&self) -> bool {
        self.state == xr::SessionState::FOCUSED
    }
}

impl Drop for Xr {
    fn drop(&mut self) {
        // (the GPU done with every image before the swapchains go)
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }
}

struct Gpu {
    wgpu_instance: wgpu::Instance,
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter: wgpu::Adapter,
    info: wgpu::AdapterInfo,
    vk_instance: xr::sys::platform::VkInstance,
    vk_physical: xr::sys::platform::VkPhysicalDevice,
    vk_device: xr::sys::platform::VkDevice,
    family: u32,
}

/// The Vulkan instance and device made by the runtime with wgpu's
/// extensions, and wgpu on them.
unsafe fn make_gpu(
    instance: &xr::Instance,
    system: xr::SystemId,
    reqs: xr::vulkan::Requirements,
) -> Result<Gpu, Error> {
    use ash::vk::{self, Handle};
    use wgpu::hal::api::Vulkan;
    use wgpu::hal::vulkan as hv;
    unsafe {
        let entry = ash::Entry::load().map_err(|e| Error(format!("Vulkan was not found: {e}")))?;
        // (Vulkan 1.1 at least - wgpu's and the runtime's floor - up to what
        // both the loader and the runtime take)
        let loader = entry
            .try_enumerate_instance_version()
            .ok()
            .flatten()
            .unwrap_or(vk::API_VERSION_1_0);
        let max_xr = vk::make_api_version(
            0,
            reqs.max_api_version_supported.major() as u32,
            reqs.max_api_version_supported.minor() as u32,
            0,
        );
        let api = loader
            .min(vk::API_VERSION_1_3)
            .min(max_xr.max(vk::API_VERSION_1_1));
        if api < vk::API_VERSION_1_1 {
            return Err(Error("Vulkan 1.1 is needed".into()));
        }
        let flags = wgpu::InstanceFlags::empty();
        let extensions = hv::Instance::desired_extensions(&entry, api, flags)
            .map_err(|e| Error(format!("Vulkan's extensions: {e}")))?;
        let names: Vec<*const std::ffi::c_char> = extensions.iter().map(|e| e.as_ptr()).collect();
        let app = vk::ApplicationInfo::default()
            .application_name(c"axross-files-matrix")
            .engine_name(c"axross-files-matrix")
            .api_version(api);
        let create = vk::InstanceCreateInfo::default()
            .application_info(&app)
            .enabled_extension_names(&names);
        let gipa = std::mem::transmute::<
            vk::PFN_vkGetInstanceProcAddr,
            xr::sys::platform::VkGetInstanceProcAddr,
        >(entry.static_fn().get_instance_proc_addr);
        let raw = instance
            .create_vulkan_instance(system, gipa, &create as *const _ as *const _)
            .map_err(err("the Vulkan instance (runtime)"))?
            .map_err(|r| {
                Error(format!(
                    "the Vulkan instance: {:?}",
                    vk::Result::from_raw(r)
                ))
            })?;
        let vk_instance = ash::Instance::load(entry.static_fn(), vk::Instance::from_raw(raw as _));
        let hal_instance = hv::Instance::from_raw(
            entry.clone(),
            vk_instance.clone(),
            api,
            0,
            None,
            extensions,
            flags,
            wgpu::MemoryBudgetThresholds::default(),
            false,
            // (wgpu owns it: destroyed when the last wgpu object goes,
            // after the session - Xr's field order)
            None,
        )
        .map_err(|e| Error(format!("wgpu on the runtime's Vulkan instance: {e}")))?;
        let phys_raw = instance
            .vulkan_graphics_device(system, vk_instance.handle().as_raw() as _)
            .map_err(err("the headset's GPU"))?;
        let phys = vk::PhysicalDevice::from_raw(phys_raw as _);
        let exposed = hal_instance
            .expose_adapter(phys)
            .ok_or_else(|| Error("wgpu cannot use the headset's GPU".into()))?;
        let props = vk_instance.get_physical_device_properties(phys);
        if props.api_version < vk::API_VERSION_1_1 {
            return Err(Error("the headset's GPU has no Vulkan 1.1".into()));
        }
        let family = vk_instance
            .get_physical_device_queue_family_properties(phys)
            .iter()
            .position(|f| f.queue_flags.contains(vk::QueueFlags::GRAPHICS))
            .ok_or_else(|| Error("the GPU has no graphics queue".into()))?
            as u32;
        let features = wgpu::Features::empty();
        let limits = exposed.capabilities.limits.clone();
        let dev_ext = exposed.adapter.required_device_extensions(features);
        let mut phd = exposed.adapter.physical_device_features(&dev_ext, features);
        let ext_names: Vec<*const std::ffi::c_char> = dev_ext.iter().map(|e| e.as_ptr()).collect();
        let priorities = [1.0f32];
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(family)
            .queue_priorities(&priorities)];
        let info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queues)
            .enabled_extension_names(&ext_names);
        let info = phd.add_to_device_create(info);
        let raw_dev = instance
            .create_vulkan_device(system, gipa, phys_raw, &info as *const _ as *const _)
            .map_err(err("the Vulkan device (runtime)"))?
            .map_err(|r| Error(format!("the Vulkan device: {:?}", vk::Result::from_raw(r))))?;
        let vk_device =
            ash::Device::load(vk_instance.fp_v1_0(), vk::Device::from_raw(raw_dev as _));
        let open = exposed
            .adapter
            .device_from_raw(
                vk_device,
                None,
                &dev_ext,
                features,
                &limits,
                &wgpu::MemoryHints::default(),
                family,
                0,
            )
            .map_err(|e| Error(format!("wgpu on the runtime's Vulkan device: {e}")))?;
        let wgpu_instance = wgpu::Instance::from_hal::<Vulkan>(hal_instance);
        let info = exposed.info.clone();
        let adapter = wgpu_instance.create_adapter_from_hal(exposed);
        let (device, queue) = adapter
            .create_device_from_hal(
                open,
                &wgpu::DeviceDescriptor {
                    label: Some("afm vr"),
                    required_features: features,
                    required_limits: limits,
                    ..Default::default()
                },
            )
            .map_err(|e| Error(format!("the wgpu device: {e}")))?;
        Ok(Gpu {
            wgpu_instance,
            device,
            queue,
            adapter,
            info,
            vk_instance: raw,
            vk_physical: phys_raw,
            vk_device: raw_dev,
            family,
        })
    }
}

/// A swapchain image as a wgpu texture (the runtime's: never freed here).
unsafe fn wrap_image(
    device: &wgpu::Device,
    image: u64,
    size: (u32, u32),
    format: wgpu::TextureFormat,
) -> Result<wgpu::Texture, Error> {
    use ash::vk::{self, Handle};
    use wgpu::hal::api::Vulkan;
    let extent = wgpu::Extent3d {
        width: size.0,
        height: size.1,
        depth_or_array_layers: 1,
    };
    unsafe {
        let hal_device = device
            .as_hal::<Vulkan>()
            .ok_or_else(|| Error("the wgpu device is not Vulkan".into()))?;
        let hal_tex = hal_device.texture_from_raw(
            vk::Image::from_raw(image),
            &wgpu::hal::TextureDescriptor {
                label: Some("afm eye"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUses::COLOR_TARGET,
                memory_flags: wgpu::hal::MemoryFlags::empty(),
                view_formats: Vec::new(),
            },
            Some(Box::new(|| {})),
            wgpu::hal::vulkan::TextureMemory::External,
        );
        drop(hal_device);
        Ok(device.create_texture_from_hal::<Vulkan>(
            hal_tex,
            &wgpu::TextureDescriptor {
                label: Some("afm eye"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            },
            wgpu::TextureUses::UNINITIALIZED,
        ))
    }
}
