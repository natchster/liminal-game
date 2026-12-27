//! The shared materials of the props and the facilities, photographs under
//! their canvases' wear: painted steel, work wood, murky tank water and
//! corrugated kraft board, each decoded once (`painted_steel_tex`,
//! `work_wood_tex`, `murky_water_tex`, `corrugated_kraft_tex`). Built by
//! `assets/src/textures/build.py` from CC0 photographs (`crates/game/assets/manifest/`).
use super::*;

// The shared painted-steel enamel (`textures::painted_steel`), 512 px,
// clamped: a CC0 photograph (ambientCG Metal016) with the coat's wear over it
// The shared painted-steel enamel: one decode, shared by every coat
surface!(PAINTED_STEEL, painted_steel_tex, "painted_steel.jpg", clamped);

// The shared work wood (`textures::work_wood`), 512 px, clamped: a CC0
// photograph (ambientCG Wood051) with the grain and wear over it
surface!(WORK_WOOD, work_wood_tex, "work_wood.jpg", clamped);

// The shared murky tank water (`textures::murky_water`), 512 px, repeating:
// a CC0 photograph (Commons Wasser1) quilted and graded with its ripples
surface!(MURKY_WATER, murky_water_tex, "murky_water.jpg", repeating);

// The shared corrugated kraft board of the cardboard boxes
// (`textures::corrugated_kraft`), 512 px, clamped: a CC0 photograph
// (ambientCG Cardboard004) under the flute's ribs, the ghost of torn tape's
// glue, scuffs and the foot's grime
surface!(CORRUGATED_KRAFT, corrugated_kraft_tex, "corrugated_kraft.jpg", clamped);
