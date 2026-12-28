[English](LOGS.md) · **Deutsch** · [Polski](LOGS_pl.md) · [Español](LOGS_es.md)

# Logs und Absturzberichte

Zurück zum [ausführlichen README](README-full_de.md#logs-und-absturzberichte).

## Wo

| | |
|---|---|
| Linux | `~/.local/state/axross-files-matrix/logs/` (`$XDG_STATE_HOME/axross-files-matrix/logs/`, wenn das gesetzt ist) |
| macOS | `~/Library/Logs/axross-files-matrix/` |
| Windows | `%LOCALAPPDATA%\axross-files-matrix\logs\` |

- `axross-files-matrix.log` - was das Programm tut; `--debug` schreibt mehr, auch ins Terminal (und
  hält den Start dort, wie es `--foreground` tut; ebenso `--frame-stats` und `--debug-lod`).
  Fünf Dateien von höchstens 5 MB (`axross-files-matrix.log.1` … `.4`). `--vr` schreibt es auch.
- `crash.log` - eine Zeile für jeden Start (Version, Prozess-ID, Zeit, Plattform), jede Panik mit
  ihrem Ort und Stack, und die Thread-Dumps unten. Bei 1 MB wird sie zu `crash.log.1`.
- Nur für dich lesbar (0600). Keine Dateiinhalte, getippter Text, Nachrichten oder Passwörter: Thread-
  Namen, die eigenen Schrittnamen des Programms und Codeadressen; der Home-Ordner wird als `~` geschrieben.
- `~/.cache/axross-files-matrix/detached.log` (macOS `~/Library/Caches/axross-files-matrix/detached.log`) ist eine andere
  Datei: was ein Start aus einem Terminal sagte, während er in den Hintergrund ging.

## Das Fenster hängt?

Schreibe jeden Thread in `crash.log`; das Programm läuft weiter:

```sh
kill -USR1 <pid>        # Linux, macOS; pgrep -f axross-files-matrix lists the pids
```

- Der Thread des Fensters kommt mit seinem Stack; die anderen Threads des Programms mit ihren Namen, ihren
  Schritten (`phases:`) und dem, worauf sie laut System warten; Threads von Bibliotheken ebenso.
- Nur der Thread des Fensters wird für seinen Stack unterbrochen, sodass die Arbeit keines anderen Threads
  gestört wird (macOS: der Stack jedes Threads, gelesen, während er kurz angehalten wird).
- **Windows**, in PowerShell - die Zeile aus der Startzeile von crash.log dieses Laufs (jeder Thread nach
  Namen, ohne Stacks):

  ```powershell
  [System.Threading.EventWaitHandle]::OpenExisting('Local\axross-files-matrix-diag-<pid>').Set()
  ```

## Der Watchdog

- Wenn das Fenster nicht mehr antwortet - ein Bild, das 5 Sekunden nicht endet, oder, nach 5 ruhigen
  Sekunden, ein angefordertes Bild, das nicht innerhalb von weiteren 5 kommt - schreibt das Programm selbst einen solchen Dump
  und eine Warnung ins Log; einmal pro Hänger.
- `AXROSS_DIAG_STALL_SECS=N` ändert die 5 Sekunden (`0`: aus).
- Seine Kosten im Ruhezustand sind so gut wie null: ein Fenster, das nichts zu zeichnen hat (der Regen aus oder
  *Weniger Bewegung*, niemand an den Tasten), wird nach 5 s um ein Bild gebeten, dann nach 10, 20, 40 und
  von da an alle 60 s; das Fenster wieder zu benutzen setzt das auf 5 s zurück.
- Ein Hänger wird trotzdem so schnell gefunden wie zuvor: innerhalb eines Bildes immer nach 5 s; zwischen zwei
  Bildern eines ruhenden Fensters sieht Linux (x86_64, aarch64) sofort, dass der Thread des Fensters
  nicht mehr auf Ereignisse wartet, und fragt genau dann nach. Unter macOS und Windows - und bei einem Hänger innerhalb
  des Wartens auf Ereignisse selbst - meldet ein ruhendes Fenster ihn beim nächsten angeforderten Bild, höchstens
  65 s später; `kill -USR1` (oben) schreibt den Dump jederzeit.
- Ein angehaltenes Programm (Ctrl+Z, ein Debugger) wird nicht für einen Hänger gehalten; die Überwachung endet, wenn das Fenster
  schließt.

## Einen Stack lesen

- Die Release-Programme tragen keine Symbolnamen, ein Stack zeigt also `axross-files-matrix+0x1a2b3c`.
- Diese Offsets passen zu einem Build derselben Version mit `CARGO_PROFILE_RELEASE_STRIP=false`;
  `addr2line -f -C -e <that build> 0x1a2b3c` (Linux) oder `atos` (macOS) nennt die Funktionen.
- Die Schrittnamen (`phases: frame > ui > …`) sagen meist genug, auch ohne das.
- Hänge bitte `crash.log` an einen Fehlerbericht über einen Hänger oder einen Absturz an.

Das Modul ist in jedem Rust-Werkzeug von axross dasselbe (axross-shared `diag/diag.rs`, byteweise
durch `kit.lock` gehalten).
