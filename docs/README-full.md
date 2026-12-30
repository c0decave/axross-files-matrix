**English** · [Deutsch](README-full_de.md) · [Polski](README-full_pl.md) · [Español](README-full_es.md)

# axross-files-matrix - the full README

The data on your mountpoints as a 3D city you fly through, with real file
access. Rust (wgpu and egui), a companion of
[axross](https://github.com/c0decave/axross). The short README, with the
quickstart: [README](../README.md). This page is the overview; each section
links to its topic file with every detail.

> **Photosensitivity warning.** The city moves: digital rain, flights, the
> teleport's warp. The picture is guarded against flashes (WCAG 2.3.1 and
> 2.3.2: at most three flashes a second, no saturated red flashes), but it
> is not guaranteed safe for everyone - and *Vivid motion* (off unless you
> confirm its warning) is outside that guarantee. *Settings › Reduce
> motion* stops the rain and the warp. If you or anyone watching has
> epilepsy or feels unwell, stop. Details: [FLASH_SAFETY.md](FLASH_SAFETY.md).

## Contents

| Section | Details |
|---|---|
| [At a glance](#at-a-glance) | |
| [Install](#install) | [INSTALL.md](INSTALL.md) |
| [Use](#use) - [Controls](#controls) | [KEYS.md](KEYS.md), [SETTINGS.md](SETTINGS.md) |
| [What you see](#what-you-see) | [CITY.md](CITY.md) |
| [Other systems and opening](#other-systems-and-opening) - [With axross](#with-axross) | [SYSTEMS.md](SYSTEMS.md) |
| [The viewer](#the-viewer) | [VIEWER.md](VIEWER.md) |
| [The demo](#the-demo) - [Anonymous mode](#anonymous-mode) | [DEMO.md](DEMO.md) |
| [Settings](#settings) | [SETTINGS.md](SETTINGS.md) |
| [VR](#vr) - [Privacy in VR](#privacy-in-vr) | [VR.md](VR.md), [VR-LINUX.de.md](VR-LINUX.de.md) |
| [GPU](#gpu) | [GPU.md](GPU.md) |
| [Troubleshooting](#troubleshooting) | [TROUBLESHOOTING.md](TROUBLESHOOTING.md) |
| [Logs and crash reports](#logs-and-crash-reports) | [LOGS.md](LOGS.md) |
| [Building](#building) | [BUILDING.md](BUILDING.md), [PERFORMANCE.md](PERFORMANCE.md), [RELEASING.md](RELEASING.md) |
| [Screenshots](#screenshots) - [Licence](#licence) | |

## At a glance

- **Every mountpoint is an island** - local disks, every mount the system
  shows (pseudo file systems hidden), and with axross every remote backend
  of its MCP server (SFTP, S3, WebDAV, ...). `/dev`, `/proc` (processes by
  memory) and a shallow `/sys` are islands of their own: listed, never opened.
- **Folders are districts, files are buildings** - a squarified treemap by
  bytes with streets; footprint and height by size, colour by type, glow by
  how recently it changed.
- **True size and access at a key** - B: skyline, logarithmic or true size;
  P: colours by access (owner, what you may, set-id and world-writable in amber).
- **The machine is an island** - the mainboard as ground plan, cores as
  towers lit by their load, memory modules, PCIe cards, disks - and a beam
  from each disk to the islands on it.
- **Huge trees** - the walk streams in the background and the city grows
  while you watch; far districts are single blocks that open as you come
  near (unread folders are read then); 1024 levels deep (deeper folders
  shown, not entered); the last walk is cached, so the city stands at once
  on the next start.
- **Fly** - free flight (WASD and mouse) or orbit and map; flights keep above
  the roofs; teleport to islands, districts, saved spots (1-9) and search hits.
- **Teleport to other systems** - every connection saved in axross's
  connection manager, any protocol axross has a backend for (SSH/SFTP, NFS,
  SMB, S3, WebDAV, cloud drives, phones, mail, databases, git, ...).
- **Find, inspect, open, view** - search by name, glob or access; hits as
  pillars of light; previews; a viewer in the city; open in axross or with
  the system's program.
- **Read-only** - nothing on any disk is changed in this release (file
  operations with pick-up-and-fly come later).
- **Guarded against flashes** - as in
  [axross-amp](https://github.com/c0decave/axross-amp):
  - fine detail streaming past is calmed by its speed on the screen;
  - the picture as shown (the city and every bar, panel, dialog over it) is
    measured on the GPU and veiled where it would flash more than three
    times a second;
  - the window's own changes cross-fade, at most twice a second;
  - above 60 Hz the window is shown as a 60 Hz display shows it (a faint
    trail of about 15 ms);
  - the tests hold it to an independent meter at 60, 120 and 240 frames a
    second in three window sizes ([FLASH_SAFETY.md](FLASH_SAFETY.md)).

## Install

- Linux (AppImage, tar.gz, a VR build), macOS (universal dmg), Windows
  (zip) from the [releases](https://github.com/c0decave/axross-files-matrix/releases),
  or `cargo install axross-files-matrix`.
- Every file is in the maintainer-signed `SHA256SUMS`.
- Needs a GPU reachable by Vulkan, Metal, DirectX 12 or OpenGL.
- macOS is not notarised: *Open Anyway* once.
- One update check a day to GitHub, only after you say so; *Settings › Updates*: ask first, always or never.

Every file, the macOS steps and the update check: [INSTALL.md](INSTALL.md).

## Use

```sh
axross-files-matrix                      # every mountpoint, axross's backends, the machine
axross-files-matrix ~/projects /srv      # islands of these folders only
axross-files-matrix --demo               # a made-up town (see The demo)
```

- `--help` lists every option; from a terminal it goes to the background
  (`-F` keeps it there).
- **Sources** (the bar's button) lists the islands; add or remove folders,
  stop a walk or walk again.
- Every option, `--dump-city`, `--synthetic` and Sources: [SETTINGS.md](SETTINGS.md).

### Controls

- **Fly**: W A S D, Q / E turn, Space / C up and down, Shift faster, right
  drag looks; F switches to orbit and map.
- **Find**: click chooses, / searches (N next hit), T teleports, 1 - 9 saved
  spots, Home back.
- **Look**: B heights, P access colours, L legend, V views a file, F9
  anonymous mode.
- **Open**: O in axross, Shift+O with the default program.
- **Help**: H or F1; Ctrl+Q (⌘Q) quits.

Every key and the quit rules: [KEYS.md](KEYS.md).

## What you see

- **Islands**: the machine in the middle, local mounts round it, axross's
  remote backends further out; beams from each disk to its islands.
- **Buildings** coloured by type, glowing when recently changed; far
  districts become blocks.
- **Designs**: Matrix (default), *Hackers*-style Datastream, *Tron*-style
  Lightgrid - switched live, each within the flash rule on its own.
- **Heights** (B): skyline, logarithmic or true size (10 GB stands 1000x as
  high as 10 MB).
- **Colours** (P): by type or by access - whose, what you may, set-id and
  world-writable in amber; search words like `is:setuid`, `owner:root`.
- **The system's own trees**: `/dev`, `/proc` (processes by memory) and
  `/sys` - listed, never opened or written.

Colours, designs, heights, access and search words: [CITY.md](CITY.md).

## Other systems and opening

- **Teleport (T)** lists every connection saved in axross and connects
  through axross's MCP server, read-only.
- **No password is asked for or kept**: a locked system opens axross's
  connection manager.
- **Open** (O in axross, Shift+O the default program) opens everyday files
  at once and **asks first** for programs, links, devices, false names,
  removable or network media and unknown types.

Details: [SYSTEMS.md](SYSTEMS.md).

### With axross

[axross](https://github.com/c0decave/axross) is the file manager this city
belongs to. With **axross 0.15.186 or newer**:

- its remote systems are islands (through its MCP server);
- *Open in axross* (O) opens a file or folder in it;
- a system needing a password is unlocked in its connection manager.

How the MCP server is found and restarted: [SYSTEMS.md](SYSTEMS.md#with-axross).

## The viewer

- **V** opens the chosen file in the city: a panel beside its building.
- Pictures, text and code, PDF text, sound and video facts, archives,
  SQLite tables, hex - by content, not name.
- Reads from the disk or any axross backend; nothing is run or written.
- **Hostile files** are held to budgets (time, memory, sizes); on Linux in a
  limited process of its own.
- Off in anonymous mode; unreadable files (by the access view) not shown.

Details, budgets and fonts: [VIEWER.md](VIEWER.md).

## The demo

- `--demo` (or *Start the demo* in Sources) flies through a made-up town,
  computer and systems, with a captioned tour.
- Nothing is read from the disks or the machine; no MCP server starts; its
  settings stay in memory.

### Anonymous mode

- `--anonymous` or F9: every name made up (*replace*) or a word per item
  (*hide*), for screenshots and recordings.
- Search, preview, viewer and Open are off while it is on.
- A way of showing, not encryption: the cache and settings keep real names.

Both in full: [DEMO.md](DEMO.md).

## Settings

- Stored in `settings.json` (`~/.config/axross-files-matrix/` on Linux);
  the walk cache in `~/.cache/axross-files-matrix/`.
- Groups: mode, islands, city, axross, walk cache, look, other.
- **Vivid motion** (off by default) is outside the flash guarantee and asks
  first; *Reduce motion* overrides it.

Every setting: [SETTINGS.md](SETTINGS.md#settings).

## VR

*A preview since 0.2.0, Linux only.* `axross-files-matrix --vr` (a `vr`
build) shows the program in a headset through OpenXR.

- **Not yet run on a real headset** - tested headless and on a simulated one.
- **Before you put it on**: take it off if unwell; start seated with
  teleports and snap turns; clear the play area.
- The headset has what the window has, on a panel of tabs (left menu button).
- Monado, WiVRn, SteamVR; Index, Touch, Pico, WMR, Vive controllers.
- No Vivid motion in VR; both eyes measured by the flash guard.

Commands, panel, controllers, comfort: [VR.md](VR.md); German guide:
[VR-LINUX.de.md](VR-LINUX.de.md).

### Privacy in VR

- Local folders only by default: no MCP server, no update check, no socket.
- axross's remote systems only when asked (`--vr --axross`).
- The runtime gets the eyes' pictures and nothing else; no telemetry crate,
  no vendor SDK.
- Headsets and runtimes see what they show (Meta, Pico, SteamVR) - which is
  most private: [VR.md](VR.md#privacy-in-vr).

## GPU

- Drawn by wgpu: Vulkan, Metal, DirectX 12 or OpenGL; the dedicated GPU is
  preferred (*Settings › GPU*).
- Two-GPU laptops: it asks for the dedicated GPU itself (PRIME, `DRI_PRIME`).
- `WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF` override the choice.
- `--adapters` says what it finds; `--benchmark` measures frame times.

Details and benchmark options: [GPU.md](GPU.md).

## Troubleshooting

- **No window, or a slow one**: paste `axross-files-matrix --adapters` into
  the bug report.
- **Things flicker**: run with `--debug-lod` and send 10 s of its output.
- **The picture dims for a moment**: the flash guard veiled a part about to
  flash.

- **The window hangs**: `kill -USR1 <pid>` writes every thread to `crash.log`; attach it.

How to read `--debug-lod`: [TROUBLESHOOTING.md](TROUBLESHOOTING.md).

## Logs and crash reports

- **Log**: `axross-files-matrix.log` in `~/.local/state/axross-files-matrix/logs/` (macOS
  `~/Library/Logs/axross-files-matrix/`, Windows `%LOCALAPPDATA%\axross-files-matrix\logs\`);
  `--debug` writes more, also to the terminal.
- **crash.log** beside it: every start, every panic with its stack.
- **A hang**: `kill -USR1 <pid>` writes every thread there and the window goes on (Windows: a
  named event); the window's watchdog writes one dump by itself after 5 s without an answer.
- Private (0600), no file contents or typed text; attach `crash.log` to a bug report.

Paths, the dump, the watchdog, reading a stack: [LOGS.md](LOGS.md).

## Building

```sh
cargo build --release
cargo build --release --features vr                 # with VR (Linux)
cargo test
```

- Rust 1.95 or later; Linux needs only a C compiler.
- Benchmarks, speed figures and the screenshot tests: [BUILDING.md](BUILDING.md);
  [PERFORMANCE.md](PERFORMANCE.md); releasing: [RELEASING.md](RELEASING.md).

## Screenshots

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/city-200k.png" alt="A city of 200 000 files as the window first shows it"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/street.png" alt="Among the towers"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/city-small.png" alt="A small city beside the machine's island"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/hardware.png" alt="The machine's island: cores, memory, cards, disks"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/search.png" alt="Search hits as pillars of light"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/preview.png" alt="The inspect panel with a preview"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/teleport.png" alt="The teleport menu"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/teleport-systems.png" alt="The teleport menu with the systems of axross's connection manager"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream.png" alt="The Datastream design: towers of glowing text in deep blue space"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid.png" alt="The Lightgrid design: edge-lit blocks on a glossy neon grid"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream-street.png" alt="Datastream among the towers: their lines of text near by"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid-street.png" alt="Lightgrid among the blocks: their traced lines and roof rims"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/viewer.png" alt="The viewer: a PDF's pages beside its building"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/demo.png" alt="The demo: a made-up home folder, NAS, cloud bucket and computer seen from above"></td>
  </tr>
</table>

Made-up trees (`--synthetic`) on a made-up machine, rendered by the tests
([BUILDING.md](BUILDING.md#screenshots)).

## Licence

Apache-2.0 ([LICENSE](../LICENSE)); what it is built from:
[THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md).
