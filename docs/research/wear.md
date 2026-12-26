# Wear: how real rooms age, and what a surface should show of it

Gathered on 2026-12-26 for the brief "Make rooms wear better" (the rooms'
surfaces are photographs since the materials pass of 2026-12-26;
[`../design/ROOMS.md`](../design/ROOMS.md), the work in
[`../plan/ROOMS.md`](../plan/ROOMS.md) R7); summed up in
[`SOURCES.md`](SOURCES.md) section 24. Every claim links its source; what
is the author's reading and not a source's is marked *(reading)*, and what
was taken from a search excerpt without the page read is marked
*(summary only)*.

**The brief.** The rooms' grime is four levels (0 clean, 1 aged, 2 dirty,
3 ruined; `visuals::surfaces`, `visuals::textures`), each its own texture:
ten photographed kinds (drywall, paint, concrete, brick, tile; concrete,
carpet and tile floors; slab and plaster ceilings) and the Lobby's painted
wallpaper and carpet. Read as a set, the levels are a brightness ramp: the
same marks, darker. What does wear look like in a real, badly kept room,
where does it go, what shape does each mark take, and how does it grow
from clean to ruined so that each level adds a kind of dirt and not only
more of it?

## 0. The short version

1. **Every mark has a cause, a path and a stop.** Water runs down and
   stops where it dries; dirt settles where air does not move and sticks
   where a surface is rough or recessed; hands and shoulders rub one band
   of a wall clean and darken it with oil at the same time; paint fails
   where moisture and salt come through it from behind. A mark without a
   cause (a stain that is darker at no edge, a drip that starts at the top
   of a texture with nothing above it) is what reads as a texture.
2. **Dirt is not a tint but a deposit**: concentrated where it lands,
   absent where it is rubbed or washed, so the surface's *contrast* grows
   with wear more than its mean value falls. A uniformly darker wall reads
   as dim paint; the same wall with the dirt in its foot, its seams and a
   few runs reads as a dirty wall.
3. **Water from the ground** rises by capillary action and dries at a
   height, leaving a **tide mark**: the wall darker under it, a ragged
   line of salt (**efflorescence**, white, yellow or brown) at and under
   it, and the paint and plaster blistering off just above the skirting
   where the salt crystals grow behind them.
4. **Water from above** dries at its edge: a drying drop pins its contact
   line and carries what it dissolved outward, so a leak's stain is a
   **ring** (a dark rim, a paler middle), each wetting a ring of its own,
   the older rings inside the new, with a darker trail from the leak's
   point. On a ceiling these are brown-yellow rings; in corners and along
   edges, black spots mean condensation.
5. **Carpets** wear as traffic lanes: soil driven into the pile and the
   pile crushed so it turns its light (pile reversal makes the lane
   lighter on one side and darker on the other), the seams and the edges
   dark with the dust the pile filtered, a stain a ring where a drop dried.
6. **Tile and brick** dirty in their joints first: grout and mortar are
   recessed and porous, so they go dark while the faces stay cleaner;
   limescale and rust find the wet and the iron; the lower courses take
   the rising damp.
7. **One surface, one history**: a dirtier wall is the same wall with more
   on it — its seams, tie holes and stains in the same places at every
   level, the older stains still there under the new — not a re-rolled wall
   of another mottling.

## 1. Water at the foot of a wall

