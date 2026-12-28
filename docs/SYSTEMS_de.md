[English](SYSTEMS.md) · **Deutsch** · [Polski](SYSTEMS_pl.md) · [Español](SYSTEMS_es.md)

# Andere Systeme und Öffnen von Dateien

Zurück zum [ausführlichen README](README-full_de.md#andere-systeme-und-öffnen).

## Das Teleport-Menü (T)

Listet jede im Verbindungsmanager von axross gespeicherte Verbindung mit Protokoll,
Host und Zustand (nicht geöffnet, verbinde…, läuft, offen, fehlgeschlagen mit
Begründung); sein Filter durchsucht Systeme, Inseln, Bezirke, Orte und Treffer
auf einmal.

- *hin* verbindet über den MCP-Server von axross (schreibgeschützt gestartet mit seiner
  Werkzeuggruppe `remote`; Quellen zeigt den Befehl), lässt die Insel sofort entstehen
  („verbinde…“) und fliegt dorthin.
- Ein Verbindungsaufbau hat ein Zeitlimit; *abbrechen* oder Esc gibt ihn auf; ein Fehlschlag bleibt
  auf der Insel und im Menü mit *erneut*.
- Die Protokolle kommen zur Laufzeit aus der Registry von axross; jede Familie (Shell-Logins,
  Freigaben, Cloud-Speicher, Telefone, Mail, Datenbanken, Versionsverwaltung)
  hat ihr Zeichen und ihre Farbe, andere ein allgemeines Aussehen.
- Ein Backend ohne Größen bekommt gleiche Grundflächen und sagt das; Mail-Speicher,
  Datenbanken und langsame Backends werden Ordner für Ordner gelesen, wenn du näher kommst.
- Ein gespeicherter Ort innerhalb eines Systems öffnet es wieder. *schließen* beendet ein System;
  der Server von axross hält höchstens 8 offen (das Fenster bietet an, das zu schließen,
  das am längsten zurückliegend besucht wurde).
- **Es wird kein Passwort verlangt oder gespeichert.** Ein System, das eines braucht, sagt „muss
  in axross entsperrt werden“ und öffnet den Verbindungsmanager von axross
  (`axross --connection-manager=NAME`).

## Öffnen

| Aktion | Was sie tut |
|---|---|
| *In axross öffnen* (O) | `axross -- PATH`, für ein entferntes Backend `axross --profile=NAME -- PATH`; es fragt axross einmal, ob es einen Pfad nimmt - ein älteres axross wird als zu alt gemeldet, nichts anderes wird gestartet |
| *Im Dateimanager zeigen* | öffnet den Ordner der Datei und führt nichts aus |
| *Öffnen* (Shift+O) | übergibt die Datei an das Standardprogramm des Systems |

- Alltägliche Dateien (Text, Code, Dokumente, Archive, Bilder, Ton, Video,
  PDFs) öffnen sofort, wenn ihre ersten Bytes zu ihrem Namen passen.
- Es **fragt zuerst** (und bietet den Dateimanager an) bei:
  - Programmen, Skripten, Desktop-Einträgen, Verknüpfungen, ausführbaren Dateien;
  - Links, Pipes, Geräten;
  - Inhalt unter falschem Namen (eine Webseite namens `.png`);
  - allem auf Wechsel- oder Netzwerkmedien;
  - unbekannten Typen (bei denen man sagen kann, dass nicht mehr gefragt wird; *Einstellungen › Öffnen*
    macht das rückgängig).

## Mit axross

[axross](https://github.com/c0decave/axross) ist der Dateimanager, zu dem diese Stadt
gehört. Mit **axross 0.15.186 oder neuer**:

| Was | Wie | Braucht |
|---|---|---|
| Andere Systeme als Inseln | der MCP-Server von axross listet seine Backends und gespeicherten Verbindungen; Teleport (T) öffnet sie (schreibgeschützt, kein Geheimnis verlangt oder gespeichert) | den MCP-Server |
| *In axross öffnen* (O) | `axross -- PATH`; für ein System `axross --profile=NAME -- PATH` | axross 0.15.186+ im PATH |
| Ein System entsperren | `axross --connection-manager=NAME` öffnet den Verbindungsmanager, in dem das Passwort gespeichert ist | axross 0.15.186+ |

Der MCP-Server wird in dieser Reihenfolge gefunden (nie über eine Shell):

1. der Befehl in *Einstellungen › Server-Befehl*;
2. `axross-headless-mcp` im PATH (`pip install axross-headless-mcp`);
3. `axross --mcp-server` (axross selbst);
4. `uvx --offline axross-headless-mcp` (ein Paket, das uv schon hat; die Einstellungen
   können uv es holen lassen).

- *Quellen* sagt, was gefunden wurde: das Programm axross und ob es Pfade
  öffnet, den Namen, die Version, die Werkzeugzahl und den Befehl des Servers - oder wie man es
  installiert.
- Ein Server, der endet, wird neu gestartet (nach 2, 4, 8 ... s) und die offenen
  Systeme öffnen sich wieder auf ihren Inseln.
- Einer, der innerhalb einer Minute nach seinem Start immer wieder endet, wird nach fünf
  Versuchen aufgegeben (*erneut versuchen* in den Quellen).
