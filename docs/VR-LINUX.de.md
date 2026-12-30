# files-matrix in VR unter Linux – Kurzanleitung

> **Stand:** Vorschau seit Version 0.2.0 (nur Linux). **Noch nie auf
> einem echten Headset gelaufen:** bisher nur in Tests – ohne Headset und
> auf einem simulierten Headset (Monado) in der CI, beide mit
> Software-Rendering. Gebaut und getestet nur unter Linux (Windows
> ungetestet). Rückmeldungen vom echten Headset sind sehr willkommen.

> **Bevor du das Headset aufsetzt:** Wenn du oder jemand, der zusieht,
> Epilepsie hat oder dir unwohl wird: **Headset sofort absetzen.** Der
> Flash-Schutz (Abschnitt 6) ist kein Versprechen für jedes Auge und jedes
> Headset. VR kann Übelkeit auslösen (Motion Sickness): fang im Sitzen an,
> mit Teleport und Drehen in Schritten (Standard), und hör beim ersten
> Unwohlsein auf. Räum die Spielfläche frei – nichts zum Stolpern oder
> Anstoßen – und richte die Begrenzung (Guardian/Chaperone) der Runtime
> ein.

files-matrix zeigt deine Dateien als Stadt – mit `--vr` im VR-Headset.
Es nutzt nur den offenen Standard **OpenXR** (kein Meta-/Vendor-SDK) und
**schickt nichts ins Netz**: keine Telemetrie, kein Update-Check, die Dateien
bleiben auf deinem Rechner.

---

## 1. Was du brauchst

- Linux mit funktionierendem **Vulkan** (Mesa für AMD/Intel oder der NVIDIA-Treiber).
- Den **OpenXR-Loader** (eine kleine Bibliothek, die das Programm zur Laufzeit lädt).
- Eine **OpenXR-Runtime**, die zu deinem Headset passt (siehe Schritt 3).
- Zum Selberbauen (Schritt 2 B): **Rust 1.95 oder neuer** und einen C-Compiler.

Pakete (die Namen können je nach Version leicht abweichen):

```sh
# Debian / Ubuntu (libopenxr1-monado: Monados Runtime, siehe Schritt 3 B)
sudo apt install build-essential libopenxr-loader1 libopenxr1-monado mesa-vulkan-drivers vulkan-tools

# Fedora
sudo dnf install gcc openxr-libs vulkan-loader mesa-vulkan-drivers vulkan-tools

# Arch
sudo pacman -S base-devel openxr vulkan-icd-loader vulkan-tools
```

Prüfen, ob Vulkan läuft: `vulkaninfo --summary` (zeigt deine Grafikkarte).

Rust installieren oder aktualisieren: <https://rustup.rs>, danach `rustup update`.

---

## 2. Programm holen

### A) Fertig gebaut (empfohlen)

