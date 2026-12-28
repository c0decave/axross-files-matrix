[English](DEMO.md) · **Deutsch** · [Polski](DEMO_pl.md) · [Español](DEMO_es.md)

# Die Demo und der anonyme Modus

Zurück zum [ausführlichen README](README-full_de.md#die-demo).

## Die Demo

`axross-files-matrix --demo` (oder *Demo starten* in den Quellen, auf dem leeren
Bildschirm, oder einmal beim ersten Start angeboten) fliegt durch eine erfundene Stadt und
einen erfundenen Rechner. Nichts wird von den Datenträgern oder der Maschine gelesen; kein MCP-Server startet.

| Teil | Was er hat |
|---|---|
| **Die Stadt** | den Home-Ordner eines Laptops (Fotos nach Jahr und Monat, Musik nach Künstler und Album, Projekte mit einem `node_modules` aus Zehntausenden winziger Dateien, ein sechzig Ebenen tiefer Ordner, eine frisch geänderte leuchtende Ecke) und ein NAS (Filme, Serien, Backups mit einer Ein-Terabyte-Datei - dem höchsten Turm) |
| **Systeme** (Teleport-Menü) | ein Webserver über SSH und ein Cloud-Bucket (offen), ein Telefon (langsam beim Verbinden), ein Drucker, der entsperrt werden muss, ein alter FTP-Server, dessen Verbindung fehlschlägt |
| **Der Rechner** | sechzehn ausgelastete Kerne, Speicher, Datenträger, per Strahl mit Home und NAS verbunden |
| **Rundgang** | mit Untertiteln, läuft bis zu einer Taste oder einem Klick; *Rundgang* in den Quellen startet ihn neu |

- Suche, Inspektor, Vorschauen (erfundener Inhalt) und Teleport funktionieren; Öffnen sagt,
  dass es eine Demo-Datei ist. Ein Abzeichen *DEMO* in der Leiste.
- `--demo-scale F`: F-mal so groß; derselbe Seed macht dieselbe Stadt.
- **Eigene Einstellungen, nur im Speicher**:
  - deine Ordner der Quellen, Orte, der Server-Befehl und die Typen „nicht mehr fragen“ werden
    weder gezeigt noch gelesen;
  - das axross dieser Maschine wird nicht ausgeführt; das GPU-Modell wird nicht genannt; die
    Einstellungsdatei bleibt unberührt;
  - nur „Weniger Bewegung“ wird übernommen; Lebhafte Bewegung ist aus
    (`tests/demo_private.rs`).

## Anonymer Modus

Für Screenshots, Aufnahmen und Vorführungen: `--anonymous` (oder F9, das Abzeichen *anonym* der Leiste,
oder *Einstellungen › Von Anfang an anonym*).

| Weg | Zeigt |
|---|---|
| **replace** (Standard) | einen erfundenen Namen für jede Datei und jeden Ordner, stabil, solange du fliegst, gleiche Art (eine `.heic` erscheint als `.jpg`) und etwa gleiche Länge; mit einem Zufallsschlüssel bei jedem Start gebildet (oder behalten: *Bei jedem Start dieselben erfundenen Namen*) - nicht umkehrbar |
| **hide** | ein Wort pro Eintrag („Ordner“, „Bild“) |

- **Deckt ab**:
  - Namen von Gebäuden und Bezirken, Inseltitel (Mountpoints, Geräte),
    Tooltips;
  - den Inspektor (Pfad, Rechnermodell und Seriennummern, Host, GPU-Modell; Größen
    und Daten bleiben);
  - das Teleport-Menü (Verbindungen, Hosts, Benutzer, Orte), die Quellen (Server-Befehl
    verborgen), die Statuszeile;
  - Meldungen (Fehler nur als ihre Art: „die Verbindung wurde abgelehnt“);
  - `--dump-city --anonymous`.
- **Aus, solange er an ist**: Suche, Vorschau, Betrachter, Öffnen (sie würden echte Namen verraten).
- Es ist eine Art zu zeigen, keine Verschlüsselung: der Lauf-Cache und die Einstellungen behalten
  die echten Namen; Programme, die du startest (axross, ein Dateimanager), zeigen ihre eigenen.
