[English](KEYS.md) · **Deutsch** · [Polski](KEYS_pl.md) · [Español](KEYS_es.md)

# Tasten und Steuerung

Zurück zum [ausführlichen README](README-full_de.md#benutzen). Das Hilfefenster (H / F1) zeigt dieselben Tasten; ein Test hält die englische Tabelle daran fest.

## Steuerung

| Taste / Maus | |
|---|---|
| W A S D (Pfeile) | vorwärts, links, zurück, rechts fliegen |
| Q / E | nach links / rechts drehen (Orbit: um den Punkt), sanft: 45° pro Sekunde, 80° mit Umschalt |
| Space / C | hoch / runter (Bild auf / Bild ab auch; Strg allein gedrückt ist runter) |
| Umschalt | fünfmal so schnell, dreht schneller (die Geschwindigkeit wächst mit der Höhe) |
| Mausrad | Faktor der Fluggeschwindigkeit; im Orbit: Zoom (höchstens doppelt so nah oder fern pro Sekunde) |
| Ziehen mit rechts | umschauen (Flug) / drehen (Orbit) |
| M | die Maus zum Umschauen einfangen (Esc lässt los) |
| Esc | die Maus loslassen, das Teleport-Menü, die Hilfe, die Einstellungen, die Quellen schließen, einen Verbindungsaufbau aufgeben, die Auswahl aufheben |
| F | freier Flug / Orbit und Karte |
| Ziehen, Umschalt+Ziehen | Orbit: drehen, verschieben (die mittlere Taste verschiebt auch) |
| Klick | auswählen (Orbit: und hinfliegen); Doppelklick: hinfliegen |
| / oder Strg+F | suchen: Text, ein Glob wie `*.iso` oder nach Zugriff (`is:setuid`, `owner:root` ... - [Suchwörter](CITY_de.md#farben-nach-typ-oder-nach-zugriff)) |
| N / Enter | zum nächsten Treffer fliegen (Umschalt: teleportieren) |
| T | Teleport-Menü, Tippen filtert es: Systeme, Inseln, Bezirke, Orte, Treffer; Runter/Hoch (oder Tab), Enter nimmt einen |
| 1 - 9, Strg+1 - 9 | zu einem gespeicherten Ort springen, einen speichern |
| Pos1 | zurück zur ersten Ansicht (die größte Stadt, niedrig) |
| Z | die gewählte Insel ganz einrahmen (bleibt, solange sie wächst) |
| Übersicht | die Karte: die ganze Welt von oben (der Knopf der Leiste) |
| O / Umschalt+O | in axross öffnen / mit dem Standardprogramm |
| L | die Farblegende |
| B | Höhen: Skyline / logarithmisch / wahre Größe (Umschalt+B: jede Insel mit eigenem Maßstab) |
| P | Farben: nach Typ / nach Zugriff (wessen, was du darfst, Set-ID) |
| V | die gewählte Datei hier ansehen (Esc schließt; Pfeile scrollen, Links/Rechts blättern) |
| H / F1 | Hilfe |
| F9 | anonymer Modus (auch `--anonymous`, das Abzeichen der Leiste, Einstellungen) |
| Strg+Q | beenden (⌘Q auf macOS), siehe unten |

## Beenden

Strg+Q, ⌘Q, *Beenden* der Leiste (*Menü → Beenden*, wo die Leiste schmal ist) oder der Schließknopf des Fensters.

- Geht auch in einem Feld oder Dialog.
- Genau Strg+Q: mit Umschalt oder Alt ist es nichts; Q allein dreht weiter, mit Strg gehalten dreht es nichts.
- Fragt zuerst, solange ein im Update-Fenster angeforderter Download läuft oder der Start der neuen Version überwacht wird; geht von selbst weiter, wenn das Update endet.
- **macOS**: das Fenster hat kein App-Menü (das Standardmenü von winit nahm ⌘Q an der Frage vorbei):
  - also kein Programmname in der Menüleiste, kein Über, Dienste, Ausblenden (⌘H), Andere ausblenden (⌥⌘H), Alle einblenden; Kopieren und Einfügen wie zuvor;
  - Beenden im Dock und das Abmelden beenden es ohne Nachfrage; Caches und Einstellungen werden trotzdem geschrieben.
