**English** · [Deutsch](INSTALL_de.md) · [Polski](INSTALL_pl.md) · [Español](INSTALL_es.md)

# Installing axross-files-matrix

Back to the [full README](README-full.md#install).

## Files

Each [release](https://github.com/c0decave/axross-files-matrix/releases)
has the files and their `SHA256SUMS` (signed by the maintainer):

| System | File |
|---|---|
| Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage`, or `...-linux-x86_64.tar.gz` |
| Linux x86_64 with VR (preview) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple silicon and Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |
| cargo | `cargo install axross-files-matrix` (with VR: `--features vr`) |

## Notes

- **GPU**: anything Vulkan, Metal, DirectX 12 or OpenGL can reach (a
  software renderer works, slowly) - see [GPU.md](GPU.md).
- **macOS**: not notarised. The first start is refused ("cannot be
  verified"):
  - *System Settings › Privacy & Security › Open Anyway* once (or
    Control-click in the Finder › *Open*);
  - check the download against the signed `SHA256SUMS` first.
- **Other systems** need axross ([SYSTEMS.md](SYSTEMS.md#with-axross)).
  Without it: local folders and mounts only - everything else works.

## Updates

- Before the automatic check (at the start, then once a day) it asks you:
  *Always*, *Yes* (this time) or *No*. Nothing is sent before the answer.
- The check asks GitHub's API (`api.github.com`) whether a newer release is
  out.
- One request naming only the program and its version (GitHub sees your
  address, as for any web request).
- *Settings › Updates*: ask me first (default), always allow or never; and
  only say it or fetch the new release. A check you start is not asked for.
- A fetched release: its signed `SHA256SUMS` checked against the key pinned
  in the program, then put in place for the next start.
