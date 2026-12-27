//! The blast doors' five surfaces (`core_props::blast_door`): the leaf's
//! painted field, the frame's coat, the bare steel, the seal's rubber and the
//! rusted block, each a CC0 photograph with the old canvas's wear over it,
//! decoded once a thread. Built by `assets/src/textures/build.py`
//! (`crates/game/assets/manifest/`).
use super::*;

// The blast door leaf's painted field, 512 x 1024, clamped: a CC0
// photograph (ambientCG PaintedMetal013) under the coats' blots, the chips
// to the primer, the hands' wear at the levers, the edge grime, the scuffs
// low down and the rust come up at its foot
surface!(BLAST_FIELD, blast_field_tex, "blast_field.jpg", clamped);

// The blast door frame's pale green coat, 512 x 1024, clamped: a CC0
// photograph (ambientCG PaintedMetal014) under the coats' blots and the
// chips to the primer
surface!(BLAST_COAT, blast_coat_tex, "blast_coat.jpg", clamped);

// The blast doors' bare steel, 512 px square, clamped: a CC0 photograph
// (ambientCG Metal020) under the soft blotches, the bright scratches and the
// rust freckles (the material's tint darkens it)
surface!(BLAST_STEEL, blast_steel_tex, "blast_steel.jpg", clamped);

// The blast doors' seal rubber, 256 px square, clamped: a CC0 photograph
// (ambientCG Rubber004) laid as its grain over the near-white map, under the
// dashes and soft dark blotches (the material's near-black tint makes it the
// seal)
surface!(BLAST_RUBBER, blast_rubber_tex, "blast_rubber.jpg", clamped);

// The blast doors' rusted block, 256 px square, clamped: a CC0 photograph
// (ambientCG Rust010) laid as its flaking patches over the near-white map,
// under the dark and orange patches (the material's brown tint colours it)
surface!(BLAST_RUST, blast_rust_tex, "blast_rust.jpg", clamped);
