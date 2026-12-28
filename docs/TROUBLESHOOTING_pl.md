[English](TROUBLESHOOTING.md) · [Deutsch](TROUBLESHOOTING_de.md) · **Polski** · [Español](TROUBLESHOOTING_es.md)

# Rozwiązywanie problemów

Z powrotem do [pełnego README](README-full_pl.md#rozwiązywanie-problemów).

## Okno się zawiesza

`kill -USR1 <pid>` (Linux, macOS) zapisuje każdy wątek, okna ze stosem, do `crash.log`, a okno działa dalej; okno, które nie odpowiada przez 5 s, zapisuje go samo. Dołącz `crash.log` do zgłoszenia błędu ([LOGS_pl.md](LOGS_pl.md)).

## Brak okna lub wolne

Uruchom `axross-files-matrix --adapters` i wklej wynik do zgłoszenia błędu ([GPU_pl.md](GPU_pl.md)).

## Miga

Daleko w dole, gdy lecisz wysoko, na krawędzi dzielnicy: uruchom z `--debug-lod` i wyślij 10 s jego wyjścia.

- Ramka nad widokiem (i wiersz na stderr co sekundę) pokazuje: dzielnice i kafelki zmieniające formę w ciągu sekundy, narysowane bryły, wysokość oka, płaszczyznę bliską (odwrócona głębia, bez płaszczyzny dalekiej), MSAA, czy widok liczy się jako ruchomy, tryb wysokości, adapter i API.
- Wiele zmian na sekundę, gdy widok spoczywa: poziom szczegółowości.
- Brak zmian, gdy miga: głębia, wygładzanie krawędzi lub sterownik - napisz w zgłoszeniu, co.
- Zmiany są celowo stopniowe: dzielnica wrasta w swoje budynki lub zapada się w blok w ciągu jednej trzeciej sekundy, a wysoko musi przekroczyć próg o jedną czwartą, zanim się zmieni.
- Znane migotanie wysoko to był shimmer (drobne szczegóły przepływające o piksel lub więcej na klatkę). Poprawka:
  - wygasza szczegóły do ich średniego światła według ich prędkości na ekranie;
  - wygasza nazwy, gdy przepływają;
  - miesza szybki widok z jego wolną średnią;
  - dzięki temu nurkowanie wysoko migocze około trzydziestokrotnie mniej niż przy 120 i 240 kl./s (`tests/shimmer.rs`).

## Obraz na chwilę ciemnieje

Strażnik błysków przyciemnił część, która miała zamigać ([FLASH_SAFETY_pl.md](FLASH_SAFETY_pl.md)).
