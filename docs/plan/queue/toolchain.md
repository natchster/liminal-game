# The queue: The toolchain made current

The toolchain made current, queued on 2026-11-14 before the replays: the
compiler pinned, the edition and the dependencies moved, the code written
as the current language writes it. Nothing a player sees or hears changes
(each step held to the goldens, the placers' fingerprints, the reference
levels and the bench, or what moved explained).

| # | Milestone |
|---|---|
| T1 | **Rust 1.100**, pinned (`rust-toolchain.toml`, `rust-version`, CI); the compiler's and clippy's new findings fixed |
| T2 | **Edition 2024**: resolver 3, rustfmt's 2024 style, the drop-order changes read one by one |
| T3 | **The dependencies**: the compatible updates; cpal 0.18, png 0.18, miniz_oxide 0.9, base64 0.23; proptest no longer held back |
| T4 | **The current language**: let chains, `is_none_or`, `#[expect]`, std in place of hand-made helpers; no draw moved |

## Done

| # | Commit | Notes |
|---|---|---|
| T1 | `ab053be` | Rust 1.100.0, pinned (`rust-toolchain.toml`, `rust-version`, CI; `DEVELOPMENT.md` says how to move it). 1.100's findings fixed (112 from clippy, none from the compiler): `as_chunks` for constant chunks, `is_multiple_of`, `sort_by_key` with `Reverse`, two `unwrap`s after `is_some` as `if let`; two unused workspace dependencies gone; every crate inherits the MIT licence. Nothing moved: the full check passed as it was (the placers' fingerprints, the reference levels, the goldens, the range), so 1.100 names every painter as 1.85 did; the bench within budget, a run recorded, draw calls and triangles identical |
| T2 | `6be102a` | Edition 2024, resolver 3, rustfmt's 2024 style (`rustfmt.toml`). `cargo fix --edition` first, on 2021: the `extern "C"` blocks `unsafe extern`, `std::env::set_var` (xtask, before any thread starts) in an `unsafe` block with its reason. The 29 places where a tail expression's temporaries now drop before the block's locals were read one by one: each is a scene node (`Rc`), a `RefCell` borrow, a queued timeout's closure or a Metal texture's release, none a guard over a stream or the game's state. Clippy's let chains (34 nested `if let`s collapsed). Nothing moved: the full check's tests, goldens and range pass as they were. Its bench flags seed 4242's levels 2 and 3 (update p99 0.80 → 1.3 ms), a step that began with the run recorded after T1 (`295928f+`, taken right after a full check, under load); measured apart in the next commit |
| T3 | `fe99ad0` | The dependencies current: cpal 0.15 → 0.18 (the sample rate a plain `u32`, the stream's config by value; on macOS the default config is the device's own stream format, so opening it changes no other app's rate: checked live, a context opened on this Mac's output, its clock running, the device at 48 kHz before and after; its macOS backend is `objc2-core-audio` now, so `bindgen` and `clang-sys` leave the build), png 0.17 → 0.18 (a buffered reader, `output_buffer_size` an `Option`), miniz_oxide 0.9, base64 0.23, proptest 1.12 (no longer held back for 1.85), and `cargo update` for the rest (48 packages, ebur128 0.1.11 among them). The full check passed as it was, the loudness gate too; the bench too, its step of T1–T2 measured apart and explained (`PERF.md`, *Steps explained*: the old and new compiler on the same code, benched in turn, 1.100 the faster; a run recorded on a quiet machine) |
| T4 | `c07ef53` | The current language. Every lint silenced in the code says why: the 42 `#[allow]`s became 14 `#[expect(lint, reason)]` (and `#[allow(…, reason)]` in the test helpers several test binaries share, where the lint holds in some only); 28 went: 7 item-level copies of a crate's own, 19 lints the workspace already allows (`too_many_arguments`, `type_complexity`, the tables' `excessive_precision`…), and 8 that silenced nothing any more (the Loop's and the Stairwell's all-caps names are camel case to rustc; names and fields since renamed or read). Clippy's current forms applied by its fixes (no draw or painter moved): names inline in 463 format strings, 158 `map(…).unwrap_or(…)` as `map_or` / `is_some_and` / `is_none_or`, `copied` for `Copy` values, nested or-patterns, `let … else`. The workspace lints now hold these (`allow_attributes_without_reason`, `manual_let_else`, `uninlined_format_args`, `cloned_instead_of_copied`, `unnested_or_patterns`; `DEVELOPMENT.md`, *Lints*). The full check passed as it was |
