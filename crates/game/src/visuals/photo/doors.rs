//! The doors' painted surfaces (`core_props::doors`): the exit door's red
//! oak, the frame, the steel doors' enamel both sides, the shelter door,
//! hairline stainless, the lift panel, the interior door, the exit sign's
//! thermoplastic and the closer's sprayed aluminium, each a CC0 photograph
//! under its canvas's wear, decoded once a thread. Built by
//! `assets/src/textures/build.py` (`crates/game/assets/manifest/`).
use super::*;

// The exit door's red oak veneer (`core_props::doors`), 512 x 1024,
// clamped: a CC0 photograph (Poly Haven red_oak_veneer) turned so its grain
// runs up the leaf, under the three leaves' joints, the open pores, the
// lacquer and the hands' wear
surface!(DOOR_VENEER, door_veneer_tex, "door_veneer.jpg", clamped);

// The pressed-steel door frame's warm grey enamel, 512 x 1024, clamped: a
// CC0 photograph (ambientCG Metal032) under the blotches, the strike's
// chips and the jambs' rust
surface!(DOOR_FRAME, door_frame_tex, "door_frame.jpg", clamped);

// The hollow-metal door's grey enamel, push side, 512 x 1024, clamped: a
// CC0 photograph (ambientCG Metal032) under the blotches, the hands' grime
// round the lock, the chips, the foot's rust and the cart's dent
surface!(DOOR_ENAMEL_PUSH, door_enamel_push_tex, "door_enamel_push.jpg", clamped);

// The hollow-metal door's grey enamel, pull side (the lock on the left),
// 512 x 1024, clamped: the same recipe mirrored
surface!(DOOR_ENAMEL_PULL, door_enamel_pull_tex, "door_enamel_pull.jpg", clamped);

// The shelter door's grey-green enamel, 512 x 1024, clamped: a CC0
// photograph (ambientCG Metal033) under the coats' mottling, the worn
// edges, the hub's wear, the hinges' rust runs and the rust at its foot
surface!(DOOR_HERMETIC, door_hermetic_tex, "door_hermetic.jpg", clamped);

// Hairline stainless for the levers, kick plates and wheels, 512 x 1024,
// clamped: a CC0 photograph (ambientCG Metal009) turned so its grain runs
// down, under fine vertical lines, prints and scuffs
surface!(DOOR_HAIRLINE, door_hairline_tex, "door_hairline.jpg", clamped);

// The lift panel's stainless, 512 x 1024, clamped: a CC0 photograph
// (ambientCG Metal010) turned so its grain runs down, under broken grain
// runs, clouds, wipes, hands, key scratches and a grimed foot
surface!(DOOR_LIFT_PANEL, door_lift_panel_tex, "door_lift_panel.jpg", clamped);

// The interior door's painted hardboard under its paint's colour, 512 x
// 1024, clamped: a CC0 photograph (ambientCG Plastic013B) under the
// hardboard's pressed grain, the knob's grime and the foot's scuffs
surface!(DOOR_INTERIOR, door_interior_tex, "door_interior.jpg", clamped);

// The exit sign's moulded thermoplastic, 256 px square, clamped: a CC0
// photograph (ambientCG Plastic010) under fine specks and the years'
// yellowing
surface!(DOOR_THERMO, door_thermo_tex, "door_thermo.jpg", clamped);

// The closer's sprayed aluminium, 256 px square, clamped: a CC0 photograph
// (ambientCG Metal032) under soft mottle and the gun's speckle
surface!(DOOR_SPRAY, door_spray_tex, "door_spray.jpg", clamped);
