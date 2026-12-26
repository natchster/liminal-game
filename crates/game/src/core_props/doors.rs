//! The doors in walls, made by the asset pipeline (`docs/plan/DOORS.md`;
//! their dossiers, `assets/src/props/<door>/`, hold every measurement's
//! source; their parts, `assets/src/blender/props/game/doors.py`): real
//! doors at their real sizes, in what they are made of, their surfaces
//! prebuilt from photographed CC0 references with the wear of their canvases
//! over them (`visuals::photo`, `assets/src/textures/build.py`; the exit
//! sign's face and the spill under the Works' door still painted canvases),
//! and no glow on anything that is not a light. Each is made in its own frame:
//! x across its face, y up from the floor, z out of the wall toward you,
//! its origin 6 cm in front of the wall face (`World::wall_adj_spot`).
use crate::assets::props::prop_part_as_modelled;
use crate::base::records::WallSpot;
use crate::placers::kit::canvas_tex_opt;
use crate::prelude::*;
use crate::visuals::textures::{TextTexOpts, text_tex};

/// The wall's face, in a door's frame
pub const WALL_Z: f64 = -0.06;
/// The exit door's opening (3'0" x 7'0") and its leaf's foot (the undercut)
pub const EXIT_OPEN_W: f64 = 0.914;
pub const EXIT_OPEN_H: f64 = 2.134;
pub const UNDERCUT: f64 = 0.019;
/// The exit sign's middle, and its lit face (in the housing's recess, 3 mm
/// before its back: half a millimetre was one face to the visual playtest,
/// which takes faces 2 mm apart as one)
pub const SIGN_Y: f64 = 2.47;
const SIGN_FACE: (f64, f64) = (0.40, 0.20);
const SIGN_FACE_Z: f64 = WALL_Z + 0.052;

/// A part as modelled, or the box filling its frame when the parts are off
fn part(name: &str) -> Geo {
    prop_part_as_modelled(name).unwrap_or_else(|| panic!("no prop part {name} (cargo xtask assets props)"))
}

fn add(g: &Obj, geo: &Geo, mat: &Mat) -> Obj {
    let m = mesh(geo, mat);
    g.add(&m);
    m
}

thread_local! {
    static VENEER: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static FRAME: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static ENAMEL: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static ENAMEL_PULL: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static SIGN: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static THERMO: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static SPRAY: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
}

/// Red oak, plain sliced, under a clear lacquer gone amber
/// (`assets/src/props/exit_door/references.toml`, its palette), as the
/// leaf's face takes it whole (u across it from the hinge side, the
/// texture's top its head): a CC0 photograph of plain-sliced red oak (Poly
/// Haven red_oak_veneer) turned so its grain runs up the leaf, with the
/// three slip-matched leaves' joints and shade, the open pores, the lacquer
/// deeper toward the foot, the hands' grey round the lever and above it,
/// the latch edge handled dark and the scuffs low over the kick plate
/// (`photo::door_veneer_tex`)
fn veneer_tex() -> Tex {
    VENEER.with(|c| c.get_or_init(crate::visuals::photo::door_veneer_tex).clone())
}

/// A pressed-steel door frame's enamel, warm grey, as its face takes it
/// whole (u across the frame, the texture's top its head): ambientCG
/// Metal032 (smooth blue-grey steel) under the soft blotches, the chips at
/// the strike to the primer and the steel, and the rust where the mop's
/// water stood at the jambs' feet (`photo::door_frame_tex`)
fn frame_tex() -> Tex {
    FRAME.with(|c| c.get_or_init(crate::visuals::photo::door_frame_tex).clone())
}

/// The exit sign's face: an exit sign's own printing, ISO 7010 E002's white
/// running man through a doorway on its green, and the word EXIT; no arrow
/// (nothing points the way: `LORE.md`, *The descent*). Lit from inside.
pub fn exit_sign_tex() -> Tex {
    SIGN.with(|c| c.get_or_init(paint_exit_sign).clone())
}

