//! The barricades' five surfaces (`core_props::barricade`): the board, the
//! pallet's pine, the mattress' ticking, the sheathing plywood and the stud,
//! each a CC0 photograph under the old canvases' marks, decoded once a
//! thread. Built by `assets/src/textures/build.py`
//! (`crates/game/assets/manifest/`).
use super::*;

// The barricade's 1x6 board, 512 x 32, clamped: a CC0 photograph (ambientCG
// Planks021) cut to a board's strip, under weather stains along the grain
// and the nail heads near each end
surface!(BARRICADE_BOARD, barricade_board_tex, "barricade_board.jpg", clamped);

// The barricade pallet's pine, 256 px square, clamped: a CC0 photograph
// (ambientCG Wood098) under soft damp stains
surface!(BARRICADE_PALLET, barricade_pallet_tex, "barricade_pallet.jpg", clamped);

// The mattress ticking, 256 x 512, clamped: a CC0 photograph (ambientCG
// Fabric019) under the damask arches, the quilted stitch lines, the old
// stains and the grime at its head and foot
surface!(BARRICADE_MATTRESS, barricade_mattress_tex, "barricade_mattress.jpg", clamped);

// The sheathing plywood, 256 x 512, clamped: a CC0 photograph (ambientCG
// Wood088) under the long grain, the cathedral arches, the football patches,
// the grey wash, the dirt toward the floor, the tide line, the blotches and
// the nails along its edges
surface!(BARRICADE_PLYWOOD, barricade_plywood_tex, "barricade_plywood.jpg", clamped);

// The 2x4 stud, 512 x 64, clamped: a CC0 photograph (ambientCG Wood098)
// under the mill stamp and the dirt toward its ends
surface!(BARRICADE_STUD, barricade_stud_tex, "barricade_stud.jpg", clamped);
