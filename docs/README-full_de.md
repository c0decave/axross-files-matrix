[English](README-full.md) · **Deutsch** · [Polski](README-full_pl.md) · [Español](README-full_es.md)

# axross-files-matrix - das ausführliche README

Die Daten auf deinen Einhängepunkten als 3D-Stadt, durch die du fliegst, mit echtem Dateizugriff.
Rust (wgpu und egui), ein Begleiter von [axross](https://github.com/c0decave/axross). Das kurze README
mit dem Schnellstart: [README_de](../README_de.md). Diese Seite ist die Übersicht; die Themendateien
verlinkter Abschnitte (englisch) enthalten jede Einzelheit.

> **Warnung vor Lichtempfindlichkeit.** Die Stadt bewegt sich: digitaler Regen, Flüge, der Warp des
> Teleports. Das Bild ist gegen Blitzen geschützt (WCAG 2.3.1 und 2.3.2: höchstens drei Blitze pro
> Sekunde, keine Blitze in gesättigtem Rot), aber nicht für jeden garantiert sicher - und *Lebhafte
> Bewegung* (aus, bis du ihre Warnung bestätigst) liegt außerhalb dieser Garantie. *Einstellungen ›
> Weniger Bewegung* stoppt Regen und Warp. Wenn du oder jemand, der zuschaut, Epilepsie hat oder sich
> unwohl fühlt, hör auf. Einzelheiten: [FLASH_SAFETY_de.md](FLASH_SAFETY_de.md).

## Sprache

- Die Sprache ist die des Systems, wenn sie Deutsch, Englisch, Polnisch oder Spanisch ist, sonst **Deutsch**.
- Überschreiben: in dieser Reihenfolge `--lang de|en|pl|es`, die Umgebungsvariable `AXROSS_LANG` oder *Einstellungen › Sprache* (wirkt sofort).
- Übersetzt sind das Fenster, `--help` und die Meldungen auf der Befehlszeile; Dateinamen bleiben, wie sie sind. Logdateien sind englisch.

## Auf einen Blick

- **Jeder Mount eine Insel**: lokale Datenträger, Mounts, `/dev`, `/proc`, `/sys` und die entfernten Systeme von axross.
- **Gebäude** nach Typ gefärbt, leuchtend, wenn kürzlich geändert; ferne Bezirke werden zu Blöcken.
- **Drei Designs** (Matrix, Datastream, Lightgrid), live umschaltbar, jedes innerhalb der Blitzregel.
- **Nur lesend**: nichts auf einem Datenträger wird verändert. Keine Telemetrie.

## Installieren

- Linux (AppImage, tar.gz, ein VR-Build), macOS (universelles dmg), Windows (zip) aus den
  [Releases](https://github.com/c0decave/axross-files-matrix/releases) oder `cargo install axross-files-matrix`.
- Jede Datei steht in der vom Maintainer signierten `SHA256SUMS`.
- Es braucht eine GPU, die über Vulkan, Metal, DirectX 12 oder OpenGL erreichbar ist.
- macOS ist nicht notarisiert: einmal *Trotzdem öffnen*.
- Eine Update-Prüfung pro Tag bei GitHub, erst wenn du zustimmst; *Einstellungen › Updates*: immer fragen, immer erlauben oder nie.

Alle Dateien, die macOS-Schritte und die Update-Prüfung: [INSTALL_de.md](INSTALL_de.md).

## Benutzen

```sh
axross-files-matrix                      # jeder Mount, die Backends von axross, der Rechner
axross-files-matrix ~/projects /srv      # nur die Inseln dieser Ordner
axross-files-matrix --demo               # eine erfundene Stadt
```

- `--help` nennt jede Option; aus einem Terminal geht das Programm in den Hintergrund (`-F` hält es dort).
- **Quellen** (der Knopf der Leiste) listet die Inseln; Ordner hinzufügen oder entfernen, einen Lauf stoppen oder wiederholen.
- Jede Option, `--dump-city`, `--synthetic` und die Quellen: [SETTINGS_de.md](SETTINGS_de.md).

### Steuerung

- **Fliegen**: W A S D, Q / E drehen, Space / C hoch und runter, Umschalt schneller, Ziehen mit rechts schaut um; F wechselt zu Orbit und Karte.
- **Finden**: Klick wählt, / sucht (N nächster Treffer), T teleportiert, 1 - 9 gespeicherte Orte, Pos1 zurück.
- **Aussehen**: B Höhen, P Zugriffsfarben, L Legende, V zeigt eine Datei, F9 anonymer Modus.
- **Öffnen**: O in axross, Umschalt+O mit dem Standardprogramm.
- **Hilfe**: H oder F1; Strg+Q (⌘Q) beendet.

Jede Taste und die Regeln zum Beenden: [KEYS_de.md](KEYS_de.md).

## Was du siehst

- **Inseln**: der Rechner in der Mitte, lokale Mounts darum, die entfernten Backends von axross weiter außen; Strahlen von jedem Datenträger zu seinen Inseln.
- **Höhen** (B): Skyline, logarithmisch oder wahre Größe (10 GB steht 1000-mal so hoch wie 10 MB).
- **Farben** (P): nach Typ oder nach Zugriff - wessen, was du darfst, Set-ID und für alle beschreibbar in Bernstein; Suchwörter wie `is:setuid`, `owner:root`.
- **Die eigenen Bäume des Systems**: `/dev`, `/proc` (Prozesse nach Speicher) und `/sys` - aufgelistet, nie geöffnet oder beschrieben.

Farben, Designs, Höhen, Zugriff und Suchwörter: [CITY_de.md](CITY_de.md).

## Andere Systeme und Öffnen

- **Teleport (T)** listet jede in axross gespeicherte Verbindung und verbindet über den MCP-Server von axross, nur lesend.
- **Kein Passwort wird verlangt oder gespeichert**: ein gesperrtes System öffnet den Connection Manager von axross.
- **Öffnen** (O in axross, Umschalt+O das Standardprogramm) öffnet gewöhnliche Dateien sofort und **fragt zuerst** bei Programmen, Links, Geräten, falschen Namen, Wechsel- oder Netzwerkmedien und unbekannten Typen.

Einzelheiten: [SYSTEMS_de.md](SYSTEMS_de.md).

### Mit axross

[axross](https://github.com/c0decave/axross) ist der Dateimanager, zu dem diese Stadt gehört. Mit **axross 0.15.186 oder neuer**:

- sind dessen entfernte Systeme Inseln (über seinen MCP-Server);
- öffnet *In axross öffnen* (O) eine Datei oder einen Ordner darin;
- wird ein System, das ein Passwort braucht, in seinem Connection Manager entsperrt.

## Der Betrachter

- **V** öffnet die gewählte Datei in der Stadt: ein Panel neben ihrem Gebäude.
- Bilder, Text und Code, PDF-Text, Klang- und Videodaten, Archive, SQLite-Tabellen, Hex - nach Inhalt, nicht nach Name.
- Liest vom Datenträger oder von einem axross-Backend; nichts wird ausgeführt oder geschrieben.
- **Feindliche Dateien** bleiben in Budgets (Zeit, Speicher, Größen); unter Linux in einem begrenzten eigenen Prozess.
- Im anonymen Modus aus; unlesbare Dateien (nach der Zugriffsansicht) werden nicht gezeigt.

## Die Demo

- `--demo` (oder *Demo starten* unter Quellen) fliegt durch eine erfundene Stadt, einen Rechner und Systeme, mit beschriftetem Rundgang.
- Nichts wird von den Datenträgern oder vom Rechner gelesen; kein MCP-Server startet; ihre Einstellungen bleiben im Speicher.

### Anonymer Modus

- `--anonymous` oder F9: jeder Name erfunden (*replace*) oder ein Wort pro Eintrag (*hide*), für Screenshots und Aufnahmen.
- Suche, Vorschau, Betrachter und Öffnen sind aus, solange er an ist.
- Eine Art zu zeigen, keine Verschlüsselung: Cache und Einstellungen behalten die echten Namen.

## Einstellungen

- Gespeichert in `settings.json` (`~/.config/axross-files-matrix/` unter Linux); der Lauf-Cache in `~/.cache/axross-files-matrix/`.
- Gruppen: Sprache, Zugriff, Inseln, Stadt, axross, Lauf-Cache, Aussehen, Flug, Updates.
- **Lebhafte Bewegung** (standardmäßig aus) liegt außerhalb der Blitzgarantie und fragt zuerst; *Weniger Bewegung* hat Vorrang.

Jede Einstellung: [SETTINGS_de.md](SETTINGS_de.md#einstellungen).

## VR

*Eine Vorschau seit 0.2.0, nur Linux.* `axross-files-matrix --vr` (ein Build mit `vr`) zeigt das Programm über OpenXR im Headset.

- **Noch auf keinem echten Headset gelaufen** - getestet ohne Fenster und auf einem simulierten.
- **Bevor du es aufsetzt**: nimm es ab, wenn dir unwohl wird; fang im Sitzen an, mit Teleport und Schnelldrehungen; räume den Spielbereich frei.
- Das Headset hat, was das Fenster hat, auf einem Panel aus Tabs (linker Menüknopf).
- Monado, WiVRn, SteamVR; Controller von Index, Touch, Pico, WMR, Vive.
- Keine Lebhafte Bewegung in VR; beide Augen werden vom Blitzschutz gemessen.

Befehle, Panel, Controller, Komfort: [VR_de.md](VR_de.md); deutsche Anleitung: [VR-LINUX.de.md](VR-LINUX.de.md).

### Datenschutz in VR

- Standardmäßig nur lokale Ordner: kein MCP-Server, keine Update-Prüfung, kein Socket.
- Die entfernten Systeme von axross nur auf Wunsch (`--vr --axross`).
- Die Laufzeit bekommt die Bilder der Augen und sonst nichts; kein Telemetrie-Crate, kein Hersteller-SDK.

## GPU

- Gezeichnet von wgpu: Vulkan, Metal, DirectX 12 oder OpenGL; die dedizierte GPU wird bevorzugt (*Einstellungen › GPU*).
- Laptops mit zwei GPUs: es verlangt die dedizierte GPU selbst (PRIME, `DRI_PRIME`).
- `WGPU_BACKEND`, `WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF` überschreiben die Wahl.
- `--adapters` sagt, was es findet; `--benchmark` misst Bildzeiten. Einzelheiten: [GPU_de.md](GPU_de.md).

## Fehlersuche

- **Kein Fenster oder ein langsames**: füge `axross-files-matrix --adapters` in den Fehlerbericht ein.
- **Es flackert**: starte mit `--debug-lod` und sende 10 s seiner Ausgabe.
- **Das Bild dunkelt kurz ab**: der Blitzschutz hat einen Teil gedämpft, der blitzen wollte.
- **Das Fenster hängt**: `kill -USR1 <pid>` schreibt jeden Thread in `crash.log`; häng sie an.

## Logs und Absturzberichte

- **Log**: `axross-files-matrix.log` in `~/.local/state/axross-files-matrix/logs/` (macOS `~/Library/Logs/axross-files-matrix/`, Windows `%LOCALAPPDATA%\axross-files-matrix\logs\`); `--debug` schreibt mehr, auch ins Terminal. Logdateien sind englisch.
- **crash.log** daneben: jeder Start, jeder Panic mit Stack.
- **Ein Hänger**: `kill -USR1 <pid>` schreibt jeden Thread dorthin, das Fenster läuft weiter; der Wächter des Fensters schreibt nach 5 s ohne Antwort von selbst einen Dump.
- Privat (0600), kein Dateiinhalt und kein getippter Text. Einzelheiten: [LOGS_de.md](LOGS_de.md).

## Bauen

```sh
cargo build --release
cargo build --release --features vr                 # mit VR (Linux)
cargo test
```

- Rust 1.95 oder neuer; Linux braucht nur einen C-Compiler.
- Benchmarks und die Screenshot-Tests: [BUILDING.md](BUILDING.md); [PERFORMANCE.md](PERFORMANCE.md); Releases: [RELEASING.md](RELEASING.md).

## Screenshots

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
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/screenshots/main-de.png" alt="Hauptfenster"></td>
    <td><img src="https://raw.githubusercontent.com/c0decave/axross-files-matrix/main/docs/screenshots/settings-de.png" alt="Einstellungen"></td>
  </tr>
</table>


Erfundene Bäume (`--synthetic`) auf einem erfundenen Rechner, von den Tests gerendert ([BUILDING.md](BUILDING.md#screenshots)). Das Hauptfenster und die Einstellungen in jeder Sprache stehen in `docs/screenshots/`.

## Lizenz

Apache-2.0 ([LICENSE](../LICENSE)); woraus es gebaut ist: [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md).
