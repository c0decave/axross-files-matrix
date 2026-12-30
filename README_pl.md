[English](README.md) · [Deutsch](README_de.md) · **Polski** · [Español](README_es.md)

# axross-files-matrix

Twoje punkty montowania jako miasto 3D, nad którym przelatujesz, z prawdziwym dostępem do plików:
foldery to dzielnice, pliki to budynki, każdy punkt montowania (a z
[axross](https://github.com/c0decave/axross) także każdy system zdalny) to wyspa.
Trzy wyglądy - Matrix, Datastream w stylu *Hackers*, Lightgrid w stylu *Tron* -
na Linuksie, macOS i Windows; VR (OpenXR) jako wersja podglądowa.

![Flying over a city of 200 000 files under the digital rain](https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/matrix.png)

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream.png" alt="The Datastream design: towers of glowing text in deep blue space"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid.png" alt="The Lightgrid design: edge-lit blocks on a glossy neon grid"></td>
  </tr>
  <tr>
    <td align="center"><b>Datastream</b> - a <i>Hackers</i>-style 90s cyberspace</td>
    <td align="center"><b>Lightgrid</b> - a <i>Tron</i>-style neon grid world</td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/hardware.png" alt="The machine's island: cores, memory, cards, disks"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/viewer.png" alt="The viewer: a PDF's pages beside its building"></td>
  </tr>
</table>

<sub>Wymyślone drzewa (`--synthetic`, `--demo`), wyrenderowane przez testy. Więcej
obrazów: [pełny README](docs/README-full_pl.md#zrzuty-ekranu).</sub>

## Dlaczego axross-files-matrix

- **Zobacz, gdzie podziało się miejsce** - B przełącza na rzeczywisty rozmiar: plik 10 GB stoi 1000 razy wyżej niż plik 10 MB.
- **Każdy punkt montowania to wyspa** - dyski lokalne, punkty montowania, `/dev`, `/proc` i `/sys` oraz zdalne systemy axross.
- **Ogromne drzewa** - setki tysięcy plików; miasto rośnie w trakcie przeglądania i startuje od razu z pamięci podręcznej.
- **Trzy wyglądy** - deszcz Matrixa, Datastream w stylu *Hackers*, Lightgrid w stylu *Tron*, przełączane na żywo.
- **Bezpieczeństwo na pierwszy rzut oka** - P koloruje według dostępu; szukaj `is:setuid`, `is:world-writable`, `owner:root`.
- **Teleportacja do innych systemów** - SFTP, SMB, S3, WebDAV, telefony ... przez axross, tu nie zapisuje się żadnego hasła.
- **Oglądanie plików w mieście** - obrazy, tekst, PDF, SQLite, archiwa, dane dźwięku i wideo, zrzut szesnastkowy; wrogie pliki trzymane w budżetach.
- **Tylko do odczytu** - niczego na dysku nie zmienia.
- **Chroniony przed błyskami** - całe okno jest mierzone na GPU i podlega WCAG 2.3.1 i 2.3.2.
- **Prywatny z założenia** - bez telemetrii, tryb anonimowy do zrzutów ekranu, demo, które nie czyta niczego z twoich danych.

> **Ostrzeżenie o światłoczułości.** Miasto się porusza (cyfrowy deszcz, loty,
> warp teleportacji). Jest chronione przed błyskami, ale nie ma gwarancji, że jest bezpieczne
> dla każdego; *Żywy ruch* jest poza tą gwarancją, *Ustawienia › Mniej ruchu* zatrzymuje deszcz
> i warp. Jeśli ty lub ktoś, kto patrzy, ma epilepsję lub źle się czuje, przerwij.
> Szczegóły: [docs/FLASH_SAFETY_pl.md](docs/FLASH_SAFETY_pl.md).

## Szybki start

**Zainstaluj** z [najnowszego wydania](https://github.com/c0decave/axross-files-matrix/releases/latest)
(każdy plik jest w podpisanym przez opiekuna `SHA256SUMS`) lub przez cargo:

| System | Pobierz |
|---|---|
| Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage` / `...-linux-x86_64.tar.gz` |
| Linux x86_64 z VR (podgląd) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple silicon, Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` - bez notaryzacji: jednorazowo *Prywatność i ochrona › Otwórz mimo to* |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |
| Dowolny, ze źródeł | `cargo install axross-files-matrix` (VR: `--features vr`) |

Potrzebny jest GPU dostępny przez Vulkan, Metal, DirectX 12 lub OpenGL.

**Uruchom:**

```sh
axross-files-matrix            # każdy punkt montowania jako wyspa, komputer pośrodku
axross-files-matrix ~/src      # tylko te foldery
axross-files-matrix --demo     # wymyślone miasto z wycieczką: nic z twoich danych nie jest czytane
axross-files-matrix --adapters # jaki GPU i API znajduje (do zgłoszenia błędu)
axross-files-matrix --vr       # w headsecie VR przez OpenXR (Linux, wersja z VR)
```

**Lot:** W A S D, przeciąganie prawym przyciskiem do rozglądania się; kliknięcie wybiera, T teleportuje, / szuka
(N następny wynik), B wysokości, P kolory dostępu, V pokazuje plik, H lub F1 wszystkie
klawisze, Ctrl+Q kończy.

**Z axross** (0.15.186 lub nowszy) jego zdalne systemy też są wyspami, a
*Otwórz w axross* (O) działa - [szczegóły](docs/README-full_pl.md#z-axross).

**VR to wersja podglądowa**: nie uruchomiono jej jeszcze na prawdziwym headsecie. Zacznij na siedząco,
oczyść obszar zabawy, zdejmij headset, jeśli źle się poczujesz -
[VR](docs/README-full_pl.md#vr), niemiecki przewodnik [docs/VR-LINUX.de.md](docs/VR-LINUX.de.md).

**Sieć:** jedno sprawdzenie aktualizacji dziennie w GitHubie, dopiero za twoją zgodą (*Zawsze*, *Tak*, *Nie*; *Ustawienia › Aktualizacje*).

## Więcej

- [Pełny README](docs/README-full_pl.md) - każda funkcja, klawisz i ustawienie, prywatność, rozwiązywanie problemów, budowanie
- [Światłoczułość](docs/FLASH_SAFETY_pl.md) - [Wydajność](docs/PERFORMANCE.md) - [Wydania](docs/RELEASING.md) - [Zmiany](CHANGELOG.md)
- Błędy i pytania: [GitHub Issues](https://github.com/c0decave/axross-files-matrix/issues)
- Licencja: Apache-2.0 ([LICENSE](LICENSE)); komponenty zewnętrzne: [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)
