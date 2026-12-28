[English](LOGS.md) · [Deutsch](LOGS_de.md) · **Polski** · [Español](LOGS_es.md)

# Dzienniki i raporty awarii

Z powrotem do [pełnego README](README-full_pl.md#dzienniki-i-raporty-awarii).

## Gdzie

| | |
|---|---|
| Linux | `~/.local/state/axross-files-matrix/logs/` (`$XDG_STATE_HOME/axross-files-matrix/logs/`, gdy jest ustawione) |
| macOS | `~/Library/Logs/axross-files-matrix/` |
| Windows | `%LOCALAPPDATA%\axross-files-matrix\logs\` |

- `axross-files-matrix.log` - co robi program; `--debug` pisze więcej, także do terminala (i
  trzyma start tam, tak jak robi to `--foreground`; tak samo `--frame-stats` i `--debug-lod`).
  Pięć plików po najwyżej 5 MB (`axross-files-matrix.log.1` … `.4`). `--vr` też go pisze.
- `crash.log` - wiersz dla każdego uruchomienia (wersja, id procesu, czas, platforma), każda panika z
  jej miejscem i stosem oraz zrzuty wątków poniżej. Przy 1 MB przechodzi do `crash.log.1`.
- Odczytywalne tylko przez ciebie (0600). Żadnej zawartości plików, wpisanego tekstu, wiadomości ani haseł: nazwy
  wątków, własne nazwy kroków programu i adresy kodu; katalog domowy jest zapisywany jako `~`.
- `~/.cache/axross-files-matrix/detached.log` (macOS `~/Library/Caches/axross-files-matrix/detached.log`) to inny
  plik: to, co powiedział start z terminala, gdy przechodził w tło.

## Okno się zawiesza?

Zapisz każdy wątek do `crash.log`; program działa dalej:

```sh
kill -USR1 <pid>        # Linux, macOS; pgrep -f axross-files-matrix lists the pids
```

- Wątek okna przychodzi ze stosem; pozostałe wątki programu z nazwami, ich
  krokami (`phases:`) i tym, na co czekają według systemu; wątki bibliotek tak samo.
- Tylko wątek okna jest przerywany dla swojego stosu, więc praca żadnego innego wątku nie jest
  zakłócana (macOS: stos każdego wątku, odczytywany, gdy jest na chwilę wstrzymany).
- **Windows**, w PowerShell - wiersz z wiersza startowego crash.log tego przebiegu (każdy wątek według
  nazwy, bez stosów):

  ```powershell
  [System.Threading.EventWaitHandle]::OpenExisting('Local\axross-files-matrix-diag-<pid>').Set()
  ```

## Pies stróżujący

- Gdy okno przestaje odpowiadać - klatka, która nie kończy się przez 5 sekund, lub, po 5 spokojnych
  sekundach, żądana klatka, która nie przychodzi w ciągu kolejnych 5 - program sam zapisuje jeden taki zrzut
  i ostrzeżenie do dziennika; raz na zawieszenie.
- `AXROSS_DIAG_STALL_SECS=N` zmienia te 5 sekund (`0`: wyłączone).
- Jego koszt w spoczynku jest bliski zeru: okno, które nie ma nic do narysowania (deszcz wyłączony lub
  *Mniej ruchu*, nikt przy klawiszach), jest proszone o klatkę po 5 s, potem po 10, 20, 40 i
  od tej pory co 60 s; ponowne użycie okna przywraca 5 s.
- Zawieszenie jest mimo to wykrywane tak szybko jak przedtem: wewnątrz klatki zawsze po 5 s; między dwiema
  klatkami okna w spoczynku Linux (x86_64, aarch64) od razu widzi, że wątek okna
  już nie czeka na zdarzenia, i pyta właśnie wtedy. W macOS i Windows - oraz dla zawieszenia wewnątrz
  samego oczekiwania na zdarzenia - okno w spoczynku zgłasza je przy następnej żądanej klatce, najwyżej
  65 s później; `kill -USR1` (powyżej) zapisuje zrzut w dowolnym momencie.
- Zatrzymany program (Ctrl+Z, debugger) nie jest brany za zawieszony; obserwowanie kończy się, gdy okno
  się zamyka.

## Czytanie stosu

- Programy wydania nie niosą nazw symboli, więc stos pokazuje `axross-files-matrix+0x1a2b3c`.
- Te offsety pasują do buildu tej samej wersji z `CARGO_PROFILE_RELEASE_STRIP=false`;
  `addr2line -f -C -e <that build> 0x1a2b3c` (Linux) lub `atos` (macOS) nazywa funkcje.
- Nazwy kroków (`phases: frame > ui > …`) zwykle mówią dość i bez tego.
- Dołącz `crash.log` do zgłoszenia błędu o zawieszeniu lub awarii.

Moduł jest taki sam w każdym narzędziu Rust axross (axross-shared `diag/diag.rs`, trzymany bajt w bajt
przez `kit.lock`).
