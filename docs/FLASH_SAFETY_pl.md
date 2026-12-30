[English](FLASH_SAFETY.md) · [Deutsch](FLASH_SAFETY_de.md) · **Polski** · [Español](FLASH_SAFETY_es.md)

# Światłoczułość

Z powrotem do [README](../README_pl.md).

Miasto się porusza: cyfrowy deszcz pada, kamera leci, teleport
wygina obraz, trafienia wyszukiwania powoli oddychają. Tu opisano, co zrobiono, żeby obraz nie
błyskał, i czego się nie twierdzi:

## Z założenia

- **Żadnych twardych cięć całego obrazu.** Loty rozpędzają się i hamują łagodnie; teleport
  zdarza się najwyżej dwa razy na sekundę, jego warp to krótka smuga i niewielkie
  poszerzenie widoku, nie biały błysk.
- **Powolne światło.** Wieże procesorów podążają za obciążeniem, wygładzonym w ciągu sekundy;
  poświata wybranego budynku oddycha z częstotliwością 0,4 Hz, słupy wyszukiwania z
  0,3 Hz, obie daleko w granicach reguły; glify deszczu zmieniają się komórka po
  komórce, co sekundę lub dwie.
- **Żadnej nasyconej czerwieni.** Żaden kolor budynku nie jest nasyconą czerwienią (test sprawdza
  motyw); foldery, których nie da się odczytać, są bursztynowe.
- **Nieruchome linie skanowania.** Nigdy się nie poruszają ani nie migoczą.
- **Spokój tam, gdzie coś przesuwa się obok, przy każdej liczbie klatek.** Szczegół powtarzający się
  co kilka pikseli - oświetlone okna, kropki dalekich ścian i dachów, kod
  na wieżach, poświata krawędzi, słupy wyszukiwania, glify deszczu przy
  obrocie - błyska w każdym pikselu, nad którym przechodzi, tak często, jak
  przechodzi: jego prędkość na ekranie w pikselach na sekundę podzielona przez jego rozmiar w
  pikselach. Shader miasta oblicza to dla każdego punktu (z
  prędkości oka i obrotu widoku, w każdym kierunku lotu - także
  prosto przed siebie, gdzie obraz wyrasta z punktu, do którego się leci)
  i od półtora przejścia na sekundę ustępuje szczegółowi miejsca jego średniemu światłu, całkowicie od trzech i pół
  (siedem przejść: ponad sześć z reguły). Bliskie duże ściany zachowują swój szczegół; gęste miasto pod
  szybkim lotem lub nurkowaniem zachowuje swoje kolory i średnie światło, nie swój
  blask. Mierzy się to w pikselach na sekundę, więc obowiązuje tak samo przy
  60, 120 lub 240 klatkach na sekundę - wyświetlacz pokazuje to, co jest na ekranie, przy
  każdym odświeżeniu, a drobny szczegół przesuwający się z szybkością 30 klatek na
  sekundę jest próbkowany zbyt grubo, by pokazać to, co pokazuje ekran 60 Hz. Ruch
  widoku jest śledzony w ciągu kilku klatek od jego początku (uspokojenie
  jest od pierwszych klatek nurkowania lub obrotu) i puszczany w ciągu
  pół sekundy. A gdy widok się porusza (obrót klawiszem Q lub E, lot
  obok bliskich rzeczy, kółko - nie powolny dryf), pokazywany obraz jest
  mieszany z własną powolną średnią (jedna trzecia sekundy; od
  zera do 55 %, w miarę jak ruch rośnie - mieszanie przy obrocie jest tam w ciągu kilku
  klatek, przy podróży jest łagodnie wprowadzane, w obu przypadkach trzymane pół sekundy, zanim
  puści, żeby pauza albo obrót wstecz nie powodował pulsowania obrazu między ostrym
  a zmieszanym): duże kształty - ściany wież
  i ich kontury na tle nieba - przemiatają każdy piksel mniej ostro, trochę
  jak rozmycie ruchu. Bez tego obrót przy 120 klatkach na sekundę przemiatał
  jedną czwartą pola w 40 ms jedenaście razy na sekundę według miernika; z
  tym - ani razu. Q i
  E obracają o 45° na sekundę (80° z Shift). Loty kończą się z dala od wież i
  rozpędzają się oraz hamują łagodnie; zoom orbity zatrzymuje się nad dachem i zbliża lub oddala najwyżej dwukrotnie na sekundę, choćby kółko było kręcone jak najmocniej (równy zoom, nie
  miasto skaczące ząbek po ząbku; ząbki ustawiają jego cel najwyżej pół sekundy
  zoomu naprzód - kółko kręcone swobodnie, setki ząbków na sekundę,
  zoomuje tak jak równe i zatrzymuje się wkrótce po nim); wycieczka demo
  leci wolniej, niż robi to „Mniej ruchu”, jeden lot do każdego trafienia wyszukiwania.
  Świecące obrysy, które przepływają częściej niż trzy i pół raza na
  sekundę, nie są w ogóle rysowane; ich światło zostaje jako słaby ton
  ściany. Do wersji 0.2.2 zostawała jedna siódma każdej linii, dość jasna,
  by błyskać: obrót tuż obok rzędu wysokich, ciasno stojących wież dawał w
  jednym miejscu C 4 - 6, a w teście z losowym wejściem C 8 (reguła
  pozwala na sześć). Strażnik nie może tego wyłapać - jego komórki
  zachowują średnią, gdy taki grzebień linii przez nie przechodzi - więc
  miasto nie może go rysować.
- **Okno takie, jak pokazuje je ekran 60 Hz, przy każdej częstotliwości odświeżania.** Każda
  pokazana klatka - całe okno: miasto i wszystko, co egui rysuje nad nim i obok niego, tekst, podświetlenia, pole wyszukiwania, inspektor
  - jest mieszana z ostatnią pokazaną o udział klatki w jednej
  sześćdziesiątej sekundy (cała przy 60 Hz lub wolniej, połowa przy 120, jedna
  czwarta przy 240; nieruchomy obraz jest pokazywany taki, jaki jest; cięcie zaczyna od nowa;
  „Żywy ruch” zachowuje ostre klatki): drobny przemiatany szczegół - oświetlone
  okna i krawędzie pod zoomem - jest uspokajany ku temu, co pokazuje ekran 60 Hz. Jest uspokajany, nie usuwany: obraz, który zmienia się z każdą
  klatką, nadal waha się o jedną trzecią swojego kontrastu przy 120 Hz i o dwie
  trzecie przy 75 Hz - strażnik błysków obserwuje w tym celu pokazaną klatkę (zob.
  Strażnik błysków). Mieszanie jest wykładnicze, nie okno jednej
  sześćdziesiątej: zmiana nadal pokazuje ślad tego, co było przed nią, po jednej
  sześćdziesiątej sekundy - około jednej trzeciej przy 240 Hz (32 %), jednej czwartej przy
  120 - jedną dziesiątą po jednej trzydziestej (10 %, 6 %) i nic do zobaczenia po jednej
  dwudziestej (3 %, 2 %; stała czasowa wynosi 14,5 ms przy 240 Hz, 12 ms przy
  120).
  Na ekranie 240 Hz zmiana okna jest pełna w dziewięciu dziesiątych
  po około 33 ms, gdy ekran 60 Hz pokazuje ją w jednej swojej klatce:
  blady ślad, cena za brak migotania szybszego niż 60 Hz. Review 9 stwierdziło, że kółko kręcone z szybkością 240
  ząbków na sekundę odczytuje C 11 przy 240 Hz w oknie o połowie ekranu
  (C 0 przy 60 Hz: tak szybkie migotanie nie jest pokazywane przy 60 Hz) - komórki strażnika
  o rozmiarze 16 pikseli uśredniają je, więc nigdy nie było zasłonięte; teraz C 0.
- **Zmiany wyglądu mieszane na mapie, natychmiastowe w locie.** Wysokości
  (panorama, logarytmiczne, rzeczywisty rozmiar) i kolory (według typu,
  według dostępu) zmieniają się w ciągu 1,2 s na mapie (orbita), gdy widok
  stoi, wysokości i kolory mieszane, i najwyżej dwa razy na sekundę:
  przytrzymane B lub P czeka na swoją kolej (test naciska P co 0,15 s i
  trzyma niechroniony obraz przy mierniku). W swobodnym locie, gdy widok
  się porusza, oraz w goglach nowe wysokości pojawiają się od razu, jako jedna
  zmiana obrazu (same nowe kolory nadal się mieszają), a trwający wzrost
  kończy się natychmiast, gdy widok zaczyna się ruszać: budynki rosnące obok oka w locie przeciągają swoje
  świecące krawędzie przez widok wiele razy na sekundę (do wersji 0.2.2
  taki lot dawał odczyt C 17 - reguła dopuszcza sześć - a strażnik nie
  widział tak cienkich linii).
- **Żadnego wyskakiwania.** Daleka dzielnica, która otwiera się w swoje budynki lub
  zamyka w jeden blok, robi to w ciągu jednej trzeciej sekundy: blok
  zapada się w swoją podłogę, podczas gdy budynki wyrastają z jego wierzchu, w jego
  kolorze i jego świetle, do własnych - nic nie pojawia się ani nie znika
  naraz; wysoko dzielnica musi przekroczyć swój próg o jedną czwartą,
  zanim się zmieni.
