[English](CITY.md) · **Deutsch** · [Polski](CITY_pl.md) · [Español](CITY_es.md)

# Was du siehst

Zurück zum [ausführlichen README](README-full_de.md#was-du-siehst).

## Die Stadt

- **Inseln**: der Rechner in der Mitte, lokale Mounts im Ring darum,
  die entfernten Backends von axross weiter außen (bläulich); Strahlen von einem Datenträger
  des Rechners zu den Inseln darauf.
- **Gebäude**: Farbe nach Typ (hier die von Matrix; jedes Design hat seine eigene):
  - Quellcode hellgrün, Dokumente blass, Bilder petrol, Video limettengrün,
    Audio mintgrün, Archive golden, Programme tiefgrün, Daten blau,
    Konfiguration weichgrün;
  - kürzlich geänderte Dateien leuchten und haben mehr erleuchtete Fenster.
- **Blöcke**: ein ferner Bezirk als ein Block in der Farbe dessen, was ihn am meisten
  füllt, so hoch wie das 90. Perzentil seiner Gebäude, seine höchsten stehen noch als Türme;
  in der Ferne wird die Stadt etwas höher gezeichnet.
- **Umrisse**: gestrichelt - ein Ordner, der noch nicht gelesen ist; bernsteinfarben - ein Ordner, der
  nicht gelesen werden konnte. Die Legende (L) sagt das alles.
- **Größen**: nach dem Platz, den eine Datei auf dem Datenträger belegt (eine dünn besetzte 4-GB-Datei ist klein),
  jede Datei mit einer Mindestgrundfläche; eine Einstellung bemisst nach der Länge.

## Designs

*Einstellungen › Design* schaltet live um: altes und neues Design werden über 1,2 s gemischt (nie
ein Schnitt), eine Änderung nach der anderen.

| Design | Aussehen | Flüge |
|---|---|---|
| **Matrix** (Standard) | grüne Glastürme, erleuchtete Fenster, Code, der an den höchsten herunterläuft, digitaler Regen, Scanlines | hinauf, quer, hinunter |
| **Datastream** - Stil von *Hackers* (1995) | dunkelblaue Glastürme mit Zeilen aus leuchtendem Text in der Farbe ihres Typs; langsame Lichtströme, die durch den Text aufsteigen; tiefer blauschwarzer Raum | gekrümmte Durchflüge, die sich einige Grad neigen |
| **Lightgrid** - Stil von *Tron* | dunkle matte Blöcke, nachgezeichnet von scharfen Lichtlinien (Kanten, ein Band unter der Oberseite, ein Dachrand) in Cyan, Orange und Weiß; glänzender Boden mit leuchtendem Raster; petrolfarbener Dunst; eine Lichtlinie am Horizont | sanfte Kurven mit leichter Neigung |

- Der Text von Datastream ist ein Glyphenmuster, keine Dateinamen (Beschriftungen, Inspektor
  und Suche nennen Dateien wie überall).
- Beide neuen Designs halten die Blitzregel von selbst - Blitzschutz aus - in jedem
  Fenster und jeder Bildwiederholrate, die die Tests messen (höchstens C 1; nichts verschleiert
  bei eingeschaltetem Blitzschutz): [FLASH_SAFETY_de.md](FLASH_SAFETY_de.md#die-designs).
- *Weniger Bewegung* stellt ihre Ströme still und nutzt den klassischen Flug ohne Neigung.
- *Einstellungen › Wenig Details* (schwächere GPUs): ein Sample pro Pixel; das teure
  Detail (Textzeilen, Ströme, Glanz, nachgezeichnete Bänder, feine Raster) als sein
  mittleres Licht gezeichnet.

## Höhen: Skyline, logarithmisch, wahre Größe

**B** (oder die erste Zeile der Legende, oder *Einstellungen › Höhen*); auf der Karte im
Stand wächst die Stadt über eine Sekunde in die neuen Höhen, im Flug sind sie
sofort da.

| Modus | Höhe |
|---|---|
| **Skyline** (Standard) | Quadratwurzel der Größe, etwas Abwechslung, höchstens 3/10 der Insel - zum Durchfliegen, nicht wahr |
| **Logarithmisch** | jede Verzehnfachung dieselbe Stufe, von 1 KB am Boden bis zur größten Datei |
| **Wahre Größe** | linear in Bytes: 10 GB steht 1000-mal so hoch wie 10 MB; die Grundfläche bleibt die der Treemap |

Wahre Größe:

- Ein Maßstab für die ganze Stadt: die größte Datei von allen steht 8/10 der Seite
  der größten Insel hoch.
- **Shift+B**: jede Insel ihr eigener Maßstab (ihre höchste Beschriftung nennt dann den
  Maßstab). `/dev`, `/proc`, `/sys` haben immer ihren eigenen.
- Dateien, die zu klein zum Sehen sind, sind gestrichelte Splitter.
- Die Legende nennt den Maßstab („ein Maßstab für die Stadt: 100 m = 1,2 GB · höchstes 12 GB“); die höchste Datei jeder Insel ist mit ihrer Größe beschriftet.
- Ein ferner Block ist so hoch wie neun von zehn seiner Dateien, seine höchste darauf in
  wahrer Höhe. Aus der Ferne wird nichts angehoben (die fernen Dächer der Skyline schon).

## Farben: nach Typ oder nach Zugriff

**P** (oder die zweite Zeile der Legende, oder *Einstellungen › Farben*) färbt nach
**Zugriff**, wie der Benutzer, der das Programm ausführt, ihn sieht.

- Gelesen aus Modus, Besitzer und Gruppe jedes Eintrags und deinen Gruppen, wie `lstat`
  sie gelesen hat (kein Link verfolgt, keine Datei geöffnet).
- Root zählt nur mit `CAP_DAC_OVERRIDE` / `CAP_DAC_READ_SEARCH` als Root
  (aus `/proc/self/status`); ein Container-Root ohne sie bekommt, was der
  Modus erlaubt.
- Ein Ordner, den der Lauf nicht auflisten konnte, wird als kein Zugriff gezeigt.

| Zeichen | Bedeutung |
|---|---|
| Farbe = wessen | deine grün, die von root blau, die eines Systembenutzers (daemon, `nobody`) petrol, die einer anderen Person violett, unbekannt grau (entfernte Backends) |
| Stärke = was du darfst | lesen und schreiben voll, nur lesen halb, nichts gedimmt mit bernsteinfarbenem Rand (auch in den Typfarben) |
| **Bernstein** | set-user-id oder set-group-id |
| **Blasses Bernstein** | jeder darf es ändern (Sticky-Ordner wie `/tmp` sind nicht markiert) |

- Ein ferner Block nimmt die Klasse, die den größten Teil von ihm deckt.
- Der Inspektor zeigt Besitzer, Gruppe, Modus (`rwsr-xr-x`), „du kannst: lesen, ausführen“ und was auffällt.

Suchwörter (allein oder mit einem Namen; die Legende hat die ersten drei als Schaltflächen):

| Wort | Findet |
|---|---|
| `is:unreadable` | was du nicht lesen kannst (ein Ordner: auflisten und betreten) |
| `is:world-writable` | was jeder ändern darf |
| `is:setuid`, `is:setgid`, `is:setid` | was mit den Rechten seines Besitzers oder seiner Gruppe läuft |
| `is:sticky` | gemeinsame Ordner, in denen nur Besitzer ihre Dateien entfernen |
| `is:readonly`, `is:writable`, `is:exec`, `is:device` | nur lesen, ändern, ausführen; Geräte, Pipes, Sockets |
| `owner:me`, `owner:root`, `owner:system`, `owner:other`, `owner:unknown` | wem es gehört |

Abdeckung:

| Wo | Was gelesen wird |
|---|---|
| Ein schreibgeschützter Mount (ISO, Snapshot, schreibgeschützter Export oder Bind-Mount) | für alle nur lesen |
| Linux und macOS | die Modus-Bits (ACLs nicht gelesen) |
| Windows | das Nur-Lesen-Attribut; ein durch ACL verweigerter Ordner wird als nicht lesbar gezeigt; Besitzer unbekannt |
| Entfernte Backends | unbekannt |

## Die eigenen Bäume des Systems

`/dev`, `/proc` und `/sys`: Inseln eigener Art (indigofarbener Grund, neben
dem Rechner), standardmäßig an (*Einstellungen*: ab dem nächsten Start aus).

| Baum | Gezeigt | Nie |
|---|---|---|
| **/dev** | Geräte vier Ebenen tief; Blockgeräte so groß wie der Datenträger (`/sys/class/block`), Zeichengeräte klein; Pipes und Sockets; ein Strahl von jedem Datenträger zu seinem Eintrag | geöffnet, nicht einmal für eine Vorschau (das Öffnen von `/dev/watchdog` schärft ihn) - nur aufgelistet und mit `lstat` abgefragt |
| **/proc** (nach Speicher) | jeder Prozess ein Gebäude, `name (pid)`, bemessen nach residentem Speicher, im Besitz seines Benutzers; die eigenen Dateien von `/proc` aufgelistet; alle 10 s neu gelesen (nicht, solange etwas davon gewählt ist); Vorschau: Status und Befehlszeile; eine `/proc`-Datei höchstens 16 KB innerhalb von 0,4 s gelesen | `self`, `root`, `cwd`, `exe`, `fd/`, `task/` eines Prozesses verfolgt; `kmsg`, `kcore`, `mem`, `pagemap`, `environ` und Ähnliches gelesen |
| **/sys** | drei Ebenen, Links aufgelistet | Links verfolgt, Dateien gelesen (manche wirken beim Lesen), Vorschauen |

- Öffnen wird für alle drei verweigert; nie wird dort etwas geschrieben (ein harter Schutz).
- macOS zeigt nur `/dev`; Windows keine.
- Der anonyme Modus deckt Prozessnamen ab und schaltet ihre Vorschau aus.
