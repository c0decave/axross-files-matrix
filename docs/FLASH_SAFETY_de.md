[English](FLASH_SAFETY.md) · **Deutsch** · [Polski](FLASH_SAFETY_pl.md) · [Español](FLASH_SAFETY_es.md)

# Lichtempfindlichkeit

Zurück zum [README](../README_de.md).

Die Stadt bewegt sich: der digitale Regen fällt, die Kamera fliegt, der Teleport
verzerrt das Bild, Suchtreffer atmen langsam. Hier steht, was getan wird, damit das Bild nicht
blitzt, und was nicht behauptet wird:

## Im Entwurf

- **Keine harten Schnitte des ganzen Bildes.** Flüge beschleunigen und bremsen weich; der
  Teleport geschieht höchstens zweimal pro Sekunde, sein Warp ist ein kurzer Streifen und eine kleine
  Weitung der Ansicht, kein Weißblitz.
- **Langsames Licht.** Die Prozessortürme folgen der Last, über eine Sekunde geglättet;
  das Leuchten des gewählten Gebäudes atmet mit 0,4 Hz, die Suchsäulen mit
  0,3 Hz, beide weit innerhalb der Regel; die Glyphen des Regens wechseln zelle für
  Zelle, alle ein bis zwei Sekunden.
- **Kein gesättigtes Rot.** Keine Gebäudefarbe ist gesättigtes Rot (ein Test prüft
  das Thema); Ordner, die nicht gelesen werden können, sind bernsteinfarben.
- **Statische Scanlines.** Sie bewegen sich nie und flimmern nie.
- **Ruhig, wo etwas vorbeizieht, bei jeder Bildrate.** Ein Detail, das sich alle
  paar Pixel wiederholt - beleuchtete Fenster, die Sprenkel ferner Wände und Dächer, der
  Code auf den Türmen, das Leuchten der Kanten, die Suchsäulen, die Glyphen des Regens bei einer
  Drehung - lässt jedes Pixel, über das es zieht, so oft blitzen, wie es
  darüberzieht: seine Geschwindigkeit auf dem Bildschirm in Pixeln pro Sekunde geteilt durch seine Größe in
  Pixeln. Der Shader der Stadt rechnet das für jeden Punkt aus (aus der
  Geschwindigkeit des Auges und der Drehung der Ansicht, in jeder Flugrichtung - auch
  geradeaus, wo das Bild aus dem angeflogenen Punkt herauswächst)
  und lässt das Detail ab anderthalb Durchgängen pro Sekunde seinem mittleren Licht weichen, ganz ab dreieinhalb
  (sieben Übergänge: mehr als die sechs der Regel). Nahe große Flächen behalten ihr Detail; eine dichte Stadt unter einem
  schnellen Flug oder einem Sturzflug behält ihre Farben und ihr mittleres Licht, nicht ihr
  Funkeln. Das wird in Pixeln pro Sekunde gemessen, gilt also gleich bei
  60, 120 oder 240 Bildern pro Sekunde - ein Display zeigt bei jeder Auffrischung, was auf dem Bildschirm
  steht, und feines Detail, das mit 30 Bildern pro
  Sekunde vorbeizieht, wird zu grob abgetastet, um zu zeigen, was ein 60-Hz-Bildschirm zeigt. Die
  Bewegung der Ansicht wird beim Beginn innerhalb weniger Bilder erfasst (die Beruhigung
  ist schon in den ersten Bildern eines Sturzflugs oder einer Drehung da) und über
  eine halbe Sekunde wieder losgelassen. Und solange die Ansicht sich bewegt (eine Drehung mit Q oder E, ein Flug
  an nahen Dingen vorbei, das Mausrad - nicht ein langsames Treiben), wird das gezeigte Bild
  mit seinem eigenen langsamen Mittel überblendet (einer Drittelsekunde; von
  null bis 55 %, je stärker die Bewegung wird - bei einer Drehung ist die Überblendung dort nach wenigen
  Bildern da, bei einer Fahrt wird sie weich eingeblendet, beide eine halbe Sekunde gehalten, bevor sie
  loslassen, damit eine Pause oder eine Gegendrehung das Bild nicht zwischen scharf
  und überblendet pumpen lässt): die großen Formen - die Flächen und Umrisse der Türme
  vor dem Himmel - überstreichen jedes Pixel weniger scharf, ein
  wenig wie Bewegungsunschärfe. Ohne sie überstrich eine Drehung bei 120 Bildern pro Sekunde
  in 40 ms ein Viertel eines Feldes, elfmal pro Sekunde laut Messgerät; mit
  ihr keinmal. Q und
  E drehen 45° pro Sekunde (80° mit Shift). Flüge enden mit Abstand zu den Türmen und
  beschleunigen und bremsen weich; der Zoom der Umlaufbahn hält über einem Dach an und geht höchstens auf das Doppelte der Nähe oder
  Ferne pro Sekunde, wie heftig das Rad auch gedreht wird (ein gleichmäßiger Zoom, nicht die
  Stadt, die Raste für Raste springt; die Rasten setzen sein Ziel höchstens eine halbe Sekunde
  Zoom voraus - ein frei gedrehtes Rad, Hunderte Rasten pro Sekunde,
  zoomt wie ein gleichmäßiges und hält bald nach ihm an); die Tour der Demo
  fliegt langsamer, als es „Weniger Bewegung“ tut, ein Flug zu je einem Suchtreffer.
  Leuchtende Umrisse, die öfter als dreieinhalbmal in der Sekunde
  vorbeiziehen, werden gar nicht gezeichnet; ihr Licht bleibt als schwacher
  Ton der Fläche. Bis 0.2.2 blieb ein Siebtel jeder Linie, hell genug zum
  Blitzen: eine Drehung dicht an einer Reihe hoher, eng stehender Türme
  vorbei las an einer Stelle C 4 - 6 und in einem Test mit zufälliger
  Eingabe C 8 (die Regel erlaubt sechs). Der Blitzschutz kann das nicht
  fangen - seine Zellen behalten ihr Mittel, während ein solcher Kamm aus
  Linien durch sie zieht - also darf die Stadt ihn nicht zeichnen.
- **Das Fenster, wie ein 60-Hz-Display es zeigt, bei jeder Bildwiederholrate.** Jedes
  gezeigte Bild - das ganze Fenster: die Stadt und alles, was egui darüber und daneben zeichnet, Text, Hervorhebungen, das Suchfeld, der Inspektor
  - wird mit dem zuletzt gezeigten überblendet, mit dem Anteil des Bildes an einer
  sechzigstel Sekunde (ganz bei 60 Hz oder langsamer, die Hälfte bei 120, ein
  Viertel bei 240; ein stehendes Bild wird gezeigt, wie es ist; ein Schnitt beginnt neu;
  „Lebhafte Bewegung“ behält die scharfen Bilder): feines Detail, das vorbeigefegt wird - beleuchtete
  Fenster und Kanten unter einem Zoom - wird zu dem hin beruhigt, was ein 60-Hz-Display
  zeigt. Es wird beruhigt, nicht entfernt: ein Bild, das sich mit jedem
  Bild ändert, schwingt bei 120 Hz noch um ein Drittel seines Kontrasts und bei 75 Hz um zwei
  Drittel - der Blitzschutz beobachtet dafür das gezeigte Bild (siehe
  Der Blitzschutz). Die Überblendung ist exponentiell, kein Fenster von einer
  sechzigstel Sekunde: eine Änderung zeigt nach einer
  sechzigstel Sekunde noch eine Spur dessen, was davor war - etwa ein Drittel bei 240 Hz (32 %), ein Viertel bei
  120 - ein Zehntel nach einer dreißigstel Sekunde (10 %, 6 %) und nichts mehr zu sehen nach einer
  zwanzigstel (3 %, 2 %; die Zeitkonstante beträgt 14,5 ms bei 240 Hz, 12 ms bei
  120).
  Auf einem 240-Hz-Bildschirm ist eine Änderung des Fensters nach etwa 33 ms zu neun Zehnteln vollständig,
  wo ein 60-Hz-Bildschirm sie in seinem einen Bild zeigt:
  eine schwache Schleppe, der Preis dafür, dass nichts schneller als mit 60 Hz flimmert. Review 9 fand das mit 240
  Rasten pro Sekunde gedrehte Rad bei 240 Hz im Halbbildschirm-Fenster mit C 11
  (C 0 bei 60 Hz: so schnelles Flimmern wird bei 60 Hz nicht gezeigt) - die
  16-Pixel-Zellen des Blitzschutzes mitteln es weg, es wurde also nie verschleiert; jetzt C 0.
- **Änderungen des Aussehens auf der Karte überblendet, im Flug sofort.** Die
  Höhen (Skyline, logarithmisch, wahre Größe) und die Farben (nach Typ,
  nach Zugriff) wechseln auf der Karte (Orbit) im Stand über 1,2 s, Höhen
  und Farben überblendet, und höchstens zweimal in der Sekunde: ein
  gehaltenes B oder P wartet, bis es an der Reihe ist (ein Test drückt P
  alle 0,15 s und hält das ungeschützte Bild an den Messer). Im freien
  Flug, solange sich die Sicht bewegt, und im Headset sind neue Höhen sofort
  da, eine einzige Änderung des Bildes (neue Farben allein werden weiter
  überblendet), und ein laufendes Wachsen endet sofort, wenn die Sicht sich
  zu bewegen beginnt:
  Gebäude, die während des Fluges neben dem Auge wachsen, ziehen ihre
  leuchtenden Kanten viele Male in der Sekunde durch die Sicht (bis Version
  0.2.2 las ein solcher Flug C 17 - die Regel erlaubt sechs -, und der
  Blitzschutz sah so feine Linien nicht).
- **Kein Aufpoppen.** Ein ferner Bezirk, der sich in seine Gebäude öffnet oder
  zu einem Block schließt, tut das über eine Drittelsekunde: der Block
  sinkt in seinen Boden, während die Gebäude aus seiner Oberseite wachsen, in seiner
  Farbe und seinem Licht, zu ihren eigenen - nichts erscheint oder verschwindet
  auf einmal; weit oben muss ein Bezirk ein Viertel über seine Schwelle hinaus sein,
  bevor er sich ändert.
