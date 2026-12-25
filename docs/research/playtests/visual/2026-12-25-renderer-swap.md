# Visual playtest: the renderer swap, seed 4242 levels 1 and 4 (2026-12-25)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 1 --out target/xtask/playtest/renderer-fxaa-l1`
and `cargo xtask playtest visual --seeds 4242 --levels 4 --out target/xtask/playtest/renderer-fxaa-l4`
at `44aefee0` with the working tree's renderer swap (`engine::render` now draws
through `engine::gfx`'s `FrameStyle::Legacy`: single-sample deferred pipeline,
tile-clustered opaque lighting, per-draw nearest-96 light lists in the forward
pass, and a light FXAA edge resolve in the composite pass). Every stand was
rendered for the detectors; 180 views a floor for the eyes in each report.
The tour ran in 133 s (level 1) and 41 s (level 4).

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 1 the Well | 6978 of 6978 (180 for the eyes) | 323 | 0 | 58 | 0 | 0 | 0 | 245 | 156 / 1093 |
| 4242 | 4 rooms | 3966 of 3966 (180 for the eyes) | 62 | 50 | 17 | 14 | 1 | 0 | 3 | 33 / 50 |

Against the earlier records on the old 4× MSAA renderer: level 1
(`2026-12-13-building-mcode.md`) had gaps 0, flicker 30, clip 0, body 0,
doors 0, plain 245, coplanar 156 / 1093; level 4 (`2026-12-08-near-field.md`)
had gaps 50, flicker 13, clip 14, body 1, doors 0, plain 3, coplanar 33 / 51.
Every detector count but flicker is the same (level 4 background moved 61 to
62 with the same gap count); the first single-sample run before FXAA had level
1 flicker at 254 views, and FXAA brought it to 58.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| F1 | flicker (residual edge aliasing) | Hard, small high-contrast edges still change by more than the flicker threshold on a 0.02° turn at a few more stands than the old 4× MSAA did: level 1 went from 30 to 58 flagged views, level 4 from 13–14 to 17. Level 1's largest is a distant lit window edge on the facade at `L1_0557_left` (54 px; mask `s4242/L1/L1_0557_left_flicker.png`), the same pane/grille family the old record flagged; the 58 views are 0.8% of the floor's 6978 | `L1_0557_left:-18.0000,-10.3800,3.6400,-1.91986,0.00000`, `L1_0578_at:10.0000,-7.3800,3.6400,-3.14159,0.00000`, `L4_0202_down:30.3600,1.6200,-38.8000,1.57080,-0.95993` | 1 | the detector, me (mask and look of `L1_0557_left`); a still cannot show the in-motion sparkle | accepted: the single-sampled deferred pipeline plus FXAA; not a geometry, light or surface regression |

No gaps, clip, body or door findings on level 1; level 4's gaps, clip, body
and plain counts are its older known families, unchanged in number. No new
coplanar or plain findings.

## Not faults

- **Level 4's gaps and clips** (50 and 14): the rooms' older families
  (`2026-12-08-near-field.md` has 50 and 14 on the same seed), not touched by
  the renderer swap.
- **Level 1's remaining flicker views**: the panes and lattice grilles the
  old record already described as hard edges at 10–30 m, plus the extra
  subpixel edges above; no z-fighting or gap was found by the tour.

## For a person

None new on this scope. Whether the extra subpixel edge flicker is worth
spending GPU time on (a multisampled G-buffer or supersampling, which would
raise the tunnel's 4.4 ms GPU p50 toward or past its 8 ms budget) is the
maintainer's call if 4× MSAA parity is wanted.

## What will be fixed and what will not

F1 is not fixed further: the renderer's GPU cost with FXAA stays inside every
`cargo xtask bench` budget (tunnel p50 4.4 ms of 8, p99 5.9 ms of 14; levels
unchanged within 0.1 ms). The FXAA derive, `legacyFxaa` in
`crates/engine/src/gfx/metal/shaders/legacy.metal`, is the documented
approximation for the removed 4× MSAA (see
`docs/engineering/ARCHITECTURE.md`, *Rendering*).

## The tour again

Not run after this record: nothing was changed after the FXAA tour.

## Not checked

Levels 2, 3 and 5–13 and the way in were not toured; one seed; the eyes' 180
views were not sent to an inspector; nothing was seen in motion (the
flicker detector's 0.02° turn is the only temporal check).
