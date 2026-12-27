# The content ledger

Every content family, one file an entry: `<kind>/<name>.json` under this
folder by its id (`creature/hound`, `props/domestic`, `purpose/empty`,
`cutscene/way_in`), holding its checks, its notes, its `passes` and
`last_checked` (written by `cargo xtask drift`) and its
`last_human_review` (written by people). A session picks one entry, works on
it, and leaves the evidence in its file, so two sessions never edit one
ledger (`docs/plan/CONCURRENCY.md`, C2).

`checks` name gates: `shots:NAME` (a golden in
`crates/backrooms/tests/golden/`), `style:PURPOSE` (a band in
`docs/design/STYLE.md`), `test:CRATE/FILE` (an integration test file),
`lint:placer-smoke` (the placer crates' smoke tests). `tests/structure.rs`
keeps the ledger in step with the code: the code has no content the ledger
lacks, and the ledger names no check that does not exist.
