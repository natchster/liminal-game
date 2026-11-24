# The work on the facility

The deeper floors of the rooms given the shape of underground plant: the
cableways, column halls, vaults and pit halls of the mid-century's
bunkers, powerhouses and mines, made from real places
([`../research/facility.md`](../research/facility.md)), as the Lobby is
office architecture with no office in it. The Lobby and the office floors
stay as they are, the Backrooms' way in. What is still open is queued in
[`MILESTONES.md`](MILESTONES.md).

## The brief (2026-11-17)

The developer: "revamp the backrooms visuals more in line with portal 2
aesthetics (the underground facilities, not the lab rooms)", and, asked
where and how far: the deeper floors ("keep the yellow Lobby and office
floors as the Backrooms' entrance; the deeper floors turn into the
facility: the Utility Halls, service tunnels and Habitable Zone become
vaults, shafts and catwalks, plus a new archetype or two"), all of it,
each milestone committed.

Read as: the mood of that game's old underground facility (vast dug
spaces of the mid-century gone to ruin; concrete and steel; catwalks over
drops; pipes; institutional paint), reached only through real places.
Nothing is taken from the game: no names, logos, signage, characters or
level layouts, nor its own inventions (its spheres, panels, test chambers,
an old facility buried under a new one, eras ordered by depth); it is a
tone reference only (`LORE.md`, *Attribution and licensing*). It serves the
canon's premise, "variety is earned by descending" (`LORE.md`, *Premise*),
and pillar 2, *familiar but wrong*: "real places, slightly off"
(`PILLARS.md`).

## The analysis (2026-11-17)

What decides a rooms floor and how it looks (a read of the code; paths in
the milestones).

**Which archetype, by depth.** `level::archgen` builds a rooms floor from
its depth (`rooms_depth`: game level 4 is depth 1). One archetype
dominates each floor (`DOMINANT_BY_LEVEL`, then `DEEP_DOMINANT` round a
cycle of eight), and the rest are mixed in by weight; the Lobby keeps
weight 2 on every deep floor (about one zone in six: the canon's "the
Lobby leaks into every level"). The floors are not strata: the office
floor (8) lies below the industrial ones (5-7).

| Game level | Depth | Dominant (its share of zones) |
|---|---|---|
| 4 | 1 | lobby (87%) |
| 5 | 2 | hall, the Habitable Zone (44%) |
| 6 | 3 | tunnels, the Utility Halls (43%) |
| 7 | 4 | electrical (41%) |
| 8 | 5 | office (43%) |
| 9-16 | 6-13 | pillars, maze, office, tunnels, hall, lobby, pool, electrical; then again |

**What an archetype is.** Its numbers live in `ARCHETYPES` (ceiling, wall
kind and thickness, pillars, materials, a panel every `light_every`
tiles) and its carver; the industrial three are tunnels (2.35-2.65 m,
thick bulging concrete), electrical (2.6-3.1 m, brick) and hall (5.4-7.6
m, concrete, a column grid, fixtures on rods).

**No height below the Building.** A rooms floor is one storey at y = 0:
no void, pit or catwalk (the Building's `Ground`, `BOX_VOID` and railings
exist only for levels 1-3, and `build_solids_leaning` drops the rooms'
walls when a floor has ground). The light map's ceilings stop at 10 m and
the rooms' far plane is 90 m. A floor hole is the one drop: step in and
you fall one level ("You fell").

**One lamp, one colour.** Every rooms zone is lit by one fluorescent
panel (`panel_geo`, warm white), its pooled spots set to one colour each
frame; ambient, hemisphere and fog are one warm yellow; the light map is
one number a tile, no channel free. No sodium or mercury lamp hangs in the
rooms; the one sodium light is the streetlamp's through a window, and its
orange on a floor is the reach of the one behind the glass.

**Surfaces.** Concrete, brick and tile are canvas painters; the
Building's photographed surfaces (formwork, factory slab, ribbed slab)
resolve in a rooms zone already. Nothing is rusted steel, grating or
painted steel (steel is flat paint: `MILESTONES.md` 16).

**The gates are blind below level 7.** `cargo xtask range` measures
levels 1-6; the goldens' only deep plain floor is 4242 L7.

**What the Works lends, and what it keeps.** Its railing, pipe runs and
the industrial placers (`placers_industrial`) can be borrowed; its dead
machinery the size of houses, its terraces, its gantries (the figure's
perches) and its ceiling "so far up its lamps look like stars" are its
own, as the Well's void and the broken lift's black are theirs.

## What the real places say

The research ([`../research/facility.md`](../research/facility.md)), as
the milestones will use it:

- **A scale ladder** for the rooms' scale (the Building keeps "too big for
  you"): shoulder-wide service corridors; cableways 2.9 m across (Titan
  II); a box tunnel 3.0 x 3.4 m (SLAC); galleries 9-11 m wide and 6.4-7 m
  high (Mittelwerk); column halls about 6 m high on a grid (Greenbrier's
  exhibit hall, a cistern, the salt mines' rooms with pillars as wide as
  their rooms).
- **The lamps of the era.** Halophosphate fluorescent (2,940-6,430 K,
  rendering 51-76), the era's and the rooms'; phosphor-coated mercury
  (3,600 K, whiter than clear mercury's green) for a tall hall's high-bay;
  caged incandescent (warm, and silent: no ballast). A tunnel's code
  minimum was 54 lux.
- **Paint and colour.** A two-tone wall dark to the hip and pale above (a
  Titan II corridor); the safety colours (ANSI Z53.1) and pipe colours
  (ANSI A13.1, BS 1710), on the things that carry them.
- **Materials and decay.** Poured concrete and shotcrete, rock bolts in a
  pattern holding mesh, bolted corrugated liner plate, steel floor plate
  and 19-W-4 bar grating; efflorescence, rust bloom and spalling, standing
  water.
- **The code's geometry** for what a body walks: railings 42 in (1.07 m)
  with a mid rail and a 4 in (10 cm) toe board, posts at most 8 ft
  apart.

## The plan

The canon's reading (a fresh `lore-keeper`, 2026-11-17, before anything
was built) made these the plan's rules:

1. **Appearance, not origin.** The deep rooms take the shape of
   underground plant. Never "dug", never a date, never what it made or
   sheltered, never what lies behind the lining; decades are never
   ordered by depth.
