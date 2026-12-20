# The cars' issues — the all-sides assessment (W18, for review)

Assessed from the shipped `.bin` files (the ground truth, not the
modeller's Blender scene) by the `assess-asset` skill:
`assets/src/jahamun/assess_cars.py` parses each file, audits every
part's bounds, and renders a nine-view sheet (three elevations x three
angles) of exactly what the game loads. The sheets:
`target/cartt/{sedan,suv,taxi}_sheet.png`. The cars are **unchanged**
— this is the list of what stands between the models and the cars they
mean to be, for review before any fix.

## The mechanical audit's findings (the numbers, before any eye)

1. **All four wheels sit at the origin, inside the body.** Every tyre
   and rim in all three files has bounds `x[0.12,0.12] y[0.34,0.34]
   z[0.34,0.34]` — a single cluster at the car's centre, not four
   wheels at the corners (`z ±1.4`). The `bake` in `cars.py` exports
   each wheel's local vertices without applying the object's
   `matrix_world`, so the placement at `(±(W-0.10), wy, 0.345)` is
   lost. The car rides on its belly; the wheels' rims and spokes
   (modelled, 1,440 + 180 tris a corner) are never seen.
2. **The drawn widths had drifted** (fixed once already, recorded
   here as the class of fault): the subsurf shrinks or bloats the cage
   by a sixth — the audit, not the eye, is what says the sedan lands at
   1.82 m across and the SUV at 2.02.

## The nine-view reads (the three sheets agree)

3. **No wheel arches cut.** The wells the booleans cut are hidden by
   the wheels' absence and read as a flat pan; from above and the
   quarters no wheel shows at all — "no arches, no track readable",
   "the model would rest on its belly".
4. **The glass is an inset band, not flush glazing.** The glasshouse
   cage sits in a recess with a lip and a seam around it — "an inset
   canopy strip glued into a cutout" — no windshield rake, no pillars,
   no side windows as separate panes; from above it collapses to a
   thin sliver.
5. **Both ends are blank.** The nose "a featureless slab: no grille,
   headlights, or bumper break" (the lamps the game adds are not part
   of the model); the rear "a blank slab — no taillights, bumper,
   exhaust, or plate area". Front and rear are interchangeable from
   most angles.
6. **The proportions are off.** "Extreme front overhang, the hood
   enormously long, the cabin shoved aft"; "massive rear overhang —
   the trunk slab longer than the cabin itself"; the plan view "pinches
   to a peanut between the axles" (the flares wider than the cabin, the
   waist drawn in too far); the SUV "far too wide and low for its
   length — reads as a hovercraft".
7. **No shutlines, doors, handles, mirrors or sills.** The creased
   shutlines (the export's `crease_edge` pass) read as "soft, melted
   creases" — unsupported edges before subdivision; no door boundaries,
   no handles, no mirrors (the hand-added mirror boxes were removed in
   W17 for reading as debris), no sill detail.
8. **Lumpy, melted surfaces.** "A sagging, warped clay look — wavy
   fenders, drooping hood and roof lines, no crisp creases or panel
   breaks" — the cage's stations are too few (10) for the Catmull-Clark
   level 2 to hold a panel; the roofline reads creased/faceted.
9. **Artifacts.** A stray triangular polygon protrudes at the cabin's
   rear edge (all three kinds); a thin spike near the rear of the
   SUV's roofline; "suspiciously dark flat faces" hinting at normals
   flipped on some triangles (the export's `normals_make_consistent`
   runs, but the shade banding suggests some remain).
10. **The wheels, once placed, are undersized and narrow-tracked** —
    0.69 m tall against a 1.44 m roof on a 4.95 m body (realistic), but
    the sheet's read says "the wheels look undersized", and at
    `±(W-0.10)` inboard of the flares they would sit narrow of the
    arches.

## The fix order, for whoever takes it

First the mechanical (the audit's own): bake the transforms so the four
wheels stand at their corners — one line in `cars.py`'s `bake`, and the
model changes more than every other fix together. Then the glass flush
with the body, the ends sculpted (the bumper, the lamps' massing, the
plate), the arches cut to show the wheels, the proportions (the
overhangs, the waist), the crisp shutlines with supporting loops, and
the artifacts last. Every fix re-assessed from all sides before any
scene sees it.

The skills are already fixed to catch this class: `assess-asset` (new)
reads the shipped file, audits the parts, and renders the sheet;
`make-asset` bakes the transforms and audits the bounds as step 5's own
gates; `triage-shot` now says when to stop triaging a dark scene and
take the asset out of it.
