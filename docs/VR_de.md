[English](VR.md) · **Deutsch** · [Polski](VR_pl.md) · [Español](VR_es.md)

# VR

Zurück zum [ausführlichen README](README-full_de.md#vr). Anleitung auf Deutsch:
[VR-LINUX.de.md](VR-LINUX.de.md).

*Eine Vorschau seit 0.2.0, nur Linux.* `axross-files-matrix --vr` zeigt das
Programm in einem Headset über die OpenXR-Runtime des Desktops - reines Khronos-
OpenXR, kein Hersteller-SDK, keine Engine.

- **Besorgen**: die Datei `...-linux-x86_64-vr.tar.gz` des Releases (die anderen Dateien
  haben kein VR; der Updater holt den Build des Fensters), oder mit dem
  Feature `vr` bauen (standardmäßig aus).
- **Stand: noch nicht auf einem echten Headset gelaufen.** Getestet headless und auf dem
  simulierten Headset von Monado in der CI, auf einem Software-Renderer (lavapipe). Headsets,
  Runtimes und Controller unten sind das, wofür es geschrieben ist, nicht erprobt.
  Windows ungetestet; macOS hat keine Runtime.
- **Bevor du es aufsetzt**:
  - Epilepsie oder Unwohlsein - nimm es ab (der Blitzschutz ist kein Versprechen für
    jedes Auge und jedes Headset);
  - Reisekrankheit: fang im Sitzen an, mit Teleports und Schnelldrehungen (den
    Standards), hör beim ersten Unwohlsein auf;
  - räume die Spielfläche frei und richte die Begrenzung der Runtime ein.

```sh
cargo build --release --features vr
axross-files-matrix --vr                # what the window shows
axross-files-matrix --vr ~/src          # these folders alone
axross-files-matrix --vr --demo         # a made-up city: nothing of this machine's read
axross-files-matrix --vr --seated       # a standing player's height, seated
axross-files-matrix --vr --axross       # axross's remote systems too (kept once asked)
axross-files-matrix --vr --full-detail  # the runtime's full picture size, 4 samples a pixel
```

## Das Panel

Das Headset treibt den Kern des Fensters an und hat, was das Fenster hat: jede
Insel, den Lauf-Cache, Suche, Inspektor, Betrachter, Teleport, Quellen,
Einstellungen, Legende, gespeicherte Orte. Das Panel (linke Menütaste) hat diese Tabs,
bedient mit dem Trigger:

| Tab | Was er tut (die Taste des Fensters) |
|---|---|
| Inseln | jede Insel: Hin (ganz gesehen), Einrahmen (Z); Home; die Welt von oben |
| Teleport | das Teleport-Menü (T), Filter auf der Tastatur des Panels getippt; Orte (1..9, Ctrl+1..9) mit dem Fenster geteilt - einer innerhalb eines entfernten Systems öffnet es |
| Quellen | Liste, einen Ordner hinzufügen (auf der Tastatur des Panels getippt), entfernen, stopp, erneut laufen |
| Inspektor | Hierher teleportieren, Insel ansehen, Hier ansehen; Öffnen, Im Dateimanager zeigen, In axross öffnen - **auf dem Desktop des PCs**, mit den Fragen des Fensters zuerst |
| Suche | Namen und Zugriffsbegriffe (`is:setuid`, `is:world-writable`, `owner:root`, ...); nächster und vorheriger Treffer (N) |
| Betrachter | der Betrachter des Fensters |
| Karte | die Welt von oben; der Trigger darauf teleportiert dorthin |
| Legende | die Farblegende (L); ihre Zeilen schalten Höhen (B) und Farben (P) um und suchen Zugriffsbegriffe |
| Einstellungen | die Einstellungen des Fensters, geteilt (Höhen, Farben, Regen, Bloom, Größen, Pseudo-Dateisysteme, weniger Bewegung, ...) |
| Komfort | weiche Bewegung, Vignette, Blinzeln, sitzend oder stehend, Panel folgt, Design, wenig Details, anonyme Namen, die entfernten Systeme von axross, VR verlassen (einmal mehr nachgefragt; beendet das Programm) |

**In VR**: worauf der Zeiger steht, wird am Fuß des Panels gesagt (keine Beschriftungen
über der Stadt); keine Scanlines; das Headset bestimmt die Bildrate; „Weniger
Bewegung“ schaltet weiche Bewegung aus; die Update-Prüfung bleibt die des Fensters.

## Runtimes und Controller

- **Linux-Runtimes**: Monado (Index, Vive, WMR und andere), WiVRn (Quest,
  Pico, gestreamt), SteamVR; eine Quest auch über Steam Link oder ALVR.
- **Windows** (SteamVR, Virtual Desktop, Horizon Link) ungetestet - das Feature
  `vr` wird nur für Linux gebaut.
- Braucht Vulkan (`XR_KHR_vulkan_enable2`); verlangt OpenXR 1.1, nimmt 1.0.
- **Controller**: einfacher Khronos-Controller überall; eigene Bindungen für
  Index, Touch (Quest 2/3/3S/Pro), Pico 4 / Neo 3, WMR / HP Reverb G2, Vive
  Wand (Herstellerprofile nur, wo die Runtime die Erweiterung hat).

| Aktion | Steuerung |
|---|---|
| Zeigen und wählen | Trigger |
| Einen Teleport zielen | rechter Stick nach vorn (loslassen: dorthin) |
| Schnelldrehung 45° | links/rechts am Stick |
| Panel | die linke Menütaste (Index: links B) |
| Dorthin teleportieren, wohin die rechte Hand zeigt | A rechts (Index, Touch, Pico, HP), Klick auf das rechte Trackpad (WMR), rechte Menütaste (Vive Wand, einfacher Controller - der keinen Stick hat: Schnelldrehungen vom Panel aus) |

## Komfort und Detail

- Teleport und Schnelldrehungen standardmäßig; weicher Flug und weiche Drehungen im Panel,
  mit einer Vignette.
- Sitzend hebt den Kopf um 0,45 m (über Teleports hinweg behalten; eine Runtime ohne
  Boden setzt den Kopf auf 1,6 m, und sitzend hebt nichts).
- Das Panel bleibt, wo es ist; „Das Panel folgt mir“ lässt es zurückgleiten, „Das Panel
  hierher holen“ einmal.
- Höchstens zwei Schnitte pro Sekunde für Teleports, Schnelldrehungen und Hin; höchstens zwei pro
  Sekunde für Änderungen von Höhen, Farben oder Design (vier zusammen, innerhalb
  der Regel gemessen). Suchsäulen ändern sich höchstens zweimal pro Sekunde. Kein Warp
  in VR.
- **Detail**: standardmäßig niedriges Detail (ein Sample pro Pixel, günstigere Schattierung,
  Augenbilder in jede Richtung um ein Fünftel kleiner als empfohlen); `--full-detail`
  oder der Komfort-Tab für volles.

## Blitzsicherheit in VR

- **Designs**: Matrix, Datastream, Lightgrid (Komfort-Tab, geteilt), jedes
  gemessen bei 72, 90 und 120 Hz, Blitzschutz aus und an, volles und niedriges Detail; der
  Blitzschutz selbst bei 72, 80, 90, 120, 144 Hz geprüft; Designs nicht bei 80
  oder 144 Hz gemessen ([FLASH_SAFETY_de.md](FLASH_SAFETY_de.md#in-vr), „In VR nicht behauptet“).
- **Der Schub des weichen Fluges braucht die Vignette**: ohne sie bleibt der Flug bei
  12 m/s; beschleunigt (48 m/s) bestehen die Ränder der Ansicht die Blitzregel nur,
  wenn vignettiert wird.
- **Keine Lebhafte Bewegung in VR**: in der Ansicht eines Headsets blitzt sie über die Regel hinaus.
- **Der Blitzschutz** misst beide Augen auf 10-Grad-Feldern der Winkel des Kopfes,
  legt auf beide denselben Schleier, unterscheidet eine Kopfdrehung anhand ihrer Pose; alles
  Gezeigte, auch Panels, wird gemessen ([FLASH_SAFETY_de.md](FLASH_SAFETY_de.md#in-vr)).

## Datenschutz in VR

Was dieses Programm garantiert, in VR wie im Fenster:

- **Dateien bleiben auf diesem Rechner - es sei denn, du verlangst axross.**
  - Standardmäßig liest `--vr` nur lokale Ordner und Mounts: kein MCP-Server
    (der der Demo nie), keine Update-Prüfung, kein eigener Socket (Tests lesen
    die VR-Quellen und lassen den Kern wie ein Headset laufen, um das zu belegen).
  - Ein Mount, der selbst im Netzwerk liegt (NFS, SMB, sshfs), ist eine Insel wie
    jede andere - sein Verkehr ist der dieses Dateisystems; Quellen entfernt ihn.
- **Die entfernten Systeme von axross, auf Wunsch**: „Die entfernten Systeme von axross“ im
  Komfort-Tab (oder `--vr --axross`) lässt VR den lokalen MCP-Server von axross nutzen;
  einmal verlangt, wird es behalten, an derselben Stelle wieder ausgeschaltet. Die Update-Prüfung bleibt
  in beiden Fällen aus VR draußen.
- **Die Runtime bekommt die Bilder der Augen und nichts sonst**; die Tastatur des Panels
  gehört dem Programm (nichts Getipptes geht an die Software des Headsets).
- **Öffnen auf dem PC**: Öffnen, Im Dateimanager zeigen und In axross öffnen starten
  ein Programm auf dem Desktop des PCs, nie im Headset, mit den Fragen des Fensters zuerst.
- **Keine Telemetrie-Crate**, bei jedem Feature oder jeder Plattform: `Cargo.lock` wird in der CI an eine
  Sperrliste gehalten (`security/telemetry-denylist.txt`,
  `scripts/no_telemetry.py`), zusätzlich zur Lieferkettenprüfung jeder
  Crate.
- **Kein Hersteller-SDK**: nur der Khronos-OpenXR-Loader (zur Laufzeit gefunden) und
  die Bindings `openxr`; Hersteller-Erweiterungen nur, wo angeboten, nur für
  Controller.
- **Anonyme Namen** (Komfort-Tab) zum Übertragen und Aufnehmen; der Betrachter
  zeigt dann keinen Inhalt.

Was es nicht ändern kann - das Headset und die Runtime sehen, was sie zeigen:

| Headset / Runtime | Was sie sieht oder sendet |
|---|---|
| **Meta Quest** | Horizon OS braucht ein Meta-Konto und sendet immer „essenzielle“ Daten (Geräte- und App-Status, Leistung - einschließlich des Namens der laufenden App oder des streamenden Clients bei WiVRn oder Steam Link); Absturzprotokolle können Hand- und Körperposen enthalten; Aufnahmen, Casting und Meta AI sehen das Display |
| **Horizon Link** am PC | ein Meta-Konto dort; die geschlossene Runtime von Meta bekommt die Bilder |
| **Pico** | braucht ein ByteDance-Konto |
| **SteamVR** | kommt mit der Datensammlung von Steam |
| **Monado** mit einem kabelgebundenen Headset | sendet nichts |

- Am privatesten: WiVRn von Linux aus, dann Steam Link oder ALVR (das Konto von Valve
  und die Datenrichtlinie von SteamVR).
- Ein Streaming-Client oder Headset entscheidet, was mit dem Video geschieht, das es bekommt -
  und die Bilder zeigen deine Dateinamen.