fn paint_exit_sign() -> Tex {
    canvas_tex_opt(512, 256, false, |ctx, w, h| {
        ctx.set_fill_style("#1e8f57");
        ctx.fill_rect(0, 0, w, h);
        ctx.set_stroke_style("rgba(0,0,0,0.30)");
        ctx.set_line_width(4);
        ctx.stroke_rect(2, 2, w - 4.0, h - 4.0);
        // the doorway, and the man running into it
        ctx.set_fill_style("#ffffff");
        ctx.fill_rect(150, 46, 46, 164);
        ctx.set_fill_style("#1e8f57");
        ctx.fill_rect(158, 54, 30, 156);
        ctx.set_fill_style("#ffffff");
        // (each limb a bar from its joint, turned: + is clockwise, the
        // man runs to the right, into the doorway)
        let (cx, cy) = (100.0, 130.0);
        ctx.begin_path();
        ctx.arc(cx + 10.0, cy - 54.0, 16, 0, PI * 2.0);
        ctx.fill();
        for (jx, jy, rot, rw, from, len) in [
            (cx, cy, 0.25, 26.0, -32.0, 60.0),
            (cx + 4.0, cy + 22.0, -0.65, 15.0, 0.0, 60.0),
            (cx - 6.0, cy + 22.0, 0.75, 15.0, 0.0, 56.0),
            (cx + 10.0, cy - 22.0, -1.9, 12.0, 0.0, 46.0),
            (cx - 6.0, cy - 22.0, 0.95, 12.0, 0.0, 44.0),
        ] {
            ctx.save();
            ctx.translate(jx, jy);
            ctx.rotate(rot);
            ctx.fill_rect(-rw / 2.0, from, rw, len);
            ctx.restore();
        }
        ctx.set_font("bold 116px Helvetica, Arial, sans-serif");
        ctx.set_text_baseline("middle");
        ctx.fill_text("EXIT", 226, 134);
        let grad = ctx.create_linear_gradient(0, 0, 0, h);
        grad.add_color_stop(0, "rgba(255,255,255,0.08)");
        grad.add_color_stop(0.5, "rgba(255,255,255,0)");
        grad.add_color_stop(1, "rgba(0,0,0,0.12)");
        ctx.set_fill_style(&grad);
        ctx.fill_rect(0, 0, w, h);
    })
}

/// A hollow-metal door's grey enamel, as its leaf takes it whole: ambientCG
/// Metal032 (smooth blue-grey steel) under the soft blotches, the grime of
/// hands where it is pushed and round the lock (0.92 across, 1024 mm up),
/// the chips to the primer and the steel round the lock, rust come through
/// along its foot, and a dent low on it where a cart hit it
/// (`photo::door_enamel_push_tex`). From the side that pulls (`pull`) the
/// leaf's face is seen the other way round: the lock's side on its left
/// (`photo::door_enamel_pull_tex`). (Each a fn of its own: decoded once a
/// thread and shared.)
fn enamel_tex(pull: bool) -> Tex {
    if pull { enamel_pull_tex() } else { enamel_push_tex() }
}
// (two fns: closures in one fn share a name, and so a count)
fn enamel_push_tex() -> Tex {
    ENAMEL.with(|c| c.get_or_init(crate::visuals::photo::door_enamel_push_tex).clone())
}
fn enamel_pull_tex() -> Tex {
    ENAMEL_PULL.with(|c| c.get_or_init(crate::visuals::photo::door_enamel_pull_tex).clone())
}

