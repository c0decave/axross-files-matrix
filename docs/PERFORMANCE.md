# Performance

Back to the [README](../README.md).

What the city costs, how it is measured, and what a performance round
changed. Every number here was measured on one machine: no GPU (Mesa
llvmpipe, a software renderer), 8 cores shared with other work - so the
CPU-side numbers are the ones to compare; whole-frame times on a real GPU
are a matter for that GPU.

## How it is measured

- `axross-files-matrix --benchmark FILES [--path spiral|fly|orbit|teleport]
  [--all] [--size WxH] [--frames N] [--json]` - offscreen, no window, no
  vsync. It prints the city's making (the walk, the layout, the picking
  boxes and their hierarchy, the instances), the boxes a frame, the CPU
  side of a frame (median, p95, p99) and where it goes (choosing what is
  drawn - the level of detail -, handing the instances over, encoding the
  passes and uploading the instances), the whole frame waited for, and
  the process's peak memory. Run it on a real GPU to compare.
- `cargo test --release --test perf -- --nocapture` (and `AFM_BIG=1` for
  two million files): the window's own work a frame while it flies (its
  parts: picking under the pointer, the level of detail and the instances,
  the labels), allocations a frame, the time to the first city cold and
  from the walk cache, walks (entries a second, local and through the test
  MCP server), the walk cache written, read and its size. The frame's
  work, its level of detail, the first city and the walk cache are each
  held to twice their time on the reference machine (`REF_*` in
  `tests/perf.rs`), scaled to the machine the test runs on by a
  calibration - a fixed piece of work of a frame's kind, measured in the
  same run (as axross-amp's frame cost test): a doubling is noticed, a busy
  machine is not. A measure over its limit is measured once more, the
  machine calibrated again, before it fails.
- `--frame-stats` in the window: frame times once a second, and where a
  slow frame's time went.
- `tests/flash.rs`, `tests/menu_cost.rs`: the flash guard in ordinary use
  (no veiled frame), the Teleport menu's cost with 2000 systems and half a
  million hits.

## The performance round

Measured first (the benchmark at 20 000, 200 000 and 2 million files on
four camera paths, 640 x 360, release build; the window's parts in the
test profile), changed what the numbers showed, measured again - the two
binaries run alternately on the same machine.

| Measure (release, CPU side) | Before | After |
|---|---|---|
| 2M: the picking boxes' hierarchy built | 0.63 - 0.79 s | 0.32 - 0.34 s |
| 2M: the city made (walk, layout, boxes, instances) | 1.49 - 1.97 s | 1.19 - 1.23 s |
| 200k: the picking boxes' hierarchy built | 0.05 - 0.06 s | 0.02 s |
| 2M teleport path: level of detail a frame (median) | 1.14 ms | 0.96 ms |
| 2M fly path: level of detail a frame | 0.98 ms | 0.89 ms |
| 200k spiral: level of detail a frame | 0.45 ms | 0.41 ms |
| 200k teleport: CPU side a frame | 0.77 ms | 0.68 ms |
| 2M teleport: CPU side a frame | 1.53 ms | 1.42 ms |
| 200k, every building drawn (`--all`): CPU side | 1.60 ms | 1.48 ms |
| Boxes a frame, every path and size | unchanged | unchanged |

What changed:

- **The picking boxes' hierarchy** compared each box's middle by
  computing it again at every comparison of every split; now each middle is
  computed once. Half the time at 2 million files.
- **The level of detail** raised a district's culling box (a logarithm
  and a square root) for every district; now only for one the view's
  frustum misses as it is (most are in it). And below a district wholly
  inside the frustum no district is tested at all (a hierarchical bound).
  8 - 12 % of the level of detail.
- **Picking under the pointer** is not cast again while the pointer, the
  camera and the world are the same (a still view costs no ray).
- **Labels**: the ray that finds whether a label is behind a building is
  cast only for a candidate in the view (before: for every one).

