[English](SETTINGS.md) · **Deutsch** · [Polski](SETTINGS_pl.md) · [Español](SETTINGS_es.md)

# Optionen und Einstellungen

Zurück zum [ausführlichen README](README-full_de.md#einstellungen).

## Befehlszeile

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

- `--help` listet jede Option auf.
- Aus einem Terminal gestartet, geht es in den Hintergrund (`--foreground` oder `-F`
  hält es dort, ebenso `--debug`, `--frame-stats` und `--debug-lod`, die dorthin schreiben);
  was es währenddessen sagt, geht nach `~/.cache/axross-files-matrix/detached.log` (macOS
  `~/Library/Caches/axross-files-matrix/detached.log`). Das eigene Log des Programms:
  [LOGS_de.md](LOGS_de.md).
- Eine unbekannte Option ist ein Fehler, mit der wahrscheinlich gemeinten.

| Option | |
|---|---|
| `--synthetic N` | eine erfundene Stadt aus N Dateien |
| `--demo`, `--demo-scale F` | die Demo-Stadt, F-mal so groß |
| `--anonymous[=hide\|replace]` | jeder Name erfunden (Standard) oder verborgen |
| `--no-mcp` | nicht nach dem MCP-Server von axross suchen |
| `--no-hardware` | keine Insel des Rechners |
| `--no-cache` | den Lauf-Cache weder lesen noch schreiben |
| `--frame-stats` | Bildzeiten nach stderr, höchstens einmal pro Sekunde |
| `--fixed-lod`, `--debug-lod` | kein adaptiver Detailgrad; sein Zustand über der Ansicht und auf stderr |
| `--dump-city DIR [--json] [--depth N] [--anonymous]` | die Stadt ablaufen, anordnen, ausgeben (standardmäßig Tiefe 3); kein Fenster |
| `--benchmark ...` | siehe [GPU_de.md](GPU_de.md#benchmark) |
| `--self-test`, `--version`, `--adapters` | Prüfungen und Berichte |
| `--vr ...` | siehe [VR_de.md](VR_de.md) |

## Quellen

**Quellen** (die Schaltfläche der Leiste) listet die Inseln und was ihre Läufe gefunden haben.

- Einen Ordner über seinen Pfad hinzufügen (`~` ist das Home-Verzeichnis): sofort abgelaufen, eine Insel bei jedem
  Start, bis *entfernen*.
- Eine Insel pro Ordner: derselbe Ordner noch einmal (über einen Link oder `..`), einer
  innerhalb einer Insel oder einer, der eine Insel enthält, wird mit Begründung abgelehnt.
- *stopp* beendet einen Lauf (was er gefunden hat, bleibt); *erneut laufen* liest ihn noch einmal.

## Einstellungen

- Gespeichert in `settings.json` im Konfigurationsordner
  (`~/.config/axross-files-matrix/` unter Linux).
- Eine Datei, die nicht gelesen werden kann, wird beiseitegelegt, kein Abbruch.
- Der Lauf-Cache liegt in `~/.cache/axross-files-matrix/` (nur du kannst ihn lesen).

| Gruppe | Einstellungen |
|---|---|
| Zugriff | nur lesend (der einzige Modus in diesem Release), die Frage vor dem Flug |
| Inseln | Pseudo-Dateisysteme, Bind-Mounts, die Insel des Rechners, die eigenen Bäume des Systems, Größen nach Belegung auf dem Datenträger oder nach Länge |
| Stadt | Höhen (Skyline, logarithmisch, wahre Größe; ein Maßstab für die Stadt), Farben (nach Typ, nach Zugriff) |
| axross | der MCP-Server und sein Befehl |
| Lauf-Cache | Größe und Alter, ob Wechselmedien, Netzwerk- und entfernte Inseln aufbewahrt werden, *Cache leeren* |
| Aussehen | Design (Matrix, Datastream, Lightgrid), Beschriftungen, bewegter Himmel, Bloom, Scanlines, glatte Kanten, wenig Details, Bilder pro Sekunde im Leerlauf, weniger Bewegung, lebhafte Bewegung |
| Weitere | GPU, Öffnen, von Anfang an anonym, Maus, Updates |

## Lebhafte Bewegung

Standardmäßig aus.

- Behält das volle Funkeln im Flug - erleuchtete Fenster, glühende Kanten, Namen -
  ohne Bewegungsüberblendung, mit der schnelleren Drehung (80°/s) und einem gerasteten Zoom.
- Kann bei schneller Bewegung und hohen Bildwiederholraten blitzen, daher schaltet es sich erst nach einer
  bestätigten Warnung vor Lichtempfindlichkeit ein.
- Der Blitzschutz bleibt an, aber lebhafte Bewegung liegt außerhalb der gemessenen
  Garantie ([FLASH_SAFETY_de.md](FLASH_SAFETY_de.md#lebhafte-bewegung-außerhalb-der-garantie)).
- Weniger Bewegung hat Vorrang; der anonyme Modus lässt es, wie es ist; die Demo
  hat es aus; ein Abzeichen *LEBHAFT* in der Leiste schaltet es mit einem Klick aus.
