//! Every prop placer, in one list.
//!
//! The placers live in the crates beside this one (`crates/placers/*/`),
//! each registering its own by name; the game and every test that builds a
//! level register them all here, through [`register_all`]. A level runs its
//! placers by name (`Game::placer_fn`), so the order of this list changes
//! nothing. `tests/fingerprints.rs` records what each placer makes, so code
//! moved between these crates is held to making the same things.
use game::base::state::PlacerFn;

/// The game's two placer tables as the theme crates declare them, for
/// `cargo xtask placers write` and `tests/structure.rs`: `THEMED_ORDER` (the
/// `themed` passes, by their keys) and `PLACER_THEME` (every placer once, by
/// name, with the theme whose crate registers it). A key is one placer's
/// alone, a name one theme's; a panic says which is not.
pub fn run_tables() -> (Vec<&'static str>, Vec<(&'static str, &'static str)>) {
    let themes: [(&str, &[(u32, &str)]); 10] = [
        ("bathroom", placers_bathroom::RUN),
        ("core", placers_core::RUN),
        ("domestic", placers_domestic::RUN),
        ("industrial", placers_industrial::RUN),
        ("nature", placers_nature::RUN),
        ("occult", placers_occult::RUN),
        ("office", placers_office::RUN),
        ("party", placers_party::RUN),
        ("toys", placers_toys::RUN),
        ("victorian", placers_victorian::RUN),
    ];
    let mut runs: Vec<(u32, &str, &str)> = vec![];
    for (theme, run) in themes {
        for (key, name) in run {
            runs.push((*key, *name, theme));
        }
    }
    runs.sort_by_key(|(key, _, _)| *key);
    assert!(
        runs.windows(2).all(|w| w[0].0 != w[1].0),
        "two placers share a RUN key: {:?}",
        runs.windows(2).filter(|w| w[0].0 == w[1].0).collect::<Vec<_>>()
    );
    let mut names: Vec<(&str, &str)> = runs.iter().map(|(_, name, theme)| (*name, *theme)).collect();
    names.sort_by_key(|(name, _)| *name);
    names.dedup_by_key(|(name, _)| *name);
    assert!(
        names.windows(2).all(|w| w[0].0 != w[1].0),
        "a placer is in two themes' RUN: {:?}",
        names.windows(2).filter(|w| w[0].0 == w[1].0).collect::<Vec<_>>()
    );
    (runs.iter().map(|(_, name, _)| *name).collect(), names)
}

/// Every placer, by its registered name.
pub fn register_all(r: &mut Vec<(&'static str, PlacerFn)>) {
    placers_bathroom::register(r);
    placers_core::register(r);
    placers_domestic::register(r);
    placers_industrial::register(r);
    placers_nature::register(r);
    placers_occult::register(r);
    placers_office::register(r);
    placers_party::register(r);
    placers_toys::register(r);
    placers_victorian::register(r);
}