fn veneer() -> Mat {
    phong!({ color: 0xffffff, map: &veneer_tex(), specular: 0x1c1a16, shininess: 14 })
}
fn frame_paint() -> Mat {
    phong!({ color: 0xffffff, map: &frame_tex(), specular: 0x262626, shininess: 22 })
}
/// White thermoplastic, a little yellowed
fn sign_housing() -> Mat {
    // (thermoplastic, a little yellowed: a fine moulded grain, the wipe of
    // a cloth kept off its front, the grime at its foot)
    phong!({ color: 0xffffff, map: &thermo_tex(), specular: 0x222222, shininess: 16 })
}
fn satin_chrome() -> Mat {
    phong!({ color: 0xffffff, map: &hairline_tex(), specular: 0x8c8c88, shininess: 46 })
}
fn stainless() -> Mat {
    phong!({ color: 0xffffff, map: &hairline_tex(), specular: 0x5c5c58, shininess: 34 })
}
fn sprayed_aluminium() -> Mat {
    phong!({ color: 0xffffff, map: &spray_tex(), specular: 0x3c3c3a, shininess: 24 })
}

/// The exit door in its frame on the wall at `dg`'s origin: its leaf, its
/// frame, lever, closer and kick plate, and, with `sign`, the lit sign over
/// it (the Loop's way in has none). The leaf is named `exit-door-leaf`.
pub fn exit_door(dg: &Obj, sign: bool) {
    let leaf = add(dg, &part("ExitDoor__leaf"), &veneer());
    leaf.set_name("exit-door-leaf");
    add(dg, &part("ExitDoor__frame"), &frame_paint());
    add(dg, &part("ExitDoor__lever"), &satin_chrome());
    add(dg, &part("ExitDoor__closer"), &sprayed_aluminium());
    add(dg, &part("ExitDoor__kickPlate"), &stainless());
    if sign {
        exit_door_sign(dg);
    }
}

/// The warm of the yellow rooms showing under the Works' door, the only
/// place they do (`LORE.md`, *The Building*): a light in its undercut, in
/// front of the wall's paper and behind the leaf's face, in the world at
/// the door's `spot` (named `warm-under`)
pub fn warm_under(spot: &WallSpot) -> Obj {
    let g = group();
    g.set_name("warm-under");
    g.position().copy(&spot.pos);
    g.rotation().y = spot.yaw;
    let h = UNDERCUT - 0.003;
    let m = mesh(plane_geo!(EXIT_OPEN_W - 0.02, h), basic_mat!({ color: 0xffd9a0 }));
    m.position().set(0, h / 2.0, WALL_Z + 0.009);
    g.add(&m);
    // and spilled on the floor in front of it, fading a hand's length out
    let spill = canvas_tex_opt(64, 64, false, |ctx, w, h| {
        let gr = ctx.create_linear_gradient(0, 0, 0, h);
        gr.add_color_stop(0.0, "rgba(255,214,150,0.55)");
        gr.add_color_stop(0.35, "rgba(255,214,150,0.18)");
        gr.add_color_stop(1.0, "rgba(255,214,150,0)");
        ctx.set_fill_style(&gr);
        ctx.fill_rect(0, 0, w, h);
    });
    let depth = 0.26;
    let f = mesh(plane_geo!(EXIT_OPEN_W - 0.04, depth), basic_mat!({ map: &spill, transparent: true, depthWrite: false }));
    f.rotation().x = -PI / 2.0;
    f.position().set(0, 0.002, WALL_Z + 0.002 + depth / 2.0);
    g.add(&f);
    g
}

/// The lit exit sign over a door at `dg`'s origin (named `exit-sign`): its
/// housing on the wall a hand's width over the frame, its face lit
pub fn exit_door_sign(dg: &Obj) {
    let sign = group();
    sign.set_name("exit-sign");
    add(&sign, &part("ExitSign__housing"), &sign_housing());
    let face = mesh(plane_geo!(SIGN_FACE.0, SIGN_FACE.1), basic_mat!({ map: &exit_sign_tex() }));
    face.position().set(0, SIGN_Y, SIGN_FACE_Z);
    sign.add(&face);
    dg.add(&sign);
}

