[English](README.md) · **Deutsch** · [Polski](README_pl.md) · [Español](README_es.md)

# axross-files-matrix

Deine Einhängepunkte als 3D-Stadt, durch die du fliegst, mit echtem Dateizugriff:
Ordner sind Bezirke, Dateien sind Gebäude, jeder Mount (und mit
[axross](https://github.com/c0decave/axross) jedes entfernte System) eine Insel.
Drei Designs - Matrix, Datastream im *Hackers*-Stil, Lightgrid im *Tron*-Stil -
unter Linux, macOS und Windows; VR (OpenXR) als Vorschau.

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

<sub>Erfundene Bäume (`--synthetic`, `--demo`), von den Tests gerendert. Mehr
Bilder: [das ausführliche README](docs/README-full_de.md#screenshots).</sub>

## Warum axross-files-matrix

- **Sieh, wohin der Platz gegangen ist** - B schaltet auf wahre Größe: eine 10-GB-Datei steht 1000-mal so hoch wie eine mit 10 MB.
- **Jeder Mount eine Insel** - lokale Datenträger, Mounts, `/dev`, `/proc` und `/sys` sowie die entfernten Systeme von axross.
- **Riesige Bäume** - Hunderttausende Dateien; die Stadt wächst beim Durchlaufen und startet sofort aus ihrem Cache.
- **Drei Designs** - Matrix-Regen, Datastream im *Hackers*-Stil, Lightgrid im *Tron*-Stil, live umschaltbar.
- **Sicherheit auf einen Blick** - P färbt nach Zugriff; suche `is:setuid`, `is:world-writable`, `owner:root`.
- **Zu anderen Systemen teleportieren** - SFTP, SMB, S3, WebDAV, Handys ... über axross, hier wird kein Passwort gespeichert.
- **Dateien in der Stadt ansehen** - Bilder, Text, PDF, SQLite, Archive, Klang- und Videodaten, Hex; feindliche Dateien bleiben in Budgets.
- **Nur lesend** - es ändert nichts auf einem Datenträger.
- **Gegen Blitzen geschützt** - das ganze Fenster wird auf der GPU gemessen und an WCAG 2.3.1 und 2.3.2 gebunden.
- **Privat von Grund auf** - keine Telemetrie, ein anonymer Modus für Screenshots, eine Demo, die nichts von dir liest.

> **Warnung vor Lichtempfindlichkeit.** Die Stadt bewegt sich (digitaler Regen, Flüge,
> der Warp des Teleports). Sie ist gegen Blitzen geschützt, aber nicht für jeden
> garantiert sicher; *Lebhafte Bewegung* liegt außerhalb dieser Garantie, *Einstellungen › Weniger
> Bewegung* stoppt Regen und Warp. Wenn du oder jemand, der zuschaut, Epilepsie hat
> oder sich unwohl fühlt, hör auf. Einzelheiten: [docs/FLASH_SAFETY_de.md](docs/FLASH_SAFETY_de.md).

## Schnellstart

**Installieren** aus dem [neuesten Release](https://github.com/c0decave/axross-files-matrix/releases/latest)
(jede Datei steht in der vom Maintainer signierten `SHA256SUMS`) oder mit cargo:

| System | Herunterladen |
|---|---|
| Linux x86_64 (glibc 2.34+) | `axross-files-matrix-X.Y.Z-x86_64.AppImage` / `...-linux-x86_64.tar.gz` |
| Linux x86_64 mit VR (Vorschau) | `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` |
| macOS (Apple Silicon, Intel) | `axross-files-matrix-X.Y.Z-macos-universal.dmg` - nicht notarisiert: einmal *Datenschutz & Sicherheit › Trotzdem öffnen* |
| Windows x64 | `axross-files-matrix-X.Y.Z-windows-x64.zip` |
| Beliebig, aus dem Quellcode | `cargo install axross-files-matrix` (VR: `--features vr`) |

Es braucht eine GPU, die über Vulkan, Metal, DirectX 12 oder OpenGL erreichbar ist.

**Starten:**

```sh
axross-files-matrix            # jeder Mount als Insel, der Rechner in der Mitte
axross-files-matrix ~/src      # nur diese Ordner
axross-files-matrix --demo     # eine erfundene Stadt mit Rundgang: nichts von dir wird gelesen
axross-files-matrix --adapters # welche GPU und API es findet (für einen Fehlerbericht)
axross-files-matrix --vr       # im VR-Headset über OpenXR (Linux, VR-Build)
```

**Fliegen:** W A S D, mit rechts ziehen zum Umschauen; Klick wählt, T teleportiert, / sucht
(N nächster Treffer), B Höhen, P Zugriffsfarben, V zeigt eine Datei, H oder F1 alle
Tasten, Strg+Q beendet.

**Mit axross** (0.15.186 oder neuer) sind auch dessen entfernte Systeme Inseln und
*In axross öffnen* (O) funktioniert - [Einzelheiten](docs/README-full_de.md#mit-axross).

**VR ist eine Vorschau**: es lief noch auf keinem echten Headset. Fang im Sitzen an,
räume den Spielbereich frei, nimm das Headset ab, wenn dir unwohl wird -
[VR](docs/README-full_de.md#vr), deutsche Anleitung [docs/VR-LINUX.de.md](docs/VR-LINUX.de.md).

**Netzwerk:** eine Update-Prüfung pro Tag bei GitHub, erst wenn du zustimmst (*Immer*, *Ja*, *Nein*; *Einstellungen › Updates*).

## Mehr

- [Das ausführliche README](docs/README-full_de.md) - alle Funktionen, Tasten und Einstellungen, Datenschutz, Fehlersuche, Bauen
- [Lichtempfindlichkeit](docs/FLASH_SAFETY_de.md) - [Leistung](docs/PERFORMANCE.md) - [Releases](docs/RELEASING.md) - [Änderungen](CHANGELOG.md)
- Fehler und Fragen: [GitHub Issues](https://github.com/c0decave/axross-files-matrix/issues)
- Lizenz: Apache-2.0 ([LICENSE](LICENSE)); Drittanbieter: [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)
