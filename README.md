**English** · [Deutsch](README_de.md) · [Polski](README_pl.md) · [Español](README_es.md)

# axross-files-matrix

Your mountpoints as a 3D city you fly through, with real file access:
folders are districts, files are buildings, every mount (and, with
[axross](https://github.com/c0decave/axross), every remote system) an island.
Three designs - Matrix, *Hackers*-style Datastream, *Tron*-style Lightgrid -
on Linux, macOS and Windows; VR (OpenXR) as a preview.

![Flying over a city of 200 000 files under the digital rain](https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/matrix.png)

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream.png" alt="The Datastream design: towers of glowing text in deep blue space"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid.png" alt="The Lightgrid design: edge-lit blocks on a glossy neon grid"></td>
  </tr>
  <tr>
    <td align="center"><b>Datastream</b> - a <i>Hackers</i>-style 90s cyberspace</td>
    <td align="center"><b>Lightgrid</b> - a <i>Tron</i>-style neon grid world</td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/hardware.png" alt="The machine's island: cores, memory, cards, disks"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/viewer.png" alt="The viewer: a PDF's pages beside its building"></td>
  </tr>
</table>

<sub>Made-up trees (`--synthetic`, `--demo`), rendered by the tests. More
pictures: [the full README](docs/README-full.md#screenshots).</sub>

## Why axross-files-matrix

- **See where the space went** - B switches to true size: a 10 GB file stands 1000x as high as a 10 MB one.
- **Every mount an island** - local disks, mounts, `/dev`, `/proc` and `/sys`, and axross's remote systems.
- **Huge trees** - hundreds of thousands of files; the city grows while it walks, starts at once from its cache.
- **Three designs** - Matrix rain, *Hackers*-style Datastream, *Tron*-style Lightgrid, switched live.
- **Security at a glance** - P colours by access; search `is:setuid`, `is:world-writable`, `owner:root`.
- **Teleport to other systems** - SFTP, SMB, S3, WebDAV, phones ... through axross, no password kept here.
- **View files in the city** - pictures, text, PDF, SQLite, archives, sound and video facts, hex; hostile files held to budgets.
- **Read-only** - it changes nothing on any disk.
- **Guarded against flashes** - the whole window measured on the GPU, held to WCAG 2.3.1 and 2.3.2.
- **Private by design** - no telemetry, an anonymous mode for screenshots, a demo that reads nothing of yours.

> **Photosensitivity warning.** The city moves (digital rain, flights, the
> teleport's warp). It is guarded against flashes, but not guaranteed safe
> for everyone; *Vivid motion* is outside that guarantee, *Settings › Reduce
> motion* stops the rain and the warp. If you or anyone watching has
> epilepsy or feels unwell, stop. Details: [docs/FLASH_SAFETY.md](docs/FLASH_SAFETY.md).

## Quickstart

**Install** from the [latest release](https://github.com/c0decave/axross-files-matrix/releases/latest)
(every file in the maintainer-signed `SHA256SUMS`), or with cargo:

| System | Get |
|---|---|
| Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage` or `...-linux-x86_64.tar.gz` |
| Linux x86_64 with VR (preview) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple silicon, Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` - not notarised: *Privacy & Security › Open Anyway* once |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |
| Any, from source | `cargo install axross-files-matrix` (VR: `--features vr`) |

It needs a GPU reachable by Vulkan, Metal, DirectX 12 or OpenGL.

**Run:**

```sh
axross-files-matrix            # every mountpoint as an island, the machine in the middle
axross-files-matrix ~/src      # these folders alone
axross-files-matrix --demo     # a made-up town with a guided tour: nothing of yours is read
axross-files-matrix --adapters # which GPU and API it finds (for a bug report)
axross-files-matrix --vr       # in a VR headset through OpenXR (Linux, vr build)
```

**Fly:** W A S D, right-drag to look; click chooses, T teleports, / searches
(N next hit), B heights, P access colours, V views a file, H or F1 every
key, Ctrl+Q quits.

**With axross** (0.15.186 or newer) its remote systems are islands too and
*Open in axross* (O) works - [details](docs/README-full.md#with-axross).

**VR is a preview**: it has not yet run on a real headset. Start seated,
clear the play area, take the headset off if you feel unwell -
[VR](docs/README-full.md#vr), German guide [docs/VR-LINUX.de.md](docs/VR-LINUX.de.md).

**Network:** one update check a day to GitHub, only after you say so (*Always*, *Yes*, *No*; *Settings › Updates*).

## More

- [The full README](docs/README-full.md) - every feature, key and setting, privacy, troubleshooting, building
- [Photosensitivity](docs/FLASH_SAFETY.md) - [Performance](docs/PERFORMANCE.md) - [Releasing](docs/RELEASING.md) - [Changes](CHANGELOG.md)
- Bugs and questions: [GitHub issues](https://github.com/c0decave/axross-files-matrix/issues)
- Licence: Apache-2.0 ([LICENSE](LICENSE)); third-party: [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)