/// Which side of a steel door you see, and so what is on it
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SteelSide {
    /// the floor's, which pushes: its lever, closer and kick plate, and the
    /// STAIRS plaque that makes it a closet
    Floor,
    /// the stair's bottom door, which pushes: its push bar, closer, kick
    /// plate
    Bottom,
    /// the stair's top door, behind you, which pulls: its hinges, and
    /// nothing to take hold of
    Top,
    /// the floor's, which pushes, where the floor is back of house: as
    /// `Floor`, but no plaque (a stair door, not made up as a closet)
    Service,
}

/// The steel door in its frame on the wall at `dg`'s origin, from `side`
/// (its leaf is named `steel-door-leaf`). The sign over it, its lights and
/// its use are its maker's.
pub fn steel_door(dg: &Obj, side: SteelSide) {
    let enamel = phong!({ color: 0xffffff, map: &enamel_tex(side == SteelSide::Top), specular: 0x1c1c1c, shininess: 30 });
    let leaf = add(dg, &part("SteelDoor__leaf"), &enamel);
    leaf.set_name("steel-door-leaf");
    add(dg, &part("ExitDoor__frame"), &frame_paint());
    match side {
        SteelSide::Service => {
            add(dg, &part("ExitDoor__lever"), &satin_chrome());
            add(dg, &part("ExitDoor__closer"), &sprayed_aluminium());
            add(dg, &part("ExitDoor__kickPlate"), &stainless());
        }
        SteelSide::Floor => {
            add(dg, &part("ExitDoor__lever"), &satin_chrome());
            add(dg, &part("ExitDoor__closer"), &sprayed_aluminium());
            add(dg, &part("ExitDoor__kickPlate"), &stainless());
            // the closet's plaque: white letters cut through black
            add(dg, &part("SteelDoor__plaque"), &phong!({ color: 0x1d1d1c, specular: 0x2a2a2a, shininess: 30 }));
            let opts = TextTexOpts {
                w: 256.0,
                h: 64.0,
                font: "bold 38px Helvetica, Arial, sans-serif".into(),
                color: "#e4e1d8".into(),
                glow: 0.0,
                ..Default::default()
            };
            let text = mesh(plane_geo!(0.19, 0.0475), lambert!({ map: text_tex("STAIRS", &opts), transparent: true }));
            text.position().set(0, PLAQUE_Y, PLAQUE_FACE_Z);
            dg.add(&text);
        }
        SteelSide::Bottom => {
            add(dg, &part("SteelDoor__pushBar"), &satin_chrome());
            add(dg, &part("ExitDoor__closer"), &sprayed_aluminium());
            add(dg, &part("ExitDoor__kickPlate"), &stainless());
        }
        SteelSide::Top => {
            add(dg, &part("SteelDoor__hinges"), &satin_chrome());
        }
    }
}
/// The STAIRS plaque's middle and the face its letters lie on
const PLAQUE_Y: f64 = 1.52;
const PLAQUE_FACE_Z: f64 = -0.015 + 0.0016 + 0.0004;

/// The exit door's parts as instanced meshes take them (the Loop's: one
/// mesh a material, `modes::loop_rooms`), the wall's face at z = 0: the
/// door's (leaf, frame, lever, closer, kick plate), and its sign's housing
/// with its material, centred on the sign's middle (its maker says how
/// high: the Loop's hangs lower, under its low ceiling)
pub fn exit_door_instanced_parts() -> (Vec<(Geo, Mat)>, (Geo, Mat)) {
    let at = |name: &str| {
        let g = part(name).duplicate();
        g.translate(0.0, 0.0, -WALL_Z);
        g
    };
    let housing = at("ExitSign__housing");
    housing.translate(0.0, -SIGN_Y, 0.0);
    let door = vec![
        (at("ExitDoor__leaf"), veneer()),
        (at("ExitDoor__frame"), frame_paint()),
        (at("ExitDoor__lever"), satin_chrome()),
        (at("ExitDoor__closer"), sprayed_aluminium()),
        (at("ExitDoor__kickPlate"), stainless()),
    ];
    (door, (housing, sign_housing()))
}

