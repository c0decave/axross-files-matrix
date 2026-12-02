//! VR (the `vr` feature, off by default): the city in a headset through
//! plain Khronos OpenXR - the `openxr` crate, the Khronos loader found at
//! run time, Vulkan through `XR_KHR_vulkan_enable2` and the city's own wgpu
//! renderer. No vendor SDK, no engine, no WebXR; every vendor extension
//! only where the runtime has it, with a Khronos fallback. Nothing in this
//! mode talks to a network: the files stay on the machine, the runtime
//! gets the eyes' pictures and nothing else (README, "VR").
//!
//! - [`angular`], [`guard`], [`measure`]: the flash guard in VR - both
//!   eyes, ten-degree fields, one veil, the head's turn told exactly
//!   (docs/FLASH_SAFETY.md, "In VR");
//! - [`pose`]: turns, poses and the eyes' projections.

pub mod angular;
pub mod guard;
pub mod measure;
pub mod pose;
