//! The demo's four sets, built from the game's assets (its prop part meshes
//! and photographed surfaces): a Backrooms lobby, a facility with wet concrete
//! and volumetric light, a material showroom, and a seeded gallery.
//!
//! Every transform, draw and light is deterministic: the same seed always
//! builds the same frames, with no clock and no foreign randomness.

use crate::meshes::{Props, box_mesh, cylinder_mesh, face, sphere_mesh, torus_mesh};
use crate::rng::Rng;
use crate::textures::Surfaces;
use engine::dmath::DMath;
use engine::geometry::cylinder_geometry;
use engine::gfx::scene::{Light, Material, Mesh, ParticleSystem};
use engine::gfx::{Camera, Environment, FrameSettings, PostSettings, Scene};
use engine::math::{Mat4, Vec3, deg_to_rad};
use game::core_props::blast_door::BlastDoor;
use game::core_props::vending::model as vm;
use std::f64::consts::TAU;
use std::sync::Arc;

/// One camera view of a set: the camera, the frame settings and a one-line
/// note of what the view is meant to show.
pub struct ShotView {
    pub name: &'static str,
    pub note: &'static str,
    pub camera: Camera,
    pub settings: FrameSettings,
}

/// A built set: its scene and the views rendered from it.
pub struct SetScene {
    pub name: &'static str,
    pub scene: Scene,
    pub shots: Vec<ShotView>,
}

/// Every set and shot, in render order, for --list.
pub const SHOT_LIST: [(&str, &str); 13] = [
    ("lobby", "lobby_wide"),
    ("lobby", "lobby_crt"),
    ("lobby", "lobby_door"),
    ("facility", "facility_wide"),
    ("facility", "facility_floor"),
    ("facility", "facility_pipes"),
    ("facility", "facility_door"),
    ("materials", "materials_row"),
    ("materials", "materials_close"),
    ("materials", "materials_sheen"),
    ("gallery", "gallery_wide"),
    ("gallery", "gallery_alt"),
    ("gallery", "gallery_vending"),
];

/// The set descriptions for --list.
pub const SET_LIST: [(&str, &str); 4] = [
    ("lobby", "twotone walls and carpet, table lamp and CRT, lockers, exit door, dust in a shadowed spot"),
    ("facility", "wet concrete with SSR puddles, blast door, pipes, high-bay and red emergency spot in fog, steam and embers"),
    ("materials", "six PBR spheres and eight surface panels on a glossy floor: dielectric, metal, textured, emissive"),
    ("gallery", "a seeded dressing of the game's props: lockers, vending machine, tables, boxes, accent light"),
];

/// Build all four sets in render order.
pub fn build_all(surfaces: &mut Surfaces, props: &mut Props, seed: u64) -> Vec<SetScene> {
    vec![lobby(surfaces, props, seed), facility(surfaces, props, seed), materials(surfaces, props, seed), gallery(surfaces, props, seed)]
}

// ---------------------------------------------------------------------------
// small geometry and material helpers
// ---------------------------------------------------------------------------

fn f3(a: [f64; 3]) -> [f32; 3] {
    [a[0] as f32, a[1] as f32, a[2] as f32]
}

fn v3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

fn translate(x: f64, y: f64, z: f64) -> Mat4 {
    let mut m = Mat4::new();
    m.make_translation(x, y, z);
    m
}

fn rot_x(deg: f64) -> Mat4 {
    let mut m = Mat4::new();
    m.make_rotation_x(deg_to_rad(deg));
    m
}

fn rot_y(deg: f64) -> Mat4 {
    let mut m = Mat4::new();
    m.make_rotation_y(deg_to_rad(deg));
    m
}

fn rot_z(deg: f64) -> Mat4 {
    let mut m = Mat4::new();
    m.make_rotation_z(deg_to_rad(deg));
    m
}

/// Translate then turn about Y (yaw_deg degrees).
fn pose(x: f64, y: f64, z: f64, yaw_deg: f64) -> Mat4 {
    Mat4::mul(&translate(x, y, z), &rot_y(yaw_deg))
}

/// Translate, turn about Y and scale.
fn pose_scaled(x: f64, y: f64, z: f64, yaw_deg: f64, sx: f64, sy: f64, sz: f64) -> Mat4 {
    let mut s = Mat4::new();
    s.make_scale(sx, sy, sz);
    let mut r = rot_y(yaw_deg);
    r.multiply(&s);
    Mat4::mul(&translate(x, y, z), &r)
}

/// Translate then turn about Y, X (pitch) and Z (roll).
fn pose_tilt(x: f64, y: f64, z: f64, yaw_deg: f64, pitch_x_deg: f64, roll_z_deg: f64) -> Mat4 {
    let mut m = rot_y(yaw_deg);
    m.multiply(&rot_x(pitch_x_deg));
    m.multiply(&rot_z(roll_z_deg));
    Mat4::mul(&translate(x, y, z), &m)
}

/// base followed by local (both rigid).
fn child(base: &Mat4, local: Mat4) -> Mat4 {
    Mat4::mul(base, &local)
}

/// World (x, z) of a local (x, z) offset turned by yaw_deg.
fn local_point(x: f64, z: f64, yaw_deg: f64, lx: f64, lz: f64) -> (f64, f64) {
    let rad = deg_to_rad(yaw_deg);
    let (s, c) = (rad.dsin(), rad.dcos());
    (x + c * lx + s * lz, z - s * lx + c * lz)
}

fn cam(eye: [f64; 3], target: [f64; 3], fov_y: f64) -> Camera {
    Camera::look_at(v3(eye[0], eye[1], eye[2]), v3(target[0], target[1], target[2]), fov_y, 0.08, 70.0)
}

fn frame_settings(environment: Environment, post: PostSettings, time: f32) -> FrameSettings {
    FrameSettings { environment, post, time, ..FrameSettings::default() }
}

/// A photographed surface as a PBR material; tile is the metres one repeat
/// covers on each axis, tint a linear multiplier on the base colour.
fn tex_mat(s: &mut Surfaces, name: &'static str, tile: [f32; 2], tint: [f32; 3]) -> Arc<Material> {
    let surf = s.get(name);
    Arc::new(
        Material::new(name)
            .base_color_map(surf.base.clone())
            .normal_map(surf.normal.clone(), surf.normal_scale)
            .orm_map(surf.orm.clone())
            .base_color(tint)
            .roughness(surf.roughness)
            .metallic(surf.metallic)
            .uv([1.0 / tile[0], 1.0 / tile[1]], [0.0, 0.0]),
    )
}

/// A photographed surface with explicit UV scale/offset and roughness/metal
/// overrides (directional photographs and wet floors).
fn photo_mat(
    s: &mut Surfaces,
    name: &'static str,
    uv: [f32; 2],
    offset: [f32; 2],
    tint: [f32; 3],
    roughness: f32,
    metallic: f32,
) -> Arc<Material> {
    let surf = s.get(name);
    Arc::new(
        Material::new(name)
            .base_color_map(surf.base.clone())
            .normal_map(surf.normal.clone(), surf.normal_scale)
            .orm_map(surf.orm.clone())
            .base_color(tint)
            .roughness(roughness)
            .metallic(metallic)
            .uv(uv, offset),
    )
}

/// The game's two-tone painted concrete wall, its dark band at the floor:
/// 4 m a repeat across, 8 m a repeat up, sampled over the lowest 3 m so the
/// dado meets the carpet.
fn twotone_mat(s: &mut Surfaces) -> Arc<Material> {
    let surf = s.get("twotone");
    Arc::new(
        Material::new("twotone_wall")
            .base_color_map(surf.base.clone())
            .normal_map(surf.normal.clone(), surf.normal_scale)
            .orm_map(surf.orm.clone())
            .base_color([1.0, 0.98, 0.93])
            .roughness(surf.roughness)
            .metallic(0.0)
            .uv([0.25, -0.125], [0.0, 0.999]),
    )
}

