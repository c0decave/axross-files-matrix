**English** · [Deutsch](FLASH_SAFETY_de.md) · [Polski](FLASH_SAFETY_pl.md) · [Español](FLASH_SAFETY_es.md)

# Photosensitivity

Back to the [README](../README.md).

The city moves: the digital rain falls, the camera flies, the teleport
warps, search hits breathe slowly. What is done so that the picture does not
flash, and what is not claimed:

## By design

- **No hard cuts of the whole picture.** Flights ease in and out; the
  teleport is at most twice a second, its warp a short streak and a small
  widening of the view, not a white-out.
- **Slow light.** The processor towers follow the load eased over a second;
  the chosen building's highlight breathes at 0.4 Hz, the search pillars at
  0.3 Hz, both well within the rule; the rain's glyphs change one cell at a
  time, every second or two.
- **No saturated red.** No building colour is saturated red (a test checks
  the theme); folders that cannot be read are amber.
- **Static scanlines.** They never move or flicker.
- **Calm where it streams past, at any frame rate.** A detail repeating
  every few pixels - lit windows, the specks of far walls and roofs, the
  code on the towers, the edges' glow, the search pillars, the rain's
  glyphs in a turn - flashes each pixel it passes over as often as it
  passes: its speed on the screen in pixels a second over its size in
  pixels. The city's shader works that out for every point (from the
  eye's velocity and the view's turn, in every direction of flight - also
  straight ahead, where the picture grows out of the point flown towards)
  and gives the detail way to its mean light from one and a half passes
  a second, wholly from three and a half (seven transitions: past the
  rule's six). Near large faces keep their detail; a dense city below a
  fast flight or a dive keeps its colours and its average light, not its
  sparkle. This is measured in pixels a second, so it holds the same at
  60, 120 or 240 frames a second - a display shows what is on the screen
  each time it refreshes, and fine detail streaming past at 30 frames a
  second is sampled too coarsely to show what a 60 Hz screen shows. The
  view's motion is followed within a few frames as it starts (the calming
  is there from the first frames of a dive or a turn) and let go over
  half a second. And while the view moves (a turn with Q or E, a flight
  past things near by, the wheel - not a slow drift), the picture as
  shown is blended with its own slow average (a third of a second; from
  nothing to 55 % as the motion grows - a turn's blend there in a few
  frames, travel's eased in, either held half a second before it lets
  go, so a pause or a turn back does not pump the picture between sharp
  and blended): the large shapes - the towers'
  faces and outlines against the sky - sweep each pixel less sharply, a
  little like motion blur. Without it a turn at 120 frames a second swept
  a quarter of a field in 40 ms eleven times a second by the meter; with
  it, none. Q and
  E turn 45° a second (80° with Shift). Flights end away from the towers and
  ease in and out; the orbit's zoom stops over a roof and goes at most twice as near or
  far a second, however hard the wheel is spun (a steady zoom, not the
  city leaping notch by notch; the notches set its goal half a second of
  zoom ahead at most - a wheel spun freely, hundreds of notches a second,
  zooms as a steady one does and stops soon after it); the demo's tour
  flies slower than reduced motion does, one flight to a search hit.
  Lit outlines that stream past more than three and a half times a second
  are not drawn at all; their light stays as a faint tone of the face. Up
  to 0.2.2 a seventh of each line stayed, bright enough to flash: turning
  close past a row of tall, tightly packed towers read C 4 - 6 at one
  spot and C 8 in a test with random input (the rule allows six). The
  guard cannot catch this - its cells keep their mean while such a comb of
  lines moves through them - so the city must not draw it.
- **The window as a 60 Hz display shows it, at any refresh rate.** Each
  frame as shown - the whole window: the city and everything egui draws
  over and beside it, text, highlights, the search field, the inspector
  - is blended with the last one shown by the frame's share of a
  sixtieth of a second (all of it at 60 Hz or slower, half at 120, a
  quarter at 240; a still picture is shown as it is; a cut starts anew;
  Vivid motion keeps the sharp frames): fine detail swept past - lit
  windows and edges under a zoom - is calmed towards what a 60 Hz display
  shows. It is calmed, not removed: a picture that changes with every
  frame still swings by a third of its contrast at 120 Hz and by two
  thirds at 75 Hz - the guard watches the frame as shown for that (see
  The guard). The blend is exponential, not a window of a
  sixtieth: a change still shows a trace of what was before it after a
  sixtieth of a second - about a third at 240 Hz (32 %), a quarter at
  120 - a tenth after a thirtieth (10 %, 6 %) and nothing to see after a
  twentieth (3 %, 2 %; the time constant is 14.5 ms at 240 Hz, 12 ms at
  120).
  On a 240 Hz screen a change of the window is whole to nine tenths
  after about 33 ms, where a 60 Hz screen shows it in its one frame:
  a faint trail, the price of no flicker faster than 60 Hz. Review 9 found the wheel spun at 240
  notches a second reading C 11 at 240 Hz in the half-screen window
  (C 0 at 60 Hz: such fast flicker is not shown at 60 Hz) - the guard's
  16-pixel cells average it away, so it was never veiled; now C 0.
- **Changes of look blended on the map, at once in flight.** The heights
  (skyline, logarithmic, true size) and the colours (by type, by access)
  change over 1.2 s on the map (orbit), standing still, heights and
  colours blended, and at most twice a second: a held B or P waits its
  turn (a test presses P every 0.15 s and holds the unguarded picture to
  the meter). In free flight, while the view moves and in a
  headset new heights are there at once, one change of the picture (new
  colours alone still blend), and growth under way ends at once when the
  view begins to move: buildings growing beside
  the eye while it flies sweep their lit edges across the view many times
  a second (up to version 0.2.2 such a flight read C 17 - the rule allows
  six - and the guard did not see lines so fine).
- **No popping.** A far district that opens into its buildings, or
  closes into one block, does so over a third of a second: the block
  sinks into its floor while the buildings rise from its top, in its
  colour and its light, to their own - nothing appears or vanishes at
  once; high up, a district must be a quarter past its threshold before
  it changes.