The window's own work a frame while flying (test profile, medians; this
machine was busy and these vary by 20 % from run to run):

| Files | Work a frame | of it: picking | level of detail | labels | allocations |
|---|---|---|---|---|---|
| 20 000 | 0.43 ms | 0.04 ms | 0.10 ms | 0.12 - 0.15 ms | 780 - 800 |
| 200 000 | 0.92 ms | 0.22 ms | 0.24 - 0.27 ms | 0.26 - 0.29 ms | 1070 - 1100 |
| 2 000 000 | 1.8 - 2.7 ms | 0.31 ms | 0.30 - 0.35 ms | 0.8 - 1.2 ms | 1290 - 1370 |

Other measures (test profile):

| Measure | Value |
|---|---|
| Walk, local tree (20 000 files in 200 folders) | 0.2 - 0.6 million entries a second |
| Walk through the test MCP server (60 000 entries, pages of 6000, 80 ms a page) | 13 000 - 21 000 entries a second (the server's pause the most of it) |
| Walk cache of 200 000 files: written / read / size | 10 - 11 ms / 36 - 95 ms / 5.7 MiB |
| First city on the screen, 200 000 synthetic files: cold / from the cache | 0.85 - 0.95 s / 0.88 - 0.91 s |
| Peak memory (benchmark, release): 20k / 200k / 2M | 170 - 190 / 250 - 330 / 730 - 920 MiB |
| Idle (`idle_fps` 0, nothing moving) | no frames, 0 - 1 CPU ticks in 10 s |

## Tried, and not worth it (yet)

- The level of detail's "wholly inside" bound pays at 2 million files
  (about 9 %) and is within the noise at 200 000.
- Testing the label's occlusion last (only for labels that would be
  drawn) saved little time and tripled the allocations a frame (every
  candidate's text laid out): kept as it is now, a ray for a candidate in
  the view.
- The walk cache from the start does not show a synthetic city sooner
  (made in memory, it is as quick as its cache); it pays for real folders
  on real disks, which this machine cannot measure fairly.

## The designs

Datastream and Lightgrid against Matrix (`--benchmark 200000 --size
640x360 --frames 120`, release build, llvmpipe; the base binary is main
before the designs, the others this branch; three rounds, the variants
alternating). The machine was shared and busy (four CPUs for several
agents' work), so the wall clock swung by a factor of two between runs of
the same binary; what is compared is the CPU time each run took, all its
threads together - the software renderer's work, which a busy machine
moves little (the three rounds of a variant agree within 2 %):

| Variant | spiral: CPU s (median of 3) | vs main | fly: CPU s | vs main |
|---|---|---|---|---|
| main, Matrix | 65.2 | - | 58.8 | - |
| Matrix | 65.4 | +0.4 % | 58.9 | +0.1 % |
| Datastream | 70.7 | +8.6 % | 63.5 | +8.1 % |
| Lightgrid | 57.9 | -11 % | 52.0 | -12 % |

The CPU side of a frame (level of detail, instances, encoding) is the
same for all (0.89 - 0.99 ms median). Matrix is drawn as before - its
pictures in the screenshot tests that render the same twice on main
(the first view of 200 000 files, the street, the skyline, the matrix
view but for the frame counter) are the same pixel for pixel - and costs
as before: the scene's pipelines are made per design with pipeline-overridable
constants, so a design drawn alone runs its own code alone. (One shader
for the three with a uniform switch cost Matrix 25 % more a frame here -
a software renderer runs the branches it cannot rule out.) Lightgrid has
no rain and no windows to deal, Datastream deals lines of text on every
face. (The binaries measured predate the low detail's last change, which
touches the full detail only in the order two grids' light is summed.)

The low detail draws one sample a pixel, the lines' mean light, the coarse
grid alone and no streams or sheen. Measured the same way on one binary
(a debug build, spiral path, two rounds): Datastream 73.2 CPU s in full,
73.0 with only its detail lowered (a software renderer spends next to
nothing on the shading itself), 19.1 with the low detail as it is - one
sample a pixel; Lightgrid 60.0 and 19.1. On a GPU the four samples cost
less (0.7 ms of 8 on the Iris Xe below), the shading it skips a little
more.

## On a real GPU

The first numbers from real hardware, run by the user: an Intel Iris Xe
(RPL-P, integrated), Mesa, the OpenGL backend (no Vulkan driver was found
on that system - `--adapters` now says which APIs there are, and the help
window says when OpenGL is used though Vulkan would be there or could be
with its driver), 1920 x 1080, the default spiral path, release build of
the 0.0.9 preview:

| Run | Boxes a frame (median) | CPU side (median / p99) | Frame (median / p95 / p99) | Frames a second | Peak memory |
|---|---|---|---|---|---|
| 200 000 files, 4x MSAA | 35 277 (18 882 - 39 738) | 1.07 - 1.12 / 1.79 ms | 8.23 - 8.50 / 9.99 / 10.4 - 10.6 ms | 118 - 122 | 179 - 181 MiB |
| 200 000 files, `--no-msaa` | as above | 1.11 ms | 7.81 / 9.25 / 9.69 ms | 128 | - |
| 200 000 files, `--all` (every building) | 190 917 (up to 209 655) | 2.51 / 3.45 ms (level of detail 1.14, instances 0.35, encoding and upload 1.03) | 14.64 / 17.49 / 17.82 ms | 68 | - |
| 2 million files, 4x MSAA | 46 147 (24 085 - 70 658) | 1.45 / 2.11 ms (level of detail 0.85) | 8.72 / 11.65 / 12.50 ms | 115 | 647 MiB |

The 2 million city was built in 1.16 s (walk 0.53, layout 0.26, picking
boxes 0.35, instances 0.03); the 200 000 one in 0.18 s.

What it says:

- **Not held to the display.** 128 frames a second without MSAA is above
  a 120 Hz display's rate: the benchmark draws into a texture (no window,
  no swap, no vsync) and waits for each frame with a fence. Where the
  backend has timestamp queries, the GPU's own time is now printed apart.
- **4x MSAA costs about 0.7 ms** here: it stays on.
- **About 7 ms a frame are fixed** - nearly the same for 35 000 and
  190 000 boxes (some 0.04 ms a thousand boxes on top): the full-screen
  work at 1080p. This round cut what was plainly waste: the sky and its
  rain, the costliest shader, is drawn after the city and only where
  nothing stands (the depth test turns away every covered pixel before it
  is shaded); the picture shown is drawn straight into the window's frame
  (before: into a texture of its own, then copied - a full-screen write
  and read saved); the slow average (the veil's ground) is kept at half
  the size (a quarter of the pixels); the motion blur, a full-screen read
  more, is gone. On the software renderer here the whole frame is the
  boxes' rasterization (200 000 files at 960 x 540: 475 - 488 ms before
  and after, alternately) - the saving is the GPU's to show: the switches
  `--no-bloom`, `--no-guard`, `--no-sky` and `--no-post` (all three) say
  what each part costs on a given GPU, and the GPU's own time is printed
  where the backend has timestamp queries.

## What needs a real GPU to judge

- The whole frame: here llvmpipe draws a frame in 75 - 750 ms; on a GPU the
  CPU side (under 1.5 ms at 2 million files) is what is left, and the
  pixel shading (bloom, the far view's specks and fog, the flash guard's
  measure) decides the rest.
- Persistent instance buffers with partial updates, smaller instance
  records, fewer faces for far boxes, a quarter-size bloom: their worth is
  GPU time and bus bandwidth, not measurable on a software renderer.
- GPU-side culling (compute, indirect draws): the CPU's level of detail is
  under 1 ms at 2 million files; worth it only where that matters.