- **Der Betrachter wird bewacht wie die Stadt.** Was egui über die
  Stadt zeichnet - das Panel des Betrachters und seine Linie, die Namen - wird vom
  Renderer der Stadt in ein eigenes Bild gezeichnet und vor der Messung durch den Blitzschutz über die Szene gelegt
  (`src/app/overlay.rs`): der Blitzschutz
  misst, mittelt und verschleiert das Panel wie die Türme. Sein
  Inhalt steht still (es wird kein Video und kein animiertes Bild abgespielt). Eine neue
  Datei wird höchstens zweimal pro Sekunde gezeigt und blendet über 0,3 s ein, sodass
  das Öffnen schwarzer und weißer Bilder hintereinander, so schnell die Tasten
  gehen, innerhalb der Regel bleibt (ein Test tut das zehnmal pro Sekunde: 3
  Übergänge in einer Sekunde; 10 ohne die Begrenzung). Ein Scrollen oder eine Seite per
  Tasten oder Schaltflächen wird höchstens alle halbe Sekunde gezeigt - die Wiederholungen einer gehaltenen
  Taste summieren sich - und über 0,3 s überblendet: ein Muster, das
  mit jedem Sprung umschlägt (wenn eine Hälfte des Panels heller wird, während die andere dunkler wird,
  zählt das als zwei Übergänge), schlägt höchstens zweimal pro Sekunde um. Review 8 fand,
  dass eine Datei mit Streifen (eine Zeile aus Blöcken, eine leere Zeile), mit
  gehaltener Pfeiltaste gescrollt, 30 Übergänge pro Sekunde las: das Panel wurde damals
  nach dem Blitzschutz gezeichnet, und jede Tastenwiederholung bewegte es um eine Zeile.
  `tests/viewer_flash.rs` hält gehaltene Tasten auf Streifen aus Text, Markdown, einem
  Hexdump, PDF-Seiten und SQLite-Tabellen sowie das Rad am Messgerät:
  Streifen mit gehaltener Pfeil-nach-unten-Taste bei 30 und 20 Tastendrücken pro Sekunde lesen C 5 und
  3, Bänder mit Bild-ab bei 30 und 15 C 2 und 4 (Review 8: 30, 20, 22
  und 11), Markdown C 5, der Hexdump C 0, das Rad auf den Streifen C 1
  (der Blitzschutz verschleiert es), die Streifen bei 240 Bildern pro Sekunde C 1; PDF-Seiten
  und Tabellen, gehalten oder je einmal pro halbe Sekunde umgeblättert, C 0 (ihre dichten Seiten
  füllen nur einen kleinen Teil des Panels - eine schwache Prüfung). Jede Verteidigung allein hält auch
  die schlimmsten zwei: der Blitzschutz mit dem Sprung jeder Taste auf einmal gezeigt C 3
  (verschleiert), die Abstände und ihre Überblendung bei ausgeschaltetem Blitzschutz C 4 und 2.
  Prosa, mit dem Rad oder Bild-ab gescrollt, wird nie verschleiert.
- **Das ganze Fenster ist ein bewachtes Bild.** Das Bild der Stadt deckt
  das ganze Fenster, die Stadt an ihrem Platz; alles, was egui zeichnet - die
  Leisten, der Inspektor, das Panel des Betrachters, die Namen, Hilfe, Einstellungen,
  Quellen, die Dialoge, Menüs, Tooltips und Hinweise - wird egui in
  seiner eigenen Reihenfolge entnommen und vom Renderer der Stadt darüber gezeichnet, und der Blitzschutz
  misst, mittelt und verschleiert dieses Bild: kein Teil des Fensters wird
  nach dem Blitzschutz gezeichnet (Review 9 fand die Vorschau des Inspektors und das
  Hilfefenster außerhalb davon: N, durch weiße Seiten gehalten, las C 40, ein gehaltenes H
  C 20). Zusätzlich zum Blitzschutz wird, was das Fenster als Ganzes ändert,
  getaktet und überblendet, bevor der Blitzschutz eingreifen muss, auf einer Uhr für alle: ein
  Fenster oder eine Ansicht geöffnet oder geschlossen - per Taste, Klick auf die Leiste, die
  eigene Schließen-Schaltfläche oder Esc (die eigenen Schaltflächen Schließen und Abbrechen des Betrachters und
  Hier ansehen des Inspektors wirken sofort, überblendet: das Öffnen wird
  von der eigenen halben Sekunde des Betrachters getaktet; Review 11 las C 0 für beide, mit
  7,5 Klicks pro Sekunde geklickt) - die Vorschau des Inspektors getauscht (die letzte
  bleibt, bis die nächste bereit ist), die Seite des Betrachters umgeblättert oder sein
  Panel auf die andere Seite bewegt - jedes blendet über 0,3 s über, und
  das nächste kommt frühestens eine halbe Sekunde nach dem letzten, was es auch
  ist, sodass sie zusammen das Fenster höchstens zweimal pro Sekunde ändern (jedes
  auf seiner eigenen Uhr könnten sie vier erreichen; die zufällige Eingabe von Review 9 las
  C 4). Zwei Änderungen werden nicht getaktet, nur überblendet, jeweils von dem aus, was
  gezeigt wird: der anonyme Modus (F9: Namen zu verbergen wartet nie) und die Wahl
  eines Gebäudes (ein Klick wählt sofort; die Vorschau, die er bringt, wartet, bis sie dran
  ist). Eine gehaltene Taste öffnet oder schließt kein Fenster mehr als einmal (nur N
  und Enter, der nächste Suchtreffer, gehen mit der Wiederholung einer Taste weiter); ein
  Fenster, das vor seiner Zeit geöffnet oder geschlossen werden soll, wartet darauf als der
  gewünschte Zustand, nie als Umschalter - wird das Gegenteil verlangt, wartet nichts, und Esc nimmt
  ein Fenster zurück, das geöffnet werden sollte, bevor es sich öffnet (Review 10: ein eingereihtes H öffnete
  die Hilfe nach Esc wieder). Bei einem
  Bild, dessen neues Bild egui noch nicht zu einer Textur gemacht hat, bleibt die Zeichnung des letzten
  Bildes ein Bild länger stehen (höchstens drei: eine Textur, die
  nie kommt, lässt ihr Bild weg, das Fenster friert nie auf einem
  alten Bild ein) - egui zeichnet es nie selbst,
  was das neue Bild sofort zeigte und es dann aus dem
  Nichts einblendete (weiße und schwarze Vorschauen lasen so C 6; jetzt C 2).
  `tests/flash_ui.rs` hält N, durch weiße Scans gehalten, und ein gehaltenes H bei
  60, 120 und 240 Bildern pro Sekunde in den drei Fenstern am Messgerät, und
  zufällige Eingabe - getippte und gehaltene Tasten, das gedrehte Rad, Klicks - bei 60
  und 240 Bildern pro Sekunde auf höchstens C 3 (jedes Bild wartet auf eine
  Vorschau oder Ansicht, die gerade gelesen wird, die Messung des Blitzschutzes kommt genau ein Bild
  später und der Detailgrad folgt einer festen Bildzeit, sodass dieselbe
  Eingabe auf jeder Maschine gleich liest: vor Review 10 verschob ein Lesen im Hintergrund, das ein Bild früher oder später eintraf, es zwischen 2 und 4).
