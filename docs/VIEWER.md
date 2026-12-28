**English** · [Deutsch](VIEWER_de.md) · [Polski](VIEWER_pl.md) · [Español](VIEWER_es.md)

# The viewer

Back to the [full README](README-full.md#the-viewer).

**V** (or *View here* in the inspector) opens the chosen file in the city:
a panel beside its building, tied to it by a line, a lit screen over the
building.

- It reads the file where it lies - the disk, or any backend of axross's
  server (`read_file` in windows of at most 4 MB, off the window's thread,
  with progress and Cancel; a silent server is reported after 30 s).
- The type comes from the content (first bytes), not the name.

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

- Esc closes; arrows and Page Up/Down scroll; Left/Right turn PDF pages and
  tables.
- *Open in axross* uses axross's own viewers (image viewer, Markdown
  viewer, SQLite browser, media player).
- The panel is opaque and stands on the side with more room; the inspector
  then points to it.

## Hostile files

Every decoder takes the bytes as untrusted.

- **Budgets per reading**:
  - 8 s of work, 64 MB kept;
  - a compressed stream stopped at 16 MB (64 MB per file);
  - at most 500 PDF pages of 200 000 characters and 2 million in all,
    200 000 PDF objects, a recursion limit;
  - archive names cut at 240 characters (4 MB of names in all), database
    cells at 32 characters;
  - a PNG's colour profile and compressed text skipped, sizes checked
    before allocating;
  - loops check the budget and cancel per object/entry.
- **Linux**: readers run in a process of their own (`--viewer-child`)
  limited to 1.5 GB address space and 12 s CPU; a reader over it ends its
  own process and the window says so. macOS and Windows read in-process,
  with the same budgets.
- **No swapped-in pipes or devices**: a local file is taken by a handle
  that follows no link and opens nothing (`O_PATH | O_NOFOLLOW`), checked to
  be a regular file, then opened through it (Linux; non-blocking
  elsewhere). No disk access on the window's thread.
- **Remote reads** stop at a cancel between calls and give up on a server
  that repeatedly returns under a quarter of what was asked; an axross that
  ignores the offset (older than 0.15.177) is named.
- A panic in a reader is an error shown. Nothing is ever run or written.
  Lines are cut before layout; only what is in sight is laid out.
- **Tested**: a hostile corpus (2^64 size fields, endless PDF strings and
  objects, decompression bombs, million-entry archives, a PNG profile
  inflating to 400 MB) and a fuzzer hold every reader to these budgets on
  Linux, macOS and Windows; the window draws the hostile archives on a GPU
  in a test.

## Calm and private

- A file the access view says you may not read is not shown.
- A new file is shown at most twice a second and fades in; key scrolls and
  pages at most twice a second, cross-faded.
- The panel is part of the guarded picture (tests hold held keys on text,
  Markdown, hex, PDF and tables, and the wheel, to the flash meter).
- Anonymous mode turns the viewer off (and closes an open one); the demo's
  files show made-up content.

## Names in every script

- egui's fonts draw Latin, Greek and Cyrillic.
- For CJK, Arabic, Hebrew, Indic scripts, Thai and symbols the window
  searches the system's fonts (on its own thread, a few seconds at most) -
  on Linux e.g. `fonts-noto-cjk` and `fonts-noto-core`.
- `AFM_FONT_DIRS` adds folders to search.
- A character no font has is a box.