/// A plain surface colour given in sRGB.
fn paint(name: &'static str, srgb: [u8; 3], roughness: f32, metallic: f32) -> Arc<Material> {
    Arc::new(Material::new(name).base_color_srgb(srgb[0], srgb[1], srgb[2]).roughness(roughness).metallic(metallic))
}

/// A self-lit surface (lamp shades, screens, signs, bulbs).
fn glow(name: &'static str, srgb: [u8; 3], strength: f32) -> Arc<Material> {
    Arc::new(
        Material::new(name).base_color_srgb(srgb[0], srgb[1], srgb[2]).roughness(0.45).emissive_srgb(srgb[0], srgb[1], srgb[2], strength),
    )
}

// ---------------------------------------------------------------------------
// scene builder context
// ---------------------------------------------------------------------------

struct Ctx<'a> {
    surfaces: &'a mut Surfaces,
    props: &'a mut Props,
    scene: Scene,
}

impl<'a> Ctx<'a> {
    fn new(surfaces: &'a mut Surfaces, props: &'a mut Props) -> Ctx<'a> {
        Ctx { surfaces, props, scene: Scene::new() }
    }

    fn add(&mut self, mesh: Arc<Mesh>, mat: &Arc<Material>, model: Mat4) {
        self.scene.add(mesh, mat.clone(), model);
    }

    /// Add a part of the game's modelled props at model.
    fn part(&mut self, part: &'static str, mat: &Arc<Material>, model: Mat4) {
        let mesh = self.props.get(part);
        self.add(mesh, mat, model);
    }

    fn bx(&mut self, dims: [f32; 3], mat: &Arc<Material>, model: Mat4) {
        let mesh = box_mesh(dims[0], dims[1], dims[2], 1.0);
        self.add(mesh, mat, model);
    }

    fn cyl(&mut self, radius: f32, height: f32, segments: u32, mat: &Arc<Material>, model: Mat4) {
        let mesh = cylinder_mesh(radius, height, segments, 1.0);
        self.add(mesh, mat, model);
    }

    fn torus(&mut self, radius: f32, tube: f32, mat: &Arc<Material>, model: Mat4) {
        let mesh = torus_mesh(radius, tube, 20, 32);
        self.add(mesh, mat, model);
    }

    fn quad(&mut self, mat: &Arc<Material>, o: [f64; 3], u: [f64; 3], v: [f64; 3]) {
        self.add(face(f3(o), f3(u), f3(v), 1.0), mat, Mat4::new());
    }

    fn light(&mut self, light: Light) {
        self.scene.add_light(light);
    }

    fn particles(&mut self, particles: ParticleSystem) {
        self.scene.add_particles(particles);
    }
}

// ---------------------------------------------------------------------------
// architecture helpers
// ---------------------------------------------------------------------------

fn add_floor(c: &mut Ctx, mat: &Arc<Material>, x0: f64, x1: f64, z0: f64, z1: f64, y: f64) {
    c.quad(mat, [x0, y, z1], [x1 - x0, 0.0, 0.0], [0.0, 0.0, z0 - z1]);
}

fn add_ceiling(c: &mut Ctx, mat: &Arc<Material>, x0: f64, x1: f64, z0: f64, z1: f64, y: f64) {
    c.quad(mat, [x0, y, z0], [x1 - x0, 0.0, 0.0], [0.0, 0.0, z1 - z0]);
}

fn add_walls(c: &mut Ctx, mat: &Arc<Material>, x0: f64, x1: f64, z0: f64, z1: f64, h: f64) {
    let (w, d) = (x1 - x0, z1 - z0);
    c.quad(mat, [x0, 0.0, z0], [w, 0.0, 0.0], [0.0, h, 0.0]); // back, facing +Z
    c.quad(mat, [x1, 0.0, z1], [-w, 0.0, 0.0], [0.0, h, 0.0]); // front, facing -Z
    c.quad(mat, [x0, 0.0, z1], [0.0, 0.0, -d], [0.0, h, 0.0]); // left, facing +X
    c.quad(mat, [x1, 0.0, z0], [0.0, 0.0, d], [0.0, h, 0.0]); // right, facing -X
}

/// Dark skirting boards along all four walls.
fn add_skirting(c: &mut Ctx, x0: f64, x1: f64, z0: f64, z1: f64) {
    let mat = paint("skirting", [40, 32, 24], 0.6, 0.0);
    let (w, d) = (x1 - x0, z1 - z0);
    c.bx([w as f32, 0.085, 0.022], &mat, translate((x0 + x1) * 0.5, 0.0425, z0 + 0.011));
    c.bx([w as f32, 0.085, 0.022], &mat, translate((x0 + x1) * 0.5, 0.0425, z1 - 0.011));
    c.bx([0.022, 0.085, d as f32], &mat, translate(x0 + 0.011, 0.0425, (z0 + z1) * 0.5));
    c.bx([0.022, 0.085, d as f32], &mat, translate(x1 - 0.011, 0.0425, (z0 + z1) * 0.5));
}

/// A recessed ceiling light panel and its warm point light.
#[allow(clippy::too_many_arguments, reason = "a demo helper's parameters mirror the fixture it places")]
fn ceiling_panel(
    c: &mut Ctx,
    x: f64,
    z: f64,
    h: f64,
    panel: &Arc<Material>,
    trim: &Arc<Material>,
    color: [f32; 3],
    intensity: f32,
    range: f32,
) {
    c.bx([0.74, 0.02, 0.74], trim, translate(x, h - 0.008, z));
    c.bx([0.62, 0.02, 0.62], panel, translate(x, h - 0.022, z));
    c.light(Light::point(v3(x, h - 0.36, z), color, intensity, range));
}

// ---------------------------------------------------------------------------
// prop assemblies (from the game's modelled parts)
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments, reason = "a demo helper's parameters mirror the table it builds")]
fn add_table(c: &mut Ctx, x: f64, z: f64, yaw_deg: f64, width: f64, depth: f64, height: f64, top: &Arc<Material>, legs: &Arc<Material>) {
    c.bx([width as f32, 0.045, depth as f32], top, pose(x, height - 0.0225, z, yaw_deg));
    let leg_h = height - 0.045;
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (lx, lz) = local_point(0.0, 0.0, yaw_deg, sx * (width * 0.5 - 0.09), sz * (depth * 0.5 - 0.08));
        c.bx([0.06, leg_h as f32, 0.06], legs, pose(x + lx, leg_h * 0.5, z + lz, yaw_deg));
    }
}

/// A table lamp standing on a surface at y: brass foot and stem, a glowing
/// double-sided shade (an open frustum) and a warm point light inside it.
fn add_table_lamp(c: &mut Ctx, x: f64, y: f64, z: f64) {
    let brass = paint("lamp_brass", [188, 148, 82], 0.3, 1.0);
    c.part("TableLamps__base", &brass, pose(x, y + 0.015, z, 0.0));
    c.part("TableLamps__stem", &brass, pose(x, y + 0.19, z, 0.0));
    let shade = Arc::new(
        Material::new("lamp_shade").base_color_srgb(255, 218, 160).emissive_srgb(255, 204, 138, 2.1).roughness(0.85).double_sided(true),
    );
    let geo = cylinder_geometry(0.10, 0.165, 0.215, 28.0, 1.0, true, 0.0, TAU);
    let mesh = Arc::new(Mesh::from_geo(&geo));
    c.add(mesh, &shade, translate(x, y + 0.445, z));
    c.light(Light::point(v3(x, y + 0.42, z), [1.0, 0.66, 0.37], 2.5, 5.0));
}