Aus dem [neuesten Release](https://github.com/c0decave/axross-files-matrix/releases/latest)
die Datei `axross-files-matrix-X.Y.Z-linux-x86_64-vr.tar.gz` (die Version
mit VR) und `SHA256SUMS` laden, prüfen und entpacken:

```sh
sha256sum --ignore-missing -c SHA256SUMS
tar xzf axross-files-matrix-*-linux-x86_64-vr.tar.gz
cd axross-files-matrix-*-linux-x86_64-vr
```

Die anderen Dateien des Releases (AppImage, `...-linux-x86_64.tar.gz`)
haben **kein** VR.

### B) Selbst bauen

```sh
git clone -b v0.2.3 https://github.com/c0decave/axross-files-matrix.git
cd axross-files-matrix
cargo build --release --features vr
```

(oder `cargo install axross-files-matrix --features vr`). Das Programm
liegt dann unter `./target/release/axross-files-matrix`.

---

## 3. Runtime für dein Headset einrichten

### A) Meta Quest (und Pico) – empfohlen: **WiVRn**

WiVRn streamt vom Linux-PC ins Headset, **ohne Meta-Software auf dem PC**.
Das ist der datensparsamste Weg zur Quest.

1. **Auf dem PC** WiVRn installieren, am einfachsten per Flatpak:
   `flatpak install flathub io.github.wivrn.wivrn`
2. **Auf der Quest** die WiVRn-App installieren: aus dem Meta Horizon Store
   oder als APK von der WiVRn-GitHub-Seite per `adb install`.
3. PC und Quest ins **gleiche WLAN** bringen (am besten 5 oder 6 GHz).
   Alternativ geht es per USB-Kabel.
4. Den WiVRn-Server am PC starten und WiVRn als **aktive OpenXR-Runtime**
   setzen. Das bietet WiVRn selbst an.
5. In der Quest die WiVRn-App öffnen und mit dem PC verbinden.

### B) Kabel-Headsets (Valve Index, HTC Vive, WMR, …) – **Monado**

Monado ist eine freie OpenXR-Runtime und sendet nichts ins Netz.
Installiere sie über deine Distribution (Debian/Ubuntu: `libopenxr1-monado`
und `monado-service`; anderswo meist `monado`) und starte sie:

```sh
monado-service
```

### C) SteamVR

In SteamVR: *Einstellungen → Entwickler → „SteamVR als OpenXR-Runtime
festlegen“*. Danach geht auch eine Quest über **Steam Link** oder **ALVR**.
Bedenke aber, dass hier Valves Datenschutzregeln gelten.

**Welche Runtime ist aktiv?**

```sh
cat ~/.config/openxr/1/active_runtime.json  ||  cat /etc/xdg/openxr/1/active_runtime.json
```

Für einen einzelnen Start kannst du die Runtime auch gezielt wählen:

```sh
XR_RUNTIME_JSON=/pfad/zur/runtime.json ./axross-files-matrix --vr
```

---

## 4. Starten

Erst die Runtime starten (Schritt 3), das Headset aufsetzen, dann (im entpackten Ordner; selbst gebaut: `./target/release/axross-files-matrix` statt `./axross-files-matrix`):

```sh
./axross-files-matrix --vr --demo      # erst mal eine ausgedachte Stadt (liest nichts von deinem Rechner)
./axross-files-matrix --vr             # deine Laufwerke und Ordner wie im Fenster
./axross-files-matrix --vr ~/Projekte  # nur diese Ordner
./axross-files-matrix --vr --seated    # im Sitzen (Blickhöhe wie im Stehen)
./axross-files-matrix --vr --full-detail  # volle Auflösung (braucht eine stärkere GPU)
./axross-files-matrix --vr --axross       # auch axross' entfernte Systeme (siehe Abschnitt 6)
```

**Tipp:** Fang mit `--demo` an. So siehst du, ob alles läuft, ohne dass
eigene Dateinamen im Headset (oder in einem Stream) auftauchen.

---

## 5. Bedienung

| Was | Wie |
|---|---|
| Zeigen / auswählen | **Trigger** |
| Teleportieren | **rechten Stick nach vorn** drücken, zielen, loslassen |
| Drehen (45°-Schritte) | rechten Stick **links/rechts** |
| Menü-Panel ein/aus | **Menütaste am linken Controller** (Index: linkes **B**) |
| Dorthin teleportieren, wohin die rechte Hand zeigt | **A** rechts (Index, Touch, Pico, HP); Klick aufs rechte **Trackpad** (WMR); rechte **Menütaste** (Vive-Controller – dort ist das Trackpad der Stick – und Khronos' einfacher Controller ohne Stick: Drehen dann über das Panel) |

Im Panel findest du alles, was das Fenster auch hat. Alle Tabs bedienst
du mit dem Trigger, auf jedem unterstützten Controller:

| Tab | Was er kann (Taste im Fenster) |
|---|---|
| **Inseln** | jede Insel: „Go“ (ganz ansehen), „Frame“ (Z); „Home“ (Startansicht); „Die Welt von oben“ |
| **Teleport** | das Teleport-Menü des Fensters (T): Systeme, Inseln, Bezirke, Spots, Treffer; der Filter wird mit der Panel-Tastatur getippt. Spots 1–9 speichern und anspringen, gemeinsam mit dem Fenster. Ein Spot in einem entfernten System öffnet es. |
| **Quellen** | Ordner auflisten, hinzufügen (Pfad mit der Panel-Tastatur), entfernen, anhalten, neu einlesen |
| **Inspektor** | „Hierher teleportieren“, „Insel ansehen“, „Hier ansehen“; **auf dem PC-Desktop**: Öffnen, im Dateimanager zeigen, in axross öffnen – mit denselben Rückfragen wie im Fenster |
| **Suche** | Namen und die Zugriffsbegriffe (`is:setuid`, `is:world-writable`, `owner:root` …); nächster/voriger Treffer (N) |
| **Viewer** | zeigt Dateiinhalte an |
| **Karte** | die Welt von oben; mit dem Trigger zeigen = dorthin teleportieren |
| **Legende** | die Farblegende (L); ihre Zeilen schalten Höhen (B) und Farben (P) um und suchen nach Zugriffsbegriffen |
| **Einstellungen** | die Einstellungen des Fensters (gemeinsam): Höhen (Skyline, logarithmisch, wahre Größe; jede Insel eigener Maßstab), Farben nach Typ oder Zugriff, Regen, Bloom, Größe auf der Platte oder Länge, Pseudo-Dateisysteme, Bewegung reduzieren … |
| **Comfort** | weicher Flug/Drehen, Vignette, Blinzeln, Sitzen/Stehen, Panel folgt dir, Design (Matrix, Datastream, Lightgrid), Detailstufe, **Anonyme Namen**, axross' entfernte Systeme, VR verlassen |

Worauf der Zeiger gerade zeigt, steht unten im Panel. In VR gibt es keine
Scanlines, die Bildrate gibt das Headset vor, und die Update-Prüfung bleibt
im Fenster.

---

## 6. Komfort und Sicherheit

- **Standard:** Teleport und Drehen in Schritten. Das ist angenehm für den Magen.
  Weicher Flug lässt sich im Panel einschalten, am besten mit Vignette.
- **Lichtempfindlichkeit:** Ein **Flash-Schutz** misst beide Augen und
  dämpft schnelle Hell/Dunkel-Wechsel. Kann er ein Bild nicht messen
  (überlastet oder ausgefallen), verschleiert er das ganze Bild, sagt es
  und beendet VR. Gemessen ist er nur in Tests mit Software-Rendering,
  nicht auf einem echten Headset. **Wenn du oder jemand, der zusieht,
  Epilepsie hat oder dir unwohl wird: Headset absetzen.**
- **Übelkeit (Motion Sickness):** im Sitzen anfangen, Teleport und
  Drehen in Schritten lassen, Pausen machen, beim ersten Unwohlsein
  aufhören. Weicher Flug erst später, und dann mit Vignette.
- **Spielfläche:** frei räumen, die Begrenzung der Runtime einrichten,
  Kabel aus dem Weg.
- **Sitzen** (`--seated` oder Comfort-Tab) hebt den Blick um 0,45 m – wie
  im Stehen –, auch nach jedem Teleport. Kennt die Runtime keinen Boden,
  steht der Kopf schon auf 1,6 m, und Sitzen hebt nichts.
- **Anonyme Namen** (Comfort-Tab) ersetzen alle angezeigten Namen. Das ist praktisch
  fürs Streamen oder Aufnehmen.
- **Vivid Motion gibt es in VR nicht:** im Headset gemessen blitzt es über
  die Grenze hinaus. Die Einstellung des Fensters bleibt beim Fenster.
- **Boost beim weichen Flug nur mit Vignette:** ohne Vignette bleibt der Flug
  bei 12 m/s.
- **Höhen wechseln in VR sofort** – über die Legende wie über den
  Einstellungen-Tab (im Fenster wachsen die Gebäude über eine Sekunde –
  direkt neben dir würde das flackern).
- **Datenschutz:** files-matrix selbst sendet nichts. Die Runtime bekommt nur
  die Bilder. „Nichts ins Netz“ heißt: kein Socket dieses Programms. Ein
  Laufwerk, das selbst im Netz liegt (NFS, SMB, sshfs), ist eine Insel wie
  jede andere; es zu lesen ist Netzverkehr dieses Dateisystems. Unter
  „Quellen“ lässt es sich entfernen.
- **axross' entfernte Systeme (Opt-in):** Im Comfort-Tab „axross's remote
  systems“ (oder `--vr --axross`) redet VR mit axross' lokalem MCP-Server,
  der deine entfernten Systeme übers Netz erreicht – wie im Fenster.
  Standardmäßig aus; einmal eingeschaltet bleibt es an, bis du es im selben
  Tab wieder ausschaltest. Die Runtime bekommt auch dann nur die Bilder.
- **Öffnen auf dem PC:** „Öffnen“, „Im Dateimanager zeigen“ und „In axross
  öffnen“ starten ein Programm auf dem Desktop des PCs, nicht im Headset –
  zum Ansehen das Headset abnehmen. Was Headset oder Streaming-Software (Meta, Steam, Pico) damit
  machen, liegt bei diesen. Am privatesten sind **WiVRn** (Quest) oder **Monado**
  (Kabel-Headset).

---

## 7. Wenn es nicht klappt

| Problem | Lösung |
|---|---|
| Fehler wie „OpenXR loader not found“ | OpenXR-Loader installieren (Schritt 1) |
| „no runtime“ / keine Runtime gefunden | Runtime starten und als aktiv setzen (Schritt 3), oder `XR_RUNTIME_JSON` angeben |
| Runtime ohne Vulkan-Unterstützung | Die Runtime muss `XR_KHR_vulkan_enable2` können. WiVRn, Monado und SteamVR können das. |
| Ruckelt | Ohne `--full-detail` starten. Im Comfort-Tab eine niedrigere Detailstufe wählen. |
| Bild bleibt schwarz | `vulkaninfo --summary` prüfen. Bei NVIDIA muss der proprietäre Treiber laufen. |

Mehr Details stehen in der [vollständigen README](README-full_de.md#vr) im Abschnitt **„VR“**, in [VR_de.md](VR_de.md) und in [FLASH_SAFETY_de.md](FLASH_SAFETY_de.md).
