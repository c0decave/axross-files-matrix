[English](GPU.md) · [Deutsch](GPU_de.md) · [Polski](GPU_pl.md) · **Español**

# GPU

Volver al [README completo](README-full_es.md#gpu).

Dibujado por [wgpu](https://wgpu.rs): Vulkan, Metal, DirectX 12 u OpenGL,
el que tenga el sistema; no hace falta ningún kit de herramientas de un fabricante.

## Qué GPU dibuja

- Se prefiere la GPU dedicada (*Ajustes › GPU*: automática, alto
  rendimiento, bajo consumo - desde el próximo inicio).
- La línea de estado dice qué dibuja (`Vulkan · <adapter>`), y con calma cuando es
  un renderizador por software (llvmpipe, lavapipe, WARP: funciona, unos pocos fotogramas por
  segundo).
- **Los portátiles con dos GPU** (Optimus, PRIME) muestran a los programas OpenGL solo
  la GPU integrada. Cuando se prefiere la dedicada, el programa la pide
  antes de que empiecen los gráficos, a menos que ya esté configurado:
  - NVIDIA mediante PRIME render offload (`__NV_PRIME_RENDER_OFFLOAD`, su proveedor GLX,
    EGL y Vulkan);
  - Mesa mediante `DRI_PRIME`;
  - si no aparece ninguna ventana, se reinicia sin ellos.
- La ayuda (H) dice qué se encontró y se usó, y cuándo dibuja OpenGL aunque
  Vulkan esté o pudiera estar (Mesa: `mesa-vulkan-drivers`; cargador:
  `libvulkan1`).

| Variable | Anula |
|---|---|
| `WGPU_BACKEND` | la API: `vulkan`, `metal`, `dx12`, `gl` (vacío se toma como no definido) |
| `WGPU_ADAPTER_NAME` | parte del nombre del adaptador, p. ej. `nvidia`, `radeon`, `intel` |
| `WGPU_POWER_PREF` | `high` o `low` (cuando el ajuste es automático) |

`axross-files-matrix --adapters` lista cada adaptador, API por API, y el que
usaría - pégalo en los informes de error.

## Benchmark

`axross-files-matrix --benchmark [N]` vuela por una ciudad de N archivos (por defecto
200 000) durante 600 fotogramas fuera de pantalla (en una textura: sin ventana, sin vsync, cada
fotograma con fence). Informa de:

- el adaptador, la variante, cajas y llamadas de dibujo por fotograma;
- tiempos de CPU y de fotograma completo (mediana, p95, p99);
- el tiempo propio de la GPU donde existen consultas de marcas de tiempo;
- el pico de memoria.

| Opción | |
|---|---|
| `--json` | las cifras como JSON |
| `--frames N`, `--size WxH` | fotogramas (600), tamaño (1920x1080; p. ej. `3840x2160`) |
| `--all`, `--flat` | cada edificio, sin nivel de detalle; todos los archivos en una carpeta |
| `--no-msaa`, `--no-bloom`, `--no-guard`, `--no-sky`, `--no-post` | lo que cuesta cada parte (`--no-post`: sin resplandor, guardián ni cielo) |
| `--path spiral\|fly\|orbit\|teleport` | el recorrido de la cámara |
| `--design matrix\|datastream\|lightgrid`, `--low-detail` | un diseño y su detalle bajo |

Más cifras: [PERFORMANCE.md](PERFORMANCE.md).
