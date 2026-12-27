//! The asset manifest, an entry a file (`crates/game/assets/manifest/`):
//! `manifest/<asset path>.json` describes the asset of that path
//! (`manifest/textures/door_veneer.jpg.json`,
//! `manifest/voice/you_aside/arrive_01.wav.json`, `manifest/bodies.bin.json`),
//! and `manifest/policy.json` holds what was the one file's head: what the
//! manifest is, and the allowlists of licences, generators and models.
//! One file an entry, so the pipelines that write them (props, bodies,
//! textures, voices, cutscenes, the placement rules) never meet in one file
//! (`docs/plan/CONCURRENCY.md`, C2). `tests/structure.rs` holds every
//! embedded asset to its entry.
use crate::root;
use crate::shots::{read_json, write_json};
use serde_json::{Value, json};
use std::path::PathBuf;

/// `crates/game/assets/manifest/`
pub fn dir() -> PathBuf {
    root().join("crates/game/assets/manifest")
}

/// The allowlists and the manifest's `about`: `manifest/policy.json`
pub fn policy() -> Value {
    read_json(&dir().join("policy.json"))
}

/// The entry of the asset `file` (as the manifest names it: `bodies.bin`,
/// `textures/<name>.jpg`, `voice/<persona>/<line>.wav`): `manifest/<file>.json`
pub fn entry_path(file: &str) -> PathBuf {
    dir().join(format!("{file}.json"))
}

/// `file`'s entry, or `Null` when it has none
pub fn entry(file: &str) -> Value {
    read_json(&entry_path(file))
}

/// Record an asset's new fingerprint (and facts about it) in its entry,
/// kept beside what it already said
pub fn update(file: &str, bytes: &[u8], extra: Value) -> Result<(), String> {
    let p = entry_path(file);
    let mut e = read_json(&p);
    if !e.is_object() {
        e = json!({});
    }
    e["fingerprint"] = json!(crate::assets::fingerprint(bytes));
    for (k, v) in extra.as_object().into_iter().flatten() {
        e[k] = v.clone();
    }
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }
    write_json(&p, &e)
}

/// Remove an asset's entry (its file is gone)
pub fn remove(file: &str) -> Result<(), String> {
    let p = entry_path(file);
    match std::fs::remove_file(&p) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}
