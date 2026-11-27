# Photoreal references: what a photograph holds that a flat colour does not

The reference batch for the photoreal program (`../plan/STYLE.md`, R1):
what each material family of the game looks like in photographs of the
real thing, where those photographs can be had free (CC0 or public
domain unless noted), and what detail each family holds that the game's
flat colours and single-sheen materials do not. The later milestones
paint from these observations on the canvas streams; where a
photograph itself must be dropped into the pipeline (`assets/src/`,
`build.py`), that is a file for the owner to add and the note says so.

Every claim below is what the linked source shows; what could not be
verified from the sources alone is said at the end. Licences: Poly
Haven and ambientCG are CC0 (no attribution required); Picryl and
Wikimedia Commons items carry their own public-domain marks.

## Concrete

- [ambientCG's concrete library](https://ambientcg.com/list?category=Concrete)
  (CC0; e.g. [Concrete 012](https://ambientcg.com/view?id=Concrete012)):
  poured concrete photographed holds, beyond its colour, the trowel's
  passes as broad low-contrast bands, aggregate sparkle where the
  fines washed out, hairline shrinkage cracks, and the formwork's
  tie-hole circles and seam lines when cast.
- [Poly Haven's concrete sets](https://polyhaven.com/textures/concrete)
  (CC0): damp concrete darkens unevenly with blotches metres across —
  the mottle, not the colour, is what reads as real.

What the game's concrete lacks: the bays' and vaults' sides are one
canvas of formwork with no tie-holes or seams; the floors' mottle is a
single scale. R2's work: pores, trowel bands, aggregate sparkle,
tie-holes, seams, a second scale of mottle.

## Painted and rusted steel

- [Poly Haven, *Green Metal Rust*](https://polyhaven.com/a/green_metal_rust)
  (CC0): painted steel worn to rust holds rust streaks that begin at
  fasteners and run down-hill, peeling at edges, and a low sheen that
  varies with the paint's thickness.
- [Poly Haven, *Worn Corrugated Iron*](https://polyhaven.com/a/worn_corrugated_iron)
  and the 16K *Rusty Metal Sheet* (CC0): galvanization weathers to a
  bluish-grey before it rusts orange at the pits; scratches are
  brighter than the coat, not just lighter.

What the game's paint (P9's enamel) has and what it lacks: brush,
blotches, scratches, grime — but no rust runs from fasteners, no
peeling at edges, one sheen for every part. R4's work: sheen by the
thing under the coat, rust runs at the fixtures, peeling edges.

## Wood

- [Poly Haven, *Wood Planks Grey*](https://polyhaven.com/a/wood_planks_grey)
  and [*Wood Plank Wall*](https://polyhaven.com/a/wood_plank_wall)
  (CC0): weathered wood holds per-plank colour and figure (no two
  boards alike), knots with their own darker figure, raised grain
  where the soft earlywood washed out, and dirt in the seams.
- [*Weathered Peeling Timber*](https://polyhaven.com/a/weathered_peeling_timber)
  (CC0): paint on wood fails at the seams first, then peels in flakes
  with the grain under it left chalky.

What the game's boards lack: per-plank variation, knots, the saw's
marks, chalk under peeling paint. R3's work.

## Water

- Poly Haven's water sets and the caustics literature (e.g. the
  [caustics tutorial](https://polyhaven.com/) family, CC0): real pool
  water is defined by its Fresnel sheen (bright at grazing angles,
  dark when looked into), moving ripples that focus light into
  caustics on the bottom, and the reflections of every light above.
- [Picryl's public-domain night-street photographs](https://picryl.com/media/street-light-red-transportation-traffic-5525a3)
  (CC0): wet pavement mirrors lamps in vertical streaks the width of
  the lamp's bloom.

What the game's water lacks: the pool's surface is flat colour with
the lamp as a hotspot (the mirror's), no Fresnel, no moving normals.
R6's work.

## Cloth and paper

- Wikimedia Commons and Picryl hold public-domain close-ups of woven
  cloth and paper (their search, CC0 items): cloth reads by its weave's
  scale and its nap's direction; paper by cockling and fibre, not by
  colour.

The game's cloth since P9's blanket: the herringbone and the ticking
read; the sheets over furniture and the camp's smaller cloth do not.
Later milestones take these in order of how often the eye rests on
them.

## Skin

- [Wikimedia Commons' skin macro photographs](https://commons.wikimedia.org/)
  (CC0 items, e.g. *Image skin texture.jpg*): skin at the distances
  the creatures are met holds pores, creases along the lines of
  tension, and a sheen that breaks at the creases; the eyes' wetness is
  a specular dot that survives every light.

The creatures' skins (E14) hold dry matte creases painted close; what
they lack at the census distances is the pore scale and the breaking
sheen. R9's work.

## The night outside the windows

- Picryl's public-domain night streets and [StockCake's foggy-night
  sets](https://stockcake.com/) (free-to-use): night fog reads as
  layers — a glow round each lamp, its bloom halved by mist at half
  the distance, and depth in the fog (things farther are not just
  dimmer but softer); wet ground doubles every light.

What the game's outside holds: the field in fog, the streetlamp close
outside, the lamp's halo. What it lacks: depth's softness in the fog,
the road's wet doubling. R7's work.

## What could not be verified

The exact asset IDs beyond those linked (the libraries are searched,
not enumerated); whether any source's licence terms have changed since
the search; and how the caustics behave under the game's place-based
lighting — that is R6's own test to make.
