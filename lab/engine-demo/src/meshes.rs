//! Geometry the demo builds itself (faces, boxes, cylinders) plus the game's
//! prop parts, converted from `Geo` into `gfx::Mesh`.

use engine::dmath::DMath;
use engine::geometry::{sphere_geometry, torus_geometry};
use engine::gfx::scene::{Mesh, MeshVertex};
use engine::math::Mat4;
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

/// A quad from four corners (in order round it), turned to face `out`: the
/// order is reversed when its own normal points the other way. UVs in metres
/// times `density` along the first edges.
fn push_quad_facing(verts: &mut Vec<MeshVertex>, idx: &mut Vec<u32>, p: [[f32; 3]; 4], out: [f32; 3], density: f32) {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
    let facing = n[0] * out[0] + n[1] * out[1] + n[2] * out[2] >= 0.0;
    let q = if facing { p } else { [p[0], p[3], p[2], p[1]] };
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
    let normal = if facing { [n[0] / len, n[1] / len, n[2] / len] } else { [-n[0] / len, -n[1] / len, -n[2] / len] };
    let u = sub(q[1], q[0]);
    let v = sub(q[3], q[0]);
    let lu = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt() * density;
    let lv = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() * density;
    let base = verts.len() as u32;
    for (k, (tu, tv)) in [(0.0, 0.0), (lu, 0.0), (lu, lv), (0.0, lv)].into_iter().enumerate() {
        verts.push(MeshVertex { position: q[k], normal, uv: [tu, tv] });
    }
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// A box with every edge and corner chamfered by `c`: the six faces inset,
/// twelve strips at forty-five degrees, eight corners. A sharp-edged box
/// reads as a block; a chamfer a tile's thickness wide catches the light as
/// a built thing's edge does.
pub fn chamfer_box(sx: f32, sy: f32, sz: f32, c: f32, density: f32) -> Arc<Mesh> {
    let h = [sx * 0.5, sy * 0.5, sz * 0.5];
    let c = c.min(sx.min(sy).min(sz) * 0.3);
    let (mut verts, mut idx) = (Vec::new(), Vec::new());
    let unit = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / l, v[1] / l, v[2] / l]
    };
    // the six faces, each inset by the chamfer
    for a in 0..3 {
        for s in [-1.0f32, 1.0] {
            let (b, d) = ((a + 1) % 3, (a + 2) % 3);
            let mut p = [[0.0f32; 3]; 4];
            for (k, (sb, sd)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].into_iter().enumerate() {
                p[k][a] = s * h[a];
                p[k][b] = sb * (h[b] - c);
                p[k][d] = sd * (h[d] - c);
            }
            let mut n = [0.0; 3];
            n[a] = s;
            push_quad_facing(&mut verts, &mut idx, p, n, density);
        }
    }
    // the twelve edges: a strip between the two faces it joins
    for a in 0..3 {
        for b in a + 1..3 {
            let d = 3 - a - b;
            for sa in [-1.0f32, 1.0] {
                for sb in [-1.0f32, 1.0] {
                    let mut p1 = [0.0f32; 3];
                    let mut p2 = [0.0f32; 3];
                    p1[a] = sa * h[a];
                    p1[b] = sb * (h[b] - c);
                    p2[a] = sa * (h[a] - c);
                    p2[b] = sb * h[b];
                    let t = h[d] - c;
                    let (mut e1, mut e2, mut e3, mut e4) = (p1, p2, p2, p1);
                    e1[d] = -t;
                    e2[d] = -t;
                    e3[d] = t;
                    e4[d] = t;
                    let mut n = [0.0; 3];
                    n[a] = sa;
                    n[b] = sb;
                    push_quad_facing(&mut verts, &mut idx, [e1, e2, e3, e4], unit(n), density);
                }
            }
        }
    }
    // the eight corners: a triangle where three chamfers meet
    for sa in [-1.0f32, 1.0] {
        for sb in [-1.0f32, 1.0] {
            for sc in [-1.0f32, 1.0] {
                let p = [
                    [sa * h[0], sb * (h[1] - c), sc * (h[2] - c)],
                    [sa * (h[0] - c), sb * h[1], sc * (h[2] - c)],
                    [sa * (h[0] - c), sb * (h[1] - c), sc * h[2]],
                ];
                let n = unit([sa, sb, sc]);
                let cr = cross(sub3(p[1], p[0]), sub3(p[2], p[0]));
                let facing = cr[0] * n[0] + cr[1] * n[1] + cr[2] * n[2] >= 0.0;
                let q = if facing { [p[0], p[1], p[2]] } else { [p[0], p[2], p[1]] };
                let base = verts.len() as u32;
                for (k, uv) in [(0.0, 0.0), (c * density, 0.0), (0.0, c * density)].into_iter().enumerate() {
                    verts.push(MeshVertex { position: q[k], normal: n, uv: [uv.0, uv.1] });
                }
                idx.extend_from_slice(&[base, base + 1, base + 2]);
            }
        }
    }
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