/// A lit sign face `w` x `h` in the exit sign's housing, the wall's face at
/// z = 0, centred on the sign's middle (the Loop's own face, its plain
/// EXIT: `modes::loop_rooms`)
pub fn sign_face_geo(w: f64, h: f64) -> Geo {
    let g = plane_geo!(w, h);
    g.translate(0.0, 0.0, SIGN_FACE_Z - WALL_Z);
    g
}

// ------------------------------------------------------------ hermetic door
/// The hermetic door's leaf (`HermeticDoor__*`, in its hinge's frame: x from
/// the hinge axis): its width, its thickness, the wheel's height
pub const H_LW: f64 = 1.24;
pub const H_T: f64 = 0.09;
pub const H_WHEEL_Y: f64 = 1.05;
/// The gearbox's depth on the inner face (the inner wheel turns on it)
pub const H_GEARBOX: f64 = 0.06;
/// A gallery door on the block's face (no opening behind it): its leaf's
/// middle and its outer face, out from the face; its face frame between
pub const GALLERY_LEAF_Z: f64 = 0.002 + H_T / 2.0;
pub const GALLERY_LEAF_FRONT: f64 = GALLERY_LEAF_Z + H_T / 2.0;

thread_local! {
    static HERMETIC: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
}

/// A shelter door's enamel, grey-green over red-brown primer, many coats
/// (`assets/src/props/hermetic_door/references.toml`, its palette), as its
/// leaf's face takes it whole (u from the hinge side, the top its head):
/// ambientCG Metal033 (smooth slate-blue steel) under the coats' mottling,
/// worn through to the primer and the steel along its edges and round the
/// wheel's hub, rust run down from the hinges and come up at its foot
/// (`photo::door_hermetic_tex`)
fn hermetic_tex() -> Tex {
    HERMETIC.with(|c| c.get_or_init(crate::visuals::photo::door_hermetic_tex).clone())
}

/// The hermetic door's enamel (its leaf, frames, hinges, inner face)
pub fn hermetic_enamel() -> Mat {
    phong!({ color: 0xffffff, map: &hermetic_tex(), specular: 0x262826, shininess: 16 })
}
/// Its wheel, worn to the steel where hands have turned it: paler than the
/// leaf, so it reads in the dark of a cell. (Many such wheels are painted
/// red, ref 1; here red is the cleaners' mark, and a red wheel on every
/// door would say what only a marked one says: `LORE.md`, *Knocking*)
pub fn hermetic_wheel_paint() -> Mat {
    phong!({ color: 0xd8dccf, map: &hairline_tex(), specular: 0x5a5c58, shininess: 34 })
}
/// Its seal's rubber
pub fn rubber() -> Mat {
    lambert!({ color: 0x1d1c1b })
}
/// A door's part as modelled (`HermeticDoor__leaf`, …), for its maker's own
/// placing (the Building's instances, a cell's swinging leaf)
pub fn part_geo(name: &str) -> Geo {
    part(name)
}

// -------------------------------------------------------------- lift doors
/// The lift's landing entrance (`LiftDoors__*`, in the lift's frame: the
/// wall's face 7.5 cm behind its origin): the frame's face, the panels'
/// middle (their faces 5 mm behind the frame's), a panel's size and middle
/// height, the opening's half width, the frame's outer half width
pub const LIFT_FACE: f64 = 0.0;
pub const LIFT_PANEL_W: f64 = 0.572;
pub const LIFT_PANEL_Z: f64 = LIFT_FACE - 0.005 - 0.016;
pub const LIFT_PANEL_Y: f64 = 0.006 + 2.094 / 2.0;
pub const LIFT_OPEN_HALF: f64 = 0.55;
pub const LIFT_FRAME_HALF: f64 = 0.67;
/// The hall call station: its middle on the wall beside the frame, and its
/// buttons (up, down) about it; a button is named `lift-button`
pub const LIFT_CALL: (f64, f64) = (0.80, 1.065);
const LIFT_WALL_Z: f64 = -0.075;
const LIFT_BUTTONS: [f64; 2] = [0.035, -0.035];

