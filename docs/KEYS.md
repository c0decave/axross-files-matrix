**English** · [Deutsch](KEYS_de.md) · [Polski](KEYS_pl.md) · [Español](KEYS_es.md)

# Keys and controls

Back to the [full README](README-full.md#use). The Help window (H / F1)
shows the same keys; a test holds this table to it.

## Controls

| Key / mouse | |
|---|---|
| W A S D (arrows) | fly forward, left, back, right |
| Q / E | turn left / right (orbit: round the point), eased: 45° a second, 80° with Shift |
| Space / C | up / down (Page Up / Page Down too; Ctrl held alone is down) |
| Shift | five times as fast, turns faster (speed grows with the height) |
| wheel | flight speed factor; in orbit: zoom (at most twice as near or far a second) |
| right drag | look around (fly) / turn (orbit) |
| M | capture the mouse to look (Esc lets go) |
| Esc | let the mouse go, close the Teleport menu, Help, Settings, Sources, give a connect up, clear the choice |
| F | free flight / orbit and map |
| drag, Shift+drag | orbit: turn, pan (the middle button pans too) |
| click | choose (orbit: and fly there); double-click: fly there |
| / or Ctrl+F | search: text, a glob like `*.iso`, or by access (`is:setuid`, `owner:root` ... - [search words](CITY.md#colours-by-type-or-by-access)) |
| N / Enter | fly to the next hit (Shift: teleport) |
| T | teleport menu, typing filters it: systems, islands, districts, spots, hits; Down/Up (or Tab), Enter takes one |
| 1 - 9, Ctrl+1 - 9 | jump to a saved spot, save one |
| Home | back to the first view (the biggest city, low) |
| Z | frame the chosen island whole (kept while it grows) |
| Overview | the map: the whole world from above (the bar's button) |
| O / Shift+O | open in axross / with the default program |
| L | the colour legend |
| B | heights: skyline / logarithmic / true size (Shift+B: each island its own scale) |
| P | colours: by type / by access (whose, what you may, set-id) |
| V | view the chosen file here (Esc closes; arrows scroll, Left/Right turn pages) |
| H / F1 | help |
| F9 | anonymous mode (also `--anonymous`, the bar's badge, Settings) |
| Ctrl+Q | quit (⌘Q on macOS), see below |

## Quit

Ctrl+Q, ⌘Q, the bar's *Quit* (*Menu → Quit* where the bar is narrow), or
the window's close button.

- Works in a field or a dialog too.
- Exactly Ctrl+Q: with Shift or Alt it is nothing; Q alone still turns,
  with Ctrl held it turns nothing.
- Asks first while an update asked for in the Updates window downloads or
  its new version's start is watched; goes on by itself when the update ends.
- **macOS**: the window has no app menu (winit's default one took ⌘Q past
  the question):
  - so no program name in the menu bar, no About, Services, Hide (⌘H),
    Hide Others (⌥⌘H), Show All; copy and paste are as before;
  - the Dock's Quit and logging out end it without asking; caches and
    settings are still written.