- **Przeglądarka jest chroniona tak jak miasto.** To, co egui rysuje nad
  miastem - panel przeglądarki i jego linia, nazwy - jest rysowane przez
  renderer miasta do osobnego obrazu i nakładane na scenę, zanim zmierzy go
  strażnik (`src/app/overlay.rs`): strażnik
  mierzy, uśrednia i zasłania panel tak jak wieże. Jego
  zawartość stoi w miejscu (nie jest odtwarzane żadne wideo ani animowany obraz). Nowy
  plik jest pokazywany najwyżej dwa razy na sekundę i pojawia się płynnie w ciągu 0,3 s, więc
  otwieranie czarnobiałych obrazów jeden po drugim tak szybko, jak idą klawisze,
  mieści się w regule (test robi to dziesięć razy na sekundę: 3
  przejścia w sekundzie; 10 bez ograniczenia). Przewinięcie lub strona
  klawiszami albo przyciskami jest pokazywana najwyżej co pół sekundy - powtórzenia przytrzymanego
  klawisza się sumują - i płynnie przechodzi w ciągu 0,3 s: wzór, który
  odwraca się z każdym skokiem (połowa panelu jaśnieje, gdy połowa ciemnieje,
  liczy się jako dwa przejścia), odwraca się najwyżej dwa razy na sekundę. Review 8 stwierdziło,
  że plik z paskami (wiersz bloków, pusty wiersz) przewijany
  przytrzymaną strzałką odczytywał 30 przejść na sekundę: panel był wtedy rysowany
  po strażniku, a każde powtórzenie klawisza przesuwało go o wiersz.
  `tests/viewer_flash.rs` trzyma przytrzymane klawisze na paskach z tekstu, Markdownu,
  zrzutu szesnastkowego, stron PDF i tabel SQLite oraz kółko przy mierniku:
  paski z przytrzymaną strzałką w dół przy 30 i 20 naciśnięciach na sekundę odczytują C 5 i
  3, pasma z Page Down przy 30 i 15 C 2 i 4 (review 8: 30, 20, 22
  i 11), Markdown C 5, zrzut szesnastkowy C 0, kółko na paskach C 1
  (strażnik je zasłania), paski przy 240 klatkach na sekundę C 1; strony PDF
  i tabele przewracane przytrzymaniem lub jednokrotnie co pół sekundy C 0 (ich gęste strony
  wypełniają niewielką część panelu - słabe sprawdzenie). Każda obrona z osobna utrzymuje też
  dwa najgorsze: strażnik z skokiem każdego klawisza pokazanym naraz C 3
  (zasłonięte), odstępy i ich płynne przejście przy wyłączonym strażniku C 4 i 2.
  Proza przewijana kółkiem lub Page Down nigdy nie jest zasłaniana.
- **Całe okno to jedna chroniona klatka.** Obraz miasta obejmuje
  całe okno, miasto na swoim miejscu; wszystko, co rysuje egui - paski,
  inspektor, panel przeglądarki, nazwy, pomoc, ustawienia,
  źródła, okna dialogowe, menu, podpowiedzi i komunikaty - jest pobierane od egui w
  jego własnej kolejności i rysowane nad nim przez renderer miasta, a strażnik
  mierzy, uśrednia i zasłania tę klatkę: żadna część okna nie jest
  rysowana po strażniku (review 9 stwierdziło, że podgląd inspektora i
  okno pomocy są poza nim: N przytrzymane przez białe strony odczytywało C 40, przytrzymane H
  C 20). Oprócz strażnika to, co zmienia okno jako całość, jest
  rozstawiane w czasie i płynnie przechodzi, zanim strażnik musi zadziałać, na jednym zegarze dla wszystkich: okno
  lub widok otwierane albo zamykane - klawiszem, kliknięciem na pasku, własnym
  przyciskiem zamknięcia lub Esc (własne przyciski Zamknij i Anuluj przeglądarki oraz
  Pokaż tutaj inspektora działają od razu, płynnie przechodząc: otwieranie jest
  rozstawiane przez własne pół sekundy przeglądarki; review 11 odczytało C 0 dla obu, klikanych
  7,5 razy na sekundę) - podgląd inspektora podmieniany (ostatni
  zostaje, aż następny będzie gotowy), strona przeglądarki przewrócona lub jej
  panel przeniesiony na drugą stronę - każde płynnie przechodzi w ciągu 0,3 s, a
  następne przychodzi najwcześniej pół sekundy po ostatnim, cokolwiek to
  jest, więc razem zmieniają okno najwyżej dwa razy na sekundę (każde
  na własnym zegarze mogłyby dojść do czterech; losowe wejście review 9 odczytało
  C 4). Dwie zmiany nie są rozstawiane, tylko płynnie przechodzą, każda od tego, co
  jest pokazane: tryb anonimowy (F9: ukrywanie nazw nigdy nie czeka) i wybór
  budynku (kliknięcie wybiera od razu; podgląd, który przynosi, czeka na swoją
  kolej). Przytrzymany klawisz otwiera lub zamyka okno nie więcej niż raz (tylko N
  i Enter, następne trafienie wyszukiwania, idą dalej z powtarzaniem klawisza); okno
  poproszone o otwarcie lub zamknięcie przed swoją kolejką czeka na nią jako żądany
  stan, nigdy jako przełącznik - poproszone o odwrotność, nic nie czeka, a Esc cofa
  okno poproszone o otwarcie, zanim się otworzy (review 10: zakolejkowane H otwierało
  pomoc ponownie po Esc). Przy
  klatce, której nowego obrazu egui jeszcze nie zamieniło w teksturę, rysunek ostatniej
  klatki zostaje o jedną klatkę dłużej (najwyżej trzy: tekstura, która
  nigdy nie przychodzi, pomija swój obraz, okno nigdy nie zamarza na
  starej klatce) - egui nigdy nie rysuje go samo,
  co pokazywało nowy obraz od razu, a potem wygaszało go z
  niczego (białe i czarne podglądy odczytywały tak C 6; teraz C 2).
  `tests/flash_ui.rs` trzyma N przytrzymane przez białe skany i przytrzymane H przy
  60, 120 i 240 klatkach na sekundę w trzech oknach przy mierniku oraz
  losowe wejście - klawisze stukane i przytrzymane, kółko kręcone, kliknięcia - przy 60
  i 240 klatkach na sekundę na najwyżej C 3 (każda klatka czeka na
  podgląd lub widok, który jest czytany, pomiar strażnika przychodzi dokładnie klatkę
  później, a poziom szczegółowości podąża za stałym czasem klatki, więc to samo
  wejście odczytuje to samo na każdej maszynie: przed review 10 odczyt w tle, który wylądował klatkę wcześniej lub później, przesuwał go między 2 a 4).
