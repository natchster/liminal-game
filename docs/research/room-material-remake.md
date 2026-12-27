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
  rooms' detail maps; looked at for the remake's surfaces in stages 1–4,
  none taken then; stage 5 takes its `red_oak_veneer` (Jenelle van Heerden,
  CC0) for the exit door's veneer.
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
- Stage 5's search (the doors' painted surfaces): ambientCG Metal032 (smooth
  blue-grey steel), Metal033 (smooth slate-blue steel), Metal009 (brushed
  steel), Metal010 (brushed, streaked steel), Plastic010 (smooth white
  plastic), Plastic013B (scratched white plastic) and Poly Haven's
  `red_oak_veneer`; Metal016 (the shared painted steel's photograph) was
  tried for the frame and the closer and dropped, its crusty peeled steel
  reading wrong on smooth paint.
- Stage 6's search (the blast doors): no new look was needed — PaintedMetal013
  and PaintedMetal014 had been previewed in stage 3's search and taken now
  for the leaf and frame, with Metal020, Rubber004 and Rust010 for the bare
  steel, the seal and the rusted block.
- Stage 7's search (the barricades): ambientCG Planks021 (pale pine planks),
  Wood098 (pine boards with knots), Wood088 (fine straight grain), Wood040
  (weathered, a ripple figure that read too loud for pallet pine),
  Wood059 (straight, plain weathered grain), Wood061 (pale, its streaks too
  faint) and Fabric019 (pale woven cloth); Planks021 taken for the board,
  Wood098 for the pallet and the stud, Fabric019 for the mattress ticking
  and Wood088 for the sheathing plywood.
- Stage 8's search (the facility's runs): ambientCG Metal037 (zinc
  spangle), Metal039 (scratched zinc) and Metal031 (smooth grey steel with
  faint scratches) taken for the duct faces, the tray's expanded-metal
  strands and the station's enamel boxes; Metal014 (a pale peeling coat),
  Metal030/031/036 (smooth greys), Metal038/039 (scratched steels),
  Metal049A/049C and Metal050A/B/C (aluminium), Metal060A/B, Metal045B and
  Metal044B (nickel and rough steel), Metal019 (dirty steel),
  Metal041A (clean iron), MetalWalkway001/003/006/011/013/014 (gratings and
  perforated walkway plates, their own slots and holes at the wrong scale
  for the tray's 50 x 25 mm diamonds), SheetMetal001–004 (perforated sheets)
  and PaintedMetal003/005/006/010/011/012/013/014/015 (painted steels, every
  one heavily rusted or coloured) looked at and not taken for the clear or
  worn coats (the old painter's own chips and runs stand in on the smooth
  steel).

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

## References chosen (stage 5: the doors' painted surfaces)

| reference | What it is | Used for |
|---|---|---|
| [red_oak_veneer](https://polyhaven.com/a/red_oak_veneer) (Poly Haven, Jenelle van Heerden, CC0 1.0) | plain-sliced red oak veneer, 2K colour map | the exit door's leaf (`door_veneer`): turned so the grain runs up the leaf and cut to its proportion, under the lacquer, open pores, three slip-matched leaves, the hands' wear and the feet's scuffs |
| [Metal032](https://ambientcg.com/view?id=Metal032) | smooth blue-grey painted steel (photogrammetry) | the pressed-steel frame's warm grey enamel (`door_frame`), the steel door's blue-grey enamel (`door_enamel_push`, `door_enamel_pull`) and sprayed aluminium's orange peel (`door_spray`) |
| [Metal033](https://ambientcg.com/view?id=Metal033) | smooth slate-blue painted steel (photogrammetry) | the shelter door's grey-green enamel over red-brown primer (`door_hermetic`) |
| [Metal009](https://ambientcg.com/view?id=Metal009) | brushed stainless steel | hairline stainless (`door_hairline`): turned so the grain runs down the sheet, under the fine vertical lines, prints and scuffs |
| [Metal010](https://ambientcg.com/view?id=Metal010) | brushed, streaked stainless steel | the lift panel's stainless (`door_lift_panel`), years on a landing: turned so its grain runs down, under the broken grain runs, dried wipe runs, hands' prints, key scratches and the foot's grime |
| [Plastic013B](https://ambientcg.com/view?id=Plastic013B) | scratched white plastic (photogrammetry) | the interior door's painted hardboard (`door_interior`): its scratches toned to a paint's level, under the pressed grain, yellowing, knob grime and foot scuffs |
| [Plastic010](https://ambientcg.com/view?id=Plastic010) | smooth white plastic (photogrammetry) | moulded thermoplastic (`door_thermo`): speckle and the years' yellowing |

## References chosen (stage 6: the blast doors' five surfaces)

| reference | What it is | Used for |
|---|---|---|
| [PaintedMetal013](https://ambientcg.com/view?id=PaintedMetal013) | pale green painted metal, the paint chipped and rusted through in patches (photogrammetry) | the blast door leaf's painted field (`blast_field`), graded to the old Titan II pale green, under the coats' blots, chips to the primer and the steel, hands' wear round the levers, edge grime, low scuffs and rust at the foot |
| [PaintedMetal014](https://ambientcg.com/view?id=PaintedMetal014) | pale mint-green painted metal, freckled with rust (photogrammetry) | the frame's coat (`blast_coat`): graded to the old canvas, under the coats' blots and chips |
| [Metal020](https://ambientcg.com/view?id=Metal020) | mottled light steel with rust freckles (photogrammetry) | the bare steel of the leaf's rim, levers, sill and pins (`blast_steel`): graded to the old near-white map, under soft dark and light blotches, bright scratches and rust freckles |
| [Rubber004](https://ambientcg.com/view?id=Rubber004) | fine-grained dark rubber (photogrammetry) | the seal's rubber (`blast_rubber`): its grain over the old near-white map, under the old painter's dashes and soft dark blotches |
| [Rust010](https://ambientcg.com/view?id=Rust010) | orange-brown flaking rust (photogrammetry) | the rusted lock block's map (`blast_rust`): its flaking patches over the old near-white map, under dark pits and pale orange blooms |

## References chosen (stage 7: the barricades' five surfaces)

| reference | What it is | Used for |
|---|---|---|
| [Planks021](https://ambientcg.com/view?id=Planks021) | pale pine planks, their grain and knots running along the boards (photogrammetry) | the 1x6 board (`barricade_board`): cut to one board's strip, under weather stains along the grain and the nail heads near each end |
| [Wood098](https://ambientcg.com/view?id=Wood098) | pine boards with their knots and straight grain (photogrammetry) | the pallet's pine (`barricade_pallet`), cut to the upper 70% and turned so the grain runs down the pallet, under soft damp stains; and the 2x4 stud (`barricade_stud`), cut to a band and turned likewise, under its mill stamp (SPF S-DRY STUD) and dirt toward its ends |
| [Fabric019](https://ambientcg.com/view?id=Fabric019) | pale woven cloth, its weave visible (photogrammetry) | the mattress ticking (`barricade_mattress`), under the damask arches, the quilted stitch lines, the old stains and the grime at its head and foot |
| [Wood088](https://ambientcg.com/view?id=Wood088) | dark wood with fine straight grain (photogrammetry) | the sheathing plywood (`barricade_plywood`), turned so its grain runs down the sheet, under the long grain, cathedral arches, football patches, grey wash, dirt toward the floor, tide line, blotches and nails |

## References chosen (stage 8: the facility's runs)

| reference | What it is | Used for |
|---|---|---|
| [Metal037](https://ambientcg.com/view?id=Metal037) | galvanised steel sheet: the zinc's spangle crystals across it | the hall runs' duct face (`plant_galv`, `plant_galv_rust`), its seamless 2K map resized to a 256 px tile and laid four times across with toroidal shifts and quarter turns (crystals 2–3 cm on the 2.39 m face), under dull clouds, white rust streaks and the darker slip joints and corners, with rust chips and runs on the decayed one |
| [Metal039](https://ambientcg.com/view?id=Metal039) | scratched zinc: fine scratches over the spangle crystals | the cable tray's expanded-metal strands (`plant_mesh`), cut to a strip, under the engine-drawn 50 x 25 mm diamond lattice cut out of its alpha and the old painter's dust and rust specks |
| [Metal031](https://ambientcg.com/view?id=Metal031) | smooth grey steel with faint scratches | the Electrical Station's grey enamel boxes (`station_enamel`, `station_enamel_worn`), graded to the old grey-green, under mottling, dust toward the top and darker edges, with edge and corner chips and rust runs on the decayed one |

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

## How the doors' painted surfaces are made (stage 5)

- **The shared recipe** (`_door_photo`): an ambientCG colour map, `T.delight`
  (sigma 100–140 px) to divide out slow light, an optional quarter turn
  (`rot=1` so the brushed steels' grain runs down), `T.resize` to the
  output size and an optional contrast scale about the sRGB mean (0.45 on
  the frame, 0.62 on the interior paint, 0.9 on the closer, 1.40 on the
  veneer); `match_mean` in linear light to the old canvas's mean (the
  `DOOR_*_TARGET` constants), the old painter's procedural work laid back
  over it as soft ellipses, drawn masks blurred through `_grey_mask` and
  ramps, then a final `match_mean`. 512 x 1024 px (twice the old
  256 x 512 faces) for the eight door faces and 256 x 256 px (twice the
  old 128 px) for the thermostat and the closer; clamped 4:4:4 JPEG q90.
- **The exit door's veneer** (`door_veneer`, 512 x 1024): `red_oak_veneer`'s
  colour map, slow light divided out (420 px, 0.8), turned a quarter turn
  so the grain runs up the leaf and cut to the leaf's centre 1024 px
  column, resized; contrast 1.40 about the mean; graded to (145.7, 108.0,
  59.5) saturation 1.05; three slip-matched leaves (two faint dark joints,
  a 0.8 px band at 0.26; the outer leaves shaded 0.05 dark and 0.035
  light); 3200 open pores as short dark dashes along the grain (0.16); the
  lacquer's warm veil at the head (0.05) and deeper foot (0.16); the
  hands' grime round the lever (0.34) and above it (0.24) and a lighter
  palm-lift (0.10); the latch edge handled dark (0.30); 12 soft foot
  smudges over the kick plate; final `match_mean` saturation 1.0, warm 0.8.
- **The frame** (`door_frame`, 512 x 1024, S = 2): Metal032 graded to
  (136.8, 131.8, 122.1) saturation 0.22, warm 1.0; 90 soft blotches (about
  half light at 0.05, half dark at 0.06; radii 10–54 px); 7 chips at the
  strike down to the primer (112, 106, 98) and the steel (150, 148, 142)
  under a 0.35 dark rim; rust at both jambs' feet (the bottom 5% x the
  outer 5% each side, 0.55, colour (96, 62, 36)).
- **The steel doors' enamel** (`_door_enamel(push|pull)`, 512 x 1024,
  S = 2): Metal032 graded to (113.3, 116.4, 118.8) saturation 0.28, warm
  0.9; 70 soft blotches (0.04 light, 0.05 dark; radii 16–76 px); the hands'
  grime round the lock (0.26) and above it (0.16); 14 chips round the lock
  to the primer (140, 90, 60) and the steel (154, 155, 154) under a 0.5
  dark rim; the foot's rust come up (two ramps, 0.45 then 0.55) with 22
  rising streaks (0.15–0.45); a cart's dent low on the hinge side (lit
  above 0.10, shaded below 0.16); the side that pulls mirrors the hands,
  chips, dent and streaks (x -> W - x).
- **The shelter door** (`door_hermetic`, 512 x 1024): Metal033 graded to
  (86.4, 95.3, 87.1) saturation 0.30, warm 1.0; 60 large mottled patches
  (radii 20–110 px, 0.20); 260 worn edge chips round all four edges to the
  primer (122, 59, 40) and a few to the steel (140, 140, 134) at 0.85; 70
  chips round the hub where hands turned the wheel (0.7); rust runs down
  from the two hinges along the hinge edge (a pixel-unit profile, 0.80,
  colour (110, 58, 28)); rust come up at the foot (the bottom 7%, 0.60).
- **Hairline stainless** (`door_hairline`, 512 x 1024, S = 2): Metal009
  turned (rot=1) so its grain runs down the sheet, graded to (125.4,
  126.6, 130.8) saturation 0.55, warm 0.9; 420 fine vertical lines laid
  alpha-over along the width (half light 0.09, half dark 0.10, 1.2–3.6 px
  wide); the light down it (top 0.08, foot 0.10); 26 prints at hand
  height at both edges (0.14); 16 scuffs at kick height (0.06–0.16).
- **The lift panel** (`door_lift_panel`, 512 x 1024, S = 2): Metal010
  turned (rot=1), graded to (117.6, 118.0, 118.1) saturation 0.25, warm
  0.85; 1600 fine broken grain runs (0.03–0.065, blurred 0.4); the light
  down it (0.06, 0.10); 14 dulled clouds (0.05–0.12); 7 dried wipe runs
  (triangular profile, 0.10); grey hand bands at both edges (0.16) and 34
  prints (0.22); 14 thin bright key scratches (0.18–0.38); the foot
  grimed in two ramps (0.30, 0.36) and 22 kicks (0.08–0.22).
- **The interior door's paint** (`door_interior`, 512 x 1024, S = 2):
  Plastic013B, slow light divided out (140 px), contrast 0.62, graded to
  (231.7, 228.6, 221.3) saturation 0.8, warm 0.8; 60 wandering faint
  pressed-grain lines (0.03–0.08); the paint yellower toward the top
  (0.10); grime round the knob (0.42) and above it (0.22); 10 chips up the
  latch edge (0.8); the foot scuffed (0.30).
- **The thermostat** (`door_thermo`, 256 x 256, S = 2): Plastic010, slow
  light divided out (100 px), graded to (196.9, 188.5, 170.0) saturation
  0.30; 700 speckles (0.08 light and dark); yellowing at the top (0.10)
  and bottom (0.14).
- **The closer** (`door_spray`, 256 x 256, S = 2): Metal032, contrast 0.9,
  graded to (152.5, 151.4, 147.3) saturation 0.18, warm 0.85; 26 drawn
  soft-edged ellipse blots (0.07–0.15, colour (70, 68, 64)); 500 gun
  speckles (0.06 light, 0.08 dark).
- **The files and code**: decoded once lazily by `photo::door_veneer_tex`,
  `door_frame_tex`, `door_enamel_push_tex`, `door_enamel_pull_tex`,
  `door_hermetic_tex`, `door_hairline_tex`, `door_lift_panel_tex`,
  `door_interior_tex`, `door_thermo_tex` and `door_spray_tex` (sRGB,
  anisotropy 4, clamped); `core_props/doors.rs` reads them in place of its
  ten canvas painters (the exit sign's face and the spill under the Works'
  door remain canvases); fingerprinted in `MANIFEST.json`.

## How the blast doors' five surfaces are made (stage 6)

- **The shared recipe** (`_blast_photo`): an ambientCG colour map,
  `T.delight` (sigma 150 px), `T.resize` to the output size and a contrast
  scale about the sRGB mean (0.5 on the field, 0.45 on the coat, 0.55 on
  the steel); `match_mean` in linear light to the old canvas's mean (the
  `BLAST_*_TARGET` constants), the old painter's marks laid back over it
  (soft ellipses, masks through `_grey_mask`, ramps), a final `match_mean`.
  The field keeps its old 512 x 1024 size while the coat (old 256 x 512),
  the steel (old 256 px) and the rubber and rust (old 128 px) double to
  512 x 1024, 512 x 512 and 256 x 256 (S = 2); clamped 4:4:4 JPEG q90.
- **The leaf's field** (`blast_field`, 512 x 1024, S = 1):
  PaintedMetal013, contrast 0.5, graded to (105.4, 114.6, 93.2)
  saturation 0.55; `_blast_paint`'s 50 coats a shade apart (light
  (160, 170, 144) at 0.10, dark (78, 86, 68) at 0.16) and 160 chips
  (60% grey primer (122, 122, 114) at 0.8, 30% dark (84, 80, 72) at 0.85,
  10% rust (128, 82, 46) at 0.8); 120 hand-wear marks round the levers
  (0.55 and 1.62 m up, at 1.1/1.33 of the width; 60% light (110, 108, 100)
  and 40% dark (80, 76, 68) at 0.7); the edge grime's radial ramp from
  0.35 W to 0.62 H (0.35, (40, 42, 34)); 90 low scuffs (0.35, (70, 68,
  60)); the foot's rust ramp over the bottom 10% (0.55, (96, 70, 44)).
- **The frame's coat** (`blast_coat`, 512 x 1024, S = 2):
  PaintedMetal014, contrast 0.45, graded to (100.0, 109.7, 89.6)
  saturation 0.55; `_blast_paint`'s 50 coats and 120 chips at double the
  old radii, no hand wear.
- **The bare steel** (`blast_steel`, 512 x 512, S = 2): Metal020, contrast
  0.55, graded to the old near-white map (235.3, 234.9, 234.4) saturation
  0.35; 40 soft blotches (50% dark (60, 58, 52) at 0.22, 50% light
  (255, 250, 240) at 0.12; radii 20–100 px); 70 bright scratches (0.35,
  (255, 255, 250)); 50 rust freckles (0.55, (150, 84, 40)).
- **The rubber** (`blast_rubber`, 256 x 256, S = 2): Rubber004's luminance
  detail (smoothed 0.6/0.5 px, relative amplitude 0.45, clipped ±0.6) laid
  over the linear near-white base, under 30 dark dashes (0.25, (0, 0, 0))
  and 30 soft dark blotches (0.24, radii 10–40 px), graded to (245.5,
  245.5, 245.5).
- **The rust** (`blast_rust`, 256 x 256, S = 2): Rust010's luminance detail
  (smoothed 1.4/1.0 px, relative amplitude 2.0, clipped ±0.35) laid over
  the linear near-white base, under 50 soft patches (50% dark (40, 22, 12)
  at 0.50, 50% light (255, 190, 130) at 0.33), graded to (231.7, 229.3,
  227.4).
- **The files and code**: decoded once lazily by `photo::blast_field_tex`,
  `blast_coat_tex`, `blast_steel_tex`, `blast_rubber_tex` and
  `blast_rust_tex` (sRGB, anisotropy 4, clamped); `core_props/blast_door.rs`
  reads them in place of its five canvas painters (`paint_coats`, the field,
  coat, steel, rubber and rust); fingerprinted in `MANIFEST.json`.

## How the barricades' five surfaces are made (stage 7)

- **The shared recipe** (`_barricade_photo`): an ambientCG colour map cut
  to a crop of its frame (`crop` = y0, y1, x0, x1), turned quarter turns
  (`rot`), `T.delight` (sigma 90–160 px), `T.resize` to the output size
  and a contrast scale about the sRGB mean; `match_mean` in linear light
  to the old canvas's mean (the `BARRICADE_*_TARGET` constants), the old
  painter's marks laid back over it through `_barricade_mask` (a PIL grey
  mask, optionally blurred), `blob_mask` or ramps, a final `match_mean`.
  Every surface keeps its old canvas's size and clamp:
  512 x 32, 256 x 256, 256 x 512, 256 x 512, 512 x 64; 4:4:4 JPEG q90.
- **The board** (`barricade_board`, 512 x 32): Planks021 cut to
  y 0.575–0.645 (a board's strip), contrast 1.15, graded to (138.2, 119.2,
  90.4) saturation 0.5; 26 soft weather bars along the grain (2–20 px
  wide, 0.05–0.17, (60, 55, 48)); the nail's shadowed ring (radius 3 px,
  0.35, (50, 40, 26)) and head (radius 1.6 px, 0.8, (40, 36, 32)) at
  x 10 and w − 12, y 0.3 and 0.7 of the height.
- **The pallet** (`barricade_pallet`, 256 x 256): Wood098 cut to the
  upper 70% and turned a quarter, contrast 0.9, graded to (149.2, 128.4,
  98.2) saturation 0.5; 30 soft damp blobs (radii 2–11 px, 0.06–0.18,
  (40, 32, 22)).
- **The mattress** (`barricade_mattress`, 256 x 512): Fabric019, contrast
  0.8, graded to (172.9, 162.7, 140.6) saturation 0.5; the damask's rows
  of arches every 22 px (x from 8 or 21, every 26 px; cubic arches 14 px
  wide), 0.40, (126, 114, 90); the quilt lines every 48 px (2 px, 0.58,
  (104, 94, 74)); 2–3 old stains (lobed 22-point fill 0.13 (150, 120, 72)
  and 1.5–3 px tide-line stroke 0.32 (118, 88, 48)); the top grime ramp
  to 0.18 over the top half and the foot's to 0.30 over the bottom half.
- **The plywood** (`barricade_plywood`, 256 x 512): Wood088 turned a
  quarter, contrast 0.65, graded to (124.3, 107.7, 83.9) saturation 0.45;
  90 long grain lines (0.04–0.12, (90, 68, 42)); one cathedral set
  (x 0.30–0.55 W, peak y 0.22–0.45 H, 6 nested arches 1.8–3.8 px,
  0.30–0.50, (96, 70, 42)); two football patches (7 x 18 px, fill 0.62
  (168, 143, 104), outline 0.6 (68, 50, 30)); the grey wash (0.28,
  (85, 82, 74)); the dirt ramp over the bottom 40% (0.55, (46, 39, 29));
  a tide line near the foot (0.45, 2 px, (68, 54, 38)); 100 soft blotches
  (radii 1–5.5 px, 0.07–0.21, (40, 34, 26)); nails along all four edges
  every 26 px (radius 1.4 px, 0.78, (52, 42, 35)).
- **The stud** (`barricade_stud`, 512 x 64): Wood098 cut to y 0.70–0.92
  and turned a quarter, contrast 1.1, graded to (172.4, 147.9, 109.6)
  saturation 0.5; the mill stamp "SPF  S-DRY  STUD" (bold 12 px, at 0.55 W,
  0.30 H, 0.35, (60, 50, 70)); the end-dirt ramp 0.18→0.05→0.20 along the
  length.
- **The files and code**: decoded once lazily by `photo::barricade_board_tex`,
  `barricade_pallet_tex`, `barricade_mattress_tex`, `barricade_plywood_tex`
  and `barricade_stud_tex` (sRGB, anisotropy 4, clamped);
  `core_props/barricade.rs` reads them in place of its five canvas
  painters (board, pallet, mattress, plywood, stud); fingerprinted in
  `MANIFEST.json`. The mattress ticking is also the bunk's and its pillow's
  (`story::dress`).

## How the facility's runs are made (stage 8)

- **The duct's galvanised face** (`plant_galv`, `plant_galv_rust`,
  1024 x 256, clamped): Metal037's colour map, slow light divided out
  (110 px), resized to a seamless 256 px tile — padded periodically before
  the resize so its edges stay seamless — and laid four times across the
  face, each tile a toroidal shift and (from the second) a quarter turn so
  no repeat is plain; contrast 1.05; graded to (120.7, 122.4, 118.8)
  saturation 0.5, warm 1.0; then the old painter's marks: 40 soft cloud
  ellipses (half dark (58, 60, 58) at 0.16, half light (170, 170, 164) at
  0.08), 30 white rust streaks across the face (1.5–4.5 px wide, 10–60 px
  tall, 0.18, (196, 196, 188)), the slip joints darker toward u = 0 and 1
  (3.5% ramps to 0.55, (40, 40, 36)) and the corners darker (top and bottom
  5%, 0.25, (44, 44, 40)); final `match_mean`. The decayed variant adds 260
  rust chips along the joints and corners (1–4 px, three browns at 0.7–0.9)
  and 14 stains running in from the joints (2–10% of the width, 0.45,
  (84, 56, 36)), then matches to (120.6, 122.0, 118.3).
- **The tray's expanded-metal strands** (`plant_mesh`, 1024 x 256, clamped):
  Metal039 cut to y 0.3–0.55 of its frame and resized to the face, slow
  light divided out (110 px), graded to the old strands' opaque mean
  (123.3, 125.2, 121.2) saturation 0.35, warm 1.0. The photograph is the
  strands' colour only: `photo::plant_mesh_tex` draws the old lattice on a
  canvas in the engine (diamonds 50 x 25 mm: `dx = w*0.05/3.05`,
  `dz = h*0.025/0.6`, 1.4 px strands) and the old painter's 200 dust and
  rust specks from the same `SplitMix64(0x3E5A, 0xD1A3)` stream, then
  composites them: alpha is the lattice's (the diamonds cut out, so the
  alpha test still opens ~82% of the floor), colour the photograph under
  the specks.
- **The station's enamel** (`station_enamel`, `station_enamel_worn`,
  256 x 256, clamped, box-mapped each face the whole picture): Metal031's
  colour map (slow light divided out, 90 px), contrast 0.8, graded to
  (98.7, 101.9, 96.9) saturation 0.22, warm 1.0; 60 soft mottle ellipses
  (half dark (60, 62, 58) at 0.12, half light (140, 142, 136) at 0.08);
  dust settled toward the top (v = 0, a 0.22 ramp over the top 35%,
  (120, 114, 100)); the edges darker (6 px bands at 0.25, blurred 1.2,
  (40, 40, 36)); final `match_mean`. The decayed variant adds 140 chips at
  the edges and corners (1–5 px, three browns at 0.8–0.9) and 7 rust runs
  down from the top (8–38% of the height, 0.45, (92, 58, 34)), then matches
  to (98.7, 101.3, 96.0).
- **The files and code**: decoded once lazily by `photo::plant_galv_tex`,
  `photo::plant_mesh_tex` and `photo::station_enamel_tex` (sRGB, anisotropy
  4, clamped); `world::plant_runs` and `world::station_runs` read them in
  place of their three canvas painters (the duct, the tray and the enamel
  boxes); the older `_barricade_photo` helper is renamed `_cut_photo` now
  both stages' photographs use it; fingerprinted in `MANIFEST.json`.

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

- Stage 5's ten images match the old canvases' means within 0.1 sRGB
  level (veneers (145.7, 108.0, 59.5), frame (136.8, 131.8, 122.1),
  enamel (113.3, 116.4, 118.8), shelter (86.4, 95.3, 87.1), hairline
  (125.4, 126.6, 130.8), lift panel (117.6, 118.0, 118.1), interior
  (231.7, 228.6, 221.3), thermostat (196.9, 188.5, 170.0), closer (152.5,
  151.4, 147.3)).
- The ten removed canvas painters ran on `canvas_tex`'s own `painter_seed`
  stream, never the level's or the native one, so no seeded or native draw
  was added or removed; the reference fixtures re-recorded differ only in
  the faces' width and height (36 builders maps 256 -> 512; 46 head maps,
  29 of them 256 -> 512 and 17 of them 128 -> 256; 30 tail maps
  256 -> 512).
- Six golden frames were re-accepted with the reason (along the doors:
  `4242_L1_spawn` mean 0.0018, `4242_L1_well` 0.0015, `4242_L2_spawn`
  0.0002, `4242_L3_works` 0.0006, `shaft_eyes` 0.0053, `way_in_mid`
  0.0005; 71 shots match, the change confined to door pixels: the exit
  door, frame, steel doors, shelter door, lift panel and frame, interior
  door, sign housing and closer); the look anchors hold (the set's median
  colourfulness -0.02, luminance -0.0031, contrast -0.0003, shadow
  +0.0040, all within bands).
- `cargo xtask bench` on the stage-5 tree: all steps within budget and
  no slowdown in the history (7 L5 build 484.06 ms of 600, first frame
  45.14 ms of 100, worst gpu p99 5.07 ms of 6; creature pack 2.87 / 3.91;
  replays 22.90 us; the way in 6.47 / 8.06); the ten door textures decode
  lazily and added no measurable GPU cost (4242 L1 gpu p99 4.79 against
  4.86 in stage 4, p50 4.56 against 4.61); the earlier 7 L5 first_frame
  step at `1313b729+` recorded in stage 4 remains in `perf/history.csv`.
- The doors were looked at by headless cameras close up: the exit door's
  red oak veneer and its frame and sign housing, the lift panel, the
  shelter door, a steel door under the ceiling's full lamp beam and an
  interior painted door; the old-canvas-versus-new comparison sheets and
  the texture contact sheet show the grain, the brushed steels'
  direction, the enamel's wear and the paint's scuffs reading as real
  surfaces rather than painted gradients.
- Stage 6's five images match the old canvases' means within 0.1 sRGB
  level (field (105.4, 114.6, 93.2), coat (100.0, 109.7, 89.6), steel
  (235.3, 234.9, 234.4), rubber (245.5, 245.5, 245.5), rust (231.7, 229.3,
  227.4)); the field keeps its old 512 x 1024 size while the coat, steel,
  rubber and rust double it. The two dark references (Rubber004, Rust010)
  graded straight to the near-white maps turned to speckle, so their
  luminance detail is laid softly over the linear base instead (relative
  amplitude 0.45 and 2.0, blurred 0.6/1.4 px).
- The five removed canvas painters ran on `canvas_tex`'s own `painter_seed`
  stream, never the level's or the native one, so no seeded or native draw
  was added or removed and no fixture records the blast door textures; only
  one golden frame failed its threshold (`4242_L7_storage_hall`, mean
  0.0001, p99 0.079: the open blast door's frame and leaf at the far end of
  the storage hall) and was re-accepted with the reason; 76 shots pass,
  the set's median look shift within bands (colourfulness -0.02, luminance
  -0.0031, contrast -0.0003, shadow +0.0040).
- The blast doors were looked at by headless cameras close up on seed 7
  levels 7 and 13 (shut and open leaves and their frames, the back of a
  doorway and a leaf swung back against its wall); the old-canvas-versus-new
  comparison sheets show the flaking pale-green paint, rust patches, primer
  chips, steel mottling and rubber/rust grain reading as real surfaces.
- `cargo xtask bench` on the stage-6 tree: all steps within budget and
  no slowdown in the history (7 L5 build 473.87 ms of 600, first frame
  40.55 ms of 100, worst gpu p99 4.90 ms of 6 at 4242 L1; creature pack
  2.90 / 3.92; replays 22.80 us; the way in 6.46 / 8.11); the five blast
  door textures decode lazily and added no measurable GPU cost (4242 L1
  gpu p99 4.90 against 4.79 in stage 5, p50 4.60 against 4.56; the tunnel's
  calls 1576 against 1575); the earlier 7 L5 first_frame step at
  `1313b729+` recorded in stage 4 remains in `perf/history.csv`.
- The visual playtest of seed 7 levels 7 and 13, the levels the blast doors
  stand on, is recorded in
  [`playtests/visual/2026-12-27-blast-doors.md`](playtests/visual/2026-12-27-blast-doors.md):
  no flagged finding names a blast door, its only blast-door rows the
  unflagged `coplanar_alike` frame self-pairs; level 7's 5 gaps, 28
  flicker, 22 clip, 5 body, 0 doors, 69 plain and 82 flagged coplanar
  (1858 alike), and level 13's 0 / 67 / 4 / 1 / 0 / 5 / 49 (777 alike),
  level 13's gaps, clip, body, doors and coplanar identical to the
  2026-11-23 tour and its flicker risen with the 2026-12-25 renderer swap;
  the contact sheets were read and the range look holds (energy distance
  0.0121, p = 1.000).
- Stage 7's five images match the old canvases' means within 0.05 sRGB
  level (board (138.2, 119.2, 90.4), pallet (149.2, 128.5, 98.2), mattress
  (172.9, 162.7, 140.6), plywood (124.3, 107.6, 83.9), stud (172.4, 147.9,
  109.6)); sizes and clamps are kept as they were (512 x 32, 256 x 256,
  256 x 512, 256 x 512, 512 x 64), so the five textures decode lazily at
  the old footprints; the luma standard deviation of the mattress (9.84
  against 10.34) and the plywood (11.99 against 14.18) is a little lower,
  the photographs' real fibres and saw-arcs reading cleaner than the old
  painted noise, and the board's (11.76) and pallet's (7.21) sit on the
  old values (11.51, 6.91).
- The five removed canvas painters ran on `canvas_tex`'s own `painter_seed`
  stream, never the level's or the native one, so no seeded or native draw
  was added or removed; no fixture names the barricade textures
  (`core_props_tail` passes unchanged). Only one golden frame failed its
  threshold (`4242_L7_service_tunnels`, mean 0.0022, p99 0.113, max 10
  levels, 5870 pixels changed in x 198–281, y 113–191: the board barricade
  closing the doorway at the end of the service tunnel) and was re-accepted
  with the reason; 77 shots pass, the set's median look shift within bands
  (colourfulness -0.02, luminance -0.0036, contrast -0.0005, shadow
  +0.0031).
- The barricades were looked at by headless cameras close up on seed 4242
  levels 4, 6, 7 and 13, seed 7 levels 6, 7 and 13 and seed 77 levels 8,
  10 and 13 (boards, plywood sheets, studs as the pale rails of planks and
  sheets, the pallet pile in the storage barricades and the mattress
  ticking of the home piles); the old-canvas-versus-new comparison sheets
  show the plank grain, the knots of the pallet, the damask and quilt
  stitching of the ticking, the sawn arcs and nail heads of the plywood and
  the "SPF  S-DRY  STUD" stamp reading as real surfaces.
- `cargo xtask bench` on the stage-7 tree: all steps within budget and no
  slowdown in the history (7 L5 build 478.85 ms of 600, first frame
  44.79 ms of 100, worst gpu p99 4.85 ms of 6; creature pack 2.88 / 3.93;
  replays 22.46 us; the way in 6.43 / 8.09); the five barricade textures
  keep the old footprints and decode lazily, and added no measurable GPU
  cost (4242 L4 gpu p50 2.75 against 2.75 in stage 6, 7 L4 2.71 against
  2.72, 4242 L6 3.20 against 3.22; the tunnel's calls 1576 against 1576).
- The visual playtest of seed 4242 level 7 and seed 7 level 13 is recorded
  in
  [`playtests/visual/2026-12-27-barricades.md`](playtests/visual/2026-12-27-barricades.md):
  no flagged finding names a barricade surface; seed 4242 level 7's 70
  gaps, 15 flicker, 13 clip, 2 body, 1 door, 16 plain and 57 flagged
  coplanar (835 alike) are the deep floors' known families, the only
  barricade rows its own parts' 1 mm self-contacts (two flagged views of
  0.0010 m², two alike), and seed 7 level 13's 810 background, 0 gaps, 67
  flicker, 4 clip, 1 body, 0 doors, 5 plain and 49 / 777 coplanar are every
  count identical to the stage-6 tour with three barricades on the floor;
  the contact sheets were read and the range look holds (energy distance
  0.0121, p = 1.000).

- Stage 8's five images match the old canvases' means within 0.05 sRGB
  level at build time (duct (120.68, 122.36, 118.75), rusted duct (120.56,
  122.03, 118.32), tray strands (123.25, 125.19, 121.16), enamel (98.67,
  101.91, 96.85), worn enamel (98.69, 101.33, 95.98); the decoded JPEG
  means sit within 0.4 of them); sizes and clamps are kept as they were
  (1024 x 256, 1024 x 256, 256 x 256), so the five textures decode lazily at
  the old footprints. The duct's luma standard deviation (13.28 against
  12.61, the rusted 13.99 against 13.18) is a little higher than the old
  painter's (the zinc's spangle crystals read), the enamel's a little lower
  (4.48 against 5.86 clean, 6.71 against 7.17 worn: Metal031's smooth steel
  reads cleaner than the old painted mottle), and the tray's strands keep
  their opaque mean (123.16, 125.13, 120.96 against 123.25, 125.19, 121.16)
  and the lattice's coverage (about 18% of the pixels opaque, 82% cut out).
- The three removed canvas painters ran on `canvas_tex`'s own `painter_seed`
  stream, never the level's or the native one, so no seeded or native draw
  was added or removed; the tray's 50 x 25 mm diamond lattice and its 200
  dust and rust specks are redrawn in `photo::plant_mesh_tex` from the same
  `SplitMix64(0x3E5A, 0xD1A3)` stream with the old expressions, so the
  coverage and the marks are the old ones over the photograph; no fixture
  names these textures (no `core_props` fixture was re-recorded). Six golden
  frames failed their threshold and were re-accepted with the reason, every
  diff on the ducts, trays and enamel boxes: `4242_L13_service_tunnels`
  (mean 0.0006, p99 0.116, max 6 levels, 98 pixels in x 13–319, y 75–164),
  `4242_L7_living_quarters` (0.0006, 0.116, max 8, 285 pixels in x 0–225,
  y 73–121), `4242_L7_service_tunnels` (0.0007, 0.140, max 7, 142 pixels in
  x 325–464, y 33–91), `4242_L7_storage_hall` (0.0017, 0.146, max 12, 1055
  pixels in x 158–479, y 0–110), `7_L6_spawn` (0.0035, 0.137, max 10, 2355
  pixels in x 191–479, y 14–96) and `7_L6_storage_hall` (0.0004, 0.078, max
  6, 51 pixels in x 94–410, y 0–3); 77 shots match, and the set's median
  look shift is within bands (colourfulness -0.02, luminance -0.0036,
  contrast -0.0005, shadow +0.0031).
- The facility's runs were looked at in `test:game/textures`' contact sheet
  ("facility runs"), by headless close-up cameras on seed 4242 level 5 (six
  shots of the hall's duct and cable tray: the spangle across the duct's
  face, the slip joints darkening toward the ends, the tray's diamonds open
  over the strands) and seed 4242 level 7 (six shots along the Station's
  brick corridors and four close-ups of the enamel boxes and the ladder
  tray), and in old-canvas-versus-new comparison sheets: the zinc crystals
  land 2–3 cm across the 2.39 m duct face with no plain repeat across it,
  the rust chips gather along the joints and corners and the stains run from
  the joints on the decayed duct, the photograph's scratched zinc shows
  through the tray's lattice, and the boxes keep their grey-green with dust
  toward the top, darker edges, and chips and rust runs on the worn ones.
- `cargo xtask bench` on the stage-8 tree: all steps within budget and no
  slowdown in the history (7 L5 build 474.96 ms of 600, first frame
  42.75 ms of 100, worst gpu p99 4.89 ms of 6 at 7 L3; creature pack 2.82 /
  3.84; replays 22.59 us; the way in 6.46 / 8.04); the five textures keep
  the old footprints and decode lazily, and added no measurable GPU cost
  (7 L5 gpu p50 2.97 against 3.02 in stage 7, 4242 L5 2.90 against 2.94,
  4242 L6 3.17 against 3.20; the tunnel's calls 1576 against 1576).
- The visual playtest of seed 4242 level 7 (76 station wall runs and 2 hall
  runs) and seed 7 level 6 (2 hall runs) is recorded in
  [`playtests/visual/2026-12-27-facility-runs.md`](playtests/visual/2026-12-27-facility-runs.md):
  no flagged finding names a plant run, its duct or cable tray, or a station
  box; seed 4242 level 7's `findings.tsv` is byte-identical to the stage-7
  tour (70 gaps, 15 flicker, 13 clip, 2 body, 1 door, 16 plain, 57 / 835
  coplanar), one view changed under the threshold (5 to 4 gap pixels), and
  seed 7 level 6's 67 background, 43 gaps, 5 flicker, 11 clip, 5 body, 0
  doors, 26 plain and 66 / 686 coplanar are the deep floors' known families
  (its last whole-floor tour, 2026-11-18, is months and a renderer swap
  away); the contact sheets were read and the range look holds (energy
  distance 0.0121, p = 1.000).

## What is open

- No person has played the new surfaces yet; the visual playtests of the
  levels each stage touched are recorded in
  [`playtests/visual/README.md`](playtests/visual/README.md) and the blind
  A/B pairs remain the next evidence.
- The props' remaining painted canvas materials (`caustics_tex`,
  `sodium_bloom`, the light, dust and face sprites, the exit sign's face
  and the spill under the Works' door, vending machines' painted skins) and
  the facility's flat-colour runs (the plant's steel, tray steel and PVC,
  the station's galvanised steel, sheathing and black cable) and the vault
  runs' painted legends (`steel_paint`) still use their procedural
  canvases or flat colours; whether they follow the remake is open.
