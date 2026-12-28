**English** · [Deutsch](DEMO_de.md) · [Polski](DEMO_pl.md) · [Español](DEMO_es.md)

# The demo and anonymous mode

Back to the [full README](README-full.md#the-demo).

## The demo

`axross-files-matrix --demo` (or *Start the demo* in Sources, on the empty
screen, or offered once at the first start) flies through a made-up town and
computer. Nothing is read from the disks or the machine; no MCP server starts.

| Part | What it has |
|---|---|
| **The town** | a laptop home folder (photos by year and month, music by artist and album, projects with a `node_modules` of tens of thousands of tiny files, a folder sixty deep, a freshly changed glowing corner) and a NAS (films, series, backups with a one-terabyte file - the tallest tower) |
| **Systems** (Teleport menu) | a web server over SSH and a cloud bucket (open), a phone (slow to connect), a printer that needs unlocking, an old FTP server whose connect fails |
| **The computer** | sixteen busy cores, memory, disks beamed to home and NAS |
| **Tour** | captioned, runs until a key or click; *Tour* in Sources restarts it |

- Search, inspector, previews (made-up content) and Teleport work; Open says
  it is a demo file. A *DEMO* badge in the bar.
- `--demo-scale F`: F times as big; the same seed makes the same town.
- **Own settings, in memory only**:
  - your Sources folders, spots, server command and "don't ask" types are
    neither shown nor read;
  - this machine's axross is not run; the GPU model is not named; the
    settings file is left alone;
  - only Reduce motion carries over; Vivid motion is off
    (`tests/demo_private.rs`).

## Anonymous mode

For screenshots, recordings and demos: `--anonymous` (or F9, the bar's
*anonymous* badge, or *Settings › Anonymous from the start*).

| Way | Shows |
|---|---|
| **replace** (default) | a made-up name for every file and folder, stable while you fly, same kind (a `.heic` shows as `.jpg`) and about the same length; keyed by a random key each start (or kept: *the same made-up names at every start*) - not reversible |
| **hide** | a word per item ("folder", "image") |

- **Covers**:
  - building and district names, island titles (mountpoints, devices),
    tooltips;
  - the inspector (path, machine model and serials, host, GPU model; sizes
    and dates stay);
  - the Teleport menu (connections, hosts, users, spots), Sources (server
    command hidden), the status line;
  - messages (errors only as their kind: "the connection was refused");
  - `--dump-city --anonymous`.
- **Off while on**: search, preview, viewer, Open (they would reveal real names).
- It is a way of showing, not encryption: the walk cache and settings keep
  the real names; programs you start (axross, a file manager) show their own.
