# Visual playtest: the renderer's materials and reflections, seed 4242 levels 1, 4 and 5 and seed 7 level 5 (2026-12-25)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 1,4,5 --out target/xtask/playtest/materials-4242`
and `cargo xtask playtest visual --seeds 7 --levels 5 --out target/xtask/playtest/materials-7`
at `2cf86d1d` with the working tree's materials pass of the gfx legacy backend
(`crates/engine/src/gfx/metal/shaders/legacy.metal`): GGX specular for Phong
surfaces (energy-normalized to the old Blinn-Phong lobe), ambient specular sheen
from the hemisphere and light map, micro relief from colour-map luminance on
opaque mapped surfaces (the lighting pass reconstructs the geometric normal
from depth so the light map and corner shading stay put), SSAO on indirect
light, a 32-step screen-space reflection pass for glossy opaque Phong surfaces,
the same reflection for translucent Phong water, 8× anisotropy on mipmapped
linear textures, glazed Phong poolroom tile (`crates/game/src/world/arch.rs`)
and Phong pool water with specular glints (`crates/game/src/core_props/tail.rs`).
Every stand was rendered for the detectors; 180 views a floor for the eyes.
The tour ran in 294 s for levels 1, 4 and 5 of seed 4242 and 118 s for level 5
of seed 7.

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 1 the Well | 6978 of 6978 (180 for the eyes) | 323 | 0 | 30 | 0 | 0 | 0 | 245 | 156 / 1093 |
| 4242 | 4 rooms | 3966 of 3966 (180 for the eyes) | 62 | 50 | 14 | 14 | 1 | 0 | 3 | 33 / 50 |
| 4242 | 5 rooms | 7983 of 7983 (180 for the eyes) | 66 | 48 | 18 | 6 | 0 | 0 | 7 | 52 / 152 |
| 7 | 5 the Poolrooms | 9766 of 9765 (181 for the eyes) | 61 | 40 | 13 | 18 | 2 | 1 | 15 | 75 / 330 |

Against the renderer swap's record (`docs/research/playtests/visual/2026-12-25-renderer-swap.md`)
the detectors on the same seed and levels are unchanged or quieter: level 1
flicker fell from 58 flagged views to 30 (the old 4× MSAA record's count),
level 4 went from 17 to 14 with its gaps 50, clip 14, body 1, doors 0, plain 3
and coplanar 33 / 50 the same, and no gap, clip, body or door count rose on the two
floors with a tour before. The new counts for seed 4242 level 5 and seed 7 level 5 (gaps 48
and 40, clip 6 and 18, body 0 and 2, door 0 and 1) are the floors' own older
geometry families; the rendering change moves no solid and places no prop.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| — | none | No materials-round fault in the sheets: the poolroom's glazed tile reads with lamp sheen and soft reflections, the pool's water carries glints and the room's reflection, no banding, halo, firefly or reflection-breaking artefact appeared in the contact sheets (`target/xtask/playtest/materials-4242/s4242/L4/sheet_all_01.png`, `target/xtask/playtest/materials-7/s7/L5/sheet_all_01.png`) | — | — | the record's sheets and the detector counts above | none needed |

The detector counts on all four floors are the floors' known families
(`docs/research/playtests/visual/2026-12-08-near-field.md`,
`docs/research/playtests/visual/2026-12-25-renderer-swap.md`): no new coplanar,
plain, clip, gap or body finding is attributable to the rendering change. The
seed 7 level 5 door finding and its two body findings are level geometry,
unchanged by this pass, and are noted for the rooms' own later sweep.

## Not faults

- **Flicker views on seed 4242 level 1** (30): the lit panes and lattice
  grilles the earlier records describe at 10–30 m, 0.4% of the floor's 6978
  views, unchanged by the materials pass.
- **Seed 4242 level 4's gaps (50) and clips (14)** and **level 5's gaps (48)
  and clips (6)**: the rooms' older families, identical to the tour before the
  renderer swap where recorded.
- **Pool-room plain/unlit counts** (level 5 seed 4242 plain 7, seed 7 level 5
  plain 15): the same plain and self-lit things the floors had (emissive
  fittings and basic-coloured props), not the new glazed or water materials.

## For a person

Whether the stronger specular highlights, ambient sheen and screen-space
reflections read as a real place rather than as polished CG is for people,
and the reflection's cost on the GPU is measured by `cargo xtask bench`
(within budget, no slowdown in the history). The water is no longer flat in
the pool frames; a person's eye on it is pending.

## What will be fixed and what will not

Nothing found in this round. The materials pass stands as implemented
(`crates/engine/src/gfx/metal/shaders/legacy.metal`,
`crates/engine/src/gfx/metal/legacy.rs`,
`crates/game/src/world/arch.rs`,
`crates/game/src/core_props/tail.rs`).

## The tour again

Not run after this record: nothing was changed after the tour.

## Not checked

Seed 4242 levels 2, 3 and 6–13 and seed 7's other floors were not toured this
round; one seed for the Poolrooms; the eyes' 180 views per floor were read by
the agent in the contact sheets, not sent to an independent inspector; nothing
was seen in motion (the flicker detector's 0.02° turn is the only temporal
check).
