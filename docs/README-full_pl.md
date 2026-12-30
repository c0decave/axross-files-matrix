[English](README-full.md) · [Deutsch](README-full_de.md) · **Polski** · [Español](README-full_es.md)

# axross-files-matrix - pełny README

Dane na twoich punktach montowania jako miasto 3D, nad którym przelatujesz, z prawdziwym dostępem do plików.
Rust (wgpu i egui), towarzysz [axross](https://github.com/c0decave/axross). Krótki README
z szybkim startem: [README_pl](../README_pl.md). Ta strona to przegląd; pliki tematyczne
linkowanych sekcji (po angielsku) zawierają każdy szczegół.

> **Ostrzeżenie o światłoczułości.** Miasto się porusza: cyfrowy deszcz, loty, warp teleportacji.
> Obraz jest chroniony przed błyskami (WCAG 2.3.1 i 2.3.2: najwyżej trzy błyski na sekundę, brak
> błysków w nasyconej czerwieni), ale nie ma gwarancji, że jest bezpieczny dla każdego - a *Żywy ruch*
> (wyłączony, dopóki nie potwierdzisz jego ostrzeżenia) jest poza tą gwarancją. *Ustawienia › Mniej
> ruchu* zatrzymuje deszcz i warp. Jeśli ty lub ktoś, kto patrzy, ma epilepsję lub źle się czuje,
> przerwij. Szczegóły: [FLASH_SAFETY_pl.md](FLASH_SAFETY_pl.md).

## Język

- Językiem jest język systemu, jeśli to niemiecki, angielski, polski lub hiszpański, w przeciwnym razie **niemiecki**.
- Zmiana, w tej kolejności: `--lang de|en|pl|es`, zmienna środowiskowa `AXROSS_LANG` lub *Ustawienia › Język* (działa od razu).
- Przetłumaczone są okno, `--help` i komunikaty w wierszu poleceń; nazwy plików pozostają bez zmian. Pliki dziennika są po angielsku.

## W skrócie

- **Każdy punkt montowania to wyspa**: dyski lokalne, punkty montowania, `/dev`, `/proc`, `/sys` i zdalne systemy axross.
- **Budynki** kolorowane według typu, świecą, gdy niedawno zmienione; odległe dzielnice stają się blokami.
- **Trzy wyglądy** (Matrix, Datastream, Lightgrid), przełączane na żywo, każdy w granicach reguły błysków.
- **Tylko do odczytu**: niczego na dysku nie zmienia. Bez telemetrii.

## Instalacja

- Linux (AppImage, tar.gz, wersja z VR), macOS (uniwersalny dmg), Windows (zip) z
  [wydań](https://github.com/c0decave/axross-files-matrix/releases) lub `cargo install axross-files-matrix`.
- Każdy plik jest w podpisanym przez opiekuna `SHA256SUMS`.
- Potrzebny jest GPU dostępny przez Vulkan, Metal, DirectX 12 lub OpenGL.
- macOS nie jest notaryzowany: jednorazowo *Otwórz mimo to*.
- Jedno sprawdzenie aktualizacji dziennie w GitHubie, dopiero za twoją zgodą; *Ustawienia › Aktualizacje*: zawsze pytaj, zawsze pozwalaj albo nigdy.

Wszystkie pliki, kroki dla macOS i sprawdzanie aktualizacji: [INSTALL_pl.md](INSTALL_pl.md).

## Użycie

```sh
axross-files-matrix                      # każdy punkt montowania, backendy axross, komputer
axross-files-matrix ~/projects /srv      # tylko wyspy tych folderów
axross-files-matrix --demo               # wymyślone miasto
```

- `--help` wymienia każdą opcję; uruchomiony z terminala program przechodzi w tło (`-F` zostawia go w terminalu).
- **Źródła** (przycisk paska) wymieniają wyspy; dodawanie i usuwanie folderów, zatrzymanie lub powtórzenie przeglądania.
- Każda opcja, `--dump-city`, `--synthetic` i Źródła: [SETTINGS_pl.md](SETTINGS_pl.md).

### Sterowanie

- **Lot**: W A S D, Q / E obrót, Spacja / C w górę i w dół, Shift szybciej, przeciąganie prawym przyciskiem rozgląda się; F przełącza na orbitę i mapę.
- **Szukanie**: kliknięcie wybiera, / szuka (N następny wynik), T teleportuje, 1 - 9 zapisane miejsca, Home z powrotem.
- **Wygląd**: B wysokości, P kolory dostępu, L legenda, V pokazuje plik, F9 tryb anonimowy.
- **Otwieranie**: O w axross, Shift+O programem domyślnym.
- **Pomoc**: H lub F1; Ctrl+Q (⌘Q) kończy.

Każdy klawisz i zasady zamykania: [KEYS_pl.md](KEYS_pl.md).

## Co widzisz

- **Wyspy**: komputer pośrodku, lokalne punkty montowania wokół, zdalne backendy axross dalej; wiązki od każdego dysku do jego wysp.
- **Wysokości** (B): panorama, logarytmiczne lub rzeczywisty rozmiar (10 GB stoi 1000 razy wyżej niż 10 MB).
- **Kolory** (P): według typu lub dostępu - czyje, co możesz, set-id i zapisywalne przez wszystkich na bursztynowo; słowa wyszukiwania jak `is:setuid`, `owner:root`.
- **Własne drzewa systemu**: `/dev`, `/proc` (procesy według pamięci) i `/sys` - wylistowane, nigdy nie otwierane ani zapisywane.

Kolory, wyglądy, wysokości, dostęp i słowa wyszukiwania: [CITY_pl.md](CITY_pl.md).

## Inne systemy i otwieranie

- **Teleportacja (T)** wymienia każde połączenie zapisane w axross i łączy przez serwer MCP axross, tylko do odczytu.
- **Żadne hasło nie jest wymagane ani zapisywane**: zablokowany system otwiera menedżer połączeń axross.
- **Otwórz** (O w axross, Shift+O programem domyślnym) od razu otwiera zwykłe pliki i **najpierw pyta** o programy, dowiązania, urządzenia, fałszywe nazwy, nośniki wymienne lub sieciowe i nieznane typy.

Szczegóły: [SYSTEMS_pl.md](SYSTEMS_pl.md).

### Z axross

[axross](https://github.com/c0decave/axross) to menedżer plików, do którego należy to miasto. Z **axross 0.15.186 lub nowszym**:

- jego zdalne systemy są wyspami (przez jego serwer MCP);
- *Otwórz w axross* (O) otwiera w nim plik lub folder;
- system wymagający hasła odblokowuje się w jego menedżerze połączeń.

## Przeglądarka

- **V** otwiera wybrany plik w mieście: panel obok jego budynku.
- Obrazy, tekst i kod, tekst PDF, dane dźwięku i wideo, archiwa, tabele SQLite, zrzut szesnastkowy - według zawartości, nie nazwy.
- Czyta z dysku lub z dowolnego backendu axross; nic nie jest uruchamiane ani zapisywane.
- **Wrogie pliki** trzymane są w budżetach (czas, pamięć, rozmiary); w Linuksie w ograniczonym, własnym procesie.
- Wyłączona w trybie anonimowym; nieczytelne pliki (według widoku dostępu) nie są pokazywane.

## Demo

- `--demo` (lub *Uruchom demo* w Źródłach) przelatuje przez wymyślone miasto, komputer i systemy, z opisaną wycieczką.
- Nic nie jest czytane z dysków ani z komputera; serwer MCP się nie uruchamia; jego ustawienia zostają w pamięci.

### Tryb anonimowy

- `--anonymous` lub F9: każda nazwa zmyślona (*replace*) lub jedno słowo na element (*hide*), do zrzutów ekranu i nagrań.
- Wyszukiwanie, podgląd, przeglądarka i Otwórz są wyłączone, gdy tryb jest włączony.
- Sposób pokazywania, nie szyfrowanie: pamięć podręczna i ustawienia zachowują prawdziwe nazwy.

## Ustawienia

- Zapisane w `settings.json` (w Linuksie `~/.config/axross-files-matrix/`); pamięć podręczna przeglądania w `~/.cache/axross-files-matrix/`.
- Grupy: język, dostęp, wyspy, miasto, axross, pamięć podręczna, wygląd, lot, aktualizacje.
- **Żywy ruch** (domyślnie wyłączony) jest poza gwarancją błysków i najpierw pyta; *Mniej ruchu* ma pierwszeństwo.

Każde ustawienie: [SETTINGS_pl.md](SETTINGS_pl.md#ustawienia).

## VR

*Wersja podglądowa od 0.2.0, tylko Linux.* `axross-files-matrix --vr` (wersja z `vr`) pokazuje program w headsecie przez OpenXR.

- **Jeszcze nie uruchomiono na prawdziwym headsecie** - testowane bez okna i na symulowanym.
- **Zanim go założysz**: zdejmij, jeśli źle się poczujesz; zacznij na siedząco, z teleportem i obrotami skokowymi; oczyść obszar zabawy.
- Headset ma to, co okno, na panelu z kartami (lewy przycisk menu).
- Monado, WiVRn, SteamVR; kontrolery Index, Touch, Pico, WMR, Vive.
- Bez Żywego ruchu w VR; oba oczy mierzy strażnik błysków.

Polecenia, panel, kontrolery, komfort: [VR_pl.md](VR_pl.md); niemiecki przewodnik: [VR-LINUX.de.md](VR-LINUX.de.md).

### Prywatność w VR

- Domyślnie tylko lokalne foldery: bez serwera MCP, bez sprawdzania aktualizacji, bez gniazda.
- Zdalne systemy axross tylko na życzenie (`--vr --axross`).
- Środowisko uruchomieniowe dostaje obrazy oczu i nic więcej; bez crate'a telemetrii, bez SDK producenta.

## GPU

- Rysuje wgpu: Vulkan, Metal, DirectX 12 lub OpenGL; preferowany jest dedykowany GPU (*Ustawienia › GPU*).
- Laptopy z dwoma GPU: sam prosi o dedykowany GPU (PRIME, `DRI_PRIME`).
- `WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF` zmieniają wybór.
- `--adapters` mówi, co znajduje; `--benchmark` mierzy czasy klatek. Szczegóły: [GPU_pl.md](GPU_pl.md).

## Rozwiązywanie problemów

- **Brak okna lub wolne**: wklej `axross-files-matrix --adapters` do zgłoszenia błędu.
- **Miga**: uruchom z `--debug-lod` i wyślij 10 s jego wyjścia.
- **Obraz na chwilę ciemnieje**: strażnik błysków przyciemnił część, która miała zamigać.
- **Okno się zawiesza**: `kill -USR1 <pid>` zapisuje każdy wątek do `crash.log`; dołącz go.

## Dzienniki i raporty awarii

- **Dziennik**: `axross-files-matrix.log` w `~/.local/state/axross-files-matrix/logs/` (macOS `~/Library/Logs/axross-files-matrix/`, Windows `%LOCALAPPDATA%\axross-files-matrix\logs\`); `--debug` zapisuje więcej, także do terminala. Pliki dziennika są po angielsku.
- **crash.log** obok: każde uruchomienie, każda panika ze stosem.
- **Zawieszenie**: `kill -USR1 <pid>` zapisuje tam każdy wątek, a okno działa dalej; strażnik okna sam zapisuje zrzut po 5 s bez odpowiedzi.
- Prywatne (0600), bez zawartości plików i wpisanego tekstu. Szczegóły: [LOGS_pl.md](LOGS_pl.md).

## Budowanie

```sh
cargo build --release
cargo build --release --features vr                 # z VR (Linux)
cargo test
```

- Rust 1.95 lub nowszy; Linux potrzebuje tylko kompilatora C.
- Testy wydajności i zrzutów ekranu: [BUILDING.md](BUILDING.md); [PERFORMANCE.md](PERFORMANCE.md); wydania: [RELEASING.md](RELEASING.md).

## Zrzuty ekranu

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/city-200k.png" alt="A city of 200 000 files as the window first shows it"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/street.png" alt="Among the towers"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/city-small.png" alt="A small city beside the machine's island"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/hardware.png" alt="The machine's island: cores, memory, cards, disks"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/search.png" alt="Search hits as pillars of light"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/preview.png" alt="The inspect panel with a preview"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/teleport.png" alt="The teleport menu"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/teleport-systems.png" alt="The teleport menu with the systems of axross's connection manager"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream.png" alt="The Datastream design: towers of glowing text in deep blue space"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid.png" alt="The Lightgrid design: edge-lit blocks on a glossy neon grid"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-datastream-street.png" alt="Datastream among the towers: their lines of text near by"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/design-lightgrid-street.png" alt="Lightgrid among the blocks: their traced lines and roof rims"></td>
  </tr>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/viewer.png" alt="The viewer: a PDF's pages beside its building"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/demo.png" alt="The demo: a made-up home folder, NAS, cloud bucket and computer seen from above"></td>
  </tr>
</table>

<table>
  <tr>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/screenshots/main-pl.png" alt="Okno główne"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/screenshots/settings-pl.png" alt="Ustawienia"></td>
  </tr>
</table>


Wymyślone drzewa (`--synthetic`) na wymyślonym komputerze, wyrenderowane przez testy ([BUILDING.md](BUILDING.md#screenshots)). Okno główne i ustawienia w każdym języku są w `docs/screenshots/`.

## Licencja

Apache-2.0 ([LICENSE](../LICENSE)); z czego jest zbudowany: [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md).
