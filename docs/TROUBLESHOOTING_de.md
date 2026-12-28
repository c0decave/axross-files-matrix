[English](TROUBLESHOOTING.md) · **Deutsch** · [Polski](TROUBLESHOOTING_pl.md) · [Español](TROUBLESHOOTING_es.md)

# Fehlersuche

Zurück zum [ausführlichen README](README-full_de.md#fehlersuche).

## Das Fenster hängt

`kill -USR1 <pid>` (Linux, macOS) schreibt jeden Thread, den des Fensters mit Stack, in `crash.log` und das Fenster läuft weiter; ein Fenster, das 5 s nicht antwortet, schreibt von selbst einen. Häng `crash.log` an den Fehlerbericht ([LOGS_de.md](LOGS_de.md)).

## Kein Fenster oder ein langsames

Führe `axross-files-matrix --adapters` aus und füge die Ausgabe in den Fehlerbericht ein ([GPU_de.md](GPU_de.md)).

## Es flackert

Weit unten, wenn du hoch fliegst, am Rand eines Bezirks: starte mit `--debug-lod` und sende 10 s seiner Ausgabe.

- Ein Kasten über der Ansicht (und eine stderr-Zeile pro Sekunde) zeigt: pro Sekunde wechselnde Bezirke und Kacheln, gezeichnete Quader, Augenhöhe, Nahebene (umgekehrte Tiefe, keine Fernebene), MSAA, ob die Ansicht als bewegt gilt, den Höhenmodus, den Adapter und die API.
- Viele Wechsel pro Sekunde, während die Ansicht ruht: der Detailgrad.
- Keine, während es flackert: die Tiefe, die Kantenglättung oder der Treiber - sag im Bericht, was.
- Wechsel sind absichtlich allmählich: ein Bezirk wächst in einer Drittelsekunde in seine Gebäude hinein oder sinkt in seinen Block, und hoch oben muss er ein Viertel über seiner Schwelle liegen, bevor er wechselt.
- Das bekannte Flackern hoch oben war Shimmer (feine Details, die mit einem Pixel oder mehr pro Bild vorbeiströmen). Die Lösung:
  - blendet Details nach ihrer Geschwindigkeit auf dem Bildschirm auf ihr mittleres Licht aus;
  - blendet Namen aus, während sie vorbeiströmen;
  - mischt eine schnelle Ansicht mit ihrem langsamen Durchschnitt;
  - so shimmert ein Sturzflug hoch oben etwa ein Dreißigstel dessen, was er bei 120 und 240 fps tat (`tests/shimmer.rs`).

## Das Bild dunkelt kurz ab

Der Blitzschutz hat einen Teil gedämpft, der blitzen wollte ([FLASH_SAFETY_de.md](FLASH_SAFETY_de.md)).