/// A flat ring (an annulus) in the XZ plane facing up, from `r_in` to `r_out`:
/// the ring a thing leaves on water. Scaled in x and z it expands; its width
/// scales with it, as a ripple's does.
pub fn ring_mesh(r_in: f32, r_out: f32, segments: u32) -> Arc<Mesh> {
    let seg = segments.max(8) as usize;
    let mut verts = Vec::with_capacity(seg * 2);
    let mut idx = Vec::with_capacity(seg * 6);
    for i in 0..seg {
        let (c, s) = ((TAU * i as f64 / seg as f64).dcos(), (TAU * i as f64 / seg as f64).dsin());
        for r in [r_in, r_out] {
            verts.push(MeshVertex {
                position: [(r as f64 * c) as f32, 0.0, (r as f64 * s) as f32],
                normal: [0.0, 1.0, 0.0],
                uv: [i as f32 / seg as f32, if r == r_in { 0.0 } else { 1.0 }],
            });
        }
    }
    for i in 0..seg {
        let a = (i * 2) as u32;
        let b = ((i + 1) % seg * 2) as u32;
        idx.extend_from_slice(&[a, a + 1, b + 1, a, b + 1, b]);
    }
    Arc::new(Mesh::from_vertices(verts, idx))
}

/// Several meshes as one, each placed by a matrix and given a colour: a
/// thing modelled from primitives (a rubber duck of ellipsoids) that moves
/// as one instance. Colours are sRGB bytes; the mesh carries them per vertex,
/// so one material with `vertex_colors` draws the whole thing.
pub fn merge_coloured(parts: Vec<(Arc<Mesh>, Mat4, [u8; 3])>) -> Arc<Mesh> {
    let (mut verts, mut idx, mut colors) = (Vec::new(), Vec::new(), Vec::new());
    for (mesh, m, col) in parts {
        let base = verts.len() as u32;
        let e = &m.e;
        // column-major: a point by the matrix, a normal by its upper-left 3x3 (re-normalised)
        let point = |p: [f32; 3]| -> [f32; 3] {
            let (x, y, z) = (p[0] as f64, p[1] as f64, p[2] as f64);
            [
                (e[0] * x + e[4] * y + e[8] * z + e[12]) as f32,
                (e[1] * x + e[5] * y + e[9] * z + e[13]) as f32,
                (e[2] * x + e[6] * y + e[10] * z + e[14]) as f32,
            ]
        };
        let normal = |n: [f32; 3]| -> [f32; 3] {
            let (x, y, z) = (n[0] as f64, n[1] as f64, n[2] as f64);
            // the inverse-transpose of the upper 3x3, for a scale-rotation matrix
            let (a, b, c, d, f, g, h, i, j) = (e[0], e[1], e[2], e[4], e[5], e[6], e[8], e[9], e[10]);
            let det = a * (f * j - g * i) - b * (d * j - g * h) + c * (d * i - f * h);
            if det.abs() < 1e-12 {
                return n;
            }
            let (nx, ny, nz) = (
                (f * j - g * i) * x - (b * j - c * i) * y + (b * g - c * f) * z,
                -(d * j - g * h) * x + (a * j - c * h) * y - (a * g - c * d) * z,
                (d * i - f * h) * x - (a * i - c * h) * y + (a * f - b * d) * z,
            );
            let l = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-12);
            [(nx / l) as f32, (ny / l) as f32, (nz / l) as f32]
        };
        for v in &mesh.vertices {
            verts.push(MeshVertex { position: point(v.position), normal: normal(v.normal), uv: v.uv });
            colors.push([col[0] as f32 / 255.0, col[1] as f32 / 255.0, col[2] as f32 / 255.0, 1.0]);
        }
        idx.extend(mesh.indices.iter().map(|i| base + i));
    }
    let mut mesh = Mesh::from_vertices(verts, idx);
    mesh.colors = Some(colors);
    mesh.color_size = 4;
    Arc::new(mesh)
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
