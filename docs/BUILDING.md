# Building

Back to the [full README](README-full.md#building).

```sh
cargo build --release
cargo build --release --features vr                 # with VR (Linux)
cargo test
cargo run --release -- --benchmark                  # frame times on this machine's GPU
cargo run --release -- --benchmark 200000 --flat    # one folder of 200 000 files
cargo run --release --example bench                 # also the walk, the layout and the memory
```

- Rust 1.95 or later (egui 0.37, wgpu 30).
- Linux needs only a C compiler (for `ring`).
- The tests render with any wgpu adapter (Mesa's lavapipe in CI).
- Releasing: [RELEASING.md](RELEASING.md).

## Speed with 200 000 files

| What | Time |
|---|---|
| Layout | about 30 ms, on its own thread |
| Level of detail | picks 25 000 - 60 000 boxes a frame in 0.1 - 2 ms (all buildings open: about 1 ms); every box is one instance of one draw call |
| Walking a real tree (warm, four readers) | about 0.35 s |
| The window's own work | near 1 ms a frame; the rest is the GPU (llvmpipe: 0.2 s for a 1080p frame) |

Details: [PERFORMANCE.md](PERFORMANCE.md).

## Screenshots

Made-up trees (`--synthetic`) on a made-up machine, rendered by the tests:

```sh
AFM_SHOTS=docs cargo test --test screenshots                           # most pictures
AFM_SHOTS=DIR cargo test --test viewer_window pictures_of_the_viewer   # docs/viewer.png
AFM_SHOTS=docs cargo test --test demo                                  # the demo's town (--demo)
```