thread_local! {
    static HAIRLINE: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
}

/// Hairline stainless (`assets/src/props/lift_doors/references.toml`, its
/// palette), as a panel's face takes it whole: ambientCG Metal009 (brushed
/// steel) turned so its grain runs down the sheet, under fine vertical
/// lines, the light down it as a brushed sheet takes a ceiling's, the
/// hands' prints at hand height toward the middle and the scuffs low
/// (`photo::door_hairline_tex`)
fn hairline_tex() -> Tex {
    HAIRLINE.with(|c| c.get_or_init(crate::visuals::photo::door_hairline_tex).clone())
}

/// Hairline stainless (the panels, the frame, the call station)
pub fn hairline() -> Mat {
    phong!({ color: 0xffffff, map: &hairline_tex(), specular: 0x5c5c5a, shininess: 36 })
}

/// The lift's landing entrance on the wall at `g`'s origin: its stainless
/// frame and its aluminium sill
pub fn lift_entrance(g: &Obj) {
    // (painted dark bronze, as the entrances of its era were: all stainless
    // read near white under one panel, and plain)
    add(g, &part("LiftDoors__frame"), &phong!({ color: 0x4a443c, map: &frame_tex(), specular: 0x2a2826, shininess: 24 }));
    add(g, &part("LiftDoors__sill"), &phong!({ color: 0x7c7c78, specular: 0x4a4a48, shininess: 24 }));
}

/// One of its two panels, centred (its maker sets it)
pub fn lift_panel() -> Obj {
    mesh(part("LiftDoors__panel"), lift_panel_paint())
}
/// The broken lift's panel that was forced: kicked in, its foot pushed
/// toward the shaft, hanging from its top track
pub fn lift_panel_forced() -> Obj {
    mesh(part("LiftDoors__panelForced"), lift_panel_paint())
}

/// A lift panel's stainless, years on a landing: its grain fine and broken,
/// dulled in clouds where it was wiped and not polished, greyed by hands at
/// the edges where the doors meet, keyed, its foot grimed and kicked (a
/// blind review found the plain hairline "evenly streaked, clean, unworn");
/// dark in diffuse, its steel in the highlight (`STYLE.md`: "metals are dark
/// in diffuse"; the next review found it "very light ... a flat texture")
fn lift_panel_paint() -> Mat {
    phong!({ color: 0xa4a4a0, map: &lift_panel_tex(), specular: 0x6e6e6a, shininess: 34 })
}

thread_local! {
    static LIFT_PANEL: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
}

/// A lift panel's stainless, years on a landing: ambientCG Metal010
/// (brushed, streaked steel) turned so its grain runs down, under fine
/// broken grain runs, the light down it, dulled clouds, the wipe's dried
/// runs, the grey bands and prints where hands meet at both edges, the key's
/// thin bright scratches and the foot grimed and kicked
/// (`photo::door_lift_panel_tex`)
fn lift_panel_tex() -> Tex {
    LIFT_PANEL.with(|c| c.get_or_init(crate::visuals::photo::door_lift_panel_tex).clone())
}

/// The hall call station beside the frame: its faceplate and its two
/// buttons, lit (`lit`) where the lift still comes; the buttons are named
/// `lift-button` and returned
pub fn lift_call_station(g: &Obj, lit: bool) -> Vec<Obj> {
    add(g, &part("LiftDoors__callPlate"), &phong!({ color: 0x909295, specular: 0x7a7a78, shininess: 40 }));
    let mat = if lit { lambert!({ color: 0xf0d090, emissive: 0x2a2010 }) } else { lambert!({ color: 0x3a3025 }) };
    let button = part("LiftDoors__button");
    LIFT_BUTTONS
        .iter()
        .map(|dy| {
            let b = mesh(&button, &mat);
            b.set_name("lift-button");
            b.position().set(LIFT_CALL.0, LIFT_CALL.1 + dy, LIFT_WALL_Z + 0.006);
            g.add(&b);
            b
        })
        .collect()
}

