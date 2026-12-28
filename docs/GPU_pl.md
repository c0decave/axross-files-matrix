[English](GPU.md) · [Deutsch](GPU_de.md) · **Polski** · [Español](GPU_es.md)

# GPU

Z powrotem do [pełnego README](README-full_pl.md#gpu).

Rysowane przez [wgpu](https://wgpu.rs): Vulkan, Metal, DirectX 12 lub OpenGL,
cokolwiek ma system; żaden zestaw narzędzi producenta nie jest potrzebny.

## Które GPU rysuje

- Preferowane jest dedykowane GPU (*Ustawienia › GPU*: automatycznie, wysoka
  wydajność, niski pobór mocy - od następnego uruchomienia).
- Wiersz stanu mówi, co rysuje (`Vulkan · <adapter>`), i spokojnie, gdy jest
  to renderer programowy (llvmpipe, lavapipe, WARP: działa, kilka klatek na
  sekundę).
- **Laptopy z dwoma GPU** (Optimus, PRIME) pokazują programom OpenGL tylko
  zintegrowane GPU. Gdy preferowane jest dedykowane, program prosi
  o nie przed uruchomieniem grafiki, chyba że już ustawiono:
  - NVIDIA przez PRIME render offload (`__NV_PRIME_RENDER_OFFLOAD`, jego GLX,
    EGL i producent Vulkan);
  - Mesa przez `DRI_PRIME`;
  - jeśli okno się nie pojawi, uruchamia się ponownie bez nich.
- Pomoc (H) mówi, co znaleziono i użyto, oraz kiedy rysuje OpenGL, chociaż
  Vulkan jest lub mógłby być (Mesa: `mesa-vulkan-drivers`; loader:
  `libvulkan1`).

| Zmienna | Nadpisuje |
|---|---|
| `WGPU_BACKEND` | API: `vulkan`, `metal`, `dx12`, `gl` (puste jest traktowane jak nieustawione) |
| `WGPU_ADAPTER_NAME` | część nazwy adaptera, np. `nvidia`, `radeon`, `intel` |
| `WGPU_POWER_PREF` | `high` lub `low` (gdy ustawienie jest automatyczne) |

`axross-files-matrix --adapters` wymienia każdy adapter, API po API, i ten, którego
by użył - wklej to do zgłoszeń błędów.

## Benchmark

`axross-files-matrix --benchmark [N]` leci przez miasto z N plików (domyślnie
200 000) przez 600 klatek poza ekranem (do tekstury: bez okna, bez vsync, każda
klatka z fence). Raportuje:

- adapter, wariant, pudełka i wywołania rysowania na klatkę;
- czasy CPU i całej klatki (mediana, p95, p99);
- własny czas GPU, gdzie istnieją zapytania o znaczniki czasu;
- szczytową pamięć.

| Opcja | |
|---|---|
| `--json` | liczby jako JSON |
| `--frames N`, `--size WxH` | klatki (600), rozmiar (1920x1080; np. `3840x2160`) |
| `--all`, `--flat` | każdy budynek, bez poziomu szczegółowości; wszystkie pliki w jednym folderze |
| `--no-msaa`, `--no-bloom`, `--no-guard`, `--no-sky`, `--no-post` | ile kosztuje każda część (`--no-post`: bez poświaty, strażnika lub nieba) |
| `--path spiral\|fly\|orbit\|teleport` | droga kamery |
| `--design matrix\|datastream\|lightgrid`, `--low-detail` | wygląd i jego niski poziom szczegółów |

Więcej liczb: [PERFORMANCE.md](PERFORMANCE.md).
