//! Geometry the demo builds itself (faces, boxes, cylinders) plus the game's
//! prop parts, converted from `Geo` into `gfx::Mesh`.

use engine::dmath::DMath;
use engine::geometry::{sphere_geometry, torus_geometry};
use engine::gfx::scene::{Mesh, MeshVertex};
use game::assets::props::prop_part_as_modelled;
use std::collections::HashMap;
use std::f64::consts::TAU;
use std::sync::Arc;

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Append a front-facing (counter-clockwise) quad from corner `o` with edge
/// vectors `u` and `v`; UVs are in metres times `density`.
pub fn push_face(verts: &mut Vec<MeshVertex>, idx: &mut Vec<u32>, o: [f32; 3], u: [f32; 3], v: [f32; 3], density: f32) {
    let n = cross(u, v);
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
    let normal = [n[0] / len, n[1] / len, n[2] / len];
    let lu = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt() * density;
    let lv = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() * density;
    let base = verts.len() as u32;
    let corner = |a: f32, b: f32| [o[0] + u[0] * a + v[0] * b, o[1] + u[1] * a + v[1] * b, o[2] + u[2] * a + v[2] * b];
    for (a, b, tu, tv) in [(0.0, 0.0, 0.0, 0.0), (1.0, 0.0, lu, 0.0), (1.0, 1.0, lu, lv), (0.0, 1.0, 0.0, lv)] {
        verts.push(MeshVertex { position: corner(a, b), normal, uv: [tu, tv] });
    }
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// Append a front-facing (counter-clockwise) quad from corner `o` with edge
/// vectors `u` and `v`; UVs are in metres times `density`, from `uv0`.
pub fn push_face_at(verts: &mut Vec<MeshVertex>, idx: &mut Vec<u32>, o: [f32; 3], u: [f32; 3], v: [f32; 3], density: f32, uv0: [f32; 2]) {
    let n = cross(u, v);
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
    let normal = [n[0] / len, n[1] / len, n[2] / len];
    let lu = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt() * density;
    let lv = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() * density;
    let base = verts.len() as u32;
    let corner = |a: f32, b: f32| [o[0] + u[0] * a + v[0] * b, o[1] + u[1] * a + v[1] * b, o[2] + u[2] * a + v[2] * b];
    for (a, b, tu, tv) in [(0.0, 0.0, 0.0, 0.0), (1.0, 0.0, lu, 0.0), (1.0, 1.0, lu, lv), (0.0, 1.0, 0.0, lv)] {
        verts.push(MeshVertex { position: corner(a, b), normal, uv: [uv0[0] + tu, uv0[1] + tv] });
    }
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// A front-facing quad with metre-scaled UVs.
pub fn face(o: [f32; 3], u: [f32; 3], v: [f32; 3], density: f32) -> Arc<Mesh> {
    let (mut verts, mut idx) = (Vec::new(), Vec::new());
    push_face(&mut verts, &mut idx, o, u, v, density);
    Arc::new(Mesh::from_vertices(verts, idx))
}

/// A single quad whose UVs continue a grid laid over the world in metres: the
/// corner's place along each axis-aligned edge vector is where its UVs begin,
/// so tiles line up across quads built one by one (a floor in four parts, a
/// wall with an opening).
pub fn face_at(o: [f32; 3], u: [f32; 3], v: [f32; 3], density: f32) -> Arc<Mesh> {
    // the world axis each edge runs along, with its sign
    let axis = |a: [f32; 3]| -> (usize, f32) {
        if a[0] != 0.0 {
            (0, a[0].signum())
        } else if a[1] != 0.0 {
            (1, a[1].signum())
        } else {
            (2, a[2].signum())
        }
    };
    let (au, su) = axis(u);
    let (av, sv) = axis(v);
    let (mut verts, mut idx) = (Vec::new(), Vec::new());
    push_face_at(&mut verts, &mut idx, o, u, v, density, [o[au] * su, o[av] * sv]);
    Arc::new(Mesh::from_vertices(verts, idx))
}

/// A box centred on the origin with metre-scaled UVs on every face.
pub fn box_mesh(sx: f32, sy: f32, sz: f32, density: f32) -> Arc<Mesh> {
    let (hx, hy, hz) = (sx * 0.5, sy * 0.5, sz * 0.5);
    let (mut verts, mut idx) = (Vec::new(), Vec::new());
    push_face(&mut verts, &mut idx, [-hx, -hy, hz], [sx, 0.0, 0.0], [0.0, sy, 0.0], density);
    push_face(&mut verts, &mut idx, [hx, -hy, -hz], [-sx, 0.0, 0.0], [0.0, sy, 0.0], density);
    push_face(&mut verts, &mut idx, [hx, -hy, hz], [0.0, 0.0, -sz], [0.0, sy, 0.0], density);
    push_face(&mut verts, &mut idx, [-hx, -hy, -hz], [0.0, 0.0, sz], [0.0, sy, 0.0], density);
    push_face(&mut verts, &mut idx, [-hx, hy, hz], [sx, 0.0, 0.0], [0.0, 0.0, -sz], density);
    push_face(&mut verts, &mut idx, [-hx, -hy, -hz], [sx, 0.0, 0.0], [0.0, 0.0, sz], density);
    Arc::new(Mesh::from_vertices(verts, idx))
}

/// A capped cylinder along Y centred on the origin, smooth sides and flat caps.
pub fn cylinder_mesh(radius: f32, height: f32, segments: u32, density: f32) -> Arc<Mesh> {
    let h = height * 0.5;
    let (mut verts, mut idx) = (Vec::new(), Vec::new());
    let seg = segments.max(3);
    for i in 0..seg {
        let a0 = (i as f64 / seg as f64) * TAU;
        let a1 = ((i + 1) as f64 / seg as f64) * TAU;
        let (c0, s0) = (a0.dcos() as f32, a0.dsin() as f32);
        let (c1, s1) = (a1.dcos() as f32, a1.dsin() as f32);
        let base = verts.len() as u32;
        let u0 = (a0 * radius as f64) as f32 * density;
        let u1 = (a1 * radius as f64) as f32 * density;
        let v1 = height * density;
        verts.push(MeshVertex { position: [c0 * radius, -h, s0 * radius], normal: [c0, 0.0, s0], uv: [u0, 0.0] });
        verts.push(MeshVertex { position: [c0 * radius, h, s0 * radius], normal: [c0, 0.0, s0], uv: [u0, v1] });
        verts.push(MeshVertex { position: [c1 * radius, h, s1 * radius], normal: [c1, 0.0, s1], uv: [u1, v1] });
        verts.push(MeshVertex { position: [c1 * radius, -h, s1 * radius], normal: [c1, 0.0, s1], uv: [u1, 0.0] });
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    for (top, y, ny) in [(true, h, 1.0f32), (false, -h, -1.0f32)] {
        let base = verts.len() as u32;
        verts.push(MeshVertex { position: [0.0, y, 0.0], normal: [0.0, ny, 0.0], uv: [0.5, 0.5] });
        for i in 0..seg {
            let a = (i as f64 / seg as f64) * TAU;
            let (c, s) = (a.dcos() as f32, a.dsin() as f32);
            verts.push(MeshVertex { position: [c * radius, y, s * radius], normal: [0.0, ny, 0.0], uv: [0.5 + 0.5 * c, 0.5 + 0.5 * s] });
        }
        for i in 0..seg {
            let i0 = base + 1 + i;
            let i1 = base + 1 + (i + 1) % seg;
            if top {
                idx.extend_from_slice(&[base, i1, i0]);
            } else {
                idx.extend_from_slice(&[base, i0, i1]);
            }
        }
    }
    Arc::new(Mesh::from_vertices(verts, idx))
}

/// A UV sphere built by the engine's geometry generator.
pub fn sphere_mesh(radius: f32, segments: u32, rings: u32) -> Arc<Mesh> {
    let geo = sphere_geometry(radius as f64, segments as f64, rings as f64, 0.0, TAU, 0.0, std::f64::consts::PI);
    Arc::new(Mesh::from_geo(&geo))
}

/// A torus around Y built by the engine's geometry generator.
pub fn torus_mesh(radius: f32, tube: f32, radial: u32, tubular: u32) -> Arc<Mesh> {
    let geo = torus_geometry(radius as f64, tube as f64, radial as f64, tubular as f64, TAU);
    Arc::new(Mesh::from_geo(&geo))
}

/// Cache of the game's prop parts converted to renderer meshes.
#[derive(Default)]
pub struct Props {
    meshes: HashMap<&'static str, Arc<Mesh>>,
}

impl Props {
    pub fn new() -> Props {
        Props::default()
    }

    pub fn get(&mut self, name: &'static str) -> Arc<Mesh> {
        if let Some(m) = self.meshes.get(name) {
            return m.clone();
        }
        let geo = prop_part_as_modelled(name).unwrap_or_else(|| panic!("game prop part {name} is missing from prop_meshes.bin"));
        let mesh = Arc::new(Mesh::from_geo(&geo));
        self.meshes.insert(name, mesh.clone());
        mesh
    }
}
