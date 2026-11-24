# axross-files-matrix

The data on your mountpoints as a 3D city you fly through - Matrix style,
with real file access. Written in Rust (wgpu and egui), a companion of
[axross](https://github.com/c0decave/axross).

![Flying over a city of 200 000 files under the digital rain](https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/matrix.png)

- **Every mountpoint is an island** - the local disks, every mount the
  system shows (pseudo file systems hidden), and, when axross is installed,
  every remote backend of its MCP server (SFTP, S3, WebDAV, ...)
- **Folders are districts, files are buildings** - a squarified treemap by
  bytes with streets between the districts; a building's footprint and
  height by its size, its colour by its type, its glow by how recently it
  changed
- **The machine is an island too** - the mainboard as the ground plan, the
  processor's cores as towers lit by their load, the memory's modules in
  their slots, the PCIe cards, the disks - and a beam of light from each
  disk to the islands that live on it
- **Huge trees** - the walk streams in the background and the city grows
  while you watch; far districts are single blocks that open as you come
  near (unread folders are read then); the last walk is cached, so the city
  stands at once on the next start
- **Fly** - free flight with WASD and the mouse, or orbit and map; flights
  that keep above the roofs; teleport to islands, districts, saved spots
  (1-9) and search hits
- **Teleport to other systems** - every connection saved in axross's
  connection manager, of any protocol axross has a backend for (SSH/SFTP,
  NFS, SMB, S3, WebDAV, cloud drives, phones, mail, databases, git, ...):
  chosen in the Teleport menu, it is connected through axross, its island
  rises at once and is walked while the camera flies there
- **Find, inspect, open** - search by name or glob, hits as pillars of
  light; details and a preview of text, images and bytes; open in axross or
  with the system's program
- **Read-only** - nothing on any disk is changed in this release (file
  operations with pick-up-and-fly come later)
- **Guarded against flashes** - the picture is measured on the GPU and
  veiled where it would flash more than three times a second, as in
  [axross-amp](https://github.com/c0decave/axross-amp)
  ([Photosensitivity](docs/FLASH_SAFETY.md))

> **Photosensitivity warning.** The city moves: digital rain, flights, the
> teleport's warp. The picture is guarded against flashes (WCAG 2.3.1 and
> 2.3.2: at most three flashes a second, no saturated red flashes), but it
> is not guaranteed safe for everyone. *Settings › Reduce motion* stops the
> rain and the warp. If you or anyone watching has epilepsy or feels
> unwell, stop.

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
    <td colspan="2"><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/demo.png" alt="The demo: a made-up home folder, NAS, cloud bucket and computer seen from above"></td>
  </tr>
</table>

<sub>The cities in the pictures are made-up trees (`--synthetic`), the
machine a made-up one; the pictures are rendered by the tests
(`AFM_SHOTS=docs cargo test --test screenshots`; the last one is the
demo's own town, `--demo`: `AFM_SHOTS=docs cargo test --test demo`).</sub>

## Install

Each [release](https://github.com/c0decave/axross-files-matrix/releases)
has the files and their `SHA256SUMS` (signed by the maintainer):

| System | File |
|---|---|
| Linux x86_64 | `axross-files-matrix-X.Y.Z-x86_64.AppImage`, or the `.tar.gz` (glibc 2.34 or later) |
| macOS (Apple silicon and Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |

Or with cargo: `cargo install axross-files-matrix`.

It needs a GPU that Vulkan, Metal, DirectX 12 or OpenGL can reach (a
software renderer works, slowly).

For other systems install axross (see *With axross* below). Without it:
local folders and mounts only - everything else works.

## With axross

[axross](https://github.com/c0decave/axross) is the file manager this city
belongs to. With **axross 0.15.186 or newer** (the next axross release:
0.15.185 is the latest so far) the city does more:

| What | How | Needs |
|---|---|---|
| Other systems as islands | axross's MCP server lists its backends and the saved connections of its connection manager; Teleport (T) opens them (read-only, no secret ever asked for or kept) | the MCP server |
| *Open in axross* (O) | `axross -- PATH`, and for a system `axross --profile=NAME -- PATH` | axross 0.15.186+ on the PATH |
| Unlocking a system that needs a password | `axross --connection-manager=NAME` opens axross's connection manager, where it is stored | axross 0.15.186+ |

The MCP server is found in this order: the command in *Settings › Server
command*; `axross-headless-mcp` on the PATH (`pip install
axross-headless-mcp`); `axross --mcp-server` (axross itself); `uvx
--offline axross-headless-mcp` (a package uv already has - Settings can let
uv fetch it). Nothing goes through a shell. *Sources* says what was found:
the axross program and whether it can open paths, the MCP server's name,
version, tool count and the command it was started with - or that it was
not found, and how to install it. A server that ends is noticed and started
again (after 2, 4, 8 ... seconds); the systems that were open open again
with it, on their islands. One that keeps ending within a minute of its
start is left after five tries, said in Sources (*try again*).

## GPU

The city is drawn by [wgpu](https://wgpu.rs) - Vulkan, Metal, DirectX 12
or OpenGL, whichever the system has; no vendor's own toolkit is needed.
The dedicated GPU is preferred (*Settings › GPU*: automatic, high
performance, low power - from the next start). The status line says what
draws the city (`Vulkan · <adapter>`), and says so calmly when it is a
software renderer (llvmpipe, lavapipe, WARP): that works, a few frames a
second.

Overrides, for a start from a terminal:

| Variable | |
|---|---|
| `WGPU_BACKEND` | the API: `vulkan`, `metal`, `dx12`, `gl` |
| `WGPU_ADAPTER_NAME` | a part of the adapter's name, e.g. `nvidia`, `radeon`, `intel` |
| `WGPU_POWER_PREF` | `high` or `low` (when the setting is automatic) |

`axross-files-matrix --adapters` lists every adapter wgpu finds, API by
API, and the one it would draw with - to paste into a bug report. A laptop
with two GPUs (Optimus, PRIME) shows OpenGL programs only the integrated
one: when the setting prefers the dedicated GPU, the program asks for it
before its graphics start - NVIDIA's own driver through PRIME render
offload (`__NV_PRIME_RENDER_OFFLOAD`, its GLX, EGL and Vulkan vendor), a
Mesa driver through `DRI_PRIME` - unless these variables are set already;
if no window comes of it, it starts again without them. The help window
(H) says what was found and used, and when OpenGL draws although Vulkan is
there or would be with its driver (Mesa: `mesa-vulkan-drivers`; the Vulkan
loader: `libvulkan1`).

`axross-files-matrix --benchmark` measures it on your machine: a city of
200 000 files flown through for 600 frames offscreen (into a texture: no
window, no vsync, each frame waited for with a fence), with the adapter,
the variant it ran, the boxes and draw calls per frame, the CPU side and
the whole frame as median, p95 and p99, and the GPU's own time where the
backend has timestamp queries (`--json` for the numbers, `--all` to draw
every building with no level of detail, `--size 3840x2160`, `--no-msaa`,
`--no-bloom`, `--no-guard`, `--no-sky`, `--no-post` to see what each part
costs). An option it does not know is an error, with the one likely meant.

## Use

```sh
axross-files-matrix                 # every mountpoint, axross's backends, the machine
axross-files-matrix ~/projects /srv # islands of these folders only
axross-files-matrix --synthetic 200000   # a made-up city, to look at
axross-files-matrix --dump-city DIR --json   # the city as JSON, no window
axross-files-matrix -- -odd-name    # after `--` every argument is a folder
```

`--help` lists every option. Started from a terminal it goes to the
background (`--foreground` keeps it there).

**Sources** (the bar's button) lists the islands with what their walks
found. A folder is added there by its path (`~` is the home folder): it is
walked at once and is an island again at every start until it is taken
out with *remove*. One island a folder: the same folder again (through a
link or `..` too), a folder inside an island and one that holds an island
are refused with the reason. A walk under way can be stopped (*stop*: what
it found stays) and read again (*walk again*).

### Controls

| Key / mouse | |
|---|---|
| W A S D (arrows) | fly forward, left, back, right |
| Q / E | turn left / right (orbit: round the point), eased in and out |
| Space / C | up / down (Page Up / Page Down too; Ctrl held alone is down) |
| Shift | five times as fast, turns faster (the speed grows with the height) |
| wheel | flight speed factor; in orbit: zoom |
| right drag | look around (fly) / turn (orbit) |
| M | capture the mouse to look (Esc lets go) |
| Esc | let the mouse go, close the Teleport menu, Help, Settings, Sources, give a connect up, clear the choice |
| F | free flight / orbit and map |
| drag, Shift+drag | orbit: turn, pan |
| click | choose (orbit: and fly there); double-click: fly there |
| / or Ctrl+F | search (text, or a glob like `*.iso`) |
| N / Enter | fly to the next hit (Shift: teleport) |
| T | teleport menu (typing filters it): other systems, islands, districts, spots, hits; Down/Up (or Tab) go through its rows, Enter takes one - from the filter, the first |
| 1 - 9, Ctrl+1 - 9 | jump to a saved spot, save one |
| Home | back to the first view (the biggest city, low) |
| Z | frame the chosen island whole (kept while it grows) |
| Overview | the map: the whole world from above (the bar's button) |
| O / Shift+O | open in axross / with the default program |
| L | the colour legend |
| H / F1 | help |
| F9 | anonymous mode: every name made up or hidden (also `--anonymous[=hide\|replace]`, the bar's badge, Settings) |

**Other systems.** The Teleport menu (T) lists every connection saved in
axross's connection manager, with its protocol, host and state (not open,
connecting, walking, open, failed with the reason); the filter at its top
searches the systems, islands, districts, spots and hits at once. *go*
connects one through axross's MCP server (started read-only with its
`remote` tool group; Sources says the command line), raises its island at
once - "connecting…" - and flies there; a connect has a time limit, and
*cancel* (or Esc) gives it up. A failure stays on the island and in the
menu, with *retry*. The protocols come from axross's own registry at run
time: a family has its sign and colour (shell logins, shares, cloud stores,
phones, mail, databases, version control), any other protocol the generic
look. A backend that tells no sizes gets equal footprints and says so; mail
stores, databases and slow backends are read folder by folder as you come
near. A saved spot (Ctrl+1-9) inside a system opens it again when you jump
to it. *close* ends a system (axross's server keeps at most 8 open; when
they are taken, the window says which and offers to close the one visited
longest ago). The matrix never asks for or keeps a password: a system that needs
one axross has not stored says "needs unlocking in axross" and opens
axross's connection manager (`axross --connection-manager=NAME`, 0.15.186
and later), where it can be stored.

**Opening.** *Open in axross* needs axross 0.15.186 or later (it is asked
once whether it takes a path: `axross -- PATH`, and for a remote backend
`axross --profile=NAME -- PATH`); an older axross is said to be too old and
nothing else is started in its place. *Show in file manager* opens the
file's folder and runs nothing. *Open* hands the file to the system's
default program: everyday files (text, source code, documents, archives,
pictures, sound, video, PDFs) open at once when their first bytes agree
with their name. A program, a script, a desktop entry, a shortcut, an
executable, a link, a pipe or a device, content under a false name (a web
page called `.png`, a zip called `.jpg`), or anything on a removable
medium or a network file system asks first and offers the file manager
instead. A type the program does not know asks too, and can be told not
to ask again (Settings › Opening undoes it).

### What you see

- **Islands**: the machine in the middle, the local mounts in a ring round
  it, axross's remote backends further out (bluish). The beams run from a
  disk on the machine's island to the islands on it.
- **Buildings**: colour by type - source code bright green, documents pale,
  images teal, video lime, audio mint, archives gold, programs deep green,
  data blue, configuration soft green. Recently changed files glow and
  have more lit windows.
- **Blocks**: a far district drawn as one block in the colour of what fills
  it most, as high as the 90th percentile of its buildings, its tallest
  still standing as towers; far away the city is drawn a little higher
  (its relief readable from across it). Dashed outlines: a folder not read yet. Amber outlines: a folder
  that could not be read. The legend in the view's corner says all of this
  (L hides it).
- **Sizes**: by the space a file takes on the disk (a sparse 4 GB file is
  small), every file with a least footprint; a setting sizes by length.

### Names in every script

egui's own fonts draw Latin, Greek and Cyrillic. For Chinese, Japanese,
Korean, Arabic, Hebrew, Indic scripts, Thai and symbols the window looks
among the system's fonts (on a thread of its own, a few seconds at most)
and adds what it finds - on Linux for example the packages
`fonts-noto-cjk` and `fonts-noto-core`. `AFM_FONT_DIRS` names more folders
to look in. A character no font has is drawn as a box.

### The demo

`axross-files-matrix --demo` (or *Start the demo* in Sources, on the empty
screen, or offered once at the first start) flies through a made-up town
and computer - nothing is read from the disks or the machine, no MCP
server is started: a laptop's home folder (photos by year and month,
music by artist and album, projects with a `node_modules` of tens of
thousands of tiny files, a folder sixty deep, a corner changed a moment
ago that glows), a NAS (films, series, backups with one file of a
terabyte - the tallest tower), and as systems in the Teleport menu a web
server over SSH and a cloud bucket (open), a phone (slow to connect), a
printer that needs unlocking, an old FTP server whose connect fails. The
computer has sixteen cores at work, its memory, disks tied by beams to the
home folder and the NAS. A tour (with captions) shows the program by
itself until a key or a click takes over; *Tour* in Sources starts it
again. Search, the inspector, previews (of made-up content) and the
Teleport menu work as anywhere; Open says it is a demo file. A *DEMO*
badge stands in the bar. `--demo-scale F` makes the town F times as big.
The same seed makes the same town.

### Anonymous mode

For screenshots, recordings and showing the program: `--anonymous` (or
F9, the *anonymous* badge in the bar, or *Settings › Anonymous from the
start*) shows a made-up name for every file and folder (`--anonymous=hide`:
no names at all, a word for each - "folder", "image"). Made-up names stay
the same while you fly, keep the kind of a file (a `.heic` is shown as a
`.jpg`: the colours and the legend still say what they say) and about
its length, and are made with a key drawn at random each start (or kept
in the settings: *the same made-up names at every start*) - they cannot be
worked back from the name. It covers the names on the buildings and
districts, the islands' titles (mountpoints, devices), the tooltips, the
inspector (the path, the machine's model and serial strings, its host;
sizes and dates stay), the Teleport menu (saved connections, hosts,
users, spots), Sources, the status line, the messages, and
`--dump-city --anonymous`. The search, the preview and Open are off while
it is on (they would find, show or open the real names). It is a way of
showing, not encryption: the walk cache and the settings on the disk keep
the real names; what a program you start shows (axross, a file manager)
is its own.

### Settings

In the configuration folder (`~/.config/axross-files-matrix/settings.json`
on Linux): read-only (the only mode in this release), the question before
the flight, pseudo file systems and bind mounts, the machine's island,
sizes on the disk or by length, axross's server and its command, the walk
cache (its size and age, whether removable, network and remote islands are
kept, a button that clears it), the look (labels, rain, bloom, scanlines,
smooth edges, frames a second while idle, reduce motion), the mouse,
updates. A file that cannot be read is set aside, not fatal. The walk
cache lives in the cache folder (`~/.cache/axross-files-matrix/`), a
folder and files only you can read.

## Building

```sh
cargo build --release
cargo test
cargo run --release -- --benchmark    # frame times on this machine's GPU
cargo run --release -- --benchmark 200000 --flat   # one folder of 200 000 files
cargo run --release --example bench   # also the walk, the layout and the memory
```

What the bench measures with 200 000 files: the city is laid out in about
30 ms on its own thread; the level of detail picks 25 000 - 60 000 boxes a
frame in 0.1 - 2 ms (all 200 000 buildings opened: about 1 ms); every box
is one instance of a single draw call. Walking a real tree of 200 000
files (warm, four readers) takes about 0.35 s. The window keeps its own
work per frame near 1 ms; the frame rate then depends on the GPU (a
software renderer - Mesa's llvmpipe - needs 0.2 s for a 1080p frame).

Rust 1.95 or later (what egui 0.37 and wgpu 30 need). Linux needs nothing beyond a C compiler (for `ring`);
the tests render with any wgpu adapter (Mesa's lavapipe on CI).

Releasing: [docs/RELEASING.md](docs/RELEASING.md). What the city costs
and how it is measured (`--benchmark`, `tests/perf.rs`):
[docs/PERFORMANCE.md](docs/PERFORMANCE.md).

## Licence

Apache-2.0 ([LICENSE](LICENSE)); what it is built from:
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