- [Tim Hutton, *Rising Damp*, Building Conservation](https://www.buildingconservation.com/articles/risingdamp/risingdamp.htm):
  moisture moves up through permeable materials by capillary action and
  dissolves soluble salts on the way; "where the moisture evaporates
  through a permeable surface, these salts will be left behind and form
  deposits"; over a large surface a "harmless flour-like dusting", at
  localised defects "thick crystalline deposits"; "evaporation at the edge
  of the damp area leads to a distinctive 'tide mark' as a result of salt
  deposition"; the salt accumulations outlast the water. Damp at the foot
  of walls is increased by condensation, and lets "moulds both on the
  surface and within porous or fibrous materials, such as wallpapers or
  carpets fitted against the base of the wall" grow.
- [InterNACHI, *Efflorescence for Inspectors*](https://www.nachi.org/efflorescence.htm):
  the white chalky powder on concrete or brick is "the dissolved salts
  deposited on the surface of a porous material … visible after the
  evaporation of the water in which it was transported"; the osmotic
  pressure of the concentrating salt is enough to crack and flake the
  material (spalling); "efflorescence is almost always white, yellow or
  brown, while mold can be any color imaginable".
- [Dryvatec, *How do you fix blistering wall paint?*](https://dryvatec.com.tr/en/problems/peeling-paint-and-crumbling-plaster):
  "paint and plaster blister and fall off because they are being pushed off
  by moisture and salt coming from inside the wall"; the blistering
  "keeps recurring in the same area, usually on the lower part of the
  wall", with "white powder or sand-like grains" out of the blisters, the
  plaster "debonded at skirting level", and "a damp line or map-patterned
  staining along the base of the wall"; each repaint lets the moisture
  climb higher.
- The Station's brick already carries this in the game
  ([`../design/STYLE.md`](../design/STYLE.md), *Electrical Station*;
  `station_brick` in `assets/src/textures/build.py`; the research in
  [`facility.md`](facility.md) 7.6): the bloom from the foot to a ragged
  line 0.3–0.84 m up, dry and matte, the brick darker under it.
- [Tide marks on walls](https://quaypointplastering.co.uk/blog/tide-marks-on-walls)
  *(summary only)*: rising damp leaves marks between 0.3 and 1.2 m; higher
  marks mean penetrating damp or a leak.

*Reading.* On a wall the foot is a zone: the bottom 10–20 cm darkest
(splash, the mop's tide, dust against the skirting), above it a damp band
that fades upward, and from level 2 a ragged tide line at 0.3–0.8 m with a
faint white bloom in the pores below it; at level 3 the paint has flaked
above the line and the plaster shows. The skirting takes kicks on its face
and a dark line along its top where the dust settles.

## 2. Water from above: a leak's stain

- [Deegan, Bakajin, Dupont, Huber, Nagel, Witten, *Contact line deposits
  in an evaporating drop*, Phys. Rev. E 62, 756 (2000)](https://link.aps.org/pdf/10.1103/PhysRevE.62.756)
  ([*Capillary flow as the cause of ring stains from dried liquid drops*,
  Nature 407, 827](https://www.nature.com/articles/35035503), open copy
  [at Chicago](https://jfi.uchicago.edu/~tten/Science%20topics/Coffee.drops/Nagel.7.4.pdf)):
  "an outward flow in a drying drop of liquid is produced when the contact
  line is pinned", so the solute is carried to the edge and left there as a
  ring. A stain a leak leaves is a ring because each pooling dries at its
  pinned rim.
- [Dryvatec](https://dryvatec.com.tr/en/problems/peeling-paint-and-crumbling-plaster)
  again: on a ceiling the cause is "water from the roof, a terrace or
  bathroom above, or plumbing; yellowish ring-shaped marks are the sign";
  "black spots in corners and along edges" mean condensation.
- [InterNACHI](https://www.nachi.org/efflorescence.htm): the same salts
  on a ceiling's plaster would be the white, yellow or brown of
  efflorescence, never a colour of their own.

*Reading.* A stain on plaster has a shape: lobed, wider than tall under a
leak on a ceiling, running down a wall from a hole or a joint; its edge is
the darkest part (the rim where the last water dried), its middle paler
and yellower, older rims inside newer; a dark point or trail marks the
drip. Dripping water on a wall runs from a cause at the top (a joint, a tie
hole, a fitting, the ceiling line) and tapers downward; a run that starts
at the top edge of a texture with nothing above it has no cause, and
repeats on every tile of the wall.

## 3. Paint and paper failing

- [Dryvatec](https://dryvatec.com.tr/en/problems/peeling-paint-and-crumbling-plaster):
  the blisters are "pushed off from within" by salt crystals; they recur
  "in the same place", the blistering zone creeping higher with each coat.
- [Sherwin-Williams, *How to fix peeling paint on plaster*](https://www.sherwin-williams.com/en-us/project-center/maintenance-repair/how-to-fix-peeling-paint-plaster)
  *(summary only)*: paint on plaster peels from a chalking surface and from
  moisture; the loose paint is scraped back to sound plaster.
- [Kathy Millatt, *How to model peeling paint*](https://www.kathymillatt.co.uk/2016/09/29/how-to-model-peeling-paint)
  *(summary only)*: a miniature modeller's build-up of flakes: paint laid
  in layers, lifted at edges and around fittings, the layers under showing
  paler, the lifted edge casting its shadow.
- Wallpaper: the paste is a water-soluble layer, and the damp that moulds
  it ([Hutton](https://www.buildingconservation.com/articles/risingdamp/risingdamp.htm))
  loosens it at the seams first, where the paper's edge is; a paper that
  has come away shows the plaster grey or tan with old paste, a white
  fringe of torn fibre along its edge, and the lifted flap a soft shadow.
  The peeling and mouldy papers of ambientCG (`Wallpaper001B`–`C`) were
  tried for the Lobby and dropped because their marks repeated every half
  metre ([`../plan/ROOMS.md`](../plan/ROOMS.md) R5).

*Reading.* Paint fails from the foot and the joints upward and around
openings, in islands whose edges are thicker and darker (dirt in the crack)
with the undercoat pale and chalky inside; the ruined level shows a few of
these islands, the dirty level none. Wallpaper's seams lift in strips from
the ceiling line and the damp foot; the torn edge has its pale fringe and
shadow (as M8 did it).

## 4. Carpet

- [Why do carpet traffic lanes look dark?](https://cicarpetcleaning.com/carpet-traffic-lanes)
  *(summary only)* and [How to get dark traffic lanes out of carpet](https://bonnetpro.com/how-to-get-dark-traffic-lanes-out-of-carpet/)
  *(summary only)*: a lane is "part soil, part crushed pile"; the soil
  darkens it and answers to cleaning, the crushed fibre changes how the
  pile takes light and is permanent; the yarn flattens.
- [Shading and pile reversal in rugs and carpet](https://www.abc-oriental-rug.com/shading-and-pile-reversal.html)
  *(summary only)*, [Carpet pile crush recovery](https://www.customcarpetcenters.com/2026/10/16/carpet-pile-crush-recovery-in-high-traffic-family-rooms)
  *(summary only)*: pile laid one way by use looks lighter or darker than
  its neighbours ("watermarks"); one side of a walking lane darker, the
  other lighter.
- [Hutton](https://www.buildingconservation.com/articles/risingdamp/risingdamp.htm):
  carpets fitted against the base of a damp wall grow mould within their
  fibres.
- [Deegan et al.](https://link.aps.org/pdf/10.1103/PhysRevE.62.756): a
  drop dried into a carpet leaves its ring as on any surface.

*Reading.* A carpet's wear is in the pile's direction as much as its
colour: broad, soft-edged patches lighter and darker where the pile was
brushed and crushed, the soil darker along the seams of the tiles and the
edge of the skirting (the pile filtered the dust), a stain a ring with a
darker rim, a worn patch at the ruined level where the backing shows brown
through the pile. The Lobby's damp adds darker patches with a tide line
and, in the moss variant, the green.

## 5. Dirt and touch

- [Conservation Wiki, *Grime*](https://conservation-wiki.com/wiki/Grime)
  *(summary only)*: grime (dirt, dust and cooking grease) "has collected
  in the interstices" of an object: it gathers where a surface is broken,
  recessed or rough, and stays where nothing rubs.
- [Hutton](https://www.buildingconservation.com/articles/risingdamp/risingdamp.htm)
  again for the mould on damp paper and carpet; [InterNACHI](https://www.nachi.org/efflorescence.htm)
  for the salts that stay after the water has gone.
- The game's own rule ([`../design/STYLE.md`](../design/STYLE.md), *Wear*):
  "grime gathers near the floor"; a prop "wears by use", "more on what is
  handled … than on what hangs out of reach", its convex edges rubbed.

*Reading.* A wall has bands. The foot (to 0.3 m): damp and splash. The
band a hand, a shoulder, a chair back and a trolley reach (0.7–1.2 m):
scuffs, knocks, darker rubs where people passed, cleaner where they
leaned. Above 1.5 m: quiet, dust settling on nothing moving, the marks of
leaks from above. Recesses (seams, tie holes, grout, mortar, the top of a
skirting, around a fitting) hold dirt and darken first; the corners of a
wall, door frames and rails are rubbed and stay lighter. The game's corner
occlusion ([`../design/ROOMS.md`](../design/ROOMS.md)) already darkens the
corners; the surfaces' own wear should agree with it.

## 6. Tile, brick and concrete

- Tile: glazed faces shed water and stay clean; the grout between them is
  porous and recessed and goes dark first ([Conservation Wiki](https://conservation-wiki.com/wiki/Grime)
  *(summary only)* for dirt in the interstices; the game's own rule
  above). Limescale forms where hard water dries on the glaze; a cracked
  tile or a chipped corner shows at the ruined level. (No source was read
  for limescale; it is common knowledge of wet rooms, *(reading)*.)
- Brick: the mortar joints recessed and darkening first, the bricks each
  their own tone and each dirty in its own way; the bloom and the tide
  mark of section 1 from the foot ([Hutton](https://www.buildingconservation.com/articles/risingdamp/risingdamp.htm),
  [InterNACHI](https://www.nachi.org/efflorescence.htm); the Station's
  texture, [`../design/STYLE.md`](../design/STYLE.md)).
- Concrete: form seams and tie holes recessed; an open tie hole bleeds
  rust down its wall ([`photoreal-references.md`](photoreal-references.md),
  *Concrete*, and *Painted and rusted steel* for the rust's downhill run
  from a fastener); the pores hold the salt; a damp floor darkens the
  wall's foot; the spall where salt has flaked the skin is paler and rough
  with a dark rim ([InterNACHI](https://www.nachi.org/efflorescence.htm)).
  A floor's saw-cut joints hold dirt and a lighter fin of grout
  (`factory` in `build.py`).

## 7. What the game's surfaces had (2026-12-26)

Read on the 40 textures as a contact sheet, four grime levels side by side
(`target/scratch/wear/surfaces_sheet_0.jpg`, `_1.jpg`), before this
work:

- The levels were a brightness ramp: each darker than the last with the
  same soft blobs, and the base's mottling re-rolled at every level, so
  the four were four walls, not one aging.
- The drywall's and the paint's drips hung from the top edge of the texture
  and stopped by a third of the way down; the lower two thirds stayed
  clean at the ruined level.
- Grime fell on tiles and grout alike, on bricks and mortar alike; the
  grout never darkened first.
- The ceilings' stains were soft circles with rims (ghost stamps) and one
  pale swirl repeated at every level; the carpet tiles were darkened only;
  the floor tile hardly changed at all; the carpet floor at the ruined
  level crushed to a brown-black with its speckle gone.

The triage of the game's frames at the four levels, and what was made of
it, is in
[`playtests/visual/2026-12-26-rooms-wear.md`](playtests/visual/2026-12-26-rooms-wear.md).

## What could not be verified

How fast each mark grows (years or decades) and so which level of the game
each belongs to: the mapping of clean, aged, dirty and ruined to the marks
above is the design's; whether a hand's rub darkens or cleans a given
paint (it depends on the paint's sheen and the hand's oil: both happen);
the limescale and the wallpaper's seams, read from pictures and common
knowledge with no source linked; and how any of it reads under the game's
own light until the frames were looked at.
