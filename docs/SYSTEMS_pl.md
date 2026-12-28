[English](SYSTEMS.md) · [Deutsch](SYSTEMS_de.md) · **Polski** · [Español](SYSTEMS_es.md)

# Inne systemy i otwieranie plików

Z powrotem do [pełnego README](README-full_pl.md#inne-systemy-i-otwieranie).

## Menu teleportacji (T)

Wymienia każde połączenie zapisane w menedżerze połączeń axross z protokołem,
hostem i stanem (nie otwarto, łączenie…, przeglądanie, otwarte, niepowodzenie z
podaniem powodu); jego filtr przeszukuje systemy, wyspy, dzielnice, miejsca i trafienia
naraz.

- *idź* łączy przez serwer MCP axross (uruchomiony tylko do odczytu z jego
  grupą narzędzi `remote`; Źródła pokazują polecenie), od razu wznosi wyspę
  („łączenie…”) i leci tam.
- Połączenie ma limit czasu; *anuluj* lub Esc go porzuca; niepowodzenie zostaje
  na wyspie i w menu z *ponów*.
- Protokoły pochodzą z rejestru axross w czasie działania; każda rodzina (loginy powłoki,
  udziały, magazyny w chmurze, telefony, poczta, bazy danych, kontrola wersji)
  ma swój znak i kolor, inne ogólny wygląd.
- Backend bez rozmiarów dostaje równe powierzchnie podstawy i mówi o tym; magazyny poczty,
  bazy danych i wolne backendy są odczytywane folder po folderze, gdy się zbliżasz.
- Zapisane miejsce wewnątrz systemu otwiera go ponownie. *zamknij* kończy system;
  serwer axross trzyma otwartych najwyżej 8 (okno proponuje zamknięcie tego,
  który odwiedzono najdawniej).
- **Hasło nie jest ani wymagane, ani zapisywane.** System, który go potrzebuje, mówi „wymaga
  odblokowania w axross” i otwiera menedżer połączeń axross
  (`axross --connection-manager=NAME`).

## Otwieranie

| Działanie | Co robi |
|---|---|
| *Otwórz w axross* (O) | `axross -- PATH`, dla zdalnego backendu `axross --profile=NAME -- PATH`; pyta axross raz, czy przyjmuje ścieżkę - starszy axross jest zgłaszany jako zbyt stary, nic innego nie jest uruchamiane |
| *Pokaż w menedżerze plików* | otwiera folder pliku i niczego nie uruchamia |
| *Otwórz* (Shift+O) | przekazuje plik domyślnemu programowi systemu |

- Zwykłe pliki (tekst, kod, dokumenty, archiwa, obrazy, dźwięk, wideo,
  PDF-y) otwierają się od razu, gdy ich pierwsze bajty pasują do nazwy.
- **Pyta najpierw** (i proponuje menedżer plików) o:
  - programy, skrypty, wpisy pulpitu, skróty, pliki wykonywalne;
  - linki, potoki, urządzenia;
  - zawartość pod fałszywą nazwą (strona WWW nazwana `.png`);
  - wszystko na nośnikach wymiennych lub sieciowych;
  - nieznane typy (można powiedzieć, żeby nie pytało ponownie; *Ustawienia › Otwieranie*
    to cofa).

## Z axross

[axross](https://github.com/c0decave/axross) to menedżer plików, do którego to miasto
należy. Z **axross 0.15.186 lub nowszym**:

| Co | Jak | Potrzebuje |
|---|---|---|
| Inne systemy jako wyspy | serwer MCP axross wymienia jego backendy i zapisane połączenia; Teleportacja (T) je otwiera (tylko do odczytu, żaden sekret nie jest wymagany ani zapisywany) | serwera MCP |
| *Otwórz w axross* (O) | `axross -- PATH`; dla systemu `axross --profile=NAME -- PATH` | axross 0.15.186+ w PATH |
| Odblokowanie systemu | `axross --connection-manager=NAME` otwiera menedżer połączeń, w którym zapisane jest hasło | axross 0.15.186+ |

Serwer MCP jest znajdowany w tej kolejności (nigdy przez powłokę):

1. polecenie z *Ustawienia › Polecenie serwera*;
2. `axross-headless-mcp` w PATH (`pip install axross-headless-mcp`);
3. `axross --mcp-server` (sam axross);
4. `uvx --offline axross-headless-mcp` (pakiet, który uv już ma; ustawienia
   mogą pozwolić uv go pobrać).

- *Źródła* mówią, co znaleziono: program axross i czy otwiera
  ścieżki, nazwę, wersję, liczbę narzędzi i polecenie serwera - albo jak go
  zainstalować.
- Serwer, który się kończy, jest uruchamiany ponownie (po 2, 4, 8 ... s), a otwarte
  systemy otwierają się znowu na swoich wyspach.
- Taki, który kończy się wciąż w ciągu minuty od startu, jest porzucany po pięciu
  próbach (*spróbuj ponownie* w Źródłach).
