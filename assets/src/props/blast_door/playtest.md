# blast_door: why could this be here?

What the playtesters answered (`cargo xtask asset sheet blast_door`, a fresh
`placement-critic` a round, seeing only the frames; people's sessions,
`docs/research/PLAYTEST.md`), beside the brief's story, and the rules each
difference became.

## The brief's story

Where one of the deep places that look like a plant (the Habitable Zone's
halls, the Utility Halls, the Electrical Station, the Vaults, the Pit
Halls) meets another place, a doorway is walled across with concrete and a
blast door hangs in it, as one would in a real plant: left standing open,
or shut the last time someone went through.

## What they answered

**Round 1** (2026-11-18; 15 frames, seeds 4242, 77, 303 and 7, levels 6,
7, 9, 12 and 13; every frame an open door: the census framed a prop from
where it could see its middle, which a shut one's own slab hides):

| Where | Obvious | Could be | No idea |
|---|---|---|---|
| a tunnel, a concrete room, a vault | 7 | 0 | 0 |
| a brick passage (the Electrical Station) | 0 | 3 | 0 |
| beside an office's or a home's wallpaper and carpet | 0 | 4 | 1 |

In concrete it reads at once: "a shelter at the end of the service
tunnel, and whoever used it last wedged the door with a brick"; "a
bunker's inner room, and the blast door is the way into the next
chamber". In brick, "a basement passage that ends at the building's
shelter door". Beside an office, "maybe a strongroom or shelter at the
end of the office corridor, but the concrete looks pasted onto an
ordinary hall". No reason at all for one "set into the side of an
ordinary hall, opening into another ordinary room": its place of the
facility was one the moss had papered, the Lobby's look on both sides.
The block left against an open leaf read every time as a person's
("someone wedged the door so it would not shut behind them").

**Round 2** (2026-11-19; 31 frames, each door of the same seeds and levels
once, from its leaf's side; 16 shut, 15 open; after round 1's rules):

| Where | Obvious | Could be | No idea |
|---|---|---|---|
| a tunnel, a concrete room, a vault | 13 | 0 | 0 |
| a brick passage (the Electrical Station) | 0 | 10 | 0 |
| beside an office's or a home's rooms | 0 | 7 | 1 |

Shut, it reads as sealed: "the tunnel leads to the shelter; whoever went in
sealed it behind them"; "a concrete antechamber before a sealed shelter".
Open, the block against it is "the strongest story in the set: someone
propped it open so it wouldn't shut behind them". In brick, "a basement
shelter door"; beside offices, "the offices kept a strongroom or shelter
down here" (could be, "a stretch"). No reason for one "between two
ordinary carpeted office halls". And in the darkest rooms "the door is lit
more brightly than anything near it. It reads a little like a signpost".

## The differences, and the rules

- **A papered place is no seam of the facility's** (round 1's "no idea"):
  a doorway takes one only where the facility's place in it keeps its own
  look, and never where the moss has papered the doorway itself
  (`blast_doorway`; `where_blast_doors_stand` holds it).
- **The shut ones framed** (the sheet saw none): the census frames a blast
  door from 3.6 m along the way on each side, as a barricade
  (`census_shots`).
- **Beside an office** a door "could be" a strongroom's or a shelter's:
  kept at first, the developer's answer (any place but the Lobby); a blind
  review then found its bare wall "pasted in" in a finished room (three of
  its four losses), and the developer's next answer took every seam with a
  finished room out (`docs/plan/FACILITY.md`, *No blast door at a finished
  room*).
- **Lit like a signpost in a dark room** (round 2): its paint is two shades
  down and grimed toward its edges (the light is the room's: the light map
  is a tile's, the door's and its wall's alike; its pale paint was the
  palest thing there). Whether it still reads so is a person's question
  (`docs/research/playtests/visual/2026-11-19-blast-doors.md`).
- **Between two ordinary halls** (round 2's one "no idea", a Habitable
  Zone hall with an office's carpet beside another): gone with the
  finished rooms' seams.
