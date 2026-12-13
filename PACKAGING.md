# Packaging axross-files-matrix

For distributions (Debian, Fedora, Arch, openSUSE, nixpkgs, ...). Our own
releases build the defaults; a distribution's build turns two of them off.

## Build

```sh
cargo build --release --locked --no-default-features --features system-certs
```

| Cargo feature | default | what it does | distribution build |
|---|---|---|---|
| `updater` | on | checks GitHub for new releases, signed self-update (`src/update.rs`) | **off**: the program never asks GitHub; the Updates window says the package manager updates it |
| `webpki-roots` | on | https (the update's only network use) trusts Mozilla's roots built in (crate `webpki-roots`) | **off**: the crate is not built |
| `system-certs` | off | https trusts the system's CA bundle: `SSL_CERT_FILE`, else the first of `/etc/ssl/certs/ca-certificates.crt`, `/etc/pki/ca-trust/extracted/pem/tls-ca-bundle.pem`, `/etc/pki/tls/certs/ca-bundle.crt`, `/etc/ssl/ca-bundle.pem`, ... (`src/tls.rs`); plus `SSL_CERT_DIR` | **on** |
| `vr` | off | VR through Khronos OpenXR (the loader `libopenxr_loader.so.1` found at run time) | optional |

- At least one of `webpki-roots` and `system-certs` is needed (the build
  stops otherwise).
- A package of a default build can still turn the update check off: install
  an empty `/etc/axross-files-matrix/no-update-check`. The variable
  `AXROSS_FILES_MATRIX_NO_UPDATE_CHECK=1` turns the background checks off at
  run time.
- Rust: `rust-version` in `Cargo.toml` (1.95); the CI builds with 1.100.0.
  `Cargo.lock` is what our releases are built and tested with; the minimum
  versions in `Cargo.toml` are what the code needs, so a distribution may
  build against its own crate versions.

No C library is linked beyond libc. Run-time libraries the window loads by
name: `libvulkan1` and a Vulkan driver (or OpenGL through EGL),
`libwayland-client0`, `libxkbcommon0`, and on X11 `libxkbcommon-x11-0`,
`libx11-6`, `libx11-xcb1`, `libxcursor1`, `libxi6`. Optional at run time:
`axross-headless-mcp` or `axross` (remote systems as islands), fonts with
CJK and symbols (`fonts-noto-cjk`, `fonts-noto-core`).

## Install

| file in the source tree | installed as |
|---|---|
| `target/release/axross-files-matrix` | `/usr/bin/axross-files-matrix` |
| `packaging/axross-files-matrix.desktop` | `/usr/share/applications/io.github.c0decave.axross-files-matrix.desktop` |
| `packaging/axross-files-matrix.svg` | `/usr/share/icons/hicolor/scalable/apps/axross-files-matrix.svg` |
| `packaging/linux/io.github.c0decave.axross-files-matrix.metainfo.xml` | `/usr/share/metainfo/io.github.c0decave.axross-files-matrix.metainfo.xml` |
| `packaging/linux/axross-files-matrix.1` | `/usr/share/man/man1/axross-files-matrix.1` |
| `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md` | `/usr/share/doc/axross-files-matrix/` (or the distribution's licence folder) |

```sh
install -Dm0755 target/release/axross-files-matrix "$DESTDIR/usr/bin/axross-files-matrix"
install -Dm0644 packaging/axross-files-matrix.desktop "$DESTDIR/usr/share/applications/io.github.c0decave.axross-files-matrix.desktop"
install -Dm0644 packaging/axross-files-matrix.svg "$DESTDIR/usr/share/icons/hicolor/scalable/apps/axross-files-matrix.svg"
install -Dm0644 packaging/linux/io.github.c0decave.axross-files-matrix.metainfo.xml "$DESTDIR/usr/share/metainfo/io.github.c0decave.axross-files-matrix.metainfo.xml"
install -Dm0644 packaging/linux/axross-files-matrix.1 "$DESTDIR/usr/share/man/man1/axross-files-matrix.1"
```

The window's Wayland app id and X11 class are `axross-files-matrix`, as
the desktop entry's `StartupWMClass`. Check the files with
`appstreamcli validate --pedantic` and `desktop-file-validate` (the CI does).

## Logs and crash reports

In the user's own folders; nothing system-wide (no `/var/log`, no daemon):

- the log `~/.local/state/axross-files-matrix/logs/axross-files-matrix.log` (`$XDG_STATE_HOME`
  when set; five files of 5 MB) and `crash.log` beside it (starts, panics, thread dumps), both
  mode 0600;
- `~/.cache/axross-files-matrix/detached.log`: what a start from a terminal said in the
  background.

`kill -USR1 <pid>` writes a thread dump into `crash.log` (the program goes on); a hung window
writes one by itself after 5 s (`AXROSS_DIAG_STALL_SECS`, `0` off). A package needs no
configuration for either: [Logs and crash reports](docs/LOGS.md).

## Tests

No test reaches the internet: the updater's tests use a fake GitHub, the
MCP tests a fake server (a real axross only when `AFM_AXROSS_MCP` names
one). They run offline, as in a Debian buildd or Fedora mock:

```sh
cargo test --locked --no-default-features --features system-certs
```

- **Without a GPU**, the rendering tests say `SKIPPED: no GPU adapter` and
  pass (`AFM_REQUIRE_GPU=1` makes that a failure). Mesa's software driver
  lavapipe (`mesa-vulkan-drivers`) is enough to run them. The tests that
  never need one:

  ```sh
  cargo test --locked --no-default-features --features system-certs --lib --bins \
      --test viewer --test viewer_hostile --test viewer_child --test cache --test packaging
  ```

- The flash-guard suites (`flash`, `flash_ui`, `flicker`, `shimmer`,
  `viewer_flash`) render many frames: minutes even on a GPU; the CI runs
  them as a job of their own.
- `THIRD_PARTY_LICENSES.md` describes the crates of `Cargo.lock`
  (`scripts/third_party_licenses.py --check`, run at our releases); a
  distribution that builds with its own crate versions ships its own list.
