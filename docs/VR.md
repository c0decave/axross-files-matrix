**English** · [Deutsch](VR_de.md) · [Polski](VR_pl.md) · [Español](VR_es.md)

# VR

Back to the [full README](README-full.md#vr). German guide:
[VR-LINUX.de.md](VR-LINUX.de.md).

*A preview since 0.2.0, Linux only.* `axross-files-matrix --vr` shows the
program in a headset through the desktop's OpenXR runtime - plain Khronos
OpenXR, no vendor SDK, no engine.

- **Get it**: the release's `...-linux-x86_64-vr.tar.gz` (the other files
  have no VR; the updater fetches the window's build), or build with the
  `vr` feature (off by default).
- **State: not yet run on a real headset.** Tested headless and on Monado's
  simulated headset in CI, on a software renderer (lavapipe). Headsets,
  runtimes and controllers below are what it is written for, not tried on.
  Windows untested; macOS has no runtime.
- **Before you put it on**:
  - epilepsy or unwell - take it off (the flash guard is no promise for
    every eye and headset);
  - motion sickness: start seated, with teleports and snap turns (the
    defaults), stop at the first discomfort;
  - clear the play area and set up the runtime's boundary.

```sh
cargo build --release --features vr
axross-files-matrix --vr                # what the window shows
axross-files-matrix --vr ~/src          # these folders alone
axross-files-matrix --vr --demo         # a made-up city: nothing of this machine's read
axross-files-matrix --vr --seated       # a standing player's height, seated
axross-files-matrix --vr --axross       # axross's remote systems too (kept once asked)
axross-files-matrix --vr --full-detail  # the runtime's full picture size, 4 samples a pixel
```

## The panel

The headset drives the window's core and has what the window has: every
island, the walk cache, search, inspector, viewer, Teleport, Sources,
Settings, legend, saved spots. The panel (left menu button) has these tabs,
used with the trigger:

| Tab | What it does (the window's key) |
|---|---|
| Islands | each island: Go (seen whole), Frame (Z); Home; the world from above |
| Teleport | the Teleport menu (T), filter typed on the panel's keyboard; spots (1..9, Ctrl+1..9) shared with the window - one inside a remote system opens it |
| Sources | list, add a folder (typed on the panel's keyboard), remove, stop, walk again |
| Inspector | Teleport here, See the island, View here; Open, Show in file manager, Open in axross - **on the PC's desktop**, with the window's questions first |
| Search | names and access terms (`is:setuid`, `is:world-writable`, `owner:root`, ...); next and previous hit (N) |
| Viewer | the window's viewer |
| Map | the world from above; the trigger on it teleports there |
| Legend | the colour legend (L); its rows switch heights (B) and colours (P) and search access terms |
| Settings | the window's Settings, shared (heights, colours, rain, bloom, sizes, pseudo file systems, reduce motion, ...) |
| Comfort | smooth motion, vignette, blink, seated or standing, panel following, design, low detail, anonymous names, axross's remote systems, Leave VR (asked once more; ends the program) |

**In VR**: what the pointer is on is said at the panel's foot (no labels
over the city); no scanlines; the headset sets the frame rate; Reduce
motion turns smooth motion off; the update check stays the window's.

## Runtimes and controllers

- **Linux runtimes**: Monado (Index, Vive, WMR and others), WiVRn (Quest,
  Pico, streamed), SteamVR; a Quest also via Steam Link or ALVR.
- **Windows** (SteamVR, Virtual Desktop, Horizon Link) untested - the `vr`
  feature is built for Linux only.
- Needs Vulkan (`XR_KHR_vulkan_enable2`); asks for OpenXR 1.1, takes 1.0.
- **Controllers**: Khronos simple controller everywhere; own bindings for
  Index, Touch (Quest 2/3/3S/Pro), Pico 4 / Neo 3, WMR / HP Reverb G2, Vive
  wand (vendor profiles only where the runtime has the extension).

| Action | Control |
|---|---|
| Point and choose | trigger |
| Aim a teleport | right stick ahead (let go: there) |
| Snap turn 45° | left/right on the stick |
| Panel | the left menu button (Index: left B) |
| Teleport where the right hand points | A on the right (Index, Touch, Pico, HP), right trackpad click (WMR), right menu button (Vive wand, simple controller - which has no stick: snap turns from the panel) |

## Comfort and detail

- Teleport and snap turns by default; smooth flight and turns in the panel,
  with a vignette.
- Seated lifts the head 0.45 m (kept across teleports; a runtime with no
  floor puts the head at 1.6 m and seated lifts nothing).
- The panel stays put; "The panel follows me" glides it back, "Bring the
  panel here" once.
- At most two cuts a second for teleports, snap turns and Go; at most two a
  second for heights, colours or design changes (four together, measured
  within the rule). Search pillars change at most twice a second. No warp
  in VR.
- **Detail**: low detail by default (one sample a pixel, cheaper shading,
  eye pictures a fifth smaller each way than recommended); `--full-detail`
  or the Comfort tab for full.

## Flash safety in VR

- **Designs**: Matrix, Datastream, Lightgrid (Comfort tab, shared), each
  measured at 72, 90 and 120 Hz, guard off and on, full and low detail; the
  guard itself held at 72, 80, 90, 120, 144 Hz; designs not measured at 80
  or 144 Hz ([FLASH_SAFETY.md](FLASH_SAFETY.md#in-vr), "Not claimed in VR").
- **Smooth flight's boost needs the vignette**: without it flight stays at
  12 m/s; boosted (48 m/s) the view's edges pass the flash rule unless
  vignetted.
- **No Vivid motion in VR**: in a headset's view it flashes past the rule.
- **The guard** measures both eyes on 10-degree fields of the head's angles,
  lays the same veil on both, tells a head turn from its pose; everything
  shown, panels too, is measured ([FLASH_SAFETY.md](FLASH_SAFETY.md#in-vr)).

## Privacy in VR

What this program guarantees, in VR as in the window:

- **Files stay on this machine - unless you ask for axross.**
  - By default `--vr` reads local folders and mounts only: no MCP server
    (the demo's never), no update check, no socket of its own (tests read
    the VR sources and run the core as a headset does to hold it to that).
  - A mount that is itself on a network (NFS, SMB, sshfs) is an island like
    any other - its traffic is that file system's; Sources removes it.
- **axross's remote systems, on request**: the Comfort tab's "axross's
  remote systems" (or `--vr --axross`) lets VR use axross's local MCP
  server; kept once asked, off from the same place. The update check stays
  out of VR either way.
- **The runtime gets the eyes' pictures and nothing else**; the panel's
  keyboard is the program's own (nothing typed goes to the headset's
  software).
- **Opening on the PC**: Open, Show in file manager and Open in axross start
  a program on the PC's desktop, never in the headset, with the window's
  questions first.
- **No telemetry crate**, any feature or platform: `Cargo.lock` is held to a
  deny-list in CI (`security/telemetry-denylist.txt`,
  `scripts/no_telemetry.py`), on top of the supply-chain review of every
  crate.
- **No vendor SDK**: only the Khronos OpenXR loader (found at run time) and
  the `openxr` bindings; vendor extensions only where offered, only for
  controllers.
- **Anonymous names** (Comfort tab) for casting and recording; the viewer
  then shows no content.

What it cannot change - the headset and runtime see what they show:

| Headset / runtime | What it sees or sends |
|---|---|
| **Meta Quest** | Horizon OS needs a Meta account and always sends "essential" data (device and app status, performance - including the running app's name, or the streaming client's with WiVRn or Steam Link); crash logs can carry hand and body poses; captures, casting and Meta AI see the display |
| **Horizon Link** on the PC | a Meta account there; Meta's closed runtime gets the pictures |
| **Pico** | needs a ByteDance account |
| **SteamVR** | comes with Steam's data collection |
| **Monado** with a wired headset | sends nothing |

- Most private: WiVRn from Linux, then Steam Link or ALVR (Valve's account
  and SteamVR's data policy).
- A streaming client or headset decides what happens to the video it gets -
  and the pictures show your file names.