- **Wyglądy dotrzymują reguły same** (zob. [Wyglądy](#wyglądy)): tekst Datastream, jego strumienie i
  neonowe linie Lightgrid są rysowane tak, że obraz mieści się w regule
  przy wyłączonym strażniku.
- **Mniej ruchu** (Ustawienia) zatrzymuje deszcz, kod na wieżach i
  warp oraz spowalnia loty; w Datastream zatrzymuje strumienie
  i glify, a każdy wygląd leci wtedy klasycznie, bez przechyłu.
  Wycieczka demo leci też w tym wolniejszym tempie, bez warpu.

## Strażnik błysków

Tak jak w axross-amp, na wyjściu (`src/flash.rs`, `src/render/post.wgsl`):

- Pokazany obraz jest mierzony na GPU na siatce komórek 16 x
  16 pikseli w każdym oknie (80 x 50 przy 1280 x 800, 40 x 27 w najmniejszym
  oknie, 640 x 420; od 2560 x 1600 komórki rosną): średnia
  luminancja względna każdej komórki po jej pikselach i wartość nasyconej czerwieni (definicje
  z WCAG), odczytywane dwie klatki później. Powyżej 60 Hz strażnik
  ocenia dwa obrazy i zasłania według gorszego: klatka sprzed
  mieszania 60 Hz (mieszanie cofnięte dokładnie, piksel po pikselu: to, co pokazuje ekran 60 Hz), brana raz na jedną sześćdziesiątą sekundy, pozostały czas
  przenoszony na następną - więc przy każdej częstotliwości odświeżania ocenia te klatki, które
  ocenia przy 60 Hz - oraz każda pokazana klatka (te klatki znów zmieszane
  tak, jak miesza je ekran). Pierwsza łapie błysk w locie
  (review 10: mierzony tylko na zmieszanym obrazie, skok docierał do
  strażnika przez kilka klatek i nic nie zmieniało się „w miejscu” w locie -
  przy 120 i 240 Hz stroboskop za lotem odczytywał C 11, szachownica
  31, kwadrat 21, żadne zasłonięte); druga łapie to, co zmienia się z
  każdą klatką, co klatki brane w odstępie jednej sześćdziesiątej widzą zawsze w
  tej samej fazie (review 11: migotanie z częstotliwością klatek odczytywało C 75 przy 75 Hz,
  25 przy 120 - 120 w locie - 25 przy 240, żadne zasłonięte). Mierzony klatka po
  klatce niezmieszany, strażnik widział szybki szczegół, który mieszanie uspokaja, i
  zasłaniał zwykłe wejście trzy klatki na cztery przy 240 Hz. Zasłona leży na
  pokazanym obrazie. Zmiana rozmiaru, która zmienia siatkę, przenosi
  strażnika na nową - historia i zasłona każdej komórki z
  najbliższej starej komórki, przejścia każdego pola z najbliższego starego pola
  - a klatka zmierzona przed zmianą rozmiaru jest przenoszona na nową siatkę
  (review 11: zaczynając od nowa, strażnik tracił swoją zasłonę i to, co
  widział; stroboskop ze zmianą rozmiaru okna co 8 klatek przy 240 Hz odczytywał
  C 21, żadne zasłonięte - teraz C 0).
- Tam, gdzie rysunek egui pokrywa większość komórki (panel przeglądarki), jej
  górna i dolna połowa są mierzone również, a dla reguły jednoczesności
  poniżej komórka liczy się jako jej dwie połowy: wiersze tekstu w odstępie 15 pikseli,
  które odwracają się przy przewinięciu o wiersz, zostawiają średnią 16-pikselowej komórki prawie
  tam, gdzie była, ale wahają jej połowami (nad miastem połowy są
  średnią komórki, a strażnik liczy tak jak zawsze). Taka komórka nie jest też
  dopasowywana do ruchu widoku: panel nie porusza się razem z
  widokiem, a jego tekst przewijany, gdy kamera jeszcze się uspokaja, nie jest
  ruchem, który dałoby się wytłumaczyć.
- Każda komórka jest śledzona z histerezą: przejście to wahnięcie o 0,1
  lub więcej, którego ciemniejszy koniec jest poniżej 0,8 (lub 20 w wartości czerwieni).
- *Pole* to jedna trzecia obrazu w każdą stronę (widok 10°, gdy miasto
  wypełnia ekran), z krokiem jednej dwunastej. Robi przejście, na przemian ze
  swoim ostatnim, gdy jedna czwarta jego komórek robi przejście w jedną stronę
  jednocześnie (w ciągu 40 ms, tak jak liczą WCAG i miernik) - cokolwiek robi
  reszta pola: jedna czwarta jaśniejąca, gdy inna czwarta
  ciemnieje (szachownica odwracająca się, dwie połowy na zmianę), jest również
  przejściem.
- Gdy widok się porusza (lot, obrót, zoom: okno mówi o tym
  strażnikowi), zmiana komórki liczy się tylko tam, gdzie poruszający się obraz jej nie
  wyjaśnia: każde pole wcześniejszej klatki jest przesuwane tak, by jak najlepiej pasowało do tej,
  a komórka, która zmieniła się o tyle samo po przesunięciu,
  zmieniła się w miejscu. Wcześniejsza klatka to ostatnia, którą strażnik wziął - jedna
  sześćdziesiąta sekundy wstecz powyżej 60 Hz (zob. wyżej); testowe obrazy w locie
  działają przy 60, 120 i 240 Hz. Stroboskop, błyskający kwadrat, wzór odwracający się
  za lotem są w miejscu; miasto przesuwające się obok nie. Dopasowywane jest tylko
  przesunięcie - zdrowy przypadek, obrót lub panoramowanie: zoom to nie darmowa
  przepustka (do review 9 próbowano też obrazu powiększonego lub zmniejszonego wokół jego środka,
  a kółko kręcone z szybkością 240 klatek na sekundę błyskało niezasłonięte),
  a rysunku egui, który nie porusza się z widokiem, nigdy się nie
  dopasowuje.
- Gdy widok stoi, pole robi też przejście, gdy w ciągu 100 ms więcej
  jego komórek zmienia się w jedną stronę niż w drugą o jedną czwartą pola
  i jego średnia wahnie się w tę stronę (błysk, który narasta przez kilka klatek).
- Tam, gdzie rysunek egui zakrywa ćwierć pola lub więcej, dwa jego
  przejścia w ciągu jednej piątej sekundy od razu kładą na nie zasłonę
  (95 %): nic, co okno robi samo, nie zmienia go tak szybko dwa razy - jego
  zmiany dzieli pół sekundy - a treść skacząca pod kółkiem myszy tak.
  Pomiar jest odczytywany klatkę lub dwie później, więc przy treści, która
  zmienia się z każdą klatką, kilka przejść jeszcze przechodzi, zanim
  zasłona się pojawi; równomiernie przewijany tekst z pełnych bloków też
  jest zasłaniany.
- Dopóki kółko myszy lub przeciąganie działa na rysunek okna (nie na
  miasto), zakryte nim pole dostaje zasłonę przy pierwszym przejściu.
- Płynne przejście zaczyna się od tego, co renderer narysował ostatnio:
  klatka, która nigdy nie zostaje narysowana (egui rozkłada okno dwa razy przy pierwszym
  otwarciu), nie może przywrócić starszego obrazu.
- Tam, gdzie pole zrobiło cztery przejścia w ostatniej sekundzie, strażnik
  kładzie na nie zasłonę z miękkimi brzegami: obraz jest tam mieszany
  ku własnej powolnej średniej (jedna trzecia sekundy), w 85 % (95 % od
  sześciu), przyciemniony najwyżej o 40 % - nigdy czarny, miasto pozostaje w zasięgu wzroku - i
  zdejmowana sekundę po minięciu niebezpieczeństwa. `AFM_GUARD_TRACE=1` wypisuje
  każde przejście pola.

## Zmierzone

`tests/flash.rs` renderuje okno klatka po klatce i trzyma klatki przy
niezależnym mierniku (`tests/support/m11.rs`, z axross-amp: w każdej
sekundzie najwyżej sześć przejść pola - jednej trzeciej obrazu w
każdą stronę - gdzie jedna czwarta jego pikseli waha się o 0,1 lub więcej w luminancji w jedną
stronę w ciągu 40 ms; i nasycona czerwień tak samo).

**Co pokazuje ekran.** Prawdziwe ekrany odświeżają się od 60 do 240 razy na sekundę,
a drobny szczegół przesuwający się obok jest próbkowany z tą częstotliwością: przy 30 klatkach na
sekundę przyspieszony lot odczytywał C 1, gdzie przy 60 odczytywał 31 (review 7). Dlatego
pokazany obraz - zasłonięty lub nie - jest trzymany przy mierniku przy 60, 120 i
240 klatkach na sekundę, w oknie domyślnym (1280 x 800), najmniejszym, jakie
program dopuszcza (640 x 420) i połowie ekranu laptopa 1366 x 768
(683 x 700), dla lotu wysoko nad 200 000 plików (W), przyspieszonego lotu
(Shift+W), przytrzymanych Q i Shift+E, kółka kręconego o ząbek co jedną sześćdziesiątą sekundy
i kręconego swobodnie (240 ząbków na sekundę, jeden i dwa wiersze na
ząbek), teleportu co 1,5 s -
i wycieczki demo (jej pierwsze 30 s,
oferowanej przy pierwszym uruchomieniu) przy 60, 120 i 240 w oknie domyślnym i
przy 60 w dwóch małych. Adaptacyjny poziom szczegółowości podąża w tych przebiegach za
stałym czasem klatki (wolnym, jak renderera programowego),
nie za zegarem ściennym: ten sam odczyt na zajętej maszynie co na bezczynnej. `tests/flash_ui.rs` dodaje własne zmiany okna w tych samych dziewięciu
ustawieniach (N przytrzymane przez białe skany, H przytrzymane) i losowe wejście przy 240
Hz. Każdy przypadek mieści się w regule, jak pokazano (C najwyżej sześć):

| Scena | Okno | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| lot (W) | 1280 x 800 | C 0 | C 0 | C 0 |
| lot (W) | 640 x 420 | C 0 | C 0 | C 0 |
| lot (W) | 683 x 700 | C 0 | C 0 | C 0 |
| przyspieszony (Shift+W) | 1280 x 800 | C 0 | C 0 | C 0 |
| przyspieszony (Shift+W) | 640 x 420 | C 0 | C 0 | C 0 |
| przyspieszony (Shift+W) | 683 x 700 | C 0 | C 0 | C 0 |
| Q przytrzymane | 1280 x 800 | C 0 | C 0 | C 0 |
| Q przytrzymane | 640 x 420 | C 0 | C 0 | C 0 |
| Q przytrzymane | 683 x 700 | C 0 | C 0 | C 0 |
| Shift+E przytrzymane | 1280 x 800 | C 0 | C 0 | C 0 |
| Shift+E przytrzymane | 640 x 420 | C 0 | C 0 | C 0 |
| Shift+E przytrzymane | 683 x 700 | C 0 | C 0 | C 0 |
| kółko | 1280 x 800 | C 0 | C 0 | C 0 |
| kółko | 640 x 420 | C 0 | C 0 | C 0 |
| kółko | 683 x 700 | C 0 | C 0 | C 0 |
| kółko kręcone swobodnie (240 ząbków/s) | 1280 x 800 | C 0 | C 0 | C 0 |
| kółko kręcone swobodnie (240 ząbków/s) | 640 x 420 | C 0 | C 0 | C 0 |
| kółko kręcone swobodnie (240 ząbków/s) | 683 x 700 | C 0 | C 0 | C 0 |
| to samo, dwa wiersze na ząbek (480 wierszy/s) | 1280 x 800 | C 0 | C 0 | C 0 |
| to samo, dwa wiersze na ząbek (480 wierszy/s) | 640 x 420 | C 0 | C 0 | C 0 |
| to samo, dwa wiersze na ząbek (480 wierszy/s) | 683 x 700 | C 0 | C 0 | C 0 |
| teleporty | 1280 x 800 | C 1 | C 1 | C 1 |
| teleporty | 640 x 420 | C 0 | C 0 | C 0 |
| teleporty | 683 x 700 | C 1 | C 1 | C 1 |
| wycieczka demo | 1280 x 800 | C 1 | C 1 | C 1 |
| wycieczka demo | 640 x 420 | C 1 | C 1 | - |
| wycieczka demo | 683 x 700 | C 1 | - | - |

(C: największa liczba przejść pola w jakiejkolwiek sekundzie, jak pokazano; reguła dopuszcza
sześć - każdy przypadek odczytuje najwyżej jeden (przebieg review 10, w którym strażnik
bierze klatkę sprzed mieszania 60 Hz raz na jedną sześćdziesiątą sekundy; przebieg review 9
odczytał to samo). Przed review 9 swobodnie kręcone kółko odczytywało przy 240 Hz C 6 w
najmniejszym oknie i C 11 w oknie o połowie ekranu, dwa wiersze na ząbek C 10
w obu, kółko z częstotliwością projektu C 3, wycieczka przy 240 Hz między
jednym a pięcioma; teraz najwyżej jeden, kółko zero. Nic nie zostało zasłonięte w
żadnym z tych przebiegów: uspokojenie utrzymuje obraz w granicach reguły, a
strażnik zostaje na zewnątrz. Cała runda wycieczki (56 s, kroki maszyny i
lot swobodny też) przy 120 Hz w najmniejszym oknie odczytuje jeden. Przed
uspokojeniem review 7 odczytało przy 60 Hz: przyspieszony lot 31, Q przytrzymane 19 - 30
w najmniejszym oknie - wycieczka 12.)

Te same sceny przy 30 klatkach na sekundę (z 20 000, 200 000 i, z
`AFM_BIG=1`, 2 milionami plików; także przy 60 w najmniejszym oknie),
orbita przeciągana o 90° na sekundę, Home, mysz miotana (120° na sekundę,
zawracanie co 0,3 s, z kiwnięciem), lot do następnego trafienia, wysokości
rosnące do rzeczywistego rozmiaru i z powrotem oraz kolory przełączane dwa razy na sekundę
(i P przytrzymane: zmiana co 0,15 s, ograniczona do dwóch na sekundę) są również mierzone
jak pokazano i nie wolno ich zasłaniać tam, gdzie niechroniony obraz mieści się
w regule. Lot zachowuje co najmniej połowę średniego światła i 40 % kontrastu
tego samego widoku w bezruchu (jego drobny blask wymieniony na
średnie światło: w teście około 0,6 i 0,5).

**Własne testy strażnika.** Obraz, który błyska celowo z częstotliwością 7,5 Hz,
musi zostać złapany. Błyskające obrazy testowe (`test_picture` w post.wgsl)
przechodzą przez cały potok przy 60 klatkach na sekundę w najmniejszym oknie,
każdy widziany przez miernik bez strażnika i trzymany w regule
z nim: szachownice odwracające się z 2 do 24 polami w poprzek (320 do 27
pikseli) z częstotliwością od 4 do 30 Hz, dwie połowy na zmianę, kwadrat, cały obraz przy
4 i 20 Hz, nasycona czerwień, stroboskop o połowie siły - oraz stroboskop, kwadrat
i szachownica za przyspieszonym lotem. Szachownica z
pojedynczych 16-pikselowych komórek odwracająca się z częstotliwością 7,5 Hz jest łapana na siatce okna domyślnego (80 x 50 komórek), tak samo jak na najmniejszym.

**Migotanie.** `tests/shimmer.rs` nurkuje wysoko nad 200 000 plików przy 1920 x
1080 z czterema próbkami na piksel (OpenGL, API właściciela) i liczy
piksele widoku poniżej, które w ciągu dwóch klatek rozjaśniają się i wracają (lub ciemnieją i wracają):
przy 120 klatkach na sekundę 1,32 % z nich klatkę przed
uspokojeniem, 0,04 % po (komórki 8 x 8, które to robią: 9 601 i 25); przy
240 0,14 % i 0,005 % (1 966 i 33 komórki).

**Ścisły odczyt na piksel.** P miernika - udział pola,
którego piksele wahają się każdy więcej niż sześć razy w jakiejś sekundzie, nie w
tym samym czasie - liczy piksel, przez który często przechodzą oświetlone okna, bez błysku pola; jest raportowane, nie trzymane (C, odczyt jednoczesny reguły, jest
trzymane). W trakcie wycieczki odczytywało 0,73 do 0,92 przed uspokojeniem; teraz 0,02
przy 30 klatkach na sekundę i 0,1 do 0,44 przy 60 do 240.

## Wyglądy

Datastream (cyberprzestrzeń z filmu z lat 90.) i Lightgrid (neonowa siatka) to to, co
świecący tekst, przewijające się strumienie, neonowe linie i szybki lot są znane z
wywoływania - więc każdy jest rysowany tak, by dotrzymywać reguły bez strażnika, i
tak zmierzony; strażnik jest siatką bezpieczeństwa, nie wyglądem.

- **Ciemne duże powierzchnie, światło tylko w cienkich liniach.** Ściany, podłogi, morze
  i niebo obu pozostają ciemne (ich średnie światło to kilka procent bieli);
  jasne części to linie o szerokości piksela lub dwóch - krawędzie, siatka, kropki
  glifu - którym powyższe uspokojenie ustępuje miejsca ich średniemu światłu tam, gdzie
  się przesuwają (według ich odstępu na ekranie, tak jak okna). Obrót
  lub lot nie mogą wtedy zahuśtać jednej czwartej pola o 0,1 miernika
  naraz.
- **Tekst bez pasków.** Wiersze tekstu Datastream są rysowane jako
  glify tylko tam, gdzie glif ma na ekranie co najmniej pięć pikseli szerokości, a wiersz siedem
  pikseli wysokości; mniejszy, wiersz jest swoim średnim światłem, miękkim
  pasmem, w którym jedna czwarta światła jest modulowana, a wiersze poniżej szesnastu
  pikseli ustępują średniej ściany tym bardziej, im są mniejsze (od
  czterech pikseli tylko średnia) - nigdy paski o wysokim kontraście. Wiersze
  i kropki przesuwające się szybciej niż półtora przejścia na sekundę ustępują
  średniej ściany i wiersza. Glif zmienia się komórka po
  komórce co kilka sekund; nic nie przewija się szybko.
- **Powolne strumienie.** Strumień światła wznosi się przez kilka kolumn tekstu,
  na wysokość wieży w 15 do 40 sekund: w jednym miejscu przechodzi
  raz na 20 do 55 sekund, jego światło narasta i opada przez
  sekundę lub dłużej; blaknie tam, gdzie ściana przesuwa się obok. Strumienie nieba
  to słabe linie (kilka procent światła deszczu), których pulsy wznoszą się
  raz na pół minuty lub rzadziej, uspokajane przy obrocie przez ich odstęp.
- **Neon bez stroboskopu.** Siatka Lightgrid, jej odtworzone pasma i obwódki dachów
  stoją w miejscu; nic w nim nie mruga ani nie pulsuje. Siatka podłogi
  ustępuje swojej średniej, gdzie jej linie się przesuwają (niski lot), linie
  odtworzone tak jak krawędzie.
- **Łagodne loty.** Zakrzywiony przelot to długość klasycznego lotu
  razy 1,3 (Datastream) lub 1,2 (Lightgrid), z łagodnym rozpędzaniem i hamowaniem;
  widok obraca się tak jak w locie klasycznym i pochyla się w zakręt o
  połowę jego krzywizny (w teście lot poniżej 60° na sekundę łącznie),
  i przechyla najwyżej o 8° lub 6°, przechył zmienia się poniżej 15° na sekundę i
  jest poziomy na obu końcach; zmiana przechyłu liczy się do obrotu widoku, więc
  uspokojenie i mieszanie ruchu za nią podążają. „Mniej ruchu” leci
  klasycznie, bez przechyłu.
- **Przełączenie to nie cięcie.** Stary i nowy wygląd są rysowane i mieszane
  w ciągu 1,2 s (kolory budynków przechodzą jedne w drugie, płynne przejście egui),
  jedno przełączenie naraz: wygląd żądany co 0,15 s zmienia obraz
  najwyżej raz na 1,2 s.

Zmierzone jak zwykłe użycie powyżej (te same osiem scen - lot,
lot przyspieszony, Q i Shift+E przytrzymane, kółko na trzy sposoby, teleporty -
nad 200 000 plików) plus przelot do trafień wyszukiwania (zakrzywiony, przechylony,
jeden co 3 s) i wygląd przełączany co 0,15 s, w trzech
oknach przy 60, 120 i 240 Hz przy **wyłączonym** strażniku (`tests/flash.rs`,
`datastream_at_*`, `lightgrid_at_*`); niski poziom szczegółów (jedna próbka na
piksel) w najmniejszym oknie przy 60 i 240 Hz (`*_low_detail_at_*`);
strażnik włączony w najmniejszym oknie przy 60, 120 i 240 Hz i w oknie
o połowie ekranu przy 60 Hz (`*_guarded_at_*`); wycieczka demo (jej pierwsze 30 s) w każdym wyglądzie w
najmniejszym oknie przy 60 Hz, strażnik wyłączony. Najgorsze C ze wszystkich scen
przebiegu (reguła dopuszcza sześć), nic nie zasłonięte w żadnym chronionym przebiegu:

Strażnik wyłączony:

| Wygląd | Okno | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| Datastream | 1280 x 800 | C 0 | C 0 | C 0 * |
| Datastream | 640 x 420 | C 0 | C 0 | C 0 |
| Datastream | 683 x 700 | C 0 | C 0 | C 0 |
| Lightgrid | 1280 x 800 | C 1 | C 1 | C 0 * |
| Lightgrid | 640 x 420 | C 0 | C 0 | C 0 |
| Lightgrid | 683 x 700 | C 0 | C 0 | C 0 |
| Datastream, niski poziom szczegółów | 640 x 420 | C 0 | - | C 0 |
| Lightgrid, niski poziom szczegółów | 640 x 420 | C 0 | - | C 0 |
| wycieczka demo, Datastream | 640 x 420 | C 0 | - | - |
| wycieczka demo, Lightgrid | 640 x 420 | C 0 | - | - |

Strażnik włączony (nic nie zasłonięte):

| Wygląd | Okno | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| Datastream | 640 x 420 | C 0 | C 0 | C 0 |
| Datastream | 683 x 700 | C 0 | - | - |
| Lightgrid | 640 x 420 | C 0 | C 0 | C 0 |
| Lightgrid | 683 x 700 | C 0 | - | - |

Dwie jedynki to teleport w oknie domyślnym (miasto przecięte do
innej dzielnicy), tak jak teleporty Matrix odczytują tam jeden. Każda scena
odczytuje poza tym zero - przelot, przełączenie, lot przyspieszony
i obroty włącznie - i nic nie zostało zasłonięte, więc przy włączonym strażniku
obraz jest tym, który zmierzono bez niego. (*) W oknie domyślnym przy 240
Hz każda scena była mierzona przez jedną sekundę (`AFM_RATES_SECONDS=1`, po
zwykłej sekundzie na ustabilizowanie) zamiast trzech: pamięć miernika dla 240
klatek na sekundę przy 1280 x 800 jest większa, niż pozwalała piaskownica, w której
wykonano przebieg (8 GiB dla kilku agentów); CI uruchamia trzy sekundy. Przebieg
wykonano na tej gałęzi przy commitach wyglądów i ich niskiego
poziomu szczegółów (wiersze sprzed zmiany niskiego poziomu szczegółów na buildzie bez niej -
zmiana dotyka pełnego poziomu szczegółów tylko w kolejności sumowania światła dwóch siatek), na lavapipe, profil
testowy, każda scena jako osobny proces tam, gdzie pamięć miernika
tego wymagała.

## Żywy ruch: poza gwarancją

*Ustawienia › Żywy ruch* (domyślnie wyłączony) jest dla tych, którzy chcą pełnego
blasku miasta w locie: uspokajanie drobnego szczegółu według jego prędkości
jest wyłączone, nazwy zachowują swoje światło, gdy się przesuwają, obraz nie jest
mieszany z powolną średnią w ruchu, Q i E obracają o 80° na sekundę (140°
z Shift), a zoom orbity idzie ząbek po ząbku. To jest to, co review
7 zmierzyło przed uspokojeniem: przy 60 klatkach na sekundę i więcej szybki
ruch nad gęstym miastem odczytuje ponad regułę według miernika (przyspieszony
lot C 31, Q przytrzymane 19 przy 60 Hz). **Żywy ruch jest poza deklarowaną
gwarancją.** Włącza się go dopiero po potwierdzeniu ostrzeżenia o światłoczułości
(test sprawdza, że samo pole wyboru go nie włącza),
jest zapisywany w ustawieniach jak każde inne, a *Mniej ruchu* ma nad nim pierwszeństwo
(test). Strażnik pozostaje aktywny: przy żywym ruchu test sprawdza, że
nadal łapie i zasłania, w granicach reguły, odwracające się szachownice, dwie
połowy na zmianę, cały obraz i błyskający kwadrat - nieruchome i
za przyspieszonym lotem. To, czego strażnik nie zasłania - gęsty szczegół
przesuwający się obok, który z założenia bierze za ruch - jest tym, co żywy
ruch przepuszcza.

## W VR

`--vr` (funkcja `vr`, domyślnie wyłączona; src/vr/) pokazuje miasto w goglach. Obraz gogli obejmuje około stu stopni w każdą stronę, w
dwóch oczach, przy 72 do 120 klatkach na sekundę, a głowa nigdy nie stoi nieruchomo:
strażnik okna taki, jaki jest, oceniałby jedną trzecią obrazu 100 stopni
jako jedno pole - znacznie więcej niż pole 10 stopni, które ma na myśli reguła. Dlatego w VR
ten sam strażnik (`src/flash.rs`, te same progi, histereza, jedna
czwarta pola w tym samym czasie, zasłona przy czterech przejściach w
sekundzie) działa na innej siatce, `src/vr/guard.rs`:

- **Pole to 10 stopni w każdą stronę, gdziekolwiek jest.** Obraz jest
  mierzony na siatce własnych kątów głowy, stopień na komórkę, nad
  wszystkim, co widzi któreś z oczu (`src/vr/angular.rs`, `src/vr/measure.wgsl`); pole
  to dziesięć komórek w każdą stronę, z krokiem dwóch.
- **Oba oczy są mierzone.** Pokazany obraz każdego oka jest mierzony na
  tej samej siatce i każde ma własnego strażnika; komórka, której jedno oko
  nie widzi, przejmuje pomiar drugiego oka. Pole, które robi przejście w którymkolwiek oku,
  się liczy.
- **Jedna zasłona, taka sama w obu oczach.** Zasłona jest większą z dwóch
  strażników i jest kładziona na każde oko pod tymi samymi kątami głowy - zasłona tylko na jednym oku
  zestawiłaby oczy przeciw sobie.
- **Zasłona idzie ze światem.** Strażnicy trzymają swoją zasłonę na
  komórkach głowy; zasłona zrobiona wcześniej jest też niesiona ze światem, gdy
  głowa się obraca (odczytywana tam, gdzie ta część świata leżała klatkę wcześniej,
  między jej komórkami, ustępująca w ciągu dwóch sekund, tak jak ustępuje zasłona), i kładziona jest większa z dwóch. Gdy głowa się rozgląda,
  zasłona przymocowana do głowy odpływała od plamy o szerokości 16 stopni błyskającej w
  świecie i pokazywała swoje brzegi: C 6 - 7 w świecie z włączoną zasłoną, teraz
  C 3 - 5. Tylko więcej zasłony, nigdy mniej. Gdy głowa się obraca, kładziona zasłona
  sięga też pół pola (5 stopni) dalej wokół tego, co strażnicy
  zasłaniają (tabela poniżej, błysk o rozmiarze pola).
- **Ruch głowy liczy się jako ruch widoku.** Obrót głowy jest
  znany dokładnie; jej przemieszczenie - krok, pochylenie, od 0,2 m/s - nie (paralaksa
  bliskich budynków nie ma jednego przesunięcia), więc liczy się jako
  ruch widoku, jak lot: liczy się wtedy tylko to, co zmienia się w miejscu w tym samym
  momencie (potwierdzenie review 12, L-1: gracz kołyszący się
  0,3 m z częstotliwością 0,5 Hz przez skrypt, do 0,94 m/s, był zasłaniany 35
  razy, w 284 z 895 klatek, podczas gdy miernik odczytywał C 3; teraz 5 razy -
  każda zasłona nadal trzymana sekundę i ustępująca w dwie, więc w 283 klatkach:
  `walking_about_is_calm`, C 3 - 4). Reszta - paralaksa bliskich budynków
  zmieniająca jedną czwartą pola naraz - jest bezpieczną stroną strażnika; jak
  często gracz w skali pokoju to zobaczy, wymaga gogli. Błyski w locie
  są trzymane jak poprzednio (tabele poniżej).
- **Obrót głowy jest znany dokładnie.** Strażnik wie z pozy
  głowy (i obrotu miejsca, w którym stoi gracz), gdzie obraz każdej komórki
  był w klatce wcześniej, i odróżnia zmianę względem tego, nie
  względem przesunięcia, które musiałby zgadywać: świat obracający się w obrazie,
  gdy głowa się obraca, niczego nie zmienia w miejscu; stroboskop w świecie,
  wzór odwracający się, tak - cokolwiek głowa robi. Zasłona, zrobiona z
  klatki zmierzonej klatkę lub dwie wcześniej, jest obracana z głową tam, gdzie
  ta część świata jest teraz.
- **Każda klatka, z częstotliwością gogli.** Nie ma wyświetlacza 60 Hz, który
  mógłby ich zastąpić: strażnik bierze każdą klatkę przy 72 do 144 Hz, a jego
  40 ms „w tym samym czasie” liczy się z tą częstotliwością. Mieszanie 60 Hz okna
  jest wyłączone (zmieszane względem ruchu głowy rozmazałoby
  świat), a także mieszanie ruchu z powolną średnią.
- **Wahnięcie jest oceniane względem klatki swojego ekstremum.** Przejście to
  komórka wahająca się wstecz o 0,1 od swojego ostatniego ekstremum; to, czy stało się
  w miejscu - a nie obrót głowy przemiatający świat przez komórkę - było
  oceniane tylko względem ostatniej klatki, a błysk narastający przez kilka
  klatek zmienia komórkę zbyt mało od jednej klatki do następnej, by to wystarczyło:
  przy ruchomej głowie sinus 4 Hz, trójkąt 4 Hz lub prostokąt 5 Hz
  z zboczami długimi na 9 klatek (C 8 - 10) nigdy nie był zasłaniany przy 80 - 144 Hz
  (review 12, H-1; względem klatki stałe 40 ms wstecz wahnięcie, które zawracało w
  około połowie tego czasu, nadal prześlizgiwało się przy niektórych częstotliwościach). Strażnik
  trzyma teraz swoje ostatnie 40 klatek (jedna czwarta sekundy przy 144 Hz) i
  obrót głowy w każdej, i ocenia wahnięcie względem klatki ekstremum,
  od którego się wahnęło, odczytanej tam, gdzie wtedy był obraz komórki (wolniejsze wahnięcie:
  względem najstarszej zachowanej klatki), pomniejszonej o luz odczytu między
  komórkami - oraz względem klatki 40 ms wstecz, jak dawniej względem ostatniej.
  Jest tylko surowszy: to, co liczyło się wcześniej, liczy się nadal.
- **Zawodzi w stronę bezpieczną.** Strażnik działa we własnym wątku za
  kolejką dwóch pomiarów (trzeci jest scalany z drugim: jego czas
  dodawany, jego ruch zachowany). Zostanie w tyle - scalony pomiar, pierścień pomiarów GPU
  pełny, przez jedną dziesiątą sekundy nie zrobiono zasłony, gdy
  pomiary czekają - zasłania cały obraz (trzymany przy swojej powolnej średniej,
  95 %), aż strażnik nadąży przez sekundę, i mówi o tym; wątek
  strażnika zniknął (panika) zasłania cały obraz, mówi o tym i kończy
  VR. Niezmierzone klatki i scalone pomiary są liczone i zgłaszane na
  końcu sesji (review 12, H-4: zawodził w stronę otwartą - obraz
  niezasłonięty przez resztę sesji, po cichu). Strażnik złapany w pętli
  - przez dwie sekundy nie wzięto pomiaru, gdy czekają - jest uznawany za zniknął:
  cały obraz zasłonięty, zgłoszone, VR zakończony; wyjście z programu czeka
  najwyżej sekundę na wątek strażnika, po czym go zostawia (potwierdzenie review 12,
  L-2: zawieszony wątek blokował wyjście na dobre). Oba przypadki oraz
  strażnik w tyle i znów dobry są trzymane bezgłowo
  (`a_guard_behind_veils_the_whole_picture_until_it_keeps_up`,
  `a_hung_guard_ends_vr_and_never_holds_up_the_exit`). Jego koszt na klatkę przy
  polu widzenia gogli (108 x 100 komórek, oba oczy, jedna piąta z nich
  waha się w każdej klatce): 4,7 ms w buildzie testów na zajętym hoście z 4 CPU,
  wcześniej 8 - 10,6 ms - liczby każdego pola są teraz odczytywane z sum po
  siatce tworzonych raz na klatkę, a nie liczone po jego stu komórkach
  (`the_guard_s_cost_a_frame_at_a_headset_s_field_of_view`).
- **Luka w śledzeniu trzyma ostatnią pozę.** Klatka, której pozycję głowy (lub
  całą pozę) środowisko uruchomieniowe oznacza jako nieważną, była kończona bez obrazu: cały
  widok pusty naraz, poza każdym zegarem i niezmierzony (review 12,
  H-3). Teraz trzymana jest ostatnia ważna pozycja z głową obróconą tak, jak jest,
  lub cała ostatnia poza; taka klatka jest rysowana i mierzona jak każda
  inna.
- **Nic nie jest rysowane po nim.** Panele (inspektor, wyszukiwanie, przeglądarka,
  komfort) to egui rysowane do tekstury i pokazywane na quadzie w świecie,
  w obrazie każdego oka, zanim strażnik go zmierzy; promień wskaźnika,
  pierścień teleportu, winieta komfortu i mrugnięcie też w nim są.
  Żadna warstwa kompozytora nie jest kładziona na obraz po strażniku.
- **Ruch tak, jak potrzebują go gogle.** Teleporty i obroty skokowe (45 stopni)
  są cięciami, razem najwyżej dwa razy na sekundę; nie ma warpu (poszerzenie
  widoku jednego oka zepsułoby obraz stereo). Opcjonalne mrugnięcie
  tylko przyciemnia, najwyżej o jedną piątą, w ciągu 0,3 s. Płynny lot i płynne obroty są
  opcjonalne, z winietą tunelową, która rośnie z prędkością i obrotem
  pod kątami głowy, wprowadzana w ciągu 0,15 s i wyprowadzana w ciągu 0,4 s. Zmiany
  panelu jako całości (karta, pokazana lub ukryta) płynnie przechodzą w ciągu
  0,3 s, najwyżej dwa razy na sekundę; drążek przewija go najwyżej około ośmiu
  wierszy na sekundę; gdy niczego od niego nie żądano (brak wskaźnika na nim), jego
  zawartość zmienia się najwyżej dwa razy na sekundę - zegar samego okna - także to,
  co program w nim zmienia (liczby przeglądania, wypowiedziany wiersz), oraz
  cokolwiek mogłoby przychodzić i odchodzić szybciej (układ przeskakujący między dwoma
  rozmiarami). Żywy ruch nie jest oferowany w VR.
- **Przyspieszenie płynnego lotu tylko z winietą.** Zmierzone w VR (Matrix,
  głowa nieruchoma, bez winiety): 12 m/s drążka odczytuje C 0 na
  wyświetlaczu, 25 m/s C 6 - 7, przyspieszone 48 m/s C 10 - 13 - krawędzie miasta
  przemiatane przez brzegi widoku, gdzie mieszanie 60 Hz i mieszanie ruchu okna
  by je uspokoiły. Z winietą w pełni, jak ta z karty komfortu
  od 18 m/s, 25 m/s odczytuje C 0, a 48 m/s C 1 - 3. Więc przy wyłączonej
  winiecie lot zostaje przy 12 m/s: przyspieszenie jej potrzebuje.
- **Wyglądy** (Datastream, Lightgrid) są oferowane w VR, zmierzone tam jak
  poniżej - każdy przy 72, 90 i 120 Hz, strażnik wyłączony i włączony, w pełnym
  i niskim poziomie szczegółów.
- **Cały program.** Gogle napędzają własny rdzeń okna: każda
  wyspa, inspektor, wyszukiwanie, przeglądarka, w panelu - wszystko to
  wewnątrz obrazu, który mierzy strażnik.

- **Zasłona najsilniejsza od pierwszego.** W oknie zasłona
  wynosi 85 % od czterech przejść w sekundzie i 95 % od sześciu; w VR jest
  95 % od pierwszego (poziomy okna przeskalowane, miękkie brzegi razem z nimi):
  85 % zostawiało resztkę stroboskopu pod obracającą się głową, wahającą się o 0,1.

**Zmierzone.** `tests/vr_flash.rs` robi obraz każdego oka ze świata, gdy
głowa się porusza, mierzy go tak jak GPU (odniesienie CPU dla
`measure.wgsl`) dwie klatki później, kładzie zasłonę na każde oko tak, jak kładzie ją post.wgsl,
i trzyma pokazane obrazy przy niezależnym mierniku
(`tests/support/m11.rs`; pola 10 stopni, z krokiem jednej czwartej), przy
72, 90 i 120 klatkach na sekundę, odczytane dwukrotnie: **na wyświetlaczu** (piksele
każdego oka tam, gdzie są) i **w świecie** (obraz każdego oka odczytany w
stałych kierunkach świata, utrzymywane w polu widzenia okno 24 stopni - to, co widzi
oko utrzymane na świecie, gdy głowa się obraca). Przy nieruchomej głowie
oba są takie same i trzymany jest ten z wyświetlacza; przy poruszającej się głowie
trzymany jest ten ze świata - własny ruch głowy przemiata świat przez
wyświetlacz, czego żaden strażnik błysków nie uspokaja - a ten z wyświetlacza jest podawany.
Każdy obraz testowy odczytuje ponad regułę bez strażnika:

| Scena (oba oczy jednakowo) | niechroniony | chroniony, wyświetlacz | chroniony, świat |
|---|---|---|---|
| cały świat błyska z częstotliwością 7,5 Hz, głowa nieruchoma | C 15 | C 3 | C 3 |
| to samo, głowa się rozgląda (8 stopni w każdą stronę, 1,5 Hz, kiwnięcie) | C 16 | C 4 | C 3 |
| szachownica z pól 4 stopnie odwracająca się z częstotliwością 6 Hz, głowa nieruchoma | C 12 | C 3 | C 3 |
| to samo, głowa się rozgląda | C 21 - 23 (świat 12) | C 6 - 7 | C 4 - 5 |
| nasycona czerwień błyska z częstotliwością 8 Hz | C 16, czerwień 16 | C 1, czerwień 1 | C 1, czerwień 1 |
| błysk widziany tylko przez prawe oko | C 14 (prawe) | C 3 | - |
| głowa potrząsana (do około 250 stopni na sekundę) nad nieruchomymi słupkami | C 24 - 26 | nigdy zasłonięte | C 0 |

To samo przy każdej z częstotliwości 72, 90 i 120 Hz. Zasłony oczu różnią się najwyżej o
0,05 pod tymi samymi kątami. Ostatni wiersz to granica odczytu wyświetlacza:
słupki o wysokim kontraście przemiatane szybkim obrotem głowy odczytują daleko
ponad regułę na wyświetlaczu, w każdym programie VR; nic nie zmienia się
w świecie, strażnik go nie zasłania, a oko utrzymane na świecie widzi go
nieruchomym. Miasto uspokaja swój drobny szczegół według tego, jak szybko obraca się widok,
razem z obrotem głowy (`Globals::flow`) - w VR śledzone od razu, gdy
głowa się obraca, i puszczane w ciągu sekundy (głowa rozglądająca się przyspiesza i
zwalnia trzy razy na sekundę; śledzone tak, jak okno śledzi przytrzymany klawisz,
uspokojenie przychodziło i odchodziło razem z nią, deszcz ciemniał i wracał w miejscu,
a strażnik go zasłaniał). `tests/vr_gpu.rs` rysuje miasto z 3 000
plików dla dwóch oczu z trybem VR renderera na programowym Vulkanie Mesa
(176 x 176 pikseli na oko) - panel w obrazie, każda klatka
mierzona na GPU (jej pomiar sprawdzony względem odniesienia CPU), zasłona
strażnika kładziona na oba oczy - i trzyma je przy mierniku przy 72, 90 i
120 Hz:

| Scena | wyświetlacz | świat | zasłonięte |
|---|---|---|---|
| miasto, głowa nieruchoma | C 0 | C 0 | nigdy |
| miasto, głowa się rozgląda | C 17 - 22 | C 0 | nigdy |
| miasto, głowa obracająca się o 45 stopni na sekundę | C 16 - 19 | C 0 | nigdy |
| obraz testowy renderera błyskający całym widokiem z częstotliwością 7,5 Hz, głowa nieruchoma (niechroniony C 15) | C 3 | - | złapane |

Odczyty wyświetlacza przy poruszającej się głowie to własne przemiatanie miasta przez
głowę po wyświetlaczu (okno uspokaja obrót swojego widoku mieszaniem
60 Hz i mieszaniem ruchu, oba wyłączone w VR: zmieszane względem głowy
rozmazałyby świat).

Błyski narastające przez kilka klatek (review 12, H-1), przy każdej z częstotliwości 72,
80, 90, 120 i 144 Hz - odczyt świata trzymany, strażnik włączony w
każdym przebiegu:

| Scena (0,03 <-> 0,7, liniowo) | głowa | niechroniony (świat) | chroniony (świat) | przedtem |
|---|---|---|---|---|
| sinus 4 Hz, cały widok | rozgląda się; 6 i 30 stopni na sekundę; w locie | C 8 - 9 | C 3 | C 8, nigdy zasłonięte od 80 Hz |
| trójkąt 4 Hz, cały widok | to samo, i w locie z rozglądaniem się | C 8 | C 3 | C 8, nigdy zasłonięte |
| prostokąt 5 Hz, zbocza długie na 9 klatek | rozgląda się; 6 i 30 stopni na sekundę; w locie | C 10 - 11 | C 3 | C 7 przy 72 Hz, C 10 nigdy zasłonięte od 90 Hz |
| sinus, trójkąt, prostokąt ze zboczami w plamie o szerokości 16 stopni przed sobą | rozgląda się | C 8 - 10 | C 3 - 5 | (sinus 5 Hz) C 5 przy 72 - 90 Hz, C 10 nigdy zasłonięte przy 120 Hz |
| sinus i trójkąt, co drugi pomiar pominięty (pierścień pełny) | rozgląda się | C 8 | C 3 | - |

(`tests/vr_flash.rs`: `a_slow_rising_*`, `slow_rising_flashes_*`,
`a_square_with_ramped_edges_*`. Wyświetlacz plamy odczytuje C 11 - 13 przy
rozglądającej się głowie - własne przemiatanie przez głowę brzegów plamy po
wyświetlaczu, tak jak odczytuje głowa potrząsana nad nieruchomymi słupkami.)

Prostokątny błysk o rozmiarze pola - plama szeroka na 10 stopni, pół
pola obok siatki pól - przy rozglądającej się głowie (potwierdzenie review 12,
L-5), przy każdej z częstotliwości 72, 80, 90, 120 i 144 Hz, odczyt świata, gorsze oko:

| Prostokąt | niechroniony | chroniony | przedtem |
|---|---|---|---|
| 2,9 Hz | C 6 | C 5; C 7 w jednym oku przy 80 Hz | C 5 |
| 3,0 Hz | C 6 - 7 | C 5 | C 7 |
| 3,3 Hz | C 7 | C 3 - 5 | C 5 |
| 4 Hz | C 8 - 9 | C 3 - 5 | C 5 - 6 |
| 5 Hz | C 10 - 11 | C 3 - 5 | C 5 |

Brzegi błysku, przemiatane przez głowę po siatce pól, migotały
obok pól, które wypełniał: gdy głowa się obraca, zasłona sięga teraz
pół pola dalej wokół tego, co zasłaniają strażnicy (tylko więcej zasłony;
zasłona niesiona ze światem jest własną zasłoną strażników, nigdy nie powiększaną klatka po
klatce). Prostokąt 2,9 Hz to poniżej trzech błysków na sekundę - w granicach samego WCAG,
najwyżej C 6 niechroniony - a strażnik zasłania go od jego czwartego
przejścia w sekundzie: pojawienie się zasłony w środku jasnej
połowy to jedna zmiana obrazu więcej, a jednosekundowe okno
miernika liczy ją razem z sześcioma własnymi błysku w jednym oku przy jednej częstotliwości. Test
trzyma 3 Hz i więcej w regule, a 2,9 Hz najwyżej przy własnym odczycie
błysku i jedynce (`a_flash_the_size_of_a_field_is_held_while_the_head_looks_about`);
to jedyny odczyt powyżej 6 przy włączonym strażniku w testach VR, i
obraz, który przechodzi WCAG bez strażnika.

**Wyglądy w VR.** `tests/vr_gpu.rs`
(`the_designs_in_vr_keep_the_rule_at_72_90_and_120_hz`) rysuje to samo
miasto w każdym wyglądzie dla dwóch oczu przy 72, 90 i 120 Hz, w pełnym poziomie szczegółów i
w niskim (domyślnym dla gogli), głowa nieruchoma, rozglądająca się,
obracająca się o 45 stopni na sekundę i lecąca przez miasto do przodu i w dół -
przy 12 m/s drążka bez winiety (najwięcej, ile lot ma bez niej)
i przyspieszona do 48 m/s z winietą w pełni (jak ta z karty komfortu
od 18 m/s; przyspieszenie jej potrzebuje). Każdy z włączonym strażnikiem; nigdy nie zadziałał, więc jego zasłona była wszędzie zerowa, a obraz to ten
niechroniony (przebieg, w którym zadziała, jest też odczytywany jako niechroniony). Gorsze oko,
po trzech częstotliwościach i obu poziomach szczegółów:

| Wygląd | nieruchomo (wyświetlacz) | rozgląda się (wyświetlacz / świat) | obraca się (wyświetlacz / świat) | 12 m/s, bez winiety (wyświetlacz) | 48 m/s, winieta (wyświetlacz) | zasłonięte |
|---|---|---|---|---|---|---|
| Matrix | C 0 | C 19 - 22 / C 0 | C 17 - 19 / C 0 | C 0 | C 2 - 3 | nigdy |
| Datastream | C 0 | C 16 - 21 / C 0 | C 17 / C 0 | C 0 | C 1 | nigdy |
| Lightgrid | C 0 | C 15 - 23 / C 0 | C 16 - 19 / C 0 | C 0 | C 2 - 4 | nigdy |

Trzymane: wyświetlacz przy nieruchomej głowie i w obu lotach, świat przy
rozglądającej się głowie - jak dla Matrix powyżej; odczyty wyświetlacza przy
poruszającej się głowie to jego własne przemiatanie. Więc wyglądy są oferowane w VR.

**Cały program w VR.** `the_whole_program_in_vr_scripted_is_calm`
uruchamia klatki, które rysuje `--vr` - rdzeń okna z jego
wyspą przeglądaną i układaną w jego wątkach, panel, strażnik na swoim pomiarze obu
oczu - bezgłowo do własnych obrazów testu przy 90 Hz, głowa trzymana
(kołysząca się jak w symulowanych goglach Monado), skrypt gracza z 17
kroków w odstępie 50 klatek: wyspa widziana w całości, teleport, inspektor,
wyszukiwanie i jego następne trafienie, zmienione wysokości, zmienione kolory,
legenda, zapisane miejsce, Home, przejście do miejsca, wskazana mapa,
świat z góry, obramowana wyspa, menu Teleport, bloom wyłączony i włączony w
ustawieniach - osiem cięć. **C 2 w każdym oku na wyświetlaczu, nigdy
zasłonięte, w skrypcie** (na łapu-capu - wysokości zmieniane od razu po świecie z góry,
raz po raz - strażnik zasłania, po stronie bezpiecznej, podczas gdy miernik odczytuje C 4:
w granicach). `the_window_s_tools_in_vr` dodaje folder w Źródłach, pokazuje
plik w menedżerze plików komputera (zapisane w logu, nie uruchomione), potwierdza żywy
ruch i otwiera karty Teleport, Źródła i Ustawienia z oknami
okna w panelu: C 2, nigdy zasłonięte. CI uruchamia 17 kroków
przez symulowane gogle Monado (`--vr --script`) i trzyma każdą narysowaną i zmierzoną klatkę
oraz każdy wykonany krok. Jego oczy to 102 x 102 piksele
na 90 stopni - około piksela na stopień, jedna dziesiąta czegokolwiek w goglach - i
tam strażnik włącza się 13 do 16 razy w przebiegu, za każdym razem na słupie światła trafienia wyszukiwania
(światło zasłoniętej komórki 0,6 - 0,85, zmieniające się o
0,1 - 0,17, gdy głowa dryfuje o jedną dziesiątą stopnia na klatkę): przy komórce będącej
pikselem nie może dopasować ostrej krawędzi słupa do ruchu głowy
i zasłania po stronie bezpiecznej. CI zgłasza te włączenia jako ostrzeżenia - żaden
miernik w tym środowisku nie potrafi odczytać obrazów niezależnie - i ogranicza
je: więcej niż 20 włączeń lub 200 zasłoniętych klatek w przebiegu powoduje porażkę (13
i 137 w czasie review 12), tak samo jak zniknięcie wątku strażnika. Sesja
uruchamia strażnika w jego własnym wątku, tak jak robi to zestaw VR; skrypt bezgłowy
jest trzymany tak samo
(`the_whole_program_in_vr_on_the_guard_s_thread_is_calm`), i z
wątkiem ubitym w połowie skryptu (`a_guard_gone_veils_the_whole_picture_and_ends_vr`)
i z migoczącym śledzeniem (`tracking_gaps_hold_the_last_pose_and_stay_calm`). Reguła błysków jest trzymana tam, gdzie miernik ją odczytuje - przebiegi
bezgłowe powyżej, przy 72 do 120 Hz i 1,8 piksela na stopień lub więcej,
oraz przy własnym rozmiarze Monado, polu i 20 Hz (nigdy tam nie zasłonięte, C 2).

Trzy rzeczy, które znalazł przebieg całego programu i które zmieniono u ich
przyczyny (strażnik bez zmian) - oraz, po potwierdzeniu review 12, dwie
kolejne:

- **Słupy wyszukiwania zmieniają się spokojnie.** Każdy klawisz wpisany na klawiaturze panelu
  zastępował wyszukiwanie: każdy słup światła gasł naraz i
  wracał w miarę znajdowania trafień - przy 4,5 klawisza na sekundę, niechroniony C
  4 / 6 i 284 włączenia (L-4). W goglach słupy zmieniają się teraz
  najwyżej dwa razy na sekundę, a słupy nowego wyszukiwania zajmują miejsce starych dopiero
  gdy coś znajdzie lub skończy: nigdy zasłonięte, C 3
  (`typing_a_search_is_calm`).
- **Skala miasta na zegarze wyglądu.** Przeglądanie powiększające największy plik wyspy
  układa całe miasto od nowa naraz, gdy skala się przesuwa
  (rzeczywisty rozmiar, logarytmiczne); w goglach ta zmiana czeka teraz na swoją kolej na
  zegarze wyglądu, tak jak każda zmiana wysokości (I-3).

- **Wysokości zmieniają się w goglach od razu.** W oknie zmiana
  wysokości (B) lub własnej skali każdej wyspy powiększa i zmniejsza budynki w ciągu 1,2 s. W goglach
  gracz stoi między nimi: budynki obok oka rosnące obok niego przemiatały swoje oświetlone krawędzie przez
  dolny widok - C 13 na wyświetlaczu *z* zasłoną strażnika, 1688
  włączeń. W goglach nowe wysokości przychodzą teraz od razu, jedna zmiana
  obrazu jak cięcie teleportu, na zegarze wyglądu (najwyżej dwie na sekundę):
  C 2, nigdy zasłonięte. Wysokości z karty Ustawienia i „każda
  wyspa we własnej skali” (oraz „Rozmiar budynków według miejsca na dysku”) nadal powiększały je w ciągu
  1,2 s, poza zegarem wyglądu - C 12 - 14 (review 12, H-2); teraz idą
  tak samo, trzymane przez skrypt ze zmienionymi wysokościami przez kartę Ustawienia
  (`the_whole_program_in_vr_with_the_settings_tab_is_calm`).
- **Panel jest filtrowany po swoim śladzie.** Pasek przewijania, który pojawiał się i
  znikał, zmieniał układ panelu co drugą klatkę (tekst migoczący z
  połową częstotliwości klatek), a tekstura panelu pokazana mniejsza, niż jest sama
  (oko o niskiej rozdzielczości, niski poziom szczegółów, panel daleko) wybierała jeden teksel
  litery tu, a inny tam, gdy głowa poruszyła się o milimetr:
  migotanie na poziomie piksela, drobniejsze niż komórki stopniowe strażnika - miernik
  odczytał C 14 - 17, jego ścisły udział na piksel 0,83 (reguła zawodzi przy
  0,25). Pasek przewijania stoi teraz zawsze; panel.wgsl uśrednia tyle
  próbek, ile teksli pokrywa piksel (do 16 w każdą stronę): C 2 - 3, ścisły udział
  0,05 - 0,09.
- **Liczba klatek daleko poniżej goglowej.** Na symulowanych goglach Monado
  CI rysowało czasem około dziesięciu klatek na sekundę (build debug na lavapipe;
  częstotliwość środowiska to dwadzieścia), a strażnik włączał się przy własnym
  kołysaniu głowy: przy dziesięciu klatkach na sekundę oświetlone krawędzie bliskich budynków skaczą o kilka
  pikseli na klatkę, gdy głowa porusza się o 5 cm - niezasłonięty obraz odczytuje tam C 10
  (C 1 przy dwudziestu, nigdy zasłonięte). To strażnik zasłania to, co
  błyska przy tej częstotliwości, tak jak powinien; kompensuje obrót głowy, a nie
  jej ruch na boki. Sesje CI są budowane zoptymalizowane i zachowują
  częstotliwość środowiska; gogle działają przy 72 - 120 Hz, gdzie to samo kołysanie w
  przebiegu całego programu odczytuje C 2, cięcia włącznie, nigdy zasłonięte.

- **Glify deszczu ustępują swojemu średniemu światłu, gdy są malutkie.** Na
  symulowanych goglach Monado w CI (102 x 102 piksele na oko na 90
  stopni: około jednego piksela na stopień) strażnik włączał się 4 do 16 razy w
  przebiegu, przed tą zmianą, podczas gdy miernik odczytywał C 1 - 2: komórka glifu deszczu ma 1,4 stopnia, więc
  jej 5 x 7 kropek leżało daleko poniżej piksela, a każdy piksel wybierał jeden punkt
  z nich - na kropce lub nie, zależnie od tego, jak głowa kołysała się o setną stopnia.
  Teraz komórka poniżej siedmiu pikseli ustępuje swojemu średniemu światłu (całkowicie poniżej
  trzech): deszcz nigdy zasłonięty, ścisły udział miernika na piksel 0,11
  -> 0,02. To, na czym strażnik nadal się tam włącza, to słupy trafień wyszukiwania,
  powyżej.
  Od komórki siedmiu pikseli wzwyż - widok miasta o wysokości 327 pikseli lub więcej, każdy
  rozmiar okna, przy którym okno jest mierzone - deszcz jest dokładnie taki jak przedtem.

**Żywy ruch nie jest oferowany w VR.** Zmierzone jak wyglądy
(`vivid_motion_in_vr`, trzy wyglądy przy 72, 90 i 120 Hz, niechronione):
przy rozglądającej się lub obracającej głowie odczyt świata - ten
trzymany w VR - wynosi **C 3 do 51** (spokojny wygląd: C 0); przy nieruchomej głowie i
w lotach odczytuje C 0 - 4. VR rysuje spokojny wygląd, cokolwiek mówi
ustawienie okna; strażnik jest bez zmian.

**Nie deklarowane w VR.** VR nie działał jeszcze na prawdziwych goglach. To są
obrazy oczu, jakie program rysuje w rozmiarach testowych, na renderze
programowym, nie na goglach. Miasto, wyglądy i cały program są
mierzone przy 72, 90 i 120 Hz; przy 80 Hz Questa i 144
Hz Index mierzone są tylko własne obrazy testowe strażnika (powyżej), nie miasto ani
wyglądy. I: to, co robią
soczewki, jasność panelu (nity gogli) i jego stroboskopowanie
niskiej persystencji nie są mierzone. To, co środowisko robi po programie - jego
własne menu i nakładki, granica lub passthrough pokazywane, gdy gracz
opuszcza obszar gry, jego reprojekcja (ATW, ASW) - jest poza strażnikiem.
Odczyt wyświetlacza przy własnych szybkich obrotach głowy nad wysokim kontrastem
(ostatni wiersz tabeli) nie jest trzymany. Szczegół drobniejszy niż stopniowe komórki strażnika
to sprawa miernika, nie strażnika; a przy obracającej się głowie wzór
pól szerokich na stopień lub dwa odwracający się może wyglądać dla niego jak ruch
(ostatni obraz każdej komórki jest odczytywany między komórkami, z uwzględnieniem tego, co
może to przeoczyć w poruszającej się krawędzi). Przy szybko potrząsanej głowie (20 stopni w każdą stronę dwa razy na sekundę, do
250 stopni na sekundę) przy 72 Hz nad błyskiem zasłony obu oczu pod
tym samym kątem mogą różnić się do 0,58 w jednej klatce na miękkim brzegu zasłony (zasłona
każdego oka jest kładziona z pozy głowy jej własnej chwili); komfort
obuoczny pod zasłoną to pytanie do gogli (potwierdzenie review 12,
I-2; jak przed review 12). Drobna tekstura - paski lub pola drobniejsze niż
stopień lub dwa - ulega aliasingowi przy 2,7 piksela na stopień w testach, więc błysk
nad nią jest tu trzymany tylko przy nieruchomej głowie (I-1). Jeśli ty lub ktoś, kto patrzy, ma padaczkę lub
źle się czuje, zdejmij gogle.

## Czego się nie deklaruje

Testy obejmują powyższe sceny, renderowane przez programowy renderer Mesa
(llvmpipe) i odczytywane przez miernik z wyrenderowanych klatek - nie prawdziwe
GPU, nie prawdziwy ekran. Strażnik widzi obraz w komórkach po 16 pikseli
(od 2560 x 1600 większe): wzór drobniejszy (pola o kilku
pikselach) wyrównuje się wewnątrz komórki i nie jest przez nią widziany - miasto nie rysuje
żadnego, który by błyskał (jego drobny szczegół jest uspokajany jego prędkością); taki
wzór musi znaleźć w teście miernik. Gdy widok się porusza,
strażnik dopasowuje każde pole ostatniej klatki do tej (przesunięcie do
trzech komórek w każdą stronę) i liczy tylko komórki, których przesunięcie nie
wyjaśnia: wzór z pól węższych niż około ośmiu komórek odwracający się
za poruszającym się widokiem może wyglądać dla niego jak ruch - gdy widok
stoi, jest łapany w każdym rozmiarze od jednej komórki wzwyż. Strażnik traktuje gęsty
szczegół przesuwający się obok jako ruch (z założenia: oświetlone rzeczy przesuwające się
nie są błyskiem); to, że taki ruch mieści się w regule, jest dziełem uspokojenia
i jest tym, co mierzą powyższe testy, przy podanych częstotliwościach klatek i rozmiarach okien;
szybszy obrót, ekran większy niż 2560 x 1600 lub liczba klatek inna niż te
nie są mierzone.

Jasność monitora, bardzo duży ekran z bliska lub GPU, które
renderuje inaczej, nie są mierzone. Jeśli ty lub ktoś, kto patrzy,
ma padaczkę lub źle się czuje, przerwij.
