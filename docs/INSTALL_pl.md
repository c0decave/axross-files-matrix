[English](INSTALL.md) · [Deutsch](INSTALL_de.md) · **Polski** · [Español](INSTALL_es.md)

# Instalacja axross-files-matrix

Z powrotem do [pełnego README](README-full_pl.md#instalacja).

## Pliki

Każde [wydanie](https://github.com/c0decave/axross-files-matrix/releases)
ma pliki i ich `SHA256SUMS` (podpisane przez opiekuna):

| System | Plik |
|---|---|
| Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage` lub `...-linux-x86_64.tar.gz` |
| Linux x86_64 z VR (podgląd) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple silicon i Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |
| cargo | `cargo install axross-files-matrix` (z VR: `--features vr`) |

## Uwagi

- **GPU**: wszystko, do czego dotrze Vulkan, Metal, DirectX 12 lub OpenGL (renderer programowy działa, wolno) - zobacz [GPU_pl.md](GPU_pl.md).
- **macOS**: bez notaryzacji. Pierwsze uruchomienie jest odrzucane („nie można zweryfikować”):
  - jednorazowo *Ustawienia systemowe › Prywatność i ochrona › Otwórz mimo to* (lub Control-kliknięcie w Finderze › *Otwórz*);
  - najpierw sprawdź pobrany plik z podpisanym `SHA256SUMS`.
- **Inne systemy** wymagają axross ([SYSTEMS_pl.md](SYSTEMS_pl.md#z-axross)). Bez niego: tylko lokalne foldery i punkty montowania - cała reszta działa.

## Aktualizacje

- Przed automatycznym sprawdzeniem (przy starcie, potem raz dziennie) program pyta cię: *Zawsze*, *Tak* (tym razem) albo *Nie*. Przed twoją odpowiedzią nic nie jest wysyłane.
- Sprawdzenie pyta API GitHuba (`api.github.com`), czy jest nowsze wydanie.
- Jedno zapytanie podające tylko program i jego wersję (GitHub widzi twój adres, jak przy każdym zapytaniu WWW).
- *Ustawienia › Aktualizacje*: zawsze pytaj (domyślnie), zawsze pozwalaj albo nigdy; oraz tylko powiadom lub pobierz nowe wydanie. O sprawdzenie, które sam uruchamiasz, program nie pyta.
- Pobrane wydanie: jego podpisany `SHA256SUMS` jest sprawdzany kluczem zapisanym w programie, a potem instalowany na następne uruchomienie.
