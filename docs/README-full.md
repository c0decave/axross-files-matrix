# axross-files-matrix - the full README

Every feature, setting, the privacy and safety notes, building. The short
one, with the downloads and a quickstart: [README](../README.md).

The data on your mountpoints as a 3D city you fly through - Matrix style,
with real file access. Written in Rust (wgpu and egui), a companion of
[axross](https://github.com/c0decave/axross).

![Flying over a city of 200 000 files under the digital rain](https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/matrix.png)

- **Every mountpoint is an island** - the local disks, every mount the
  system shows (pseudo file systems hidden), and, when axross is installed,
  every remote backend of its MCP server (SFTP, S3, WebDAV, ...); `/dev`,
  `/proc` (its processes by memory) and a shallow `/sys` are islands of
  their own kind beside the machine - listed, never opened
- **True size and access at a key** - B: skyline, logarithmic or true
  size (a 10 GB file a thousand times as high as one of 10 MB); P: the
  colours by access (whose it is, what you may, set-id and world-writable
  in amber), with search words like `is:setuid`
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
  near (unread folders are read then), 1024 levels deep (folders below are
  shown, not entered); the last walk is cached, so the city stands at once
  on the next start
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
- **Guarded against flashes** - fine detail streaming past is calmed at
  the source by its speed on the screen, and the picture as shown is
  measured on the GPU and veiled where it would still flash more than
  three times a second, as in
  [axross-amp](https://github.com/c0decave/axross-amp) - the whole
  window: the city and everything drawn over and beside it (the bars, the
  inspector and its preview, the viewer, Help, Settings, the dialogs) are
  one guarded picture, and the window's own changes - a window opened, a
  preview swapped, a page turned - cross-fade, at most twice a second.
  Above 60 Hz the window is shown as a 60 Hz display shows it (a faint
  trail of about 15 ms). The tests hold the picture as shown to an
  independent meter at 60, 120 and 240 frames a second in three window
  sizes ([Photosensitivity](FLASH_SAFETY.md): exactly what is
  measured and what is not claimed)

> **Photosensitivity warning.** The city moves: digital rain, flights, the
> teleport's warp. The picture is guarded against flashes (WCAG 2.3.1 and
> 2.3.2: at most three flashes a second, no saturated red flashes), but it
> is not guaranteed safe for everyone - and the setting *Vivid motion*
> (off unless you confirm its warning) is outside that guarantee. *Settings › Reduce motion* stops the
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

<sub>The cities in the pictures are made-up trees (`--synthetic`), the
machine a made-up one; the pictures are rendered by the tests
(`AFM_SHOTS=docs cargo test --test screenshots`; the viewer's with
`AFM_SHOTS=DIR cargo test --test viewer_window pictures_of_the_viewer`,
saved as `docs/viewer.png`; the last one is the demo's own town,
`--demo`: `AFM_SHOTS=docs cargo test --test demo`).</sub>

## Install

Each [release](https://github.com/c0decave/axross-files-matrix/releases)
has the files and their `SHA256SUMS` (signed by the maintainer):

| System | File |
|---|---|
| Linux x86_64 | `axross-files-matrix-X.Y.Z-x86_64.AppImage`, or the `.tar.gz` (glibc 2.34 or later); with VR (a preview): `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple silicon and Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |

Or with cargo: `cargo install axross-files-matrix`.

It needs a GPU that Vulkan, Metal, DirectX 12 or OpenGL can reach (a
software renderer works, slowly).

**macOS**: the app is not notarised by Apple. The first start is refused
("cannot be verified"); open it once from *System Settings › Privacy &
Security › Open Anyway* (or Control-click it in the Finder and choose
*Open*). Check the download against the signed `SHA256SUMS` first.

**Updates**: by default the program asks GitHub's API (`api.github.com`)
at the start and then once a day whether a newer release is out, and says
so - one request, which names only the program and its version (GitHub
sees the address it comes from, as for any web request). *Settings ›
Updates* turns it off, or lets it fetch the new release, check its signed
`SHA256SUMS` against the key pinned in the program and put it in place for
the next start.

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

## Troubleshooting

- **The window hangs**: `kill -USR1 <pid>` writes every thread (its own with stacks) to
  `crash.log` (see [Logs and crash reports](#logs-and-crash-reports)); attach
  it to the bug report.
- **No window, or a slow one**: `axross-files-matrix --adapters` lists
  every GPU adapter and API found and the one used; paste it into a bug
  report (see [GPU](#gpu)).
- **Things flicker** (far below when flying high, at a district's edge):
  start with `--debug-lod`. A box over the view (and a line on stderr once
  a second) says how many districts and tiles change form a second (a
  block or its buildings), how many boxes are drawn, the eye's height, the
  near plane (the depth is reversed, with no far plane), MSAA, whether the
  view counts as moving, the height mode and the adapter with its API.
  Districts changing form many times a second while the view rests point
  at the level of detail; none while things flicker point at the depth,
  the anti-aliasing or the driver - say which in the report, with the
  lines. (A district that changes form grows into its buildings or sinks
  into its block over a third of a second - its block sinking as they
  rise - and high up a district must be a quarter past its threshold
  before it changes: in flight the changes are gradual.) The flicker high
  up was found to be shimmer: in a fast flight or a dive, the lit windows,
  specks and outlines of the city far below stream past a pixel or more a
  frame and alias - each pixel bright, dark, bright. That is what the fix
  targets: fine detail gives way to its mean light by how fast it passes
  on the screen (in every direction of flight, straight ahead too), the
  names on the buildings fade as they stream past, and a fast view is
  blended a little with its own slow average - a dive high up shimmers
  about a thirtieth of what it did at 120 and 240 frames a second
  (`tests/shimmer.rs`). If you still see flicker, run with `--debug-lod`
  and send 10 s of its output.
- **The picture dims for a moment**: the flash guard veiled a part of the
  picture that was about to flash ([docs/FLASH_SAFETY.md](FLASH_SAFETY.md)).

## Logs and crash reports

The log files are in

| | |
|---|---|
| Linux | `~/.local/state/axross-files-matrix/logs/` (`$XDG_STATE_HOME/axross-files-matrix/logs/` when that is set) |
| macOS | `~/Library/Logs/axross-files-matrix/` |
| Windows | `%LOCALAPPDATA%\axross-files-matrix\logs\` |

- `axross-files-matrix.log` - what the program does; `--debug` writes more, also to the terminal. Five
  files of at most 5 MB (`axross-files-matrix.log.1` … `.4`).
- `crash.log` - a line for every start (version, process id, time, platform), every panic with
  its place and stack, and the thread dumps below. It moves to `crash.log.1` at 1 MB.

The files are readable by you only (0600). They hold no file contents, typed text, messages or
passwords: thread names, the program's own step names and code addresses. The home folder is
written as `~`. (`~/.cache/axross-files-matrix/detached.log` is another file: what a start from a terminal said while it went to the background. `--vr` writes the log and crash.log too.)

**The window hangs?** Write every thread into `crash.log`, and the program goes on. The
window's thread comes with its stack; the program's other threads with their names, their steps
(`phases:`) and what the system says they wait on; threads of libraries likewise. Only the
window's thread is interrupted for its stack, so no other thread's work is disturbed (macOS:
every thread's stack, read while it is held for a moment):

```sh
kill -USR1 <pid>        # Linux, macOS; pgrep -f axross-files-matrix lists the pids
```

On Windows, in PowerShell, the line from crash.log's start line of that run (it lists every
thread by name, without stacks):

```powershell
[System.Threading.EventWaitHandle]::OpenExisting('Local\axross-files-matrix-diag-<pid>').Set()
```

When the window stops answering - a frame that does not end for 5 seconds, or, after 5 quiet
seconds, a frame asked for that does not come within 5 more - the program writes one such dump by itself and a warning to the log; once
per hang. `AXROSS_DIAG_STALL_SECS=N` changes the 5 seconds (`0`: off). A program stopped
(Ctrl+Z, a debugger) is not taken for a hang, and watching ends when the window closes.

The release programs carry no symbol names, so a stack shows `axross-files-matrix+0x1a2b3c`. Those offsets
match a build of the same version with `CARGO_PROFILE_RELEASE_STRIP=false`; `addr2line -f -C -e
<that build> 0x1a2b3c` (Linux) or `atos` (macOS) names the functions. The step names
(`phases: frame > ui > …`) usually say enough without that. Please attach `crash.log` to a bug
report about a hang or a crash.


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
costs, `--design datastream|lightgrid` and `--low-detail` for a design and
its low detail). An option it does not know is an error, with the one
likely meant.

## Use

```sh
axross-files-matrix                 # every mountpoint, axross's backends, the machine
axross-files-matrix ~/projects /srv # islands of these folders only
axross-files-matrix --synthetic 200000   # a made-up city, to look at
axross-files-matrix --dump-city DIR --json   # the city as JSON, no window
axross-files-matrix -- -odd-name    # after `--` every argument is a folder
```

`--help` lists every option. Started from a terminal it goes to the
background (`--foreground` keeps it there, and so do `--debug`, `--frame-stats` and
`--debug-lod`, which write to the terminal).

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
| Q / E | turn left / right (orbit: round the point), eased in and out: 45° a second, 80° with Shift |
| Space / C | up / down (Page Up / Page Down too; Ctrl held alone is down) |
| Shift | five times as fast, turns faster (the speed grows with the height) |
| wheel | flight speed factor; in orbit: zoom (a steady zoom, at most twice as near or far a second) |
| right drag | look around (fly) / turn (orbit) |
| M | capture the mouse to look (Esc lets go) |
| Esc | let the mouse go, close the Teleport menu, Help, Settings, Sources, give a connect up, clear the choice |
| F | free flight / orbit and map |
| drag, Shift+drag | orbit: turn, pan |
| click | choose (orbit: and fly there); double-click: fly there |
| / or Ctrl+F | search (text, a glob like `*.iso`, or by access: `is:setuid`, `is:unreadable`, `is:world-writable`, `owner:root` ... - see [Colours](#colours-by-type-or-by-access)) |
| N / Enter | fly to the next hit (Shift: teleport) |
| T | teleport menu (typing filters it): other systems, islands, districts, spots, hits; Down/Up (or Tab) go through its rows, Enter takes one - from the filter, the first |
| 1 - 9, Ctrl+1 - 9 | jump to a saved spot, save one |
| Home | back to the first view (the biggest city, low) |
| Z | frame the chosen island whole (kept while it grows) |
| Overview | the map: the whole world from above (the bar's button) |
| O / Shift+O | open in axross / with the default program |
| L | the colour legend |
| B | heights: skyline / logarithmic / true size (Shift+B: each island its own scale) |
| P | colours: by type / by access (whose, what you may, set-id) |
| V | view the chosen file here: pictures, text, PDF pages, sounds, archives, SQLite (Esc closes; arrows scroll, Left/Right turn pages) |
| H / F1 | help |
| F9 | anonymous mode: every name made up or hidden (also `--anonymous[=hide\|replace]`, the bar's badge, Settings) |
| Ctrl+Q | quit (⌘Q on macOS; also in a field or a dialog) - as the bar's *Quit* (where the bar is too narrow for every button: *Menu → Quit*) and the window's close button; asked first while an update asked for in the Updates window is being downloaded or its new version's start watched, and the quit goes on when the update ends meanwhile. Exactly Ctrl+Q: with Shift or Alt it is nothing. Q alone still turns: with Ctrl held it turns nothing. On macOS the window has no app menu (winit's default one took ⌘Q past the question) - gone with it: the program's name in the menu bar and its About, Services, Hide (⌘H), Hide Others (⌥⌘H), Show All and Quit (there was no Edit or Window menu: copy and paste are as they were); the Dock's Quit and logging out end the program without asking, its caches and settings written all the same |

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
- **Buildings**: colour by type (here Matrix's; each design has its own) -
  source code bright green, documents pale,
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

### Designs

*Settings › Design* chooses how the whole city looks and how the camera
flies; it is kept in the settings and switches live - the old and the new
design are drawn and mixed over 1.2 s (never a cut of the picture), one
change at a time.

- **Matrix** (the default): green glass towers with lit windows, code
  running down the tallest, the digital rain in the sky, scanlines.
  Flights go up, across and down.
- **Datastream** - a 90s film cyberspace: every building (and every far
  folder standing as one block) is a dark blue glass tower carrying lines
  of glowing text in its type's colour; now and then a soft stream of
  light rises slowly through a few columns of text; deep blue-black
  space with faint vertical streams of light all round. Flights are
  curved fly-throughs: the way bends aside between the structures, the
  view leans into the curve and banks a few degrees.
- **Lightgrid** - a neon grid world: dark matte blocks traced by crisp
  lines of light (their edges, a band under the top, a rim on the roof)
  in cyan, orange and white by type, a dark glossy floor with an emissive
  grid, a teal haze and a still line of light on the horizon, a soft
  glow. Flights glide in gentle curves with a slight bank.

The text on Datastream's towers is a pattern of glyphs, not the files'
names: the labels, the inspector and the search name every file as in the
other designs. Both new designs keep the flash rule by themselves - the
guard off - in every window and at every refresh rate the tests measure,
C 1 at most, nothing veiled with the guard on
([Photosensitivity](FLASH_SAFETY.md#the-designs)); *Reduce motion*
stills their streams and takes the classic flight without the bank.
*Settings › Low detail* (for weaker GPUs) draws one sample a pixel and the
designs' costly detail - the lines of text, the streams, the sheen, the
traced bands and the fine grids - as its mean light.

### Heights: skyline, logarithmic, true size

**B** (or the legend's first line, or *Settings › Heights*) changes how
high the buildings stand; the city grows into the new heights over a
second.

- **Skyline** (the default): the height grows with the square root of
  the size, with some variety, at most three tenths of the island - a city
  to fly through; the proportions are not true.
- **Logarithmic**: every tenfold the same step up, from a kilobyte at the
  ground to the biggest file at the top.
- **True size**: the height is linear in the bytes - a file of 10 GB
  stands a thousand times as high as one of 10 MB; the footprint stays the
  treemap's (by size). One scale holds over the whole city: the biggest
  file of all islands stands eight tenths of the biggest island's side
  high, and a file twice as big stands twice as high on any island
  (**Shift+B**: each island on its own scale instead - its biggest file
  eight tenths of its side; its tallest's label then says its scale).
  `/dev`, `/proc` and `/sys` always have their own (a disk in `/dev`
  would make every file a sliver). Files too small to see at that scale
  are slivers, drawn dashed (smaller than shown). The legend says which
  scale it is and what it is ("one scale for the city: 100 m = 1.2 GB ·
  tallest 12 GB"), and each island's tallest file is labelled with its
  size. A far block is as high as nine in ten of its
  files with its tallest standing on it as towers at their true height:
  the biggest is never lost. Nothing is raised from afar in these modes
  (the skyline's far roofs are; picking follows what is drawn).

### Colours: by type or by access

**P** (or the legend's second line, or *Settings › Colours*) colours the
buildings by **access** instead of type, as the user running the program
sees it - worked out from each entry's mode, owner, group and the user's
groups as the walk read them (`lstat`, never through a link; no file is
opened for it). Root is who may: a process with the capabilities to pass
any file's mode (`CAP_DAC_OVERRIDE`, `CAP_DAC_READ_SEARCH` in
`/proc/self/status`) reads and writes all, a root without them (a
container) only what the mode lets it; a folder the walk could not list
shows as no access, whatever its mode says:

- the colour says **whose**: yours green, root's blue, a system user's
  (a daemon, `nobody`) teal, another person's violet, not known grey (a
  remote backend, which tells no Unix owners);
- its strength says **what you may**: read and write full, read only half
  as bright, nothing dim - and an amber edge, which what you cannot read
  has in the type colours too;
- **amber**: set-user-id or set-group-id (runs with another's rights);
  **pale amber**: anyone may change it (a folder: add, remove and swap in
  it - a sticky one like `/tmp`, where only owners remove theirs, is not
  marked so).

A far block takes the class that covers most of it. The inspector says
the owner and the group, the mode (`rwsr-xr-x`), "you can: read, run" and
what stands out ("set-user-id: runs with its owner's rights"). The search
takes words for it, alone or with a name; the legend in the access view
has the first three as buttons:

| Word | Finds |
|---|---|
| `is:unreadable` | what you cannot read (a folder: list and enter) |
| `is:world-writable` | what anyone may change |
| `is:setuid`, `is:setgid`, `is:setid` | what runs with its owner's or group's rights |
| `is:sticky` | shared folders where only owners remove theirs |
| `is:readonly`, `is:writable`, `is:exec`, `is:device` | what you may read only, change, run; devices, pipes, sockets |
| `owner:me`, `owner:root`, `owner:system`, `owner:other`, `owner:unknown` | whose it is |

A file system mounted read-only (an ISO, a snapshot, a read-only export
or bind mount) is read-only for everyone, whatever the modes say.
Covered: Linux and macOS (the mode's bits; ACLs are not read - a file an
ACL opens or closes beyond its mode is shown by its mode), Windows (the
read-only attribute; a folder an ACL denies shows as one that could not be
read; owners unknown), remote backends (unknown).

### The system's own trees

`/dev`, `/proc` and `/sys` are islands of their own kind (indigo ground,
in a ring right beside the machine's island), shown by default
(*Settings*: off from the next start):

- **/dev**: the devices four levels deep - block devices as large as the
  disk (from `/sys/class/block`), character devices small and even, pipes
  and sockets listed. Each disk of the machine is tied by a beam to its
  `/dev` entry. Nothing in `/dev` is ever opened, not even for a preview
  (opening `/dev/watchdog` arms the watchdog): it is listed and `lstat`ed.
- **/proc** (*by memory*): each process is one building, `name (pid)`, as
  big as its resident memory, owned by its user (the access view shows
  root's processes blue); `/proc`'s own files and folders are listed, the
  folders not entered; `self` and every process's `root`, `cwd`, `exe`,
  `fd/`, `task/` are never followed or walked. It is read again every ten
  seconds on a thread (not while something of it is chosen). The preview
  of a process is its status and command line; a `/proc` file is read at
  most 16 KB within 0.4 s, and never `kmsg`, `kcore`, `mem`, `pagemap`,
  `environ` and the like (they block, are huge, act when read or hold
  secrets).
- **/sys**: a shallow view - three levels, its many links listed and not
  followed, none of its files read (some act when read), no preview.

Open is refused for all three, and nothing is ever written there (a hard
guard, whatever a write mode to come allows). macOS shows `/dev` (it has
no `/proc` or `/sys`); Windows none - nothing is made up. Anonymous mode
covers process names (and the preview, with its command lines, is off).

### The viewer

**V** (or *View here* in the inspector) opens the chosen file in the
city: a panel beside its building, tied to it by a line, a lit screen
over the building. It reads the file where it lies - from the disk, or
from any backend of axross's server (`read_file` in windows of at most
4 MB, off the window's thread, with its progress and a Cancel; a server
that does not answer is said after 30 s). What it is is decided by its
content (its first bytes), not its name - the same way for a local and a
remote file:

- **pictures** (PNG, JPEG; others are named and offered to axross), at
  most 32 MB, their size read before anything is decoded;
- **text, Markdown and code**, a megabyte at a time ("read the next
  megabyte"), long lines cut, control characters shown as escapes;
- **PDF**: the text of its pages, page by page (← →), with its title and
  author - no renderer is among this program's parts, so the pages as
  drawn are axross's ("Open in axross");
- **sound** (WAV, MP3, FLAC, Ogg): its length, format, tags and, for a
  WAV, its waveform - not played (no sound output among its parts:
  axross's player plays it);
- **video** (MP4, Matroska, AVI): its length and picture size - not
  played either;
- **archives**: a ZIP's, a TAR's and a gzipped TAR's entries (others named);
- **SQLite**: its tables (← →), their columns and first 200 rows, read
  page by page from the file's own format;
- **the rest** as hex.

Esc closes it, the arrows and Page Up/Down scroll, Left and Right turn a
PDF's pages and a database's tables; *Open in axross* opens the file in
axross's own viewer (its image viewer, Markdown viewer, SQLite browser,
media player). The panel is opaque and stands beside the building, on
the side with more room - the building, its label and its screen stay in
view; the inspector then says the file is shown in the viewer instead of
its own preview.

Every decoder takes the bytes as untrusted. Each reading has budgets: 8
seconds of work, 64 MB kept, a compressed stream stopped at 16 MB (64 MB
for all of a file's), at most 500 PDF pages with 200 000 characters each
and 2 million in all, 200 000 PDF objects, a recursion depth for nested
objects, an archive's entry names cut at 240 characters (and 4 MB of
names in all), a database's cells at 32 characters, a PNG's colour
profile and compressed text left out before it is decoded, sizes checked
before anything is allocated - and the loops look at the budget and the
cancel object by object and entry by entry, so a cancel is heard within
a moment in this process too (macOS and Windows read here; the
inspector's preview everywhere). A panic in a reader is an error shown,
not the end of the window. On Linux the readers run in a process of
their own (the program started again as `--viewer-child`) with a limit
on its address space (1.5 GB) and its processor time (12 s): a reader
that would take more ends its own process, the window says so. The panel
lays out only what is in sight (a PDF page at a time, a database's rows
as they scroll), and every line it shows of a file is cut before it is
laid out (a name of 64 KB of control bytes once made a row past the
GPU's limit). A local file is taken by a handle that follows no link
and opens nothing (`O_PATH | O_NOFOLLOW`), checked by that handle to be
a regular file, and only then opened for reading through it (Linux;
non-blocking elsewhere): a pipe or a device swapped in after the walk is
never read, and nothing is asked of the disk on the window's thread. A
remote read stops at a cancel between any two calls, and gives up on a
server that hands out less than a quarter of what was asked several
times in a row; an axross that ignores the offset (older than 0.15.177)
is named, not shown the file's start again. Text is told by its byte
order mark too (UTF-8, UTF-16 and UTF-32; a UTF-8 mark before bytes that
are no text is hex). Nothing is ever run, nothing written. A hostile
corpus (size fields of 2^64, PDFs of overlapping strings, of unended
values and objects without end, decompression bombs, archives of
million-entry and 64 KB names, a PNG whose profile inflates to 400 MB)
and a fuzzer hold every reader to these budgets in the tests - on Linux,
macOS and Windows - and the window draws the hostile archives with the
GPU in a test. A file the access view says you may not read is not
shown. A new file is shown at most twice a second and fades in, and a
scroll or a page by the keys at most twice a second, cross-faded: opening
pictures one after another as fast as the keys go, or holding an arrow
key on a file of stripes, is no flashing picture. The panel is drawn
into the city's picture, so the flash guard measures and calms it as it
does the city (tests hold the whole window's picture to the flash meter
with held keys on text, Markdown, hex, PDF pages and tables, and the
wheel). Anonymous mode turns it off (switching it on closes an
open viewer); the demo's files show made-up content (its viewer says
the file's size in the town and the made-up content's).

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
The same seed makes the same town. The demo runs on settings of its own,
in memory and never written: the folders added in Sources, the saved
spots, the server's command and the types opened without asking are
neither shown nor read, axross of this machine is not run, the GPU's
model is not named, and the settings file is left as it was (a spot
saved in the demo is the demo's; *Start the demo* takes no folder out of
Sources). Of the user's settings only Reduce motion carries over;
Vivid motion is off in it (`tests/demo_private.rs`).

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
inspector (the path, the machine's model and serial strings, its host,
the GPU's model; sizes and dates stay), the Teleport menu (saved
connections, hosts, users, spots), Sources (the server's command is
hidden), the status line, the messages - a server's or a system's error
is shown only as the kind of trouble ("the connection was refused"), its
words may name a host or a user - and `--dump-city --anonymous`. The
search, the preview, the viewer and Open are off while it is on (they
would find, show or open the real names); switching it on closes an open
viewer. It is a way of
showing, not encryption: the walk cache and the settings on the disk keep
the real names; what a program you start shows (axross, a file manager)
is its own.

### Settings

In the configuration folder (`~/.config/axross-files-matrix/settings.json`
on Linux): read-only (the only mode in this release), the question before
the flight, pseudo file systems and bind mounts, the machine's island,
the system's own trees, sizes on the disk or by length, the heights
(skyline, logarithmic, true size; one scale for the whole city), the
colours (by type, by access), axross's server and its command, the walk
cache (its size and age, whether removable, network and remote islands are
kept, a button that clears it), the look (the design - Matrix, Datastream,
Lightgrid -, labels, the sky in motion, bloom, scanlines, smooth edges,
low detail, frames a second while idle, reduce motion, vivid motion),
the mouse, updates.

**Vivid motion** (*Settings*, off by default) keeps the city's full
sparkle in flight - lit windows, glowing edges, the names - with no blend
of the picture in motion, the faster turn (80° a second) and the zoom
notch by notch. It may flash on fast motion at high refresh rates, so it
is turned on only after a photosensitivity warning is confirmed; the
flash guard stays active and dims real flashes, but vivid motion is
outside the measured guarantee ([docs/FLASH_SAFETY.md](FLASH_SAFETY.md)).
Reduce motion overrides it; anonymous mode leaves it as it is (the demo
has settings of its own: off there). While it is on, a *VIVID* badge
stands in the bar - a click on it turns it off. A file that cannot be read is set aside, not fatal. The walk
cache lives in the cache folder (`~/.cache/axross-files-matrix/`), a
folder and files only you can read.

## VR

*A preview since 0.2.0, Linux only.* In each release's
`axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` (the window's program
with VR; the other files have none - the updater fetches the window's), or
built with the `vr` feature (off by default: without it the program and its
crates are as they are): `axross-files-matrix --vr` shows the program in a VR headset
through the desktop's OpenXR runtime - plain Khronos OpenXR, no vendor SDK,
no engine. The headset drives the window's own core and has what the
window has: every island (the mountpoints, the folders added in Sources,
the system's own trees, the machine), the walk cache, the search, the
inspector, the viewer, the Teleport menu, the Sources, the Settings, the
legend, the saved spots - and, asked for, axross's remote systems (see
"Privacy in VR"). A short guide in German: [docs/VR-LINUX.de.md](VR-LINUX.de.md).

**Its state: a preview, not yet run on a real headset.** VR has run in
tests only: headless (the program's own frames, no OpenXR runtime) and
on Monado's simulated headset in CI, both on a software renderer
(lavapipe). The headsets, runtimes and controllers named below are what
it is written for, not what it was tried on. It is built and tested on
Linux only (Windows untested, macOS has no runtime).

**Before you put it on.** If you or anyone watching has epilepsy or feels
unwell, take the headset off - the flash guard (below) is no promise for
every eye and every headset. VR can make you motion sick: start seated,
with teleports and snap turns (the defaults), keep smooth motion for
later, and stop at the first discomfort. Clear the play area - nothing
to trip over or hit - and set up the runtime's boundary.

```sh
cargo build --release --features vr
axross-files-matrix --vr                # what the window shows
axross-files-matrix --vr ~/src          # these folders alone
axross-files-matrix --vr --demo         # a made-up city: nothing of this machine's read
axross-files-matrix --vr --seated       # a standing player's height, seated
axross-files-matrix --vr --axross       # axross's remote systems too (kept once asked)
```

The panel (the left menu button) has these tabs, every one used with the
trigger on any controller the program supports:

| Tab | What it does (the window's key) |
|---|---|
| Islands | each island: Go (seen whole), Frame (Z); Home; the world from above |
| Teleport | the window's Teleport menu (T): systems, islands, districts, spots, hits, its filter typed on the panel's keyboard; spots saved (Ctrl+1..9) and gone to (1..9), shared with the window - a spot inside a remote system opens it |
| Sources | the window's Sources: list, add a folder (its path typed on the panel's keyboard), remove, stop, walk again |
| Inspector | the window's inspector: Teleport here, See the island, View here; Open, Show in file manager, Open in axross - **on the PC's desktop**, with the window's questions first (a program, a script, a file on removable or network media) |
| Search | names and the access view's terms (`is:setuid`, `is:world-writable`, `owner:root`, ...); next and previous hit (N) |
| Viewer | the window's viewer |
| Map | the world from above; pointed at with the trigger: a teleport there |
| Legend | the colour legend (L): its rows switch the heights (B) and the colours (P) and search the access view's terms |
| Settings | the window's Settings, shared: heights (skyline, logarithmic, true size; each island its own scale), colours by type or access, rain, bloom, sizes on disk or by length, pseudo file systems, reduce motion, ... |
| Comfort | smooth motion, vignette, blink, seated or standing, the panel following, the design, the low detail, anonymous names, axross's remote systems, Leave VR (asked once more; it ends the program: VR runs without the window) |

What the pointer is on is said at the panel's foot (VR draws no labels
over the city). In VR there are no scanlines (a display's rows, seen
through lenses), the headset sets the frame rate, Reduce motion turns
smooth motion off, and the update check stays the window's.

- **Runtimes and headsets.** Linux: Monado (Index, Vive, WMR headsets and
  others) or WiVRn (Quest, Pico, streamed from the PC); SteamVR on Linux.
  A Quest also through Steam Link or ALVR. (Windows - SteamVR there,
  Virtual Desktop, Meta's Horizon Link - is untested: the `vr` feature is
  built for Linux alone today.) The runtime must offer Vulkan
  (`XR_KHR_vulkan_enable2`); the program asks for OpenXR 1.1 and takes 1.0.
  macOS has no OpenXR runtime.
- **Controllers.** Khronos's simple controller everywhere; Index, Touch
  (Quest 2/3/3S/Pro), Pico 4 / Neo 3, WMR / HP Reverb G2 and the Vive wand
  with their own bindings (a vendor's profile only where the runtime has
  its extension). The trigger points and chooses, the right stick pushed
  ahead aims a teleport (let go: there), left or right turns 45 degrees.
  The panel (above): the left menu button - on the Index the left B.
  Teleport where the right hand points: A on the right (Index, Touch,
  Pico, HP), the right trackpad's click (WMR), the right menu button (the
  Vive wand - its trackpad is the stick - and Khronos's simple
  controller, which has no stick: snap turns from the panel).
- **Comfort.** Teleport and snap turns by default; smooth flight and
  smooth turns in the panel, with a vignette (its boost only with the
  vignette). Seated or standing (seated
  sets the head 0.45 m higher: a standing player's view, kept across
  teleports; with a runtime that knows no floor the head is put at 1.6 m
  and seated lifts nothing). The panel stays
  where it was put; "The panel follows me" lets it glide back before you
  when you turn away, "Bring the panel here" once. Every teleport, snap
  turn and Go is a cut on the moves' clock - at most two a second; every
  change of the heights, the colours or the design is on the look's
  clock - at most two a second too, so together up to four changes a
  second (measured within the rule). The search's pillars change at most
  twice a second. No warp in VR.
- **Detail.** The low detail is a headset's default: one sample a pixel,
  the designs' cheaper shading and the eyes' pictures a fifth smaller
  each way than the runtime recommends (`--full-detail`: its whole size,
  four samples a pixel; the Comfort tab switches the shading and samples
  while running).
- **Design.** Matrix, Datastream and Lightgrid, in the Comfort tab (the
  window's setting, shared): each measured in VR at 72, 90 and 120 Hz,
  the guard off and on, in full and low detail, on test-size eyes on a
  software renderer. The guard itself is held at 72, 80, 90, 120 and 144
  Hz; the designs are not measured at 80 or 144 Hz
  ([docs/FLASH_SAFETY.md](FLASH_SAFETY.md), "Not claimed in VR").
- **Smooth flight's boost needs the vignette.** Without the vignette the
  flight stays at the stick's 12 m/s: boosted (48 m/s) it sweeps the
  edges of the view past the flash rule, within it only with the
  vignette.
- **Vivid motion is not offered in VR.** Measured in a headset's view it
  flashes past the rule ([docs/FLASH_SAFETY.md](FLASH_SAFETY.md),
  "In VR"); the window's setting stays the window's.
- **Photosensitivity.** The flash guard measures both eyes on 10-degree
  fields of the head's angles, lays the same veil on both, and tells the
  head's turn from its pose; everything shown, the panels too, is inside
  what it measures ([docs/FLASH_SAFETY.md](FLASH_SAFETY.md), "In
  VR").

### Privacy in VR

What this program guarantees, in VR as in the window:

- **The files stay on this machine - unless you ask for axross.** By
  default `--vr` reads local folders and mounts only: no axross MCP
  server (the demo's never), no update check, no socket - nothing in the
  VR code talks to a network (a test reads its sources for it, another
  starts the window's core as a headset does and holds it to that,
  whatever the options ask). "No network" means no socket of this
  program's: a mount that is itself on a network - NFS, SMB, sshfs - is
  an island like any other (by default), and walking it is that
  file system's network traffic; Sources removes it.
- **axross's remote systems, asked for.** The Comfort tab's "axross's
  remote systems" (or `--vr --axross`) lets VR talk to axross's local MCP
  server, which reaches your remote systems over the network as it does
  for the window; kept once asked, off again from the same place. The
  update check stays out of VR either way.
- **The runtime gets the eyes' pictures and nothing else** - with or
  without axross; the panel's keyboard is the program's own, never the
  system's (nothing typed goes to the headset's software).
- **Opening on the PC.** Open, Show in file manager and Open in axross,
  asked from the headset, start a program on the PC's desktop - never in
  the headset - with the window's questions first.
- **No telemetry crate.** None of the crates the program is built from -
  any feature, any platform - sends data anywhere: `Cargo.lock` is held
  to a deny-list of telemetry, analytics and crash-reporting crates in
  CI (`security/telemetry-denylist.txt`, `scripts/no_telemetry.py`), on
  top of the supply-chain gate's review of every crate.
- **No vendor SDK.** Only the Khronos OpenXR loader, found at run time,
  and the `openxr` bindings; vendor extensions are asked for only where a
  runtime offers them, and only for controllers.
- **Anonymous names** (Comfort tab) replace every name shown, for casting
  and recording; the viewer then shows no file's content.

What it cannot change - the headset and its runtime are someone else's
software and see what they show:

- **Meta Quest.** Horizon OS needs a Meta account and always sends
  "essential" data (device and app status, performance - the name of the
  app running among it; the streaming client's name with WiVRn or Steam
  Link); crash logs can carry hand and body poses; captures, casting and
  Meta AI see what is on the display. Meta's Horizon Link on the PC means
  a Meta account there too, and Meta's closed runtime gets the pictures:
  the most private way to a Quest is WiVRn from Linux (no Meta software
  on the PC), then Steam Link or ALVR (Valve's account and SteamVR's own
  data policy).
- **Pico** needs a ByteDance account and is no better; **SteamVR** comes
  with Steam and its own data collection; **Monado** with a wired headset
  sends nothing anywhere.
- Whatever a streaming client or headset does with the video it
  receives - the pictures show your file names - is up to it.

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

Releasing: [docs/RELEASING.md](RELEASING.md). What the city costs
and how it is measured (`--benchmark`, `tests/perf.rs`):
[docs/PERFORMANCE.md](PERFORMANCE.md).

## Licence

Apache-2.0 ([LICENSE](../LICENSE)); what it is built from:
[THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md).
