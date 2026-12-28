[English](VR.md) · [Deutsch](VR_de.md) · **Polski** · [Español](VR_es.md)

# VR

Z powrotem do [pełnego README](README-full_pl.md#vr). Przewodnik po niemiecku:
[VR-LINUX.de.md](VR-LINUX.de.md).

*Wersja zapoznawcza od 0.2.0, tylko Linux.* `axross-files-matrix --vr` pokazuje
program w goglach przez środowisko OpenXR pulpitu - czysty Khronos
OpenXR, bez SDK producenta, bez silnika.

- **Jak je zdobyć**: plik `...-linux-x86_64-vr.tar.gz` z wydania (pozostałe pliki
  nie mają VR; aktualizator pobiera build okna), lub zbuduj z funkcją
  `vr` (domyślnie wyłączona).
- **Stan: jeszcze nie działało na prawdziwych goglach.** Testowane bezgłowo i na symulowanych
  goglach Monado w CI, na renderze programowym (lavapipe). Gogle,
  środowiska i kontrolery poniżej to to, do czego je napisano, nie wypróbowane.
  Windows nietestowany; macOS nie ma środowiska.
- **Zanim je założysz**:
  - padaczka lub złe samopoczucie - zdejmij je (strażnik błysków nie jest obietnicą dla
    każdego oka i każdych gogli);
  - choroba lokomocyjna: zacznij na siedząco, z teleportami i obrotami skokowymi (domyślne),
    przerwij przy pierwszym dyskomforcie;
  - oczyść obszar zabawy i ustaw granicę środowiska.

```sh
cargo build --release --features vr
axross-files-matrix --vr                # what the window shows
axross-files-matrix --vr ~/src          # these folders alone
axross-files-matrix --vr --demo         # a made-up city: nothing of this machine's read
axross-files-matrix --vr --seated       # a standing player's height, seated
axross-files-matrix --vr --axross       # axross's remote systems too (kept once asked)
axross-files-matrix --vr --full-detail  # the runtime's full picture size, 4 samples a pixel
```

## Panel

Gogle napędzają rdzeń okna i mają to, co ma okno: każda
wyspa, pamięć podręczna przeglądania, wyszukiwanie, inspektor, przeglądarka, Teleportacja, Źródła,
Ustawienia, legenda, zapisane miejsca. Panel (lewy przycisk menu) ma te karty,
obsługiwane spustem:

| Karta | Co robi (klawisz okna) |
|---|---|
| Wyspy | każda wyspa: Idź (widziana w całości), Obejmij (Z); Home; świat z góry |
| Teleportacja | menu teleportacji (T), filtr wpisywany na klawiaturze panelu; miejsca (1..9, Ctrl+1..9) wspólne z oknem - miejsce wewnątrz zdalnego systemu go otwiera |
| Źródła | lista, dodaj folder (wpisywany na klawiaturze panelu), usuń, stop, przejrzyj ponownie |
| Inspektor | Teleportuj tutaj, Zobacz wyspę, Pokaż tutaj; Otwórz, Pokaż w menedżerze plików, Otwórz w axross - **na pulpicie komputera**, z pytaniami okna najpierw |
| Szukaj | nazwy i terminy dostępu (`is:setuid`, `is:world-writable`, `owner:root`, ...); następne i poprzednie trafienie (N) |
| Przeglądarka | przeglądarka okna |
| Mapa | świat z góry; spust na niej teleportuje tam |
| Legenda | legenda kolorów (L); jej wiersze przełączają wysokości (B) i kolory (P) oraz wyszukują terminy dostępu |
| Ustawienia | ustawienia okna, wspólne (wysokości, kolory, deszcz, poświata, rozmiary, pseudosystemy plików, mniej ruchu, ...) |
| Komfort | płynny ruch, winieta, mrugnięcie, siedzenie lub stanie, podążanie panelu, wygląd, niski poziom szczegółów, anonimowe nazwy, zdalne systemy axross, Opuść VR (pytane jeszcze raz; kończy program) |

**W VR**: to, na czym jest wskaźnik, jest podawane u dołu panelu (żadnych etykiet
nad miastem); żadnych linii skanowania; gogle ustalają liczbę klatek; Mniej
ruchu wyłącza płynny ruch; sprawdzanie aktualizacji zostaje oknu.

## Środowiska i kontrolery

- **Środowiska w Linuksie**: Monado (Index, Vive, WMR i inne), WiVRn (Quest,
  Pico, strumieniowane), SteamVR; Quest także przez Steam Link lub ALVR.
- **Windows** (SteamVR, Virtual Desktop, Horizon Link) nietestowany - funkcja
  `vr` jest budowana tylko dla Linuksa.
- Wymaga Vulkana (`XR_KHR_vulkan_enable2`); prosi o OpenXR 1.1, przyjmuje 1.0.
- **Kontrolery**: prosty kontroler Khronos wszędzie; własne mapowania dla
  Index, Touch (Quest 2/3/3S/Pro), Pico 4 / Neo 3, WMR / HP Reverb G2, Vive
  wand (profile producentów tylko tam, gdzie środowisko ma rozszerzenie).

| Działanie | Sterowanie |
|---|---|
| Wskaż i wybierz | spust |
| Wycelować teleport | prawy drążek do przodu (puść: tam) |
| Obrót skokowy 45° | w lewo/w prawo na drążku |
| Panel | lewy przycisk menu (Index: lewy B) |
| Teleport tam, gdzie wskazuje prawa ręka | A po prawej (Index, Touch, Pico, HP), kliknięcie prawego trackpada (WMR), prawy przycisk menu (Vive wand, prosty kontroler - który nie ma drążka: obroty skokowe z panelu) |

## Komfort i szczegóły

- Teleport i obroty skokowe domyślnie; płynny lot i obroty w panelu,
  z winietą.
- Siedzenie podnosi głowę o 0,45 m (zachowane przez teleporty; środowisko bez
  podłogi ustawia głowę na 1,6 m, a siedzenie niczego nie podnosi).
- Panel zostaje na miejscu; „Panel podąża za mną” sprowadza go z powrotem płynnie, „Przynieś panel
  tutaj” jednorazowo.
- Najwyżej dwa cięcia na sekundę dla teleportów, obrotów skokowych i Idź; najwyżej dwa na
  sekundę dla zmian wysokości, kolorów lub wyglądu (cztery razem, zmierzone
  w granicach reguły). Słupy wyszukiwania zmieniają się najwyżej dwa razy na sekundę. Żadnego warpu
  w VR.
- **Szczegóły**: domyślnie niski poziom szczegółów (jedna próbka na piksel, tańsze cieniowanie,
  obrazy oczu o jedną piątą mniejsze w każdą stronę niż zalecane); `--full-detail`
  lub karta Komfort dla pełnego.

## Bezpieczeństwo błysków w VR

- **Wyglądy**: Matrix, Datastream, Lightgrid (karta Komfort, wspólne), każdy
  zmierzony przy 72, 90 i 120 Hz, strażnik wyłączony i włączony, pełny i niski poziom szczegółów; sam
  strażnik trzymany przy 72, 80, 90, 120, 144 Hz; wyglądy niemierzone przy 80
  lub 144 Hz ([FLASH_SAFETY_pl.md](FLASH_SAFETY_pl.md#w-vr), „Nie deklarowane w VR”).
- **Przyspieszenie płynnego lotu wymaga winiety**: bez niej lot zostaje przy
  12 m/s; przyspieszony (48 m/s) brzegi widoku przechodzą regułę błysków tylko
  z winietą.
- **Żadnego Żywego ruchu w VR**: w widoku gogli miga ponad regułę.
- **Strażnik** mierzy oba oczy na polach 10 stopni kątów głowy,
  kładzie tę samą zasłonę na oba, odróżnia obrót głowy po jej pozie; wszystko
  pokazane, także panele, jest mierzone ([FLASH_SAFETY_pl.md](FLASH_SAFETY_pl.md#w-vr)).

## Prywatność w VR

Co ten program gwarantuje, w VR tak samo jak w oknie:

- **Pliki zostają na tym komputerze - chyba że poprosisz o axross.**
  - Domyślnie `--vr` czyta tylko lokalne foldery i punkty montowania: żadnego serwera MCP
    (demo nigdy), żadnego sprawdzania aktualizacji, żadnego własnego gniazda (testy czytają
    źródła VR i uruchamiają rdzeń tak jak gogle, by to potwierdzić).
  - Punkt montowania, który sam jest w sieci (NFS, SMB, sshfs), to wyspa jak
    każda inna - jego ruch to ruch tego systemu plików; Źródła go usuwają.
- **Zdalne systemy axross, na żądanie**: „Zdalne systemy axross” na karcie Komfort
  (lub `--vr --axross`) pozwala VR używać lokalnego serwera MCP axross;
  zachowane po poproszeniu, wyłączane w tym samym miejscu. Sprawdzanie aktualizacji zostaje
  poza VR w obu przypadkach.
- **Środowisko dostaje obrazy oczu i nic więcej**; klawiatura panelu
  jest własna programu (nic wpisanego nie trafia do oprogramowania gogli).
- **Otwieranie na komputerze**: Otwórz, Pokaż w menedżerze plików i Otwórz w axross uruchamiają
  program na pulpicie komputera, nigdy w goglach, z pytaniami okna najpierw.
- **Żadnego crate'a telemetrii**, przy żadnej funkcji ani platformie: `Cargo.lock` jest trzymany w CI przy
  czarnej liście (`security/telemetry-denylist.txt`,
  `scripts/no_telemetry.py`), oprócz przeglądu łańcucha dostaw każdego
  crate'a.
- **Żadnego SDK producenta**: tylko loader Khronos OpenXR (znajdowany w czasie działania) i
  powiązania `openxr`; rozszerzenia producentów tylko tam, gdzie są oferowane, tylko dla
  kontrolerów.
- **Anonimowe nazwy** (karta Komfort) do transmisji i nagrywania; przeglądarka
  nie pokazuje wtedy zawartości.

Czego nie może zmienić - gogle i środowisko widzą to, co pokazują:

| Gogle / środowisko | Co widzi lub wysyła |
|---|---|
| **Meta Quest** | Horizon OS wymaga konta Meta i zawsze wysyła dane „niezbędne” (stan urządzenia i aplikacji, wydajność - w tym nazwę działającej aplikacji lub klienta strumieniowania w WiVRn albo Steam Link); logi awarii mogą zawierać pozy rąk i ciała; przechwytywanie, rzutowanie i Meta AI widzą wyświetlacz |
| **Horizon Link** na komputerze | tam konto Meta; zamknięte środowisko Meta dostaje obrazy |
| **Pico** | wymaga konta ByteDance |
| **SteamVR** | przychodzi ze zbieraniem danych Steam |
| **Monado** z gogli przewodowych | nic nie wysyła |

- Najbardziej prywatne: WiVRn z Linuksa, potem Steam Link lub ALVR (konto Valve
  i polityka danych SteamVR).
- Klient strumieniowania lub gogle decydują, co dzieje się z otrzymanym wideo -
  a obrazy pokazują nazwy twoich plików.