/// An old CRT television standing at (x, y, z) with its screen toward local
/// +Z: body, bezel, knobs, rabbit-ear antenna and a glowing screen quad.
fn add_crt(c: &mut Ctx, x: f64, y: f64, z: f64, yaw_deg: f64, scale: f64) {
    let body_m = paint("crt_body", [42, 40, 37], 0.55, 0.0);
    let bezel_m = paint("crt_bezel", [88, 84, 76], 0.42, 0.0);
    let knob_m = paint("crt_knob", [24, 22, 20], 0.5, 0.0);
    let steel_m = paint("crt_antenna", [152, 152, 148], 0.3, 1.0);
    let screen_m = glow("crt_screen", [96, 198, 178], 2.6);
    let mut base = rot_y(yaw_deg);
    let mut s = Mat4::new();
    s.make_scale(scale, scale, scale);
    base.multiply(&s);
    let root = Mat4::mul(&translate(x, y, z), &base);
    c.part("OldCRTTVs__body", &body_m, child(&root, translate(0.0, 0.11, 0.0)));
    c.part("OldCRTTVs__bezel", &bezel_m, child(&root, translate(0.0, 0.012, 0.1225)));
    c.part("OldCRTTVs__knob", &knob_m, child(&root, translate(0.086, -0.072, 0.125)));
    c.part("OldCRTTVs__knob", &knob_m, child(&root, translate(0.104, -0.072, 0.125)));
    c.part("OldCRTTVs__antenna", &steel_m, child(&root, pose_tilt(-0.03, 0.27, -0.04, 0.0, -8.0, 24.0)));
    c.part("OldCRTTVs__antenna", &steel_m, child(&root, pose_tilt(0.03, 0.27, -0.04, 0.0, 8.0, -24.0)));
    let screen = child(&root, translate(-0.004, 0.016, 0.1258));
    c.add(face([-0.094, -0.058, 0.0], [0.188, 0.0, 0.0], [0.0, 0.116, 0.0], 1.0), &screen_m, screen);
    // a faint spill of teal on the wall and table in front of the screen
    let (sx, sz) = local_point(x, z, yaw_deg, 0.0, 0.5 * scale);
    c.light(Light::point(v3(sx, y + 0.2 * scale, sz), [0.22, 0.72, 0.62], 0.9, 2.6));
}

/// The game's metal exit door (frame, leaf, kick plate, lever, closer) with
/// its frame origin at floor level, front toward local +Z.
fn add_exit_door(c: &mut Ctx, x: f64, z: f64, yaw_deg: f64) {
    let base = pose(x, 0.0, z, yaw_deg);
    let frame_m = paint("exit_frame", [46, 58, 48], 0.42, 0.65);
    let leaf_m = paint("exit_leaf", [116, 130, 108], 0.5, 0.25);
    let kick_m = paint("exit_kick", [168, 166, 158], 0.28, 1.0);
    let lever_m = paint("exit_lever", [198, 198, 192], 0.2, 1.0);
    let closer_m = paint("exit_closer", [72, 72, 68], 0.5, 0.55);
    c.part("ExitDoor__frame", &frame_m, base);
    c.part("ExitDoor__leaf", &leaf_m, base);
    c.part("ExitDoor__kickPlate", &kick_m, base);
    c.part("ExitDoor__lever", &lever_m, base);
    c.part("ExitDoor__closer", &closer_m, base);
}

/// A glowing green exit sign above a door and its small green light.
fn add_exit_sign(c: &mut Ctx, x: f64, y: f64, z: f64, yaw_deg: f64) {
    let sign = glow("exit_sign", [76, 240, 132], 3.6);
    let housing = paint("exit_sign_housing", [32, 36, 34], 0.5, 0.5);
    let base = pose(x, y, z, yaw_deg);
    c.bx([0.46, 0.19, 0.05], &housing, base);
    c.bx([0.40, 0.14, 0.016], &sign, child(&base, translate(0.0, 0.0, 0.032)));
    let (lx, lz) = local_point(x, z, yaw_deg, 0.0, 0.42);
    c.light(Light::point(v3(lx, y, lz), [0.28, 1.0, 0.48], 1.5, 4.0));
}

/// A cast-iron radiator mounted on a wall at (x, y, z) (y the body centre).
fn add_radiator(c: &mut Ctx, x: f64, y: f64, z: f64, yaw_deg: f64) {
    let iron = paint("radiator_iron", [92, 88, 80], 0.55, 0.7);
    let base = pose(x, y, z, yaw_deg);
    c.part("Radiators__body", &iron, base);
    for f in 0..8 {
        let lx = -0.31 + f as f64 * 0.085;
        c.part("Radiators__fin", &iron, child(&base, translate(lx, 0.0, 0.06)));
    }
    c.part("Radiators__cap", &iron, child(&base, translate(0.0, 0.255, 0.0)));
}

fn add_trash_can(c: &mut Ctx, x: f64, z: f64, yaw_deg: f64) {
    let steel = paint("trash_steel", [118, 120, 122], 0.36, 0.9);
    let bag = paint("trash_bag", [24, 24, 24], 0.55, 0.0);
    let base = pose(x, 0.0, z, yaw_deg);
    c.part("TrashCans__body", &steel, child(&base, translate(0.0, 0.25, 0.0)));
    c.part("TrashCans__rim", &steel, child(&base, translate(0.0, 0.505, 0.0)));
    c.part("TrashCans__bag", &bag, child(&base, translate(0.0, 0.40, 0.0)));
    c.part("TrashCans__knot", &bag, child(&base, translate(0.0, 0.50, 0.0)));
}

/// A cardboard box centred at height cy.
fn add_box(c: &mut Ctx, x: f64, z: f64, cy: f64, yaw_deg: f64, scale: f64) {
    let card = paint("cardboard", [146, 108, 66], 0.88, 0.0);
    c.part("CardboardBoxes__body", &card, pose_scaled(x, cy, z, yaw_deg, scale, scale, scale));
}

/// A steel locker standing on the floor, front toward local +Z.
fn add_locker(c: &mut Ctx, x: f64, z: f64, yaw_deg: f64, body: &Arc<Material>, handle: &Arc<Material>) {
    let base = pose(x, 0.0, z, yaw_deg);
    c.part("MetalLockers__body", body, child(&base, translate(0.0, 0.80, 0.0)));
    c.part("MetalLockers__handle", handle, child(&base, translate(0.105, 0.78, 0.159)));
    c.part("MetalLockers__handle", handle, child(&base, translate(0.105, 0.60, 0.159)));
}

