[English](SETTINGS.md) · [Deutsch](SETTINGS_de.md) · **Polski** · [Español](SETTINGS_es.md)

# Opcje i ustawienia

Z powrotem do [pełnego README](README-full_pl.md#ustawienia).

## Wiersz poleceń

```sh
axross-files-matrix                      # every mountpoint, axross's backends, the machine
axross-files-matrix ~/projects /srv      # islands of these folders only
axross-files-matrix -- -odd-name         # after `--` every argument is a folder
axross-files-matrix --demo               # a made-up town (see DEMO.md)
axross-files-matrix --synthetic 200000   # a made-up city, to look at or measure
axross-files-matrix --dump-city DIR --json   # the city as JSON, no window
axross-files-matrix --adapters           # every GPU adapter and the one used
axross-files-matrix --benchmark          # frame times on this machine (see GPU.md)
```

- `--help` wymienia każdą opcję.
- Uruchomiony z terminala przechodzi w tło (`--foreground` lub `-F`
  trzyma go na wierzchu, tak samo `--debug`, `--frame-stats` i `--debug-lod`, które tam piszą);
  to, co mówi w międzyczasie, trafia do `~/.cache/axross-files-matrix/detached.log` (macOS
  `~/Library/Caches/axross-files-matrix/detached.log`). Własny log programu:
  [LOGS_pl.md](LOGS_pl.md).
- Nieznana opcja to błąd, z podaną tą, o którą prawdopodobnie chodziło.

| Opcja | |
|---|---|
| `--synthetic N` | wymyślone miasto z N plików |
| `--demo`, `--demo-scale F` | miasto demo, F razy większe |
| `--anonymous[=hide\|replace]` | każda nazwa wymyślona (domyślnie) lub ukryta |
| `--no-mcp` | nie szukaj serwera MCP axross |
| `--no-hardware` | bez wyspy komputera |
| `--no-cache` | nie odczytuj ani nie zapisuj pamięci podręcznej przeglądania |
| `--frame-stats` | czasy klatek na stderr, najwyżej raz na sekundę |
| `--fixed-lod`, `--debug-lod` | bez adaptacyjnego poziomu szczegółowości; jego stan nad widokiem i na stderr |
| `--dump-city DIR [--json] [--depth N] [--anonymous]` | przejrzyj, ułóż, wypisz miasto (domyślnie głębokość 3); bez okna |
| `--benchmark ...` | zob. [GPU_pl.md](GPU_pl.md#benchmark) |
| `--self-test`, `--version`, `--adapters` | sprawdzenia i raporty |
| `--vr ...` | zob. [VR_pl.md](VR_pl.md) |

## Źródła

**Źródła** (przycisk paska) wymieniają wyspy i to, co znalazły ich przeglądania.

- Dodaj folder przez jego ścieżkę (`~` to katalog domowy): przeglądany od razu, wyspa przy każdym
  uruchomieniu, aż do *usuń*.
- Jedna wyspa na folder: ten sam folder ponownie (przez link lub `..`), folder
  wewnątrz wyspy lub taki, który zawiera wyspę, jest odrzucany z podaniem powodu.
- *stop* kończy przeglądanie (to, co znalazło, zostaje); *przejrzyj ponownie* odczytuje je jeszcze raz.

## Ustawienia

- Zapisywane w `settings.json` w folderze konfiguracji
  (`~/.config/axross-files-matrix/` w Linuksie).
- Plik, którego nie da się odczytać, jest odkładany na bok, bez przerywania pracy.
- Pamięć podręczna przeglądania jest w `~/.cache/axross-files-matrix/` (tylko ty możesz ją odczytać).

| Grupa | Ustawienia |
|---|---|
| Dostęp | tylko do odczytu (jedyny tryb w tym wydaniu), pytanie przed lotem |
| Wyspy | pseudosystemy plików, punkty bind, wyspa komputera, własne drzewa systemu, rozmiary według miejsca na dysku lub według długości |
| Miasto | wysokości (panorama, logarytmiczne, rzeczywisty rozmiar; jedna skala dla miasta), kolory (według typu, według dostępu) |
| axross | serwer MCP i jego polecenie |
| Pamięć podręczna przeglądania | rozmiar i wiek, czy nośniki wymienne oraz wyspy sieciowe i zdalne są zachowywane, *Wyczyść pamięć podręczną* |
| Wygląd | wygląd (Matrix, Datastream, Lightgrid), etykiety, niebo w ruchu, poświata, linie skanowania, gładkie krawędzie, niski poziom szczegółów, klatki na sekundę, gdy nic się nie rusza, mniej ruchu, żywy ruch |
| Inne | GPU, otwieranie, anonimowo od początku, mysz, aktualizacje |

## Żywy ruch

Domyślnie wyłączony.

- Zachowuje pełny blask w locie - oświetlone okna, świecące krawędzie, nazwy -
  bez mieszania ruchu, z szybszym obrotem (80°/s) i zoomem ząbkowanym.
- Może błyskać przy szybkim ruchu i wysokich częstotliwościach odświeżania, więc włącza się dopiero po
  potwierdzonym ostrzeżeniu o światłoczułości.
- Strażnik błysków pozostaje włączony, ale żywy ruch jest poza zmierzoną
  gwarancją ([FLASH_SAFETY_pl.md](FLASH_SAFETY_pl.md#żywy-ruch-poza-gwarancją)).
- Mniej ruchu ma pierwszeństwo; tryb anonimowy zostawia go, jak jest; demo
  ma go wyłączonego; plakietka *ŻYWY* na pasku wyłącza go kliknięciem.
