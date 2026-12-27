# The queue: Several sessions at once

Several sessions at once (`CONCURRENCY.md`), gathered on 2026-12-27:
the streams (materials, the way in, the Building, the lab) met in one
queue, one ledger, one manifest and one log, in a `Game` every stream
extends and in one checkout's index. Each step is its own commit with the
check green and pushed; nothing a player sees changes.

| # | Milestone |
|---|---|
| C1 | done (`914ab7af`): merge mechanics: `merge=union` for the append-only logs, an acceptance a file |
| C2 | done (`b18d7fa2` and the commit after it): the registries, one file an item: the ledger, the manifest, this queue, the sweep |
| C3 | done (the commit after C2's): a worktree a session with a cloned `target/`, and a commit of its own |
| C4 | done (two commits after C3's): golden sets, and the frames that play keyed by the frame |
| C5 | done: `Game` stops growing |
| C6 | done (three commits after C5's): content registers where it is made
| C7 | done: the binaries rebuild on a merge (a mergetool, not a driver) |