/// The game's vending machine assembled from its modelled parts (the same
/// placements as game::core_props::vending::model), front toward local +Z.
fn add_vending(c: &mut Ctx, x: f64, z: f64, yaw_deg: f64) {
    let red = paint("vending_red", [136, 38, 34], 0.38, 0.3);
    let trim = paint("vending_trim", [32, 32, 34], 0.5, 0.2);
    let chrome = paint("vending_chrome", [190, 192, 196], 0.2, 1.0);
    let liner = paint("vending_liner", [196, 196, 190], 0.7, 0.0);
    let tray_m = paint("vending_tray", [138, 142, 146], 0.45, 0.85);
    let coil_m = paint("vending_coil", [156, 158, 162], 0.38, 0.9);
    let tube = glow("vending_tube", [214, 236, 255], 5.0);
    let display = glow("vending_display", [90, 255, 170], 3.6);
    let keys = paint("vending_keys", [196, 200, 196], 0.5, 0.0);
    let base = pose(x, 0.0, z, yaw_deg);
    let p = |c: &mut Ctx, name: &'static str, mat: &Arc<Material>, lx: f64, ly: f64, lz: f64| {
        c.part(name, mat, child(&base, translate(lx, ly, lz)));
    };
    p(c, "Vending__cabinet", &red, 0.0, 0.02 + (vm::H - 0.02) * 0.5, -vm::DOOR_T * 0.5);
    p(c, "Vending__door", &red, 0.0, vm::KICK + (vm::H - vm::KICK) * 0.5, vm::FACE - vm::DOOR_T * 0.5);
    p(c, "Vending__glassFrame", &trim, (vm::WIN[0] + vm::WIN[1]) * 0.5, (vm::WIN[2] + vm::WIN[3]) * 0.5, vm::FACE - 0.008);
    p(c, "Vending__liner", &liner, vm::CAB[0], vm::CAB[1], vm::CAB[2]);
    for &ty in vm::TRAY_Y.iter() {
        p(c, "Vending__tray", &tray_m, vm::CAB[0], ty, vm::TRAY_Z);
        for k in [-2.0_f64, -1.0, 0.0, 1.0, 2.0] {
            let cx = vm::CAB[0] + k * 0.112;
            let coil = if ty < 0.6 { "Vending__coilBottle" } else { "Vending__coilChip" };
            p(c, coil, &coil_m, cx, ty + 0.075 + 0.0525, vm::COIL_Z);
        }
    }
    let cx = (vm::COL[0] + vm::COL[1]) * 0.5;
    p(c, "Vending__panel", &trim, cx, (vm::WIN[2] + vm::WIN[3]) * 0.5, vm::FACE - 0.005);
    for i in 0..vm::KEYS.len() {
        let (kx, ky) = vm::key_xy(i);
        p(c, "Vending__key", &keys, kx, ky, vm::PANEL_FACE - 0.006);
    }
    let (ex, ey) = vm::coin_entry_xy();
    p(c, "Vending__coinEntry", &chrome, ex, ey, vm::PANEL_FACE - 0.004);
    let (rx, ry) = vm::return_lever_xy();
    p(c, "Vending__returnLever", &chrome, rx, ry, vm::PANEL_FACE + 0.001);
    let (vx, vy) = vm::validator_xy();
    p(c, "Vending__validator", &trim, vx, vy, vm::PANEL_FACE - 0.012);
    let (qx, qy) = vm::coin_cup_xy();
    p(c, "Vending__coinCup", &trim, qx, qy, vm::PANEL_FACE - 0.020);
    let (bx, by) = ((vm::BIN[0] + vm::BIN[1]) * 0.5, (vm::BIN[2] + vm::BIN[3]) * 0.5);
    p(c, "Vending__bin", &trim, bx, by, vm::FACE - vm::DOOR_T - 0.105);
    p(c, "Vending__kick", &trim, 0.0, 0.02 + (vm::KICK - 0.02) * 0.5, vm::FACE - 0.03);
    for (sx, sz) in [(-1.0_f64, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        p(c, "Vending__foot", &chrome, sx * (vm::W * 0.5 - 0.06), 0.010, sz * (vm::D * 0.5 - 0.08));
    }
    p(c, "Vending__lock", &chrome, vm::COL[1] - 0.040, 0.80, vm::FACE + 0.007);
    // the fluorescent tube across the top of the window, behind the frame
    let (tx, ty, tz) = (vm::CAB[0], vm::WIN[3] - 0.022, vm::FACE - vm::DOOR_T - 0.032);
    c.part("Vending__tube", &tube, child(&base, pose_tilt(tx, ty, tz, 0.0, 0.0, 90.0)));
    // the display's green glow on the selection column
    let (dx, dy, dw, dh) = vm::display_rect();
    let disp = child(&base, translate(dx, dy, vm::FACE + 0.0052));
    c.add(face([-(dw * 0.5) as f32, -(dh * 0.5) as f32, 0.0], [dw as f32, 0.0, 0.0], [0.0, dh as f32, 0.0], 1.0), &display, disp);
    // spill light from the window onto the floor and wall in front
    let (lx, lz) = local_point(x, z, yaw_deg, 0.0, 0.75);
    c.light(Light::point(v3(lx, 1.35, lz), [0.72, 0.9, 1.0], 1.9, 5.0));
}

// ---------------------------------------------------------------------------
// set 1: the lobby
// ---------------------------------------------------------------------------

fn lobby(surfaces: &mut Surfaces, props: &mut Props, seed: u64) -> SetScene {
    let mut c = Ctx::new(surfaces, props);
    let (x0, x1, z0, z1, h) = (-5.0, 5.0, -6.0, 2.0, 3.0);
    let carpet = tex_mat(c.surfaces, "carpet", [1.7, 1.7], [1.22, 0.92, 0.46]);
    let wall = twotone_mat(c.surfaces);
    let ceiling = tex_mat(c.surfaces, "plaster", [3.2, 3.2], [2.3, 2.15, 1.75]);
    add_floor(&mut c, &carpet, x0, x1, z0, z1, 0.0);
    add_ceiling(&mut c, &ceiling, x0, x1, z0, z1, h);
    add_walls(&mut c, &wall, x0, x1, z0, z1, h);
    add_skirting(&mut c, x0, x1, z0, z1);

    // ceiling panels: four warm fluorescents
    let panel = glow("panel_warm", [255, 240, 205], 6.5);
    let trim = paint("panel_trim", [176, 168, 150], 0.5, 0.3);
    for (px, pz) in [(-2.6, -0.9), (2.4, -0.9), (-2.6, -4.3), (2.4, -4.3)] {
        ceiling_panel(&mut c, px, pz, h, &panel, &trim, [1.0, 0.88, 0.66], 5.2, 9.0);
    }

    // the long table with its lamp and CRT
    let wood = paint("table_wood", [88, 60, 35], 0.38, 0.05);
    let iron = paint("table_iron", [38, 36, 34], 0.45, 0.8);
    let (tx, tz, tyaw, th) = (-2.85, -1.4, 7.0, 0.76);
    add_table(&mut c, tx, tz, tyaw, 1.55, 0.78, th, &wood, &iron);
    let (lx, lz) = local_point(tx, tz, tyaw, -0.48, 0.02);
    add_table_lamp(&mut c, lx, th, lz);
    let (cx, cz) = local_point(tx, tz, tyaw, 0.30, -0.02);
    add_crt(&mut c, cx, th, cz, tyaw - 20.0, 1.45);

    // a warm shadowed spot over the table: shadows and a visible cone in the dust
    let (sx, sz) = local_point(tx, tz, tyaw, -0.1, 0.12);
    c.light(
        Light::spot(v3(sx - 0.25, 2.92, sz + 0.1), v3(tx, 0.55, tz - 0.05), [1.0, 0.72, 0.44], 15.0, 8.0, 20.0, 42.0).with_shadow(true),
    );

    // lockers against the back wall right of the radiator
    let handle = paint("locker_handle", [178, 180, 178], 0.25, 1.0);
    let locker_mats = [paint("locker_green", [104, 118, 106], 0.42, 0.65), paint("locker_slate", [90, 104, 124], 0.42, 0.65)];
    for i in 0..5 {
        let body = &locker_mats[i % 2];
        add_locker(&mut c, 2.35 + i as f64 * 0.305, -4.83, 0.0, body, &handle);
    }

    // exit door and sign on the back wall, radiator beside it
    add_exit_door(&mut c, -1.75, -5.93, 0.0);
    add_exit_sign(&mut c, -1.75, 2.44, -5.90, 0.0);
    add_radiator(&mut c, 1.55, 0.35, -5.94, 0.0);

    // cardboard boxes by the right wall, one stacked; a trash can near the front
    add_box(&mut c, 4.05, -4.1, 0.15, 16.0, 1.0);
    add_box(&mut c, 3.72, -3.68, 0.132, -24.0, 0.88);
    add_box(&mut c, 4.03, -4.09, 0.428, 40.0, 0.85);
    add_trash_can(&mut c, 4.25, 0.55, 20.0);

    // dust in the air
    let dust = ParticleSystem::dust(v3(-0.8, 1.55, -2.2), v3(4.2, 1.25, 3.4), 260, (seed as u32) ^ 0x0010_bb1e)
        .color([1.0, 0.92, 0.78], 0.4)
        .size(0.006);
    c.particles(dust);

    let environment = Environment {
        ambient_sky: [0.42, 0.34, 0.20],
        ambient_ground: [0.10, 0.075, 0.045],
        ambient_intensity: 0.42,
        background: [0.006, 0.006, 0.004],
        fog_color: [0.11, 0.092, 0.058],
        fog_density: 0.022,
        fog_anisotropy: 0.55,
        fog_max_distance: 26.0,
        ambient: [0.0, 0.0, 0.0],
        hemisphere_dir: [0.0, 1.0, 0.0],
        light_map: None,
    };
    let post = PostSettings {
        exposure: 1.18,
        bloom_intensity: 0.5,
        bloom_threshold: 0.85,
        vignette: 0.36,
        contrast: 1.06,
        saturation: 1.04,
        temperature: 0.16,
        ssr_intensity: 0.75,
        ssao_radius: 0.55,
        ssao_intensity: 1.15,
    };
    let settings = frame_settings(environment, post, 2.0);
    let shots = vec![
        ShotView {
            name: "lobby_wide",
            note: "twotone walls, carpet, ceiling panels, lockers and the table under a shadowed spot",
            camera: cam([2.05, 1.62, 1.5], [-0.6, 1.12, -4.05], 66.0),
            settings: settings.clone(),
        },
        ShotView {
            name: "lobby_crt",
            note: "table lamp, CRT, contact shadows on wood and carpet; the shadowed spot's cone in dust",
            camera: cam([-1.15, 1.3, 0.45], [-2.85, 0.9, -1.35], 46.0),
            settings: settings.clone(),
        },
        ShotView {
            name: "lobby_door",
            note: "exit door and green sign, radiator, lockers at the back wall",
            camera: cam([0.35, 1.5, -2.0], [-1.55, 1.15, -5.95], 56.0),
            settings,
        },
    ];
    SetScene { name: "lobby", scene: c.scene, shots }
}

