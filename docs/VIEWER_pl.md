[English](VIEWER.md) · [Deutsch](VIEWER_de.md) · **Polski** · [Español](VIEWER_es.md)

# Przeglądarka

Z powrotem do [pełnego README](README-full_pl.md#przeglądarka).

**V** (lub *Pokaż tutaj* w inspektorze) otwiera wybrany plik w mieście:
panel obok jego budynku, połączony z nim linią, oświetlony ekran nad
budynkiem.

- Czyta plik tam, gdzie leży - na dysku lub w dowolnym backendzie serwera
  axross (`read_file` w oknach do 4 MB, poza wątkiem okna,
  z postępem i Anuluj; milczący serwer jest zgłaszany po 30 s).
- Typ pochodzi z zawartości (pierwsze bajty), nie z nazwy.

| Rodzaj | Pokazywane |
|---|---|
| Obrazy | PNG, JPEG, najwyżej 32 MB, rozmiar odczytany przed dekodowaniem (inne są nazwane i proponowane axross) |
| Tekst, Markdown, kod | po megabajcie („Odczytaj następny megabajt”), długie wiersze obcięte, znaki sterujące zakodowane; znaczniki kolejności bajtów UTF-8/16/32 |
| PDF | tekst jego stron, strona po stronie (← →), tytuł i autor - tu nie ma renderera: narysowane strony to sprawa axross |
| Dźwięk (WAV, MP3, FLAC, Ogg) | długość, format, tagi, przebieg fali WAV - nie odtwarzany (odtwarza go odtwarzacz axross) |
| Wideo (MP4, Matroska, AVI) | długość i rozmiar obrazu - nie odtwarzane |
| Archiwa | wpisy ZIP, TAR i TAR spakowanego gzip (inne są nazwane) |
| SQLite | tabele (← →), kolumny, pierwsze 200 wierszy, odczytane z formatu pliku |
| Wszystko inne | szesnastkowo |

- Esc zamyka; strzałki i Page Up/Down przewijają; Lewo/Prawo przewracają strony PDF i
  tabele.
- *Otwórz w axross* używa własnych przeglądarek axross (przeglądarka obrazów, przeglądarka
  Markdown, przeglądarka SQLite, odtwarzacz multimediów).
- Panel jest nieprzezroczysty i stoi po stronie, gdzie jest więcej miejsca; inspektor
  wskazuje wtedy na niego.

## Wrogie pliki

Każdy dekoder traktuje bajty jako niezaufane.

- **Budżety na jeden odczyt**:
  - 8 s pracy, 64 MB zachowane;
  - skompresowany strumień zatrzymany przy 16 MB (64 MB na plik);
  - najwyżej 500 stron PDF po 200 000 znaków i 2 miliony łącznie,
    200 000 obiektów PDF, limit rekursji;
  - nazwy w archiwach obcięte do 240 znaków (łącznie 4 MB nazw), komórki bazy
    danych do 32 znaków;
  - profil kolorów PNG i skompresowany tekst pominięte, rozmiary sprawdzane
    przed alokacją;
  - pętle sprawdzają budżet i przerywają na obiekt/wpis.
- **Linux**: czytniki działają we własnym procesie (`--viewer-child`)
  ograniczonym do 1,5 GB przestrzeni adresowej i 12 s CPU; czytnik, który to przekroczy, kończy
  własny proces, a okno o tym mówi. macOS i Windows czytają w procesie,
  z tymi samymi budżetami.
- **Żadnych podstawionych potoków ani urządzeń**: lokalny plik jest brany przez uchwyt,
  który nie śledzi żadnego linku i niczego nie otwiera (`O_PATH | O_NOFOLLOW`), sprawdzany,
  czy jest zwykłym plikiem, a potem otwierany przez niego (Linux; gdzie indziej nieblokująco).
  Żadnego dostępu do dysku w wątku okna.
- **Zdalne odczyty** kończą się przy anulowaniu między wywołaniami i rezygnują z serwera,
  który wielokrotnie zwraca mniej niż jedną czwartą tego, o co poproszono; axross, który
  ignoruje offset (starszy niż 0.15.177), jest nazywany.
- Panika w czytniku to pokazany błąd. Nic nigdy nie jest uruchamiane ani zapisywane.
  Wiersze są obcinane przed układem; układane jest tylko to, co widać.
- **Przetestowane**: wrogi korpus (pola rozmiaru 2^64, nieskończone łańcuchy i obiekty
  PDF, bomby dekompresji, archiwa z milionami wpisów, profil PNG
  rozdymający się do 400 MB) i fuzzer trzymają każdy czytnik w tych budżetach na Linuksie, macOS i Windows; okno rysuje wrogie
  archiwa na GPU w teście.

## Spokojnie i prywatnie

- Plik, którego według widoku dostępu nie możesz odczytać, nie jest pokazywany.
- Nowy plik jest pokazywany najwyżej dwa razy na sekundę i pojawia się płynnie; przewijanie klawiszami
  i strony najwyżej dwa razy na sekundę, z płynnym przejściem.
- Panel jest częścią chronionego obrazu (testy trzymają przytrzymane klawisze na tekście,
  Markdownie, zrzucie szesnastkowym, PDF i tabelach oraz kółko przy mierniku błysków).
- Tryb anonimowy wyłącza przeglądarkę (i zamyka otwartą); pliki demo
  pokazują wymyśloną zawartość.

## Nazwy w każdym piśmie

- Czcionki egui rysują łacinę, grekę i cyrylicę.
- Dla CJK, arabskiego, hebrajskiego, pism indyjskich, tajskiego i symboli okno
  przeszukuje czcionki systemu (we własnym wątku, najwyżej kilka sekund) -
  w Linuksie np. `fonts-noto-cjk` i `fonts-noto-core`.
- `AFM_FONT_DIRS` dodaje foldery do przeszukania.
- Znak, którego nie ma żadna czcionka, to ramka.
