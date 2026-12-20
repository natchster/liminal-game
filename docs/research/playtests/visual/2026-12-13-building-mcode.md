# Visual playtest: the Building, levels 1–3, the MiniMax critic's record round (2026-12-13)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 1,2,3 --out target/xtask/playtest/building-mc1`
at `a7a7acf` (343 s). Every stand was rendered for the detectors; 180 views a floor for the
eyes. The inspectors were the `mcode-critic` round the two-tier guideline prescribes for a
full round: three MiniMax-M4 runs at `--effort high`, one a floor, in parallel (237–335 s,
0.9–1.4 M tokens each), each with the repo's inspector brief, the measuring addendum and its
corner camera; the raw replies are in `target/scratch/mcode-critic/`. I verified the top
findings with my own eyes (and my own pixel counts where numbers were claimed).

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 1 the Well | 6978 of 6978 (180 for the eyes) | 322 | 0 | 30 | 0 | 0 | 0 | 245 | 156 / 1093 |
| 4242 | 2 the Stair Halls | 7518 of 7518 (180 for the eyes) | 1249 | 0 | 86 | 0 | 0 | 0 | 156 | 83 / 439 |
| 4242 | 3 the Works | 6912 of 6912 (180 for the eyes) | 1372 | 0 | 48 | 0 | 0 | 0 | 457 | 220 / 439 |

No gaps, no clip, no body, no doors on any floor. The genre's bar, as the addendum asks of
it: where a frame is lit, the Building holds — photographed concrete and granite, lamp pools,
real darkness; what keeps frames off it is flat colour at close range, the arm's-length blur
and one repeat, below.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| F1 | out of place | The landing doors' leafs are one flat colour at 35 cm: the Stair Halls' pale grey-green (a faint panel relief, no wear, no grime at its foot, a row of red dots down one edge, brighter than the granite beside it) and the Works' pale green; the threshold a clean straight edge on the photographed floor. The cheap-asset tell: the photographed stone beside them calibrates the eye, and the leaf fails it | `L2_0284_left:5.7000,7.6200,-31.2000,2.79253,0.00000`, `L2_0342_left:32.8000,-16.3800,-24.3600,-1.91986,0.00000`, `L3_0876_at:5.6800,1.6200,24.8000,1.57080,0.00000` | 2 | the inspectors of L2 and L3, me (no material cue at all; the dark is doing it a favour) | open: the doors' enamel (DOORS.md D1/D3, painted from palettes) wants its close-range grain and wear |
| F2 | out of place | The number plates ("7237", "240-A", "556-C", "335-A") are flat near-black rectangles with pale digits: hard edges, no thickness, fixings or wear — and no contact shadow where they meet the wall, so they read as decals pasted on photographed concrete. On the Well one fills half the frame | `L1_0240_at:51.6400,1.6200,-35.2000,-1.57080,0.00000`, `L1_0693_at:-44.3600,-10.3800,20.8000,-1.57080,0.00000`, `L3_0117_at:39.2000,4.6200,-48.3600,-3.14159,0.00000` | 2 | the inspectors of L1 and L3, me (the missing contact darkening is the biggest tell) | open, F4's family (the plates were 16's list; X16's steel grain does not reach them) |
| F3 | out of place | The lamp post before the lamp at the Works' stand is lightless: a vertical band down the middle of the frame in one single colour (18,16,10) — exactly 24,564 px of it in the crouch view, my count as the inspector's — no texture, no shading, the same RGB in all four views while the floor and walls around it are lit; in the down view a hard black wedge over the lit slab. A small flat cream rectangle lies at its foot | `L3_0842_at:-22.0000,-4.3800,24.7400,0.00000,0.00000`, `L3_0842_down:-22.0000,-4.3800,24.7400,0.00000,-0.95993` | 2 | the inspector of L3, me (the pixel count) | open: at (18,16,10) the post's steel grain cannot read; it wants a lit response or a lighter paint |
| F4 | out of place | At a body's radius the photographed surfaces read blurred, a photograph magnified past its resolution: the Well's corners (the grain uniformly soft, a soft dark band at the corner), the Stair Halls' floor at crouch a mottled smear with a pale blotch while the wall in the same frame is crisp, one Works frame soft on half. X17's close-range detail landed the same day; at these stands and 640x400 the corner still reads soft — a question of the detail's scale (1.23 m a repeat is one repeat in frame) or of the kinds it reached, for the maintainer | `L1_0120c_at:51.6400,1.6200,-51.6400,-0.78540,0.00000`, `L2_1136_crouch:-24.3600,-7.9500,40.8000,-1.57080,-0.17453`, `L2_0530_crouch:20.3600,-12.4500,-14.0000,1.57080,-0.17453` | 2 | the inspectors of all three floors, me (uniform softness: no depth-of-field gradient, so not the camera) | open: 17 is done as X17; the corner views still read soft — re-judge at these cameras |
| F5 | out of place | The Works' far concrete walls repeat a lattice of dark blotches: the inspector's autocorrelation 0.49 at 33 px and 0.62 at 104 px (vertical) on `L3_0842_left`; my own check on the earlier tour's wall found 0.66 at 52 px down. The facade photograph's own repeat, seen whole from afar — the detail layer cannot hide a metres-scale repeat | `L3_0842_left:-22.0000,-4.3800,24.7400,1.22173,0.00000` | 2 | the inspector of L3, me (the autocorrelation, twice) | open: F5's family (2026-11-13); a finer far photograph or a second scale of it |
| F6 | out of place | The Works' yellow handrail crosses the crouch views as a flat mustard band (about 82,68,27) with no wear, chips or texture at 35 cm; eight views | `L3_0057_down:-8.8000,7.9200,-48.3600,-3.14159,-0.95993` | 1 | the inspector of L3 (about 30,000 px of it flat, its earlier measure) | open: 16's family — the rail's grain at crouch distance |
| F7 | out of place | The Well's door heads are flat teal-green paint with a few red-brown dots and no grain, the only cool colour on an olive floor; every door | `L1_0324_down:44.3600,1.6200,-20.8000,1.57080,-0.95993` | 1 | the inspector of L1 | open: 16's family |