// ---------------------------------------------------------------------------
// set 2: the facility
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments, reason = "a demo helper's parameters mirror the pipe run it builds")]
fn add_pipe_x(
    c: &mut Ctx,
    mat: &Arc<Material>,
    flange_mat: &Arc<Material>,
    y: f64,
    z: f64,
    len: f64,
    x_centre: f64,
    radius: f32,
    flange_radius: f32,
    flange_len: f32,
    flanges: &[f64],
) {
    let mesh = cylinder_mesh(radius, len as f32, 22, 1.0);
    c.add(mesh, mat, pose_tilt(x_centre, y, z, 0.0, 0.0, 90.0));
    for fx in flanges {
        let fm = cylinder_mesh(flange_radius, flange_len, 22, 1.0);
        c.add(fm, flange_mat, pose_tilt(x_centre + fx, y, z, 0.0, 0.0, 90.0));
    }
}

fn add_barrel(c: &mut Ctx, x: f64, z: f64, mat: &Arc<Material>, rim: &Arc<Material>) {
    c.cyl(0.29, 0.88, 26, mat, translate(x, 0.44, z));
    c.cyl(0.306, 0.045, 26, rim, translate(x, 0.25, z));
    c.cyl(0.306, 0.045, 26, rim, translate(x, 0.63, z));
}

