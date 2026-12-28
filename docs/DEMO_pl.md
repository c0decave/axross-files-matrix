[English](DEMO.md) · [Deutsch](DEMO_de.md) · **Polski** · [Español](DEMO_es.md)

# Demo i tryb anonimowy

Z powrotem do [pełnego README](README-full_pl.md#demo).

## Demo

`axross-files-matrix --demo` (lub *Uruchom demo* w Źródłach, na pustym
ekranie, lub proponowane raz przy pierwszym uruchomieniu) leci przez wymyślone miasto i
komputer. Nic nie jest czytane z dysków ani z maszyny; żaden serwer MCP się nie uruchamia.

| Część | Co ma |
|---|---|
| **Miasto** | katalog domowy laptopa (zdjęcia według roku i miesiąca, muzyka według wykonawcy i albumu, projekty z `node_modules` z dziesiątkami tysięcy maleńkich plików, folder zagnieżdżony na sześćdziesiąt poziomów, świeżo zmieniony świecący zakątek) i NAS (filmy, seriale, kopie zapasowe z plikiem o rozmiarze jednego terabajta - najwyższą wieżą) |
| **Systemy** (menu Teleportacja) | serwer WWW przez SSH i zasobnik w chmurze (otwarte), telefon (wolno się łączy), drukarka wymagająca odblokowania, stary serwer FTP, którego połączenie zawodzi |
| **Komputer** | szesnaście zajętych rdzeni, pamięć, dyski połączone promieniami z katalogiem domowym i NAS |
| **Wycieczka** | z napisami, trwa do klawisza lub kliknięcia; *Wycieczka* w Źródłach uruchamia ją ponownie |

- Wyszukiwanie, inspektor, podglądy (wymyślona zawartość) i Teleportacja działają; Otwórz mówi,
  że to plik demo. Plakietka *DEMO* na pasku.
- `--demo-scale F`: F razy większe; to samo ziarno daje to samo miasto.
- **Własne ustawienia, tylko w pamięci**:
  - twoje foldery Źródeł, miejsca, polecenie serwera i typy „nie pytaj więcej” nie są
    ani pokazywane, ani czytane;
  - axross tej maszyny nie jest uruchamiany; model GPU nie jest nazywany; plik
    ustawień zostaje nietknięty;
  - przenosi się tylko Mniej ruchu; Żywy ruch jest wyłączony
    (`tests/demo_private.rs`).

## Tryb anonimowy

Do zrzutów ekranu, nagrań i pokazów: `--anonymous` (lub F9, plakietka *anonimowy* na pasku,
lub *Ustawienia › Anonimowo od początku*).

| Sposób | Pokazuje |
|---|---|
| **replace** (domyślnie) | wymyśloną nazwę dla każdego pliku i folderu, stabilną, gdy lecisz, tego samego rodzaju (`.heic` pokazuje się jako `.jpg`) i mniej więcej tej samej długości; z losowym kluczem przy każdym uruchomieniu (lub zachowanym: *Te same zmyślone nazwy przy każdym uruchomieniu*) - nieodwracalne |
| **hide** | jedno słowo na element („folder”, „obraz”) |

- **Obejmuje**:
  - nazwy budynków i dzielnic, tytuły wysp (punkty montowania, urządzenia),
    podpowiedzi;
  - inspektor (ścieżka, model komputera i numery seryjne, host, model GPU; rozmiary
    i daty zostają);
  - menu Teleportacja (połączenia, hosty, użytkownicy, miejsca), Źródła (polecenie
    serwera ukryte), wiersz stanu;
  - komunikaty (błędy tylko jako ich rodzaj: „połączenie zostało odrzucone”);
  - `--dump-city --anonymous`.
- **Wyłączone, gdy jest włączony**: wyszukiwanie, podgląd, przeglądarka, Otwórz (ujawniłyby prawdziwe nazwy).
- To sposób pokazywania, nie szyfrowanie: pamięć podręczna przeglądania i ustawienia zachowują
  prawdziwe nazwy; programy, które uruchamiasz (axross, menedżer plików), pokazują własne.
