# Changelog

axross-files-matrix turns the data on your mountpoints into a 3D city you
fly through, Matrix style, with real file access.

## 0.2.3 - 2026-12-30

Less flashing first (see *Fixed*); the automatic update check asks before it goes out;
German, English, Polish and Spanish.

### Fixed
- **Photosensitivity - version 0.2.2 and earlier are affected:** switching the heights (B, the
  legend, Settings) while flying low between buildings grew them beside the eye and swept their
  lit edges across the view: C 17 by the flash meter (the WCAG limit is six transitions, three
  flashes, in a second), and the guard did not see lines so fine. New heights are now there at
  once in free flight and while the view moves; on the map, standing still, they still grow.
- A wheel spun over scrollable content (the viewer's text of blocks) could read C 6 before the
  veil: where the window's drawing flashes twice within a fifth of a second the guard now veils
  at once.
- Scrolling or dragging in the window's own drawing veils at the first transition, and the
  inspector laid out anew for another file cross-fades (its preview jumped at once: C 4).
- Turning close past a row of tall, tightly packed towers flashed (also 0.2.2 and earlier: C 4
  to C 6 at one spot, C 8 in a test with random input; the WCAG limit is six, and the flash
  guard does not see lines this fine). Lit outlines streaming past too often are now not drawn
  at all instead of at a seventh of their light; the faces keep a faint tone.
- A cross-fade begins from what was painted last. A change in a frame that was never painted
  brought an older picture back for a moment (also affects 0.2.2; no single key or click was
  found that does it in the program).
- Toasts, the speed note and the frame rate on a simulated timeline follow the window's clock.

- **Windows: the first-start rollback works.** It renamed the old program over the
  running one, which Windows refuses; the broken version stayed. The running program is
  now moved to `<name>.broken-<pid>` first (moved back if the old one cannot take its
  place) and removed at a later start.

### Changed
- **The automatic update check asks first.** Before the first check of a run (at the start,
  then once a day) a strip above the status bar asks *Always*, *Yes* (this time) or *No*;
  nothing is sent before the answer. *Settings › Updates*: ask me first (default), always
  allow or never. If you had chosen to install updates by themselves, that stays; the old
  default ("say when one is out") was no choice and is asked for. A check you start yourself
  is never asked. Connections the program makes by itself are lines in the log.

### Added
- **Four languages**: the window, the menus, the dialogs, the notices, `--help` and the
  command line's messages, and the VR panel are in German, English, Polish and Spanish.
  The language is the system's if it is one of them, else German (**also where the system
  names none of the four, e.g. `LANG=C`: a script's run then reads German**; set
  `AXROSS_LANG=en` there); `--lang de|en|pl|es`, the
  environment variable `AXROSS_LANG` and *Settings › Language* (live, no restart) choose it, in
  this order.
  File and folder names are shown as they are. The texts live in `i18n/*.tsv` (the shared
  `i18n.rs` runtime of axross-shared, kept by `kit.lock`); `scripts/kit/check_catalogs.py`
  holds the four catalogs complete in CI. Log files stay English.
- README and the full README in German, Polish and Spanish; the `.desktop` entry and the
  AppStream metainfo in the four languages.
- The user docs in German, Polish and Spanish: photosensitivity (`FLASH_SAFETY`), what you see, settings,
  other systems, the viewer, the demo, GPU, logs and VR, with install, keys and troubleshooting as
  before; `scripts/check_docs_i18n.py` checks their links, the quoted UI labels against the catalogs
  and the numbers against the English text.

### Security
- zbus 5.19.2 and zvariant 5.15.2 (with zbus_macros 5.19.2, zvariant_utils 4.2.1): fixes for
  denial of service through D-Bus messages (Linux).

## 0.2.2 - 2026-12-14

Logs, crash.log and thread dumps (`kill -USR1`, a watchdog for a hung window); a
distribution's build (Cargo features, PACKAGING.md, metainfo, man page); owned_ttf_parser
0.25.3.

### Added
- Cargo features for distributions ([PACKAGING.md](PACKAGING.md)): `updater`
  and `webpki-roots` (both default, our releases as before); `system-certs`
  trusts the system's certificate store instead of the built-in roots.
- A package's `/etc/axross-files-matrix/no-update-check` turns the update
  checks off.
- In the source tree: AppStream metainfo and a man page
  (`packaging/linux/`).
