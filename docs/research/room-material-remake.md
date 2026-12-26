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
  rooms' detail maps; looked at for the remake's surfaces, none taken this
  stage.
- **Wikimedia Commons** (CC0 only): the existing `ussr_ceiling` photograph
  of a Soviet dropped ceiling (Georg Pik, CC0) is reused for the acoustic
  ceiling tile faces.
- Looked at and not taken: Poly Haven's carpet and plaster materials (close
  in tone to the chosen ones but harder to make seamless for the world
  repeats the rooms use), and ambientCG's Wallpaper001A (a small flat wall
  chip; the woodchip paper of Wallpaper002A tiles better as a substrate).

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
| [Fabric028](https://ambientcg.com/view?id=Fabric028) | worn beige-brown carpet | lobby carpet (stage 2) |
| [Wallpaper002A](https://ambientcg.com/view?id=Wallpaper002A) | woodchip wallpaper | the paper substrate under the procedural wallpapers (stage 2) |

The ceiling tiles reuse the Commons `ussr_ceiling` photograph already in
`sources.json` for the rooms' detail maps: its tile faces are cut out and
laid 6 x 6 with the T-bar grid, stains, cracks and holes procedural (stage
2).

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

## What was found

- Grading to the old means held every surface within 1.0 sRGB level of the
  old painted mean (worst 0.97 on `floor_concrete` g0; most within 0.4).
- The new surfaces at 1024 px doubled the texel density of the old 512 px
  canvases; the world repeats (`SURFACE_SCALE`, `plane_material`) hold
  the photographed features at real sizes: brick 250 x 75 mm, wall tiles
  15 cm, floor tiles 50 cm, carpet tiles 0.5 m, form panels 1.6 m on a
  0.8 m tie-hole grid, saw-cuts 4 m, ceiling form sheets 1.33 x 2.4 m.
- Carpet pile at 4 mm a texel aliased into speckle from standing height:
  a 0.45 px Gaussian on the linear pile before laying, and grain 0.028
  instead of 0.05, keeps the loops up close and calms it at distance.
- Level 5's build decodes 8 surface images (three floor concretes, two
  carpets, drywall, two paints); at 1024 px 4:4:4 that was about 48 ms on
  a loaded machine; 4:2:0 and the size are recorded in the bench history.

## What is open

- No person has played the new surfaces yet; blind A/B pairs and the
  visual playtest of the levels the surfaces touched are the next evidence.
- Stage 2 (the lobby carpet, the acoustic ceiling tiles, the wallpaper
  paper substrate from Wallpaper002A) and stage 3 (the remaining Building
  and facility surfaces) are planned, not done.
