# Performance

Grade: **B** (held by gates, not yet confirmed by people). The grades' meanings and the history of
their moves are in [`../QUALITY.md`](../QUALITY.md); a grade moves only with an
entry there saying why. The drift sweep writes nothing here: the evidence and
what is open are the session's and people's, this file the subsystem's own
(`docs/plan/CONCURRENCY.md`, C2).

## Evidence

`cargo xtask bench`: budgets in `PERF.md` (build ≤ 600 ms, first frame ≤ 100 ms, update p99 ≤ 4 ms, GPU p99 ≤ 6 ms at 1280×800, draw calls ≤ 2,000, triangles ≤ 2.5 M); history with change-point detection; GPU p99 1.4–2.9 ms today; the creature pack (two of every roaming kind hunting you) timed beside the levels, with its own budgets and history (`perf/creatures.csv`)

## Open

One run on record (change points need eight); the Showroom is 7× the triangles of a maze level