fn facility(surfaces: &mut Surfaces, props: &mut Props, seed: u64) -> SetScene {
    let mut c = Ctx::new(surfaces, props);
    let (x0, x1, z0, z1, h) = (-4.5, 4.5, -6.85, 2.6, 4.2);
    let floor = photo_mat(c.surfaces, "concrete_floor", [1.0 / 3.0, 1.0 / 3.0], [0.0, 0.0], [0.62, 0.64, 0.68], 0.22, 0.0);
    let wall = tex_mat(c.surfaces, "concrete", [2.4, 2.4], [0.62, 0.65, 0.70]);
    let brick = photo_mat(c.surfaces, "station_brick", [1.0 / 6.0, -1.0 / 4.5], [0.0, (h / 4.5) as f32], [1.0, 1.0, 1.0], 0.78, 0.0);
    let ceiling = tex_mat(c.surfaces, "concrete", [3.6, 3.6], [0.30, 0.32, 0.36]);
    add_floor(&mut c, &floor, x0, x1, z0, z1, 0.0);
    add_ceiling(&mut c, &ceiling, x0, x1, z0, z1, h);
    c.quad(&brick, [x0, 0.0, z0], [x1 - x0, 0.0, 0.0], [0.0, h, 0.0]);
    c.quad(&wall, [x1, 0.0, z1], [x0 - x1, 0.0, 0.0], [0.0, h, 0.0]);
    c.quad(&wall, [x0, 0.0, z1], [0.0, 0.0, z0 - z1], [0.0, h, 0.0]);
    c.quad(&wall, [x1, 0.0, z0], [0.0, 0.0, z1 - z0], [0.0, h, 0.0]);

    // ceiling beams
    let beam = paint("ceiling_beam", [36, 38, 42], 0.5, 0.8);
    for bz in [-0.5, -2.7, -4.9] {
        c.bx([9.0, 0.24, 0.14], &beam, translate(0.0, 4.05, bz));
    }

    // puddles: thin dark mirrors that drive the screen-space reflections
    let water = paint("puddle_water", [24, 30, 36], 0.045, 0.0);
    for (px, pz, sx, sz) in
        [(-1.0, -2.4, 1.6, 1.0), (1.6, -3.6, 1.2, 0.8), (-2.6, 0.3, 0.9, 1.4), (0.4, 0.9, 1.0, 0.55), (2.9, 0.8, 0.7, 0.9)]
    {
        let disc = cylinder_mesh(1.0, 0.012, 40, 1.0);
        c.add(disc, &water, pose_scaled(px, 0.004, pz, 0.0, sx, 1.0, sz));
    }

    // the blast door in the brick wall
    let frame_m = paint("blast_frame", [116, 128, 104], 0.5, 0.35);
    let dark_steel = paint("blast_dark_steel", [54, 56, 60], 0.42, 0.85);
    let leaf_m = paint("blast_leaf", [104, 116, 94], 0.52, 0.3);
    let pins_m = paint("blast_pins", [178, 180, 184], 0.22, 1.0);
    let seal_m = paint("blast_seal", [16, 16, 16], 0.85, 0.0);
    let door_base = pose(-1.5, 0.0, -6.6, 0.0);
    let (ax, az) = BlastDoor::axis();
    let leaf_base = child(&door_base, translate(ax, 0.0, az));
    c.part("BlastDoor__frame", &frame_m, door_base);
    c.part("BlastDoor__sill", &dark_steel, door_base);
    c.part("BlastDoor__leaf", &leaf_m, leaf_base);
    c.part("BlastDoor__rim", &dark_steel, leaf_base);
    c.part("BlastDoor__pins", &pins_m, leaf_base);
    c.part("BlastDoor__levers", &dark_steel, leaf_base);
    c.part("BlastDoor__seal", &seal_m, leaf_base);

    // pipes along the ceiling: iron main, copper line, yellow line, a vertical
    // riser with a red valve wheel and a wall run along the left wall
    let iron_pipe = paint("pipe_iron", [48, 46, 44], 0.55, 0.85);
    let iron_flange = paint("pipe_flange", [64, 62, 58], 0.45, 0.9);
    add_pipe_x(&mut c, &iron_pipe, &iron_flange, 3.55, -3.35, 8.8, 0.0, 0.14, 0.19, 0.09, &[-3.9, -2.2, -0.5, 1.2, 2.9, 4.0]);
    let copper = paint("pipe_copper", [176, 100, 62], 0.3, 1.0);
    let bronze = paint("pipe_bronze", [130, 82, 48], 0.35, 1.0);
    add_pipe_x(&mut c, &copper, &bronze, 3.16, -3.68, 8.4, 0.0, 0.075, 0.105, 0.06, &[-3.5, -1.5, 0.5, 2.5, 3.8]);
    let yellow = paint("pipe_yellow", [196, 152, 42], 0.5, 0.15);
    let yellow_flange = paint("pipe_yellow_flange", [140, 106, 30], 0.5, 0.3);
    add_pipe_x(&mut c, &yellow, &yellow_flange, 3.9, -2.95, 5.2, -0.8, 0.06, 0.085, 0.05, &[-2.3, -0.8, 0.7, 1.7]);
    // hanger rods
    for hx in [-3.2, 0.2, 3.2] {
        c.cyl(0.012, 0.51, 10, &dark_steel, translate(hx, 3.945, -3.35));
    }
    for hx in [-2.0, 1.5] {
        c.cyl(0.012, 0.965, 10, &dark_steel, translate(hx, 3.72, -3.68));
    }
    // riser and valve
    let grey_pipe = paint("pipe_grey", [96, 100, 104], 0.45, 0.85);
    c.cyl(0.11, 4.2, 22, &grey_pipe, translate(3.86, 2.1, -3.1));
    for fy in [0.35, 1.25, 2.15, 3.05, 3.95] {
        c.cyl(0.155, 0.07, 22, &iron_flange, translate(3.86, fy, -3.1));
    }
    let valve_red = paint("valve_red", [172, 38, 30], 0.4, 0.35);
    c.torus(0.17, 0.026, &valve_red, pose_tilt(3.72, 1.25, -3.1, 90.0, 0.0, 0.0));
    c.cyl(0.028, 0.16, 14, &iron_flange, pose_tilt(3.79, 1.25, -3.1, 0.0, 0.0, 90.0));
    // wall run on the left wall
    let wall_pipe = cylinder_mesh(0.085, 6.8, 20, 1.0);
    c.add(wall_pipe, &grey_pipe, pose_tilt(-4.3, 2.5, -2.2, 0.0, 90.0, 0.0));
    for bz in [-4.8, -2.2, 0.4] {
        c.bx([0.14, 0.05, 0.08], &dark_steel, translate(-4.36, 2.5, bz));
    }
    // the copper line's steam nozzle
    c.cyl(0.04, 0.42, 14, &copper, translate(2.25, 2.95, -3.68));

    // high-bay sodium lamp
    let lamp_shade = paint("highbay_shade", [48, 50, 52], 0.38, 0.9);
    let bulb = glow("highbay_bulb", [255, 190, 105], 7.0);
    let hb = pose(1.7, 4.08, -3.0, 0.0);
    c.part("Lamp__highBay", &lamp_shade, hb);
    c.part("Lamp__highBayBulb", &bulb, hb);
    c.light(Light::spot(v3(1.7, 3.25, -3.0), v3(1.7, 0.0, -3.0), [1.0, 0.72, 0.38], 22.0, 10.0, 30.0, 62.0).with_shadow(true));

    // red emergency spot throwing a shaft onto the blast door
    let beacon = glow("beacon_red", [255, 30, 16], 4.2);
    c.bx([0.14, 0.10, 0.16], &beacon, translate(-3.05, 4.09, -4.55));
    c.bx([0.06, 0.06, 0.45], &dark_steel, translate(-3.05, 4.14, -4.78));
    c.light(Light::spot(v3(-3.05, 4.02, -4.55), v3(-1.35, 0.7, -6.3), [1.0, 0.10, 0.05], 26.0, 9.0, 12.0, 28.0).with_shadow(true));
    c.light(Light::point(v3(-2.95, 3.9, -4.4), [1.0, 0.14, 0.07], 1.4, 4.0));

    // a cool work light by the blast door, and the cool fill from the front
    c.light(Light::point(v3(-1.25, 2.7, -4.5), [0.62, 0.78, 1.0], 3.4, 7.0));
    c.light(Light::point(v3(0.6, 3.5, 1.6), [0.5, 0.64, 1.0], 5.0, 13.0));

    // generator with glowing vents, embers and a welcome orange pool
    let gen_mat = paint("generator", [52, 56, 52], 0.5, 0.65);
    c.bx([0.92, 0.82, 0.74], &gen_mat, translate(-3.72, 0.41, -3.05));
    c.bx([0.98, 0.06, 0.80], &dark_steel, translate(-3.72, 0.85, -3.05));
    let vent = glow("generator_vent", [255, 128, 36], 3.8);
    for vy in [0.33, 0.48, 0.63] {
        c.bx([0.02, 0.05, 0.44], &vent, translate(-3.252, vy, -3.05));
    }
    c.light(Light::point(v3(-2.85, 0.56, -3.05), [1.0, 0.46, 0.16], 3.2, 4.5));
    c.particles(
        ParticleSystem::embers(v3(-3.05, 0.82, -3.05), v3(0.18, 0.22, 0.28), 70, (seed as u32) ^ 0x00e3_be05)
            .color([1.0, 0.45, 0.12], 2.8)
            .size(0.02),
    );

    // steam from the nozzle: a soft rising column under the high bay
    c.particles(
        ParticleSystem::steam(v3(2.25, 2.45, -3.5), v3(0.14, 0.22, 0.14), 180, (seed as u32) ^ 0x0057_ea11)
            .color([0.62, 0.68, 0.74], 0.34)
            .size(0.55),
    );

    // barrels on the right
    let barrel_blue = paint("barrel_blue", [40, 60, 84], 0.5, 0.6);
    let barrel_rust = paint("barrel_rust", [100, 62, 38], 0.72, 0.35);
    let barrel_green = paint("barrel_green", [44, 70, 66], 0.52, 0.55);
    let barrel_rim = paint("barrel_rim", [28, 30, 32], 0.45, 0.8);
    add_barrel(&mut c, 3.45, -0.4, &barrel_blue, &barrel_rim);
    add_barrel(&mut c, 3.94, 0.02, &barrel_rust, &barrel_rim);
    add_barrel(&mut c, 3.15, 0.22, &barrel_green, &barrel_rim);

    let environment = Environment {
        ambient_sky: [0.10, 0.12, 0.16],
        ambient_ground: [0.03, 0.03, 0.035],
        ambient_intensity: 0.42,
        background: [0.003, 0.004, 0.006],
        fog_color: [0.045, 0.055, 0.065],
        fog_density: 0.038,
        fog_anisotropy: 0.72,
        fog_max_distance: 24.0,
        ambient: [0.0, 0.0, 0.0],
        hemisphere_dir: [0.0, 1.0, 0.0],
        light_map: None,
    };
    let post = PostSettings {
        exposure: 1.25,
        bloom_intensity: 0.55,
        bloom_threshold: 0.85,
        vignette: 0.38,
        contrast: 1.07,
        saturation: 1.02,
        temperature: -0.05,
        ssr_intensity: 1.35,
        ssao_radius: 0.6,
        ssao_intensity: 1.25,
    };
    let settings = frame_settings(environment, post, 3.0);
    let shots = vec![
        ShotView {
            name: "facility_wide",
            note: "wet concrete, brick wall, blast door, pipes, red shaft and orange generator glow in fog",
            camera: cam([-3.0, 1.8, 2.15], [0.1, 1.5, -6.2], 60.0),
            settings: settings.clone(),
        },
        ShotView {
            name: "facility_floor",
            note: "low angle over the puddles: screen-space reflections, high-bay pool, steam",
            camera: cam([2.1, 0.46, 1.15], [-0.5, 1.25, -4.7], 58.0),
            settings: settings.clone(),
        },
        ShotView {
            name: "facility_pipes",
            note: "pipes, flanges, valve wheel, high bay and the steam column",
            camera: cam([-0.35, 1.6, 0.55], [2.3, 2.8, -2.9], 55.0),
            settings: settings.clone(),
        },
        ShotView {
            name: "facility_door",
            note: "the blast door lit by the red emergency spot through the fog",
            camera: cam([-1.45, 1.35, -2.3], [-1.5, 1.1, -6.8], 48.0),
            settings,
        },
    ];
    SetScene { name: "facility", scene: c.scene, shots }
}

// ---------------------------------------------------------------------------
// set 3: the material showroom
// ---------------------------------------------------------------------------

