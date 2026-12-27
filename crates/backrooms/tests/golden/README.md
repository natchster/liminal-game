# Golden frames

One folder a set, a set a subsystem, each holding its frames, its own
`shots.json` (the machine they bind to, their sizes), `look.json` (their
anchors) and `ACCEPTED/` (one file an acceptance, `cargo xtask shots --accept`
writing there): a session that changes one thing re-records and logs in its
own set, never beside another's (`docs/plan/CONCURRENCY.md`, C4).
`cargo xtask shots` renders and compares every set; `--accept NAME` finds the
set the name belongs to.

| Set | Holds |
|---|---|
| `building/` | the Building's floors (levels 1–3): spawn and zone views |
| `rooms/` | the rooms' floors (the Lobby, the facility, the deep floors): spawn and zone views |
| `creatures/` | each creature at 2, 4 and 8 m, the one behind the glass, and their death scenes |
| `anomalies/` | the anomalies' figures: the staff, the shadows, the Loop's seated man |
| `cutscenes/` | the cutscenes at a time of their clocks |
| `way_in/` | the way in's screens: the changed door, her note |

`ACCEPTED/` at this level is the log of what was accepted before the sets
were made: kept as it was, never written to again.
