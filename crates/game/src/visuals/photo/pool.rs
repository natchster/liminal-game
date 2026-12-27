//! The pool room's photographs: its tiled bottom, side walls and perimeter
//! curb (`pool_bottom_tex`, `pool_wall_tex`, `pool_curb_tex`), laid on the old
//! canvases' grids. Built by `assets/src/textures/build.py` from CC0
//! photographs (`crates/game/assets/manifest/`).
use super::*;

// The pool room's tiled bottom (`core_props::tail::tail_pool_room`), 512 px,
// repeating: a CC0 photograph of glazed aqua pool tiles (ambientCG
// Tiles132B) laid 4 x 4 a repeat in a dark grout bed, the "3 FT" depth mark
// stencilled on the shallow-end tile
surface!(POOL_BOTTOM, pool_bottom_tex, "pool_bottom.jpg", repeating);

// The pool room's side walls, 256 px, repeating: the same photograph's
// faces in a dark grout bed, limescale clouding some
surface!(POOL_WALL, pool_wall_tex, "pool_wall.jpg", repeating);

// The pool's perimeter curb, 128 px, repeating: the rooms' glazed tile
// photograph (ambientCG Tiles141) in a warm grout bed, puddle-wet stains on
// some tiles
surface!(POOL_CURB, pool_curb_tex, "pool_curb.jpg", repeating);