fn materials(surfaces: &mut Surfaces, props: &mut Props, seed: u64) -> SetScene {
    let mut c = Ctx::new(surfaces, props);
    let (x0, x1, z0, z1, h) = (-4.5, 4.5, -4.6, 4.8, 3.4);
    let floor = paint("studio_floor", [64, 72, 86], 0.09, 0.2);
    let wall = tex_mat(c.surfaces, "plaster", [3.2, 3.2], [0.30, 0.31, 0.36]);
    let ceiling = tex_mat(c.surfaces, "concrete", [2.8, 2.8], [0.22, 0.23, 0.27]);
    add_floor(&mut c, &floor, x0, x1, z0, z1, 0.0);
    add_ceiling(&mut c, &ceiling, x0, x1, z0, z1, h);
    add_walls(&mut c, &wall, x0, x1, z0, z1, h);

    // plinth for the spheres
    let plinth = paint("plinth", [50, 52, 58], 0.32, 0.35);
    let plinth_top = paint("plinth_top", [62, 64, 70], 0.26, 0.4);
    c.bx([6.2, 0.15, 0.86], &plinth, translate(0.0, 0.075, -1.55));
    c.bx([6.3, 0.02, 0.94], &plinth_top, translate(0.0, 0.16, -1.55));

    // six PBR spheres
    let sphere = sphere_mesh(0.25, 48, 32);
    let clay = paint("sphere_clay", [162, 92, 62], 0.93, 0.0);
    let red = paint("sphere_red", [182, 26, 22], 0.10, 0.0);
    let gold = paint("sphere_gold", [255, 196, 82], 0.16, 1.0);
    let steel = tex_mat(c.surfaces, "steel_grain", [0.42, 0.42], [2.9, 2.9, 2.95]);
    let copper = paint("sphere_copper", [204, 112, 66], 0.24, 1.0);
    let ember = glow("sphere_emissive", [255, 118, 42], 4.2);
    let mats = [clay, red, gold, steel, copper, ember];
    for (i, m) in mats.iter().enumerate() {
        let sx = -1.9 + i as f64 * 0.76;
        c.add(sphere.clone(), m, translate(sx, 0.42, -1.55));
    }

    // a shelf of eight surface panels
    let shelf = paint("panel_shelf", [38, 40, 44], 0.4, 0.3);
    c.bx([6.2, 0.42, 0.30], &shelf, translate(0.0, 0.21, -4.1));
    let panels: [Arc<Material>; 8] = [
        tex_mat(c.surfaces, "carpet", [1.7, 1.7], [1.22, 0.92, 0.46]),
        tex_mat(c.surfaces, "plaster", [3.2, 3.2], [2.1, 1.9, 1.5]),
        photo_mat(c.surfaces, "twotone", [0.30, -0.42], [0.08, 0.99], [1.0, 0.98, 0.93], 0.82, 0.0),
        tex_mat(c.surfaces, "concrete", [2.4, 2.4], [0.86, 0.89, 0.94]),
        photo_mat(c.surfaces, "station_brick", [0.30, -0.32], [0.12, 0.96], [1.0, 1.0, 1.0], 0.78, 0.0),
        tex_mat(c.surfaces, "steel_grain", [0.6, 0.6], [2.6, 2.6, 2.65]),
        photo_mat(c.surfaces, "panel", [0.26, -0.30], [0.10, 0.98], [1.0, 1.0, 1.0], 0.55, 0.0),
        tex_mat(c.surfaces, "paper", [1.2, 1.2], [2.4, 2.3, 2.0]),
    ];
    for (i, m) in panels.iter().enumerate() {
        let px = -2.45 + i as f64 * 0.70;
        c.bx([0.72, 1.35, 0.08], m, translate(px, 1.095, -4.10));
    }

    // lights: a cool key spot, a warm rim spot (both shadowed), a panel wash,
    // a soft fill and a warm kicker near the emissive sphere
    c.light(Light::spot(v3(-2.6, 3.15, 1.9), v3(0.0, 0.45, -1.55), [0.86, 0.93, 1.0], 28.0, 12.0, 20.0, 38.0).with_shadow(true));
    c.light(Light::spot(v3(2.9, 2.75, -3.35), v3(0.2, 0.5, -1.55), [1.0, 0.62, 0.34], 22.0, 10.0, 16.0, 36.0).with_shadow(true));
    c.light(Light::spot(v3(0.0, 3.2, -0.8), v3(0.0, 1.1, -4.1), [0.95, 0.95, 1.0], 10.0, 8.0, 26.0, 48.0));
    c.light(Light::point(v3(0.0, 2.7, 2.4), [0.55, 0.62, 0.85], 3.2, 10.0));
    c.light(Light::point(v3(2.35, 0.95, -1.15), [1.0, 0.45, 0.18], 1.6, 3.5));

    c.particles(
        ParticleSystem::dust(v3(0.0, 1.5, -1.0), v3(3.6, 1.3, 2.4), 170, (seed as u32) ^ 0x003a_7e00)
            .color([1.0, 0.9, 0.76], 0.34)
            .size(0.005),
    );

    let environment = Environment {
        ambient_sky: [0.14, 0.16, 0.21],
        ambient_ground: [0.04, 0.045, 0.055],
        ambient_intensity: 0.45,
        background: [0.004, 0.004, 0.006],
        fog_color: [0.03, 0.036, 0.05],
        fog_density: 0.008,
        fog_anisotropy: 0.5,
        fog_max_distance: 28.0,
        ambient: [0.0, 0.0, 0.0],
        hemisphere_dir: [0.0, 1.0, 0.0],
        light_map: None,
    };
    let post = PostSettings {
        exposure: 1.25,
        bloom_intensity: 0.5,
        bloom_threshold: 0.9,
        vignette: 0.3,
        contrast: 1.08,
        saturation: 1.05,
        temperature: 0.0,
        ssr_intensity: 1.4,
        ssao_radius: 0.5,
        ssao_intensity: 1.25,
    };
    let settings = frame_settings(environment, post, 2.0);
    let shots = vec![
        ShotView {
            name: "materials_row",
            note: "six spheres (clay, gloss dielectric, gold, textured steel, copper, emissive) and eight photographed surface panels",
            camera: cam([0.0, 1.32, 3.55], [0.0, 0.82, -1.55], 42.0),
            settings: settings.clone(),
        },
        ShotView {
            name: "materials_close",
            note: "close on clay, gloss red and gold: SSAO contact shadows, reflections in the floor",
            camera: cam([-1.7, 0.86, 0.05], [-0.75, 0.55, -1.55], 40.0),
            settings: settings.clone(),
        },
        ShotView {
            name: "materials_sheen",
            note: "from the right: copper and steel sheen, emissive sphere bloom, floor reflection of the panels",
            camera: cam([3.6, 1.1, 2.6], [-0.4, 0.8, -1.6], 40.0),
            settings,
        },
    ];
    SetScene { name: "materials", scene: c.scene, shots }
}

// ---------------------------------------------------------------------------
// set 4: the seeded gallery
// ---------------------------------------------------------------------------

