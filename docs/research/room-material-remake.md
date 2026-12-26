# The rooms' materials, remade from photographs and procedural work

Gathered 2026-12-25 to 2026-12-26 for the material remake: every surface the
eye rests on is to be built from a new reference photograph with procedural
work over it, instead of painted on a canvas at level load. This note holds
the references and what they were used for; the work itself is planned in
[`../plan/STYLE.md`](../plan/STYLE.md) (*The materials remake*).

## What was searched

- **ambientCG** (Lennart Demes, CC0 1.0): the 2K-JPG archives of the chosen
  materials, each checked by the zip's SHA-1 and its colour map's SHA-1 in
  `assets/src/textures/sources.json`. Licence: CC0 1.0 Universal, no
  attribution required (given here anyway).
- **Poly Haven** (CC0): already used by the facilities' surfaces and the
  rooms' detail maps; looked at for the remake's surfaces, none taken.
- **Wikimedia Commons** (CC0 only): the existing `ussr_ceiling` photograph
  of a Soviet dropped ceiling (Georg Pik, CC0) is reused for the acoustic
  ceiling tile faces.
- Looked at and not taken: Poly Haven's carpet and plaster materials (close
  in tone to the chosen ones but harder to make seamless for the world
  repeats the rooms use), and ambientCG's Wallpaper001A (a small flat wall
  chip; the woodchip paper of Wallpaper002A tiles better as a substrate).
- Stage 3's search (the shared materials and the Building's steel):
  ambientCG PaintedMetal012/013/014 (012's large rust chips repeat every
  2 m and `steel_grain`'s high-pass doubled the noise), Metal027/028/029,
  Wood049/066/092/094/097/099 (too pale or too coarse for the shared
  furniture wood), and Commons water photographs (Large water ripple,
  Rippled Water Lake, Water-pattern-2; `Pd pattern water.jpg` is Public
  Domain, not CC0) were looked at and not taken; Poly Haven has no
  still-water texture.
- Stage 4's search (the pool room's tiles and the shared cardboard):
  ambientCG Tiles132B, Tiles132C (the same sheet broken and derelict),
  Tiles135B (dark blue dirty tiles) and Tiles020 (pale blue pool tiles) for
  the pool; Tiles132B's clean aqua glazing taken, its cracked and rusted
  tiles left out (24 of 144 faces dropped), and Tiles141 (already in
  `sources.json`) taken for the pale curb; Cardboard001/003 (broken, torn
  edges), Cardboard002 (clean but flatter) and Paper005 (brown packaging
  paper) for the boxes; Cardboard004 taken for its fibres and dark
  recycled specks.

## References chosen (stage 1: the rooms' surfaces)

