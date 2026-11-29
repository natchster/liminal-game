//! The visual playtest's door check (`docs/engineering/VISUAL_PLAYTEST.md`,
//! *door*): no door a player walks up to may be walked into. For every door
//! of the floor (each the layout made, held to its rules, and each cell's
//! leaf where it stands), every place a body can stand within reach of it,
//! on a grid of `STEP`: the eye standing and crouched, turned every way, and
//! the body's column, asked of the door's parts by `things::clip`. A cell's
//! leaf swung open into its cell was walked through on every floor of the
//! Building (`docs/research/playtests/visual/2026-11-19-windows-doors.md`):
//! the tour's stands are at edges, and an open leaf is no edge, so this
//! walks up to every door instead. Pure: the scene in, findings out.
use crate::base::game::Game;
use crate::debug::sight::Eye;
use crate::debug::things::{self, Finding, Part};
use crate::prelude::*;

/// The doors of the asset pipeline (`docs/plan/DOORS.md`): what a player
/// walks up to in a wall
pub const DOOR_ASSETS: [&str; 5] = ["exit_door", "steel_door", "hermetic_door", "lift_doors", "interior_door"];
/// How far round a door's place a body is stood (metres): an open cell
/// leaf reaches 1.9 m from its doorway's middle
pub const REACH: f64 = 2.3;
/// The grid a body is stood on (metres)
pub const STEP: f64 = 0.05;
/// A part is asked about only when the eye's column comes this near its
/// box (metres): the near plane's padded corner is 0.12 m from the eye
const NEAR_PART: f64 = 0.25;
/// The eye's turns: every eighth of a turn, level and looking down
const TURNS: usize = 8;
const PITCHES: [f64; 2] = [0.0, -0.6];

/// A door of the floor: what it is and where (its doorway's middle, or its
/// leaf's) on the floor
#[derive(Clone, Debug, PartialEq)]
pub struct Door {
    pub name: String,
    pub x: f64,
    pub z: f64,
}

/// A camera the check found a door from (for `--shots-at`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cam {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
}

impl Cam {
    /// As `--shots-at` takes it: `x,y,z,yaw,pitch`
    pub fn shots_at(&self) -> String {
        format!("{:.4},{:.4},{:.4},{:.5},{:.5}", self.x, self.y, self.z, self.yaw, self.pitch)
    }
}

impl Game {
    /// Every door of this floor a body walks up to: the layout's (each
    /// recorded against its rule, `place_by_layout`), and each cell's leaf
    /// where it stands now (open, it is in the cell, away from its doorway)
    pub fn doors_here(&self) -> Vec<Door> {
        let mut out: Vec<Door> = self
            .layout_things
            .iter()
            .filter(|t| DOOR_ASSETS.contains(&t.asset))
            .map(|t| Door { name: format!("{}:{}", t.asset, t.at), x: t.x, z: t.z })
            .collect();
        for (i, d) in self.cell_doors.iter().enumerate() {
            let mut b = Box3::empty();
            b.set_from_object(&d.leaf);
            if !b.is_empty() {
                let c = b.get_center();
                out.push(Door { name: format!("cell leaf {i}"), x: c.x, z: c.z });
            }
        }
        out
    }

    /// Stand cell door `ci` `open` radians from shut, at once (a tool's, a
    /// test's: no sound, no swing)
    pub fn set_cell_door(&mut self, ci: usize, open: f64) {
        if let Some(d) = self.cell_doors.get_mut(ci) {
            d.open = open;
            d.target = open;
            let yaw = d.leaf.r().user.get("yaw");
            d.leaf.rotation().y = yaw + open;
        }
        self.world.update_matrix_world(true);
    }
}

/// Where an eye or a body gets into a door: for each door, the deepest
/// found (kind `door`, labelled with the door; the thing it got into is the
/// finding's mesh) and the camera it was found from. `fov` in radians;
/// `w`, `h` the frame's size (the near plane's shape)
pub fn door_reach(g: &Game, parts: &[Part], fov: f64, w: usize, h: usize) -> Vec<(Cam, Finding)> {
    door_reach_of(g, parts, fov, w, h, &g.doors_here())
}

/// [`door_reach`] over these doors alone: a test that moves only some of
/// them (a cell's leaf, three ways it stands) asks after those only, and
/// the rest are as they were
pub fn door_reach_of(g: &Game, parts: &[Part], fov: f64, w: usize, h: usize, doors: &[Door]) -> Vec<(Cam, Finding)> {
    let mut out = vec![];
    for door in doors {
        // the parts in reach of a body stood round it
        let near: Vec<&Part> = parts
            .iter()
            .filter(|p| {
                p.sized && {
                    let (dx, dz) = (
                        (p.bounds.min.x - door.x).max(door.x - p.bounds.max.x).max(0.0),
                        (p.bounds.min.z - door.z).max(door.z - p.bounds.max.z).max(0.0),
                    );
                    dx.dhypot(dz) < REACH + NEAR_PART
                }
            })
            .collect();
        if near.is_empty() {
            continue;
        }
        let n = (REACH / STEP).round() as i32;
        let mut worst: Option<(Cam, Finding)> = None;
        for iz in -n..=n {
            for ix in -n..=n {
                let (x, z) = (door.x + ix as f64 * STEP, door.z + iz as f64 * STEP);
                if (x - door.x).dhypot(z - door.z) > REACH || !g.standable(x, z) {
                    continue;
                }
                let floor = g.floor_y_at(x, z);
                // only the parts the eye's column comes near
                let close: Vec<Part> = near
                    .iter()
                    .filter(|p| {
                        let b = &p.bounds;
                        let (dx, dz) = ((b.min.x - x).max(x - b.max.x).max(0.0), (b.min.z - z).max(z - b.max.z).max(0.0));
                        dx.dhypot(dz) < NEAR_PART && b.max.y > floor && b.min.y < floor + EYE + NEAR_PART
                    })
                    .map(|p| (*p).clone())
                    .collect();
                if close.is_empty() {
                    continue;
                }
                for eye_h in [EYE, CROUCH_EYE] {
                    for k in 0..TURNS {
                        for pitch in PITCHES {
                            let yaw = k as f64 * 2.0 * PI / TURNS as f64;
                            let eye = Eye { x, y: floor + eye_h, z, yaw, pitch, fov, w, h };
                            for f in things::clip(g, &close, &eye) {
                                if worst.as_ref().is_none_or(|(_, b)| f.size > b.size) {
                                    let cam = Cam { x, y: eye.y, z, yaw, pitch };
                                    worst = Some((cam, Finding { kind: "door", label: door.name.clone(), ..f }));
                                }
                            }
                        }
                    }
                }
            }
        }
        out.extend(worst);
    }
    out
}