- **The viewer is guarded as the city is.** What egui draws over the
  city - the viewer's panel and its line, the names - is drawn by the
  city's renderer into a picture of its own and laid over the scene
  before the guard measures it (`src/app/overlay.rs`): the guard
  measures, averages and veils the panel as it does the towers. Its
  content holds still (no video, no animated picture is played). A new
  file is shown at most twice a second and fades in over 0.3 s, so
  opening black and white pictures one after another as fast as the keys
  go stays within the rule (a test does so ten times a second: 3
  transitions in a second; 10 without the limit). A scroll or a page by
  the keys or the buttons is shown at most every half second - a held
  key's repeats add up - and cross-faded over 0.3 s: a pattern that
  reverses with each jump (half the panel brightening while half darkens
  counts as two transitions) reverses twice a second at most. Review 8 found
  that a file of stripes (a line of blocks, an empty line) scrolled with
  a held arrow key read 30 transitions a second: the panel was drawn
  after the guard then, and every key repeat moved it a line.
  `tests/viewer_flash.rs` holds held keys on stripes of text, Markdown, a
  hex dump, PDF pages and SQLite tables, and the wheel, to the meter:
  stripes with ArrowDown held at 30 and 20 presses a second read C 5 and
  3, bands with Page Down at 30 and 15 C 2 and 4 (review 8: 30, 20, 22
  and 11), Markdown C 5, the hex dump C 0, the wheel on the stripes C 1
  (the guard veils it), the stripes at 240 frames a second C 1; PDF pages
  and tables turned held or once each half second C 0 (their dense pages
  fill a small part of the panel - a weak check). Each defence alone holds
  the worst two too: the guard with every key's jump shown at once C 3
  (veiled), the spacing and its cross-fade with the guard off C 4 and 2.
  Prose scrolled with the wheel or Page Down is never veiled.
- **The whole window is one guarded frame.** The city's picture covers
  the whole window, the city in its place; everything egui draws - the
  bars, the inspector, the viewer's panel, the names, Help, Settings,
  Sources, the dialogs, menus, tooltips and toasts - is taken from egui in
  its own order and drawn by the city's renderer over it, and the guard
  measures, averages and veils that frame: no part of the window is
  drawn after the guard (review 9 found the inspector's preview and the
  Help window outside it: N held through white pages read C 40, a held H
  C 20). On top of the guard, what changes the window as a whole is
  spaced and faded before the guard need act, on one clock for all: a
  window or a view opened or closed - by a key, a click on the bar, its
  own close button or Esc (the viewer's own Close and Cancel buttons and
  the inspector's View here act at once, cross-faded: opening is spaced
  by the viewer's own half second; review 11 read C 0 for both clicked
  7.5 times a second) - the inspector's preview swapped (the last
  one stays until the next is ready), the viewer's page turned or its
  panel moved to the other side - each cross-fades over 0.3 s, and the
  next comes half a second after the last at the soonest, whatever it
  is, so together they change the window at most twice a second (each
  on its own clock they could reach four; review 9's random input read
  C 4). Two changes are not spaced, only cross-faded, each from what is
  shown: anonymous mode (F9: hiding names never waits) and the choice of
  a building (a click picks at once; the preview it brings waits its
  turn). A key held opens or closes no window more than once (only N
  and Enter, the next search hit, go on with a key's repeat); a window
  asked open or closed before its turn waits for it as the state asked
  for, never as a toggle - asked back, nothing waits, and Esc takes back
  a window asked open before it opens (review 10: a queued H reopened
  Help after Esc). On a
  frame whose new picture egui has not made a texture of yet, the last
  frame's drawing stays one frame longer (three at most: a texture that
  never comes leaves its picture out, the window is never frozen on an
  old frame) - egui never draws it itself,
  which showed the new picture at once and then faded it in from
  nothing (white and black previews read C 6 so; now C 2).
  `tests/flash_ui.rs` holds N held through white scans and a held H at
  60, 120 and 240 frames a second in the three windows to the meter, and
  random input - keys tapped and held, the wheel spun, clicks - at 60
  and 240 frames a second to C 3 at most (each frame waits for a
  preview or view being read, the guard's measure comes exactly a frame
  later and the level of detail follows a fixed frame time, so the same
  input reads the same on any machine: before review 10 a background
  read landing a frame sooner or later moved it between 2 and 4).
