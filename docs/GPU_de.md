[English](GPU.md) · **Deutsch** · [Polski](GPU_pl.md) · [Español](GPU_es.md)

# GPU

Zurück zum [ausführlichen README](README-full_de.md#gpu).

Gezeichnet von [wgpu](https://wgpu.rs): Vulkan, Metal, DirectX 12 oder OpenGL,
je nachdem, was das System hat; kein Toolkit eines Herstellers nötig.

## Welche GPU zeichnet

- Die dedizierte GPU wird bevorzugt (*Einstellungen › GPU*: automatisch, hohe
  Leistung, niedriger Verbrauch - ab dem nächsten Start).
- Die Statuszeile sagt, was zeichnet (`Vulkan · <adapter>`), und ruhig, wenn es
  ein Software-Renderer ist (llvmpipe, lavapipe, WARP: es funktioniert, einige Bilder pro
  Sekunde).
- **Laptops mit zwei GPUs** (Optimus, PRIME) zeigen OpenGL-Programmen nur die
  integrierte GPU. Wenn die dedizierte bevorzugt wird, verlangt das Programm sie
  vor dem Start der Grafik, sofern nicht schon gesetzt:
  - NVIDIA über PRIME Render Offload (`__NV_PRIME_RENDER_OFFLOAD`, sein GLX-,
    EGL- und Vulkan-Hersteller);
  - Mesa über `DRI_PRIME`;
  - kommt kein Fenster, startet es ohne sie neu.
- Die Hilfe (H) sagt, was gefunden und benutzt wurde, und wann OpenGL zeichnet, obwohl
  Vulkan da ist oder sein könnte (Mesa: `mesa-vulkan-drivers`; Loader:
  `libvulkan1`).

| Variable | Überschreibt |
|---|---|
| `WGPU_BACKEND` | die API: `vulkan`, `metal`, `dx12`, `gl` (leer gilt als nicht gesetzt) |
| `WGPU_ADAPTER_NAME` | einen Teil des Adapternamens, z. B. `nvidia`, `radeon`, `intel` |
| `WGPU_POWER_PREF` | `high` oder `low` (wenn die Einstellung automatisch ist) |

`axross-files-matrix --adapters` listet jeden Adapter auf, API für API, und den, den es
benutzen würde - füge es in Fehlerberichte ein.

## Benchmark

`axross-files-matrix --benchmark [N]` fliegt durch eine Stadt aus N Dateien (Standard
200 000) über 600 Bilder offscreen (in eine Textur: kein Fenster, kein Vsync, jedes
Bild mit Fence). Es meldet:

- den Adapter, die Variante, Boxen und Draw-Calls pro Bild;
- CPU- und Gesamtbildzeiten (Median, p95, p99);
- die eigene Zeit der GPU, wo Timestamp-Abfragen existieren;
- den Spitzenspeicher.

| Option | |
|---|---|
| `--json` | die Zahlen als JSON |
| `--frames N`, `--size WxH` | Bilder (600), Größe (1920x1080; z. B. `3840x2160`) |
| `--all`, `--flat` | jedes Gebäude, kein Detailgrad; alle Dateien in einem Ordner |
| `--no-msaa`, `--no-bloom`, `--no-guard`, `--no-sky`, `--no-post` | was jeder Teil kostet (`--no-post`: kein Bloom, Blitzschutz oder Himmel) |
| `--path spiral\|fly\|orbit\|teleport` | der Weg der Kamera |
| `--design matrix\|datastream\|lightgrid`, `--low-detail` | ein Design und sein niedriges Detail |

Mehr Zahlen: [PERFORMANCE.md](PERFORMANCE.md).
