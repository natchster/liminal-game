//! The options of the frame tools: `--screenshot`, `--play`, `--showcase`, `--screen`, `--dump-level` and its views, the census, `--shots-at`, the demos: a tool family's flags and their parsing live
//! with the fields they set (`args/mod.rs` walks every family's `parse`), so
//! a tool's new flag is a line in its own module, never in `main.rs`
//! (`docs/plan/CONCURRENCY.md`, C6).

pub struct Shot {
    pub screenshot: Option<String>,
    pub frames: u32,
    pub level: Option<i32>,
    pub levels: Vec<i32>,
    pub seed: Option<u32>,
    pub play: bool,
    /// `--showcase smiler[:dist]`: pin a creature in front of the camera
    pub showcase: Option<(String, f64)>,
    /// `--showcase kind:dist:walk`: placed there once, then it goes about
    pub showcase_walk: bool,
    /// `--death`: with `--showcase`, it kills you 15 frames before the shot
    pub death: bool,
    /// `--lamp`: the flashlight is on at full beam: for the whole
    /// `--screenshot` run, and at every camera of the tools (`--shots-at`,
    /// `--prop-census`, `--far-figure`, `--tour`)
    pub lamp: bool,
    /// `--screen pause|leave|settings|brightness|controls|replay-settings|recording|recording-refused|recording-stopped|recording-paused|replays|replay|replay-bar|title|dead|ending|notebook|notebook-typed`:
    /// with `--play`, that list or card goes up 45 frames before the shot (`Game::debug_screen`)
    pub screen: Option<String>,
    /// `--fresh`: ignore the saved settings and progress, and seed the
    /// per-frame randomness: the same shot every time
    pub fresh: bool,
    pub dump_level: Option<String>,
    /// `--views`: with `--dump-level --screenshot`, one more PNG from inside each zone
    pub views: bool,
    /// `--views-at "x,z,yaw;…"`: with `--dump-level --screenshot`, a PNG from
    /// each of these poses (world metres, radians), `_v00` on: the same poses
    /// in two builds (`--views` prints the poses along the walls that lean)
    pub views_at: Vec<(f64, f64, f64)>,
    /// `--shots-at "name:x,y,z,yaw,pitch;…"`: with `--dump-level
    /// --screenshot`, a PNG from each camera exactly (`census.tsv` records
    /// each census shot's camera: the same shot of a changed prop)
    pub shots_at: Vec<(String, [f64; 5])>,
    /// `--prop-census N`: with `--dump-level --screenshot`, a PNG of up to N
    /// of each kind of placed prop, framed (`Game::census_shots`), and an
    /// index of them (`census.tsv`)
    pub prop_census: Option<usize>,
    /// `--census-only a,b`: the census of these kinds only
    pub census_only: Vec<String>,
    /// `--census-use`: use every prop's verb (`core_props::usable`) first,
    /// and let them settle, to shoot them used
    pub census_use: bool,
    /// `--far-figure`: with `--dump-level --screenshot` on the Building's
    /// floors, the figure across the void stood where `--screen figure`
    /// shows it and shot from 12 and 25 m along that line (turned toward
    /// the camera, and at 25 m its back turned too) and from that view's
    /// own place, each frame also without it (`_none`: what it stands out
    /// against), each camera printed for `--shots-at`; with `--shots-at`,
    /// held toward each camera (its back turned for a name ending `_back`)
    pub far_figure: bool,
    /// `--void-mask`: with `--shots-at`, beside each shot a `<name>.mask.png`
    /// from the same camera with the clear colour magenta: what is left
    /// magenta is what lies past the far plane (the void's mask; I8,
    /// `tests/void.rs`)
    pub void_mask: bool,
    /// `--knock-demo`: with `--dump-level --screenshot` on the Well (level
    /// 1), the first door that answers with a bottle, with a battery and with
    /// a note (`world::knock`), each shot from a camera stood back from it
    /// looking down at its foot: first without the thing (`_none`), then
    /// coming out (`_out`), then lying there; each camera printed
    pub knock_demo: bool,
    /// `--vending-demo hang|bin`: with `--views-at`, every lit vending
    /// machine is first played to that state (`Game::vending_demo`)
    pub vending_demo: Option<String>,
}

impl Default for Shot {
    fn default() -> Self {
        Shot {
            screenshot: None,
            frames: 90,
            level: None,
            levels: vec![],
            seed: None,
            play: false,
            showcase: None,
            showcase_walk: false,
            death: false,
            lamp: false,
            screen: None,
            fresh: false,
            dump_level: None,
            views: false,
            views_at: vec![],
            shots_at: vec![],
            prop_census: None,
            census_only: vec![],
            census_use: false,
            far_figure: false,
            void_mask: false,
            knock_demo: false,
            vending_demo: None,
        }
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
        "--views-at" => {
            o.shot.views_at = next(i)
                .split(';')
                .filter_map(|p| match p.split(',').map(|v| v.trim().parse::<f64>()).collect::<Result<Vec<_>, _>>() {
                    Ok(v) if v.len() == 3 => Some((v[0], v[1], v[2])),
                    _ => None,
                })
                .collect()
        }
        "--vending-demo" => o.shot.vending_demo = Some(next(i)),
        "--screenshot" => o.shot.screenshot = Some(next(i)),
        "--frames" => o.shot.frames = next(i).parse().unwrap_or(90),
        "--level" => o.shot.level = next(i).parse().ok(),
        "--seed" => o.shot.seed = next(i).parse().ok(),
        "--play" => o.shot.play = true,
        "--death" => o.shot.death = true,
        "--lamp" => o.shot.lamp = true,
        "--screen" => o.shot.screen = Some(next(i)),
        "--showcase" => {
            let v = next(i);
            let mut it = v.splitn(3, ':');
            let kind = it.next().unwrap_or("smiler").to_string();
            o.shot.showcase = Some((kind, it.next().and_then(|d| d.parse().ok()).unwrap_or(3.5)));
            // `kind:dist:walk`: placed once, then left to go about (its walk)
            o.shot.showcase_walk = it.next() == Some("walk");
        }
        "--dump-level" => o.shot.dump_level = Some(next(i)),
        "--prop-census" => o.shot.prop_census = next(i).parse().ok(),
        "--census-only" => o.shot.census_only = next(i).split(',').map(|s| s.to_string()).collect(),
        "--census-use" => o.shot.census_use = true,
        "--shots-at" => {
            o.shot.shots_at = next(i)
                .split(';')
                .filter_map(|v| {
                    let (name, rest) = v.split_once(':')?;
                    let n: Vec<f64> = rest.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                    (n.len() == 5).then(|| (name.to_string(), [n[0], n[1], n[2], n[3], n[4]]))
                })
                .collect()
        }
        "--far-figure" => o.shot.far_figure = true,
        "--void-mask" => o.shot.void_mask = true,
        "--knock-demo" => o.shot.knock_demo = true,
        "--levels" => o.shot.levels = next(i).split(',').filter_map(|x| x.parse().ok()).collect(),
        "--views" => o.shot.views = true,
        "--fresh" => o.shot.fresh = true,
        _ => return false,
    }
    true
}