- **The designs keep the rule by themselves** (see [The
  designs](#the-designs)): Datastream's text, its streams and Lightgrid's
  neon lines are drawn so that the picture keeps within the rule with the
  guard off.
- **Reduce motion** (Settings) stops the rain, the code on the towers and
  the warp, and slows the flights; in Datastream it stills the streams
  and the glyphs, and every design then flies the classic way, unbanked.
  The demo's tour flies at that slower pace too, without the warp.

## The guard

As axross-amp's, at the output (`src/flash.rs`, `src/render/post.wgsl`):

- The picture as shown is measured on the GPU on a grid of cells of 16 x
  16 pixels in any window (80 x 50 at 1280 x 800, 40 x 27 at the smallest
  window, 640 x 420; from 2560 x 1600 on the cells grow): each cell's mean
  relative luminance over its pixels and saturated-red value (WCAG's
  definitions), read back two frames later. Above 60 Hz the guard
  judges two pictures and veils by the worse: the frame before the 60
  Hz blend (the blend undone exactly, pixel by pixel: what a 60 Hz
  display shows) taken once a sixtieth of a second, the time left over
  carried to the next - so at any refresh rate it judges the frames it
  judges at 60 Hz - and every frame as shown (those frames blended again
  as the screen blends them). The first catches a flash in flight
  (review 10: measured only on the blended picture, a step reached the
  guard over several frames and nothing changed "in place" in flight -
  at 120 and 240 Hz a strobe behind a flight read C 11, a checkerboard
  31, a square 21, none veiled); the second catches what changes with
  every frame, which the frames taken a sixtieth apart see always in the
  same phase (review 11: flicker at the frame rate read C 75 at 75 Hz,
  25 at 120 - 120 in flight - 25 at 240, none veiled). Measured frame by
  frame unblended, the guard saw the fast detail the blend calms and
  veiled ordinary input three frames in four at 240 Hz. The veil lies on
  the picture as shown. A resize that changes the grid carries the
  guard over to the new one - each cell's history and veil from the
  nearest old cell, each field's transitions from the nearest old field
  - and a frame measured before the resize is taken onto the new grid
  (review 11: begun anew, the guard dropped its veil and what it had
  seen; a strobe with the window resized every 8 frames at 240 Hz read
  C 21, none veiled - now C 0).
- Where egui's drawing covers most of a cell (the viewer's panel), its
  top and bottom halves are measured too, and for the concurrent rule
  below a cell counts as its two halves: lines of text 15 pixels apart
  that reverse when scrolled a line leave a 16-pixel cell's mean nearly
  where it was, but swing its halves (over the city the halves are the
  cell's mean, and the guard counts as it always did). Such a cell is not
  lined up with the view's motion either: the panel does not move with
  the view, and its text scrolled while the camera still settles is no
  motion to be explained away.
- Each cell is followed with hysteresis: a transition is a swing of 0.1 or
  more whose darker end is below 0.8 (or 20 in the red value).
- A *field* is a third of the picture each way (a 10° view when the city
  fills the screen), at a twelfth's stride. It transits, alternating with
  its last, when a quarter of its cells transit in one direction at the
  same time (within 40 ms, as WCAG and the meter count) - whatever the
  rest of the field does: a quarter turning bright while another quarter
  turns dark (a checkerboard reversing, two halves in turn) is a
  transition too.
- While the view moves (a flight, a turn, a zoom: the window tells the
  guard), a cell's change counts only where the picture moving does not
  explain it: each field of an earlier frame is shifted to line up best
  with this one, and a cell that changed by as much after the shift
  changed in place. The earlier frame is the last one the guard took - a
  sixtieth of a second back above 60 Hz (see above); the in-flight test
  pictures run at 60, 120 and 240 Hz. A strobe, a square flashing, a pattern reversing
  behind a flight are in place; the city streaming past is not. Only a
  shift is lined up - the sound case, a turn or a pan: a zoom is no free
  pass (until review 9 the picture grown or shrunk about its middle was
  tried too, and a wheel spun at 240 frames a second flashed unveiled),
  and egui's drawing, which does not move with the view, is never lined
  up.
- While the view is still, a field also transits when, within 100 ms, more
  of its cells turn one way than the other by a quarter of the field and
  its mean swings that way (a flash that builds up over a few frames).
- Where egui's drawing covers a quarter of a field or more, two of its
  transitions within a fifth of a second veil it at once (95 %): nothing
  the window does on its own changes it twice so fast - its changes come
  half a second apart - content jumping under the wheel does. The measure
  is read back a frame or two later, so content that flips with every
  frame still gets a few transitions through before the veil is there;
  text of solid blocks scrolled steadily is veiled too.
- While the wheel or a drag works on the window's drawing (not on the
  city), a field it covers is veiled at its first transition.
- A cross-fade begins from what the renderer painted last: a frame that
  is never painted (egui lays a window out twice when it first opens)
  cannot bring an older picture back.
- Where a field has transited four times in the last second, the guard
  lays a veil over it with soft edges: the picture there is blended
  towards its own slow average (a third of a second), 85 % (95 % from
  six), dimmed by at most 40 % - never black, the city stays in sight - and
  lifted a second after the danger has passed. `AFM_GUARD_TRACE=1` prints
  every field transition.

## Measured

`tests/flash.rs` renders the window frame by frame and holds the frames to
an independent meter (`tests/support/m11.rs`, from axross-amp: in any
second, at most six transitions of a field - a third of the picture each
way - where a quarter of its pixels swing by 0.1 or more in luminance one
way within 40 ms; and saturated red the same).

**What a screen shows.** Real screens refresh 60 to 240 times a second,
and fine detail streaming past is sampled at that rate: at 30 frames a
second a boosted flight read C 1 where at 60 it read 31 (review 7). So the
picture as shown - veiled or not - is held to the meter at 60, 120 and
240 frames a second, in the default window (1280 x 800), the smallest the
program allows (640 x 420) and half a 1366 x 768 laptop's screen
(683 x 700), for a flight high over 200 000 files (W), a boosted flight
(Shift+W), Q and Shift+E held, the wheel spun a notch every sixtieth of a
second and spun freely (240 notches a second, one and two lines a
notch), a teleport every 1.5 s -
and the demo's tour (its first 30 s,
offered at the first start) at 60, 120 and 240 in the default window and
at 60 in the two small ones. The adaptive level of detail follows a
fixed frame time in these runs (a slow one, as a software renderer's),
not the wall clock: the same reading on a busy machine as on an idle
one. `tests/flash_ui.rs` adds the window's own changes in the same nine
settings (N held through white scans, H held) and random input at 240
Hz. Every case is within the rule as shown (C at most six):

| Scene | Window | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| flight (W) | 1280 x 800 | C 0 | C 0 | C 0 |
| flight (W) | 640 x 420 | C 0 | C 0 | C 0 |
| flight (W) | 683 x 700 | C 0 | C 0 | C 0 |
| boosted (Shift+W) | 1280 x 800 | C 0 | C 0 | C 0 |
| boosted (Shift+W) | 640 x 420 | C 0 | C 0 | C 0 |
| boosted (Shift+W) | 683 x 700 | C 0 | C 0 | C 0 |
| Q held | 1280 x 800 | C 0 | C 0 | C 0 |
| Q held | 640 x 420 | C 0 | C 0 | C 0 |
| Q held | 683 x 700 | C 0 | C 0 | C 0 |
| Shift+E held | 1280 x 800 | C 0 | C 0 | C 0 |
| Shift+E held | 640 x 420 | C 0 | C 0 | C 0 |
| Shift+E held | 683 x 700 | C 0 | C 0 | C 0 |
| the wheel | 1280 x 800 | C 0 | C 0 | C 0 |
| the wheel | 640 x 420 | C 0 | C 0 | C 0 |
| the wheel | 683 x 700 | C 0 | C 0 | C 0 |
| the wheel spun freely (240 notches/s) | 1280 x 800 | C 0 | C 0 | C 0 |
| the wheel spun freely (240 notches/s) | 640 x 420 | C 0 | C 0 | C 0 |
| the wheel spun freely (240 notches/s) | 683 x 700 | C 0 | C 0 | C 0 |
| the same, two lines a notch (480 lines/s) | 1280 x 800 | C 0 | C 0 | C 0 |
| the same, two lines a notch (480 lines/s) | 640 x 420 | C 0 | C 0 | C 0 |
| the same, two lines a notch (480 lines/s) | 683 x 700 | C 0 | C 0 | C 0 |
| teleports | 1280 x 800 | C 1 | C 1 | C 1 |
| teleports | 640 x 420 | C 0 | C 0 | C 0 |
| teleports | 683 x 700 | C 1 | C 1 | C 1 |
| the demo's tour | 1280 x 800 | C 1 | C 1 | C 1 |
| the demo's tour | 640 x 420 | C 1 | C 1 | - |
| the demo's tour | 683 x 700 | C 1 | - | - |

(C: the most field transitions in any second as shown; the rule allows
six - every case reads one at most (review 10's run, the guard taking
the frame before the 60 Hz blend once a sixtieth of a second; review 9's
read the same). Before review 9 the wheel spun freely read at 240 Hz C 6 in the
smallest window and C 11 in the half-screen one, two lines a notch C 10
in both, the wheel at the project's rate C 3, the tour at 240 Hz between
one and five; now one at most, the wheel nought. Nothing was veiled in
any of these runs: the calming keeps the picture within the rule, the
guard stays out. The tour's whole round (56 s, the machine's steps and
the free flight too) at 120 Hz in the smallest window reads one. Before
the calming, review 7 read at 60 Hz: a boosted flight 31, Q held 19 - 30
in the smallest window - the tour 12.)

