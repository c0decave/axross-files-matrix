**English** · [Deutsch](TROUBLESHOOTING_de.md) · [Polski](TROUBLESHOOTING_pl.md) · [Español](TROUBLESHOOTING_es.md)

# Troubleshooting

Back to the [full README](README-full.md#troubleshooting).

## The window hangs

`kill -USR1 <pid>` (Linux, macOS) writes every thread, the window's with its stack, to
`crash.log` and the window goes on; a window that stops answering for 5 s writes one by itself.
Attach `crash.log` to the bug report ([LOGS.md](LOGS.md)).

## No window, or a slow one

Run `axross-files-matrix --adapters` and paste it into the bug report
([GPU.md](GPU.md)).

## Things flicker

Far below when flying high, at a district's edge: start with `--debug-lod`
and send 10 s of its output.

- A box over the view (and a stderr line a second) shows: districts and
  tiles changing form a second, boxes drawn, eye height, near plane
  (reversed depth, no far plane), MSAA, whether the view counts as moving,
  the height mode, the adapter and API.
- Many changes a second while the view rests: the level of detail.
- None while it flickers: the depth, anti-aliasing or the driver - say which
  in the report.
- Changes are gradual by design: a district grows into its buildings or
  sinks into its block over a third of a second, and high up must be a
  quarter past its threshold before it changes.
- The known flicker high up was shimmer (fine detail streaming past a pixel
  or more a frame). The fix:
  - fades detail to its mean light by its speed on screen;
  - fades names as they stream past;
  - blends a fast view with its slow average;
  - so a dive high up shimmers about a thirtieth of what it did at 120 and
    240 fps (`tests/shimmer.rs`).

## The picture dims for a moment

The flash guard veiled a part about to flash
([FLASH_SAFETY.md](FLASH_SAFETY.md)).