fn gallery(surfaces: &mut Surfaces, props: &mut Props, seed: u64) -> SetScene {
    let mut c = Ctx::new(surfaces, props);
    let mut rnd = Rng::new(seed ^ 0x5eed_cafe);
    let (x0, x1, z0, z1, h) = (-5.0, 5.0, -5.0, 5.0, 3.3);
    let floor = photo_mat(c.surfaces, "concrete_floor", [1.0 / 3.0, 1.0 / 3.0], [0.0, 0.0], [0.95, 0.86, 0.69], 0.28, 0.0);
    let wall = tex_mat(c.surfaces, "plaster", [3.2, 3.2], [2.05, 1.88, 1.5]);
    let ceiling = tex_mat(c.surfaces, "concrete", [3.4, 3.4], [0.5, 0.47, 0.42]);
    add_floor(&mut c, &floor, x0, x1, z0, z1, 0.0);
    add_ceiling(&mut c, &ceiling, x0, x1, z0, z1, h);
    add_walls(&mut c, &wall, x0, x1, z0, z1, h);
    add_skirting(&mut c, x0, x1, z0, z1);

    // ceiling panels (jittered by the seed) with warm points
    let panel = glow("panel_warm", [255, 232, 190], 6.0);
    let trim = paint("panel_trim", [168, 158, 138], 0.5, 0.3);
    for (bx, bz) in [(-2.5, -2.3), (1.2, -2.3), (-2.5, 1.5), (1.4, 1.7)] {
        let px = bx + rnd.signed(0.22);
        let pz = bz + rnd.signed(0.22);
        ceiling_panel(&mut c, px, pz, h, &panel, &trim, [1.0, 0.84, 0.60], 5.0, 9.5);
    }

    // seeded lockers against the back wall
    let locker_palette: [[u8; 3]; 6] = [[86, 98, 88], [74, 86, 102], [110, 84, 84], [152, 146, 128], [128, 108, 72], [66, 104, 102]];
    let ca = locker_palette[rnd.pick(6)];
    let cb = locker_palette[rnd.pick(6)];
    let la = paint("gallery_locker_a", ca, 0.42, 0.7);
    let lb = paint("gallery_locker_b", cb, 0.42, 0.7);
    let handle = paint("locker_handle", [178, 180, 178], 0.25, 1.0);
    let locker_count = 4 + rnd.pick(4);
    let locker_x0 = -2.65 + rnd.range(-0.15, 0.2);
    for i in 0..locker_count {
        let mat = if i % 2 == 0 { &la } else { &lb };
        add_locker(&mut c, locker_x0 + i as f64 * 0.305, -4.83, 0.0, mat, &handle);
    }

    // vending machine on the back wall, its tube and display alight
    add_vending(&mut c, 3.05, -4.55, 0.0);

    // two tables with lamps and CRTs
    let wood = paint("table_wood", [88, 60, 35], 0.38, 0.05);
    let iron = paint("table_iron", [38, 36, 34], 0.45, 0.8);
    let (t1x, t1z, t1yaw, th) = (-3.1, -3.0, 9.0_f64, 0.76);
    add_table(&mut c, t1x, t1z, t1yaw, 1.5, 0.78, th, &wood, &iron);
    let (lx, lz) = local_point(t1x, t1z, t1yaw, -0.47, 0.03);
    add_table_lamp(&mut c, lx, th, lz);
    let (cx, cz) = local_point(t1x, t1z, t1yaw, 0.30, -0.04);
    add_crt(&mut c, cx, th, cz, t1yaw - 16.0, 1.4);
    let (t2x, t2z, t2yaw) = (-2.0, 1.6, -14.0_f64);
    add_table(&mut c, t2x, t2z, t2yaw, 1.35, 0.74, th, &wood, &iron);
    let (lx, lz) = local_point(t2x, t2z, t2yaw, 0.38, 0.02);
    add_table_lamp(&mut c, lx, th, lz);
    let (cx, cz) = local_point(t2x, t2z, t2yaw, -0.27, 0.0);
    add_crt(&mut c, cx, th, cz, t2yaw - 8.0, 1.35);

    // exit door on the right wall (front toward -X: yaw -90)
    add_exit_door(&mut c, 4.92, 1.7, -90.0);
    add_exit_sign(&mut c, 4.87, 2.44, 1.7, -90.0);

    // radiator and hall side table on the left wall (front toward +X: yaw 90)
    add_radiator(&mut c, -4.92, 0.35, -1.4, 90.0);
    add_hall_side_table(&mut c, -4.72, 0.9, 90.0);

    // seeded cardboard boxes, one stacked
    let mut first = (0.0, 0.0, 1.0);
    for i in 0..4 {
        let bx = 0.7 + rnd.range(0.0, 1.7);
        let bz = -3.6 + rnd.range(0.0, 1.9);
        let yaw = rnd.range(0.0, 90.0);
        let scale = rnd.range(0.82, 1.12);
        if i == 0 {
            first = (bx, bz, scale);
        }
        add_box(&mut c, bx, bz, 0.15 * scale, yaw, scale);
    }
    let top_scale = rnd.range(0.58, 0.76);
    let stack_x = first.0 + rnd.signed(0.04);
    let stack_z = first.1 + rnd.signed(0.04);
    add_box(&mut c, stack_x, stack_z, 0.30 * first.2 + 0.15 * top_scale, rnd.range(0.0, 180.0), top_scale);

    add_trash_can(&mut c, 4.25, 0.35, 25.0);
    add_trash_can(&mut c, -4.3, 3.4, -40.0);

    // a central warm shadowed spot, a seeded accent colour on the open floor
    let spot_x = rnd.range(-0.8, 0.8);
    let spot_z = rnd.range(-0.8, 0.8);
    c.light(
        Light::spot(v3(spot_x, 3.12, spot_z), v3(spot_x + rnd.signed(0.6), 0.2, spot_z - 1.0), [1.0, 0.76, 0.46], 13.0, 9.0, 24.0, 48.0)
            .with_shadow(true),
    );
    let accents: [[f32; 3]; 3] = [[1.0, 0.58, 0.22], [0.22, 0.82, 0.9], [0.95, 0.32, 0.68]];
    let accent = accents[rnd.pick(3)];
    c.light(Light::point(v3(rnd.range(-0.8, 0.8), 2.55, rnd.range(-0.6, 0.6)), accent, 3.2, 7.5));

    c.particles(
        ParticleSystem::dust(v3(0.0, 1.6, -0.2), v3(4.4, 1.4, 4.2), 280, (seed as u32) ^ 0x9a11_e4e0)
            .color([1.0, 0.9, 0.76], 0.36)
            .size(0.006),
    );

    let environment = Environment {
        ambient_sky: [0.36, 0.30, 0.20],
        ambient_ground: [0.09, 0.07, 0.05],
        ambient_intensity: 0.45,
        background: [0.005, 0.005, 0.004],
        fog_color: [0.095, 0.082, 0.06],
        fog_density: 0.024,
        fog_anisotropy: 0.55,
        fog_max_distance: 25.0,
        ambient: [0.0, 0.0, 0.0],
        hemisphere_dir: [0.0, 1.0, 0.0],
        light_map: None,
    };
    let post = PostSettings {
        exposure: 1.16,
        bloom_intensity: 0.5,
        bloom_threshold: 0.85,
        vignette: 0.35,
        contrast: 1.05,
        saturation: 1.04,
        temperature: 0.12,
        ssr_intensity: 1.0,
        ssao_radius: 0.55,
        ssao_intensity: 1.12,
    };
    let settings = frame_settings(environment, post, 2.0);
    let shots = vec![
        ShotView {
            name: "gallery_wide",
            note: "the seeded room: lockers, tables, exit door, boxes, panels and accent light",
            camera: cam([1.65, 1.66, 4.15], [-0.7, 1.12, -2.6], 64.0),
            settings: settings.clone(),
        },
        ShotView {
            name: "gallery_alt",
            note: "across the room toward the vending machine, boxes and lockers",
            camera: cam([-3.85, 1.45, -0.7], [2.7, 1.05, -3.9], 56.0),
            settings: settings.clone(),
        },
        ShotView {
            name: "gallery_vending",
            note: "the vending machine assembled from the game's modelled parts: cabinet, door, window, trays, coils, keys, tube",
            camera: cam([1.42, 1.36, -2.0], [3.05, 1.1, -4.55], 44.0),
            settings,
        },
    ];
    SetScene { name: "gallery", scene: c.scene, shots }
}

/// The hall side table assembly (top, four legs, drawer, trim, knob and a
/// vase) against a wall, front toward local +Z.
fn add_hall_side_table(c: &mut Ctx, x: f64, z: f64, yaw_deg: f64) {
    let wood = paint("sidetable_wood", [96, 68, 42], 0.42, 0.05);
    let brass = paint("sidetable_brass", [186, 150, 84], 0.28, 1.0);
    let ceramic = paint("sidetable_vase", [156, 166, 152], 0.25, 0.0);
    let paper = paint("sidetable_envelope", [226, 218, 196], 0.85, 0.0);
    let base = pose(x, 0.0, z, yaw_deg);
    let p = |c: &mut Ctx, name: &'static str, mat: &Arc<Material>, lx: f64, ly: f64, lz: f64| {
        c.part(name, mat, child(&base, translate(lx, ly, lz)));
    };
    p(c, "HallSideTables__top", &wood, 0.0, 0.72, 0.0);
    for (lx, lz) in [(-0.205, -0.075), (0.205, -0.075), (-0.205, 0.075), (0.205, 0.075)] {
        p(c, "HallSideTables__leg", &wood, lx, 0.355, lz);
    }
    p(c, "HallSideTables__trim", &wood, 0.0, 0.707, 0.0);
    p(c, "HallSideTables__drawer", &wood, 0.0, 0.655, 0.1215);
    p(c, "HallSideTables__knob", &brass, 0.0, 0.655, 0.125);
    p(c, "HallSideTables__vase", &ceramic, 0.11, 0.781, 0.0);
    p(c, "HallSideTables__envelope", &paper, -0.08, 0.7315, 0.03);
}