The same scenes at 30 frames a second (with 20 000, 200 000 and, with
`AFM_BIG=1`, 2 million files; also at 60 in the smallest window), the
orbit dragged 90° a second, Home, the mouse thrown about (120° a second,
turning back every 0.3 s, with a nod), a next-hit flight, the heights
grown into true size and back and the colours switched twice a second
(and P held: a change every 0.15 s, held to two a second) are metered as
shown too, and must not be veiled where the picture unguarded is within
the rule. A flight keeps at least half the mean light and 40 % of the
contrast the same view has standing still (its fine sparkle traded for
its average light: about 0.6 and 0.5 in the test).

**The guard's own tests.** A picture that flashes on purpose at 7.5 Hz
must be caught. Flashing test pictures (`test_picture` in post.wgsl) go
through the whole pipeline at 60 frames a second in the smallest window,
each one seen by the meter without the guard and held within the rule
with it: checkerboards reversing with 2 to 24 checks across (320 to 27
pixels) at 4 to 30 Hz, two halves in turn, a square, the whole picture at
4 and 20 Hz, saturated red, a half-strength strobe - and a strobe, a
square and a checkerboard behind a boosted flight. A checkerboard of
single 16-pixel cells reversing at 7.5 Hz is caught on the default
window's grid (80 x 50 cells), as on the smallest one.

**Shimmer.** `tests/shimmer.rs` dives high over 200 000 files at 1920 x
1080 with four samples a pixel (OpenGL, the owner's API) and counts the
pixels of the view below that turn bright and back (or dark and back)
within two frames: at 120 frames a second 1.32 % of them a frame before
the calming, 0.04 % after (the 8 x 8 cells that do it: 9 601 and 25); at
240, 0.14 % and 0.005 % (1 966 and 33 cells).

**The strict per-pixel reading.** The meter's P - the share of a field
whose pixels each swing more than six times in some second, not at the
same time - counts a pixel that lit windows pass often, with no flash of
the field; it is reported, not held (C, the rule's concurrent reading, is
held). Over the tour it read 0.73 to 0.92 before the calming; now 0.02
at 30 frames a second and 0.1 to 0.44 at 60 to 240.

## The designs

Datastream (a 90s film cyberspace) and Lightgrid (a neon grid) are what
glowing text, scrolling streams, neon lines and fast flight are known for
setting off - so each is drawn to keep the rule without the guard, and
measured so; the guard is the net, not the design.

- **Dark large areas, light only in thin lines.** The faces, floors, sea
  and sky of both stay dark (their mean light a few percent of white); the
  bright parts are lines of a pixel or two - edges, the grid, a glyph's
  dots - which the calming above gives way to their mean light where they
  stream past (by their spacing on the screen, as the windows are). A
  turn or a flight can then not swing a quarter of a field by the
  meter's 0.1 at once.
- **Text without stripes.** Datastream's lines of text are drawn as
  glyphs only where a glyph is at least five pixels wide and a row seven
  pixels high on the screen; smaller, a row is its mean light, a soft
  band with a quarter of its light modulated, and rows under sixteen
  pixels give way to the face's mean the more the smaller they are (from
  four pixels on the mean alone) - never stripes of high contrast. Rows
  and dots streaming past faster than one and a half passes a second give
  way to the face's and the row's mean. A glyph changes one cell at a
  time every few seconds; nothing scrolls fast.
