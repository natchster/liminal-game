# The rooms: surfaces, walls and the eye

What the rooms (levels 4 and down) look like up close, read as a real,
badly kept building rather than a game: the
surfaces photographed, the walls built as walls are, and the camera seeing
as a person does. The look is held by [`STYLE.md`](STYLE.md); the Building
above them (levels 1–3) went through the same for its surfaces in
[`MEGASTRUCTURE.md`](MEGASTRUCTURE.md) B9, whose pipeline this reuses.

## The design

- **The eye is a person's.** The field-of-view setting is the vertical
  view on a screen up to 16:9; a wider screen sees further to the sides
  only, up to 100°, and less above and below. A new player walks at 64°
  (91° across 16:10), where the old 74° had been a fisheye at 21:9.
- **Walls run to their own ceiling**, and a bulkhead closes a step between
  two ceilings; only low partitions stop short, by design (the office's
  cubicles at 1.35–1.6 m, the Showroom's under its slab).
- **Corners are darker** where walls meet each other, the floor and the
  ceiling, as a room's corners are: read from how open each place is and
  how high its ceiling (the light map's G and B, `visuals::occlusion`),
  from the sample the indirect light already takes, so no texture read is
  added. Plain walls and outside corners are untouched.
- **Walls are not all square.** A thin partition that ends free may lean
  (about 45% of those that can, 2–4.5°; a few 6–10°), inside its own wall
  tiles, so the paths and what the placers chose stay where they were;
  what you walk into is a staircase of boxes inside the drawn wall
  (`world::angled`).
- **The surfaces are photographs.** The rooms' walls, floors and ceilings
  (`visuals::surfaces`) are CC0 photographs with procedural work over them:
  ambientCG references (painted plaster, cast and old concrete, old brick,
  glazed tile, carpet pile; `../research/room-material-remake.md`) under
  the seams, grids, scuffs, cracks, stains and grime of each kind in linear
  light, one image for every kind and grime level 0..3, graded to the old
  painted surfaces' mean colours and world-mapped at real sizes (brick
  0.25 x 0.075 m, wall tiles 15 cm and floor tiles 50 cm, carpet tiles
  0.5 m, form panels 1.6 m on a 0.8 m tie-hole grid, saw-cuts 4 m).
  Every wallpaper keeps its palettes, grime, motifs and moss and lays the
  photographic woodchip paper (Wallpaper002A) under them, and a grey height
  map from a CC0 photograph is laid flat on each matte face in world space
  over it (`Patch::ArchUV` with an `ArchDetail`): woodchip paper (a
  repeat in 1.2 m), carpet (1.7 m), plaster laid by hand (3.2 m), rough
  concrete (1.23 m), a worn concrete floor (3 m); each evened and quilted
  from its own patches, so no streak or pit repeats on a grid. Brick and
  glazed tile carry their joints in the image, with no detail map over
  them. The lobby carpet (`make_carpet`, Fabric028) and the acoustic
  ceiling tiles (`make_ceiling_variants`, the Commons `ussr_ceiling`
  photograph under a 6 x 6 T-bar grid) are prebuilt images like the room
  surfaces, grime 0..3 and moss 4 each, graded to the old canvases' mean
  colours; the ceilings' faces, grid and grime are in the image, the carpet
  keeps its photographed pile detail. The materials the props and facilities
  share are prebuilt images too (`painted_steel`, `work_wood`,
  `murky_water`): Metal016's painted steel under the enamel's roller laps,
  scratches and rust runs, Wood051's hardwood under its grain lines and
  hand grime, and the Commons Wasser1 water quilted into a seamless tile
  under ripple arcs and dust, each graded to the old canvas's mean colour;
  the Building's steel surface is Metal016 itself at 1024 px. The pool
  room follows the same way (`photo::pool_bottom_tex`, `pool_wall_tex`,
  `pool_curb_tex`): Tiles132B's glazed aqua tiles and Tiles141's pale curb
  tiles laid 4 x 4 a repeat on the old canvases' grids, photo faces in a
  dark or warm grout bed with glaze pits, mould, algae, limescale, puddle
  stains and the "3 FT" stencil; the cardboard boxes' board
  (`textures::corrugated_kraft`, Cardboard004) carries its flute ribs,
  tape ghost, scuffs and foot grime. The doors follow the same way
  (`photo::door_veneer_tex`, `door_frame_tex`, `door_enamel_push_tex`,
  `door_enamel_pull_tex`, `door_hermetic_tex`, `door_hairline_tex`,
  `door_lift_panel_tex`, `door_interior_tex`, `door_thermo_tex`,
  `door_spray_tex`): Poly Haven's plain-sliced red oak turned up the leaf
  under the exit door's lacquer, pores and hand wear, Metal032's smooth
  steel under the steel doors' grey enamel, the frame's warm grey and the
  closer's sprayed aluminium, Metal033's under the shelter door's
  grey-green enamel and rust runs, Metal009's and Metal010's brushed grain
  under hairline stainless and the lift panels, Plastic013B under the
  interior door's paint and Plastic010 under the sign housing. The blast
  doors follow the same way (`photo::blast_field_tex`, `blast_coat_tex`,
  `blast_steel_tex`, `blast_rubber_tex`, `blast_rust_tex`): PaintedMetal013's
  chipped pale green paint under the leaf's coats, chips, hands' wear,
  edge grime, scuffs and foot rust, PaintedMetal014 under the frame's
  coat, Metal020's mottled steel graded to the old near-white map under
  the old painter's blotches, scratches and freckles, Rubber004's grain
  under the seal's dashes and blotches, and Rust010's flaking patches under
  the rusted block's; all graded to the old canvases' mean colours. The
  barricades' five surfaces follow the same way
  (`photo::barricade_board_tex`, `barricade_pallet_tex`,
  `barricade_mattress_tex`, `barricade_plywood_tex`,
  `barricade_stud_tex`): Planks021's pale pine under the 1x6 board's
  weather stains and nail heads, Wood098's knotty pine under the pallet's
  damp stains and the 2x4 stud's mill stamp and end dirt, Fabric019's
  woven cloth under the mattress ticking's damask arches, quilt lines, old
  stains and grime, and Wood088's fine straight grain under the sheathing
  plywood's long grain, cathedral arches, football patches, grey wash,
  dirt toward the floor, tide line, blotches and nails.
- **Each surface wears as one surface aging in place**
  ([`../research/wear.md`](../research/wear.md)): its base and the marks of
  the cleaner levels are the same at every grime level, and each level adds
  a kind of dirt rather than only darkness. Kept (0): its own age, the
  seams and a scuff. Aged (1): yellowed unevenly, dust along the skirting
  and in the joints, the recesses (seams, tie holes, grout, mortar) dirty
  before the faces, the first stain with the rim where its water dried.
  Dirty (2): a damp foot with a ragged tide line and a salt bloom in the
  pores, runs from a cause (a seam, a tie hole, the ceiling line) and never
  from nowhere, stains with rims and older rims inside them, mould in the
  damp. Ruined (3): a higher tide, the paint flaked off it to paler
  plaster, a spall to its aggregate, a crack, the paper torn along its
  seams, the carpet worn through to its backing, a missing ceiling tile.
  The Lobby's wallpaper (canvas, `make_wallpaper`) wears so from two streams
  of its own; its carpet, the ceiling tiles and the rooms' ten kinds are
  images made so (`build.py` `carpet_tex`, `ceiling_tex`; `wear.py`). A
  place's grime is its region's (0..3, `world::build_regions`; moss 3) and
  its light fails with it; each level's albedo is graded to the old canvas
  surface's mean, so the dirt is where dirt goes and the parts between are
  the cleaner for it, not a darker paint. `--flags grime=N` wears a whole
  level at one level, to see one place at each.
- **Each change is kept only where a blind review prefers it** (both
  orders, a fresh reviewer), with light from the light map and no lamp
  cones, and no texture read in a global shader patch without its cost
  measured.

## The work

How this was planned and done (the brief, the analysis, the plan, progress): [`../plan/ROOMS.md`](../plan/ROOMS.md).

## Sources

CC0 photographs found for the rooms (to be listed in
`assets/src/textures/sources.json` as they are used):

- ambientCG (CC0): woodchip wallpapers `Wallpaper001A`–`C`, `002A`–`C`
  (plain, peeling, mouldy), carpet `Carpet016` (beige, photo scan).
- Poly Haven (CC0): `decrepit_wallpaper`, `beige_wall_001`/`002`,
  `dirty_carpet`, `long_white_tiles`, `interior_tiles`, `worn_tile_floor`,
  `dirty_tiles`, `rounded_square_tiled_wall`, `old_linoleum_flooring_01`,
  `linoleum_brown`, `old_wooden_floor_01`, `laminate_floor_02`,
  `terrazzo_tiles`, `painted_plaster_wall`, `asbestos_sheet`.
- Wikimedia Commons (CC0): *Dropped ceiling (USSR, 1980s) (01)*, mineral
  fibre tiles in a grid, for the ceiling tiles' face.
- Not used: ambientCG's `OfficeCeiling001`–`006` (procedural, the flat CG
  look this replaces).
- How real rooms age, and what a surface should show of it:
  [`../research/wear.md`](../research/wear.md) (rising damp and its tide
  mark, efflorescence, the ring a drying leak leaves, paint and paper
  failing, a carpet's traffic lanes, where dirt collects and where it is
  rubbed away); what the four levels looked like before and after, and the
  questions asked of them:
  [`../research/playtests/visual/2026-12-26-rooms-wear.md`](../research/playtests/visual/2026-12-26-rooms-wear.md).

## What only people can tell

Whether the leaning walls make the rooms read less like a grid as you walk
through them (no reviewer could tell from still frames);
whether the narrower view feels like being there or like tunnel vision;
whether the photographed rooms still feel like the Backrooms (the uncanny
sameness) or merely like an old office;
whether a floor's ruined rooms read as rotted rather than as dim, and the
kept ones as kept rather than as new.