// ----------------------------------------------------------- interior door
/// The interior door's leaf (`InteriorDoor__leaf`, in its frame's frame:
/// the wall's face at z = 0): its size, its foot over the floor, its back
/// off the wall
pub const I_W: f64 = 0.813;
pub const I_H: f64 = 2.032;
pub const I_T: f64 = 0.035;
const I_Y0: f64 = 0.010;
const I_Z0: f64 = 0.005;
/// What it was painted (`assets/src/props/interior_door/references.toml`,
/// its palette): white gone yellow, a moulded wood-grain brown, a dark
/// stain, someone's oxblood red
const INTERIOR_PAINTS: [u32; 4] = [0xd3cab4, 0x7a583b, 0x3e2d21, 0x6a2628];

thread_local! {
    static INTERIOR: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
}

/// A painted moulded door's surface under its paint's colour, as its leaf's
/// face takes it whole: ambientCG Plastic013B (scratched white plastic, its
/// scratches toned to a paint's level) under the faint grain pressed into
/// the hardboard, grime round the knob (0.93 across, 914 mm up), the latch
/// edge chipped, the foot scuffed, the paint a little yellower toward the
/// top where the light was (`photo::door_interior_tex`)
fn interior_tex() -> Tex {
    INTERIOR.with(|c| c.get_or_init(crate::visuals::photo::door_interior_tex).clone())
}

/// The interior door's paint, one of `INTERIOR_PAINTS`
pub fn interior_paint(i: usize) -> Mat {
    let c = INTERIOR_PAINTS[i % INTERIOR_PAINTS.len()];
    phong!({ color: c, map: &interior_tex(), specular: 0x202020, shininess: 16 })
}

/// The door to nowhere: the interior door shut in its frame on the wall at
/// the group's origin (no opening behind it), painted `paint` (its trim the
/// same, but white round a red door), its brass knob
pub fn interior_door_in_frame(paint: usize) -> Obj {
    let g = group();
    let mat = interior_paint(paint);
    add(&g, &part("InteriorDoor__leaf"), &mat);
    add(&g, &part("InteriorDoor__frame"), &if paint % INTERIOR_PAINTS.len() == 3 { interior_paint(0) } else { mat.clone() });
    add(&g, &part("InteriorDoor__knob"), &phong!({ color: 0xa88a52, specular: 0x8a7a50, shininess: 50 }));
    g
}

/// Its leaf alone, off its hinges, its knob gone and its bore empty: the
/// geometry with its origin at its foot's middle, as a barricade sets it
/// (`core_props::barricade`)
pub fn interior_leaf_loose() -> Geo {
    let g = part("InteriorDoor__leaf").duplicate();
    g.translate(0.0, -I_Y0, -(I_Z0 + I_T / 2.0));
    g
}

/// Moulded thermoplastic, a little yellowed: ambientCG Plastic010 (smooth
/// white plastic) under a fine grain of light and dark specks, and the
/// years' yellowing deeper at the top and bottom (`photo::door_thermo_tex`)
fn thermo_tex() -> Tex {
    THERMO.with(|c| c.get_or_init(crate::visuals::photo::door_thermo_tex).clone())
}

/// Sprayed aluminium's orange peel: ambientCG Metal032 (smooth blue-grey
/// steel) under soft mottle and the speckle of the gun's passes
/// (`photo::door_spray_tex`)
fn spray_tex() -> Tex {
    SPRAY.with(|c| c.get_or_init(crate::visuals::photo::door_spray_tex).clone())
}
