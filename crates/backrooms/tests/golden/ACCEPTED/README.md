# Accepted goldens

Every change to a golden frame or a look anchor, one file an acceptance,
named by the day and the moment (`YYYY-MM-DD-HHMMSS.md`; the entries before
this was a folder are split by their day and their order that day). Written
by `cargo xtask shots --accept / --accept-look`; each file is the bullet the
log kept, the reason the author's. A file is never edited and nothing is
appended to another's: the folder is the log, oldest first by name
(`docs/plan/CONCURRENCY.md`, C1). Since the golden sets (C4) each set has
its own `ACCEPTED/`; this one holds the acceptances before them and is
written to no more.
