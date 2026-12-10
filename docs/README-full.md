# axross-files-matrix - the full README

The data on your mountpoints as a 3D city you fly through, with real file
access. Rust (wgpu and egui), a companion of
[axross](https://github.com/c0decave/axross). The short README, with the
quickstart: [README](../README.md).

> **Photosensitivity warning.** The city moves: digital rain, flights, the
> teleport's warp. The picture is guarded against flashes (WCAG 2.3.1 and
> 2.3.2: at most three flashes a second, no saturated red flashes), but it
> is not guaranteed safe for everyone - and *Vivid motion* (off unless you
> confirm its warning) is outside that guarantee. *Settings › Reduce
> motion* stops the rain and the warp. If you or anyone watching has
> epilepsy or feels unwell, stop. Details: [FLASH_SAFETY.md](FLASH_SAFETY.md).

## Contents

- [At a glance](#at-a-glance)
- [Install](#install)
- [Use](#use) - [Controls](#controls)
- [What you see](#what-you-see) - [Designs](#designs) -
  [Heights](#heights-skyline-logarithmic-true-size) -
  [Colours](#colours-by-type-or-by-access) -
  [System trees](#the-systems-own-trees)
- [Other systems and opening](#other-systems-and-opening) - [With axross](#with-axross)
- [The viewer](#the-viewer)
- [The demo](#the-demo) - [Anonymous mode](#anonymous-mode)
- [Settings](#settings)
- [VR](#vr) - [Privacy in VR](#privacy-in-vr)
- [GPU](#gpu) - [Troubleshooting](#troubleshooting)
- [Building](#building) - [Screenshots](#screenshots) - [Licence](#licence)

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
  [axross-amp](https://github.com/c0decave/axross-amp): fine detail streaming
  past is calmed by its speed on the screen; the picture as shown (the city
  and every bar, panel, dialog over it) is measured on the GPU and veiled
  where it would flash more than three times a second; the window's own
  changes cross-fade, at most twice a second. Above 60 Hz the window is
  shown as a 60 Hz display shows it (a faint trail of about 15 ms). The
  tests hold it to an independent meter at 60, 120 and 240 frames a second
  in three window sizes ([FLASH_SAFETY.md](FLASH_SAFETY.md)).

## Install

Each [release](https://github.com/c0decave/axross-files-matrix/releases)
has the files and their `SHA256SUMS` (signed by the maintainer):

| System | File |
|---|---|
| Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage`, or `...-linux-x86_64.tar.gz` |
| Linux x86_64 with VR (preview) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple silicon and Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |
| cargo | `cargo install axross-files-matrix` (with VR: `--features vr`) |

- **GPU**: anything Vulkan, Metal, DirectX 12 or OpenGL can reach (a
  software renderer works, slowly) - see [GPU](#gpu).
- **macOS**: not notarised. The first start is refused ("cannot be
  verified"): *System Settings › Privacy & Security › Open Anyway* once (or
  Control-click in the Finder › *Open*). Check the download against the
  signed `SHA256SUMS` first.
- **Updates**: at the start and then once a day it asks GitHub's API
  (`api.github.com`) whether a newer release is out - one request naming
  only the program and its version (GitHub sees your address, as for any
  web request). *Settings › Updates* turns it off, or fetches the new
  release, checks its signed `SHA256SUMS` against the key pinned in the
  program and puts it in place for the next start.
- **Other systems** need axross ([With axross](#with-axross)). Without it:
  local folders and mounts only - everything else works.

## Use

```sh
axross-files-matrix                      # every mountpoint, axross's backends, the machine
axross-files-matrix ~/projects /srv      # islands of these folders only
axross-files-matrix -- -odd-name         # after `--` every argument is a folder
axross-files-matrix --demo               # a made-up town (see The demo)
axross-files-matrix --synthetic 200000   # a made-up city, to look at or measure
axross-files-matrix --dump-city DIR --json   # the city as JSON, no window
axross-files-matrix --adapters           # every GPU adapter and the one used
axross-files-matrix --benchmark          # frame times on this machine (see GPU)
```

`--help` lists every option. Started from a terminal it goes to the
background (`--foreground` or `-F` keeps it there). An unknown option is an
error, with the one likely meant.

| Option | |
|---|---|
| `--synthetic N` | a made-up city of N files |
| `--demo`, `--demo-scale F` | the demo town, F times as big |
| `--anonymous[=hide\|replace]` | every name made up (default) or hidden |
| `--no-mcp` | do not look for axross's MCP server |
| `--no-hardware` | no island of the machine |
| `--no-cache` | neither read nor write the walk cache |
| `--frame-stats` | frame times to stderr, at most once a second |
| `--fixed-lod`, `--debug-lod` | no adaptive level of detail; its state over the view and on stderr |
| `--dump-city DIR [--json] [--depth N] [--anonymous]` | walk, lay out, print the city (depth 3 by default); no window |
| `--benchmark ...` | see [GPU](#gpu) |
| `--self-test`, `--version`, `--adapters` | checks and reports |
| `--vr ...` | see [VR](#vr) |

**Sources** (the bar's button) lists the islands and what their walks
found:

- Add a folder by its path (`~` is home): walked at once, an island at every
  start until *remove*.
- One island a folder: the same folder again (through a link or `..`), one
  inside an island or one holding an island is refused, with the reason.
- *stop* ends a walk (what it found stays); *walk again* reads it again.

### Controls

| Key / mouse | |
|---|---|
| W A S D (arrows) | fly forward, left, back, right |
| Q / E | turn left / right (orbit: round the point), eased: 45° a second, 80° with Shift |
| Space / C | up / down (Page Up / Page Down too; Ctrl held alone is down) |
| Shift | five times as fast, turns faster (speed grows with the height) |
| wheel | flight speed factor; in orbit: zoom (at most twice as near or far a second) |
| right drag | look around (fly) / turn (orbit) |
| M | capture the mouse to look (Esc lets go) |
| Esc | let the mouse go, close the Teleport menu, Help, Settings, Sources, give a connect up, clear the choice |
| F | free flight / orbit and map |
| drag, Shift+drag | orbit: turn, pan (the middle button pans too) |
| click | choose (orbit: and fly there); double-click: fly there |
| / or Ctrl+F | search: text, a glob like `*.iso`, or by access (`is:setuid`, `owner:root` ... - [Colours](#colours-by-type-or-by-access)) |
| N / Enter | fly to the next hit (Shift: teleport) |
| T | teleport menu, typing filters it: systems, islands, districts, spots, hits; Down/Up (or Tab), Enter takes one |
| 1 - 9, Ctrl+1 - 9 | jump to a saved spot, save one |
| Home | back to the first view (the biggest city, low) |
| Z | frame the chosen island whole (kept while it grows) |
| Overview | the map: the whole world from above (the bar's button) |
| O / Shift+O | open in axross / with the default program |
| L | the colour legend |
| B | heights: skyline / logarithmic / true size (Shift+B: each island its own scale) |
| P | colours: by type / by access (whose, what you may, set-id) |
| V | view the chosen file here (Esc closes; arrows scroll, Left/Right turn pages) |
| H / F1 | help |
| F9 | anonymous mode (also `--anonymous`, the bar's badge, Settings) |
| Ctrl+Q | quit (⌘Q on macOS), see below |

**Quit** (Ctrl+Q, ⌘Q, the bar's *Quit* - *Menu → Quit* where the bar is
narrow - or the window's close button):

- Works in a field or a dialog too. Exactly Ctrl+Q: with Shift or Alt it is
  nothing; Q alone still turns, with Ctrl held it turns nothing.
- Asks first while an update asked for in the Updates window downloads or
  its new version's start is watched; goes on by itself when the update ends.
- macOS: the window has no app menu (winit's default one took ⌘Q past the
  question) - so no program name in the menu bar, no About, Services, Hide
  (⌘H), Hide Others (⌥⌘H), Show All. Copy and paste are as before. The
  Dock's Quit and logging out end it without asking; caches and settings
  are still written.

## What you see

- **Islands**: the machine in the middle, local mounts in a ring round it,
  axross's remote backends further out (bluish); beams from a disk on the
  machine to the islands on it.
- **Buildings**: colour by type (Matrix's here; each design has its own) -
  source code bright green, documents pale, images teal, video lime, audio
  mint, archives gold, programs deep green, data blue, configuration soft
  green. Recently changed files glow and have more lit windows.
- **Blocks**: a far district as one block in the colour of what fills it
  most, as high as the 90th percentile of its buildings, its tallest still
  standing as towers; far away the city is drawn a little higher.
- **Outlines**: dashed - a folder not read yet; amber - a folder that could
  not be read. The legend (L) says all this.
- **Sizes**: by the space a file takes on disk (a sparse 4 GB file is small),
  every file with a least footprint; a setting sizes by length.

### Designs

*Settings › Design* switches live: old and new are mixed over 1.2 s (never
a cut), one change at a time.

| Design | Look | Flights |
|---|---|---|
| **Matrix** (default) | green glass towers, lit windows, code running down the tallest, digital rain, scanlines | up, across, down |
| **Datastream** - *Hackers* (1995) style | dark blue glass towers carrying lines of glowing text in their type's colour; slow streams of light rising through the text; deep blue-black space | curved fly-throughs that bank a few degrees |
| **Lightgrid** - *Tron* style | dark matte blocks traced by crisp lines of light (edges, a band under the top, a roof rim) in cyan, orange and white; glossy floor with an emissive grid; teal haze; a line of light on the horizon | gentle curves with a slight bank |

- Datastream's text is a glyph pattern, not file names (labels, inspector
  and search name files as everywhere).
- Both new designs keep the flash rule on their own - guard off - in every
  window and refresh rate the tests measure (C 1 at most; nothing veiled
  with the guard on): [FLASH_SAFETY.md](FLASH_SAFETY.md#the-designs).
- *Reduce motion* stills their streams and uses the classic flight without bank.
- *Settings › Low detail* (weaker GPUs): one sample a pixel; the costly
  detail (text lines, streams, sheen, traced bands, fine grids) drawn as its
  mean light.

### Heights: skyline, logarithmic, true size

**B** (or the legend's first line, or *Settings › Heights*); the city grows
into the new heights over a second.

| Mode | Height |
|---|---|
| **Skyline** (default) | square root of the size, some variety, at most 3/10 of the island - to fly through, not true |
| **Logarithmic** | each tenfold the same step, from 1 KB at the ground to the biggest file |
| **True size** | linear in bytes: 10 GB stands 1000x as high as 10 MB; footprint stays the treemap's |

True size details:

- One scale for the whole city: the biggest file of all stands 8/10 of the
  biggest island's side. **Shift+B**: each island its own scale (its tallest
  label then says the scale). `/dev`, `/proc`, `/sys` always have their own.
- Files too small to see are dashed slivers. The legend names the scale
  ("one scale for the city: 100 m = 1.2 GB · tallest 12 GB"); each island's
  tallest file is labelled with its size.
- A far block is as high as nine in ten of its files, its tallest on it at
  true height. Nothing is raised from afar (the skyline's far roofs are).

### Colours: by type or by access

**P** (or the legend's second line, or *Settings › Colours*) colours by
**access** as the user running the program sees it - from each entry's mode,
owner, group and your groups, as `lstat` read them (no link followed, no file
opened). Root counts as root only with `CAP_DAC_OVERRIDE` /
`CAP_DAC_READ_SEARCH` (from `/proc/self/status`); a container's root without
them gets what the mode allows. A folder the walk could not list shows as no
access.

- **Colour = whose**: yours green, root's blue, a system user's (daemon,
  `nobody`) teal, another person's violet, unknown grey (remote backends).
- **Strength = what you may**: read and write full, read-only half, nothing
  dim with an amber edge (also in the type colours).
- **Amber**: set-user-id or set-group-id. **Pale amber**: anyone may change
  it (sticky folders like `/tmp` are not marked).
- A far block takes the class covering most of it. The inspector shows
  owner, group, mode (`rwsr-xr-x`), "you can: read, run" and what stands out.

Search words (alone or with a name; the legend has the first three as buttons):

| Word | Finds |
|---|---|
| `is:unreadable` | what you cannot read (a folder: list and enter) |
| `is:world-writable` | what anyone may change |
| `is:setuid`, `is:setgid`, `is:setid` | what runs with its owner's or group's rights |
| `is:sticky` | shared folders where only owners remove theirs |
| `is:readonly`, `is:writable`, `is:exec`, `is:device` | read only, change, run; devices, pipes, sockets |
| `owner:me`, `owner:root`, `owner:system`, `owner:other`, `owner:unknown` | whose it is |

Coverage: a read-only mount (ISO, snapshot, read-only export or bind mount)
is read-only for everyone. Linux and macOS: the mode bits (ACLs not read).
Windows: the read-only attribute; an ACL-denied folder shows as unreadable;
owners unknown. Remote backends: unknown.

### The system's own trees

`/dev`, `/proc` and `/sys`: islands of their own kind (indigo ground, beside
the machine), on by default (*Settings*: off from the next start).

| Tree | Shown | Never |
|---|---|---|
| **/dev** | devices four levels deep; block devices as large as the disk (`/sys/class/block`), character devices small; pipes and sockets; a beam from each disk to its entry | opened, not even for a preview (opening `/dev/watchdog` arms it) - only listed and `lstat`ed |
| **/proc** (by memory) | each process a building, `name (pid)`, sized by resident memory, owned by its user; `/proc`'s own files listed; read again every 10 s (not while something of it is chosen); preview: status and command line; a `/proc` file read at most 16 KB within 0.4 s | `self`, a process's `root`, `cwd`, `exe`, `fd/`, `task/` followed; `kmsg`, `kcore`, `mem`, `pagemap`, `environ` and the like read |
| **/sys** | three levels, links listed | links followed, files read (some act when read), previews |

Open is refused for all three; nothing is ever written there (a hard guard).
macOS shows `/dev` only; Windows none. Anonymous mode covers process names
and turns their preview off.

## Other systems and opening

**The Teleport menu (T)** lists every connection saved in axross's connection
manager with protocol, host and state (not open, connecting, walking, open,
failed with the reason); its filter searches systems, islands, districts,
spots and hits at once.

- *go* connects through axross's MCP server (started read-only with its
  `remote` tool group; Sources shows the command), raises the island at once
  ("connecting…") and flies there. A connect has a time limit; *cancel* or
  Esc gives it up; a failure stays on the island and in the menu with *retry*.
- Protocols come from axross's registry at run time; each family (shell
  logins, shares, cloud stores, phones, mail, databases, version control)
  has its sign and colour, others a generic look.
- A backend without sizes gets equal footprints and says so; mail stores,
  databases and slow backends are read folder by folder as you come near.
- A saved spot inside a system opens it again. *close* ends a system;
  axross's server keeps at most 8 open (the window offers to close the one
  visited longest ago).
- **No password is asked for or kept.** A system needing one says "needs
  unlocking in axross" and opens axross's connection manager
  (`axross --connection-manager=NAME`).

**Opening**:

- *Open in axross* (O): `axross -- PATH`, for a remote backend
  `axross --profile=NAME -- PATH`; it asks axross once whether it takes a
  path - an older axross is said to be too old, nothing else started.
- *Show in file manager* opens the file's folder and runs nothing.
- *Open* (Shift+O) hands the file to the system's default program. Everyday
  files (text, code, documents, archives, pictures, sound, video, PDFs) open
  at once when their first bytes match their name.
- It **asks first** (and offers the file manager) for: programs, scripts,
  desktop entries, shortcuts, executables, links, pipes, devices, content
  under a false name (a web page called `.png`), anything on removable or
  network media, and unknown types (which can be told not to ask again;
  *Settings › Opening* undoes that).

### With axross

[axross](https://github.com/c0decave/axross) is the file manager this city
belongs to. With **axross 0.15.186 or newer**:

| What | How | Needs |
|---|---|---|
| Other systems as islands | axross's MCP server lists its backends and saved connections; Teleport (T) opens them (read-only, no secret asked for or kept) | the MCP server |
| *Open in axross* (O) | `axross -- PATH`; for a system `axross --profile=NAME -- PATH` | axross 0.15.186+ on the PATH |
| Unlocking a system | `axross --connection-manager=NAME` opens the connection manager, where the password is stored | axross 0.15.186+ |

The MCP server is found in this order (never through a shell):

1. the command in *Settings › Server command*;
2. `axross-headless-mcp` on the PATH (`pip install axross-headless-mcp`);
3. `axross --mcp-server` (axross itself);
4. `uvx --offline axross-headless-mcp` (a package uv already has; Settings
   can let uv fetch it).

*Sources* says what was found: the axross program and whether it opens
paths, the server's name, version, tool count and command - or how to
install it. A server that ends is started again (after 2, 4, 8 ... s) and
the open systems reopen on their islands; one that keeps ending within a
minute of its start is left after five tries (*try again* in Sources).

## The viewer

**V** (or *View here* in the inspector) opens the chosen file in the city: a
panel beside its building, tied to it by a line, a lit screen over the
building. It reads the file where it lies - the disk, or any backend of
axross's server (`read_file` in windows of at most 4 MB, off the window's
thread, with progress and Cancel; a silent server is reported after 30 s).
The type comes from the content (first bytes), not the name:

| Kind | Shown |
|---|---|
| Pictures | PNG, JPEG, at most 32 MB, size read before decoding (others named, offered to axross) |
| Text, Markdown, code | a megabyte at a time ("read the next megabyte"), long lines cut, control characters escaped; UTF-8/16/32 byte order marks |
| PDF | its pages' text, page by page (← →), title and author - no renderer here: the drawn pages are axross's |
| Sound (WAV, MP3, FLAC, Ogg) | length, format, tags, a WAV's waveform - not played (axross's player plays it) |
| Video (MP4, Matroska, AVI) | length and picture size - not played |
| Archives | ZIP, TAR and gzipped TAR entries (others named) |
| SQLite | tables (← →), columns, first 200 rows, read from the file format |
| Anything else | hex |

Esc closes; arrows and Page Up/Down scroll; Left/Right turn PDF pages and
tables. *Open in axross* uses axross's own viewers (image viewer, Markdown
viewer, SQLite browser, media player). The panel is opaque and stands on the
side with more room; the inspector then points to it.

**Hostile files** - every decoder takes the bytes as untrusted:

- **Budgets per reading**: 8 s of work, 64 MB kept, a compressed stream
  stopped at 16 MB (64 MB per file), at most 500 PDF pages of 200 000
  characters and 2 million in all, 200 000 PDF objects, a recursion limit,
  archive names cut at 240 characters (4 MB of names in all), database cells
  at 32 characters, a PNG's colour profile and compressed text skipped,
  sizes checked before allocating. Loops check the budget and cancel per
  object/entry.
- **Linux**: readers run in a process of their own (`--viewer-child`) limited
  to 1.5 GB address space and 12 s CPU; a reader over it ends its own
  process and the window says so. macOS and Windows read in-process, with
  the same budgets.
- **No swapped-in pipes or devices**: a local file is taken by a handle that
  follows no link and opens nothing (`O_PATH | O_NOFOLLOW`), checked to be a
  regular file, then opened through it (Linux; non-blocking elsewhere). No
  disk access on the window's thread.
- **Remote reads** stop at a cancel between calls and give up on a server
  that repeatedly returns under a quarter of what was asked; an axross that
  ignores the offset (older than 0.15.177) is named.
- A panic in a reader is an error shown. Nothing is ever run or written.
  Lines are cut before layout; only what is in sight is laid out.
- A hostile corpus (2^64 size fields, endless PDF strings and objects,
  decompression bombs, million-entry archives, a PNG profile inflating to
  400 MB) and a fuzzer hold every reader to these budgets on Linux, macOS and
  Windows; the window draws the hostile archives on a GPU in a test.

**Calm and private**: a file the access view says you may not read is not
shown. A new file is shown at most twice a second and fades in; key scrolls
and pages at most twice a second, cross-faded. The panel is part of the
guarded picture (tests hold held keys on text, Markdown, hex, PDF and tables,
and the wheel, to the flash meter). Anonymous mode turns the viewer off (and
closes an open one); the demo's files show made-up content.

### Names in every script

egui's fonts draw Latin, Greek and Cyrillic. For CJK, Arabic, Hebrew, Indic
scripts, Thai and symbols the window searches the system's fonts (on its
own thread, a few seconds at most) - on Linux e.g. `fonts-noto-cjk` and
`fonts-noto-core`. `AFM_FONT_DIRS` adds folders to search. A character no
font has is a box.

## The demo

`axross-files-matrix --demo` (or *Start the demo* in Sources, on the empty
screen, or offered once at the first start) flies through a made-up town and
computer. Nothing is read from the disks or the machine; no MCP server starts.

- **The town**: a laptop home folder (photos by year and month, music by
  artist and album, projects with a `node_modules` of tens of thousands of
  tiny files, a folder sixty deep, a freshly changed glowing corner) and a
  NAS (films, series, backups with a one-terabyte file - the tallest tower).
- **Systems** in the Teleport menu: a web server over SSH and a cloud bucket
  (open), a phone (slow to connect), a printer that needs unlocking, an old
  FTP server whose connect fails.
- **The computer**: sixteen busy cores, memory, disks beamed to home and NAS.
- A captioned **tour** runs until a key or click; *Tour* in Sources restarts it.
- Search, inspector, previews (made-up content) and Teleport work; Open says
  it is a demo file. A *DEMO* badge in the bar. `--demo-scale F`: F times as
  big; the same seed makes the same town.
- **Own settings, in memory only**: your Sources folders, spots, server
  command and "don't ask" types are neither shown nor read; this machine's
  axross is not run; the GPU model is not named; the settings file is left
  alone. Only Reduce motion carries over; Vivid motion is off
  (`tests/demo_private.rs`).

## Anonymous mode

For screenshots, recordings and demos: `--anonymous` (or F9, the bar's
*anonymous* badge, or *Settings › Anonymous from the start*).

- **replace** (default): a made-up name for every file and folder, stable
  while you fly, same kind (a `.heic` shows as `.jpg`) and about the same
  length; keyed by a random key each start (or kept: *the same made-up names
  at every start*) - not reversible. **hide**: a word per item ("folder",
  "image").
- **Covers** building and district names, island titles (mountpoints,
  devices), tooltips, the inspector (path, machine model and serials, host,
  GPU model; sizes and dates stay), the Teleport menu (connections, hosts,
  users, spots), Sources (server command hidden), the status line, messages
  (errors only as their kind: "the connection was refused"), and
  `--dump-city --anonymous`.
- **Off while on**: search, preview, viewer, Open (they would reveal real names).
- It is a way of showing, not encryption: the walk cache and settings keep
  the real names; programs you start (axross, a file manager) show their own.

## Settings

Stored in `settings.json` in the configuration folder
(`~/.config/axross-files-matrix/` on Linux); a file that cannot be read is
set aside, not fatal. The walk cache is in `~/.cache/axross-files-matrix/`
(only you can read it).

| Group | Settings |
|---|---|
| Mode | read-only (the only mode in this release), the question before the flight |
| Islands | pseudo file systems, bind mounts, the machine's island, the system's own trees, sizes on disk or by length |
| City | heights (skyline, logarithmic, true size; one scale for the city), colours (by type, by access) |
| axross | the MCP server and its command |
| Walk cache | size and age, whether removable, network and remote islands are kept, *clear* |
| Look | design (Matrix, Datastream, Lightgrid), labels, sky in motion, bloom, scanlines, smooth edges, low detail, frames a second while idle, reduce motion, vivid motion |
| Other | GPU, opening, anonymous from the start, mouse, updates |

**Vivid motion** (off by default) keeps the full sparkle in flight - lit
windows, glowing edges, names - with no motion blend, the faster turn (80°/s)
and a notched zoom. It may flash on fast motion at high refresh rates, so it
turns on only after a confirmed photosensitivity warning; the flash guard
stays on, but vivid motion is outside the measured guarantee
([FLASH_SAFETY.md](FLASH_SAFETY.md#vivid-motion-outside-the-guarantee)).
Reduce motion overrides it; anonymous mode leaves it as it is; the demo has it off; a *VIVID* badge in the bar
turns it off with a click.

## VR

*A preview since 0.2.0, Linux only.* `axross-files-matrix --vr` shows the
program in a headset through the desktop's OpenXR runtime - plain Khronos
OpenXR, no vendor SDK, no engine. Get it from the release's
`...-linux-x86_64-vr.tar.gz` (the other files have no VR; the updater fetches
the window's build) or build with the `vr` feature (off by default). German
guide: [VR-LINUX.de.md](VR-LINUX.de.md).

- **State: not yet run on a real headset.** Tested headless and on Monado's
  simulated headset in CI, on a software renderer (lavapipe). Headsets,
  runtimes and controllers below are what it is written for, not tried on.
  Windows untested; macOS has no runtime.
- **Before you put it on**: epilepsy or unwell - take it off (the flash guard
  is no promise for every eye and headset). Motion sickness: start seated,
  with teleports and snap turns (the defaults), stop at the first
  discomfort. Clear the play area and set up the runtime's boundary.

```sh
cargo build --release --features vr
axross-files-matrix --vr                # what the window shows
axross-files-matrix --vr ~/src          # these folders alone
axross-files-matrix --vr --demo         # a made-up city: nothing of this machine's read
axross-files-matrix --vr --seated       # a standing player's height, seated
axross-files-matrix --vr --axross       # axross's remote systems too (kept once asked)
axross-files-matrix --vr --full-detail  # the runtime's full picture size, 4 samples a pixel
```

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

- **In VR**: what the pointer is on is said at the panel's foot (no labels
  over the city); no scanlines; the headset sets the frame rate; Reduce
  motion turns smooth motion off; the update check stays the window's.
- **Runtimes**: Linux - Monado (Index, Vive, WMR and others), WiVRn (Quest,
  Pico, streamed), SteamVR; a Quest also via Steam Link or ALVR. Windows
  (SteamVR, Virtual Desktop, Horizon Link) untested - the `vr` feature is
  built for Linux only. Needs Vulkan (`XR_KHR_vulkan_enable2`); asks for
  OpenXR 1.1, takes 1.0.
- **Controllers**: Khronos simple controller everywhere; own bindings for
  Index, Touch (Quest 2/3/3S/Pro), Pico 4 / Neo 3, WMR / HP Reverb G2, Vive
  wand (vendor profiles only where the runtime has the extension).
  - Trigger points and chooses; right stick ahead aims a teleport (let go:
    there); left/right turns 45°.
  - Panel: the left menu button (Index: left B).
  - Teleport where the right hand points: A on the right (Index, Touch,
    Pico, HP), right trackpad click (WMR), right menu button (Vive wand,
    simple controller - which has no stick: snap turns from the panel).
- **Comfort**: teleport and snap turns by default; smooth flight and turns in
  the panel, with a vignette. Seated lifts the head 0.45 m (kept across
  teleports; a runtime with no floor puts the head at 1.6 m and seated lifts
  nothing). The panel stays put; "The panel follows me" glides it back,
  "Bring the panel here" once. Teleports, snap turns and Go: at most two cuts
  a second; heights, colours or design changes: at most two a second (four
  together, measured within the rule). Search pillars change at most twice a
  second. No warp in VR.
- **Detail**: low detail by default (one sample a pixel, cheaper shading,
  eye pictures a fifth smaller each way than recommended); `--full-detail`
  or the Comfort tab for full.
- **Designs**: Matrix, Datastream, Lightgrid (Comfort tab, shared), each
  measured at 72, 90 and 120 Hz, guard off and on, full and low detail; the
  guard itself held at 72, 80, 90, 120, 144 Hz; designs not measured at 80
  or 144 Hz ([FLASH_SAFETY.md](FLASH_SAFETY.md#in-vr), "Not claimed in VR").
- **Smooth flight's boost needs the vignette**: without it flight stays at
  12 m/s; boosted (48 m/s) the view's edges pass the flash rule unless
  vignetted.
- **No Vivid motion in VR**: in a headset's view it flashes past the rule.
- **Photosensitivity**: the guard measures both eyes on 10-degree fields of
  the head's angles, lays the same veil on both, tells a head turn from its
  pose; everything shown, panels too, is measured
  ([FLASH_SAFETY.md](FLASH_SAFETY.md#in-vr)).

### Privacy in VR

What this program guarantees, in VR as in the window:

- **Files stay on this machine - unless you ask for axross.** By default
  `--vr` reads local folders and mounts only: no MCP server (the demo's
  never), no update check, no socket of its own (tests read the VR sources
  and run the core as a headset does to hold it to that). A mount that is
  itself on a network (NFS, SMB, sshfs) is an island like any other - its
  traffic is that file system's; Sources removes it.
- **axross's remote systems, on request**: the Comfort tab's "axross's
  remote systems" (or `--vr --axross`) lets VR use axross's local MCP
  server; kept once asked, off from the same place. The update check stays
  out of VR either way.
- **The runtime gets the eyes' pictures and nothing else**; the panel's
  keyboard is the program's own (nothing typed goes to the headset's software).
- **Opening on the PC**: Open, Show in file manager and Open in axross start
  a program on the PC's desktop, never in the headset, with the window's
  questions first.
- **No telemetry crate**, any feature or platform: `Cargo.lock` is held to a
  deny-list in CI (`security/telemetry-denylist.txt`,
  `scripts/no_telemetry.py`), on top of the supply-chain review of every crate.
- **No vendor SDK**: only the Khronos OpenXR loader (found at run time) and
  the `openxr` bindings; vendor extensions only where offered, only for
  controllers.
- **Anonymous names** (Comfort tab) for casting and recording; the viewer
  then shows no content.

What it cannot change - the headset and runtime see what they show:

- **Meta Quest**: Horizon OS needs a Meta account and always sends
  "essential" data (device and app status, performance - including the
  running app's name, or the streaming client's with WiVRn or Steam Link);
  crash logs can carry hand and body poses; captures, casting and Meta AI
  see the display. Horizon Link on the PC means a Meta account there and
  Meta's closed runtime gets the pictures. Most private: WiVRn from Linux,
  then Steam Link or ALVR (Valve's account and SteamVR's data policy).
- **Pico** needs a ByteDance account; **SteamVR** comes with Steam's data
  collection; **Monado** with a wired headset sends nothing.
- A streaming client or headset decides what happens to the video it gets -
  and the pictures show your file names.

## GPU

Drawn by [wgpu](https://wgpu.rs): Vulkan, Metal, DirectX 12 or OpenGL,
whichever the system has; no vendor toolkit needed.

- The dedicated GPU is preferred (*Settings › GPU*: automatic, high
  performance, low power - from the next start). The status line says what
  draws (`Vulkan · <adapter>`), and calmly when it is a software renderer
  (llvmpipe, lavapipe, WARP: works, a few frames a second).
- **Two-GPU laptops** (Optimus, PRIME) show OpenGL programs only the
  integrated GPU: when the dedicated one is preferred, the program asks for
  it before graphics start - NVIDIA via PRIME render offload
  (`__NV_PRIME_RENDER_OFFLOAD`, its GLX, EGL and Vulkan vendor), Mesa via
  `DRI_PRIME` - unless already set; if no window comes, it restarts without them.
- Help (H) says what was found and used, and when OpenGL draws although
  Vulkan is or could be there (Mesa: `mesa-vulkan-drivers`; loader: `libvulkan1`).

| Variable | Overrides |
|---|---|
| `WGPU_BACKEND` | the API: `vulkan`, `metal`, `dx12`, `gl` (empty is taken as unset) |
| `WGPU_ADAPTER_NAME` | part of the adapter's name, e.g. `nvidia`, `radeon`, `intel` |
| `WGPU_POWER_PREF` | `high` or `low` (when the setting is automatic) |

`axross-files-matrix --adapters` lists every adapter, API by API, and the one
it would use - paste it into bug reports.

`axross-files-matrix --benchmark [N]` flies a city of N files (default
200 000) for 600 frames offscreen (into a texture: no window, no vsync, each
frame fenced) and reports the adapter, the variant, boxes and draw calls per
frame, CPU and whole-frame times (median, p95, p99), the GPU's own time where
timestamp queries exist, and peak memory.

| Option | |
|---|---|
| `--json` | the numbers as JSON |
| `--frames N`, `--size WxH` | frames (600), size (1920x1080; e.g. `3840x2160`) |
| `--all`, `--flat` | every building, no level of detail; all files in one folder |
| `--no-msaa`, `--no-bloom`, `--no-guard`, `--no-sky`, `--no-post` | what each part costs (`--no-post`: no bloom, guard or sky) |
| `--path spiral\|fly\|orbit\|teleport` | the camera's way |
| `--design matrix\|datastream\|lightgrid`, `--low-detail` | a design and its low detail |

## Troubleshooting

- **No window, or a slow one**: run `axross-files-matrix --adapters` and
  paste it into the bug report ([GPU](#gpu)).
- **Things flicker** (far below when flying high, at a district's edge):
  start with `--debug-lod` and send 10 s of its output. A box over the view
  (and a stderr line a second) shows districts and tiles changing form a
  second, boxes drawn, eye height, near plane (reversed depth, no far
  plane), MSAA, whether the view counts as moving, the height mode, the
  adapter and API.
  - Many changes a second while the view rests: the level of detail.
  - None while it flickers: the depth, anti-aliasing or the driver - say
    which in the report.
  - Changes are gradual by design: a district grows into its buildings or
    sinks into its block over a third of a second, and high up must be a
    quarter past its threshold before it changes.
  - The known flicker high up was shimmer (fine detail streaming past a
    pixel or more a frame). The fix fades detail to its mean light by its
    speed on screen, fades names as they stream past, and blends a fast view
    with its slow average: a dive high up shimmers about a thirtieth of what
    it did at 120 and 240 fps (`tests/shimmer.rs`).
- **The picture dims for a moment**: the flash guard veiled a part about to
  flash ([FLASH_SAFETY.md](FLASH_SAFETY.md)).

## Building

```sh
cargo build --release
cargo build --release --features vr                 # with VR (Linux)
cargo test
cargo run --release -- --benchmark                  # frame times on this machine's GPU
cargo run --release -- --benchmark 200000 --flat    # one folder of 200 000 files
cargo run --release --example bench                 # also the walk, the layout and the memory
```

- Rust 1.95 or later (egui 0.37, wgpu 30). Linux needs only a C compiler (for
  `ring`); the tests render with any wgpu adapter (Mesa's lavapipe in CI).
- With 200 000 files: layout about 30 ms on its own thread; the level of
  detail picks 25 000 - 60 000 boxes a frame in 0.1 - 2 ms (all buildings
  open: about 1 ms); every box is one instance of one draw call. Walking a
  real tree of 200 000 files (warm, four readers): about 0.35 s. The window's
  own work is near 1 ms a frame; the rest is the GPU (llvmpipe: 0.2 s for a
  1080p frame). Details: [PERFORMANCE.md](PERFORMANCE.md).
- Releasing: [RELEASING.md](RELEASING.md).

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

Made-up trees (`--synthetic`) on a made-up machine, rendered by the tests:

```sh
AFM_SHOTS=docs cargo test --test screenshots                           # most pictures
AFM_SHOTS=DIR cargo test --test viewer_window pictures_of_the_viewer   # docs/viewer.png
AFM_SHOTS=docs cargo test --test demo                                  # the demo's town (--demo)
```

## Licence

Apache-2.0 ([LICENSE](../LICENSE)); what it is built from:
[THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md).