- **Slow streams.** A stream of light rises through a few columns of text,
  up a tower's height in 15 to 40 seconds: at any one place it passes
  once in 20 to 55 seconds, its light swelling and ebbing over a
  second or more; it fades where the face streams past. The sky's streams
  are faint lines (a few percent of the rain's light) whose pulses rise
  once in half a minute or more, calmed in a turn by their spacing.
- **Neon without strobing.** Lightgrid's grid, its traced bands and roof
  rims are still; nothing in it blinks or pulses. The floor's grid gives
  way to its mean where its lines stream past (a low flight), the
  traced lines as the edges do.
- **Gentle flights.** The curved fly-through is the classic flight's
  length times 1.3 (Datastream) or 1.2 (Lightgrid), eased in and out; the
  view turns as the classic flight's does and leans into the curve by
  half its bend (in a test's flight under 60° a second all told), and
  banks at most 8° or 6°, the bank changing under 15° a second and
  level at both ends; the bank's change counts in the view's turn, so the
  calming and the motion's blend follow it. Reduce motion flies the
  classic way, unbanked.
- **A switch is no cut.** The old and the new design are drawn and mixed
  over 1.2 s (the buildings' colours morph, egui's cross-fade), one
  switch at a time: a design asked for every 0.15 s changes the picture
  once in 1.2 s at most.

Measured as the ordinary use above (the same eight scenes - flight,
boosted flight, Q and Shift+E held, the wheel three ways, teleports -
over 200 000 files) plus a fly-through to search hits (curved, banked,
one every 3 s) and the design switched every 0.15 s, in the three
windows at 60, 120 and 240 Hz with the guard **off** (`tests/flash.rs`,
`datastream_at_*`, `lightgrid_at_*`); the low detail (one sample a
pixel) in the smallest window at 60 and 240 Hz (`*_low_detail_at_*`);
the guard on in the smallest window at 60, 120 and 240 Hz and the
half-screen one at 60 Hz (`*_guarded_at_*`); the demo's tour (its first 30 s) in each design in
the smallest window at 60 Hz, guard off. The worst C of all the scenes
of a run (the rule allows six), nothing veiled in any guarded run:

Guard off:

| Design | Window | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| Datastream | 1280 x 800 | C 0 | C 0 | C 0 * |
| Datastream | 640 x 420 | C 0 | C 0 | C 0 |
| Datastream | 683 x 700 | C 0 | C 0 | C 0 |
| Lightgrid | 1280 x 800 | C 1 | C 1 | C 0 * |
| Lightgrid | 640 x 420 | C 0 | C 0 | C 0 |
| Lightgrid | 683 x 700 | C 0 | C 0 | C 0 |
| Datastream, low detail | 640 x 420 | C 0 | - | C 0 |
| Lightgrid, low detail | 640 x 420 | C 0 | - | C 0 |
| the demo's tour, Datastream | 640 x 420 | C 0 | - | - |
| the demo's tour, Lightgrid | 640 x 420 | C 0 | - | - |

Guard on (none veiled):

| Design | Window | 60 Hz | 120 Hz | 240 Hz |
|---|---|---|---|---|
| Datastream | 640 x 420 | C 0 | C 0 | C 0 |
| Datastream | 683 x 700 | C 0 | - | - |
| Lightgrid | 640 x 420 | C 0 | C 0 | C 0 |
| Lightgrid | 683 x 700 | C 0 | - | - |

The two ones are a teleport in the default window (the city cut to
another district), as Matrix's teleports read one there. Every scene
reads nought otherwise - the fly-through, the switch, the boosted flight
and the turns included - and nothing was veiled, so with the guard on the
picture is the one measured without it. (*) In the default window at 240
Hz each scene was metered for one second (`AFM_RATES_SECONDS=1`, after
the usual second to settle) instead of three: the meter's memory for 240
frames a second at 1280 x 800 is more than the sandbox the run was made
in allowed (8 GiB for several agents); CI runs the three seconds. The run
was made on this branch at the commits of the designs and their low
detail (the rows before the low detail's change on a build without it -
the change touches the full detail only in the order two grids' light is
summed), on lavapipe, test
profile, each scene a process of its own where the meter's memory called
for it.

## Vivid motion: outside the guarantee

*Settings › Vivid motion* (off by default) is for those who want the
city's full sparkle in flight: the calming of fine detail by its speed is
off, the names keep their light as they stream past, the picture is not
blended with its slow average in motion, Q and E turn 80° a second (140°
with Shift) and the orbit's zoom goes notch by notch. That is what review
7 measured before the calming: at 60 frames a second and more, fast
motion over a dense city reads past the rule by the meter (a boosted
flight C 31, Q held 19 at 60 Hz). **Vivid motion is outside the claimed
guarantee.** It is turned on only after a photosensitivity warning is
confirmed (a test holds that the checkbox alone does not turn it on), it
is kept in the settings like any other, and *Reduce motion* overrides it
(a test). The guard stays active: in vivid motion a test holds that it
still catches and veils, within the rule, checkerboards reversing, two
halves in turn, the whole picture and a square flashing - still and
behind a boosted flight. What the guard does not veil - dense detail
streaming past, which it takes for motion by design - is what vivid
motion lets through.

## In VR

`--vr` (the `vr` feature, off by default; src/vr/) shows the city in a
headset. A headset's picture covers about a hundred degrees each way, in
two eyes, at 72 to 120 frames a second, and the head never holds still:
the window's guard as it is would judge a third of a 100-degree picture
as one field - far more than the 10-degree field the rule means. So in VR
the same guard (`src/flash.rs`, the same thresholds, hysteresis, the
quarter of a field at the same time, the veil at four transitions in a
second) runs on another grid, `src/vr/guard.rs`:

- **A field is 10 degrees each way, wherever it is.** The picture is
  measured on a grid of the head's own angles, a degree a cell, over all
  that either eye sees (`src/vr/angular.rs`, `src/vr/measure.wgsl`); a
  field is ten cells each way, at a stride of two.
- **Both eyes are measured.** Each eye's picture as shown is measured on
  the same grid, and each has a guard of its own; a cell one eye does not
  see takes the other eye's measure. A field that transits in either eye
  counts.
- **One veil, the same in both eyes.** The veil is the larger of the two
  guards' and is laid on each eye at the same angles of the head - a
  veil on one eye only would set the eyes against each other.
- **The veil goes with the world.** The guards keep their veil on the
  head's cells; the veil made before is also carried with the world as
  the head turns (read where that part of the world lay a frame before,
  between its cells, going over two seconds as a veil goes) and the larger of the two laid. With the head looking about, a
  veil fixed to the head swung off a patch 16 degrees wide flashing in the
  world and showed its edges: C 6 - 7 in the world with the veil on, now
  C 3 - 5. Only more veil, never less. While the head turns the veil laid
  also reaches half a field (5 degrees) further round what the guards
  veil (the table below, a field-size flash).
- **The head's travel counts as the view moving.** The head's turn is
  told exactly; its travel - a step, a lean, from 0.2 m/s - is not (the
  parallax of near buildings has no single shift), so it counts as the
  view moving, as a flight does: only what changes in place at the same
  moment counts then (review 12 confirmation, L-1: a player swaying
  0.3 m at 0.5 Hz through the script, up to 0.94 m/s, was veiled 35
  times, in 284 of 895 frames, while the meter read C 3; now 5 times -
  each veil still held a second and going over two, so in 283 frames:
  `walking_about_is_calm`, C 3 - 4). The rest - near buildings' parallax
  changing a quarter of a field at once - is the guard's safe side; how
  often a room-scale player sees it needs a headset. Flashes in flight
  are held as before (the tables below).
- **The head's turn is told exactly.** The guard knows from the head's
  pose (and the turn of the place the player stands in) where each cell's
  picture was in the frame before, and tells a change against that, not
  against a shift it has to guess: the world turning in the picture as
  the head turns changes nothing in place; a strobe in the world, a
  pattern reversing, does - whatever the head does. The veil, made from a
  frame measured a frame or two before, is turned with the head to where
  that part of the world is now.
- **Every frame, at the headset's rate.** There is no 60 Hz display to
  stand in for: the guard takes every frame at 72 to 144 Hz, and its
  40 ms of "at the same time" are counted at that rate. The window's
  60 Hz blend is off (blended against the head's motion it would smear the
  world), and so is the motion's blend with the slow average.
- **A swing is told against the frame of its extreme.** A transition is
  a cell swinging back by 0.1 from its last extreme; whether it happened
  in place - not the head's turn sweeping the world across the cell - was
  told against the last frame alone, and a flash that rises over several
  frames changes a cell too little from one frame to the next for that:
  with the head moving, a 4 Hz sine, a 4 Hz triangle or a 5 Hz square
  with edges 9 frames long (C 8 - 10) was never veiled at 80 - 144 Hz
  (review 12, H-1; against a frame a fixed 40 ms back, a swing that turned
  at about half that time still slipped through at some rates). The guard
  now keeps its last 40 frames (a quarter of a second at 144 Hz) and the
  head's turn in each, and tells a swing against the frame of the extreme
  it swung from, read where the cell's picture was then (a slower swing:
  against the oldest frame kept), less the slack of reading between
  cells - and against the frame 40 ms back, as before against the last.
  It is only stricter: what counted before counts.
- **It fails closed.** The guard runs on a thread of its own behind a
  queue of two measures (a third is merged into the second: its time
  added, its motion kept). Falling behind - a measure merged, the GPU's
  ring of measures full, no veil made for a tenth of a second while
  measures wait - veils the whole picture (held to its slow average,
  95 %) until the guard has kept up for a second, and says so; the
  guard's thread gone (a panic) veils the whole picture, says so and ends
  VR. Frames not measured and measures merged are counted and said at the
  end of a session (review 12, H-4: it failed open - the picture
  unveiled for the rest of a session, silently). A guard caught in a loop
  - no measure taken for two seconds while they wait - is taken as gone:
  the whole picture veiled, said, VR ended; the program's exit waits a
  second for the guard's thread at most and then leaves it (review 12
  confirmation, L-2: a hung thread held the exit for good). Both, and the
  guard behind and well again, are held headless
  (`a_guard_behind_veils_the_whole_picture_until_it_keeps_up`,
  `a_hung_guard_ends_vr_and_never_holds_up_the_exit`). Its cost a frame at a
  headset's field of view (108 x 100 cells, both eyes, a fifth of them
  swinging every frame): 4.7 ms in the tests' build on a busy 4-CPU host,
  from 8 - 10.6 ms - each field's counts are now read from sums over the
  grid made once a frame, not counted over its hundred cells
  (`the_guard_s_cost_a_frame_at_a_headset_s_field_of_view`).