- **Die Designs halten die Regel von selbst** (siehe [Die
  Designs](#die-designs)): der Text von Datastream, seine Ströme und die
  Neonlinien von Lightgrid sind so gezeichnet, dass das Bild bei ausgeschaltetem
  Blitzschutz innerhalb der Regel bleibt.
- **Weniger Bewegung** (Einstellungen) stoppt den Regen, den Code auf den Türmen und
  den Warp und verlangsamt die Flüge; in Datastream stellt es die Ströme
  und die Glyphen still, und jedes Design fliegt dann den klassischen Flug, ohne Schräglage.
  Die Tour der Demo fliegt auch in diesem langsameren Tempo, ohne den Warp.

## Der Blitzschutz

Wie bei axross-amp, an der Ausgabe (`src/flash.rs`, `src/render/post.wgsl`):

- Das gezeigte Bild wird auf der GPU gemessen, auf einem Raster aus Zellen von 16 x
  16 Pixeln in jedem Fenster (80 x 50 bei 1280 x 800, 40 x 27 beim kleinsten
  Fenster, 640 x 420; ab 2560 x 1600 wachsen die Zellen): die mittlere
  relative Luminanz jeder Zelle über ihre Pixel und der Wert für gesättigtes Rot (Definitionen
  nach WCAG), zwei Bilder später zurückgelesen. Oberhalb von 60 Hz
  beurteilt der Blitzschutz zwei Bilder und verschleiert nach dem schlechteren: das Bild vor der 60-Hz-
  Überblendung (die Überblendung exakt rückgängig gemacht, Pixel für Pixel: was ein 60-Hz-
  Display zeigt), einmal pro sechzigstel Sekunde genommen, die übrige Zeit
  auf das nächste übertragen - so beurteilt er bei jeder Bildwiederholrate die Bilder, die er
  bei 60 Hz beurteilt - und jedes gezeigte Bild (diese Bilder wieder so überblendet,
  wie der Bildschirm sie überblendet). Das erste fängt einen Blitz im Flug
  (Review 10: nur am überblendeten Bild gemessen, erreichte ein Sprung den
  Blitzschutz über mehrere Bilder, und im Flug änderte sich nichts „an Ort und Stelle“ -
  bei 120 und 240 Hz las ein Stroboskop hinter einem Flug C 11, ein Schachbrett
  31, ein Quadrat 21, keines verschleiert); das zweite fängt, was sich mit
  jedem Bild ändert, was die im Abstand einer sechzigstel Sekunde genommenen Bilder immer in
  derselben Phase sehen (Review 11: Flimmern mit der Bildrate las C 75 bei 75 Hz,
  25 bei 120 - 120 im Flug - 25 bei 240, keines verschleiert). Bild für
  Bild unüberblendet gemessen, sah der Blitzschutz das schnelle Detail, das die Überblendung beruhigt, und
  verschleierte gewöhnliche Eingaben drei Bilder von vieren bei 240 Hz. Der Schleier liegt auf
  dem gezeigten Bild. Eine Größenänderung, die das Raster ändert, überträgt den
  Blitzschutz auf das neue - die Geschichte und den Schleier jeder Zelle von der
  nächsten alten Zelle, die Übergänge jedes Feldes vom nächsten alten Feld
  - und ein vor der Größenänderung gemessenes Bild wird auf das neue Raster übernommen
  (Review 11: neu begonnen, verlor der Blitzschutz seinen Schleier und was er
  gesehen hatte; ein Stroboskop mit alle 8 Bilder geänderter Fenstergröße bei 240 Hz las
  C 21, keines verschleiert - jetzt C 0).
- Wo das Zeichnen von egui den größten Teil einer Zelle deckt (das Panel des Betrachters), werden ihre
  obere und untere Hälfte ebenfalls gemessen, und für die gleichzeitige Regel
  unten zählt eine Zelle als ihre zwei Hälften: Textzeilen im Abstand von 15 Pixeln,
  die beim Scrollen um eine Zeile umschlagen, lassen das Mittel einer 16-Pixel-Zelle fast
  da, wo es war, bringen aber ihre Hälften zum Schwingen (über der Stadt sind die Hälften das
  Mittel der Zelle, und der Blitzschutz zählt wie immer). Eine solche Zelle wird auch
  nicht an der Bewegung der Ansicht ausgerichtet: das Panel bewegt sich nicht mit der
  Ansicht, und sein Text, der gescrollt wird, während die Kamera noch zur Ruhe kommt, ist keine
  Bewegung, die sich wegerklären ließe.
- Jede Zelle wird mit Hysterese verfolgt: ein Übergang ist ein Ausschlag von 0,1
  oder mehr, dessen dunkleres Ende unter 0,8 liegt (oder bei 20 im Rotwert).
- Ein *Feld* ist ein Drittel des Bildes in jede Richtung (eine 10°-Ansicht, wenn die Stadt
  den Bildschirm füllt), mit einer Schrittweite von einem Zwölftel. Es macht einen Übergang, im Wechsel mit
  seinem letzten, wenn ein Viertel seiner Zellen gleichzeitig in eine Richtung einen Übergang macht
  (innerhalb von 40 ms, wie WCAG und das Messgerät zählen) - was
  der Rest des Feldes auch tut: ein Viertel, das hell wird, während ein anderes Viertel
  dunkel wird (ein Schachbrett, das umschlägt, zwei Hälften im Wechsel), ist ebenfalls ein
  Übergang.
- Solange die Ansicht sich bewegt (ein Flug, eine Drehung, ein Zoom: das Fenster sagt es dem
  Blitzschutz), zählt die Änderung einer Zelle nur dort, wo das bewegte Bild sie nicht
  erklärt: jedes Feld eines früheren Bildes wird so verschoben, dass es am besten zu diesem
  passt, und eine Zelle, die sich nach der Verschiebung um ebenso viel
  geändert hat, hat sich an Ort und Stelle geändert. Das frühere Bild ist das letzte, das der Blitzschutz genommen hat - eine
  sechzigstel Sekunde zurück oberhalb von 60 Hz (siehe oben); die Testbilder im Flug
  laufen mit 60, 120 und 240 Hz. Ein Stroboskop, ein blitzendes Quadrat, ein Muster, das
  hinter einem Flug umschlägt, sind an Ort und Stelle; die vorbeiziehende Stadt nicht. Nur eine
  Verschiebung wird ausgerichtet - der unproblematische Fall, eine Drehung oder ein Schwenk: ein Zoom ist kein freier
  Durchgang (bis Review 9 wurde auch das um seine Mitte gewachsene oder geschrumpfte Bild
  versucht, und ein mit 240 Bildern pro Sekunde gedrehtes Rad blitzte unverschleiert),
  und das Zeichnen von egui, das sich nicht mit der Ansicht bewegt, wird nie
  ausgerichtet.
- Solange die Ansicht still steht, macht ein Feld auch dann einen Übergang, wenn innerhalb von 100 ms mehr
  seiner Zellen in die eine Richtung umschlagen als in die andere, um ein Viertel des Feldes,
  und sein Mittel in diese Richtung schwingt (ein Blitz, der sich über einige Bilder aufbaut).
- Wo eguis Zeichnung ein Viertel eines Feldes oder mehr bedeckt, legen
  zwei seiner Übergänge innerhalb einer Fünftelsekunde sofort den Schleier
  darüber (95 %): nichts, was das Fenster von sich aus tut, ändert es so
  schnell zweimal - seine Änderungen kommen eine halbe Sekunde auseinander
  -, wohl aber Inhalt, der unter dem Mausrad springt. Die Messung wird ein
  bis zwei Bilder später zurückgelesen, daher kommen bei Inhalt, der mit
  jedem Bild wechselt, noch einige Übergänge durch, bevor der Schleier da
  ist; gleichmäßig gerollter Text aus vollen Blöcken wird auch
  verschleiert.
- Solange das Mausrad oder ein Ziehen auf die Zeichnung des Fensters wirkt
  (nicht auf die Stadt), wird ein davon bedecktes Feld bei seinem ersten
  Übergang verschleiert.
- Eine Überblendung beginnt bei dem, was der Renderer zuletzt gezeichnet
  hat: ein Bild, das nie gezeichnet wird (egui legt ein Fenster beim ersten
  Öffnen zweimal aus), kann kein älteres Bild zurückbringen.
- Wo ein Feld in der letzten Sekunde viermal einen Übergang gemacht hat, legt der Blitzschutz
  einen Schleier mit weichen Rändern darüber: das Bild wird dort zu seinem eigenen langsamen Mittel hin
  überblendet (einer Drittelsekunde), zu 85 % (95 % ab
  sechs), um höchstens 40 % abgedunkelt - nie schwarz, die Stadt bleibt in Sicht - und
  eine Sekunde nach dem Ende der Gefahr aufgehoben. `AFM_GUARD_TRACE=1` gibt
  jeden Feldübergang aus.

## Gemessen

`tests/flash.rs` rendert das Fenster Bild für Bild und hält die Bilder an ein
unabhängiges Messgerät (`tests/support/m11.rs`, von axross-amp: in jeder
Sekunde höchstens sechs Übergänge eines Feldes - eines Drittels des Bildes in
jede Richtung - wo ein Viertel seiner Pixel um 0,1 oder mehr in der Luminanz in eine
Richtung innerhalb von 40 ms schwingt; und gesättigtes Rot ebenso).

**Was ein Bildschirm zeigt.** Echte Bildschirme frischen 60 bis 240 Mal pro Sekunde auf,
und feines Detail, das vorbeizieht, wird mit dieser Rate abgetastet: bei 30 Bildern pro
Sekunde las ein beschleunigter Flug C 1, wo er bei 60 31 las (Review 7). Also wird das
gezeigte Bild - verschleiert oder nicht - bei 60, 120 und
240 Bildern pro Sekunde am Messgerät gehalten, im Standardfenster (1280 x 800), dem kleinsten, das das
Programm erlaubt (640 x 420), und einem halben Bildschirm eines 1366 x 768-Laptops
(683 x 700), für einen Flug hoch über 200 000 Dateien (W), einen beschleunigten Flug
(Shift+W), gehaltenes Q und Shift+E, das Rad, jede sechzigstel Sekunde eine Raste gedreht
und frei gedreht (240 Rasten pro Sekunde, eine und zwei Zeilen pro
Raste), einen Teleport alle 1,5 s -
und die Tour der Demo (ihre ersten 30 s,
beim ersten Start angeboten) bei 60, 120 und 240 im Standardfenster und
bei 60 in den beiden kleinen. Der adaptive Detailgrad folgt in diesen Läufen einer
festen Bildzeit (einer langsamen, wie die eines Software-Renderers),
nicht der Wanduhr: dieselbe Messung auf einer ausgelasteten Maschine wie auf einer untätigen. `tests/flash_ui.rs` fügt die eigenen Änderungen des Fensters in denselben neun
Einstellungen hinzu (N durch weiße Scans gehalten, H gehalten) und zufällige Eingabe bei 240
Hz. Jeder Fall liegt innerhalb der Regel, wie gezeigt (C höchstens sechs):

| Szene | Fenster | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| Flug (W) | 1280 x 800 | C 0 | C 0 | C 0 |
| Flug (W) | 640 x 420 | C 0 | C 0 | C 0 |
| Flug (W) | 683 x 700 | C 0 | C 0 | C 0 |
| beschleunigt (Shift+W) | 1280 x 800 | C 0 | C 0 | C 0 |
| beschleunigt (Shift+W) | 640 x 420 | C 0 | C 0 | C 0 |
| beschleunigt (Shift+W) | 683 x 700 | C 0 | C 0 | C 0 |
| Q gehalten | 1280 x 800 | C 0 | C 0 | C 0 |
| Q gehalten | 640 x 420 | C 0 | C 0 | C 0 |
| Q gehalten | 683 x 700 | C 0 | C 0 | C 0 |
| Shift+E gehalten | 1280 x 800 | C 0 | C 0 | C 0 |
| Shift+E gehalten | 640 x 420 | C 0 | C 0 | C 0 |
| Shift+E gehalten | 683 x 700 | C 0 | C 0 | C 0 |
| das Rad | 1280 x 800 | C 0 | C 0 | C 0 |
| das Rad | 640 x 420 | C 0 | C 0 | C 0 |
| das Rad | 683 x 700 | C 0 | C 0 | C 0 |
| das Rad frei gedreht (240 Rasten/s) | 1280 x 800 | C 0 | C 0 | C 0 |
| das Rad frei gedreht (240 Rasten/s) | 640 x 420 | C 0 | C 0 | C 0 |
| das Rad frei gedreht (240 Rasten/s) | 683 x 700 | C 0 | C 0 | C 0 |
| dasselbe, zwei Zeilen pro Raste (480 Zeilen/s) | 1280 x 800 | C 0 | C 0 | C 0 |
| dasselbe, zwei Zeilen pro Raste (480 Zeilen/s) | 640 x 420 | C 0 | C 0 | C 0 |
| dasselbe, zwei Zeilen pro Raste (480 Zeilen/s) | 683 x 700 | C 0 | C 0 | C 0 |
| Teleports | 1280 x 800 | C 1 | C 1 | C 1 |
| Teleports | 640 x 420 | C 0 | C 0 | C 0 |
| Teleports | 683 x 700 | C 1 | C 1 | C 1 |
| die Tour der Demo | 1280 x 800 | C 1 | C 1 | C 1 |
| die Tour der Demo | 640 x 420 | C 1 | C 1 | - |
| die Tour der Demo | 683 x 700 | C 1 | - | - |

(C: die meisten Feldübergänge in einer Sekunde, wie gezeigt; die Regel erlaubt
sechs - jeder Fall liest höchstens eins (der Lauf von Review 10, bei dem der Blitzschutz
das Bild vor der 60-Hz-Überblendung einmal pro sechzigstel Sekunde nimmt; der von Review 9
las dasselbe). Vor Review 9 las das frei gedrehte Rad bei 240 Hz C 6 im
kleinsten Fenster und C 11 im Halbbildschirm-Fenster, zwei Zeilen pro Raste C 10
in beiden, das Rad mit der Rate des Projekts C 3, die Tour bei 240 Hz zwischen
eins und fünf; jetzt höchstens eins, das Rad null. Nichts wurde in
irgendeinem dieser Läufe verschleiert: die Beruhigung hält das Bild innerhalb der Regel, der
Blitzschutz bleibt draußen. Der ganze Durchlauf der Tour (56 s, die Schritte der Maschine und
auch der freie Flug) bei 120 Hz im kleinsten Fenster liest eins. Vor
der Beruhigung las Review 7 bei 60 Hz: ein beschleunigter Flug 31, gehaltenes Q 19 - 30
im kleinsten Fenster - die Tour 12.)

Dieselben Szenen bei 30 Bildern pro Sekunde (mit 20 000, 200 000 und, mit
`AFM_BIG=1`, 2 Millionen Dateien; auch bei 60 im kleinsten Fenster), die
Umlaufbahn mit 90° pro Sekunde gezogen, Home, die Maus herumgeworfen (120° pro Sekunde,
alle 0,3 s zurückdrehend, mit einem Nicken), ein Flug zum nächsten Treffer, die Höhen,
in wahre Größe gewachsen und zurück, und die Farben zweimal pro Sekunde umgeschaltet
(und P gehalten: eine Änderung alle 0,15 s, auf zwei pro Sekunde gehalten) werden ebenfalls
wie gezeigt gemessen und dürfen nicht verschleiert werden, wo das ungeschützte Bild innerhalb
der Regel liegt. Ein Flug behält mindestens die Hälfte des mittleren Lichts und 40 % des
Kontrasts, den dieselbe Ansicht im Stehen hat (sein feines Funkeln eingetauscht gegen
sein mittleres Licht: im Test etwa 0,6 und 0,5).

**Die eigenen Tests des Blitzschutzes.** Ein Bild, das absichtlich mit 7,5 Hz blitzt,
muss gefangen werden. Blitzende Testbilder (`test_picture` in post.wgsl)
laufen mit 60 Bildern pro Sekunde im kleinsten Fenster durch die ganze Pipeline,
jedes vom Messgerät ohne den Blitzschutz gesehen und mit ihm innerhalb der Regel gehalten: Schachbretter, die mit 2 bis 24 Feldern in der Breite (320 bis 27
Pixel) mit 4 bis 30 Hz umschlagen, zwei Hälften im Wechsel, ein Quadrat, das ganze Bild bei
4 und 20 Hz, gesättigtes Rot, ein Stroboskop halber Stärke - und ein Stroboskop, ein Quadrat
und ein Schachbrett hinter einem beschleunigten Flug. Ein Schachbrett aus
einzelnen 16-Pixel-Zellen, das mit 7,5 Hz umschlägt, wird auf dem Raster des Standardfensters (80 x 50 Zellen) gefangen, ebenso wie auf dem des kleinsten.

**Shimmer.** `tests/shimmer.rs` taucht hoch über 200 000 Dateien bei 1920 x
1080 mit vier Samples pro Pixel (OpenGL, die API des Besitzers) und zählt die
Pixel der Ansicht unterhalb, die innerhalb von zwei Bildern hell und wieder zurück (oder dunkel und zurück)
werden: bei 120 Bildern pro Sekunde 1,32 % von ihnen ein Bild vor der
Beruhigung, 0,04 % danach (die 8 x 8-Zellen, die das tun: 9 601 und 25); bei
240 0,14 % und 0,005 % (1 966 und 33 Zellen).

**Die strenge Lesart pro Pixel.** Das P des Messgeräts - der Anteil eines Feldes,
dessen Pixel in irgendeiner Sekunde jeweils mehr als sechsmal schwingen, nicht zur
selben Zeit - zählt ein Pixel, über das oft beleuchtete Fenster ziehen, ohne dass das Feld blitzt; es wird berichtet, nicht gehalten (C, die gleichzeitige Lesart der Regel, wird
gehalten). Über die Tour las es vor der Beruhigung 0,73 bis 0,92; jetzt 0,02
bei 30 Bildern pro Sekunde und 0,1 bis 0,44 bei 60 bis 240.

## Die Designs

Datastream (ein Film-Cyberspace der 90er) und Lightgrid (ein Neon-Raster) sind das, wofür
leuchtender Text, laufende Ströme, Neonlinien und schneller Flug bekannt sind, dass sie
etwas auslösen - also ist jedes so gezeichnet, dass es die Regel ohne den Blitzschutz hält, und
so gemessen; der Blitzschutz ist das Netz, nicht das Design.

- **Dunkle große Flächen, Licht nur in dünnen Linien.** Die Flächen, Böden, das Meer
  und der Himmel beider bleiben dunkel (ihr mittleres Licht wenige Prozent von Weiß); die
  hellen Teile sind Linien von ein oder zwei Pixeln - Kanten, das Raster, die Punkte
  einer Glyphe - die die obige Beruhigung dort ihrem mittleren Licht weichen lässt, wo sie
  vorbeiziehen (nach ihrem Abstand auf dem Bildschirm, wie bei den Fenstern). Eine
  Drehung oder ein Flug kann dann nicht ein Viertel eines Feldes auf einmal um die 0,1 des
  Messgeräts schwingen lassen.
- **Text ohne Streifen.** Die Textzeilen von Datastream werden nur dann als
  Glyphen gezeichnet, wenn eine Glyphe auf dem Bildschirm mindestens fünf Pixel breit und eine Zeile sieben
  Pixel hoch ist; kleiner ist eine Zeile ihr mittleres Licht, ein weiches
  Band, dessen Licht zu einem Viertel moduliert ist, und Zeilen unter sechzehn
  Pixeln weichen dem Mittel der Fläche, je mehr, desto kleiner sie sind (ab
  vier Pixeln nur noch das Mittel) - nie Streifen mit hohem Kontrast. Zeilen
  und Punkte, die schneller als anderthalb Durchgänge pro Sekunde vorbeiziehen, weichen
  dem Mittel der Fläche und der Zeile. Eine Glyphe wechselt zelle für
  Zelle alle paar Sekunden; nichts scrollt schnell.
- **Langsame Ströme.** Ein Lichtstrom steigt durch einige Textspalten,
  in 15 bis 40 Sekunden eine Turmhöhe hinauf: an einer bestimmten Stelle geht er
  einmal in 20 bis 55 Sekunden vorbei, sein Licht schwillt und ebbt über
  eine Sekunde oder mehr; er verblasst, wo die Fläche vorbeizieht. Die Ströme des Himmels
  sind schwache Linien (wenige Prozent des Lichts des Regens), deren Pulse
  einmal in einer halben Minute oder mehr aufsteigen, bei einer Drehung durch ihren Abstand beruhigt.
- **Neon ohne Stroboskop.** Das Raster von Lightgrid, seine nachgezeichneten Bänder und Dachränder
  stehen still; nichts darin blinkt oder pulsiert. Das Raster des Bodens
  weicht seinem Mittel, wo seine Linien vorbeiziehen (ein tiefer Flug), die
  nachgezeichneten Linien wie die Kanten.
- **Sanfte Flüge.** Der gekrümmte Durchflug ist die Länge des klassischen Fluges
  mal 1,3 (Datastream) oder 1,2 (Lightgrid), weich beschleunigt und gebremst; die
  Ansicht dreht sich wie bei dem klassischen Flug und neigt sich um
  die Hälfte seiner Biegung in die Kurve (in einem Testflug insgesamt unter 60° pro Sekunde),
  und neigt sich höchstens 8° oder 6°, die Neigung ändert sich mit unter 15° pro Sekunde und
  ist an beiden Enden waagerecht; die Änderung der Neigung zählt zur Drehung der Ansicht, sodass die
  Beruhigung und die Überblendung der Bewegung ihr folgen. „Weniger Bewegung“ fliegt den
  klassischen Flug, ohne Schräglage.
- **Ein Wechsel ist kein Schnitt.** Das alte und das neue Design werden gezeichnet und gemischt
  über 1,2 s (die Farben der Gebäude gehen ineinander über, die Überblendung von egui), ein
  Wechsel nach dem anderen: ein alle 0,15 s verlangtes Design ändert das Bild
  höchstens einmal in 1,2 s.

Gemessen wie die gewöhnliche Nutzung oben (dieselben acht Szenen - Flug,
beschleunigter Flug, Q und Shift+E gehalten, das Rad auf drei Arten, Teleports -
über 200 000 Dateien) plus ein Durchflug zu Suchtreffern (gekrümmt, geneigt,
einer alle 3 s) und das alle 0,15 s gewechselte Design, in den drei
Fenstern bei 60, 120 und 240 Hz mit dem Blitzschutz **aus** (`tests/flash.rs`,
`datastream_at_*`, `lightgrid_at_*`); das niedrige Detail (ein Sample pro
Pixel) im kleinsten Fenster bei 60 und 240 Hz (`*_low_detail_at_*`);
der Blitzschutz an im kleinsten Fenster bei 60, 120 und 240 Hz und im
Halbbildschirm-Fenster bei 60 Hz (`*_guarded_at_*`); die Tour der Demo (ihre ersten 30 s) in jedem Design im
kleinsten Fenster bei 60 Hz, Blitzschutz aus. Das schlechteste C aller Szenen
eines Laufs (die Regel erlaubt sechs), nichts verschleiert in jedem bewachten Lauf:

Blitzschutz aus:

| Design | Fenster | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| Datastream | 1280 x 800 | C 0 | C 0 | C 0 * |
| Datastream | 640 x 420 | C 0 | C 0 | C 0 |
| Datastream | 683 x 700 | C 0 | C 0 | C 0 |
| Lightgrid | 1280 x 800 | C 1 | C 1 | C 0 * |
| Lightgrid | 640 x 420 | C 0 | C 0 | C 0 |
| Lightgrid | 683 x 700 | C 0 | C 0 | C 0 |
| Datastream, niedriges Detail | 640 x 420 | C 0 | - | C 0 |
| Lightgrid, niedriges Detail | 640 x 420 | C 0 | - | C 0 |
| die Tour der Demo, Datastream | 640 x 420 | C 0 | - | - |
| die Tour der Demo, Lightgrid | 640 x 420 | C 0 | - | - |

Blitzschutz an (nichts verschleiert):

| Design | Fenster | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| Datastream | 640 x 420 | C 0 | C 0 | C 0 |
| Datastream | 683 x 700 | C 0 | - | - |
| Lightgrid | 640 x 420 | C 0 | C 0 | C 0 |
| Lightgrid | 683 x 700 | C 0 | - | - |

Die zwei Einsen sind ein Teleport im Standardfenster (die Stadt, geschnitten zu
einem anderen Bezirk), wie die Teleports von Matrix dort eins lesen. Jede Szene
liest sonst null - der Durchflug, der Wechsel, der beschleunigte Flug
und die Drehungen eingeschlossen - und nichts wurde verschleiert, sodass bei eingeschaltetem Blitzschutz das
Bild das ist, das ohne ihn gemessen wurde. (*) Im Standardfenster bei 240
Hz wurde jede Szene eine Sekunde lang gemessen (`AFM_RATES_SECONDS=1`, nach der
üblichen Sekunde zum Einschwingen) statt drei: der Speicher des Messgeräts für 240
Bilder pro Sekunde bei 1280 x 800 ist mehr, als die Sandbox, in der der Lauf gemacht wurde,
erlaubte (8 GiB für mehrere Agenten); die CI läuft die drei Sekunden. Der Lauf
wurde auf diesem Branch bei den Commits der Designs und ihres niedrigen
Details gemacht (die Zeilen vor der Änderung des niedrigen Details auf einem Build ohne sie -
die Änderung berührt das volle Detail nur in der Reihenfolge, in der das Licht zweier Raster
summiert wird), auf lavapipe, Test-
Profil, jede Szene ein eigener Prozess, wo der Speicher des Messgeräts
es verlangte.

## Lebhafte Bewegung: außerhalb der Garantie

*Einstellungen › Lebhafte Bewegung* (standardmäßig aus) ist für alle, die das
volle Funkeln der Stadt im Flug wollen: die Beruhigung feinen Details nach seiner Geschwindigkeit
ist aus, die Namen behalten ihr Licht, wenn sie vorbeiziehen, das Bild wird
in Bewegung nicht mit seinem langsamen Mittel überblendet, Q und E drehen 80° pro Sekunde (140°
mit Shift) und der Zoom der Umlaufbahn geht Raste für Raste. Das ist es, was Review
7 vor der Beruhigung gemessen hat: bei 60 Bildern pro Sekunde und mehr liest schnelle
Bewegung über einer dichten Stadt laut Messgerät über der Regel (ein beschleunigter
Flug C 31, gehaltenes Q 19 bei 60 Hz). **Lebhafte Bewegung liegt außerhalb der behaupteten
Garantie.** Sie wird erst eingeschaltet, nachdem eine Warnung vor Lichtempfindlichkeit
bestätigt wurde (ein Test stellt sicher, dass das Kontrollkästchen allein sie nicht einschaltet),
sie wird in den Einstellungen wie jede andere gespeichert, und *Weniger Bewegung* hat Vorrang vor ihr
(ein Test). Der Blitzschutz bleibt aktiv: bei lebhafter Bewegung stellt ein Test sicher, dass er
weiterhin fängt und verschleiert, innerhalb der Regel, Schachbretter, die umschlagen, zwei
Hälften im Wechsel, das ganze Bild und ein blitzendes Quadrat - stehend und
hinter einem beschleunigten Flug. Was der Blitzschutz nicht verschleiert - dichtes Detail,
das vorbeizieht und das er von Haus aus für Bewegung hält - ist das, was lebhafte
Bewegung durchlässt.

## In VR

`--vr` (das Feature `vr`, standardmäßig aus; src/vr/) zeigt die Stadt in einem Headset. Das Bild eines Headsets deckt etwa hundert Grad in jede Richtung, in
zwei Augen, bei 72 bis 120 Bildern pro Sekunde, und der Kopf steht nie still:
der Blitzschutz des Fensters, wie er ist, würde ein Drittel eines 100-Grad-Bildes
als ein Feld beurteilen - weit mehr als das 10-Grad-Feld, das die Regel meint. Also läuft in VR
derselbe Blitzschutz (`src/flash.rs`, dieselben Schwellen, Hysterese, das
Viertel eines Feldes zur selben Zeit, der Schleier bei vier Übergängen in einer
Sekunde) auf einem anderen Raster, `src/vr/guard.rs`:

- **Ein Feld ist 10 Grad in jede Richtung, wo auch immer es ist.** Das Bild wird
  auf einem Raster der eigenen Winkel des Kopfes gemessen, ein Grad pro Zelle, über
  alles, was eines der Augen sieht (`src/vr/angular.rs`, `src/vr/measure.wgsl`); ein
  Feld ist zehn Zellen in jede Richtung, mit einer Schrittweite von zwei.
- **Beide Augen werden gemessen.** Das gezeigte Bild jedes Auges wird auf
  demselben Raster gemessen, und jedes hat einen eigenen Blitzschutz; eine Zelle, die ein Auge nicht
  sieht, übernimmt die Messung des anderen Auges. Ein Feld, das in einem der Augen einen Übergang macht,
  zählt.
- **Ein Schleier, in beiden Augen derselbe.** Der Schleier ist der größere der beiden
  Blitzschutze und wird auf jedes Auge bei denselben Winkeln des Kopfes gelegt - ein
  Schleier nur auf einem Auge würde die Augen gegeneinander stellen.
- **Der Schleier geht mit der Welt.** Die Blitzschutze halten ihren Schleier auf den
  Zellen des Kopfes; der zuvor gemachte Schleier wird auch mit der Welt mitgeführt, wenn
  der Kopf sich dreht (gelesen dort, wo dieser Teil der Welt ein Bild zuvor lag,
  zwischen seinen Zellen, über zwei Sekunden vergehend, wie ein Schleier vergeht), und der größere der beiden gelegt. Wenn der Kopf sich umsieht, schwang ein
  am Kopf befestigter Schleier von einem 16 Grad breiten Fleck weg, der in der
  Welt blitzte, und zeigte seine Ränder: C 6 - 7 in der Welt mit dem Schleier an, jetzt
  C 3 - 5. Nur mehr Schleier, nie weniger. Solange der Kopf sich dreht, reicht der gelegte Schleier
  auch ein halbes Feld (5 Grad) weiter um das, was die Blitzschutze
  verschleiern (die Tabelle unten, ein Blitz in der Größe eines Feldes).
- **Die Bewegung des Kopfes zählt als Bewegung der Ansicht.** Die Drehung des Kopfes wird
  exakt gemeldet; seine Bewegung - ein Schritt, ein Lehnen, ab 0,2 m/s - nicht (die
  Parallaxe naher Gebäude hat keine einzelne Verschiebung), also zählt sie als
  Bewegung der Ansicht, wie ein Flug: nur was sich im selben
  Moment an Ort und Stelle ändert, zählt dann (Bestätigung von Review 12, L-1: ein Spieler, der
  0,3 m mit 0,5 Hz durch das Skript schwankte, bis zu 0,94 m/s, wurde 35
  Mal verschleiert, in 284 von 895 Bildern, während das Messgerät C 3 las; jetzt 5 Mal -
  jeder Schleier wird noch eine Sekunde gehalten und vergeht über zwei, also in 283 Bildern:
  `walking_about_is_calm`, C 3 - 4). Der Rest - die Parallaxe naher Gebäude,
  die ein Viertel eines Feldes auf einmal ändert - ist die sichere Seite des Blitzschutzes; wie
  oft ein Spieler im Raummaßstab das sieht, braucht ein Headset. Blitze im Flug
  werden wie zuvor gehalten (die Tabellen unten).
- **Die Drehung des Kopfes wird exakt gemeldet.** Der Blitzschutz weiß aus der Pose des
  Kopfes (und der Drehung des Ortes, an dem der Spieler steht), wo das Bild jeder Zelle
  im Bild zuvor war, und beurteilt eine Änderung dagegen, nicht
  gegen eine Verschiebung, die er erraten müsste: die Welt, die sich im Bild dreht,
  wenn der Kopf sich dreht, ändert nichts an Ort und Stelle; ein Stroboskop in der Welt, ein
  Muster, das umschlägt, tut es - was der Kopf auch tut. Der Schleier, aus
  einem ein oder zwei Bilder zuvor gemessenen Bild gemacht, wird mit dem Kopf dorthin gedreht, wo
  dieser Teil der Welt jetzt ist.
- **Jedes Bild, mit der Rate des Headsets.** Es gibt kein 60-Hz-Display, das
  einspringen könnte: der Blitzschutz nimmt jedes Bild mit 72 bis 144 Hz, und seine
  40 ms „zur selben Zeit“ werden mit dieser Rate gezählt. Die 60-Hz-
  Überblendung des Fensters ist aus (gegen die Bewegung des Kopfes überblendet würde sie die
  Welt verschmieren), und ebenso die Überblendung der Bewegung mit dem langsamen Mittel.
- **Ein Ausschlag wird gegen das Bild seines Extrems beurteilt.** Ein Übergang ist
  eine Zelle, die um 0,1 von ihrem letzten Extrem zurückschwingt; ob es an Ort und Stelle geschah
  - nicht die Drehung des Kopfes, die die Welt über die Zelle fegt - wurde
  allein gegen das letzte Bild beurteilt, und ein Blitz, der über mehrere
  Bilder ansteigt, ändert eine Zelle dafür von einem Bild zum nächsten zu wenig:
  bei bewegtem Kopf wurde ein 4-Hz-Sinus, ein 4-Hz-Dreieck oder ein 5-Hz-Rechteck
  mit 9 Bilder langen Flanken (C 8 - 10) bei 80 - 144 Hz nie verschleiert
  (Review 12, H-1; gegen ein Bild, das fest 40 ms zurücklag, rutschte ein Ausschlag, der bei
  etwa der halben Zeit umkehrte, bei manchen Raten noch durch). Der Blitzschutz
  behält jetzt seine letzten 40 Bilder (eine Viertelsekunde bei 144 Hz) und die
  Drehung des Kopfes in jedem und beurteilt einen Ausschlag gegen das Bild des Extrems,
  von dem er ausschwang, gelesen dort, wo das Bild der Zelle damals war (bei einem langsameren Ausschlag:
  gegen das älteste behaltene Bild), abzüglich des Spielraums beim Lesen zwischen
  Zellen - und gegen das Bild 40 ms zurück, wie zuvor gegen das letzte.
  Es ist nur strenger: was vorher zählte, zählt.
- **Er schlägt geschlossen fehl.** Der Blitzschutz läuft in einem eigenen Thread hinter
  einer Warteschlange von zwei Messungen (eine dritte wird in die zweite eingemischt: ihre Zeit
  addiert, ihre Bewegung behalten). Zurückzufallen - eine Messung eingemischt, der Ring der GPU für Messungen
  voll, kein Schleier für eine Zehntelsekunde gemacht, während
  Messungen warten - verschleiert das ganze Bild (auf sein langsames Mittel gehalten,
  95 %), bis der Blitzschutz eine Sekunde lang mitgehalten hat, und sagt es; der
  Thread des Blitzschutzes weg (eine Panik) verschleiert das ganze Bild, sagt es und beendet
  VR. Nicht gemessene Bilder und eingemischte Messungen werden gezählt und am
  Ende einer Sitzung gemeldet (Review 12, H-4: er schlug offen fehl - das Bild
  unverschleiert für den Rest einer Sitzung, stillschweigend). Ein Blitzschutz, der in einer Schleife hängt
  - zwei Sekunden lang keine Messung genommen, während welche warten - gilt als weg:
  das ganze Bild verschleiert, gemeldet, VR beendet; das Beenden des Programms wartet
  höchstens eine Sekunde auf den Thread des Blitzschutzes und lässt ihn dann zurück (Bestätigung von Review 12,
  L-2: ein hängender Thread hielt das Beenden für immer auf). Beides, und der
  Blitzschutz im Rückstand und wieder gut, wird headless geprüft
  (`a_guard_behind_veils_the_whole_picture_until_it_keeps_up`,
  `a_hung_guard_ends_vr_and_never_holds_up_the_exit`). Seine Kosten pro Bild bei dem
  Sichtfeld eines Headsets (108 x 100 Zellen, beide Augen, ein Fünftel davon
  schwingt in jedem Bild): 4,7 ms im Build der Tests auf einem ausgelasteten 4-CPU-Host,
  vorher 8 - 10,6 ms - die Zählungen jedes Feldes werden jetzt aus Summen über das
  einmal pro Bild gebildete Raster gelesen, nicht über seine hundert Zellen gezählt
  (`the_guard_s_cost_a_frame_at_a_headset_s_field_of_view`).
- **Eine Tracking-Lücke hält die letzte Pose.** Ein Bild, dessen Kopfposition (oder
  ganze Pose) die Runtime als nicht gültig markiert, wurde ohne Bild beendet: die
  ganze Ansicht auf einmal leer, außerhalb jeder Uhr und ungemessen (Review 12,
  H-3). Jetzt wird die letzte gültige Position mit dem Kopf, so gedreht wie er ist, gehalten,
  oder die ganze letzte Pose; ein solches Bild wird wie jedes
  andere gezeichnet und gemessen.
- **Nach ihm wird nichts gezeichnet.** Die Panels (Inspektor, Suche, Betrachter,
  Komfort) sind egui, in eine Textur gezeichnet und auf einem Quad in der Welt gezeigt,
  im Bild jedes Auges, bevor der Blitzschutz es misst; der Strahl des Zeigers,
  der Ring des Teleports, die Komfort-Vignette und das Blinzeln sind ebenfalls darin.
  Keine Compositor-Ebene wird nach dem Blitzschutz über das Bild gelegt.
- **Bewegung, wie ein Headset sie braucht.** Teleports und Schnelldrehungen (45 Grad)
  sind Schnitte, zusammen höchstens zweimal pro Sekunde; es gibt keinen Warp (die Ansicht
  eines Auges zu weiten würde das Stereobild brechen). Das optionale Blinzeln
  dunkelt nur ab, um höchstens ein Fünftel, über 0,3 s. Weicher Flug und weiche Drehungen sind
  optional, mit einer Tunnel-Vignette, die mit der Geschwindigkeit und der Drehung
  an den Winkeln des Kopfes wächst, über 0,15 s eingeblendet und über 0,4 s ausgeblendet. Die
  Änderungen des Panels als Ganzes (ein Tab, gezeigt oder verborgen) blenden über
  0,3 s über, höchstens zweimal pro Sekunde; der Stick scrollt es höchstens etwa acht
  Zeilen pro Sekunde; solange nichts von ihm verlangt wird (kein Zeiger darauf), ändert sich sein
  Inhalt höchstens zweimal pro Sekunde - die eigene Uhr des Fensters - auch das,
  was das Programm darin ändert (die Zählungen eines Laufs, eine gesagte Zeile), und
  was auch immer schneller kommen und gehen würde (ein Layout, das zwischen zwei
  Größen kippt). Lebhafte Bewegung wird in VR nicht angeboten.
- **Der Schub des weichen Fluges nur mit der Vignette.** In VR gemessen (Matrix,
  Kopf still, keine Vignette): die 12 m/s des Sticks lesen C 0 auf dem
  Display, 25 m/s C 6 - 7, die beschleunigten 48 m/s C 10 - 13 - die Kanten der Stadt
  über die Ränder der Ansicht gefegt, wo die 60-Hz- und Bewegungs-Überblendungen des Fensters
  sie beruhigt hätten. Mit der Vignette voll, wie die des Komfort-Tabs
  ab 18 m/s, lesen 25 m/s C 0 und 48 m/s C 1 - 3. Also bleibt bei ausgeschalteter
  Vignette der Flug bei 12 m/s: der Schub braucht sie.
- **Die Designs** (Datastream, Lightgrid) werden in VR angeboten, dort gemessen wie
  unten - jedes bei 72, 90 und 120 Hz, Blitzschutz aus und an, in vollem
  und niedrigem Detail.
- **Das ganze Programm.** Das Headset treibt den eigenen Kern des Fensters an: jede
  Insel, der Inspektor, die Suche, der Betrachter, im Panel - alles davon
  innerhalb des Bildes, das der Blitzschutz misst.

- **Der Schleier von Anfang an am stärksten.** Im Fenster ist der Schleier
  85 % ab vier Übergängen in einer Sekunde und 95 % ab sechs; in VR ist er
  95 % vom ersten an (die Stufen des Fensters skaliert, weiche Ränder mit ihnen):
  85 % ließ den Rest eines Stroboskops unter einem sich drehenden Kopf mit 0,1 schwingen.

**Gemessen.** `tests/vr_flash.rs` macht das Bild jedes Auges aus einer Welt, während
sich der Kopf bewegt, misst es wie die GPU (die CPU-Referenz von
`measure.wgsl`) zwei Bilder später, legt den Schleier auf jedes Auge, wie post.wgsl
ihn legt, und hält die gezeigten Bilder an das unabhängige Messgerät
(`tests/support/m11.rs`; Felder von 10 Grad, mit einer Schrittweite von einem Viertel), bei
72, 90 und 120 Bildern pro Sekunde, zweifach gelesen: **auf dem Display** (die
Pixel jedes Auges, wo sie sind) und **in der Welt** (das Bild jedes Auges, bei
festen Richtungen der Welt gelesen, ein 24-Grad-Fenster im Blick behalten - was ein
auf die Welt gerichtetes Auge sieht, wenn der Kopf sich dreht). Bei stillem Kopf
sind die beiden gleich und das des Displays wird gehalten; bei bewegtem Kopf
wird das der Welt gehalten - die eigene Bewegung des Kopfes fegt die Welt über das
Display, was kein Blitzschutz beruhigt - und das des Displays wird genannt.
Jedes Testbild liest ohne den Blitzschutz über der Regel:

| Szene (beide Augen gleich) | ungeschützt | geschützt, Display | geschützt, Welt |
|---|---|---|---|
| die ganze Welt blitzt mit 7,5 Hz, Kopf still | C 15 | C 3 | C 3 |
| dasselbe, der Kopf sieht sich um (8 Grad in jede Richtung, 1,5 Hz, ein Nicken) | C 16 | C 4 | C 3 |
| ein Schachbrett aus 4-Grad-Feldern, das mit 6 Hz umschlägt, Kopf still | C 12 | C 3 | C 3 |
| dasselbe, der Kopf sieht sich um | C 21 - 23 (Welt 12) | C 6 - 7 | C 4 - 5 |
| gesättigtes Rot blitzt mit 8 Hz | C 16, Rot 16 | C 1, Rot 1 | C 1, Rot 1 |
| ein Blitz, den nur das rechte Auge sieht | C 14 (rechts) | C 3 | - |
| der Kopf geschüttelt (bis zu etwa 250 Grad pro Sekunde) über stillen Balken | C 24 - 26 | nie verschleiert | C 0 |

Dasselbe bei jeweils 72, 90 und 120 Hz. Die Schleier der Augen unterscheiden sich um höchstens
0,05 bei denselben Winkeln. Die letzte Zeile ist die Grenze der Lesart des Displays:
kontrastreiche Balken, von einer schnellen Drehung des Kopfes vorbeigefegt, lesen auf dem Display weit
über der Regel, in jedem VR-Programm; in der Welt ändert sich nichts,
der Blitzschutz verschleiert es nicht, und ein auf die Welt gerichtetes Auge sieht es
still. Die Stadt beruhigt ihr eigenes feines Detail danach, wie schnell sich die Ansicht
dreht, die Drehung des Kopfes eingeschlossen (`Globals::flow`) - in VR sofort erfasst, wenn der
Kopf sich dreht, und über eine Sekunde losgelassen (ein Kopf, der sich umsieht, beschleunigt und
bremst dreimal pro Sekunde; so verfolgt, wie das Fenster einer gehaltenen Taste folgt,
kam und ging die Beruhigung mit ihm, der Regen dunkelte ab und kam an Ort und Stelle zurück,
und der Blitzschutz verschleierte es). `tests/vr_gpu.rs` zeichnet eine Stadt aus 3 000
Dateien für zwei Augen mit dem VR-Modus des Renderers auf dem Software-Vulkan von Mesa
(176 x 176 Pixel pro Auge) - das Panel im Bild, jedes Bild
auf der GPU gemessen (seine Messung gegen die CPU-Referenz geprüft), der
Schleier des Blitzschutzes auf beide Augen gelegt - und hält es bei 72, 90 und
120 Hz am Messgerät:

| Szene | Display | Welt | verschleiert |
|---|---|---|---|
| die Stadt, Kopf still | C 0 | C 0 | nie |
| die Stadt, der Kopf sieht sich um | C 17 - 22 | C 0 | nie |
| die Stadt, der Kopf dreht sich mit 45 Grad pro Sekunde | C 16 - 19 | C 0 | nie |
| das Testbild des Renderers, das die ganze Ansicht mit 7,5 Hz blitzen lässt, Kopf still (ungeschützt C 15) | C 3 | - | gefangen |

Die Messwerte des Displays bei bewegtem Kopf sind das eigene Fegen des Kopfes über
die Stadt auf dem Display (das Fenster beruhigt eine Drehung seiner Ansicht mit seinen
60-Hz- und Bewegungs-Überblendungen, beide in VR aus: gegen den Kopf überblendet würden sie die
Welt verschmieren).

Blitze, die über mehrere Bilder ansteigen (Review 12, H-1), bei jeweils 72,
80, 90, 120 und 144 Hz - die Lesart der Welt gehalten, der Blitzschutz in
jedem Lauf aktiv:

| Szene (0,03 <-> 0,7, linear) | Kopf | ungeschützt (Welt) | geschützt (Welt) | vorher |
|---|---|---|---|---|
| ein 4-Hz-Sinus, die ganze Ansicht | sieht sich um; 6 und 30 Grad pro Sekunde; im Flug | C 8 - 9 | C 3 | C 8, ab 80 Hz nie verschleiert |
| ein 4-Hz-Dreieck, die ganze Ansicht | dasselbe, und im Flug beim Umsehen | C 8 | C 3 | C 8, nie verschleiert |
| ein 5-Hz-Rechteck, Flanken 9 Bilder lang | sieht sich um; 6 und 30 Grad pro Sekunde; im Flug | C 10 - 11 | C 3 | C 7 bei 72 Hz, C 10 ab 90 Hz nie verschleiert |
| Sinus, Dreieck, Rechteck mit Flanken in einem 16 Grad breiten Fleck voraus | sieht sich um | C 8 - 10 | C 3 - 5 | (ein 5-Hz-Sinus) C 5 bei 72 - 90 Hz, C 10 bei 120 Hz nie verschleiert |
| Sinus und Dreieck, jede zweite Messung weggelassen (der Ring voll) | sieht sich um | C 8 | C 3 | - |

(`tests/vr_flash.rs`: `a_slow_rising_*`, `slow_rising_flashes_*`,
`a_square_with_ramped_edges_*`. Das Display des Flecks liest C 11 - 13 bei
umsehendem Kopf - das eigene Fegen des Kopfes über die Ränder des Flecks auf dem
Display, wie es der über stillen Balken geschüttelte Kopf liest.)

Ein Rechteckblitz in der Größe eines Feldes - ein 10 Grad breiter Fleck, ein halbes
Feld neben dem Raster der Felder - bei umsehendem Kopf (Bestätigung von Review 12,
L-5), bei jeweils 72, 80, 90, 120 und 144 Hz, die Lesart der Welt, das schlechtere Auge:

| Rechteck | ungeschützt | geschützt | vorher |
|---|---|---|---|
| 2,9 Hz | C 6 | C 5; C 7 in einem Auge bei 80 Hz | C 5 |
| 3,0 Hz | C 6 - 7 | C 5 | C 7 |
| 3,3 Hz | C 7 | C 3 - 5 | C 5 |
| 4 Hz | C 8 - 9 | C 3 - 5 | C 5 - 6 |
| 5 Hz | C 10 - 11 | C 3 - 5 | C 5 |

Die Ränder des Blitzes, vom Kopf über das Raster der Felder gefegt, flimmerten
neben den Feldern, die er füllte: solange der Kopf sich dreht, reicht der Schleier jetzt
ein halbes Feld weiter um das, was die Blitzschutze verschleiern (nur mehr Schleier; der
mit der Welt mitgeführte Schleier ist der eigene der Blitzschutze, nie Bild für
Bild vergrößert). Das 2,9-Hz-Rechteck liegt unter drei Blitzen pro Sekunde - innerhalb von WCAG
selbst, höchstens C 6 ungeschützt - und der Blitzschutz verschleiert es ab seinem vierten
Übergang in einer Sekunde: das Eintreffen des Schleiers mitten in einer hellen
Hälfte ist eine Änderung des Bildes mehr, und das Ein-Sekunden-Fenster
des Messgeräts zählt sie zu den sechs eigenen des Blitzes in einem Auge bei einer Rate. Der
Test hält 3 Hz und mehr an die Regel und 2,9 Hz an nicht mehr als die eigene Lesart des
Blitzes und eins (`a_flash_the_size_of_a_field_is_held_while_the_head_looks_about`);
es ist die einzige Lesart über 6 bei eingeschaltetem Blitzschutz in den VR-Tests, und ein
Bild, das WCAG ohne den Blitzschutz besteht.

**Die Designs in VR.** `tests/vr_gpu.rs`
(`the_designs_in_vr_keep_the_rule_at_72_90_and_120_hz`) zeichnet dieselbe
Stadt in jedem Design für zwei Augen bei 72, 90 und 120 Hz, in vollem Detail und
im niedrigen Detail (dem Standard eines Headsets), den Kopf still, umsehend,
mit 45 Grad pro Sekunde drehend, und durch die Stadt nach vorn und unten fliegend -
mit den 12 m/s des Sticks ohne Vignette (das Meiste, was ein Flug ohne sie ist)
und beschleunigt auf 48 m/s mit der Vignette voll (wie die des Komfort-Tabs
ab 18 m/s; der Schub braucht sie). Jedes mit eingeschaltetem Blitzschutz; er griff nie ein, sein Schleier war also überall null und das Bild ist das
ungeschützte (ein Lauf, in dem er eingreift, wird ebenfalls ungeschützt gelesen). Das schlechtere Auge,
über die drei Raten und beide Details:

| Design | still (Display) | umsehend (Display / Welt) | drehend (Display / Welt) | 12 m/s, keine Vignette (Display) | 48 m/s, Vignette (Display) | verschleiert |
|---|---|---|---|---|---|---|
| Matrix | C 0 | C 19 - 22 / C 0 | C 17 - 19 / C 0 | C 0 | C 2 - 3 | nie |
| Datastream | C 0 | C 16 - 21 / C 0 | C 17 / C 0 | C 0 | C 1 | nie |
| Lightgrid | C 0 | C 15 - 23 / C 0 | C 16 - 19 / C 0 | C 0 | C 2 - 4 | nie |

Gehalten: das Display bei stillem Kopf und in beiden Flügen, die Welt bei
umsehendem Kopf - wie oben bei Matrix; die Messwerte des Displays bei
bewegtem Kopf sind sein eigenes Fegen. Also werden die Designs in VR angeboten.

**Das ganze Programm in VR.** `the_whole_program_in_vr_scripted_is_calm`
lässt die Bilder laufen, die `--vr` zeichnet - der Kern des Fensters mit seiner
Insel, in seinen Threads abgelaufen und angeordnet, das Panel, der Blitzschutz auf seiner Messung beider
Augen - headless in eigene Bilder des Tests bei 90 Hz, der Kopf gehalten
(wiegend, wie es das simulierte Headset von Monado tut), das Skript eines Spielers aus 17
Schritten im Abstand von 50 Bildern: die Insel ganz gesehen, ein Teleport, der Inspektor,
eine Suche und ihr nächster Treffer, die Höhen geändert, die Farben geändert, die
Legende, ein Ort gespeichert, Home, zum Ort gegangen, auf die Karte gezeigt, die
Welt von oben, eine Insel eingerahmt, das Teleport-Menü, Bloom aus und an in den
Einstellungen - acht Schnitte. **C 2 in jedem Auge auf dem Display, nie
verschleiert, im Skript** (wild durcheinander - die Höhen sofort nach der Welt von oben
geändert, immer wieder - verschleiert der Blitzschutz auf der sicheren Seite, während das Messgerät C 4 liest:
innerhalb). `the_window_s_tools_in_vr` fügt einen Ordner in den Quellen hinzu, zeigt eine
Datei im Dateimanager des PCs (protokolliert, nicht gestartet), bestätigt lebhafte
Bewegung und öffnet die Tabs Teleport, Quellen und Einstellungen mit den
Fenstern des Fensters im Panel: C 2, nie verschleiert. Die CI lässt die 17 Schritte
durch das simulierte Headset von Monado laufen (`--vr --script`) und hält jedes gezeichnete und gemessene Bild
und jeden gemachten Schritt fest. Seine Augen sind 102 x 102 Pixel
über 90 Grad - etwa ein Pixel pro Grad, ein Zehntel von dem jedes Headsets - und
dort greift der Blitzschutz 13 bis 16 Mal pro Lauf ein, jedes Mal an der Lichtsäule eines Suchtreffers
(das Licht der verschleierten Zelle 0,6 - 0,85, sich um
0,1 - 0,17 ändernd, während der Kopf ein Zehntelgrad pro Bild treibt): bei einer Zelle von
einem Pixel kann er die scharfe Kante der Säule nicht an der Bewegung des Kopfes ausrichten
und verschleiert auf der sicheren Seite. Die CI meldet diese Eingriffe als Warnungen - kein
Messgerät auf dieser Runtime kann die Bilder unabhängig lesen - und begrenzt
sie: mehr als 20 Eingriffe oder 200 verschleierte Bilder in einem Lauf lassen sie fehlschlagen (13
und 137 zur Zeit von Review 12), ebenso ein weggegangener Thread des Blitzschutzes. Die
Sitzung lässt den Blitzschutz in einem eigenen Thread laufen, wie es ein Headset tut; das headless
Skript wird ebenso gehalten
(`the_whole_program_in_vr_on_the_guard_s_thread_is_calm`), und mit
mitten im Skript beendetem Thread (`a_guard_gone_veils_the_whole_picture_and_ends_vr`)
und mit flackerndem Tracking (`tracking_gaps_hold_the_last_pose_and_stay_calm`). Die Blitzregel wird dort gehalten, wo das Messgerät sie liest - die
headless Läufe oben, bei 72 bis 120 Hz und 1,8 Pixeln pro Grad oder mehr,
und bei Monados eigener Größe, Feld und 20 Hz (dort nie verschleiert, C 2).

Drei Dinge, die der Lauf des ganzen Programms fand und die an ihrer
Ursache geändert wurden (der Blitzschutz unverändert) - und, nach der Bestätigung von Review 12, zwei
weitere:

- **Die Säulen der Suche ändern sich ruhig.** Jede auf der Tastatur des Panels getippte Taste
  ersetzte die Suche: jede Lichtsäule ging auf einmal aus und
  kam wieder, als Treffer gefunden wurden - mit 4,5 Tasten pro Sekunde getippt, ungeschützt C
  4 / 6 und 284 Eingriffe (L-4). In einem Headset ändern sich die Säulen jetzt
  höchstens zweimal pro Sekunde, und die einer neuen Suche nehmen den Platz der alten erst ein,
  wenn sie etwas gefunden hat oder fertig ist: nie verschleiert, C 3
  (`typing_a_search_is_calm`).
- **Der Maßstab der Stadt auf der Uhr des Aussehens.** Ein Lauf, der die größte Datei einer Insel wachsen lässt,
  ordnet die ganze Stadt auf einmal neu an, wenn sich der Maßstab verschiebt
  (wahre Größe, logarithmisch); in einem Headset wartet diese Änderung jetzt, bis sie auf der
  Uhr des Aussehens dran ist, wie jede Änderung der Höhen (I-3).

- **Die Höhen ändern sich in einem Headset sofort.** Im Fenster lässt eine Änderung
  der Höhen (B) oder des eigenen Maßstabs jeder Insel die Gebäude über 1,2 s wachsen und schrumpfen. In einem Headset
  steht der Spieler mitten unter ihnen: die Gebäude neben dem Auge, die daran vorbeiwuchsen, fegten ihre beleuchteten Kanten über
  die untere Ansicht - C 13 auf dem Display *mit* dem Schleier des Blitzschutzes, 1688
  Mal eingegriffen. In einem Headset kommen die neuen Höhen jetzt sofort, eine Änderung
  des Bildes wie der Schnitt eines Teleports, auf der Uhr des Aussehens (höchstens zwei pro Sekunde):
  C 2, nie verschleiert. Die Höhen und „jede
  Insel mit eigenem Maßstab“ (und „Gebäude nach dem Platz auf dem Datenträger bemessen“) im Einstellungen-Tab ließen sie noch über
  1,2 s wachsen, außerhalb der Uhr des Aussehens - C 12 - 14 (Review 12, H-2); sie gehen jetzt
  genauso, vom Skript gehalten, mit den über den Einstellungen-Tab geänderten Höhen
  (`the_whole_program_in_vr_with_the_settings_tab_is_calm`).
- **Das Panel wird über seine Grundfläche gefiltert.** Eine Bildlaufleiste, die kam und
  ging, änderte das Layout des Panels in jedem zweiten Bild (Text, der mit
  der halben Bildrate flimmert), und die Textur des Panels, kleiner gezeigt als sie selbst ist
  (ein Auge mit niedriger Auflösung, das niedrige Detail, ein weit entferntes Panel), nahm ein Texel
  eines Buchstabens hier und ein anderes dort, wenn der Kopf sich um einen Millimeter bewegte:
  pixelfeines Flimmern, feiner als die Gradzellen des Blitzschutzes - das Messgerät
  las C 14 - 17, sein strenger Anteil pro Pixel 0,83 (die Regel scheitert bei
  0,25). Die Bildlaufleiste steht jetzt immer; panel.wgsl mittelt so viele
  Taps, wie Texel ein Pixel deckt (bis zu 16 in jede Richtung): C 2 - 3, strenger Anteil
  0,05 - 0,09.
- **Eine Bildrate weit unter der des Headsets.** Auf dem simulierten Headset von Monado
  zeichnete die CI zeitweise etwa zehn Bilder pro Sekunde (ein Debug-Build auf lavapipe;
  die Rate der Runtime ist zwanzig), und der Blitzschutz griff beim Wiegen des Kopfes ein:
  bei zehn Bildern pro Sekunde springen die beleuchteten Kanten der nahen Gebäude um mehrere
  Pixel pro Bild, wenn sich der Kopf um 5 cm bewegt - das unverschleierte Bild liest dort C 10
  (C 1 bei zwanzig, nie verschleiert). Das ist der Blitzschutz, der verschleiert, was
  bei dieser Rate blitzt, wie es sein soll; er kompensiert die Drehung des Kopfes, nicht
  seine Seitwärtsbewegung. Die Sitzungen der CI sind optimiert gebaut und behalten die
  Rate der Runtime; ein Headset läuft mit 72 - 120 Hz, wo dasselbe Wiegen im
  Lauf des ganzen Programms C 2 liest, Schnitte eingeschlossen, nie verschleiert.

- **Die Glyphen des Regens weichen ihrem mittleren Licht, wenn sie winzig sind.** Auf dem
  simulierten Headset von Monado in der CI (102 x 102 Pixel pro Auge über 90
  Grad: etwa ein Pixel pro Grad) griff der Blitzschutz vor dieser Änderung 4 bis 16 Mal pro
  Lauf ein, während das Messgerät C 1 - 2 las: die Zelle einer Regenglyphe ist 1,4 Grad, also
  lagen ihre 5 x 7 Punkte weit unter einem Pixel, und jedes Pixel nahm einen Punkt
  von ihnen - auf einem Punkt oder nicht, je nachdem, wie der Kopf um ein Hundertstelgrad wiegte.
  Jetzt weicht eine Zelle unter sieben Pixeln ihrem mittleren Licht (ganz unter
  drei): der Regen nie verschleiert, der strenge Anteil des Messgeräts pro Pixel 0,11
  -> 0,02. Worauf der Blitzschutz dort noch eingreift, sind die Säulen der Suchtreffer,
  oben.
  Ab einer Zelle von sieben Pixeln - eine Stadtansicht von 327 Pixeln Höhe oder mehr, jede
  Fenstergröße, bei der das Fenster gemessen wird - ist der Regen genau wie zuvor.

**Lebhafte Bewegung wird in VR nicht angeboten.** Gemessen wie die Designs
(`vivid_motion_in_vr`, die drei Designs bei 72, 90 und 120 Hz, ungeschützt):
bei umsehendem oder sich drehendem Kopf ist die Lesart der Welt - die in VR
gehaltene - **C 3 bis 51** (der ruhige Look: C 0); bei stillem Kopf und
in den Flügen liest es C 0 - 4. VR zeichnet den ruhigen Look, was auch immer die
Einstellung des Fensters sagt; der Blitzschutz ist unverändert.

**In VR nicht behauptet.** VR ist noch nicht auf einem echten Headset gelaufen. Dies sind
die Bilder der Augen, wie das Programm sie in Testgrößen zeichnet, auf einem Software-
Renderer, nicht auf einem Headset. Die Stadt, die Designs und das ganze Programm werden
bei 72, 90 und 120 Hz gemessen; bei den 80 Hz der Quest und den 144
Hz des Index nur die eigenen Testbilder des Blitzschutzes (oben), nicht die Stadt oder die
Designs. Und: was die Linsen
tun, die Helligkeit eines Panels (die Nits eines Headsets) und sein Low-Persistence-
Stroboskop werden nicht gemessen. Was die Runtime nach dem Programm tut - ihre
eigenen Menüs und Overlays, die Begrenzung oder der Passthrough, der gezeigt wird, wenn der Spieler
den Spielbereich verlässt, ihre Reprojektion (ATW, ASW) - liegt außerhalb des Blitzschutzes.
Die Lesart des Displays bei den eigenen schnellen Drehungen des Kopfes über hohem Kontrast
(die letzte Zeile der Tabelle) wird nicht gehalten. Detail, das feiner ist als die Gradzellen des Blitzschutzes,
muss das Messgerät finden, nicht der Blitzschutz; und bei sich drehendem Kopf kann ein
Muster aus ein bis zwei Grad breiten Feldern, das umschlägt, für ihn wie Bewegung wirken
(das letzte Bild jeder Zelle wird zwischen Zellen gelesen, was erlaubt, was das
von einer sich bewegenden Kante verpassen kann). Bei schnell geschütteltem Kopf (20 Grad in jede Richtung zweimal pro Sekunde, bis zu
250 Grad pro Sekunde) bei 72 Hz über einem Blitz können sich die Schleier der beiden Augen bei
demselben Winkel in einem Bild am weichen Rand eines Schleiers um bis zu 0,58 unterscheiden (der
Schleier jedes Auges wird aus der Pose des Kopfes seines eigenen Moments gelegt); binokularer
Komfort unter dem Schleier ist eine Frage für ein Headset (Bestätigung von Review 12,
I-2; wie vor Review 12). Feine Textur - Streifen oder Felder, feiner als ein
oder zwei Grad - erzeugt bei den 2,7 Pixeln pro Grad der Tests Aliasing, also wird ein Blitz
darüber hier nur bei stillem Kopf gehalten (I-1). Wenn du oder jemand, der zusieht, Epilepsie hat oder
sich unwohl fühlt, nimm das Headset ab.

## Nicht behauptet

Die Tests decken die obigen Szenen ab, gerendert vom Software-Renderer von Mesa
(llvmpipe) und vom Messgerät aus den gerenderten Bildern gelesen - nicht eine echte
GPU, nicht ein echter Bildschirm. Der Blitzschutz sieht das Bild in Zellen von 16 Pixeln
(ab 2560 x 1600 größer): ein feineres Muster (Felder von wenigen
Pixeln) gleicht sich innerhalb einer Zelle aus und wird von ihm nicht gesehen - die Stadt zeichnet
keines, das blitzt (ihr feines Detail wird durch seine Geschwindigkeit beruhigt); ein solches
Muster muss in einem Test das Messgerät finden. Solange die Ansicht sich bewegt, richtet der
Blitzschutz jedes Feld des letzten Bildes an diesem aus (eine Verschiebung um
bis zu drei Zellen in jede Richtung) und zählt nur die Zellen, die die Verschiebung nicht
erklärt: ein Muster aus Feldern, schmaler als etwa acht Zellen, das
hinter einer bewegten Ansicht umschlägt, kann für ihn wie Bewegung aussehen - solange die Ansicht
still steht, wird es bei jeder Größe ab einer Zelle gefangen. Der Blitzschutz behandelt dichtes
Detail, das vorbeizieht, als Bewegung (von Haus aus: beleuchtete Dinge, die sich bewegen, sind
kein Blitz); dass eine solche Bewegung innerhalb der Regel bleibt, ist die Arbeit der Beruhigung
und ist das, was die obigen Tests messen, bei den genannten Bildraten und Fenstergrößen;
eine schnellere Drehung, ein größerer Bildschirm als 2560 x 1600 oder eine andere
Bildrate als diese wird nicht gemessen.

Die Helligkeit eines Monitors, ein sehr großer Bildschirm aus kurzer Entfernung oder eine GPU, die
anders rendert, werden nicht gemessen. Wenn du oder jemand, der zusieht,
Epilepsie hat oder sich unwohl fühlt, hör auf.