| ambientCG asset | What it is | Used for |
|---|---|---|
| [PaintedPlaster017](https://ambientcg.com/view?id=PaintedPlaster017) | hand-trowelled painted plaster | drywall, painted bulkheads, plaster ceilings |
| [Concrete028](https://ambientcg.com/view?id=Concrete028) | cast concrete | poured concrete walls (form seams and tie holes laid over it) |
| [Concrete036](https://ambientcg.com/view?id=Concrete036) | old mottled concrete | board-formed slab ceilings |
| [Concrete042A](https://ambientcg.com/view?id=Concrete042A) | worn concrete floor | concrete floors (trowel passes, saw-cuts, cracks laid over) |
| [Bricks097](https://ambientcg.com/view?id=Bricks097) | an old brick wall, 2048 x 1024 px (16 courses, about 14.5 bricks across) | brick walls, 0.25 x 0.075 m a brick at a 3.6 x 1.2 m repeat, output 1024 x 512 |
| [Tiles141](https://ambientcg.com/view?id=Tiles141) | a 6 x 6 sheet of stained glazed tiles | wall tile (15 cm) and floor tile (50 cm): 36 photographed faces laid one at a time |
| [Carpet012](https://ambientcg.com/view?id=Carpet012) | blue-grey loop-pile carpet | office carpet tiles (0.5 m tiles laid quarter-turn) |

## References chosen (stage 2: the lobby carpet, the ceiling tiles, the paper)

| reference | What it is | Used for |
|---|---|---|
| [Fabric028](https://ambientcg.com/view?id=Fabric028) | worn beige-brown carpet | the lobby carpet (`carpet_0..4`): its pile under the matted paths, damp stains, dark splotches, torn patches and moss |
| [Wallpaper002A](https://ambientcg.com/view?id=Wallpaper002A) | plain off-white woodchip wallpaper | the paper substrate under the rooms' wallpapers (`wallpaper`): its high-passed relief as a neutral grey tile, mean ½, laid over the painted canvas with overlay |
| Commons [`ussr_ceiling`](https://commons.wikimedia.org/wiki/File:Dropped_ceiling_(USSR,_1980s)_(01).jpg) (already in `sources.json`) | a Soviet dropped ceiling of the 1980s (Georg Pik, CC0) | the acoustic ceiling tiles' faces (`ceiling_0..4`): three tile faces cut from the photograph, turned and toned tile by tile under a procedural 6 x 6 T-bar grid |

## References chosen (stage 3: the shared materials and the Building's steel)

| reference | What it is | Used for |
|---|---|---|
| [Metal016](https://ambientcg.com/view?id=Metal016) | light painted rough scratched steel (photogrammetry) | the shared painted-steel enamel (`painted_steel`) and the Building's steel surface (`steel`) refreshed to the same photograph |
| [Wood051](https://ambientcg.com/view?id=Wood051) | dark brown smooth hardwood (photogrammetry) | the shared work wood (`work_wood`) |
| Commons [`wasser`](https://commons.wikimedia.org/wiki/File:Wasser1.JPG) (`File:Wasser1.JPG`, Pogobuschel, CC0, 2014-04-19) | dark rippling water photographed from above | the shared murky tank water (`murky_water`): the glint-free top-left 1200 px crop quilted into a seamless tile |

## References chosen (stage 4: the pool room's tiles and the shared cardboard)

| reference | What it is | Used for |
|---|---|---|
| [Tiles132B](https://ambientcg.com/view?id=Tiles132B) | glazed aqua pool tiles, aged and dirty, grey grout (photogrammetry; 12 x 12 tiles a repeat) | the pool room's tiled bottom and side walls (`pool_bottom`, `pool_wall`): its 120 clean tile faces laid 4 x 4 a repeat in a dark grout bed (glaze pits, grout dirt and algae, mould at some crossings, limescale clouds on the walls, the "3 FT" stencil on the bottom) |
| [Tiles141](https://ambientcg.com/view?id=Tiles141) | the rooms' 6 x 6 sheet of stained glazed tiles (already in `sources.json`) | the pool's perimeter curb (`pool_curb`): its pale glazed faces 4 x 4 a repeat in a warm grey grout bed, puddle-wet stains on some tiles |
| [Cardboard004](https://ambientcg.com/view?id=Cardboard004) | plain brown corrugated kraft board, its fibres and dark specks (photogrammetry) | the shared corrugated cardboard of the boxes (`corrugated_kraft`): under the flute's fine vertical ribs, the ghost of torn tape's glue, scuffs and the foot's grime |

## How a surface is made (`assets/src/textures/build.py`, `room_*`)

1. **The photograph**: `T.load` the colour map, `T.delight` to divide out
   its slow light (keeping the relief and the local shading), resize to
   1024 px square (brick 1024 x 512).
2. **The procedural work in linear light** (NumPy/SciPy): periodic
   Gaussian-filtered noise for roller tooth, trowel bands and grain;
   periodic Gaussian line profiles for board seams, form-panel seams,
   saw-cuts and the ceiling's form sheets; periodic soft elliptical blobs
   for grime, stains, rust, efflorescence and damp; 9-fold wrapped PIL masks
   for scuffs, cracks, trowel arcs, water rings and torn edges; 36 extracted
   glazed tile faces (each its own slow light divided out, contrast evened)
   laid turned and toned in a grout bed with glaze bevels; carpet pile
   patches turned a quarter per tile with a sheen ramp, checker tone and
   seams; a 10 cm vinyl cove base on the drywall (and none on the paint).
3. **The grade**: `match_mean` scales linear light (with saturation and
   white-balance factors) until the sRGB mean matches the old canvas
   surface's mean for that grime level (`ROOM_TARGET`, read once from
   `target/texture-stats.tsv`), so every floor and wall keeps its light.
4. **The file**: JPEG quality 90, 4:2:0 chroma (half the chroma blocks for
   the decoder at level load; checked indistinguishable at 1:1 against
   4:4:4 on tile, brick, carpet and drywall), one file per kind and grime
   0..3, fingerprinted in `crates/game/assets/MANIFEST.json`.

## How the lobby carpet, the ceiling tiles and the paper are made (stage 2)

- **The lobby carpet** (`carpet_tex`): the Fabric028 colour map, its slow
  light divided out (`T.delight`, 200 px) and the woven ribs softened by a
  0.35 px Gaussian before the 1024 px resize; then in linear light the old
  canvas carpet's work with the same shapes as before — 3 + 3g matted
  traffic paths, 40 + 45g damp stains, 2 + 4g dark splotches, 6 torn
  patches at grime 3, and at 4 the green moss wash, 20 moss blobs, 1200
  specks and 3 puddles — periodic wrapped masks over the edges, grain, and
  `match_mean` to the old carpet's mean sRGB colour (`CARPET_TARGET`).
- **The acoustic ceiling tiles** (`ceiling_faces`, `ceiling_tex`): three
  tile faces cropped from `ussr_ceiling` inside their T-bars, slow light
  divided out, 160 px; laid 6 x 6 on the grid the game reads (`CEIL_CELLS`
  = 6, 4 m a repeat; the horizontal bars half a cell off the edge, as the
  canvas grid had them), each tile turned and flipped at random and toned
  (1 - uniform(lo, hi) * 0.7) with a slight colour cast; then in linear
  light the 6 px T-bars (3 px at 512) with their 2 px shadow, stains with
  tide rings, 2 + 2g cracks, a missing tile on a pipe and 3 dark holes at
  grime 3, the green moss and drips at 4, grime blobs, grain, and
  `match_mean` to the old ceiling's mean (`CEIL_TARGET`, `CEIL_GRID`).
- **The paper substrate** (`wallpaper_paper`): Wallpaper002A's colour
  map's luminance with its slow light (sigma 12 px) taken out, resized to
  512 px, normalised to a standard deviation of 1 and remapped to
  0.5 +/- 0.11 in neutral grey; `make_wallpaper` and `make_moss_wallpaper`
  draw it over their paint gradient with the canvas's `overlay` composite
  at 0.55 before the splotches, motif, grime and moss go on top.
- **The files**: 1024 px 4:2:0 JPEG quality 90 (`wallpaper.jpg` 512 px
  4:4:4), means matched to the old canvases within 0.31 sRGB level; the
  lobby carpet and ceilings decode once at startup (`photo::carpet_tex`,
  `photo::ceiling_tex`), the paper once when the first wallpaper paints
  (`photo::with_wallpaper_paper`); fingerprinted in `MANIFEST.json`.

## How the shared materials and the Building's steel are made (stage 3)

- **The shared painted steel** (`painted_steel`): Metal016's colour map,
  its slow light divided out (`T.delight`, 120 px), resized to 512 px and
  graded toward the old canvas's near-white (saturation 0.35, warm 0.9);
  then in linear light the canvas painter's work with its shapes: a
  vertical roller-lap band (96 px periodic noise, x 0.016), 9 soft dark
  blotches, 11 hairline scratches, the rim rubbed lighter (top edge x (1 +
  0.05 exp(-y/6))), 80 foot-grime ellipses, 7 rust runs down from bolt
  heads (alpha 0.5) and 4 peeled flakes (dark rim at 0.4 then a bright
  flake at 0.55 in the bottom 14 px); a final `match_mean` to the old
  canvas's mean (`PAINTED_STEEL_TARGET`, (205.87, 205.57, 203.51)); 512 px
  4:4:4 JPEG.
- **The shared work wood** (`work_wood`): Wood051's colour map, slow light
  divided out, 512 px, graded to the old wood's mean (`WORK_WOOD_TARGET`,
  (67.60, 52.41, 30.28); saturation 0.85, warm 0.85); 72 wandering grain
  lines, 5 figure bands, the saw's cross arcs and the hand's grime at the
  top and bottom, final `match_mean`; 512 px 4:4:4 JPEG.
- **The shared murky water** (`murky_water`): Commons `wasser`'s top-left
  1200 px (glint-free), slow light divided out (160 px), resized to
  1024 px; a 5 x 5 pool of 384 px patches quilted on a 128 px step
  (`T.quilt`, tolerance 0.5, 160 tries, seed 3402) into a seamless 512 px
  repeat, graded toward the old water's mean (saturation 0.28); 20 wrapped
  light ripple arcs (alpha 0.05-0.13) and 16 dark ones (0.05-0.12, blurred
  2 px), 900 dust specks; final `match_mean` to `MURKY_WATER_TARGET`
  ((95.60, 109.22, 94.95)); 512 px 4:4:4 JPEG, repeating.
- **The Building's steel** (`steel`): refreshed to Metal016's colour map at
  1024 px (the old map was a painted canvas), slow light divided out
  (20 px), graded to (92, 90, 78) saturation 0.35, warm 0.5; its mean
  (90.37, 89.06, 83.99) sits within 1.1 sRGB levels of the old map's
  (90.76, 90.18, 83.82) with its measured spread doubled (std 9.25 against
  4.38); the `steel_grain` detail (the Commons `painted_steel` high-pass)
  still lies over it.
- **The files and code**: decoded once lazily by
  `photo::painted_steel_tex`, `photo::work_wood_tex` and
  `photo::murky_water_tex` (sRGB, anisotropy 4; clamped for steel and wood,
  repeating for water); `textures::painted_steel`, `painted_steel_phong`,
  `painted_steel_tint`, `work_wood` and `murky_water` read them, and the
  three canvas painters (`steel_canvas_paint` and the two closures) are
  gone; fingerprinted in `MANIFEST.json`.

## How the pool room's tiles and the cardboard are made (stage 4)

- **The pool tile faces** (`pool_faces`): Tiles132B's colour map, its
  12 x 12 grid found by phase-folding the luminance (pitch 170.67 px); each
  face cut inside its grout (0.12..0.88 of the pitch), slow light divided
  out (`T.delight`, 40 px, 0.5), resized to 128 px and evened (0.82 of its
  variation about its mean); the 24 faces with rusty or warm-stained pixels
  (red over blue) are dropped so a distinct crack or rust streak cannot
  repeat with the tile bed; 120 faces remain.
- **The pool bottom** (`pool_bottom`, 512 px, 1.5 m a repeat, 4 x 4 tiles):
  the faces turned and toned (0.92..1.06, a +-0.035 cast) in a dark teal
  grout bed (#1a3244, grain 0.10), laid on the old canvas's 128 px cell
  with its 6 px grout lines; a 3.5 px glaze bevel darkens the tile edges; 6
  pits a tile; dirt and algae in the grout (periodic noise mask, colour
  (44, 72, 66)); 6 soft mould patches at grout crossings (colour
  (50, 90, 30)); the "3 FT" depth mark redrawn as a 4x supersampled
  stencil at the old canvas's exact place and size (x 40..87, y 51..67 of
  512; bars and a stroked three, colour #0a1a24); final `match_mean` to the
  old canvas's mean (`POOL_BOTTOM_TARGET`, (58.04, 115.55, 141.49)),
  saturation 0.9, warm 0.85.
- **The pool walls** (`pool_wall`, 256 px, 0.7 m a repeat, 4 x 4 tiles):
  the same 120 faces in a 64 px cell with 4 px grout (#2a4658); a 2.4 px
  bevel; grout dirt and algae in runs (0.40); two faces clouded with
  limescale (0.055, soft noise inside the face); final `match_mean` to
  `POOL_WALL_TARGET` (98.41, 146.63, 165.51), saturation 0.88, warm 0.85.
- **The pool curb** (`pool_curb`, 128 px, 0.3 m a repeat, 4 x 4 tiles):
  `wear.tile_faces()`'s 36 Tiles141 faces in a 32 px cell with 2 px grout
  (#8a856a), tone 0.97..1.03, bevel 0.10; grout dirt (0.30); 6 soft
  puddle-wet blobs (colour (80, 80, 60)); final `match_mean` to
  `POOL_CURB_TARGET` (212.49, 206.70, 179.81), saturation 0.78, warm 0.9.
- **The shared cardboard** (`corrugated_kraft`, 512 px, clamped):
  Cardboard004's colour map, slow light divided out (160 px), 512 px,
  graded toward the old canvas's mean (saturation 0.62, warm 0.85); paper
  tooth (grain 0.02) and slow mottling (0.03); the flute's ribs (a 12 px
  cosine band, +-0.0225 of light, under 42 soft dark lines, blur 1.2); the
  ghost of torn tape's glue (a 10% band at 0.065 of a pale kraft and a
  wandering dark edge at 0.16); 10 soft scuffs (0.04..0.09); the grime tide
  at the foot (bottom 28%, 0.34); final `match_mean` to
  `CORRUGATED_KRAFT_TARGET` (148.84, 115.56, 72.40), saturation 1.0, warm
  0.6.
- **The files and code**: decoded by `photo::pool_bottom_tex`,
  `pool_wall_tex`, `pool_curb_tex` (sRGB, anisotropy 4, repeating) and
  `photo::corrugated_kraft_tex` (clamped, once into `textures::KRAFT` by
  `textures::corrugated_kraft`); `core_props::tail::tail_pool_room` uses
  the pool decoders in place of its three canvas painters and
  `textures::corrugated_kraft` in place of its fourth; fingerprinted in
  `MANIFEST.json`.

## What was found

- Grading to the old means held every stage-1 surface within 1.0 sRGB level
  of the old painted mean (worst 0.97 on `floor_concrete` g0; most within
  0.4); stage 2 held every carpet and ceiling image within 0.31 (worst
  0.31 on `carpet_4`; most within 0.2).
- The new surfaces at 1024 px doubled the texel density of the old 512 px
  canvases; the world repeats (`SURFACE_SCALE`, `plane_material`) hold
  the photographed features at real sizes: brick 250 x 75 mm, wall tiles
  15 cm, floor tiles 50 cm, carpet tiles 0.5 m, form panels 1.6 m on a
  0.8 m tie-hole grid, saw-cuts 4 m, ceiling form sheets 1.33 x 2.4 m.
- Carpet pile at 4 mm a texel aliased into speckle from standing height:
  a 0.45 px Gaussian on the linear pile before laying, and grain 0.028
  instead of 0.05, keeps the loops up close and calms it at distance.
- The ceiling grid's alignment is kept exactly from the canvas: bars
  centred on the tile's edge cells (integer boundaries at 1024 px) and half
  a cell off the other edge, so the hanging-panel cells (`TILE_CELL`) and
  ceiling fixtures stay where they were.
- Level 5's build decodes 8 surface images (three floor concretes, two
  carpets, drywall, two paints); at 1024 px 4:4:4 that was about 48 ms on
  a loaded machine; 4:2:0 and the size are recorded in the bench history.
- The acoustic tiles' faces are prebuilt in the image (three photographed
  faces turned and toned per tile) so the ceilings no longer lay the
  `acoustic` detail map over the canvas; the lobby carpet keeps the
  photographed pile detail at 1.7 m a repeat.
- Stage 3's three shared images match the old canvas means within 0.35
  sRGB level (painted steel (205.89, 205.23, 203.17) against (205.87,
  205.57, 203.51); work wood (67.59, 52.32, 30.16) against (67.60, 52.41,
  30.28); murky water (95.72, 109.22, 95.00) against (95.60, 109.22,
  94.95)), and the refreshed Building steel map sits within 1.1 levels of
  the old map's mean.
- The three removed canvas painters drew from `canvas_tex`'s own
  `painter_seed` stream, never the level's or the native one, so no draw
  was added or removed and no level or stream shifted; the restored
  stage-2 block of `assets/src/textures/build.py` and `wear.py` rebuild
  the committed stage-1 and stage-2 images byte for byte (0.00 level
  difference) before stage 3 builds on them.
- Comparing stage-3 renders to pure HEAD (`2f295126`) in the same
  worktree, 14 of 77 shots changed at all and all by a tiny amount (the
  largest mean normalized difference 0.038 on `4242_L3_works`, the Building
  steel under dim light; the rest 0.013 or less) — the frames on the room
  floors are the stale wallpaper wear. The Poolrooms' golden views do not
  see the tank water: that image was checked in the texture contact sheet
  and a 3 x 3 tiling preview (seamless) and by `test:game/textures`.
- Stage 4's four images match the old canvas means within 0.05 sRGB level
  ((58.0, 115.6, 141.5) for the bottom, (98.4, 146.6, 165.5) for the
  walls, (212.5, 206.7, 179.8) for the curb and (148.8, 115.6, 72.4) for
  the cardboard); the tile grids and sizes are the old canvases' exactly
  (4 x 4 on the bottom, walls and curb), so the tile sizes (0.375 m on the
  bottom, 0.175 m on the walls, 0.05 x 0.075 m on the curb) and every UV
  repeat did not change.
- The four removed canvas painters ran on `canvas_tex`'s own
  `painter_seed` stream, so no seeded or native draw was added or removed:
  only 2 of 77 golden shots changed at all, the two pool-side views
  (`4242_L7_spawn` mean 0.0007 and `4242_L13_living_quarters` mean 0.0003,
  the change along the pool's rim, where the water hides the bottom and
  walls); the cardboard boxes do not show in the goldens.
- The murky water (opacity 0.62 over a 0.55 dark tint) leaves the pool
  bottom and walls mostly hidden in play; they were checked by headless
  cameras under the water line (`--shots-at` at pool level) and the curb
  above it, and the cardboard by a storage-room camera and the texture
  contact sheet. The 120 faces left after dropping the 24 warm-stained
  ones keep the bed free of a distinct crack that would repeat every
  1.5 m.

## What is open

- No person has played the new surfaces yet; the visual playtests of the
  levels each stage touched are recorded in
  [`playtests/visual/README.md`](playtests/visual/README.md) and the blind
  A/B pairs remain the next evidence.
- The props' remaining painted canvas materials (`caustics_tex`,
  `sodium_bloom`, the light, dust and face sprites, the doors', blast
  doors' and vending machines' painted skins) and the facility surfaces
  still use their procedural canvases; whether they follow the remake is
  open.
