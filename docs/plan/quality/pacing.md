# Pacing

Grade: **B** (held by gates, not yet confirmed by people). The grades' meanings and the history of
their moves are in [`../QUALITY.md`](../QUALITY.md); a grade moves only with an
entry there saying why. The drift sweep writes nothing here: the evidence and
what is open are the session's and people's, this file the subsystem's own
(`docs/plan/CONCURRENCY.md`, C2).

## Evidence

`pacing.rs`: first build under 150 s, calms ≤ 95 s, reliefs ≤ 50 s, ≥ 4 peaks; deaths per peak about 0.11 for a cautious bot. The Building's floors (G2, G6): the first siren 48–76 s into a floor, a 21 s siren, the fog up 20–40 s, quiets of 38–55 s; a floor crossed in 68–123 s of walking meets a siren on 11 of 12 floors, sealed within 7.9 s of the warning, no death. Personas (`personas.rs`): bots that ignore the creatures die in 6 of 9 runs; 20% of the stalker's signs lead to a chase within 20 s; peaks ≤ 60 s, reliefs ≥ 8 s; E16: a called build-up fits the door route and distant signs alternate footsteps with the creature's own sound, driven on a real floor and read back from the director's log; three pacing runs, 12 peaks and no deaths (10 before); three whole runs live, peaks on 12 of 27 creature-active floors, no deaths

## Open

Whether the called build-up feels fair or scripted, and whether fast players meet enough, is for people; no human data
