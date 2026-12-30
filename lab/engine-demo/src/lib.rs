//! The engine demo's kit, shared by the lab's sets: geometry (faces, boxes,
//! cylinders, the game's prop parts), the photographed surfaces turned into
//! PBR maps with the map makers a painted surface reuses, the seeded
//! generator and the contact sheet. The demo's own four sets stay in its
//! binary (`main.rs`, `sets.rs`); a set crate built by the `make-set` skill
//! takes these and changes nothing in them (`lab/README.md`).

pub mod atlas;
pub mod kit;
pub mod meshes;
pub mod rng;
pub mod sheet;
pub mod textures;
