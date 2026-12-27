//! The options of recordings (`--record`, `--replay`, `--replay-verify`, `--dump-replay`, `--replay-frames`, `--record-bot`): a tool family's flags and their parsing live
//! with the fields they set (`args/mod.rs` walks every family's `parse`), so
//! a tool's new flag is a line in its own module, never in `main.rs`
//! (`docs/plan/CONCURRENCY.md`, C6).

pub struct Replay {
    /// `--record FILE`: play normally and record the whole session
    /// (`OCREPLAY`: its frames, kept states, telemetry, the director's
    /// events) to FILE, as if F9 were pressed at once; local only
    pub record: Option<String>,
    /// `--replay FILE`: play a recording back; ArrowUp / ArrowDown mark
    /// tension rising / falling (saved to FILE.trace.json), Escape stops
    pub replay: Option<String>,
    /// `--replay-verify FILE`: a recording played headless from its start and
    /// from each floor's anchor in it, every kept state compared
    pub replay_verify: Option<String>,
    /// `--dump-replay FILE`: a recording as JSON, on stdout
    pub dump_replay: Option<String>,
    /// `--record-bot DIR`: with `--seed`, `--levels` and `--bot-seconds`, a
    /// floor a file, each a session the wanderer played
    pub record_bot: Option<String>,
    pub bot_seconds: f64,
    /// `--replay-frames FILE`: with `--sheet DIR` and `--every S`, a
    /// recording's frames rendered headless, and their contact sheet
    pub replay_frames: Option<String>,
}

impl Default for Replay {
    fn default() -> Self {
        Replay {
            record: None,
            replay: None,
            replay_verify: None,
            dump_replay: None,
            record_bot: None,
            bot_seconds: 60.0,
            replay_frames: None,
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
        "--record" => o.replay.record = Some(next(i)),
        "--replay" => o.replay.replay = Some(next(i)),
        "--replay-verify" => o.replay.replay_verify = Some(next(i)),
        "--dump-replay" => o.replay.dump_replay = Some(next(i)),
        "--record-bot" => o.replay.record_bot = Some(next(i)),
        "--bot-seconds" => o.replay.bot_seconds = next(i).parse().unwrap_or(60.0),
        "--replay-frames" => o.replay.replay_frames = Some(next(i)),
        _ => return false,
    }
    true
}
