# axross-files-matrix

The data on your mountpoints as a 3D city you fly through - Matrix style,
or *Hackers* style (Datastream), or *Tron* style (Lightgrid) - with real file access: folders are districts, files are buildings, every
mount (and, with [axross](https://github.com/c0decave/axross), every remote
system) an island. Linux, macOS and Windows; VR (OpenXR) as a preview.

![Flying over a city of 200 000 files under the digital rain](https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/matrix.png)

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/street.png" alt="Among the towers"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/hardware.png" alt="The machine's island: cores, memory, cards, disks"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/search.png" alt="Search hits as pillars of light"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/viewer.png" alt="The viewer: a PDF's pages beside its building"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream.png" alt="The Datastream design: towers of glowing text in deep blue space"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid.png" alt="The Lightgrid design: edge-lit blocks on a glossy neon grid"></td>
  </tr>
  <tr>
    <td align="center"><b>Datastream</b> - a <i>Hackers</i>-style 90s cyberspace</td>
    <td align="center"><b>Lightgrid</b> - a <i>Tron</i>-style neon grid world</td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream-street.png" alt="Datastream among the towers: their lines of text near by"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid-street.png" alt="Lightgrid among the blocks: their traced lines and roof rims"></td>
  </tr>
</table>

<sub>Made-up trees (`--synthetic`, `--demo`), rendered by the tests. More
pictures, every feature, every setting: **[the full README](docs/README-full.md)**.</sub>

> **Photosensitivity warning.** The city moves: digital rain, flights, the
> teleport's warp. The picture is guarded against flashes (WCAG 2.3.1 and
> 2.3.2: at most three flashes a second, no saturated red flashes), but it
> is not guaranteed safe for everyone; *Vivid motion* (off unless you
> confirm its warning) is outside that guarantee. *Settings › Reduce
> motion* stops the rain and the warp. If you or anyone watching has
> epilepsy or feels unwell, stop. What is measured and what is not:
> [docs/FLASH_SAFETY.md](docs/FLASH_SAFETY.md).

## Quickstart

1. **Download** from the [latest release](https://github.com/c0decave/axross-files-matrix/releases/latest)
   (each with `SHA256SUMS`, signed by the maintainer):

   | System | File |
   |---|---|
   | Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage`, or `...-linux-x86_64.tar.gz` |
   | Linux x86_64 with VR (preview) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
   | macOS (Apple silicon and Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` (not notarised: *System Settings › Privacy & Security › Open Anyway* once) |
   | Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |

   Or with cargo: `cargo install axross-files-matrix` (with VR:
   `cargo install axross-files-matrix --features vr`). It needs a GPU that
   Vulkan, Metal, DirectX 12 or OpenGL can reach.

2. **Start it:**

   ```sh
   axross-files-matrix            # every mountpoint as an island
   axross-files-matrix ~/src      # these folders alone
   axross-files-matrix --demo     # a made-up town: nothing of this machine's read
   ```

3. **Fly:** W A S D, the mouse dragged with the right button to look; a
   click chooses (the inspector), T the Teleport menu, / search and N its
   next hit, B the heights (skyline, logarithmic, true size), P the colours
   by access, H or F1 every key, Ctrl+Q (or the bar's *Quit*) quits.

4. **With axross** installed (0.15.186 or newer), its remote systems are
   islands too, and *Open in axross* opens what you chose
   ([details](docs/README-full.md#with-axross)).

The program reads; it changes nothing on any disk. Updates: it asks
GitHub once a day whether a newer release is out (*Settings › Updates*
turns it off, or installs the signed release).

## VR - a preview

`axross-files-matrix --vr` shows the program in a headset through the
desktop's OpenXR runtime (Monado, WiVRn, SteamVR; Linux). **It has not yet
run on a real headset** - only headless and on Monado's simulated headset
in CI. Before you put it on: if you or anyone watching has epilepsy or
feels unwell, take the headset off; start seated, with teleports and snap
turns (the defaults); clear the play area. In VR it uses no network unless
you ask for axross's remote systems. Everything about it:
[the full README, "VR"](docs/README-full.md#vr); a short guide in
German: [docs/VR-LINUX.de.md](docs/VR-LINUX.de.md).

## More

- [The full README](docs/README-full.md): every feature and key, Settings,
  troubleshooting and the GPU, axross, VR and its privacy, building
- [Photosensitivity](docs/FLASH_SAFETY.md) - [Performance](docs/PERFORMANCE.md) -
  [Releasing](docs/RELEASING.md) - [Changes](CHANGELOG.md)
- Licence: Apache-2.0 ([LICENSE](LICENSE)); what it is built from:
  [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)
