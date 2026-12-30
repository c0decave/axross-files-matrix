[English](CITY.md) · [Deutsch](CITY_de.md) · **Polski** · [Español](CITY_es.md)

# Co widzisz

Z powrotem do [pełnego README](README-full_pl.md#co-widzisz).

## Miasto

- **Wyspy**: komputer pośrodku, lokalne punkty montowania w pierścieniu wokół niego,
  zdalne backendy axross dalej na zewnątrz (niebieskawe); promienie od dysku
  komputera do wysp na nim.
- **Budynki**: kolor według typu (tu Matrix; każdy wygląd ma własny):
  - kod źródłowy jasnozielony, dokumenty blade, obrazy morskie, wideo limonkowe,
    dźwięk miętowy, archiwa złote, programy głęboko zielone, dane niebieskie,
    konfiguracja miękko zielona;
  - niedawno zmienione pliki świecą i mają więcej oświetlonych okien.
- **Bloki**: daleka dzielnica jako jeden blok w kolorze tego, co ją wypełnia
  najbardziej, wysoki jak 90. percentyl jej budynków, najwyższe nadal stoją jako wieże;
  z daleka miasto jest rysowane nieco wyżej.
- **Obrysy**: kreskowany - folder jeszcze nieodczytany; bursztynowy - folder, którego nie
  dało się odczytać. Legenda (L) mówi o tym wszystkim.
- **Rozmiary**: według miejsca, które plik zajmuje na dysku (rzadki plik 4 GB jest mały),
  każdy plik z najmniejszą powierzchnią podstawy; jedno ustawienie mierzy według długości.

## Wyglądy

*Ustawienia › Wygląd* przełącza na żywo: stary i nowy są mieszane w ciągu 1,2 s (nigdy
cięcie), jedna zmiana naraz.

| Wygląd | Opis | Loty |
|---|---|---|
| **Matrix** (domyślny) | zielone szklane wieże, oświetlone okna, kod spływający po najwyższych, cyfrowy deszcz, linie skanowania | w górę, w poprzek, w dół |
| **Datastream** - styl *Hackers* (1995) | ciemnoniebieskie szklane wieże z wierszami świecącego tekstu w kolorze ich typu; powolne strumienie światła wznoszące się przez tekst; głęboka niebieskoczarna przestrzeń | zakrzywione przeloty przechylające się o kilka stopni |
| **Lightgrid** - styl *Tron* | ciemne matowe bloki obrysowane ostrymi liniami światła (krawędzie, pas pod wierzchem, obwódka dachu) w cyjanie, pomarańczy i bieli; błyszcząca podłoga ze świecącą siatką; morska mgiełka; linia światła na horyzoncie | łagodne łuki z lekkim przechyłem |

- Tekst Datastream to wzór z glifów, nie nazwy plików (etykiety, inspektor
  i wyszukiwanie nazywają pliki jak wszędzie).
- Oba nowe wyglądy same dotrzymują reguły błysków - przy wyłączonym strażniku - w każdym
  oknie i przy każdej częstotliwości odświeżania, które mierzą testy (najwyżej C 1; nic nie zasłonięte
  przy włączonym strażniku): [FLASH_SAFETY_pl.md](FLASH_SAFETY_pl.md#wyglądy).
- *Mniej ruchu* zatrzymuje ich strumienie i używa lotu klasycznego bez przechyłu.
- *Ustawienia › Niski poziom szczegółów* (słabsze GPU): jedna próbka na piksel; kosztowny
  szczegół (wiersze tekstu, strumienie, połysk, odtworzone pasma, drobne siatki) rysowany jako jego
  średnie światło.

## Wysokości: panorama, logarytmiczne, rzeczywisty rozmiar

**B** (lub pierwszy wiersz legendy, lub *Ustawienia › Wysokości*); na mapie, gdy widok
stoi, miasto rośnie do nowych wysokości w ciągu sekundy, w locie są od razu.

| Tryb | Wysokość |
|---|---|
| **Panorama** (domyślny) | pierwiastek kwadratowy z rozmiaru, trochę zróżnicowania, najwyżej 3/10 wyspy - do przelatywania, nie prawdziwa |
| **Logarytmiczna** | każde dziesięciokrotne zwiększenie ten sam stopień, od 1 KB przy ziemi do największego pliku |
| **Rzeczywisty rozmiar** | liniowo w bajtach: 10 GB stoi 1000 razy wyżej niż 10 MB; powierzchnia podstawy zostaje taka jak w treemapie |

Rzeczywisty rozmiar:

- Jedna skala dla całego miasta: największy plik ze wszystkich stoi na 8/10 boku
  największej wyspy.
- **Shift+B**: każda wyspa własna skala (jej najwyższa etykieta podaje wtedy
  skalę). `/dev`, `/proc`, `/sys` zawsze mają własną.
- Pliki zbyt małe, by je zobaczyć, to kreskowane drzazgi.
- Legenda podaje skalę („jedna skala dla miasta: 100 m = 1,2 GB ·
  najwyższy 12 GB”); najwyższy plik każdej wyspy jest podpisany swoim rozmiarem.
- Daleki blok jest tak wysoki jak dziewięć na dziesięć jego plików, jego najwyższy na nim w
  prawdziwej wysokości. Z daleka nic nie jest podnoszone (dalekie dachy panoramy są).

## Kolory: według typu lub według dostępu

**P** (lub drugi wiersz legendy, lub *Ustawienia › Kolory*) koloruje według
**dostępu**, jak widzi go użytkownik uruchamiający program.

- Odczytywane z trybu, właściciela, grupy każdego wpisu i twoich grup, tak jak odczytało je `lstat`
  (żaden link nie jest śledzony, żaden plik otwierany).
- Root liczy się jako root tylko z `CAP_DAC_OVERRIDE` / `CAP_DAC_READ_SEARCH`
  (z `/proc/self/status`); root kontenera bez nich dostaje to, na co pozwala
  tryb.
- Folder, którego przeglądanie nie mogło wylistować, jest pokazany jako brak dostępu.

| Znak | Znaczy |
|---|---|
| Kolor = czyje | twoje zielone, roota niebieskie, użytkownika systemowego (daemon, `nobody`) morskie, innej osoby fioletowe, nieznane szare (zdalne backendy) |
| Siła = co możesz | odczyt i zapis pełna, tylko odczyt połowa, nic przyciemnione z bursztynowym brzegiem (także w kolorach typów) |
| **Bursztyn** | set-user-id lub set-group-id |
| **Blady bursztyn** | każdy może to zmienić (foldery sticky jak `/tmp` nie są oznaczone) |

- Daleki blok przyjmuje klasę, która pokrywa jego największą część.
- Inspektor pokazuje właściciela, grupę, tryb (`rwsr-xr-x`), „możesz: odczytać,
  uruchomić” i to, co się wyróżnia.

Słowa wyszukiwania (same lub z nazwą; legenda ma pierwsze trzy jako przyciski):

| Słowo | Znajduje |
|---|---|
| `is:unreadable` | to, czego nie możesz odczytać (folder: wylistować i wejść) |
| `is:world-writable` | to, co każdy może zmienić |
| `is:setuid`, `is:setgid`, `is:setid` | to, co działa z prawami swojego właściciela lub grupy |
| `is:sticky` | foldery współdzielone, w których tylko właściciele usuwają swoje |
| `is:readonly`, `is:writable`, `is:exec`, `is:device` | tylko odczyt, zmiana, uruchomienie; urządzenia, potoki, gniazda |
| `owner:me`, `owner:root`, `owner:system`, `owner:other`, `owner:unknown` | czyje to jest |

Zakres:

| Gdzie | Co jest odczytywane |
|---|---|
| Punkt montowania tylko do odczytu (ISO, migawka, eksport tylko do odczytu lub montowanie bind) | tylko do odczytu dla wszystkich |
| Linux i macOS | bity trybu (ACL nie odczytywane) |
| Windows | atrybut tylko do odczytu; folder odrzucony przez ACL pokazuje się jako nieczytelny; właściciele nieznani |
| Zdalne backendy | nieznane |

## Własne drzewa systemu

`/dev`, `/proc` i `/sys`: wyspy własnego rodzaju (indygowe podłoże, obok
komputera), domyślnie włączone (*Ustawienia*: wyłączane od następnego uruchomienia).

| Drzewo | Pokazane | Nigdy |
|---|---|---|
| **/dev** | urządzenia na cztery poziomy w głąb; urządzenia blokowe tak duże jak dysk (`/sys/class/block`), znakowe małe; potoki i gniazda; promień od każdego dysku do jego wpisu | otwierane, nawet dla podglądu (otwarcie `/dev/watchdog` go uzbraja) - tylko wylistowane i sprawdzone `lstat` |
| **/proc** (według pamięci) | każdy proces budynkiem, `name (pid)`, rozmiar według pamięci rezydentnej, własność jego użytkownika; własne pliki `/proc` wylistowane; odczytywane ponownie co 10 s (nie, gdy coś z tego jest wybrane); podgląd: status i wiersz poleceń; plik `/proc` odczytany najwyżej 16 KB w ciągu 0,4 s | `self`, `root`, `cwd`, `exe`, `fd/`, `task/` procesu śledzone; `kmsg`, `kcore`, `mem`, `pagemap`, `environ` i podobne odczytywane |
| **/sys** | trzy poziomy, linki wylistowane | linki śledzone, pliki odczytywane (niektóre działają przy odczycie), podglądy |

- Otwieranie jest odmawiane dla wszystkich trzech; nigdy nic tam nie jest zapisywane (twarda blokada).
- macOS pokazuje tylko `/dev`; Windows żadne.
- Tryb anonimowy obejmuje nazwy procesów i wyłącza ich podgląd.