2. **Fluorescent stays the rooms' light**, with a high-bay only where a
   real plant needed one (a tall hall), and white (phosphor-coated
   mercury). Light keeps off the canon's colours: no green pool (the door,
   the Loop), no orange on a floor (the window, the one behind the glass),
   no red (the broken lift, the Loop); no caged lamp over a door (the
   cell). A colour is its lamp's alone and dies with it: no tint on
   surfaces. Every lamp stutters, fails and dies in its own real way.
3. **Every lit zone hums from a fixed source** (a ballast; under
   incandescent lamps only the filament's faint sing: no transformer and
   no pump, the developer's answer in F13). Silence stays the blackout's
   (a quiet lit tunnel is not the hush: whether it reads as one is a
   person's question).
4. **Drops follow the canon.** Every walkable edge over a drop is railed
   and stops a body; a step-off gap is only the floor hole (rare, one
   level down, "You fell"); nothing kills by a fall. A drop may keep its
   bottom out of sight (the developer's answer, below): a railed shaft or
   pit goes dark at a room's scale, but it is never the void (no fog
   rises from it, nothing stands across it) nor the broken lift's black
   (nothing looks back out of it, nothing breathes there). No ladder or
   stair that looks usable and is not, and none that is a way nobody
   recorded.
5. **One wrong thing a place**, never said: not real decay (stripped is
   real), not another place's rule (the Loop's, the Poolrooms', the
   Works', the Well's); the remade places keep theirs (the Utility Halls'
   bulge, the Habitable Zone's puddles with no source).
6. **Stencils are a thing's own printing**, word for word (a pipe's
   contents, a crane's load, a maker's plate of a made-up maker): no
   labels, levels or numbers, ways, EXIT, rules, dates, radiation or
   shelter signs; no arrows on walls or floors (the flat sheets' mark),
   only the arrow of a pipe's flow on its own legend (the developer's
   answer before F11), which knows nothing of the way out; no
   retroreflective stripe (her tape is the one thing a lamp brings out).
7. **Blast doors stand as they were left**: an open one is a doorway, a
   shut one keeps every barricade rule; no wheel a hand turns, nothing
   that knocks, none at a Lobby zone's edge.
8. **Nothing of the Building comes down** (the figure, the siren, the
   fog, cells, notices, storey numbers, loudspeakers, the lift cage), and
   the facility joins the deep rotation: the Maze and the Poolrooms keep
   their floors.
9. **Each remake rewrites its torn note and its `LORE.md` row** in its own
   commit (notes 31, 32 and 33: the Habitable Zone, the Utility Halls, the
   Electrical Station), and its `STYLE.md` row.

And the work:

- **Where.** The Lobby and the office floors as they are (but for a
  blast door where an office meets one of the facility's places, F10). The Habitable
  Zone and the Utility Halls take the facility's surfaces, lamps and
  dressing in their canon's shapes; the Electrical Station stays old brick
  and older wiring, its lamps and surfaces from F3 and F4. Two new
  archetypes (a vault, a pit hall) come from depth 6 (level 9) and join
  the deep rotation.
- **Surfaces from free photographs** (CC0: Poly Haven, ambientCG; the
  research lists them) through `cargo xtask assets textures`, as the
  Building's were; any CC BY photograph credited.
- **The gates first**: the range and the goldens see the deep floors
  before anything on them changes, so every change after shows.
- **Each milestone** in the `add-zone` order (canon and style, layout,
  blockout checks, the walk, lighting, dressing), ending in a blind review
  against what it replaced, the visual playtest of the levels it touched,
  the full check and the ledger; pushed, with the production build made.

## The developer's answers (2026-11-17)

Asked after F3, before going on:

- **Drops may be dark.** Of the canon's three limits on the brief (no
  coloured pools, a bottom you see, the rooms' scale), only the second is
  lifted: a railed shaft or pit may keep its bottom out of sight (rule 4
  as it stands now). Nothing falls into one; the colours and the scale
  stay the canon's.
- **The steel's wear is dressing.** F4's second attempt is not made as a
  texture: the peeling and rust at a rail's and a pipe's scale come with
  F11, laid where the forms are (joints, feet, tops) and seen from close
  cameras on real pipes.
- **A hall is lit as a hall.** A high-bay hangs in a tall hall whatever
  it is seen from; the view from an office goes to a person (the
  playtest).
- **No windows in the column hall.** The Habitable Zone's halls lose
  their window rows (F6); windows keep to offices and living quarters.
- **Height first as railed drops** (asked before F7, 2026-11-18): F7 cuts
  drops into the floors, railed all round and seen into, never walked down
  into, the floor staying one storey; floors you walk down to come after
  F14 (F15).
- **The vault's wrong thing: a draught with no opening** (asked before
  F8, 2026-11-18): the cords of its lamps and its cobwebs all lean the
  same way, toward one end of the gallery, and nothing there is open.
  Chosen over rails that run under its end walls and an arch that leans.
- **The vault's caption: THE VAULTS** (asked during F8): the reviewer's
  doubt was that it reads as a named place and that "vault" can mean a
  strongroom; kept over BARREL VAULTS and ARCHED CHAMBERS. F12 keeps it.
- **The pit hall's: wet above the water**: every tank's walls are wet a
  hand or more above its water, as if the level had just fallen, and
  nothing drains. Chosen over one level in every tank and rings spreading
  with nothing falling.
- **The pit hall's shape** (asked before F9, 2026-11-18): tanks in rows
  with the hall's floor between them and round them, a railed catwalk
  across some (chosen over tanks wall to wall, which leaves the hall
  mostly water and near the Poolrooms, and one basin); its columns rise
  out of the tanks' water to the slab, as a covered reservoir's do (over
  a clear span); named THE PIT HALLS on entry, with no number (over THE
  TANK HALLS and THE SUMPS).
- **The blast door: hinged, for people** (asked before F10, 2026-11-18): a
  steel slab about 1.2 × 2.1 m and 30 cm thick on heavy hinges in a deep
  concrete frame, its locking lugs along its edge (as Titan II's blast locks
  and the Minuteman capsule's door), fitting the rooms' one-tile doorways;
  chosen over a sliding vehicle door and both by place. **A few a floor, at
  the facility's seams**: one to three a deep floor, in openings between two
  of the facility's zones (halls, tunnels, vaults, pit halls, the Electrical
  Station); chosen over one at every vault and pit hall and a rare find.
  **Half of them shut**: as many shut (keeping every barricade rule) as open
  (swung back as they were left); chosen over mostly open and all open.
- **The blast door's floors, swing and seams** (asked during F10,
  2026-11-18): from level 5, any floor of the rooms below the Lobby (over
  from level 9 with the vaults and pit halls); an open leaf swung back as
  far as the walls let it, each at its own angle (over always square, and
  flat on a hold-open); and, since on about half the deep floors no two of
  the facility's places touch at all, a door may stand where one of them
  meets any place but the Lobby, within two tiles of where they meet (over
  between two of the facility's places only: 32 of 64 sampled floors had
  a doorway, now 62). The implementation leaves out the Poolrooms too
  (their white tile is another place's look, rule 5) and anywhere the moss
  has papered (the Lobby's look, as the halls' capitals and the tunnels'
  lining are left out there): the placement playtest could give no reason
  for a door between two papered rooms.
- **No blast door at a finished room** (asked during F10's blind review,
  2026-11-20): a fresh blind review of the final door preferred it in 8 of
  12 scenes; three of its four losses were its bare cast wall standing in
  a finished room (a carpeted, painted corridor, a papered room, read as
  "pasted in"). A door now stands only where the facility's places meet
  each other or a store, every place within two tiles of the seam bare and
  none papered: about half the deep floors get one (24 of 48 sampled,
  where the answer before had 40); chosen over a wall that takes each
  side's finish and over keeping them.
- **The facility's runs** (asked before F11, 2026-11-20): a pipe says
  what it carries in the era's scheme (ASA A13.1-1956): the pipe left in
  its primer, a band of its class's colour round it (red fire protection,
  yellow dangerous, green safe, blue protective) with its contents in
  words, by its elbows and every 25 ft (over whole pipes in their colour,
  and words alone); **with the arrow of its flow** beside the words (over
  none: truer to real pipes, though a player may follow one); new runs in
  the Habitable Zone's halls (a duct and a tray hung from the slab), the
  Electrical Station (trays and conduit) and the vaults (a pipe run along
  the springing), the pit halls bare by canon; and **runs pass through an
  empty room** as through any other, nothing else of F11's added there
  (over none in an empty room): a run there is laid bare of its legends
  and rust (the lore check: they are F11's dressing, and pillar 1 keeps
  an empty room sparse). Asked again in F11 (3), 2026-11-21: **a vault's
  run carries liquids only** (water, fuel and oil, arrows kept; over no
  arrow in a vault, and over any service), so no gas's arrow runs along a
  gallery whose hanging things lean one way, as a cause for the lean or
  toward a door (the lore check's warning); and **a vault left empty has
  its run, bare** (over none there), though a vault's run ends in its own
  end walls rather than passing through.
- **F15, the shape: sunken halls** (asked before F15, 2026-11-22): in some
  bare Habitable Zone halls from level 9, a sunken bay 1.2-2 m down,
  reached by a short concrete stair, walkable, the creatures walking it
  too, one new height on a floor at most; chosen over a whole lower
  storey under part of a floor (much larger: a second floor plan,
  lighting and the creatures' paths on two levels) and over ending the
  run at F14 (the rooms kept one height, their drops its height).
- **Props stop the body: all big props** (asked after F14's deep-floors
  playtest, 2026-11-22): the playtest's worst finding was props the eye
  walks into — a payphone vanishes when you stand at it, likewise filing
  cabinets, CRT TVs and lockers — because the body collided only with
  walls. Now furniture over knee height stops the body (chosen over wall
  props only, things fixed to a wall at head height pushing the body
  back while floor props stayed passable, and over leaving it as it
  was): a change to how every room plays — paths, hiding, the creatures'
  reach — so the rule-following bot and the creatures' paths are checked
  over it.
- **The cadence** (2026-11-18): F10 to F15 one milestone a commit, pushed
  and bundled, a fresh code review and the bench every five commits, the
  developer asked at each fork.

## Milestones

| # | Commit | What |
|---|---|---|
| F1 | `510096a` | **The research and this plan.** The real places (`../research/facility.md`, a research agent's note, every fact with its source); the code read for what decides a deep floor; the plan read against the canon by a fresh `lore-keeper`, its nine rules adopted (a premise of origin, coloured lamps, bottomless drops, decay as the wrong thing, and the Works' and the Well's things all taken out of it); Portal 2 recorded as a tone reference only. |
| F2 | `ed29ff8` | **The gates see the deep floors.** `cargo xtask range` measures levels 9 and 13 too (96 levels for 72; the shift is the deep rot the canon asks for, dark share 0.13 to 0.25 and grime 0.35 to 0.58, every purpose still inside its band); the goldens keep every purpose's view of two deep floors (`DEEP` in `xtask/src/shots.rs`): 7's level 6, the Utility Halls' floor, and 4242's level 13, a deep floor of the halls (15 views, frames looked at). Their baselines are the game as it stands, so each remake shows against them. |
| F3 | `217e7e2` | **The lamps of the era.** A panel has a kind (`Lamp`; `world::lamps`): the rooms' fluorescent tubes; in the Habitable Zone's tall bare halls an enclosed 400 W mercury high-bay (a spun-aluminium reflector 560 mm across, its prismatic glass bowl lit, a cool white), on a conduit stem; on the Utility Halls' crown a vapour-tight jar lamp (a cast canopy, a 100 mm jar, its guard: a filament's warm white), never within 1.6 m of a door the layout made (a cell's lamp). Two dossiers (`assets/src/props/high_bay/`, `bulkhead/`; 20 references, 12 free; the Day-Brite reflector of 1970 572 mm, the jar fixture's guard 106 mm), their parts (`lamps.py`), each held to its rules where the layout hangs it ("lamp"). Every kind fails on the tubes' own draws, so no floor's frame stream moved: a tube stutters, a high-bay's arc drops out and restrikes, warming up from dim, a filament dims and comes back; each pooled spot lit its lamp's colour. The playtest's question: the jar lamp obvious in its corridors; the high-bay obvious in tall concrete halls and "a warehouse lamp under a low tiled lobby ceiling" where moss had papered a hall, so it hangs only under a tall bare slab. Blind (two rounds): the jar lamp and the close high-bay preferred every time, the tubes where a hall is seen from an office (twice). The visual playtest of a hall and a tunnel: the jar's guard fought its glass (fixed). `LORE.md` and `STYLE.md` (the lamps in their places' rows, *Each lamp is its kind*). The hum stays every lamp's ballast until F13. |
| F4 | | **Folded into F11** (the developer's answer): painted and rusted steel worn at a rail's and a pipe's scale (also `MILESTONES.md` 16). Each other surface comes with the milestone that first uses it (shotcrete, its bolts and mesh, and liner plate with F5; the two-tone wall with F6; floor plate and bar grating with F7; efflorescence and rust bloom with F11). Tried once as a texture (2026-11-17): a 1 m photographed coat (Poly Haven `green_metal_rust`) on the Works' metalwork changed its frames by 0.0-0.2%, near-identical, and was not kept (`MILESTONES.md` 16 says what it taught). |
| F5 | `a2d5e30` | **The Utility Halls as a plant's service tunnels.** Sprayed concrete on their walls and crown (a photograph: ambientCG's Concrete037, CC0, quilted into 2 m and graded to the rooms' concrete, its grain a photographed detail; `world::lining::wall_mat_of`: the generator's table keeps the old game's concrete, the world draws it sprayed); a haunch rounding every corner into the crown, meeting wall and crown at a 15° crease (tangent, it flickered), springing above every door's head (so a low corridor's is small) and stopping short of a door or a window, a row of bolts along it; on the crown of each straight corridor three tiles long or more a run (`service_run`, a dossier: 20 references, 13 free; a ladder tray of cables, a pair of 4 in and 2 in pipes on trapeze hangers 2.4 m apart with their clamps and dull orange grooved couplings, or both; the pipes turning up into the crown on long-radius elbows and the cables with them), out of the jar lamps' way, a person's headroom under it, ending at a turn, a hall, a lintel, a barricade or a thing hung from the crown; none where moss has papered a corridor, no run in an empty one (`world::lining`; the parts in `lining.py`, each worn as a prop is). Torn note 32 and the `LORE.md` and `STYLE.md` rows rewritten, read by a fresh `lore-keeper` (taken: "rock bolts" said what is behind the lining, the pipes' routing made a second wrong thing, the note too long). Blind (two rounds, both orders): the remade halls preferred at all 7 cameras each time. The placement playtest: the runs "obvious" in 4 of 4 frames. The visual playtest (`2026-11-17-utility-halls.md`): the haunch's flicker, the flat paint of the runs, two coplanar faces, and (the `visual-inspector`'s) the haunch's photograph stretched round its arc and its crossing at inside corners, fixed (the haunches are meshes of their own, mapped in metres and mitred); the tour as it was before but for the far runs' thin parts shimmering. Liner plate waits for an arch (F8). |
| F6 | `e2949cc` | **The Habitable Zone as a column hall.** Its walls and columns painted two-tone (a photograph: Poly Haven's painted_plaster_wall, CC0, quilted into 4 m by 8 m and graded twice, a dark band 0.8 m high under a brushed stripe and a pale grey above; the band below her pencil's 0.9-1.1 m, the `lore-keeper`'s catch: at the hip it hid her marks), its slab bare, cast against steel forms (the painted slab's blotches "read more like sky than slab", the blind review), each free-standing column flared at its head into a drop panel (`world::halls`; laid with its own UVs, by height, as the haunches are; none where anything else stands within its panel's reach); no window rows in its halls (`NO_WINDOWS`, the developer's answer: the one behind the glass stands at another window). Torn note 31 and the `LORE.md`, `STYLE.md` and `WINDOWS.md` rows rewritten, read by a fresh `lore-keeper` (taken: the windows' canon still listing halls, an origin in "under the ground", the band's height, the note's echo of note 32's "into the ceiling"). Sheets of standing water were tried: twice the blind review read them as "a flat, opaque decal… not water" (no reflection to give them light), so not kept; its puddles stay the wet floors'. Blind (two rounds, both orders): the hall preferred 7 of 7, then 6 of 7 (the one, a close view of a sheet of water). The visual playtest (`2026-11-17-habitable-zone.md`): the tour of 4242's level 5 as it was before. |
| F7 | `882ffb7` | **Height in the rooms**, as railed drops seen into (the developer's answer; walkable lower floors are F15): pits cut into some bare halls from level 5, a floor or standing water 3.2 m below or dark (rule 4 as eased), catwalks over the lit ones that creatures cross too, railed to the code and stopping a body, the walls built as before the cut; nothing placed on one or hung at its edge; the walkable, reachable and placement gates over them (`level_sweep`). |
| F8 | `c0f2d57` | **The vault**, a new archetype (`level::archgen::vault`, `world::vaults`): one long arched chamber at a real gallery's size, 8 or 12 m across and up to 50 m long, its crown 6.4–7 m up, a segmental arch meeting its walls at a crease; bare concrete, or (six in ten) corrugated liner plate (a CC0 photograph, its ribs rescaled to 152 mm, the plates' laps and bolts drawn on); blind at both ends (the repair tunnels go through them only when nothing else joins the floor), a lower passage or two off its side. Its own table beside the old game's (`FACILITY_ARCHETYPES`: the old table, its schedule and `archgen_tables` untouched), and picked by a zone's shape, with no draw, on the floors known for the facility's places from depth 6. High-bays hang on cords down its crown, lit end to end. Its wrong thing (the developer's answer): everything that hangs in it, each lamp on its cord and the cobwebs where its arch springs, leans toward a blind end, never toward a door. Named THE VAULTS on entry, with no number (the developer's answer). |
| F9 | `38b9eb5` | **The pit hall**, a new archetype (`level::archgen::pits`, `world::pits`): on a floor known for the facility's places from depth 6 with no anomaly on it (56% of them), the largest of the Habitable Zone's halls at least 36 m across, given over to open concrete tanks 12 m across (8 where the hall leaves less) in rows, the hall's floor 4 m wide between them and round them (the developer's answer). Each tank is one of F7's drops, railed, a catwalk across half the 12 m ones; its murky water stands 1.3–2.1 m down at its own level, and one or two square columns rise out of it to the slab (the developer's answer). Beside the vault in `FACILITY_ARCHETYPES`, picked by its shape with no draw; carved open and walled round by the seams a hall has, a few doorways in each (with none it ran into the zones round it, and the blind review read the far end's lit openings as daylight windows). Its high-bays hang over its walkways (at every crossing and, where it is not rotting, 8 m apart: the rooms' grid of 3 or 6 tiles missed walkways 4 apart); never dark nor papered (the range's dark share held, 0.250 to 0.251). Its wrong thing (the developer's answer): every tank's walls and columns wet 18–42 cm above its water (darker and glossy; the water murky, not F7's near black, which swallowed the band), and nothing drains. A lore-keeper found the floor's water still reached it: no puddle, drain, leak, streak or broken window's wet is left there (`Game::clear_pits_of_water`, after the placers), no drip signature is anchored there, the wet weather's drips are silent there, and no ripple stands over a drop (they floated over F7's). The prop pool is never put in it nor in a vault. The visual playtest found the void over a low wall seen past a taller one's end (no ceiling closes a wall tile, and the bulkheads skipped every step between two walls): such a step is now closed where either wall touches open floor, on every floor (seed 7 level 5's pool hall lost a bright wedge of it). Named THE PIT HALLS on entry, with no number (the developer's answer). |
| F10 | | **The blast door** (the asset pipeline; `assets/src/props/blast_door/`, 27 references, 7 limited: `../research/doors.md` 6): a hinged personnel blast door, a welded steel shell filled with concrete, 1.2 x 2.1 x 0.3 m (the developer's answer; a Diefenbunker door's face at two tonnes and 14 in, the ДУ-I-7's leaf), on two barrel hinges between bolted blocks standing off the wall (the Diefenbunker's), six lock pins on its free edge (the Minuteman door's: one by each corner, four bunched mid-height) thrown into a steel post by two closure levers a face (the Swiss doors'; no wheel, rule 7); its face the Titan II door's pale green field crossed by weld beads inside a rim of bare steel gone dark, worn to the primer, freckled with rust, grimed toward its edges; a rubber seal set into its back; in a wall of bare concrete 60 cm deep cast across a doorway, its clear opening 1.06 x 2.0 m lined with steel (the sources' 0.85-1.0 m: the rule-following bot's walk found no way through 0.96 m for a body of the widest creature's 0.4 m) (`BlastDoor__*`, `doors.py`; `core_props::blast_door`). Where (the developer's answers): from level 5, up to three a floor, within two tiles of where one of the facility's places meets another of them or a store, never a finished room's paper, carpet or drywall nor the Poolrooms' tile, nor where the moss has papered (the placement playtest's one "no idea"), as many shut as open (20 and 17 on six seeds' levels 4-16, on 24 of 48 floors): a shut one a barricade (`Barricade`, every barricade rule, its wall cast to the lintel or the ceiling), an open one swung back between square to its wall and as far as the walls let it, a rusted block left against it, its wall and leaf stopping a body and a look (`BlastDoor::hits`, `crosses`), its doorway clear; what lay there taken away; chosen after the barricades on a stream of their own; the runs end at its wall; layout rules at "seam" (open) and "barricade" (shut). The canon's paragraph (`LORE.md`, *Blast doors*) read by a fresh `lore-keeper` (taken: papered places, "closed" for walled across, the Habitable Zone's band, "on this side", origin in the whys, the barricade list not repeated). The placement playtest, two rounds (15 and 31 frames, a fresh `placement-critic` each): obvious in every tunnel, concrete room and vault (20 of 20), "could be" a basement's or an office's shelter in brick and beside offices, the block against an open leaf "the strongest story in the set"; round 2 found a door in a dark room "lit like a signpost" (its paint two shades down and grimed). Blind (a fresh `art-critic` each, 12 cameras, both orders): with doors at any place but the Lobby, preferred 8 of 12, three of the four losses its bare wall in a finished room ("pasted in": a carpeted, painted corridor, a papered room) and one a shrine it took the place of, so the developer took those seams out (*No blast door at a finished room*); the final set preferred 10 of 12, two ties, none against. The visual playtest of four door areas (`../research/playtests/visual/2026-11-19-blast-doors.md`): the seal, the maker's plate and the rim's band too near the leaf's faces, the bare steel, rubber and rust plain, fixed; the gaps the floors had (fewer, the walls across some sightlines). The full check's own finds: her trail's mark beside an open door was hidden by its wall from the next (her mark on an open door's tile is now a sheet in its doorway; her camp never in one), and the rule-following bot found no way through a 0.96 m opening for a body of 0.4 m (27 of 32 levels; 32 of 32 at 1.06 m, the hinges' axis 14 cm beside the leaf so a leaf swung square keeps out of the doorway's line). `tests/blast_doors.rs`. |
| F11 | | **The dressing**: pipes in their colours with their own printing, cable trays, ducts, the decay; the steel's wear at a rail's and a pipe's scale (the drops' railing too, read as pristine flat paint in F7's blind review; F4, `MILESTONES.md` 16: peeling and rust blooms of 0.3-1 m at joints and feet, dust on tops; seen from close cameras); the `empty` purpose kept sparse. **(1) The marks and the rust** (this commit; the developer's answers, *The facility's runs*): each pipe of the Utility Halls' runs carries its legend in the era's scheme (ASA A13.1-1956): a band of its class's colour round the primer (red fire protection, yellow dangerous, green safe; the scheme's blue, protective, carried by none of a plant's runs; the safety colours dulled by their years), lettered on its two lower quarters (MIL-STD-101B), its contents in words and the arrow of its flow (a line and an open head at the letters' weight: never the flat sheets' heavy filled arrow), three pictures of each legend worn their own ways, 12 in and 1 1/4 in letters on the 4 in main, 8 in and 3/4 in on the 2 in line, by its elbows and every 7.6 m, nudged clear of joints and clamps (`world::steel_paint`, `Run__band`: a cylinder's UVs, so neither stretched nor seamed; 3 mm off its pipe); its paint failed where its forms meet: rust come through at couplings and clamps, 0.3-0.9 m along it, kept clear of its legends; the drops' railings rust through the top rail where it meets a post (0.3-0.7 m) and, but in the pit halls (dry floors by their canon), round many a post's foot; the runs cross empty rooms now, bare of legends and rust there. The words a plant's (chilled and condenser water, steam, diesel fuel, lube oil, fire protection water, compressed air, condensate, hydraulic oil, nitrogen, carbon dioxide; nothing to drink: the rooms' one drink is the almond water). The canon read by a fresh `lore-keeper` (taken: the pit halls' dry floors, the arrow's form, the runs bare in empty rooms, each legend's three pictures and fewer waters, the channel for a pipe's legend in `LORE.md` and `PILLARS.md` 4, the docs that still kept runs out of empty rooms). All on streams of their own, each picture from a seed of its own: the runs' geometry and every placer as before. Blind (a fresh `art-critic`, nine cameras, both orders): preferred 9 of 9 (its flags: dark flecks at the pipes' outlines, a sleeve's flakes seen edge-on, now pale; a rail joint's rust "like a stamp", now ragged). The visual playtest of two tunnels and a pit hall (`../research/playtests/visual/2026-11-20-pipe-marks.md`): nothing of its own. **(2) The halls' runs** (this commit): a new asset, `plant_run` (`assets/src/props/plant_run/`; references of the era: HABS/HAER photographs of the SAC Combat Operations Center and Nike PR-79, the Navy's duct table, a 1958 cable tray drawing), laid by `world::plant_runs` in the Habitable Zone's halls: a galvanised duct of the era, 30 x 18 in, its 7 ft 10 in sections cross-broken, slipped together and girth-braced (`Duct__section`), on an angle trapeze at each joint, and a 24 in cable tray of expanded metal beside it (`Tray__rails`, `Tray__floor`), cables in it, on strut trapezes; mid-bay between two rows of columns (a row of columns breaks any other line every three tiles), above the high-bays and 0.75 m clear of their stems, at most two a hall and none crossing or crowding another, the length of the bay into its walls, on through the next hall to its wall where the floor under it is the halls' and clear of columns, else turned up into the slab on a capped riser; through empty halls as through any other, bare of rust there; from the floor as it stands, on a stream of its own. The canon read by a fresh `lore-keeper` (taken: the brief's quote of the halls' origin, which the canon never said and rule 1 forbids, gone; empty halls' runs bare of rust; "nothing moves in the duct" cut, a second wrong thing and a hint, for "a duct is only what a hall carries"). Found on the way: a frame built left-handed (u, up, up x u) is a reflection, and its turn turned every section across its run, so the duct read as boxes laid across the bay (`turn` now refuses a left-handed frame, in `steel_paint` too); a run gone on into the next hall passed 2.3 m from a pit's edge (`tests/plant_runs.rs`). The placement question (five frames, a fresh `placement-critic`): four "obvious" ("the basement's ventilation and wiring"), one "could be", a run stopping mid-hall with its end open (now gone on to a wall where it can, and capped). Blind (a fresh `art-critic`, five cameras, both orders): preferred 5 of 5 (its doubts: a tray's end mid-hall, a lamp's cord by a tray, now 0.75 m clear). The visual playtest of two whole halls (`../research/playtests/visual/2026-11-21-hall-runs.md`): the duct's underside in one face with its trapezes' tops (they hang 3 mm under it now). **(3) The Station's walls and the vaults' springing** (this commit; the developer's answers, *The facility's runs*): along the Electrical Station's corridors under the slab (`world::station_runs`, found through the solids: a straight of one face from a switch's foot to the slab, the run's room clear of lamps, things and lintels), a 12 in ladder tray of cables on slotted-channel arms from wall to wall, one tier or two 12 in apart, and banks of two to five black-enamelled rigid conduits, 3/4 to 2 in, on the same posts 2.4 m apart (FM 5-424: black in dry rooms, supports at most 10 ft apart), a threaded coupling at each 10 ft (`Conduit__coupling`); a run goes on across the mouth of a side opening to where its wall goes on; a conduit goes into the brick of a wall across its way or, where its wall ends, into a 16 x 20 x 6 in pull box (`Station__pullBox`; the code's straight-pull rule, 8 times a 2 in conduit), a bank never taller than its box; now and then the lowest drops to an enclosed 60 A heavy-duty safety switch on the wall (`Station__switch`, 17 1/2 x 9 x 6 3/8 in), no switch in a corridor left empty and its boxes bare of rust there; none where the moss has papered it. In most vaults (four in five; `world::vault_runs`), along a wall the moss has not papered, just under the springing, a 6 in main and a 3 in line on brackets every 3 m (an arm on a post bolted up the wall), from end wall to end wall (turned up into the arch at an open end), across the mouths of its passages with no bracket there, liquids only (the developer's answer: no gas's arrow along a gallery whose hanging things lean), lettered and rusted at couplings and clamps (bare in a vault left empty: the developer's answer), its cobwebs on that side reaching down only to the pipes (their draws unchanged). The legends painted upright on both sides of every pipe, the arrow before or after the words by the flow (a band turned end for end for a reversed flow had turned its words over: the vault's blind review and placement question); a band 3.8 mm off a 6 in pipe. References: FM 5-424, the HAER cable tunnel's walls, HABS/HAER switch houses and galleries, Square D's switch tables and the pull-box rule (`plant_run/references.toml`). The canon read twice by a fresh `lore-keeper` (taken: boxes "bare of rust", never "clean"; a switch no hand moves as a blast door's levers, not a wheel it never had; the moss rule and "the runs are only what its walls carry" in the Station's row; no hung bracket in a vault; the vault's gas arrows, put to the developer). The placement question: the Station 8 of 10 obvious, then 9 of 10 after its open ends were mended (the tenth's switches "for something taken away", kept); the vault 6 of 8 (the two over a papered wall, now kept off it). Blind (fresh `art-critic`s, both orders): the Station preferred 10 of 10, the vault 8 of 8. `tests/plant_runs.rs`: 468 Station runs on 9 floors, each in its corridor by a wall; 7 vault runs, each by its wall the gallery's length; the vault's services liquids only (`steel_paint`'s test). The visual playtest of the Station's corridors and a vault (`../research/playtests/visual/2026-11-21-station-vault-runs.md`): nothing of their own but one pair on the vault's main, not reproduced. **(4) The Station's brick and the pipes' dust** (this commit): the Electrical Station's walls a photograph (`station_brick`: Poly Haven factory_brick, CC0; `world::lining::wall_mat_of`), old brick dark with grime and wear, its mortar raked, each row's light evened to its course's (where the photograph repeats a joint's shadow had come out twice as dark, a line every 1.5 m at the eye: the second blind review) and each band of two courses slid along on its own (a streak repeated every 1.5 m: the first); rising damp's white bloom (`docs/research/facility.md` 7.6: a tide mark of salts where the water dries, rarely above 1.5 m) from the foot of the walls to a ragged line wandering 0.3-0.84 m up, dry and matte, a powder in the pores and joints with the brick showing through (a full coat had read as a grey stone plinth on a pier seen head-on: the first blind review), a faint run down from a joint here and there stopping 1.15 m up, so her pencil's band stays bare (the lore check). A photographed wall falls to its photograph by the surface table alone now (`surfaces::wall`: the new one had rendered a flat cream, missing from a hand-kept list). Every lettered pipe (the Utility Halls', a vault's) carries a film of dust on its top between its legends and rust (`steel_paint::dust_tex`, a stream of its own: the vault's blind review, "pipes clean as if pasted on"); a bare run in an empty room none, its dust being F11's dressing too. The canon read by a fresh `lore-keeper` (taken: the line's height one in all three places and under the pencil, never "a hand", the pit halls' measure; no "salt" or "soot" in the canon's text, the protective salt's word and a fire's; the damp real decay, never the Station's wrong thing, dry, never wet like the pit halls' band; the research's section for rising damp). Blind (fresh `art-critic`s, fifteen zone views of two floors, both orders): preferred 15 of 15, twice. The cost, measured (seed 7, a loaded machine, each against the build before it): a floor with the facility's lettered pipes builds about 45 ms slower the first time in a run, its pictures painted then and kept (22 legends, about 1 ms each; the rust; the dust, its dots laid in a path a shade: 11 ms to under 1); the Station's search for its walls asks only the things on its floor. The visual playtest of the Station's corridors: as before. **The code review after (4)** (a fresh `code-reviewer`, F10 to (4), 2026-11-21): nothing blocking in determinism, frames, loops or caches; two faults of (1)'s rails, fixed: a rail's rust sleeve, centred on its post, stopped in the air past a rail's end (it keeps to its rail now, and clear of the rail across it at a corner), and a corner's post laid twice, by both its edges, its two rust feet in one face (laid once now); the tour of a dry drop (seed 7, level 6): its rails' flagged pairs 1 to 0, alike 26 to 20. **Tried for (5) and not kept** (2026-11-21): the Utility Halls' walls a picture of their own, the lining 4 m tall with the joint low on each wall where its invert was poured apart and lime leached through it (`docs/research/facility.md` 7.5). Blind, three rounds against the walls as they are (fresh `art-critic`s, ten cameras along the walls' foot, both orders): a crust along the joint with runs, preferred 10 of 10 (its doubts: the crust even, a skirting at a distance, the runs a comb); remade patchy and 4 m a repeat, 0 of 10 ("a ledge or skirting board", "a decal of another material": a pale line at one height reads as built, not grown); remade as blooms where it leaks with a faint seam, near-identical to the walls as they are, a tie at best. Not kept: at the tunnels' scale and light, lime at a joint reads as trim. Left for (5): straws and tie holes (straws hang: never in a vault, whose hanging things lean), the Building's metalwork (`MILESTONES.md` 16). |
| F12 | | **The deep schedule and its names**: the vault and the pit hall in the deep rotation, their names on arrival (the kind of place, never a name, a number or a rule), `LORE.md`'s table. **Done** (this commit; the developer's answers, 2026-11-21: pit-hall floors, the vaults kept inside other floors, a vault being one chamber; and not level 13, her last camp's, the lore check's catch: a floor of open water under her shoes at the bedroll would answer what the canon keeps unsaid): every other floor the deep rotation gives the halls is named for the pit halls (game levels 21, 37, 53…; `level::archgen::level_schedule`, `pits::PIT_FLOOR_FROM`), a halls floor's mix with every hall wide enough for two rows of tanks given over to them (`pits::pick`: two to five a floor and a vault, on eight seeds seven with two or more), its arrival card THE PIT HALLS (`level_title`, the archetype's own), and named for the halls should none fit; the others stay the halls' (13, 29…), and no shallower floor changes (the range's floors, 1-6, 9 and 13, none). The pit halls' lamps never rot, so these floors are lighter than their depth (the canon's, kept). A vault and a pit hall keep their names the first time you walk into one (no number of their own). `LORE.md`'s table, the Vaults' and the Pit Halls' rows. Held by `pits::tests::every_other_deep_halls_floor_is_the_pit_halls`, `level_sweep`'s `a_floor_named_for_the_pit_halls_has_them` and two of its always-run cases. The visual playtest of seed 7's level 21 whole, before (a halls floor) and after: gap views 146 to 821, all at the far plane across the open tanks' long sight lines, in the fog's colour with the columns dark against it (`--shots-at`): not a fault, but the floor's depth |
| F13 | | **The sound of the facility**: each lamp's hum from its fixture, room sounds for the new places (kept apart from the Building's), footsteps on plate and grating (pumps and drips refused, below). **(1) Steps on the catwalks** (this commit): over a drop a body stands only on its catwalk, so a step there is on steel bar grating (`floor_surface_at`: "grating"; `Soundscape::footstep`): the heel's clank, the bars' short inharmonic ring (about 520, 1330 and 2500 Hz), the span's hollow thump under it and a loose bar's rattle after, its draws the per-frame stream's (a catwalk's step draws seven where a concrete one drew three: every frame after one differs, as per-frame code may; no fixture walks a catwalk). `tests/listen.rs` `steps_sound_their_floor` (WAVs `target/listen/steps_*.wav`, a person's to hear): its 1-3 kHz 20 dB over the bed's against concrete's 12, its level within a decibel of concrete's; the loudness gate as before. (The vaults and the pit halls already have their own room, F8, F9.) **(2) Each lamp's hum its own** (this commit; the hum F3 left every lamp's ballast): the hum is voiced for the lamp it comes from (`Hum::voice`, over a second as the nearest lamp changes kind): a tube's ballast as it was; a mercury high-bay's magnetic ballast heavier and lower (its first partials up, the upper and the arc's buzz down, the buzz lower in its band, a big fitting a little louder); a filament jar lamp no ballast, only a faint sing. `tests/listen.rs` `each_lamp_hums_its_own` (WAVs `target/listen/hum_*.wav`, a person's to hear): under a tube the mix -32 dB, its low partials 36 dB over its buzz; under a high-bay -26 dB and 43 dB; under a jar lamp -37 dB, its low partials 10 dB under a tube's; every listen test (what must be heard beside a lamp heard there) and the loudness gate as before. `LORE.md`'s halls and tunnels rows. **No pumps and no new drips** (the developer's answer, 2026-11-21, over drips on the tunnels' crown and over a far pump: a running pump says the plant is alive, which the canon never says, and the pit halls are "nothing drains, nothing drips"): the facility stays still, its sound its steps, its lamps and its rooms. The canon read by a fresh `lore-keeper` (taken: the canon's sound section gives each lamp's voice, every kind at 120 Hz, "lower" said as "heavier", the jar lamp neither crackling nor swelling nor carrying the mains' 60 Hz line; the steps on grating and the facility's stillness in `LORE.md`; rule 3 and `STYLE.md`'s service tunnels; the one in the corner's hum still heard over the high-bays, `the_one_in_the_corner_hums` now in a hall too: +4.7 dB in its band, +5.3 in the tunnels; the way in's tunnel voiced a tube's whatever was heard before). |
| F14 | | **The review**: a blind review of each archetype against what it replaced, the visual playtest on three seeds of the deep floors, people's playtest, a fresh code review, the bench, the ledger. **The bench** (2026-11-21, a quiet machine, three runs recorded): every budget held, one step explained (`../engineering/PERF.md`, *F10-F13*). **The code review of F12-F13** (a fresh `code-reviewer`): two blocking, fixed: `level/archgen.rs` past its 2400 lines (F12's three steps moved into `pits.rs`: `floor_dominant`, `mix_of`, `named`) and the Loop's hum keeping the voice of the lamp heard before its door (its glue voices a tube's, as the way in's tunnel does); and four not: the grating step's draws said to be the soundscape's own (they are the per-frame stream's, now said), `FOOTSTEP_SURFACES` without it (the audio smoke plays it now), a test's doc comment on its neighbour, the hum's voice carried from one floor to the next (a tube's again at each floor's start). **The visual playtest of the deep floors** (seeds 4242, 7, 303; levels 9, 13, 21 whole; read by a fresh `visual-inspector`; `../research/playtests/visual/2026-11-21-deep-floors.md`): the gaps every one the far plane at a long view's end, never a hole; in a dark hall a flat cream slot, the background's fog taken from the light under the camera: now the darker of that and the light where the views end (`Game::light_where_views_end`; blind, two rounds: 5-2-2, then 5-0-4). Its other findings are the rooms' own, left for them: props the eye walks into (a payphone vanishes when you stand at it: the body collides only with walls, a question for the developer), walls of two finishes fighting in one plane, a blind's moiré. Left: a blind review of each archetype against what it replaced (each milestone had its own, in its row), and people's playtest. |
| F15 | | **Walkable lower floors, and furniture that stops the body** (the developer's answers, 2026-11-22). **The bays**: in some bare Habitable Zone halls from level 9, a sunken bay two or three tiles across, 1.38–1.84 m down (six to eight of the Building's risers), its sides bare concrete (`formwork`), reached by a short concrete stair — one of the bay's own rim tiles, its flight descending into the bay, its top step flush with the floor — walkable, the creatures walking it too (`world::sunken`, a module of its own as F12's was); one new height on a floor at most, planned after the pool and the drops (never over or in either) from a stream of its own, so no draw of the level moves. The rooms' ground beside their walls: `Game::ground` gives the bay's floor and its flight their heights (the Building's own machinery — `floor_y_at`, the light map's floor, `los` at each end's own 1.5 m; the drops' and the pool's floors kept finer than it, `light_floor_at`), the floor's tiles sink with the bay (`build_floors`), and placement rests what stands there on its own floor (`placement`'s `floor_at`, which was the floor at 0). The rim is closed to the body all round but the stair's mouth — nobody falls, F7's own rule — by strips thinner than a tile (`BOX_VOID`: stops a body, no look) and, below the floor the rim stands on, a second strip that stops a look (`BOX_WALL` to just under 0: from the bay you cannot see through the concrete, from above you see over it); the flight's flanks closed their whole run, for a side step onto it part-way would stand you a riser's multiples off the ground; railed as a drop is, the rail opening at the stair's mouth as a catwalk's does, its rust on the same posts; the skirt cut round it. Every search over the tile grid steps only where the grounds meet (`bfs`, `alt_path_exists`: the rim is never routed across — the stair is the way down and back — and the level repeats whatever level was built before it), and nothing is put on the stair (`is_stair_tile`: her camp, her sheets, the hiding places, the rules' things, the drips); creatures stand and walk at their floor's height (`make_creature`, the tick's y). The canon's row read against its rules (the descent's hole still the only fall; the bay's rail the Works' own; nothing moves in it). Zone views of a bay from its rim and its floor: sides, flight, rail and floor as they should be; then, lit as they are walked (the playtest's eye had found the bay a dark rectangle, its depth and its flight unreadable), their floors and flights carrying the least light that makes the way down read — the Building lights the foot of every flight, and the bays' flights had no lamp of their own (`BAY_LIGHT`, the flight's own tile one step brighter: the light map's per-tile gains, as the machines' and the exit's are) — one golden held the change and was accepted with the reason. **The furniture** (the playtest's worst finding, all big props chosen over wall props only): every prop over knee height, measured as placement left it, pushes the body back so the eye stays clear of it (`record_prop_blocks`, `hits_prop_block` in `circle_hits_wall`, its band so a thing down in a bay stops no body on the floor above; `circle_hits_arch` keeps the old query for what rests on furniture); floor clutter stays passable; her way in, one-tile passages, and the machines' and windows' own fit stay clear (the blocks held back until the rules' things are placed, then set: `build_world`'s two phases), and what the rules place never lands where furniture seals it (`tile_blocked_by_props`) — on nine of twenty reference levels the water and the batteries moved, and one battery fewer where every spot of its rule was furniture's. The sweep knows furniture's pockets as it knows a barricade's (`level_sweep`, a shrunk seed kept in its regressions), the usable test judges walls by the architecture alone, and the tour's planted hole hides architecture only (a prop against the wall was the smallest thing before it). `tests/sunken.rs` (five: the heights the bay's own, the stair the only way down, the rim never crossed by a body, the flight walked by steps not cliffs, the bay repeating). **The ways kept clear** (the review's own finds, fixed): the first passage rule dropped every prop on a one-tile way — a payphone on a corridor's wall stopped nothing (the tour's clips went on finding it); now a block stands nowhere in or beside a passage's tile (a doorway's mouth, both sides), and what crosses a passage tile leaves a body its metre and a fifth of way, taken from the widest first; and the pruning's order is a sorted list, not a hash's. The fixtures re-recorded (`regen-fixtures`: ten reference levels and the world-build fixtures; forty-nine goldens and four look anchors accepted with the reasons — the Station's photographed brick had waited since F11 (4), the creatures' remade bodies with them) and the whole fast check green. The code review of F14–F15 (the reviewer's brief, by the agent that wrote it — a person's reviewer still wanted): its finds were the hash-ordered pruning and the dead passage rule, both fixed. Left: the blind review of bays against floors without them (a fresh reviewer, not their author), people's playtest, the bench. |
