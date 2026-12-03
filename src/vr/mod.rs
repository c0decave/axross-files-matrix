//! VR (the `vr` feature, off by default): the city in a headset through
//! plain Khronos OpenXR - the `openxr` crate, the Khronos loader found at
//! run time, Vulkan through `XR_KHR_vulkan_enable2` and the city's own wgpu
//! renderer. No vendor SDK, no engine, no WebXR; every vendor extension
//! only where the runtime has it, with a Khronos fallback. Nothing in this
//! mode talks to a network: the files stay on the machine, the runtime
//! gets the eyes' pictures and nothing else (README, "VR").
//!
//! - [`session`]: the runtime, the GPU through it, the session's states;
//! - [`input`] and [`profiles`]: the controllers;
//! - [`locomotion`]: teleport and snap turns by default, smooth motion
//!   opt-in with a vignette;
//! - [`panel`]: egui's panels on quads in the world, pointed at;
//! - [`angular`], [`guard`], [`measure`]: the flash guard in VR - both
//!   eyes, ten-degree fields, one veil, the head's turn told exactly
//!   (docs/FLASH_SAFETY.md, "In VR");
//! - [`world`]: a frame on the window's own core (src/app/headset.rs:
//!   every island, the search, the inspector, the viewer - nothing on a
//!   network), [`desk`] its panel;
//! - `--vr` itself, OpenXR's frame loop: [`run`].

pub mod angular;
pub mod desk;
pub mod guard;
pub mod input;
pub mod locomotion;
pub mod measure;
pub mod panel;
pub mod pose;
pub mod profiles;
pub mod run;
pub mod session;
pub mod world;

#[cfg(test)]
mod tests {
    /// Nothing in the VR path talks to a network: no HTTP client, no
    /// socket, not the MCP client nor the updater (they stay in the
    /// window's program).
    #[test]
    fn nothing_in_the_vr_path_talks_to_a_network() {
        let sources = [
            ("angular.rs", include_str!("angular.rs")),
            ("desk.rs", include_str!("desk.rs")),
            ("world.rs", include_str!("world.rs")),
            ("app/headset.rs", include_str!("../app/headset.rs")),
            ("guard.rs", include_str!("guard.rs")),
            ("input.rs", include_str!("input.rs")),
            ("locomotion.rs", include_str!("locomotion.rs")),
            ("measure.rs", include_str!("measure.rs")),
            ("panel.rs", include_str!("panel.rs")),
            ("pose.rs", include_str!("pose.rs")),
            ("profiles.rs", include_str!("profiles.rs")),
            ("run.rs", include_str!("run.rs")),
            ("session.rs", include_str!("session.rs")),
            ("render/xr.rs", include_str!("../render/xr.rs")),
        ];
        // (spelled in parts: this file is not among the sources, but its
        // words should not read as uses either)
        let words = [
            ["ur", "eq"],
            ["std::", "net"],
            ["Tcp", "Stream"],
            ["Udp", "Socket"],
            ["crate::", "mcp"],
            ["crate::", "update"],
            ["crate::", "systems"],
            ["req", "west"],
            ["hyper", "::"],
            ["zb", "us"],
        ];
        for (name, src) in sources {
            for w in &words {
                let w = w.concat();
                assert!(!src.contains(&w), "{name} uses {w}");
            }
        }
    }
}