- **Logs and crash reports** ([docs/LOGS.md](docs/LOGS.md)): a log file
  (`~/.local/state/axross-files-matrix/logs/axross-files-matrix.log`, macOS
  `~/Library/Logs/axross-files-matrix`, Windows `%LOCALAPPDATA%\axross-files-matrix\logs`;
  0600, five files of 5 MB) and `--debug`; `crash.log` beside it with a line for every start and
  every panic with its stack; `kill -USR1 <pid>` (Linux, macOS) writes every thread (the window's
  thread with its stack) there and the window goes on (Windows: a named event, the threads' names); and when the
  window stops answering for 5 s, one such dump by itself (a window at rest is asked for a frame
  ever less often - 5, 10, 20, 40, then every 60 s - so the watchdog costs an idle window next
  to nothing, also on a software renderer). The same module as the other axross
  Rust tools (axross-shared `diag/diag.rs`, kept by `kit.lock`); no new dependency.
- `--debug`, `--frame-stats` and `--debug-lod` keep the window's start in the terminal, as
  `--foreground` does: they write to it (src/detach.rs).

### Changed
- `LICENSE` is the Apache-2.0 text verbatim; its copyright line is in
  `NOTICE`, which every release archive carries.
- `dirs` 6 or 7, `miniz_oxide` 0.9 (as Debian and Fedora have them).
- **owned_ttf_parser 0.25.3, ab_glyph 0.2.33**: upstream yanked 0.25.0 and 0.25.1 (a
  soundness fix) and the supply-chain gate refuses a yanked crate. Only the Wayland title
  bar's font uses them (winit -> sctk-adwaita); taken after a review of the whole diff.
- The log of a start from a terminal (what it said while going to the background) is now
  `~/.cache/axross-files-matrix/detached.log`, not to be taken for the program's log; `--vr`
  writes the log and crash.log too.

## 0.2.1 - 2026-12-09

Quit and Ctrl+Q (⌘Q), the updater refusing every weak release key,
serde_json 1.0.157 and serde 1.0.228.

### Added
- **Quit** on the desktop: a *Quit* button in the bar (its keys in its
  tooltip; where the bar is too narrow for every button: *Menu → Quit*,
  with its keys) and **Ctrl+Q** (⌘Q on macOS), also from the search box
  or a dialog - before, only the window's close button ended the program.
  It closes the window the same way: the walk caches and the settings are
  written. While an update asked for in the Updates window is being
  downloaded, or the new version's start is watched after *Restart now*, it
  asks first (*Keep waiting* / *Quit now*), and so does the window's close
  button then; an update that ends while the question is open lets the
  quit go on. SIGTERM and the restart after a lost GPU never ask. Exactly
  Ctrl+Q: with Shift or Alt it is nothing (Ctrl+Alt+Q types "@" on a
  German keyboard under Windows). Q alone still turns left - with Ctrl
  held it turns nothing. The README's controls list Ctrl+Q; the Help
  window names it in the H row (a row of its own changed what the flash
  tests' random input saw). In VR, *Comfort → Leave VR* already ended the
  program.
- **The bar's buttons go into Menu by the room they need**, not below a
  fixed 1000 points: the badges (DEMO, VIVID), a search's hits and a
  design's wider font widen the bar, and at 1000 - 1100 points buttons lay
  over each other (Quit under Teleport, Sources over Overview).
- **macOS: ⌘Q is the window's.** The window starts without winit's default
  app menu, whose "Quit axross-files-matrix" took ⌘Q before the window saw
  it and ended the program past the question; now ⌘Q asks like Ctrl+Q
  elsewhere. Gone with it: the app menu (the program's name in the menu bar) with its About, Services, Hide (⌘H), Hide Others (⌥⌘H), Show All and Quit (there was no Edit or
  Window menu: copy and paste are unchanged). The Dock's
  Quit and logging out still end the program without asking (the caches
  and settings are written on the way out); tests/macos_menu.rs checks the
  menu on the CI's Mac.

### Security
- **The updater skips every weak release key**, as the shared release
  spec (axross-shared release-spec, SPEC.md R6) asks: all 14 weak Ed25519
  public keys of the reviewed list - the 8 small-order points and the 6
  non-canonical encodings - and every other non-canonical one (y >= p),
  not only the all-zero placeholder. ring accepts a forged signature
  (`R` a small-order point, `S` = 0) for such a key. `SHA256SUMS.sig` is
  verified with the usable pinned keys only; none left: refused ("no
  usable release key"), and the updater does not check at all, neither
  by itself nor from the menu, its window saying so.
  `scripts/sign_release.py` refuses pins holding a weak key or a
  release-spec TEST key. Today's
  pin is a real key: this was not exploitable, the refusal is now
  complete. Tests: `tests/weak_keys.rs`, with every signature and
  Ed25519 vector of release-spec (`tests/data/release-spec/vectors.json`,
  byte for byte axross-shared 99e14e8's).
- **serde_json 1.0.157** (RUSTSEC-2026-0649, RUSTSEC-2026-0650): 1.0.154
  let a `RawValue` built from a map hold text that is not one JSON value,
  and a crafted `$serde_json::private::RawValue` input overflow the stack
  past the 128-level limit (`raw_value` is on here). 1.0.157 checks every
  `RawValue` when it is made. The requirement is 1.0.157, so
  `cargo install` gets the fix too. A young release, taken into the
  supply-chain gate after a review of the whole 1.0.154..1.0.157 diff.

### Changed
- **serde 1.0.228** (with serde_core and serde_derive): 1.0.229 was
  yanked on crates.io on 2026-12-08, and the gate refuses a yanked crate;
  1.0.228 is the last release reviewed in the axross family. No change to
  the program.

## 0.2.0 - 2026-12-05

VR as a preview, two new designs, low detail.

### Added
- **VR, a preview** (Linux only, Windows untested; **never yet run on a
  real headset** - headless and on Monado's simulated headset in CI only,
  on a software renderer). In the release: the Linux build with VR,
  `axross-files-matrix-0.2.0-linux-x86_64-vr.tar.gz` (and the program
  alone, `...-linux-x86_64-vr`, which a VR build updates to); the other
  files (the AppImage, `...-linux-x86_64.tar.gz`, macOS, Windows) have no
  VR. From source: the `vr` feature (off by default), `cargo build
  --release --features vr` or `cargo install axross-files-matrix
  --features vr`.
  `--vr` shows the program in a headset through the desktop's OpenXR
  runtime (Khronos OpenXR 1.1 or 1.0 with `XR_KHR_vulkan_enable2`, no
  vendor SDK; crates `openxr` 0.22 with its loader found at run time, and
  `ash` 0.38, through the supply-chain gate). The window's core drives
  it: every island, the walk cache, search, inspector, viewer, Teleport
  menu, Sources, Settings, legend and spots, on a panel with its own
  keyboard; Open, Show in file manager and Open in axross on the PC's
  desktop with the window's questions first. Teleport and snap turns by
  default, smooth motion with a vignette, seated or standing (kept for
  the next start), the panel following; the moves on one clock and the
  changes of look on another, at most twice a second each; the search's
  pillars change at most twice a second. `--seated`, `--full-detail`,
  `--demo`, `--synthetic`.
- **A flash guard for VR**: both eyes measured on 10-degree fields of the
  head's angles, one veil on both, the head's turn known from its pose
  and each swing told against the frame of its extreme; the guard on its
  own thread, bounded - a guard behind veils the whole picture until it
  keeps up; one gone or caught for two seconds veils it, says so and ends
  VR (the program's exit never waits more than a second for it). The veil
  goes with the world as the head turns and reaches half a field further
  while it turns; the head's travel (a step, a lean) counts as the
  view moving, as a flight does. Held at 72, 80, 90, 120 and 144 Hz
  (`tests/vr_flash.rs`, `tests/vr_gpu.rs`; docs/FLASH_SAFETY.md, "In VR").
  Vivid motion is not offered in VR.
- **Privacy in VR**: no socket from the VR code - no axross MCP server,
  no update check - unless "axross's remote systems" is asked for (the
  Comfort tab or `--vr --axross`; never for `--demo` or `--synthetic`).
  `Cargo.lock` is held to a deny-list of telemetry crates in CI
  (`scripts/no_telemetry.py`, `security/telemetry-denylist.txt`).
- **CI**: a `vr` job - the VR build, clippy, the headless VR tests and a
  scripted session on Monado's simulated headset (its guard engagements
  reported, more than a bound failing).
- A short German guide to VR on Linux: `docs/VR-LINUX.de.md`.
- `THIRD_PARTY_LICENSES.md` lists the VR build's crates too (openxr,
  openxr-sys, libloading 0.9.1).

### Changed
- The README is short - what it is, pictures, the downloads and a
  quickstart; everything else is in `docs/README-full.md` (both are in
  the release's archives).
- **Two designs beside Matrix** (*Settings › Design*, kept in the
  settings, switched live): each a whole mode - its colours, how the
  city's shader draws buildings, floors, sea and sky, and how the camera
  flies. **Datastream**, a 90s film cyberspace: dark blue glass towers
  carrying lines of glowing text in their type's colour (a far folder's
  block a tower of denser lines), slow streams of light rising through
  them, deep blue-black space with faint vertical streams; curved
  fly-throughs that bank a few degrees. **Lightgrid**, a neon grid: dark
  matte blocks traced by crisp lines of light (cyan, orange, white by
  type), a dark glossy floor with an emissive grid, a teal haze on the
  horizon; gliding curved flights with a slight bank. Original names and
  looks, nothing of any film's.
- **A design switched is mixed, not cut**: the old and the new drawn
  together over 1.2 s, the buildings' colours morphing, egui's colours
  cross-faded; one change at a time and at most two changes of look a
  second.
- **Curved flights** (the designs' flight style): a cubic way bent aside
  by a share of its length, as low over the roofs as is clear, the view
  leaning into the curve and banking at most 8° (Datastream) or 6°
  (Lightgrid) into the curve - eased in and out, level at both ends;
  picking and the labels follow the banked view. Reduce motion takes the
  classic flight without the bank.
- **Low detail** (*Settings*, for weaker GPUs): one sample a pixel, and
  the designs' lines of text, streams, sheen, traced bands and fine grids
  drawn as their mean light; `--benchmark --design D --low-detail`
  measures each.
- The flash matrix holds both designs with the guard off at 60, 120 and
  240 Hz in the three windows (and on, and in low detail, in the smallest
  ones), with a fly-through and the design switched every 0.15 s: C 1 at
  most (a teleport), nothing veiled; the screenshots show each design
  (`docs/design-datastream*.png`, `docs/design-lightgrid*.png`).

## 0.1.0 - 2026-12-02

The first release: the MVP of the spec.

### Added
- **Islands**: the local file system and every mountpoint the system shows
  (Linux `/proc/self/mountinfo`, macOS `/` and `/Volumes`, Windows's
  logical drives); pseudo file systems (proc, sysfs, cgroup, tmpfs but
  `/tmp`, overlay but `/`, squashfs, ...) hidden unless the setting shows
  them; network file systems read lazily. Folders given on the command line
  are islands of their own instead.
- **axross's remote backends** through its MCP server
  (`axross-headless-mcp` on the PATH, `axross --mcp-server`,
  `uvx --offline axross-headless-mcp`, or a command in the settings):
  `list_backends`, a shallow `walk_tree`, then `list_directory` folder by
  folder, `get_path_info` and `read_file` for the inspector - read-only;
  the former tool names of older servers work too; saved remote profiles
  can be opened from the Sources window. Without axross: local disks and
  mounts only, and no message about it.
- **The machine's island**: the mainboard as its ground plan, the
  processor's cores as towers lit by their load, the memory's slots and
  modules (from SMBIOS or EDAC where readable without root) lit by how much
  is in use, the PCIe cards, the disks, the network and USB ports; each
  mountpoint's island tied to its disk by a beam of light. Linux reads
  `/proc`, `/sys` and DMI without root; missing data is left out quietly.
  A mount finds its disks through every layer: LVM on LUKS (device-mapper
  slaves down to the disk), MD RAID (all members), btrfs and ZFS pools
  (every device), loop devices. The island grows with the biggest city, so
  it is never a speck beside it. Bind mounts of what another island shows
  and bind-mounted files are left out (a setting shows the bind mounts).
- **The city**: folders are districts (a squarified treemap by the space
  files take on the disk - a sparse file is small; a setting sizes by
  length - with a least footprint for every file, and streets), files are
  buildings (footprint and height by size, colour by
  type, glow by how recently they changed), unread folders dashed
  placeholders, unreadable ones amber. Floating labels with level of
  detail. Digital rain in the sky, code running down the tallest towers,
  scanlines and bloom; edges smoothed with four samples a pixel (a
  setting). A colour legend in the view (L hides it); labels never
  overlap each other, an island's title or the legend.
- **An instanced wgpu renderer** inside egui's frame: one draw call for
  every building, an HDR scene, a bloom chain, the final picture; far
  districts collapse into single blocks and open as you approach (and
  unread folders are read then); a big folder's buildings are cut into
  tiles that collapse one by one; a hard budget of boxes a frame (160 000)
  holds for any tree. The layout, its instances, the cache's encoding and
  every island's move run off the window's thread; an island that does not
  move is not rebuilt.
- **Streaming walks**: one thread per island and a few readers, the city
  growing as entries arrive; symbolic links listed, never followed (a
  folder read later is opened without following a link, and only if it is
  still the folder the walk saw - its device and inode); permission errors
  marked; folders of any size read whole, in pieces; 1024 levels deep (a
  folder below is shown as not entered: deeper than any tree people keep -
  a loop of `mkdir` or a hostile archive makes tens of thousands - and
  each batch's totals are added bottom-up once, so a chain that deep never
  holds the window); a limit of 8 million entries in all, said on the
  status line when reached; names that are no UTF-8 or hold newlines kept
  and shown escaped (`\xNN`), and so are mount points in islands' titles. The mounts, the machine and the folders given are
  looked at on a thread of their own: a dead mount never keeps the window
  from coming. The last walk of each island is cached (checksummed, every
  field checked when read back - a name no walk gives, `..` or one with a
  `/`, refuses the file; a folder and files only you can read, and none
  read that another user could have written; never in the temporary
  folder, where the system names no cache folder nothing is cached;
  pruned by size and age, cleared from the settings; removable, network
  and remote islands only when a setting says so), so the city stands at
  once on the next start while the new walk runs - and stays, marked, when
  its folder cannot be read any more.
- **Flight**: free flight (WASD; Q / E turn left and right, eased, faster
  with Shift - in orbit round the point; Space / C up and down, Page Up /
  Page Down and Ctrl alone too; mouse look on the right button or
  captured with M, Shift faster, the wheel a speed factor), orbit and map
  (drag, pan, zoom, click a district to fly there), flights along paths
  that keep above every roof, walls you slide along. The speed grows with
  the height over the ground and the world's size (slow in a street, a
  third of the world a second high up); it eases in and out (no dead stop)
  and moves in steps of at most 2 m, so a fast flight never passes through
  a wall or the ground; orbit zooms out to three world widths. Home flies
  back to the first view; Z (or the inspect panel's *Frame island*) shows
  the chosen island whole and keeps it framed while it grows.
- **Teleport to other systems**: the Teleport menu lists every connection
  saved in axross's connection manager (MCP `list_remote_profiles`) - name,
  protocol, host and its state: not open, connecting, walking, open,
  failed with the reason - and a filter that searches systems, islands,
  districts, spots and hits at once. Teleporting to one connects it through
  axross's server (`open_remote_profile`, read-only, the `remote` tool
  group; Sources shows the command line), raises its island at once as
  "connecting…", streams its walk and flies there; a time limit and a
  cancel for a hung host; a failure stays on the island and in the menu
  with a retry. Every protocol axross has a backend for works - the list
  comes from axross's registry at run time; families (shell logins,
  shares, cloud stores, phones, mail, databases, version control) have
  their sign and colour, any other protocol the generic look. A backend
  that tells no sizes gets equal footprints and says so; mail stores,
  databases and slow backends are read folder by folder as they are
  approached. A saved spot inside a system opens it again. The matrix
  never asks for or stores a secret: a system that needs one says "needs
  unlocking in axross" and opens axross's connection manager.
- **Systems can be closed** (the menu's *close*; it frees one of axross's
  open sessions). A connect that is cancelled or runs past its time limit
  is given up on the server at that moment (`close_remote_profile`: with
  axross 0.15.186 its slot is free at once, and a retry is not told it is
  "being connected already"); a late success is closed again when it comes.
  A server that ends is noticed: the window says so, keeps the systems'
  last list marked as old, and starts the server again by itself (after 2,
  4, 8 ... up to 60 seconds); every island takes the new server's
  connection, the systems that were open open again on their islands, and
  one that failed with the server opens with a teleport (no *close* first).
  A server that keeps ending within a minute of its start is started five
  times and then left, said in Sources (*try again* any time). The list of
  saved connections is read in pages (tens of thousands fit). When axross's server holds as
  many systems as it may (8), the window says which are open and offers
  to close the one visited longest ago. The Teleport menu costs well under
  2 ms a frame with thousands of systems and half a million hits: its
  rows are made once, only those in sight are laid out, they never move
  under the mouse; Esc closes it first.
- **Teleport**: a menu of the islands, their largest districts, the saved
  spots and every search hit (paged); 1-9 jump to saved spots, Ctrl+1-9 save them;
  a short warp, at most two teleports a second.
- **Search** by name (any part, any case) or glob (`*`, `?`, `[a-z]`)
  across everything walked, a few milliseconds a frame; every hit is kept;
  the first 400 are pillars of light (said); N flies to the next.
- **Inspect and preview**: picking by a ray against a bounding volume
  hierarchy; the path, size, times, owner and mode, type; a preview of text
  (the first 64 KB and 2000 lines, control characters escaped), images
  (at most 128 MB to decode, refused from the header before), a hex dump;
  one preview at a time, the newest asked for; files opened without
  following a link or waiting on a pipe; paths and link targets escaped;
  times in local time; remote files through MCP `read_file` with a byte
  limit, by their exact bytes.
- **Open** in axross (`axross -- PATH`, `axross --profile=NAME -- PATH`
  for a remote backend's saved profile - axross 0.15.186 and later, found
  by asking its `--help` once; an older one is said to be too old, nothing
  falls through), in the file manager (runs nothing), or with the system's
  default program - programs, scripts, desktop entries, shortcuts,
  executables, links and anything on removable or network media only after
  a question that says what may happen (a web page under another name -
  one that starts with `<!--` or a tag such as `<head>`, `<body>`,
  `<meta>` - too). Never through a shell; a path never read as an
  option (Windows's explorer gets it whole, a comma in it no longer cuts
  it); an Open still being checked when anonymous mode comes on goes no
  further.
- **Read-only**: nothing on any disk is changed; the write mode is
  visibly off; "read-only or write?" before the flight can be asked (only
  read-only can be chosen in this release).
- **Settings** in the configuration folder, read robustly (a file that is
  no JSON is set aside, values out of range are brought back); a file or
  folder another user owns or others may write to is not read (it could
  name the server's command) and never written into, nor one reached
  through another user's link in the folder's place (it is opened
  without following one); the user's own links - a dotfile manager's,
  GNU stow's, for the folder or the file - are read and written through
  and stay links; settings that cannot be saved are said once, never
  lost in silence; without a home the folder is the session's own
  (`$XDG_RUNTIME_DIR`) or one of the user's own in the temporary folder,
  never a shared one (the update's downloads and the background copy's
  log too).
- **Small windows**: below 1000 points the bar's buttons go into a menu,
  the READ-ONLY badge always stays; the status line is cut short with the
  rest in its tooltip; every window scrolls. Keys work with a button in
  focus; the mouse is let go when the window loses focus.
- **An idle window rests**: nothing is drawn while hidden or minimised;
  when nothing moves only the rain asks for frames (8 a second, a setting;
  0 stills it), one a second unfocused.
- **Every folder is read once**: a big folder streaming in pieces or pages
  is never read again when the window asks for it meanwhile (it was
  counted twice). Folders past the longest path a system takes - its own
  PATH_MAX (1024 bytes on macOS, 4096 on Linux), or any path it calls too
  long - are read folder by folder (`openat`) from the island's root, its
  own links followed as named (macOS's temporary folder lies below the
  link `/var`); macOS's 256 descriptors are raised to what it allows.
- **Answers read into typed, bounded shapes**: lists cut at their bound
  and the rest skipped unbuilt, strings cut, wrong types counted as
  missing; no answer is held as a generic JSON tree (four million tiny
  objects cost about their own size). Every string a server sends is cut
  and escaped; a saved connection whose name is blank or holds control,
  invisible (every format character, separators, variation selectors,
  tags) or bidirectional characters is left out (and counted). Calls
  without file data take answers of at most 8 MiB. The server runs under
  a guard of its process group (on Windows in a job object): its own
  children end with it, also when this program is killed, and a server
  that never answers is ended and reaped with its whole group (a start
  that timed out left two running before); its last words in an error are
  escaped.
- **A preview never waits on a dead file**: each on a thread of its own,
  one that does not answer is left behind after five seconds; a request
  that finds three threads busy for 300 ms gets a fresh one.
- **The Open guard is an allow-list of everyday types**: text, source
  code, configuration, documents (the old Office ones too), archives,
  pictures, sound, video and PDFs open without a question (README,
  LICENSE, Makefile and the like as well) - when their first bytes agree:
  no program, script or desktop entry, no web page under a picture's name,
  no zip under a picture's or a text's, no old Office file (macros) under
  a docx's. A type nobody listed asks, says it is unknown, and offers "do
  not ask again for this type" (Settings › Opening asks again). Programs,
  scripts, shortcuts, links and special files (a pipe, a socket, a
  device) always ask.
- **Every script drawn**: fonts for Chinese, Japanese, Korean, Arabic,
  Hebrew, Indic scripts, Thai and symbols are found among the system's on
  a thread of its own (the window never waits for the scan) and added as
  fallbacks; a character no font has is a box, never a stop. Each font is
  checked whole before the window gets it - read by egui's parser, laid
  out, and every glyph drawn once (unhinted and hinted) within a time
  budget, inside `catch_unwind`; one with a hole is left out and said. A
  frame that still fails with a font drops the fonts found for egui's own,
  says so and goes on.
- **The far view**: the first view and Home look across the biggest city
  15 degrees down, the island whole in the window (2 million files too),
  the horizon and the rain in its upper third; the Overview button keeps
  the map. A far district keeps a skyline: its block is as high as the
  90th percentile of its buildings (never their mean) and its five
  tallest still stand as towers; far roofs are raised gently with the
  distance (1 near, growing with its log from 300 m, about a tenth of the
  city's width in relief); far faces carry lit specks of windows, far
  blocks stand back from their plates so the streets stay lit lines of at
  least a pixel and a half, a green glow along the horizon, rain mirrored
  in the far water, fog tinted green-black that lies low (towers rise out
  of it) and never takes more than 72 % of a city's contrast; ground grids
  and faces smaller than a pixel fade to their average (no shimmer). No
  blown-out specks (bright points far away are pressed down). Search hits
  are tinted beams a few pixels wide at least, with a ring on the ground;
  the teleport's warp is strongest at the cut and fades. A connecting
  island's outline breathes, a failed one is hatched amber with its reason
  on a line of its own, a system's empty plot carries its protocol written
  large, an empty folder says so. Near the machine's island the legend
  names its parts, and their labels are brighter.
- **Truly idle**: the machine's load wakes the window only for a light
  that moves visibly, and not at all while it rests (hidden, unfocused,
  no frames while idle).
- **Settings**: a value of the wrong type resets that value alone (inside
  a nested object or a list too: `mcp.enabled`, `bookmarks[2]`, an item of
  a list of plain values), the file as it was is kept as
  `settings.json.bak` (an earlier copy never written over) and the window
  says so, naming a few; a byte order mark reads; a list is salvaged to
  its first 64 items (a huge broken file costs no time), and keys the
  settings do not have are left out without a trial (thousands cost no
  time); Settings measures
  the walk cache when it opens; the file only the user can read (0600 in a
  0700 folder).
- **First start and empty states**: a one-line key hint until the first
  key moves the camera (closable; the Help window keeps it); Help and
  Settings open tall enough to read; with no folder at all the view says
  how to add one. Sources adds and removes folders and stops a walk
  without a restart; Teleport opens at the left above the legend, Sources
  and Settings at the right. Counts say "1 island", "1 entry".
- **axross's server, hardened**: answers longer than 32 MiB are read past
  in bounded memory and fail their call at once, as does an answer that is
  no JSON; three such and the server is ended; names with a slash, a
  dot-dot or a control character are refused (and counted); the server is
  killed and reaped at the end with its process group, a call still
  waiting included (Linux: also when the program dies).
- **What is drawn is what is picked**: the far roofs raised by the shader,
  the towers over far blocks and the far towers widened to two pixels are
  picked, highlighted and labelled as drawn (one function, shared by the
  shader and the window, with a test over raised towers at 200 000 and 2
  million files); a slim far tower is raised at most twelve of its widths.
  The pointer on a far tower's light names it: where the ray meets nothing,
  what stands within two points of it is named (a tower two pixels wide,
  its glow a pixel beside it); the raise reckons in pixels on a HiDPI
  screen too. A test reads the rendered silhouette itself.
- **The camera is never shut in**: an eye inside a building is lifted out
  over its roof (on a switch of mode, a zoom into a roof, every frame of a
  flight whose path grazes a roof, a teleport); the orbit's zoom stops
  before the first building on its way in, however far a notch of the
  wheel goes (never out through the far side of a tower); the orbit's
  pivot is always on the ground; keys that move nothing say why.
- **Open, closer**: a folder that is a program (a macOS bundle of any type
  - `.slideSaver`, `.component`, `.vst`, `.audiounit`, `.framework` ... -
  or any folder with `Contents/Info.plist` or `Contents/MacOS`, a Linux
  AppDir, a Windows shortcut folder) always asks; a web page or Java Web
  Start file under a name the desktop opens by content (`LICENSE`, `x.lst`,
  XHTML in `.xml`), PostScript in a `.pdf`, and types that run (`xlsb`,
  `pyc`, `ahk`, `rdp`, ...) always ask, never "trusted for good"; the file
  is looked at again right before it is opened and not opened if it was
  swapped (another file or a link in its place); a check that hangs on a
  dead disk is said after a second and a half. The question says what
  Enter does (shows the file in the file manager, opens nothing).
- **Keyboard and windows**: T puts the keyboard in the Teleport filter (a
  count of what matches beside it; what it held is selected, so typing
  replaces it); Down and Up (or Tab and Shift+Tab) go through the menu's
  rows, Enter takes the row - or the first one, from the filter - and the
  arrow keys never fly the camera while the menu is open; Space never
  presses a button that has the keyboard's focus (it moves up); the keys
  are in one table (the hint, Help and the README say the same); Esc closes the menu, then Help,
  Settings and Sources; Settings and Sources stay in the 3D view's area,
  off the inspect panel; the wheel's speed is said in the view for a
  moment; the first-start hint goes for a mouse user too.
- **Sources**: folders are made whole (`~`, links, `..`) and compared so -
  the islands' folders too (a link to an island's folder is that island):
  one island a folder, none inside another; a file or a missing folder is
  no island; several local folders are framed together in the first view; added
  folders are islands at every start until removed; removing an island
  keeps the choice on another; thousands of systems cost no more than a
  few (only the rows in sight). A chain of folders thousands deep is read
  from the nearest open folder above (a call a folder, not one per level
  above it); `--dump-city` says how far its walk got.
- **Previews** of Latin-1 and UTF-16 text show the text, not hex.
- **The demo** (`--demo`, *Start the demo*, offered at the first start): a
  made-up town - a home folder, a NAS, and as systems a web server, a
  cloud bucket, a phone, a printer that needs unlocking, an FTP server that
  fails - and a computer with its cores at work, nothing of this machine's
  read; landmarks (a terabyte file, a folder sixty deep, tens of thousands
  of tiny files, a corner that changed a moment ago and glows), a few files
  that keep changing, a tour with captions that any key takes over, a DEMO
  badge. The same seed, the same town. It runs on settings of its own,
  in memory, never written: nothing of the user's folders, spots, server
  command or axross shown, read or run (a server start under way when
  the demo comes is given up: its result or error is never shown), the GPU's model not named, the
  settings file left as it was - only looked at, even a damaged one is
  neither set aside nor copied (a canary test fills every place the
  settings can name and looks for it in every text the demo shows).
- **Heights in three modes** (B, the legend, Settings): the skyline (as
  before), logarithmic (every tenfold a step) and true size (the height
  linear in the bytes: 10 GB a thousand times as high as 10 MB; one scale
  over the whole city - the biggest file eight tenths of the biggest
  island's side - or with Shift+B each island its own; the system's trees
  always their own). Files too small for the scale are dashed slivers;
  the legend says which scale and what it is ("one scale for the city:
  100 m = 1.2 GB"; with its own scales, the nearest island of files'),
  each island's
  tallest file is labelled with its size; far blocks keep their tallest
  files standing at their true height; no far roof is raised in these
  modes (picking, labels and the culling follow); Overview frames the
  tallest tower. The city grows into the new heights over a second
  (heights and colours blended, never a jump: the flash rules).
- **Access view** (P, the legend, Settings): the colours say whose an
  entry is (yours, root's, a system user's, another person's, unknown) and
  what you may (read and write, read only, nothing - with an amber edge,
  also in the type view), amber for set-user-id and set-group-id, pale
  amber for what anyone may change - from the mode, owner, group and your
  groups as the walk's `lstat` read them (kept in the walk cache); root
  is who has the capabilities to pass a file's mode (`CAP_DAC_OVERRIDE`,
  `CAP_DAC_READ_SEARCH`), a root without them sees by the mode, a folder
  the walk could not list is no access whatever its mode says, and a file
  system mounted read-only is written by nobody.
  What is yours to read and change is lit as a lived-in building (the
  exceptions stand out by their dimmer tones). The
  inspector says the owner, the group, the mode (`rwsr-xr-x`), "you can:
  read, run" and what stands out; the search takes `is:unreadable`,
  `is:world-writable`, `is:setuid`, `is:setgid`, `is:setid`, `is:sticky`,
  `is:readonly`, `is:writable`, `is:exec`, `is:device`, `owner:me`,
  `owner:root`, `owner:system`, `owner:other`, alone or with a name (the
  access legend has buttons for the first three). Linux and macOS by the
  mode (ACLs not read), Windows by the read-only attribute, remote
  backends unknown.
- **The system's own trees** as islands of their own kind beside the
  machine (on by default, a setting hides them): `/dev` (block devices as
  large as their disk, tied by beams to the machine's disks, character
  devices small; nothing opened, not even for a preview), `/proc` by
  memory (each process one building as large as its resident memory, owned
  by its user; `self`, a process's `root`, `cwd`, `fd/`, `task/` never
  followed or walked; read again every ten seconds on a thread; the
  preview of a process its status and command line, of a `/proc` file at
  most 16 KB within 0.4 s, a deny list for `kmsg`, `kcore`, `mem`,
  `environ` and the like) and a shallow `/sys` (three levels, no file
  read). Open is refused there and a hard guard refuses any write; a
  device is never opened by any preview anywhere (lstat before the open).
  macOS shows `/dev` only, Windows none.
- **The viewer** (V, *View here*): the chosen file opened in the city - a
  panel beside its building and a lit screen over it - read from the
  disk or through axross's server (`read_file` with an offset, in
  windows of 4 MB, off the window's thread, with progress and Cancel):
  pictures, text, Markdown and code (a megabyte at a time), a PDF's pages
  as text with its details, a sound's tags and length (a WAV's waveform),
  a video's length and size, ZIP, TAR and gzipped TAR listings, SQLite
  tables with their first rows, hex for the rest. The kind is decided by
  the content, the same for local and remote (a test: every kind x local
  and remote, misnamed files too; text by its byte order mark - UTF-8,
  UTF-16, UTF-32 - a UTF-8 mark before binary bytes is hex; an MP3 needs
  two frame headers in a row). Every reader holds budgets - 8 s of work,
  64 MB kept, compressed streams stopped at 16 MB each and 64 MB a file,
  PDF pages, characters and objects counted, nested objects to a depth,
  an archive's names cut at 240 characters and 4 MB in all, a database's
  cells at 32 characters, a PNG's ancillary chunks (a colour profile that
  inflates to gigabytes) left out before decoding, in the inspector's
  preview too - and looks at them and the cancel object by object and
  entry by entry; a panic is an error shown. On Linux the readers run in
  a process of their own, limited in memory and processor time (12 s,
  `--viewer-child`): a reader that would take more ends that process,
  never the window. A hostile corpus (2^64 size fields, PDFs of
  overlapping strings, unended hex strings, streams without end, object
  streams of duplicates, decompression bombs, a million-entry archive,
  240 names of 64 KB of control bytes, 12 000 long names in 200 KB, a
  PNG's 400 MB profile, a database whose overflow pages point back at
  themselves) and a fuzzer hold every reader to its budget in
  the tests, on Linux, macOS and Windows; a cancel is heard within
  milliseconds in-process. The panel lays out only what is in sight and
  cuts every line of a file before it is laid out; the window draws the
  hostile archives through the GPU in a test (a row of 262 140 glyphs
  once ended the program: a vertex buffer past wgpu's limit). Local files are opened without
  following a link or blocking and checked by their open handle (a fifo
  or device swapped in is never read; nothing asked of the disk on the
  window's thread; on Linux a file on proc, sysfs, debugfs and the like
  reached through a folder swapped for a link is refused by its open
  handle; a file the window's process judged text is opened as text,
  never sniffed again there); a file's own words - a PDF's title and
  text, a song's tags - are shown as safe text (no control or bidi
  characters); UTF-16 and UTF-32 text read the same past the first
  megabyte; remote reads stop at a cancel between calls and give
  up on a server that hands out too little at a time; an axross that
  ignores the offset is named. Sound and video are not played and PDFs
  not drawn (no such parts in the program: axross's viewers are offered).
  The panel is opaque and stands beside its building, never over it nor
  over the legend; the inspector then points to it instead of its own
  preview, and its hex dump fits the panel; a picture's panel is as tall
  as the picture and its details. A file the access view says
  you may not read is not shown (in the demo's made-up town too). A new view at
  most twice a second, faded in; a scroll or page by the keys at most
  twice a second, cross-faded (keys that come back leave nothing
  waiting); the panel changes side only for clearly more room (or when
  its side is too narrow for it), at most twice a second, cross-faded -
  kept on the narrower side it is narrower, never over the building; the
  panel drawn into the city's picture,
  measured and veiled by the flash guard with it (the flash meter holds
  held keys on stripes of text, Markdown, hex, PDF pages and tables, and
  the wheel). Off in anonymous mode (F9 closes an open
  one); the demo's server serves made-up content of each kind, its sizes
  included (its archives open).
- **`--debug-lod`**: the level of detail's numbers over the view and once
  a second on stderr - districts and tiles changing form a second, boxes,
  the eye's height, the near plane and the depth, MSAA, whether the view
  moves, the height mode, the adapter and its API - to capture a flicker
  on another GPU (README: Troubleshooting).
- **Anonymous mode** (`--anonymous[=hide|replace]`, F9, the bar's badge,
  Settings): every name the window shows - files, folders, islands,
  paths, the machine's host and parts' models, saved connections, hosts,
  users, spots, messages, the GPU's model, the server's command, the
  update window's install paths - made up
  (stable for the session, from a random key, keeping a file's kind) or
  hidden; a server's or system's error only as the kind of trouble; search,
  preview, the viewer and Open off while it is on (switching it on closes
  an open viewer and the Open dialog, an Open still being checked goes no
  further, a cleared field's undo brings nothing back; F9 works in any
  dialog or text field); `--dump-city --anonymous` too. A test fills a tree, a
  machine, saved connections, the server's errors, the configured command,
  the GPU's name and a file open in the viewer with a canary word, opens
  every window and panel and looks for the word in every text the window
  shows.
- **Performance, measured**: `--benchmark` says where the CPU's time goes
  (level of detail, instances, encoding and upload), how the city was made
  (walk, layout, picking boxes, instances), the peak memory, and takes
  `--path spiral|fly|orbit|teleport`; `tests/perf.rs` guards the window's
  work a frame and its level of detail, allocations, the first city cold
  and cached, walks and the walk cache - each held to twice its time on
  the reference machine, scaled to this one by a calibration measured in
  the same run (docs/PERFORMANCE.md). The picking boxes'
  hierarchy is built in half the time; the level of detail tests a
  district's raised box only when it is needed and none below a district
  wholly in view; picking under a still pointer and view is not cast again.
- **The Matrix theme**, the theme system ready for more.
- **A flash guard** as axross-amp's: the picture shown is measured on a
  grid on the GPU (each cell its area's mean, 256 taps) and read back;
  where a field flashes more than three times a second it is veiled with
  soft edges towards its own slow average, dimmed by at most 40 %, never
  black. A field flashes when a quarter of it turns one way at the same
  time (40 ms) whatever the rest does - a checkerboard reversing, two
  halves in turn, a strobe behind a flight are caught - and, while the
  view is still, also when over a few frames more of it turns one way
  than the other by a quarter. While the view moves, each field of the
  last frame is shifted to line up with this one, and only what the
  shift does not explain counts: the city streaming past is motion, a
  flash in it is not (only a shift is lined up: a zoom is no free pass).
  Above 60 Hz the guard judges both the frame before the 60 Hz blend
  (undone exactly), taken once a sixtieth of a second - what a 60 Hz
  display shows - and every frame as the screen shows it: a strobe, a
  square or a checkerboard flashing behind a flight, and a picture that
  flickers with the frame rate, are veiled at every rate from 60 to 240
  Hz; a resize carries the guard and its veil over to the new grid.
  The guard covers the whole window: everything egui draws - the bars,
  the inspector, the viewer's panel, the names, Help, Settings, the
  dialogs, menus, tooltips - is drawn by the city's renderer into one
  frame with the city, measured and veiled with it (a cell under egui's
  drawing is measured by its halves too, and never lined up with the
  view's motion). Before the guard need act, on one clock for all: a
  window or view opened or closed (a key, a click on the bar, its close
  button, Esc; the viewer's own Close and the inspector's View here at
  once, cross-faded), the inspector's preview swapped
  (keeping the last one until the next is ready, said so, its details
  not taken for the chosen file's; a file with nothing to read swaps to
  no preview in its turn too), the viewer's page
  turned or its panel moved - each cross-fades, the next half a second
  after the last at the soonest (the window as a whole changes at most
  twice a second); anonymous mode and the choice of a building at once,
  cross-faded; a held key opens or closes no window more than once, a
  window asked too soon waits its turn as the state asked (Esc takes
  back one asked open); the wheel's notches set the zoom's goal half a
  second ahead at most; the whole window is shown as a 60 Hz display
  shows it at any refresh rate (each frame blended with the last by its
  share of a sixtieth of a second, an exponential blend: a third of the
  picture before still shows after a sixtieth at 240 Hz, nothing to see
  after a twentieth - a faint trail): fine detail under a zoom flickers
  no faster at 240 Hz than at 60.
  What streams past in a flight is calmed point by point by how fast it
  crosses the picture (window specks, lit windows, code, beams), while the
  skyline ahead, the edges and the rain keep their light: flying keeps the
  look of the city standing still. Flying, boosting, a street, a next-hit
  flight, teleports, orbit, Home, the wheel a notch a frame and a thrown
  mouse are held to no veiled frame at 30 and 60 frames a second at
  20 000, 200 000 and 2 million files (and in a small window); checkerboards
  of 2 to 24 checks at 4 to 30 Hz, halves, a square, red and flashes behind
  a flight are held within the rule. The frames are held to an independent
  meter in the tests.
- **Calm in motion at any frame rate**: fine detail streaming past - lit
  windows, specks on far roofs, the code on the towers, the edges' glow,
  the search pillars, the rain's glyphs in a turn - gives way to its mean
  light by how often it passes a point on the screen (its speed in pixels
  a second over its size in pixels, in every direction of flight,
  straight ahead too); large faces near by keep their detail. The view's
  motion is followed within a few frames as a motion starts. The names
  on districts and buildings fade the same way as they stream past, the
  speed shown in the bar changes four times a second at most, and while
  the view moves the picture as shown is blended with its slow average
  (up to 55 % as the motion grows: the large shapes of a turn or a fast
  flight sweep each pixel less sharply, a little like motion blur); Q and E turn 45° a second (80°
  with Shift), from 80° and 140°; the orbit's zoom goes at most twice
  as near or far a second however hard the wheel is spun. The
  guard's
  cells are 16 pixels in any window (they were a 48th of its width). The
  tests hold the picture as shown, veiled or not, to the independent
  meter for a flight, a boosted flight, Q and Shift+E held, the wheel and
  teleports over 200 000 files, and the demo's tour, at 60, 120 and 240
  frames a second in the default window, the smallest (640 x 420) and
  half a laptop's screen (683 x 700): at 60 a boosted flight read C 31 and
  Q held 19 before (the rule: 6), the tour 12; now every case reads 1 at
  most. A dive high up shimmers about a thirtieth of what it did at 120
  and 240 frames a second (`tests/shimmer.rs`, 1080p, OpenGL: 1.32 % of
  the view below flipping and back a frame at 120 before, 0.04 % after). The tour's flights are slower and its search step makes one
  flight, not one every few seconds.
- **Vivid motion** (Settings, off by default): the full sparkle in flight
  - no calming of fine detail by its speed, the names unfaded, no blend
  of the picture in motion, the faster turn (80°, 140° with Shift) and the
  zoom notch by notch - turned on only after a photosensitivity warning
  is confirmed, kept like any setting, overridden by Reduce motion, left
  alone by anonymous mode (off in the demo, whose settings are its own),
  a *VIVID* badge in the bar while it is on (a click turns it off).
  Outside the flash guarantee
  (docs/FLASH_SAFETY.md); the guard stays active and a test holds that it
  still catches strobes and checkerboards in it.
- **Calm high up**: a district near the threshold between a block and
  its buildings keeps its form until it is a tenth past it - a quarter
  from 2 km up (no flipping from frame to frame); a district that changes
  form does so over a third of a second, its block sinking as its
  buildings rise from the block's top in its colour and light (nothing
  pops in or out); the adaptive level of detail changes only while
  the view moves, and the budget of boxes starts from where the last frame
  ended; the near plane grows with the height (a fiftieth of it, at most
  40 m), so floors 5 cm apart a kilometre below keep their depth on every
  GPU and backend (OpenGL may keep less of the depth's precision).
- **The GPU**: the dedicated one preferred (*Settings › GPU*: automatic,
  high performance, low power), never a software renderer while a GPU is
  there; `WGPU_ADAPTER_NAME`, `WGPU_BACKEND`, `WGPU_POWER_PREF` override
  it. The status line names the API and the adapter, and says calmly when
  it is a software renderer. On a laptop with two GPUs (Optimus, PRIME)
  the dedicated one is asked for before the graphics start - NVIDIA's own
  driver through PRIME render offload, a Mesa driver through `DRI_PRIME`
  (variables the user set stand; a window that cannot be made so is made
  again without them; the variables the program set are not handed to the
  programs it opens nor to axross's server, axross asked for its help,
  the readers' process or a new version started after an update) - and
  the help window and
  `--adapters` say what was found and used (`--adapters` choosing as the
  window does, with the saved setting, and marking a software renderer),
  and when OpenGL is used though Vulkan is there or would be with its
  driver (in anonymous mode without the model). Graphics that cannot start
  are said in words, not as wgpu's error; an empty `WGPU_BACKEND` is taken
  as unset. A GPU's device lost (a driver reset, the GPU taken away): what
  is kept is written and the program starts itself again, once.
- **`--benchmark [FILES]`**: a synthetic city (200 000 files) flown through
  offscreen with no vsync - the adapter, boxes and draw calls per frame, the
  CPU side and the whole frame as median, p95 and p99 (and the GPU's own
  time where the backend has timestamp queries), the variant it ran, as
  text or JSON; `--flat` puts the files in one folder, `--no-msaa` draws
  without smooth edges, `--no-bloom`, `--no-guard`, `--no-sky` and
  `--no-post` without the bloom, the flash guard's measuring, the sky's
  rain or all three (what each costs). `--adapters` lists every GPU
  adapter found, API by API. The whole command line is read: an unknown
  option or a stray word ends with code 2 and says what was likely meant
  (`--nomsaa`: did you mean `--no-msaa`?).
- **Less fixed cost a frame**: the sky and its rain are shaded only where
  nothing stands (drawn after the city, the depth test turns covered
  pixels away first); the picture is drawn straight into the window's
  frame (no texture of its own and no copy); the slow average is kept at
  half the size; no motion blur pass (a fast view's blend with the slow
  average is one more sample in the last pass).
- **Headless**: `--version`, `--self-test`, `--dump-city DIR [--json]`
  (names exact in JSON, with their bytes as base64 when they are no UTF-8).
  `--` ends the options: after it every argument is a folder.
- **Signed updates** from the GitHub releases (as axross-amp's), checked
  against the pinned release key (`scripts/sign_release.py keygen` refuses
  a path inside a checkout or a folder others may read; `*.pem` and
  `*.key` are ignored by git); in the default mode a new version, an
  installed one, one installed by another copy and an install that failed
  are said in the window (the error without install paths); the start on
  the integrated GPU after the dedicated one gave no window still counts
  as the new version's first, never as its failure; CI with the
  supply-chain gate and the
  release binary's `--self-test`,
  tests and builds on Linux, macOS and Windows; releases with an AppImage,
  a DMG and a draft for signing.

### Known

- **Hybrid laptops (Optimus, PRIME)**: the dedicated GPU is asked for
  through PRIME render offload before the graphics start, found from
  `/sys/class/drm` - tested on fixture trees of such systems, not yet on
  such a laptop. With NVIDIA's own driver under Wayland the EGL vendor
  must be NVIDIA's for OpenGL to reach it (the offload names its vendor
  file where it is found - else the help says OpenGL may stay on the
  integrated GPU); where
  the variables are set already they stand, and where no window comes of
  them the program starts again without them - on the integrated GPU
  (the copy that goes to the background knows the variables as the
  program's by a mark of its own and keeps that way back). A desktop
  whose discrete card draws the screen asks for nothing; an AMD APU beside
  an AMD card (both amdgpu) is told by its memory - a carve-out smaller
  than the card's - and asks for the card with `DRI_PRIME`.
  OpenGL is used where Vulkan has no driver (`--adapters` says so;
  Mesa's Vulkan driver or the Vulkan loader missing is the usual cause).
- **The fixed cost a frame** measured on a real GPU (about 7 ms at
  1080p on an integrated Intel GPU through OpenGL) was cut (the sky only
  where nothing stands, no copy of the picture, a smaller slow average,
  no motion blur); what it is now has not been measured on that GPU yet.
- **Flicker far below when flying high**, seen on a real GPU, was not
  reproduced as a flicker on the software renderer. Districts now grow
  and sink instead of popping, with a wider band high up, and the near
  plane grows with the height. Measured (`tests/flicker.rs`, 1256 m over
  200 000 files): in a level flight at 150 m/s few districts cross the
  threshold (most "form changes" are districts coming into view and
  leaving it), and even with the threshold swept through eighteen
  districts a frame the popping changes about a tenth of a per cent of
  the view below - the 3 % of strongly changing pixels in such a flight
  are the city's motion. Review 7 reproduced it as shimmer in a dive at
  120 frames a second; the calming above cuts that to about a thirtieth. `--debug-lod` shows what
  happens where it is still seen (send 10 s of its output).
- **The viewer** shows no PDF page as drawn, plays no sound or video, and
  decodes PNG and JPEG only (GIF, WebP, HEIC, TIFF are named and offered
  to axross): the program carries no renderer, player or decoder for
  them, and none was added.
- **Access by mode only**: ACLs (Linux, macOS) and Windows's access lists
  are not read; such a file is shown by its mode or read-only attribute
  (a read-only mount is read, see above).
- **The release's Linux build image** (`almalinux:9` in release.yml) is
  not pinned by its digest yet: the registry cannot be reached from where
  this was written; the command to get it is in the workflow.
