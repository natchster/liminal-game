//! The options of the visual playtest's renders (`--tour`, its budget, area, plants and cameras): a tool family's flags and their parsing live
//! with the fields they set (`args/mod.rs` walks every family's `parse`), so
//! a tool's new flag is a line in its own module, never in `main.rs`
//! (`docs/plan/CONCURRENCY.md`, C6).

pub struct Tour {
    /// `--tour DIR`: the visual playtest's renders (`tour.rs`,
    /// `docs/engineering/VISUAL_PLAYTEST.md`) of `--levels`, `--tour-budget N` views a
    /// level (180), inside `--tour-area x0,z0,x1,z1` (world metres) if given,
    /// with `--tour-plant hole|fight` a known fault at its first stand
    pub tour: Option<String>,
    pub tour_budget: usize,
    /// `--tour-all`: every stand's views rendered for the detectors (the
    /// eyes still get the budget's sample: the looks and the sheets)
    pub tour_all: bool,
    pub tour_area: Option<[f64; 4]>,
    pub tour_plant: Option<String>,
    /// `--tour-at "NAME:x,y,z,yaw,pitch;…"`: with `--tour`, these cameras
    /// instead of the tour's (a finding seen again exactly, every mask and
    /// the bare and turned renders written)
    pub tour_at: Vec<(String, [f64; 5])>,
}

impl Default for Tour {
    fn default() -> Self {
        Tour { tour: None, tour_budget: 180, tour_all: false, tour_area: None, tour_plant: None, tour_at: vec![] }
    }
}

/// Reads this family's flag at `a[*i]`, if it is one: the value's words
/// taken too. Says so (false: not ours).
pub fn parse(o: &mut super::Options, a: &[String], i: &mut usize) -> bool {
    let next = |i: &mut usize| {
        *i += 1;
        a.get(*i).cloned().unwrap_or_default()
    };
    match a[*i].as_str() {
        "--tour" => {
            o.tour.tour = Some(next(i));
            o.shot.fresh = true;
        }
        // (a value the tour cannot read stops it: a typo must not tour a whole level instead)
        "--tour-budget" => o.tour.tour_budget = next(i).parse().unwrap_or_else(|_| super::bad("--tour-budget N")),
        "--tour-area" => {
            let n: Vec<f64> =
                next(i).split(',').map(|x| x.trim().parse().unwrap_or_else(|_| super::bad("--tour-area x0,z0,x1,z1"))).collect();
            o.tour.tour_area = Some(if n.len() == 4 { [n[0], n[1], n[2], n[3]] } else { super::bad("--tour-area x0,z0,x1,z1") });
        }
        "--tour-plant" => o.tour.tour_plant = Some(next(i)),
        "--tour-all" => o.tour.tour_all = true,
        "--tour-at" => {
            const WANTS: &str = "--tour-at \"NAME:x,y,z,yaw,pitch;…\"";
            o.tour.tour_at = next(i)
                .split(';')
                .filter(|v| !v.trim().is_empty())
                .map(|v| {
                    let (name, rest) = v.split_once(':').unwrap_or_else(|| super::bad(WANTS));
                    let n: Vec<f64> = rest.split(',').map(|x| x.trim().parse().unwrap_or_else(|_| super::bad(WANTS))).collect();
                    if n.len() != 5 {
                        super::bad::<()>(WANTS);
                    }
                    (name.trim().to_string(), [n[0], n[1], n[2], n[3], n[4]])
                })
                .collect()
        }
        _ => return false,
    }
    true
}
