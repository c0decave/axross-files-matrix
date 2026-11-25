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
- **Calm where it streams past.** Each point of the city is calmed by how
  fast it crosses the picture (from the eye's velocity and the view's
  turn): window specks, lit windows, the code on the towers, the search
  beams and a little of the edges' glow where they stream past fast -
  near things beside a flight, everything in a fast turn - while the
  skyline ahead, the edges and the rain keep their light in a flight
  straight on. Fine specks (a far wall's lit windows, a far block's roof)
  drifting across the picture at more than about a pixel a frame give
  way to their mean light: high over the city, far below is calm. No
  motion blur: the picture in flight is as sharp as at
  rest. The view's motion is eased in and out over a quarter and a half
  second, so the calming itself never flickers. Flights end away from the
  towers and ease in and out; the orbit's zoom stops over a roof.
- **Changes of look blended.** The heights (skyline, logarithmic, true
  size) and the colours (by type, by access) change over 1.2 s, heights
  and colours blended - never a jump of the whole picture - and at most
  twice a second: a held B or P waits its turn (a test presses P every
  0.15 s and holds the unguarded picture to the meter).
- **No popping.** A far district that opens into its buildings, or
  closes into one block, does so over a third of a second: the block
  sinks into its floor while the buildings rise from its top, in its
  colour and its light, to their own - nothing appears or vanishes at
  once; high up, a district must be a quarter past its threshold before
  it changes.
- **The viewer shows still content.** Pictures, text, a PDF's pages,
  tables: nothing in it moves (no video, no animated picture is played).
  A new file is shown at most twice a second and fades in over 0.3 s, so
  opening black and white pictures one after another as fast as the keys
  go stays within the rule: a test does so ten times a second and holds
  the whole window's picture - the panel included, which the guard does
  not measure - to the meter (3 transitions in a second; 10 without the
  limit).
- **Reduce motion** (Settings) stops the rain, the code on the towers and
  the warp, and slows the flights. The demo's tour flies at that slower
  pace too, without the warp.

## The guard

As axross-amp's, at the output (`src/flash.rs`, `src/render/post.wgsl`):

- The picture as shown is measured on the GPU on a grid of 48 x 27 cells:
  each cell's mean relative luminance over its area (16 x 16 taps) and
  saturated-red value (WCAG's definitions), read back two frames later.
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
  explain it: each field of the last frame is shifted to line up best
  with this one, and a cell that changed by as much after the shift
  changed in place (the picture grown or shrunk about its middle is tried
  too: the wheel, a flight straight ahead). A strobe, a square flashing, a
  pattern reversing behind a flight are in place; the city streaming past
  is not.
- While the view is still, a field also transits when, within 100 ms, more
  of its cells turn one way than the other by a quarter of the field and
  its mean swings that way (a flash that builds up over a few frames).
- Where a field has transited four times in the last second, the guard
  lays a veil over it with soft edges: the picture there is blended
  towards its own slow average (a third of a second), 85 % (95 % from
  six), dimmed by at most 40 % - never black, the city stays in sight - and
  lifted a second after the danger has passed. `AFM_GUARD_TRACE=1` prints
  every field transition.

## Measured

`tests/flash.rs` renders the window frame by frame and holds the frames to
an independent meter (`tests/support/m11.rs`, from axross-amp: at most six
transitions in any second in any field): a boosted flight low over a dense
city, a fast orbit, teleports pressed every frame, the search pillars and
the highlight - and a picture that flashes on purpose at 7.5 Hz, which the
meter must catch without the guard and which the guard must bring within
the rule. Flashing test pictures (`test_picture` in post.wgsl) go
through the whole pipeline at 60 frames a second, each one seen by the
meter without the guard and held within the rule with it: checkerboards
reversing with 2 to 24 checks across (240 to 20 pixels in the test's
480 x 300 window) at 4 to 30 Hz, two halves in turn, a square, the whole
picture at 4 and 20 Hz, saturated red, a half-strength strobe - and a
strobe, a square and a checkerboard behind a boosted flight. And the
guard must stay out of ordinary use: flying (also boosted and along a
wall in a street), a next-hit flight, teleports, an orbit drag of 90° a
second, Home, the wheel a notch a frame in and out, and the mouse thrown
about (120° a second, turning back every 0.3 s, with a nod), a steady
turn with Q and with Shift+E (80° and 140° a second), the heights grown
into true size and back and the colours switched by access and by type
twice a second (each change blended over 1.2 s, never a jump), at 30 frames a
second with 20 000 and 200 000 files in a window of 1280 x 800 and at 60
in one of 480 x 300 (60 frames a second at 1280 x 800 and 2 million
files: `AFM_BIG=1`, slower, not part of every run) - no frame veiled,
but where the picture itself, unguarded, flashes by the meter: in the
480 x 300 window at 60 frames a second the lit windows of a boosted
flight, of the wheel and of the Q turn stream across fields of a few
hundred pixels and the meter counts 27 to 31 transitions a second in a
field - there the guard may veil (the boosted flight 77 of 180 frames,
the wheel 241 of 360), as is its job. A flight at the ordinary speed keeps at least 85 % of the
contrast and of the bright pixels the same view has standing still.

## Not claimed

The tests cover the scenes above at a few window sizes, on Mesa's software
renderer. The guard sees the picture in cells of a 48th of its width: a
pattern finer than that (checks of a few pixels) evens out inside a cell
and is not seen - the city draws none that flashes; such a pattern is the
meter's to find in a test, not the guard's. While the view moves, the guard
lines each field of the last frame up with this one (a shift of up to
three cells each way) and counts only the cells the shift does not explain:
so a pattern of checks narrower than about eight cells (a sixth of the
picture's width) reversing behind a moving view can look like motion to it
- while the view is still it is caught at any size from a cell up. In a
small window (480 x 300) at 60 frames a second, brisk motion - a boosted
flight, the wheel, a Q turn - streams the city's fine lit windows across
the picture so fast that the meter, pixel by pixel, counts more than six
transitions a second in a field; the guard, cell by cell, sees motion
there and veils it only sometimes (not the Q turn), so such motion in
a small window is not claimed to be within the rule.

A monitor's brightness, a very large screen at close range or a GPU that
renders differently are not measured. If you or anyone watching
has epilepsy or feels unwell, stop.
