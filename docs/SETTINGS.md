**English** · [Deutsch](SETTINGS_de.md) · [Polski](SETTINGS_pl.md) · [Español](SETTINGS_es.md)

# Options and settings

Back to the [full README](README-full.md#settings).

## Command line

```sh
axross-files-matrix                      # every mountpoint, axross's backends, the machine
axross-files-matrix ~/projects /srv      # islands of these folders only
axross-files-matrix -- -odd-name         # after `--` every argument is a folder
axross-files-matrix --demo               # a made-up town (see DEMO.md)
axross-files-matrix --synthetic 200000   # a made-up city, to look at or measure
axross-files-matrix --dump-city DIR --json   # the city as JSON, no window
axross-files-matrix --adapters           # every GPU adapter and the one used
axross-files-matrix --benchmark          # frame times on this machine (see GPU.md)
```

- `--help` lists every option.
- Started from a terminal it goes to the background (`--foreground` or `-F`
  keeps it there, and so do `--debug`, `--frame-stats` and `--debug-lod`, which write to it);
  what it says meanwhile goes to `~/.cache/axross-files-matrix/detached.log` (macOS
  `~/Library/Caches/axross-files-matrix/detached.log`). The program's own log:
  [LOGS.md](LOGS.md).
- An unknown option is an error, with the one likely meant.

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
| `--benchmark ...` | see [GPU.md](GPU.md#benchmark) |
| `--self-test`, `--version`, `--adapters` | checks and reports |
| `--vr ...` | see [VR.md](VR.md) |

## Sources

**Sources** (the bar's button) lists the islands and what their walks found.

- Add a folder by its path (`~` is home): walked at once, an island at every
  start until *remove*.
- One island a folder: the same folder again (through a link or `..`), one
  inside an island or one holding an island is refused, with the reason.
- *stop* ends a walk (what it found stays); *walk again* reads it again.

## Settings

- Stored in `settings.json` in the configuration folder
  (`~/.config/axross-files-matrix/` on Linux).
- A file that cannot be read is set aside, not fatal.
- The walk cache is in `~/.cache/axross-files-matrix/` (only you can read it).

| Group | Settings |
|---|---|
| Mode | read-only (the only mode in this release), the question before the flight |
| Islands | pseudo file systems, bind mounts, the machine's island, the system's own trees, sizes on disk or by length |
| City | heights (skyline, logarithmic, true size; one scale for the city), colours (by type, by access) |
| axross | the MCP server and its command |
| Walk cache | size and age, whether removable, network and remote islands are kept, *clear* |
| Look | design (Matrix, Datastream, Lightgrid), labels, sky in motion, bloom, scanlines, smooth edges, low detail, frames a second while idle, reduce motion, vivid motion |
| Other | GPU, opening, anonymous from the start, mouse, updates |

## Vivid motion

Off by default.

- Keeps the full sparkle in flight - lit windows, glowing edges, names -
  with no motion blend, the faster turn (80°/s) and a notched zoom.
- May flash on fast motion at high refresh rates, so it turns on only after
  a confirmed photosensitivity warning.
- The flash guard stays on, but vivid motion is outside the measured
  guarantee ([FLASH_SAFETY.md](FLASH_SAFETY.md#vivid-motion-outside-the-guarantee)).
- Reduce motion overrides it; anonymous mode leaves it as it is; the demo
  has it off; a *VIVID* badge in the bar turns it off with a click.
