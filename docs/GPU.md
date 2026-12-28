**English** · [Deutsch](GPU_de.md) · [Polski](GPU_pl.md) · [Español](GPU_es.md)

# GPU

Back to the [full README](README-full.md#gpu).

Drawn by [wgpu](https://wgpu.rs): Vulkan, Metal, DirectX 12 or OpenGL,
whichever the system has; no vendor toolkit needed.

## Which GPU draws

- The dedicated GPU is preferred (*Settings › GPU*: automatic, high
  performance, low power - from the next start).
- The status line says what draws (`Vulkan · <adapter>`), and calmly when it
  is a software renderer (llvmpipe, lavapipe, WARP: works, a few frames a
  second).
- **Two-GPU laptops** (Optimus, PRIME) show OpenGL programs only the
  integrated GPU. When the dedicated one is preferred, the program asks for
  it before graphics start, unless already set:
  - NVIDIA via PRIME render offload (`__NV_PRIME_RENDER_OFFLOAD`, its GLX,
    EGL and Vulkan vendor);
  - Mesa via `DRI_PRIME`;
  - if no window comes, it restarts without them.
- Help (H) says what was found and used, and when OpenGL draws although
  Vulkan is or could be there (Mesa: `mesa-vulkan-drivers`; loader:
  `libvulkan1`).

| Variable | Overrides |
|---|---|
| `WGPU_BACKEND` | the API: `vulkan`, `metal`, `dx12`, `gl` (empty is taken as unset) |
| `WGPU_ADAPTER_NAME` | part of the adapter's name, e.g. `nvidia`, `radeon`, `intel` |
| `WGPU_POWER_PREF` | `high` or `low` (when the setting is automatic) |

`axross-files-matrix --adapters` lists every adapter, API by API, and the one
it would use - paste it into bug reports.

## Benchmark

`axross-files-matrix --benchmark [N]` flies a city of N files (default
200 000) for 600 frames offscreen (into a texture: no window, no vsync, each
frame fenced). It reports:

- the adapter, the variant, boxes and draw calls per frame;
- CPU and whole-frame times (median, p95, p99);
- the GPU's own time where timestamp queries exist;
- peak memory.

| Option | |
|---|---|
| `--json` | the numbers as JSON |
| `--frames N`, `--size WxH` | frames (600), size (1920x1080; e.g. `3840x2160`) |
| `--all`, `--flat` | every building, no level of detail; all files in one folder |
| `--no-msaa`, `--no-bloom`, `--no-guard`, `--no-sky`, `--no-post` | what each part costs (`--no-post`: no bloom, guard or sky) |
| `--path spiral\|fly\|orbit\|teleport` | the camera's way |
| `--design matrix\|datastream\|lightgrid`, `--low-detail` | a design and its low detail |

More numbers: [PERFORMANCE.md](PERFORMANCE.md).
