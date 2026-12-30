**English** · [Deutsch](CITY_de.md) · [Polski](CITY_pl.md) · [Español](CITY_es.md)

# What you see

Back to the [full README](README-full.md#what-you-see).

## The city

- **Islands**: the machine in the middle, local mounts in a ring round it,
  axross's remote backends further out (bluish); beams from a disk on the
  machine to the islands on it.
- **Buildings**: colour by type (Matrix's here; each design has its own):
  - source code bright green, documents pale, images teal, video lime,
    audio mint, archives gold, programs deep green, data blue,
    configuration soft green;
  - recently changed files glow and have more lit windows.
- **Blocks**: a far district as one block in the colour of what fills it
  most, as high as the 90th percentile of its buildings, its tallest still
  standing as towers; far away the city is drawn a little higher.
- **Outlines**: dashed - a folder not read yet; amber - a folder that could
  not be read. The legend (L) says all this.
- **Sizes**: by the space a file takes on disk (a sparse 4 GB file is small),
  every file with a least footprint; a setting sizes by length.

## Designs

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

## Heights: skyline, logarithmic, true size

**B** (or the legend's first line, or *Settings › Heights*); on the map,
standing still, the city grows into the new heights over a second, in flight
they are there at once.

| Mode | Height |
|---|---|
| **Skyline** (default) | square root of the size, some variety, at most 3/10 of the island - to fly through, not true |
| **Logarithmic** | each tenfold the same step, from 1 KB at the ground to the biggest file |
| **True size** | linear in bytes: 10 GB stands 1000x as high as 10 MB; footprint stays the treemap's |

True size:

- One scale for the whole city: the biggest file of all stands 8/10 of the
  biggest island's side.
- **Shift+B**: each island its own scale (its tallest label then says the
  scale). `/dev`, `/proc`, `/sys` always have their own.
- Files too small to see are dashed slivers.
- The legend names the scale ("one scale for the city: 100 m = 1.2 GB ·
  tallest 12 GB"); each island's tallest file is labelled with its size.
- A far block is as high as nine in ten of its files, its tallest on it at
  true height. Nothing is raised from afar (the skyline's far roofs are).

## Colours: by type or by access

**P** (or the legend's second line, or *Settings › Colours*) colours by
**access** as the user running the program sees it.

- Read from each entry's mode, owner, group and your groups, as `lstat`
  read them (no link followed, no file opened).
- Root counts as root only with `CAP_DAC_OVERRIDE` / `CAP_DAC_READ_SEARCH`
  (from `/proc/self/status`); a container's root without them gets what the
  mode allows.
- A folder the walk could not list shows as no access.

| Sign | Means |
|---|---|
| Colour = whose | yours green, root's blue, a system user's (daemon, `nobody`) teal, another person's violet, unknown grey (remote backends) |
| Strength = what you may | read and write full, read-only half, nothing dim with an amber edge (also in the type colours) |
| **Amber** | set-user-id or set-group-id |
| **Pale amber** | anyone may change it (sticky folders like `/tmp` are not marked) |

- A far block takes the class covering most of it.
- The inspector shows owner, group, mode (`rwsr-xr-x`), "you can: read,
  run" and what stands out.

Search words (alone or with a name; the legend has the first three as buttons):

| Word | Finds |
|---|---|
| `is:unreadable` | what you cannot read (a folder: list and enter) |
| `is:world-writable` | what anyone may change |
| `is:setuid`, `is:setgid`, `is:setid` | what runs with its owner's or group's rights |
| `is:sticky` | shared folders where only owners remove theirs |
| `is:readonly`, `is:writable`, `is:exec`, `is:device` | read only, change, run; devices, pipes, sockets |
| `owner:me`, `owner:root`, `owner:system`, `owner:other`, `owner:unknown` | whose it is |

Coverage:

| Where | What is read |
|---|---|
| A read-only mount (ISO, snapshot, read-only export or bind mount) | read-only for everyone |
| Linux and macOS | the mode bits (ACLs not read) |
| Windows | the read-only attribute; an ACL-denied folder shows as unreadable; owners unknown |
| Remote backends | unknown |

## The system's own trees

`/dev`, `/proc` and `/sys`: islands of their own kind (indigo ground, beside
the machine), on by default (*Settings*: off from the next start).

| Tree | Shown | Never |
|---|---|---|
| **/dev** | devices four levels deep; block devices as large as the disk (`/sys/class/block`), character devices small; pipes and sockets; a beam from each disk to its entry | opened, not even for a preview (opening `/dev/watchdog` arms it) - only listed and `lstat`ed |
| **/proc** (by memory) | each process a building, `name (pid)`, sized by resident memory, owned by its user; `/proc`'s own files listed; read again every 10 s (not while something of it is chosen); preview: status and command line; a `/proc` file read at most 16 KB within 0.4 s | `self`, a process's `root`, `cwd`, `exe`, `fd/`, `task/` followed; `kmsg`, `kcore`, `mem`, `pagemap`, `environ` and the like read |
| **/sys** | three levels, links listed | links followed, files read (some act when read), previews |

- Open is refused for all three; nothing is ever written there (a hard guard).
- macOS shows `/dev` only; Windows none.
- Anonymous mode covers process names and turns their preview off.
