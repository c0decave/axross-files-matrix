[English](VIEWER.md) · **Deutsch** · [Polski](VIEWER_pl.md) · [Español](VIEWER_es.md)

# Der Betrachter

Zurück zum [ausführlichen README](README-full_de.md#der-betrachter).

**V** (oder *Hier ansehen* im Inspektor) öffnet die gewählte Datei in der Stadt:
ein Panel neben ihrem Gebäude, durch eine Linie mit ihm verbunden, ein erleuchteter Bildschirm über dem
Gebäude.

- Er liest die Datei dort, wo sie liegt - auf dem Datenträger oder in einem Backend des Servers
  von axross (`read_file` in Fenstern von höchstens 4 MB, außerhalb des Threads des Fensters,
  mit Fortschritt und Abbrechen; ein schweigender Server wird nach 30 s gemeldet).
- Der Typ kommt aus dem Inhalt (die ersten Bytes), nicht aus dem Namen.

| Art | Gezeigt |
|---|---|
| Bilder | PNG, JPEG, höchstens 32 MB, Größe vor dem Dekodieren gelesen (andere werden genannt, axross angeboten) |
| Text, Markdown, Code | ein Megabyte auf einmal („Das nächste Megabyte lesen“), lange Zeilen gekürzt, Steuerzeichen maskiert; UTF-8/16/32-Byte-Order-Marks |
| PDF | der Text seiner Seiten, Seite für Seite (← →), Titel und Autor - kein Renderer hier: die gezeichneten Seiten sind Sache von axross |
| Ton (WAV, MP3, FLAC, Ogg) | Länge, Format, Tags, die Wellenform einer WAV - nicht abgespielt (der Player von axross spielt es ab) |
| Video (MP4, Matroska, AVI) | Länge und Bildgröße - nicht abgespielt |
| Archive | Einträge von ZIP, TAR und gzip-komprimiertem TAR (andere werden genannt) |
| SQLite | Tabellen (← →), Spalten, die ersten 200 Zeilen, aus dem Dateiformat gelesen |
| Alles andere | Hex |

- Esc schließt; Pfeile und Bild-auf/Bild-ab scrollen; Links/Rechts blättern PDF-Seiten und
  Tabellen um.
- *In axross öffnen* nutzt die eigenen Betrachter von axross (Bildbetrachter, Markdown-Betrachter,
  SQLite-Browser, Mediaplayer).
- Das Panel ist undurchsichtig und steht auf der Seite mit mehr Platz; der Inspektor
  zeigt dann darauf.

## Feindliche Dateien

Jeder Decoder nimmt die Bytes als nicht vertrauenswürdig.

- **Budgets pro Lesung**:
  - 8 s Arbeit, 64 MB behalten;
  - ein komprimierter Strom bei 16 MB gestoppt (64 MB pro Datei);
  - höchstens 500 PDF-Seiten zu je 200 000 Zeichen und 2 Millionen insgesamt,
    200 000 PDF-Objekte, ein Rekursionslimit;
  - Archivnamen bei 240 Zeichen gekürzt (4 MB Namen insgesamt), Datenbankzellen
    bei 32 Zeichen;
  - das Farbprofil und der komprimierte Text eines PNG übersprungen, Größen vor dem Allokieren
    geprüft;
  - Schleifen prüfen das Budget und brechen pro Objekt/Eintrag ab.
- **Linux**: Leser laufen in einem eigenen Prozess (`--viewer-child`),
  begrenzt auf 1,5 GB Adressraum und 12 s CPU; ein Leser, der darüber geht, beendet
  seinen eigenen Prozess, und das Fenster sagt es. macOS und Windows lesen im Prozess,
  mit denselben Budgets.
- **Keine untergeschobenen Pipes oder Geräte**: eine lokale Datei wird über ein Handle genommen,
  das keinem Link folgt und nichts öffnet (`O_PATH | O_NOFOLLOW`), als reguläre
  Datei geprüft und dann darüber geöffnet (Linux; anderswo nicht blockierend).
  Kein Datenträgerzugriff im Thread des Fensters.
- **Entfernte Lesungen** enden bei einem Abbruch zwischen den Aufrufen und geben bei einem Server auf,
  der wiederholt weniger als ein Viertel dessen liefert, was verlangt wurde; ein axross, das
  den Offset ignoriert (älter als 0.15.177), wird genannt.
- Eine Panik in einem Leser ist ein angezeigter Fehler. Nie wird etwas ausgeführt oder geschrieben.
  Zeilen werden vor dem Layout gekürzt; nur was in Sicht ist, wird angeordnet.
- **Getestet**: ein feindlicher Korpus (2^64-Größenfelder, endlose PDF-Strings und
  -Objekte, Dekompressionsbomben, Archive mit Millionen Einträgen, ein PNG-Profil, das auf
  400 MB aufbläht) und ein Fuzzer halten jeden Leser auf Linux, macOS und Windows an diese Budgets; das Fenster zeichnet die feindlichen
  Archive in einem Test auf einer GPU.

## Ruhig und privat

- Eine Datei, die du laut Zugriffsansicht nicht lesen darfst, wird nicht gezeigt.
- Eine neue Datei wird höchstens zweimal pro Sekunde gezeigt und blendet ein; Scrollen mit Tasten
  und Seiten höchstens zweimal pro Sekunde, überblendet.
- Das Panel ist Teil des bewachten Bildes (Tests halten gehaltene Tasten auf Text,
  Markdown, Hex, PDF und Tabellen sowie das Rad am Blitz-Messgerät).
- Der anonyme Modus schaltet den Betrachter aus (und schließt einen offenen); die Dateien der Demo
  zeigen erfundenen Inhalt.

## Namen in jeder Schrift

- Die Schriften von egui zeichnen Lateinisch, Griechisch und Kyrillisch.
- Für CJK, Arabisch, Hebräisch, indische Schriften, Thai und Symbole durchsucht das Fenster
  die Schriften des Systems (in einem eigenen Thread, höchstens einige Sekunden) -
  unter Linux z. B. `fonts-noto-cjk` und `fonts-noto-core`.
- `AFM_FONT_DIRS` fügt Ordner zur Suche hinzu.
- Ein Zeichen, das keine Schrift hat, wird ein Kästchen.