## Not faults

- **The flicker detector is flagging lamp glass**: 83 of the Stair Halls' 86 views trace the
  border of a lantern's cream panes and its dark mullion — a hard silhouette edge, never a
  patch inside a surface. Measured: 238 of 243 cyan patches have a bright pixel (≥150)
  within 2 px of the flag. No z-fighting anywhere on the floor.
- **The Well's 30 flicker views**: the hard edges of lit panes 10–30 m across the well (11),
  and the diagonal bars of dark lattice grilles about a pixel wide (19) — evenly drawn in the
  looks; they may sparkle in motion as aliasing, which a still cannot show.
- **The Works' 48**: the hard edge of the small bright lamp over a door (35), the corner of a
  far lit window across the void (13). The magenta in the overlays is the void, as the
  report's head says.
- **Coplanar flags** (156/83/220): the door head against its lintel, a slab against a kerb,
  a bracket against a cylinder — clean at full size, no stripes or speckle; the ones seen
  only at sheet size stay `unsure`, a still cannot show a fight that only flips.
- **No gaps on any floor** (0 flagged), and the plain flags' small boxes (fittings on a
  ribbed slab, a dark panel in a lit rock wall) showed nothing wrong.

## For a person

- **Darkness.** 158 of the Well's 180 eye views sit under its luminance floor of 0.06 (the
  median deep-shadow share is 1.00 — every pixel under a sixteenth of full brightness); 257
  of the Stair Halls' 264; 168 of the Works' 180 under theirs. Meant (`STYLE.md`, "real
  darkness between the lit parts"; `PILLARS.md` 4) — but the bands are written for zone
  views, and the tour stands at edges. The extremes (`L1_1119_at`, luminance 0.010) are all
  but black.
- **The flashlight at arm's length.** Five Well corner views and two Works views are over
  the all-frame colourfulness ceiling of 30 (`L1_0120c_up` and `L1_0614c_up` at 37.95,
  `L3_0692c_up` at 38.0, `L3_1157_up` at 34.2): the lamp's close pool, warm and colourful.
  The look gate holds the goldens, not these stands; whether these frames are its business
  is the question.
- **The Well is one olive-brown.** The genre-bar pass found no colour variety on a floor:
  every surface the same family. May be exactly the meant hush — a person's call.
- **L2's "402-A" plaque**: lit, not glowing (its brightest channel 81 against a panel median
  of 14), a real building's landing label — but `PILLARS.md` 1 says show a place by what is
  left, never by a label.
- **L2's soft floor** (F4's family, kept apart for its cause): magnification, or a blur
  pass? `STYLE.md` allows "a mild grade and lens vignette, and nothing of a camera's own".

## What will be fixed and what will not

Nothing is fixed in this round: it is the record round of the new critic, and the findings
are queued where 2026-11-13's landed. F1 is the doors' enamel (DOORS.md D1/D3); F2, F3, F6
and F7 are 16's flat-paint family (done as X16 with the steel grain — what still reads flat
is the enamel, the plates and a post too dark for grain to show); F4 and F5 are 17's family
(done as X17 — the corner views still read soft, and the far repeat is the photograph's
own). The lamps' glass edges (the flicker flags) are the detector's to learn, not the
game's, and only if they repeat: a known answer would have to show a lamp's pane clean.

## The tour again

Not run: nothing was fixed. The round's value is the record: the cameras above reproduce
each finding with `--shots-at`, and the next tour of the Building (after the doors' enamel,
the plates' contact shadow or the far photograph) should diff its counts against this one.

## Not checked

One seed (2026-11-13's round had 4242 and 7). The eyes' 180-view sample of each floor, not
all stands. Stills: a fight that only flips when the camera moves cannot be seen, and the
grilles' sparkle in motion is guessed, not shown. Gaps further than 40 m, background beyond
the far plane, a hole in anything thinner than about 17 cm far off. Light judged by eye and
band numbers only. Nothing was seen in motion: no recording, no video — the walk itself,
its flicker and its motion, is the `record-gameplay` skill's, not this round's.
