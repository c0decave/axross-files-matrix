[English](KEYS.md) · [Deutsch](KEYS_de.md) · **Polski** · [Español](KEYS_es.md)

# Klawisze i sterowanie

Z powrotem do [pełnego README](README-full_pl.md#użycie). Okno pomocy (H / F1) pokazuje te same klawisze; test trzyma angielską tabelę przy nim.

## Sterowanie

| Klawisz / mysz | |
|---|---|
| W A S D (strzałki) | lot do przodu, w lewo, do tyłu, w prawo |
| Q / E | obrót w lewo / w prawo (orbita: wokół punktu), płynny: 45° na sekundę, 80° z Shift |
| Spacja / C | w górę / w dół (Page Up / Page Down też; sam przytrzymany Ctrl to w dół) |
| Shift | pięć razy szybciej, szybszy obrót (prędkość rośnie z wysokością) |
| kółko | mnożnik prędkości lotu; na orbicie: zoom (najwyżej dwa razy bliżej lub dalej na sekundę) |
| prawy przycisk i przeciąganie | rozglądanie się (lot) / obrót (orbita) |
| M | przechwycenie myszy do rozglądania się (Esc zwalnia) |
| Esc | puszcza mysz, zamyka menu teleportacji, pomoc, ustawienia, źródła, rezygnuje z łączenia, czyści wybór |
| F | lot swobodny / orbita i mapa |
| przeciąganie, Shift+przeciąganie | orbita: obrót, przesuwanie (środkowy przycisk też przesuwa) |
| kliknięcie | wybór (orbita: i lot tam); dwukrotne kliknięcie: lot tam |
| / lub Ctrl+F | szukanie: tekst, wzorzec jak `*.iso` lub według dostępu (`is:setuid`, `owner:root` ... - [słowa wyszukiwania](CITY_pl.md#kolory-według-typu-lub-według-dostępu)) |
| N / Enter | lot do następnego wyniku (Shift: teleport) |
| T | menu teleportacji, pisanie je filtruje: systemy, wyspy, dzielnice, miejsca, wyniki; w dół/w górę (lub Tab), Enter wybiera |
| 1 - 9, Ctrl+1 - 9 | skok do zapisanego miejsca, zapis miejsca |
| Home | z powrotem do pierwszego widoku (największe miasto, nisko) |
| Z | objęcie całej wybranej wyspy (utrzymywane, gdy rośnie) |
| Przegląd | mapa: cały świat z góry (przycisk na pasku) |
| O / Shift+O | otwórz w axross / w programie domyślnym |
| L | legenda kolorów |
| B | wysokości: panorama / logarytmiczne / rzeczywisty rozmiar (Shift+B: każda wyspa we własnej skali) |
| P | kolory: według typu / według dostępu (czyje, co możesz, set-id) |
| V | obejrzenie wybranego pliku tutaj (Esc zamyka; strzałki przewijają, lewo/prawo zmieniają strony) |
| H / F1 | pomoc |
| F9 | tryb anonimowy (też `--anonymous`, plakietka na pasku, Ustawienia) |
| Ctrl+Q | zakończ (⌘Q w macOS), zobacz niżej |

## Zakończenie

Ctrl+Q, ⌘Q, *Zakończ* na pasku (*Menu → Zakończ*, gdy pasek jest wąski) lub przycisk zamknięcia okna.

- Działa też w polu lub oknie dialogowym.
- Dokładnie Ctrl+Q: z Shift lub Alt to nic; samo Q nadal obraca, z przytrzymanym Ctrl nie obraca niczego.
- Najpierw pyta, gdy pobieranie zamówione w oknie aktualizacji trwa lub obserwowany jest start nowej wersji; idzie dalej samo, gdy aktualizacja się kończy.
- **macOS**: okno nie ma menu aplikacji (domyślne menu winit zabierało ⌘Q sprzed pytania):
  - więc brak nazwy programu na pasku menu, brak O programie, Usług, Ukryj (⌘H), Ukryj pozostałe (⌥⌘H), Pokaż wszystko; kopiowanie i wklejanie jak dotąd;
  - Zakończ w Docku i wylogowanie kończą je bez pytania; pamięć podręczna i ustawienia są nadal zapisywane.