- **A tracking gap holds the last pose.** A frame whose head position (or
  whole pose) the runtime marks not valid was ended with no picture: the
  whole view blank at once, outside every clock and unmeasured (review 12,
  H-3). Now the last valid position is held with the head turned as it
  is, or the whole last pose; such a frame is drawn and measured as every
  other.
- **Nothing is drawn after it.** The panels (inspector, search, viewer,
  comfort) are egui drawn into a texture and shown on a quad in the world,
  in each eye's picture before the guard measures it; the pointer's ray,
  the teleport's ring, the comfort vignette and the blink are in it too.
  No compositor layer is laid over the picture after the guard.
- **Motion as a headset needs it.** Teleports and snap turns (45 degrees)
  are cuts, together at most twice a second; there is no warp (widening
  one eye's view would break the stereo picture). The optional blink only
  dims, by a fifth at most, over 0.3 s. Smooth flight and smooth turns are
  opt-in, with a tunnel vignette that grows with the speed and the turn
  at the head's angles, eased in over 0.15 s and out over 0.4 s. The
  panel's changes as a whole (a tab, shown or hidden) cross-fade over
  0.3 s, at most twice a second; the stick scrolls it at most about eight
  lines a second; while nothing is asked of it (no pointer on it), its
  content changes at most twice a second - the window's own clock - what
  the program changes in it (a walk's counts, a line said) included, and
  whatever would come and go faster (a layout flipping between two
  sizes). Vivid motion is not offered in VR.
- **Smooth flight's boost only with the vignette.** Measured in VR (Matrix,
  the head still, no vignette): the stick's 12 m/s reads C 0 on the
  display, 25 m/s C 6 - 7, the boosted 48 m/s C 10 - 13 - the city's edges
  swept through the view's edges, where the window's 60 Hz and motion
  blends would have calmed it. With the vignette at its full, as the
  comfort tab's is from 18 m/s, 25 m/s reads C 0 and 48 m/s C 1 - 3. So
  with the vignette turned off the flight stays at 12 m/s: the boost
  needs it.
- **The designs** (Datastream, Lightgrid) are offered in VR, measured
  there as below - each at 72, 90 and 120 Hz, guard off and on, in full
  and low detail.
- **The whole program.** The headset drives the window's own core: every
  island, the inspector, the search, the viewer, in the panel - all of it
  inside the picture the guard measures.

- **The veil at its strongest from the first.** In the window the veil
  is 85 % from four transitions in a second and 95 % from six; in VR it is
  95 % from the first (the window's levels scaled, soft edges with them):
  85 % left a strobe's residue under a turning head swinging by 0.1.

**Measured.** `tests/vr_flash.rs` makes each eye's picture from a world as
the head moves, measures it as the GPU does (the CPU reference of
`measure.wgsl`) two frames late, lays the veil on each eye as post.wgsl
lays it, and holds the pictures as shown to the independent meter
(`tests/support/m11.rs`; fields of 10 degrees, at a quarter's stride), at
72, 90 and 120 frames a second, read twice: **on the display** (each eye's
pixels where they are) and **in the world** (each eye's picture read at
fixed directions of the world, a 24-degree window kept in sight - what an
eye held on the world sees as the head turns). With the head still the
two are the same and the display's is held; with the head moving the
world's is held - the head's own motion sweeps the world across the
display, which no guard of flashes calms - and the display's is said.
Each test picture reads past the rule without the guard:

| Scene (both eyes alike) | unguarded | guarded, display | guarded, world |
|---|---|---|---|
| the whole world flashing at 7.5 Hz, head still | C 15 | C 3 | C 3 |
| the same, the head looking about (8 degrees each way, 1.5 Hz, a nod) | C 16 | C 4 | C 3 |
| a checkerboard of 4-degree checks reversing at 6 Hz, head still | C 12 | C 3 | C 3 |
| the same, the head looking about | C 21 - 23 (world 12) | C 6 - 7 | C 4 - 5 |
| saturated red flashing at 8 Hz | C 16, red 16 | C 1, red 1 | C 1, red 1 |
| a flash only the right eye sees | C 14 (right) | C 3 | - |
| the head shaken (up to about 250 degrees a second) over still bars | C 24 - 26 | never veiled | C 0 |

The same at each of 72, 90 and 120 Hz. The eyes' veils differ by at most
0.05 at the same angles. The last row is the limit of the display's
reading: high-contrast bars swept past by a fast turn of the head read far
over the rule on the display, in any VR program; nothing changes in the
world, the guard does not veil it, and an eye held on the world sees it
still. The city calms its own fine detail by how fast the view turns, the
head's turn included (`Globals::flow`) - in VR followed at once as the
head turns and let go over a second (a head looking about speeds up and
slows three times a second; followed as the window follows a held key,
the calming came and went with it, the rain dimming and coming back in
place, and the guard veiled it). `tests/vr_gpu.rs` draws a city of 3 000
files for two eyes with the renderer's VR mode on Mesa's software Vulkan
(176 x 176 pixels an eye) - the panel in the picture, every frame
measured on the GPU (its measure checked against the CPU reference), the
guard's veil laid on both eyes - and holds it to the meter at 72, 90 and
120 Hz:

| Scene | display | world | veiled |
|---|---|---|---|
| the city, head still | C 0 | C 0 | never |
| the city, the head looking about | C 17 - 22 | C 0 | never |
| the city, the head turning 45 degrees a second | C 16 - 19 | C 0 | never |
| the renderer's test picture flashing the whole view at 7.5 Hz, head still (unguarded C 15) | C 3 | - | caught |

The display's readings with the head moving are the head's own sweep of
the city across the display (the window calms a turn of its view with its
60 Hz and motion blends, both off in VR: blended against the head they
would smear the world).

Flashes that rise over several frames (review 12, H-1), at each of 72,
80, 90, 120 and 144 Hz - the world's reading held, the guard engaged in
every run:

| Scene (0.03 <-> 0.7, linear) | head | unguarded (world) | guarded (world) | before |
|---|---|---|---|---|
| a 4 Hz sine, the whole view | looking about; 6 and 30 degrees a second; in flight | C 8 - 9 | C 3 | C 8, never veiled from 80 Hz |
| a 4 Hz triangle, the whole view | the same, and in flight looking about | C 8 | C 3 | C 8, never veiled |
| a 5 Hz square, edges 9 frames long | looking about; 6 and 30 degrees a second; in flight | C 10 - 11 | C 3 | C 7 at 72 Hz, C 10 never veiled from 90 Hz |
| sine, triangle, ramped square in a patch 16 degrees wide ahead | looking about | C 8 - 10 | C 3 - 5 | (a 5 Hz sine) C 5 at 72 - 90 Hz, C 10 never veiled at 120 Hz |
| sine and triangle, every other measure dropped (the ring full) | looking about | C 8 | C 3 | - |

(`tests/vr_flash.rs`: `a_slow_rising_*`, `slow_rising_flashes_*`,
`a_square_with_ramped_edges_*`. The patch's display reads C 11 - 13 with
the head looking about - its own sweep of the patch's edges across the
display, as the head shaken over still bars reads.)

A square flash the size of a field - a patch 10 degrees wide, half a
field off the fields' grid - with the head looking about (review 12
confirmation, L-5), at each of 72, 80, 90, 120 and 144 Hz, the world's
reading, the worse eye:

| Square | unguarded | guarded | before |
|---|---|---|---|
| 2.9 Hz | C 6 | C 5; C 7 in one eye at 80 Hz | C 5 |
| 3.0 Hz | C 6 - 7 | C 5 | C 7 |
| 3.3 Hz | C 7 | C 3 - 5 | C 5 |
| 4 Hz | C 8 - 9 | C 3 - 5 | C 5 - 6 |
| 5 Hz | C 10 - 11 | C 3 - 5 | C 5 |

The flash's edges, swept across the fields' grid by the head, flickered
beside the fields it filled: while the head turns the veil now reaches
half a field further round what the guards veil (only more veil; the
veil carried with the world is the guards' own, never grown frame by
frame). The 2.9 Hz square is under three flashes a second - within WCAG
itself, C 6 unguarded at most - and the guard veils it from its fourth
transition in a second: the veil's arrival in the middle of a bright
half is one change of the picture more, and the meter's one-second
window counts it with the flash's own six in one eye at one rate. The
test holds 3 Hz and above to the rule and 2.9 Hz to no more than the
flash's own reading and one (`a_flash_the_size_of_a_field_is_held_while_the_head_looks_about`);
it is the one reading over 6 with the guard on in the VR tests, and a
picture that passes WCAG without the guard.

**The designs in VR.** `tests/vr_gpu.rs`
(`the_designs_in_vr_keep_the_rule_at_72_90_and_120_hz`) draws the same
city in each design for two eyes at 72, 90 and 120 Hz, in full detail and
in the low detail (a headset's default), the head still, looking about,
turning 45 degrees a second, and flying through the city ahead and down -
at the stick's 12 m/s with no vignette (the most a flight is without it)
and boosted to 48 m/s with the vignette at its full (as the comfort tab's
is from 18 m/s; the boost needs it). Each with the guard on; it never
engaged, so its veil was nought everywhere and the picture is the
unguarded one (a run it engages in is read unguarded too). The worse eye,
over the three rates and both details:

| Design | still (display) | looking about (display / world) | turning (display / world) | 12 m/s, no vignette (display) | 48 m/s, vignette (display) | veiled |
|---|---|---|---|---|---|---|
| Matrix | C 0 | C 19 - 22 / C 0 | C 17 - 19 / C 0 | C 0 | C 2 - 3 | never |
| Datastream | C 0 | C 16 - 21 / C 0 | C 17 / C 0 | C 0 | C 1 | never |
| Lightgrid | C 0 | C 15 - 23 / C 0 | C 16 - 19 / C 0 | C 0 | C 2 - 4 | never |

Held: the display with the head still and in both flights, the world with
the head looking about - as for Matrix above; the display's readings with
the head moving are its own sweep. So the designs are offered in VR.

**The whole program in VR.** `the_whole_program_in_vr_scripted_is_calm`
runs the frames `--vr` draws - the window's core with its island walked
and laid out on its threads, the panel, the guard on its measure of both
eyes - headless into pictures of the test's own at 90 Hz, the head held
(bobbing as Monado's simulated headset's does), a player's script of 17
steps 50 frames apart: the island seen whole, a teleport, the inspector,
a search and its next hit, the heights changed, the colours changed, the
legend, a spot saved, Home, the spot gone to, the map pointed at, the
world from above, an island framed, the Teleport menu, bloom off and on in
the Settings - eight cuts. **C 2 in each eye on the display, never
veiled, in the script** (mashed - the heights changed at once right after
the world from above, again and again - the guard veils, on the safe
side, while the meter reads C 4: within). `the_window_s_tools_in_vr` adds a folder in the Sources, shows
a file in the PC's file manager (logged, not started), confirms vivid
motion and opens the Teleport, Sources and Settings tabs with the
window's windows in the panel: C 2, never veiled. CI runs the 17 steps
through Monado's simulated headset (`--vr --script`) and holds every frame
drawn and measured and every step taken. Its eyes are 102 x 102 pixels
over 90 degrees - about a pixel a degree, a tenth of any headset's - and
there the guard engages 13 to 16 times in a run, each time on a search
hit's pillar of light (the veiled cell's light 0.6 - 0.85, changing by
0.1 - 0.17 as the head drifts a tenth of a degree a frame): with a cell a
pixel, it cannot line the pillar's sharp edge up with the head's motion
and veils on the safe side. CI says these engagements as warnings - no
meter on that runtime can read the pictures independently - and bounds
them: more than 20 engagements or 200 veiled frames in a run fails it (13
and 137 at the time of review 12), as does the guard's thread gone. The
session runs the guard on its own thread, as a headset does; the headless
script is held that way too
(`the_whole_program_in_vr_on_the_guard_s_thread_is_calm`), and with the
thread killed mid-script (`a_guard_gone_veils_the_whole_picture_and_ends_vr`)
and with tracking flickering (`tracking_gaps_hold_the_last_pose_and_stay_calm`). The flash rule is held where the meter reads them - the
headless runs above, at 72 to 120 Hz and 1.8 pixels a degree or more,
and at Monado's own size, field and 20 Hz (never veiled there, C 2).

Three things the whole program's run found and that were changed at their
cause (the guard unchanged) - and, after review 12's confirmation, two
more:

- **The search's pillars change calmly.** Each key typed on the panel's
  keyboard replaced the search: every pillar of light went out at once and
  came back as hits were found - typed at 4.5 keys a second, unguarded C
  4 / 6 and 284 engagements (L-4). In a headset the pillars now change at
  most twice a second, and a new search's take the old ones' place only
  once it has found something or is done: never veiled, C 3
  (`typing_a_search_is_calm`).
- **The city's scale on the look's clock.** A walk growing an island's
  largest file re-lays the whole city at once when the scale moves (true
  size, logarithmic); in a headset that change now waits its turn on the
  look's clock, as every change of the heights does (I-3).

- **The heights change at once in a headset.** In the window a change of
  the heights (B) or of each island's own scale grows and shrinks the
  buildings over 1.2 s. In a headset the player stands among them: the
  buildings beside the eye growing past it swept their lit edges across
  the lower view - C 13 on the display *with* the guard's veil, 1688
  times engaged. In a headset the new heights now come at once, one change
  of the picture like a teleport's cut, on the look's clock (two a second
  at most): C 2, never veiled. The Settings tab's heights and "each
  island its own scale" (and "sizes as allocated") still grew them over
  1.2 s, off the look's clock - C 12 - 14 (review 12, H-2); they now go
  the same way, held by the script with the heights changed through the
  Settings tab (`the_whole_program_in_vr_with_the_settings_tab_is_calm`).
- **The panel is filtered over its footprint.** A scroll bar that came and
  went changed the panel's layout every other frame (text flickering at
  half the frame rate), and the panel's texture shown smaller than itself
  (a low-resolution eye, the low detail, a panel far off) picked one texel
  of a letter here and another there as the head moved by a millimetre:
  pixel-fine flicker, finer than the guard's degree cells - the meter
  read C 14 - 17, its per-pixel strict share 0.83 (the rule fails at
  0.25). The scroll bar now always stands; panel.wgsl averages as many
  taps as texels a pixel covers (up to 16 each way): C 2 - 3, strict share
  0.05 - 0.09.
- **A frame rate far below the headset's.** On Monado's simulated headset
  CI drew about ten frames a second at times (a debug build on lavapipe;
  the runtime's rate is twenty), and the guard engaged at the head's own
  bob: at ten frames a second the near buildings' lit edges jump several
  pixels a frame as the head moves 5 cm - the unveiled picture reads C 10
  there (C 1 at twenty, never veiled). That is the guard veiling what
  flashes at that rate, as it should; it compensates the head's turn, not
  its sideways motion. CI's sessions are built optimised and keep the
  runtime's rate; a headset runs at 72 - 120 Hz, where the same bob in the
  whole program's run reads C 2, cuts included, never veiled.

- **The rain's glyphs give way to their mean light when tiny.** On
  Monado's simulated headset in CI (102 x 102 pixels an eye over 90
  degrees: about one pixel a degree) the guard engaged 4 to 16 times in a
  run, before this change, while the meter read C 1 - 2: a rain glyph's cell is 1.4 degrees, so
  its 5 x 7 dots lay far below a pixel, and each pixel picked a point of
  them - on a dot or not as the head bobbed by a hundredth of a degree.
  Now a cell under seven pixels gives way to its mean light (wholly below
  three): the rain never veiled, the meter's per-pixel strict share 0.11
  -> 0.02. What the guard still engages on there is the search hits'
  pillars, above.
  From seven pixels a cell on - a city view 327 pixels tall or more, every
  window size the window is measured at - the rain is exactly as before.

**Vivid motion is not offered in VR.** Measured as the designs
(`vivid_motion_in_vr`, the three designs at 72, 90 and 120 Hz, unguarded):
with the head looking about or turning, the world's reading - the one
held in VR - is **C 3 to 51** (the calm look: C 0); the head still and
the flights read C 0 - 4. VR draws the calm look whatever the window's
setting says; the guard is unchanged.

**Not claimed in VR.** VR has not run on a real headset yet. These are
the eyes' pictures as the program draws them at test sizes, on a software
renderer, not a headset. The city, the designs and the whole program are
measured at 72, 90 and 120 Hz; at the Quest's 80 Hz and the Index's 144
Hz only the guard's own test pictures are (above), not the city or the
designs. And: what the lenses
do, a panel's brightness (a headset's nits) and its low-persistence
strobing are not measured. What the runtime does after the program - its
own menus and overlays, the boundary or passthrough shown when the player
leaves the play area, its reprojection (ATW, ASW) - is outside the guard.
The display's reading of the head's own fast turns over high contrast (the
table's last row) is not held. Detail finer than the guard's degree-cells
is the meter's to find, not the guard's; and with the head turning, a
pattern of checks a degree or two wide reversing can read as motion to it
(each cell's last picture is read between cells, allowing what that can
miss of an edge moving across). With the head shaken fast (20 degrees each way twice a second, up to
250 degrees a second) at 72 Hz over a flash, the two eyes' veils at the
same angle can differ by up to 0.58 on a frame at a veil's soft edge (each
eye's veil is laid from the head's pose of its own moment); binocular
comfort under the veil is a headset's question (review 12 confirmation,
I-2; as before review 12). Fine texture - stripes or checks finer than a
degree or two - aliases at the tests' 2.7 pixels a degree, so a flash
over it is held here only with the head still (I-1). If you or anyone watching has epilepsy or
feels unwell, take the headset off.

## Not claimed

The tests cover the scenes above, rendered by Mesa's software renderer
(llvmpipe) and read by the meter from the rendered frames - not a real
GPU, not a real screen. The guard sees the picture in cells of 16 pixels
(larger from 2560 x 1600 on): a pattern finer than that (checks of a few
pixels) evens out inside a cell and is not seen by it - the city draws
none that flashes (its fine detail is calmed by its speed); such a
pattern is the meter's to find in a test. While the view moves, the
guard lines each field of the last frame up with this one (a shift of up
to three cells each way) and counts only the cells the shift does not
explain: a pattern of checks narrower than about eight cells reversing
behind a moving view can look like motion to it - while the view is
still it is caught at any size from a cell up. The guard treats dense
detail streaming past as motion (by design: lit things moving across are
no flash); that such motion stays within the rule is the calming's work
and is what the tests above measure, at the frame rates and window sizes
named - a faster turn, a larger screen than 2560 x 1600 or a frame rate
other than these is not measured.

A monitor's brightness, a very large screen at close range or a GPU that
renders differently are not measured. If you or anyone watching
has epilepsy or feels unwell, stop.
