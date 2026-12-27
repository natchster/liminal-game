//! The HUD: journal, debug panel, overlays, messages, lore notes and arcs,
//! medals, the menu overlay, `update_hud`, `try_interact`. Draws through the
//! element model (`crate::ui::model`) + `crate::ui::draw`.
//! CONTRACT: the signatures below are called from other modules; keep them.
use crate::base::tables;
use crate::prelude::*;

/// `whisper_for(arc, id)` result. `glow` is the arc colour as a CSS hex string
/// (the message's text colour); the rest of the arc's `WhisperGlow` is in the
/// `glow_*` fields, and `glow_shadow` is the ready `text_shadow` string built
/// from it.
#[derive(Clone, Debug, Default)]
pub struct Whisper {
    pub duration: f64,
    pub glow: Option<String>,
    pub opacity: f64,
    pub text: Option<String>,
    // ---- the rest of the arc's `WhisperGlow`
    pub glow_alpha: f64,
    pub glow_blur: f64,
    pub glow_rgb: [u32; 3],
    /// `0 0 {blur}px rgba(r, g, b, alpha)` with blur to 1 and alpha to 2 decimals
    pub glow_shadow: Option<String>,
}

/// `whisper_glow_for(arc)` result
#[derive(Clone, Debug, Default)]
pub struct WhisperGlow {
    pub hex: String,
    pub alpha: f64,
    pub blur: f64,
    pub r: u32,
    pub g: u32,
    pub b: u32,
}

// ------------------------------------------------------------ data tables

pub const JOURNAL_EPILOGUE_BASE: &str = "You have read every page. There are more doors than notes. The hum is a hymn — you understand it now. Keep walking. Someone has to be the one who remembers.";

/// (key, check, line)
pub static EPILOGUE_MEDAL_LINES: [(&str, fn(&Game) -> bool, &str); 6] = [
    ("archivist", |g| g.lore_archivist_shown, "Every page you found is now inside you."),
    ("survivor", |g| g.survivor_shown, "Ten floors down and still walking — the hum could not wear you thin."),
    ("storyteller", |g| g.storyteller_shown, "The threads of every story are yours now; you closed the last loop."),
    ("ironwill", |g| g.ironwill_shown, "You never fell. The dark never touched you long enough."),
    ("completionist", |g| g.completionist_shown, "And you did all of it. The pages remember you back now. The hum knows your name."),
    ("her advice", |g| g.her_advice_shown, "You did as she asked. The way to her stayed with you for years."),
];

/// Pick a fresh line each time so the world feels less repetitive
pub static TEXT_POOLS: [(&str, &[&str]); 11] = [
    (
        "levelSubtitle",
        &[
            "THE HUM GROWS LOUDER",
            "DEEPER STILL",
            "THE WALLS ARE THINNER HERE",
            "SOMETHING WATCHES",
            "THE LIGHTS ARE DIMMER",
            "YOU ARE NOT ALONE",
            "THE GEOMETRY IS WRONG",
            "THE AIR TASTES OF COPPER",
            "YOU DO NOT REMEMBER ENTERING",
            "IT SMELLS OF WET CARPET",
            "THE HALLWAYS REPEAT",
            "YOU HEAR YOUR OWN FOOTSTEPS BEHIND YOU",
        ],
    ),
    (
        "deathTitle",
        &[
            "IT FOUND YOU",
            "THE HUM STOPPED",
            "YOU BLINKED",
            "YOU LOOKED TOO LONG",
            "IT WAS ALREADY INSIDE",
            "THE FACE APPROACHED",
            "YOU FELT COLD BREATH",
            "THE LIGHTS WENT OUT",
            "YOU HEARD THE WHISPER TOO LATE",
            "IT LEARNED YOUR NAME",
        ],
    ),
    (
        "deathBodyBits",
        &[
            "The hum never stops.",
            "The wallpaper watches.",
            "The lights do not blink for you.",
            "Someone else will find your bottle.",
            "The place goes on without you.",
            "The exit door was there. It was.",
            "The carpet keeps the shape of you for a while.",
            "Somewhere a light comes back on.",
            "Nobody heard you.",
            "Your paper is still on the floor.",
        ],
    ),
    (
        "deathHint",
        &[
            "PRESS R TO WAKE UP",
            "PRESS R TO TRY AGAIN",
            "PRESS R TO RETURN",
            "PRESS R — IT WILL NOT MATTER",
            "PRESS R",
            "PRESS R IF YOU MUST",
        ],
    ),
    (
        "pauseSub",
        &[
            "The fluorescent lights hum indifferently.",
            "The carpet smells of rain that never fell.",
            "Somewhere, a phone starts ringing. Then stops.",
            "A tube flickers somewhere, and holds.",
            "Your breath is the loudest thing in the room.",
            "A door closes, three hallways over.",
        ],
    ),
    (
        "almondPickup",
        &[
            "ALMOND WATER — BOTTLED, UNOPENED",
            "ALMOND WATER — IT SLOSHES WHEN YOU WALK",
            "ALMOND WATER — SEALED, STILL COLD",
            "ALMOND WATER — FAINTLY CLOUDY",
            "ALMOND WATER — YOU POCKET IT FOR LATER",
        ],
    ),
    (
        "batteryPickup",
        &["BATTERY — WARM IN YOUR HAND", "BATTERY — STILL HALF FULL", "BATTERY — HEAVIER THAN IT LOOKS", "BATTERY — YOU POCKET THE CELL"],
    ),
    (
        "snackEat",
        &["YOU EAT IT — STALE", "YOU EAT IT — TOO FAST", "YOU EAT IT — CRUMBS DOWN YOUR FRONT", "YOU EAT IT — IT HELPS, A LITTLE"],
    ),
    (
        "almondDrink",
        &[
            "YOU DRINK — IT TASTES OF PENNIES",
            "YOU DRINK — YOUR LEGS REMEMBER",
            "YOU DRINK — THE ACHE BACKS OFF",
            "YOU DRINK — TOO SWEET, AND WELCOME",
        ],
    ),
    (
        "batterySwap",
        &[
            "CELL SWAPPED — THE BEAM STEADIES",
            "CELL SWAPPED — LIGHT AGAIN",
            "CELL SWAPPED — THE FILAMENT CATCHES",
            "CELL SWAPPED — WARMTH IN THE HOUSING",
        ],
    ),
    (
        "overlaySubs",
        &[
            "You came through a door that was not there. Mono-yellow wallpaper, the hum of fluorescent lights, endless empty rooms. Find the exit door before it finds you.",
            "You do not remember opening the door. You do not remember it being here yesterday. The wallpaper has always been this color.",
            "The lights hum in a language you almost recognize. Somewhere in these rooms, there is a way down. Somewhere in these rooms, something is walking.",
        ],
    ),
];
/// The `TEXT_POOLS` lines for `key`
pub fn text_pool(key: &str) -> Option<&'static [&'static str]> {
    TEXT_POOLS.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// One of `LORE_ENTRIES`: a torn paper the player can pick up. `scp` is the
/// anomaly whose level it only lies on (the Stairwell notes 36–41 all carry
/// `"stairwell"`).
#[derive(Clone, Copy, Debug)]
pub struct LoreEntry {
    pub id: usize,
    pub title: &'static str,
    pub body: &'static str,
    pub scp: Option<&'static str>,
}

pub static LORE_ENTRIES: [LoreEntry; 59] = [
    LoreEntry {
        id: 0,
        title: "Day 1",
        body: "There was a door in the tunnel wall, where there isn't one. I went through, and it wasn't behind me any more. Concrete, and a drop, and no sky. My phone shows the wrong date. Every door I knock on stays shut.",
        scp: None,
    },
    LoreEntry {
        id: 1,
        title: "Almond Water",
        body: "The bottles just... appear. Don't ask where. Drink them. They keep the ache away.",
        scp: None,
    },
    LoreEntry {
        id: 2,
        title: "The Hum",
        body: "The lights hum at a hundred and twenty hertz, twice the mains. Or they're supposed to. Sometimes it swells until your teeth ache. Sometimes it stops. Never look up when it stops.",
        scp: None,
    },
    LoreEntry {
        id: 3,
        title: "M.'s Rule 1",
        body: "If you turn a corner and see something waiting, close your eyes. Count to ten. It should be gone. Should be.",
        scp: None,
    },
    LoreEntry {
        id: 4,
        title: "M.'s Rule 2",
        body: "Never answer the phone. I don't care if it's your mother's voice. She's not on level three.",
        scp: None,
    },
    LoreEntry {
        id: 5,
        title: "M.'s Rule 3",
        body: "The clocks lie. All of them. Trust the hum instead — it means you're still alive.",
        scp: None,
    },
    LoreEntry {
        id: 6,
        title: "Torn Ledger",
        body: "...paid in almond water, twelve cases... signed by the man in the yellow coat... he was here yesterday...",
        scp: None,
    },
    LoreEntry {
        id: 7,
        title: "Elias, Day 47",
        body: "Made it to level three today. The machines down here are cold, all of them, and none of them runs. I keep hearing children laughing.",
        scp: None,
    },
    LoreEntry {
        id: 8,
        title: "Elias, Day 219",
        body: "There is a pool on this floor. Do not drink from it. The balls in it move on their own.",
        scp: None,
    },
    LoreEntry {
        id: 9,
        title: "The Smilers",
        body: "The tall ones never looked at me. They looked at my lamp. Two points of light in the beam, and a row of teeth under them. I put it out and I didn't breathe, and I couldn't tell you how long it stood there in the dark with me.",
        scp: None,
    },
    LoreEntry {
        id: 10,
        title: "The Hounds",
        body: "The four-legged ones are blind. I heard its nails on the carpet, then nothing, and in the nothing I was the only sound there was. One came close enough that I could have touched its hair, and then it went on. The one that bayed, I outran. For a while.",
        scp: None,
    },
    LoreEntry {
        id: 11,
        title: "The Watcher",
        body: "You cannot outrun what refuses to move. Just don't look away too long. Especially not when it's near.",
        scp: None,
    },
    LoreEntry {
        id: 12,
        title: "Corporate Memo",
        body: "All personnel are reminded that the loading dock is not a restroom. Signed, Management. — date illegible.",
        scp: None,
    },
    LoreEntry {
        id: 13,
        title: "Layer Notes",
        body: "There are floors here that were never built. The elevators know. Sometimes they take you to them.",
        scp: None,
    },
    LoreEntry {
        id: 14,
        title: "Fluorescent Prayer",
        body: "Blessed be the hum. Blessed be the light. Blessed be the sixty cycles that keep the dark away.",
        scp: None,
    },
    LoreEntry {
        id: 15,
        title: "The Vending Machine",
        body: "Insert coin, get nothing. Insert nothing, get coin. Do not attempt the reverse. It costs more than you have.",
        scp: None,
    },
    LoreEntry {
        id: 16,
        title: "Paper Trail",
        body: "I've been dropping paper for weeks. Sometimes I find my own trail. Sometimes I find someone else's, going the opposite way.",
        scp: None,
    },
    LoreEntry {
        id: 17,
        title: "The Mannequin",
        body: "It was three rooms away. I turned. Now it is here. I did not walk. Neither did it.",
        scp: None,
    },
    LoreEntry {
        id: 18,
        title: "Warning to New Arrivals",
        body: "If you see the door marked EXIT and there is no green light above it — it is a lie. Walk past. Walk fast.",
        scp: None,
    },
    LoreEntry {
        id: 19,
        title: "Grocery List",
        body: "eggs, milk, batteries, batteries, batteries, more batteries — the light means safe means alive.",
        scp: None,
    },
    LoreEntry {
        id: 20,
        title: "The Pool Room",
        body: "There should not be a pool here. There is a pool here. My reflection is not there. I am afraid to swim.",
        scp: None,
    },
    LoreEntry {
        id: 21,
        title: "The Robot",
        body: "It cleans the carpet. It never stops. I have seen it three levels down, cleaning the same square. Do not step in its way — it does not stop.",
        scp: None,
    },
    LoreEntry {
        id: 22,
        title: "Handwritten Map",
        body: "This map is wrong. The map is always wrong. Only the door is correct. Only ever the door.",
        scp: None,
    },
    LoreEntry {
        id: 23,
        title: "Faces in the Mirror",
        body: "Do not look into any mirror longer than four seconds. Mine smiled first, once. I have not smiled since.",
        scp: None,
    },
    LoreEntry {
        id: 24,
        title: "Elias, Final Note",
        body: "I have been on level three for a very long time now. I do not remember what I look like. Please, if you find this, remember me.",
        scp: None,
    },
    LoreEntry {
        id: 25,
        title: "The Guides",
        body: "If you cry out loud enough, something answers. Sometimes it shows you the way. Sometimes it just comes.",
        scp: None,
    },
    LoreEntry {
        id: 26,
        title: "Battery Prayer",
        body: "The battery is the covenant. The flashlight is the promise. The dark is the deep. Amen.",
        scp: None,
    },
    LoreEntry {
        id: 27,
        title: "Windows",
        body: "The windows here do not open. What they show does not exist. Do not stare too long or it will begin to stare back.",
        scp: None,
    },
    LoreEntry {
        id: 28,
        title: "The Hole",
        body: "There is a hole in the floor. It leads down. I did not put it there. I did not step into it. Someone did.",
        scp: None,
    },
    LoreEntry {
        id: 29,
        title: "Signed: A Friend",
        body: "You are not the first. You will not be the last. But you might be the one who finds the door. Keep looking. Please.",
        scp: None,
    },
    LoreEntry {
        id: 30,
        title: "Survey: The Lobby",
        body: "Rooms, only rooms. Thin walls standing in the middle of nothing, half of them with gaps where a door should be. Wet carpet. The tubes over every other tile. There is nothing here. That is the thing that is here.",
        scp: None,
    },
    LoreEntry {
        id: 31,
        title: "Survey: The Habitable Zone",
        body: "Concrete, seven metres up, painted dark along the bottom. Pillars in rows, flaring at the top. Puddles with no source. When the lights go, walk — do not run — to the narrow halls. They rarely go in there.",
        scp: None,
    },
    LoreEntry {
        id: 32,
        title: "Survey: Utility Halls",
        body: "Shoulder-wide corridors in rough sprayed concrete, the walls bulging in at you, bolted where they curve into a low ceiling. The hum is worse down here and the echo answers a beat late. Keep moving. Don't touch the pipes.",
        scp: None,
    },
    LoreEntry {
        id: 33,
        title: "Survey: Electrical Station",
        body: "Old brick, older wiring. Something crackles behind every wall. Someone has written RUN in chalk and I have been trying to decide whether it was advice.",
        scp: None,
    },
    LoreEntry {
        id: 34,
        title: "Survey: Abandoned Office",
        body: "Low ceilings, carpet tiles, a door in every wall and a room behind every door. Cubicle walls to your chest. You can see over them. So can anything else.",
        scp: None,
    },
    LoreEntry {
        id: 35,
        title: "Blackout Zones",
        body: "Where the lights are dead there is no hum. No echo either. Your own breathing is the loudest thing in the world. Don't stay. Whatever lives in the silence likes it that way.",
        scp: None,
    },
    LoreEntry {
        id: 36,
        title: "The Steel Door",
        body: "Some doors say STAIRS and look like a janitor's closet. Behind them: concrete steps going down, thirteen to a flight, a half-round landing, turn, thirteen more. The door does not open again from that side.",
        scp: Some("stairwell"),
    },
    LoreEntry {
        id: 37,
        title: "Stairwell, Landing 9",
        body: "Brought the big lamp. Doesn't matter. It shows nine steps and then the dark swallows the rest. I can see about a flight and a half. Somebody is crying down there.",
        scp: Some("stairwell"),
    },
    LoreEntry {
        id: 38,
        title: "Stairwell, Landing 30",
        body: "The crying never gets closer. I have gone down thirty landings and it is exactly as far away as it was at the top. It says please. It says down here. It is not getting closer. I am not getting closer.",
        scp: Some("stairwell"),
    },
    LoreEntry {
        id: 39,
        title: "Stairwell, Landing 51",
        body: "There was a face on the landing below me. No mouth. No nostrils. Nothing in the eyes. It did not come up the steps. It was just nearer every time I looked. I did not walk towards it. Don't walk towards it.",
        scp: Some("stairwell"),
    },
    LoreEntry {
        id: 40,
        title: "Blue Lights",
        body: "We left blue markers every ten landings on the way down. Most of them are dead now. If you find one still blinking, you are further than we got.",
        scp: Some("stairwell"),
    },
    LoreEntry {
        id: 41,
        title: "Do Not Turn Back",
        body: "It never chases. That is the rule and the rule is a lie. The moment you turn to climb back up, it is behind you. Close enough to touch. Keep going down. The door is at the bottom.",
        scp: Some("stairwell"),
    },
    LoreEntry {
        id: 42,
        title: "Receipt, Back Side",
        body: "Bought nothing. Walked for three days. The arrows on the floor only ever point one way, and only while it is bright.",
        scp: Some("store"),
    },
    LoreEntry {
        id: 43,
        title: "Staff Only",
        body: "They have no faces and they let you browse. They always let you browse. Until the chime.",
        scp: Some("store"),
    },
    LoreEntry {
        id: 44,
        title: "Display Bed",
        body: "When it went dark I got under one of the display beds and held my breath. Something in a yellow shirt stood beside it for a long, long time.",
        scp: Some("store"),
    },
    LoreEntry {
        id: 45,
        title: "Wrong House",
        body: "The kitchen was from one house and the stairs were from another. Somebody took these rooms. Somebody is still taking them.",
        scp: Some("house"),
    },
    LoreEntry {
        id: 46,
        title: "Keep It Dark",
        body: "Stay out of the light. I know how that sounds. In the dark they are only smoke.",
        scp: Some("house"),
    },
    LoreEntry {
        id: 47,
        title: "Where the Lamps Go",
        body: "Every lamp in this place ends up in the same room in the middle. I think it keeps them. I think it needs them.",
        scp: Some("house"),
    },
    LoreEntry {
        id: 48,
        title: "The Front Door",
        body: "Whatever you do, close the front door behind you. It will not close while the middle room is lit.",
        scp: Some("house"),
    },
    LoreEntry {
        id: 49,
        title: "Count the Doors",
        body: "Count the doors going in. Then count them back out. I stopped counting and now I don't know which way is out.",
        scp: Some("loop"),
    },
    LoreEntry {
        id: 50,
        title: "The Plant",
        body: "I left a marker by the plant. Next time round the plant was on the other side of the room. The marker wasn't.",
        scp: Some("loop"),
    },
    LoreEntry {
        id: 51,
        title: "The First Room",
        body: "There was a door in the first room. There was. I keep going round to check and the rooms keep getting worse.",
        scp: Some("loop"),
    },
    // the Building's (`docs/design/MEGASTRUCTURE.md`): they lie only on its floors
    LoreEntry {
        id: 52,
        title: "Notice to Residents",
        body: "IN THE EVENT OF A SELF-ASSEMBLY: go into the nearest cell. Turn the wheel until it stops. Do not open the door until the long tone. Do not open the door to anyone, and answer no knock until it is over. If the wheel turns, hold it. Do not knock where the cleaners have marked. The Building cares for you.",
        scp: Some("building"),
    },
    LoreEntry {
        id: 53,
        title: "Cell Plate",
        body: "CELL 412-C. FOUR PERSONS. KEEP THE WHEEL CLEAN. KEEP THE BENCH CLEAR.",
        scp: Some("building"),
    },
    LoreEntry {
        id: 54,
        title: "Cleaning Log",
        body: "Storey 1430 cleaned. 1431 to 1434 poured, the stairs with them. Two doors did not answer: marked. One of us knocked at one after, by mistake. It knocked back the way he had knocked. The siren before we were at the stairs. Not entered.",
        scp: Some("building"),
    },
    LoreEntry {
        id: 55,
        title: "Survey: The Well",
        body: "Galleries round a well, a storey over a storey, up and down out of sight. A few windows lit. The doors are shut from inside, all of them, on every storey. I knocked at a few. Once somebody came to the door and did not open it, and after there was something on the step. Where the tape was, I never heard anyone.",
        scp: Some("building"),
    },
    LoreEntry {
        id: 56,
        title: "Survey: The Stair Halls",
        body: "All stone here. Some of the flights go somewhere. Some cross the dark from one nothing to another and have no rail. I would not try one.",
        scp: Some("building"),
    },
    LoreEntry {
        id: 57,
        title: "Survey: The Works",
        body: "Machines the size of houses, cold. A ceiling so far up that the lamps on it look like stars, most of them out. The way down is not a stair here.",
        scp: Some("building"),
    },
    LoreEntry {
        id: 58,
        title: "Ration Coupon",
        body: "ONE PORTION. CONCENTRATE, GREY. SHIFT 4, CYCLE 211. NOT VALID ONCE THE SIREN HAS SOUNDED.",
        scp: Some("building"),
    },
];

/// `SCP_OMENS`: what the player notices on arriving at an anomaly's level
pub fn scp_omen(key: &str) -> Option<&'static str> {
    Some(match key {
        "stairwell" => "Far below you, somebody is crying.",
        "store" => "A two-note chime, somewhere overhead. The air smells of sawdust and cinnamon.",
        "house" => "None of these rooms remember the same house.",
        "loop" => "Somewhere a door clicks shut. Then again. Then again.",
        _ => return None,
    })
}

/// One of `LORE_ARCS`: grouped lore ids that form a story.
#[derive(Clone, Copy, Debug)]
pub struct LoreArc {
    pub name: &'static str,
    pub ids: &'static [usize],
    pub color: u32,
}
/// The lore arcs, in order. `color` tints boosted (continuation) notes.
pub static LORE_ARCS: [LoreArc; 6] = [
    LoreArc { name: "ELIAS", ids: &[7, 8, 24], color: 0x60a0ff },     // cool blue
    LoreArc { name: "M.'S RULES", ids: &[3, 4, 5], color: 0xffb060 }, // warm amber
    LoreArc { name: "THE ENTITIES", ids: &[9, 10, 11], color: 0xff5060 }, // red
    LoreArc { name: "THE RITUAL", ids: &[2, 14, 26], color: 0xa0f090 }, // soft green
    LoreArc { name: "THE STAIRWELL", ids: &[36, 38, 39, 41], color: 0xd8d2c4 }, // the Face's pallor
    LoreArc { name: "THE BUILDING", ids: &[52, 54, 55, 56, 57], color: 0xb8a4c4 }, // the fog's violet
];

fn hex6(c: u32) -> String {
    format!("#{c:06x}")
}
/// `s` padded with spaces to `n` characters
fn pad_end(s: &str, n: usize) -> String {
    let l = s.chars().count();
    if l >= n { s.to_string() } else { format!("{}{}", s, " ".repeat(n - l)) }
}
fn yn(b: bool) -> &'static str {
    if b { "y" } else { "n" }
}
fn fx(v: f64, d: usize) -> String {
    fmt_fixed(v, d)
}
fn ns(v: f64) -> String {
    fmt_num(v)
}
fn sum_vals(m: Option<&std::collections::BTreeMap<String, f64>>) -> f64 {
    m.map_or(0.0, |m| m.values().sum())
}

/// a journal entry id: a lore id, or the sentinels -1 (epilogue), -2 (index),
/// -3 (medals), or her notebook's page for level n (`notebook_journal_id`)
pub type JournalId = i64;

/// The journal id of her page for level `n` (−100 − n)
pub fn notebook_journal_id(n: i32) -> JournalId {
    -100 - n as JournalId
}

impl Game {
    // ------------------------------------------------------------ startup
    /// Startup work: the HUD's renderer state
    pub fn init_hud(&mut self) {
        self.hud_ui = crate::ui::draw::HudUi::default();
    }

    // ------------------------------------------------------------ journal
    pub fn journal_sorted_ids(&self) -> Vec<usize> {
        self.lore_found.iter().copied().collect()
    }
    /// → (title, body)
    pub fn current_epilogue(&self) -> (String, String) {
        let mut lines: Vec<&str> = vec![JOURNAL_EPILOGUE_BASE];
        let bonuses: Vec<&str> = EPILOGUE_MEDAL_LINES.iter().filter(|m| (m.1)(self)).map(|m| m.2).collect();
        if !bonuses.is_empty() {
            lines.push("");
            lines.extend(bonuses);
        }
        ("EPILOGUE".into(), lines.join("\n"))
    }
    /// The cover (-2), the medals page (-3) once a
    /// medal is held, the sorted lore ids, then the epilogue (-1) once Archivist.
    pub fn journal_entries_in_order(&self) -> Vec<JournalId> {
        // her notebook first, in the order of the descent: the pages taken,
        // and a torn edge for each floor passed without taking hers
        let mut ids: Vec<JournalId> = crate::story::notebook::notebook(self.run_seed)
            .into_iter()
            .filter(|(n, p)| self.notebook.contains(p.id) || *n < self.level_num)
            .map(|(n, _)| notebook_journal_id(n))
            .collect();
        if self.notebook.is_empty() {
            ids.clear();
        }
        // her note by the door (the way in), before her pages, if you took it
        if self.notebook.contains(crate::story::notebook::DOOR_NOTE.id) {
            ids.insert(0, notebook_journal_id(0));
        }
        ids.extend(self.lore_found.iter().map(|&i| i as JournalId));
        // what you took (`secrets`), last, in your hand: the act, never the effect
        if !self.took.is_empty() {
            ids.push(-4);
        }
        if ids.is_empty() {
            return ids;
        }
        ids.insert(0, -2);
        if self.lore_archivist_shown
            || self.survivor_shown
            || self.storyteller_shown
            || self.completionist_shown
            || self.ironwill_shown
            || self.her_advice_shown
        {
            ids.insert(1, -3); // right after cover
        }
        if self.lore_archivist_shown {
            ids.push(-1);
        }
        ids
    }
    pub fn medals_page_markup(&self) -> String {
        struct Row {
            earned: bool,
            color: &'static str,
            name: &'static str,
            crit: &'static str,
        }
        let mut rows = vec![
            Row { earned: self.lore_archivist_shown, color: "#f8e0a0", name: "ARCHIVIST", crit: "Every torn note found" },
            Row { earned: self.survivor_shown, color: "#a8d8f0", name: "SURVIVOR", crit: "Level 10 in one descent" },
            Row { earned: self.storyteller_shown, color: "#d8b0f0", name: "STORYTELLER", crit: "Every story pieced together" },
            Row {
                earned: self.completionist_shown,
                color: "#ffedb0",
                name: "COMPLETIONIST",
                crit: "Archivist, Survivor and Storyteller at once",
            },
            Row { earned: self.ironwill_shown, color: "#a0f0d8", name: "IRONWILL", crit: "Level 5 without dying once" },
            Row { earned: self.her_advice_shown, color: "#e0c8a8", name: "HER ADVICE", crit: "Did as she asked at the door" },
        ];
        // stable sort: earned medals to the top
        rows.sort_by_key(|r| if r.earned { 0 } else { 1 });
        let mut row_strings: Vec<String> = vec![];
        let mut last_earned: Option<bool> = None;
        for r in &rows {
            if last_earned == Some(true) && !r.earned {
                row_strings.push("  <span style=\"opacity:0.35\">─────────────────────────────────</span>".into());
            }
            let badge = if r.earned {
                format!("<span style=\"color:{c};text-shadow:0 0 4px {c}\">◆</span>", c = r.color)
            } else {
                "<span style=\"color:rgba(120,110,90,0.6)\">◇</span>".to_string()
            };
            let name_span = if r.earned {
                format!("<span style=\"color:{c};text-shadow:0 0 3px {c}\">{n}</span>", c = r.color, n = r.name)
            } else {
                format!("<span style=\"color:rgba(140,130,110,0.6)\">{}</span>", r.name)
            };
            row_strings.push(format!("  {}  {}  —  <span style=\"opacity:0.7\">{}</span>", badge, name_span, r.crit));
            last_earned = Some(r.earned);
        }
        let lines = row_strings.join("\n");
        let total = rows.iter().filter(|r| r.earned).count();
        format!("Medals of this descent: <span style=\"color:#f8e0a0\">{}</span> of {}.\n\n{}", total, rows.len(), lines)
    }
    pub fn journal_cover_text(&self) -> String {
        let lines = LORE_ARCS
            .iter()
            .map(|arc| {
                let found = arc.ids.iter().filter(|id| self.lore_found.contains(id)).count();
                let state = if found == arc.ids.len() { "whole".to_string() } else { format!("{} of {}", found, arc.ids.len()) };
                let hex = hex6(arc.color);
                let name = crate::ui::rest::calm(arc.name);
                format!("  <span style=\"color:{hex}\">■</span>  {name}  —  {state}")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let total_found = self.lore_found.len();
        let total = LORE_ENTRIES.len();
        let book = crate::story::notebook::notebook(self.run_seed);
        let pages = book.iter().filter(|(_, p)| self.notebook.contains(p.id)).count();
        format!("Her notebook: {} of {} pages.\nTorn notes: {} of {}.\n\n{}", pages, book.len(), total_found, total, lines)
    }
    pub fn journal_render(&mut self) {
        let ids = self.journal_entries_in_order();
        if ids.is_empty() {
            self.ui.journal_entry_title.set_text("NOTHING YET");
            let body = "Torn pages lie on the floors. What you read is kept here.";
            self.ui.journal_entry_body.set_text(body);
            self.ui.journal_idx.set_text("0 / 0");
            self.ui.journal_prev.set_attr("disabled", "true");
            self.ui.journal_next.set_attr("disabled", "true");
            return;
        }
        self.journal_cursor = clamp(self.journal_cursor, 0.0, (ids.len() - 1) as f64);
        let ci = self.journal_cursor as usize;
        let cur = ids[ci];
        let (title, body) = match cur {
            -1 => self.current_epilogue(),
            -2 => ("INDEX".to_string(), self.journal_cover_text()),
            -3 => ("MEDALS".to_string(), self.medals_page_markup()),
            -4 => ("WHAT I TOOK".to_string(), self.what_i_took_page()),
            c if c == notebook_journal_id(0) => {
                ("HER NOTE  ·  BY THE DOOR".to_string(), crate::story::notebook::DOOR_NOTE.body.to_string())
            }
            c if c <= -100 => {
                let n = (-100 - c) as i32;
                let book = crate::story::notebook::notebook(self.run_seed);
                let k = book.iter().position(|(m, _)| *m == n).map_or(0, |k| k + 1);
                let title = format!("HER NOTEBOOK  ·  {k}/{}", book.len());
                match crate::story::notebook::page_for_level(self.run_seed, n).filter(|p| self.notebook.contains(p.id)) {
                    Some(p) => (title, p.body.to_string()),
                    None => (title, "A torn edge, where a page was.".to_string()),
                }
            }
            _ => {
                let e = &LORE_ENTRIES[cur as usize];
                (e.title.to_string(), e.body.to_string())
            }
        };
        // Arc annotation: "ELIAS · 2/3" after the title of an arc's note
        let mut arc_suffix = String::new();
        if cur >= 0 {
            for arc in LORE_ARCS.iter() {
                if let Some(idx) = arc.ids.iter().position(|&i| i as JournalId == cur) {
                    arc_suffix = format!("  ·  {} {}/{}", arc.name, idx + 1, arc.ids.len());
                    break;
                }
            }
        }
        self.ui.journal_entry_title.set_text(&format!("{title}{arc_suffix}"));
        // Cover + medals pages use markup (colour spans); lore + epilogue use plain text.
        self.ui.journal_entry_body.remove_class("cover-fade");
        if cur == -2 || cur == -3 {
            self.ui.journal_entry_body.set_markup(&body);
            if cur == -2 {
                // re-adding the class restarts the fade even after a previous cover render
                self.ui.journal_entry_body.add_class("cover-fade");
            }
            // medals page audio flourish, only when newly arriving at the page
            if cur == -3 && self.last_rendered_cur != Some(-3) && self.ac.is_some() {
                self.blip(1760.0, 0.9, "sine", 0.09, None, 0.0, 0.0);
                self.blip(2640.0, 1.1, "sine", 0.06, None, 0.08, 0.0);
            }
        } else {
            self.ui.journal_entry_body.set_text(&body);
            // Epilogue tier chord — note count scales with medals held; only on the edge INTO the epilogue.
            if cur == -1 && self.last_rendered_cur != Some(-1) && self.ac.is_some() {
                let medal_count = EPILOGUE_MEDAL_LINES.iter().filter(|m| (m.1)(self)).count();
                let notes = [523.0, 659.0, 784.0, 1046.0, 1319.0, 1568.0]; // C E G C E G
                let base_gain = 0.09 + medal_count as f64 * 0.010;
                let bright_boost = (medal_count as f64 - 3.0).max(0.0) * 0.012;
                let mut i = 0usize;
                while i <= medal_count && i < notes.len() {
                    let gain = base_gain - i as f64 * 0.008 + if i >= 3 { bright_boost } else { 0.0 };
                    self.blip(notes[i], 1.6 + i as f64 * 0.2, "sine", gain, None, i as f64 * 0.10, 0.0);
                    i += 1;
                }
            }
        }
        self.last_rendered_cur = Some(cur);
        let found_label = format!("{}/{} FOUND", self.lore_found.len(), LORE_ENTRIES.len());
        let epilogue_label = if self.lore_archivist_shown { "  ·  EPILOGUE UNLOCKED" } else { "" };
        self.ui.journal_idx.set_text(&format!("{} / {}  ·  {}{}", ci + 1, ids.len(), found_label, epilogue_label));
        self.ui.journal_prev.set_attr("disabled", if ci == 0 { "true" } else { "false" });
        self.ui.journal_next.set_attr("disabled", if ci == ids.len() - 1 { "true" } else { "false" });
    }
    pub fn journal_prev(&mut self) {
        if self.journal_cursor > 0.0 {
            self.journal_cursor -= 1.0;
            self.journal_render();
            // Landing on the cover plays a soft chime whose pitch rises with arc progress
            let ids = self.journal_entries_in_order();
            let landed_on_cover = ids.get(self.journal_cursor as usize) == Some(&-2);
            if landed_on_cover {
                if self.ac.is_some() {
                    let arcs = self.lore_arcs_completed.len() as f64;
                    let base = 1200.0 + arcs * 75.0;
                    let upper_boost = arcs * 0.008;
                    self.blip(base, 1.0, "sine", 0.08, None, 0.0, 0.0);
                    self.blip(base * 1.5, 1.2, "sine", 0.06 + upper_boost, None, 0.10, 0.0);
                    self.blip(base * 2.0, 1.4, "sine", 0.04 + upper_boost, None, 0.22, 0.0);
                }
            } else {
                self.sfx_page_flip();
            }
        }
    }
    pub fn journal_next(&mut self) {
        let ids = self.journal_entries_in_order();
        if (self.journal_cursor as usize) + 1 < ids.len() {
            self.journal_cursor += 1.0;
            self.journal_render();
            self.sfx_page_flip();
        }
    }
    pub fn toggle_journal(&mut self) {
        if self.state != "playing" {
            return;
        }
        // (J while the way in's note is being read takes it (W11); the
        // journal opens as it otherwise would)
        if self.tunnel_note_take() {
            return;
        }
        self.input.wheel_acc = 0.0;
        self.journal_open = !self.journal_open;
        let open = self.journal_open;
        self.ui.journal.toggle_class("on", open);
        if open {
            let ids = self.journal_entries_in_order();
            // open on the page just taken, else on the newest / the epilogue
            self.journal_cursor = match self.journal_newest.take().and_then(|n| ids.iter().position(|&i| i == n)) {
                Some(k) => k as f64,
                None => (ids.len() as f64 - 1.0).max(0.0),
            };
            self.journal_render();
            // (the view and the mouse stay yours: the notebook is in your hands)
            // 20% chance of a paper rustle instead of a page flip on open
            if rnd() < 0.20 {
                self.sfx_paper_rustle();
            } else {
                self.sfx_page_flip();
            }
        }
    }

    // ------------------------------------------------------------ debug panel
    pub fn toggle_debug(&mut self) {
        self.debug_on = !self.debug_on;
        let on = self.debug_on;
        self.ui.debug.toggle_class("on", on);
    }
    /// The [F3] debug panel's text, rebuilt from the current state.
    pub fn update_debug(&mut self) {
        if !self.debug_on {
            return;
        }
        let wk = self.weather_key();
        let (px, pz) = (self.player.pos.x, self.player.pos.z);
        let (tile_x, tile_z) = (self.tx(px), self.tz(pz));
        let rid: i64 =
            if self.in_grid(tile_x, tile_z) { self.region_map.get(self.t_idx(tile_x, tile_z)).map_or(-1, |&r| r as i64) } else { -1 };
        let info = if rid >= 0 { self.region_info.get(rid as usize).cloned() } else { None };
        let yaw = ((self.player.yaw * 180.0 / PI) % 360.0 + 360.0) % 360.0;
        let pitch = self.player.pitch * 180.0 / PI;
        let in_pool = self.pool_bounds.is_some_and(|b| px > b.min_x && px < b.max_x && pz > b.min_z && pz < b.max_z);
        let mut flag_list: Vec<&str> = vec![];
        if let Some(i) = &info {
            if i.flags & crate::visuals::lighting::RF_DARK != 0 {
                flag_list.push("DARK");
            }
            if i.flags & crate::visuals::lighting::RF_MOSS != 0 {
                flag_list.push("MOSS");
            }
        }
        let seed_hex = format!("{:08x}", self.current_seed);
        let run_hex = format!("{:08x}", self.run_seed);
        let p = &self.player;
        let mut s = String::with_capacity(8192);
        use std::fmt::Write;
        let _ = write!(
            s,
            "── DEBUG [F3] ──\nlevel     {}\nrunSeed   0x{}\nlevelSeed 0x{}\ngrid      {} × {}\nfps       {}\ndeaths    {}\n",
            self.level_num,
            run_hex,
            seed_hex,
            self.w,
            self.h,
            fx(self.fps, 1),
            ns(self.death_count)
        );
        let _ = write!(
            s,
            "─ player ─\npos       {}, {}, {}\ntile      {}, {}\nyaw/pitch {}°, {}°\nsanity    {} / {}\nbattery   {} / {}\nstamina   {} / {}\nflash     {}\ncrouch    {}\nin-pool   {}\nbottles   {}   batteries {}   papers {}\n",
            fx(px, 2),
            fx(p.eye_h, 2),
            fx(pz, 2),
            tile_x,
            tile_z,
            fx(yaw, 1),
            fx(pitch, 1),
            fx(p.sanity, 0),
            ns(SAN_MAX),
            fx(p.battery, 0),
            ns(BAT_MAX),
            fx(p.stamina, 0),
            ns(STAM_MAX),
            if p.flashlight_on { "ON" } else { "off" },
            if p.crouch { "yes" } else { "no" },
            if in_pool { "yes" } else { "no" },
            p.bottles,
            p.batteries,
            p.papers
        );
        let _ = write!(
            s,
            "─ crit-sanity ─\ncritAccum {}s   whisperChance {}\nbeat      {}s   whisperT {}s\n",
            fx(self.crit_sanity_accum, 1),
            fx(0.30 + clamp((self.crit_sanity_accum - 10.0) / 30.0, 0.0, 1.0) * 0.30, 2),
            fx(self.sanity_beat_t, 2),
            fx(self.sanity_whisper_t, 1)
        );
        // ─ audio keys ─
        let lfo = self.audio.safe_room_lfo.as_ref().map_or_else(|| "-".into(), |n| fx(n.frequency().value(), 3));
        let carrier = self.audio.safe_room_trem_carrier.as_ref().map_or_else(|| "-".into(), |n| fx(n.frequency().value(), 1));
        let det = tables::carrier_weather_detune(wk).unwrap_or(0.0);
        let _ = write!(
            s,
            "─ audio keys ─\nsafeRoom    LFO={} Hz  carrier={} Hz  wMul={}  cOff={}\n",
            lfo,
            carrier,
            fx(tables::lfo_weather_mul(wk).unwrap_or(1.0), 2),
            if det >= 0.0 { "+" } else { "" }.to_string() + &ns(det)
        );
        let dash = || "-".to_string();
        let _ = write!(
            s,
            "─ region {} ─\nwall  {}   ceil {}   floor {}\nflags [{}]\n",
            rid,
            info.as_ref().map_or_else(dash, |i| i.wall.to_string()),
            info.as_ref().map_or_else(dash, |i| i.ceil.to_string()),
            info.as_ref().map_or_else(dash, |i| i.floor.to_string()),
            flag_list.join(", ")
        );
        // ─ entities ─
        let ents = self
            .entities
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let ep = e.pos();
                format!("  #{} {} state={} pos={},{}", i, pad_end(&e.kind, 8), pad_end(&e.state, 8), fx(ep.x, 1), fx(ep.z, 1))
            })
            .collect::<Vec<_>>()
            .join("\n");
        let _ = write!(s, "─ entities ({}) ─\n{}\n", self.entities.len(), if ents.is_empty() { "  none".to_string() } else { ents });
        // ─ switches ─
        let sws = self
            .light_switches
            .iter()
            .enumerate()
            .map(|(i, sw)| {
                let tag = if sw.faulty { "FAULT" } else { "ok   " };
                let arm = sw.f.get("armT").copied().unwrap_or(0.0);
                let arm_val = if arm > 0.0 { fx(arm, 2) } else { "-".into() };
                let cd = sw.f.get("motionCooldown").copied().unwrap_or(0.0);
                let cd_val = if cd > 0.0 { fx(cd, 1) } else { "-".into() };
                let near = if sw.b.get("wasInRange").copied().unwrap_or(false) { "IN " } else { "   " };
                // TODO: the placard name has no field on `records::LightSwitch`; it is read from the group's user data (`label`) when the world build sets it
                let label = sw.g.as_ref().and_then(|g| g.r().user.s.get("label").cloned()).unwrap_or_default();
                format!("  #{} {} on={} arm={} cd={} {}\"{}\"", i, tag, yn(sw.on), arm_val, cd_val, near, label)
            })
            .collect::<Vec<_>>()
            .join("\n");
        let _ = write!(
            s,
            "─ switches ({}) trips={} ─\n{}\n",
            self.light_switches.len(),
            ns(self.faulty_trip_count),
            if sws.is_empty() { "  none".to_string() } else { sws }
        );
        let _ = writeln!(
            s,
            "─ mileshown archive={}({}/{}+{}/{}) ─",
            yn(self.archive_milestone_shown),
            self.lore_found.len(),
            LORE_ENTRIES.len(),
            self.lore_arcs_completed.len(),
            LORE_ARCS.len()
        );
        // ─ battery cue ─
        {
            let bs = self.beam_battery_scale(0.4);
            let li = self.beam_battery_scale(0.5);
            let di = self.beam_battery_scale(0.6);
            let warm = if self.player.flashlight_on { fx(1.0 - bs, 2) } else { "-".into() };
            let cboost = if self.player.flashlight_on { fx(1.0 + 0.15 * (1.0 - self.beam_battery_scale(0.0)), 2) } else { "1.00".into() };
            let pd_floor = tables::panel_dim_floor_by_weather(wk).or(tables::panel_dim_floor_by_weather("normal")).unwrap();
            let pd_radius = tables::panel_dim_radius_by_weather(wk).or(tables::panel_dim_radius_by_weather("normal")).unwrap();
            let pd_live = self.beam_battery_scale(pd_floor);
            let pd_falloff = tables::panel_dim_falloff_by_weather(wk).or(tables::panel_dim_falloff_by_weather("normal")).unwrap();
            let _ = write!(
                s,
                "─ battery cue (dying beam) ─\n  bScale={}  lightMul={}  distMul={}  warm={}  candleBoost={}\n  panelDim  floor={}  depth={}  radius={}m  falloff={}  live={}\n",
                fx(bs, 2),
                fx(li, 2),
                fx(di, 2),
                warm,
                cboost,
                ns(pd_floor),
                fx(1.0 - pd_floor, 3),
                ns(pd_radius),
                ns(pd_falloff),
                fx(pd_live, 3)
            );
        }
        let (ft, ct) = (self.footstep_fx_tally, self.crouch_fx_tally);
        let _ = write!(
            s,
            "─ footstep fx tally ─\n  walk    wet={} still={} electric={} haunted={} derelict={} normal={}\n  crouch  wet={} still={} electric={} haunted={} derelict={} normal={}\n",
            ns(ft.wet),
            ns(ft.still),
            ns(ft.electric),
            ns(ft.haunted),
            ns(ft.derelict),
            ns(ft.normal),
            ns(ct.wet),
            ns(ct.still),
            ns(ct.electric),
            ns(ct.haunted),
            ns(ct.derelict),
            ns(ct.normal)
        );
        let rain_gain = self.audio.rain_hiss_gain.as_ref().map_or_else(|| "-".into(), |n| fx(n.gain().value(), 3));
        let _ = write!(
            s,
            "─ rain hiss ─\n  rainScore={}  gain={}  windows={}\n",
            fx(self.rain_score_current, 2),
            rain_gain,
            self.rain_windows.len()
        );
        // ─ ripples ─
        {
            let active: Vec<&crate::base::records::PooledFx> = self.ripples.iter().filter(|r| r.t > 0.0).collect();
            let body = if active.is_empty() {
                "  none active".to_string()
            } else {
                active
                    .iter()
                    .enumerate()
                    .map(|(i, r)| {
                        let rp = r.obj.pos();
                        let (dx, dz) = (rp.x - self.player.pos.x, rp.z - self.player.pos.z);
                        let d = (dx * dx + dz * dz).sqrt();
                        let op = r.obj.mats().first().map_or(0.0, |m| m.opacity_v());
                        format!("  #{} t={}s  d={}m  op={}", i, fx(r.t, 2), fx(d, 1), fx(op, 2))
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let _ = write!(s, "─ ripples ─\n{body}\n");
        }
        // ─ rare-tier timers ─
        {
            let f = |name: &str, t: f64| format!("{}={}{}", name, fx(t, 1), if t < 5.0 { "<" } else { "" });
            let parts = [
                f("thunder", self.amb_timers.wet_thunder_timer),
                f("echo", self.amb_timers.still_echo_timer),
                f("grinder", self.amb_timers.derelict_grinder_timer),
                f("surge", self.amb_timers.electric_surge_timer),
                f("step", self.amb_timers.haunted_step_timer),
                f("chime", self.amb_timers.normal_notice_timer),
                f("knock", self.amb_timers.distant_knock_timer),
                f("door", self.amb_timers.door_opened_timer),
                f("ding", self.amb_timers.elevator_ding_timer),
                f("voice", self.amb_timers.voice_sample_timer),
                f("static", self.amb_timers.static_burst_timer),
                f("shift", self.amb_timers.reality_shift_timer),
                f("patt", self.amb_timers.pattern_break_timer),
                f("skip", self.amb_timers.clock_skip_timer),
            ];
            let _ = write!(s, "─ rare-tier timers (seconds until fire, < = imminent) ─\n  {}\n", parts.join("  "));
        }
        // ─ descent ─
        {
            let ld = self.level_depth_mul();
            let cd = self.chime_depth_mul();
            let dread = (1.0 - ld) * 0.8;
            let fog_mul = 1.0 + (1.0 - cd) * 1.05;
            let dist_descent = 0.5 + 0.5 * ld;
            let light_depth = 0.7 + 0.3 * ld;
            let dust_d = 0.75 + 0.25 * ld;
            let panel_amp_boost = 1.0 + (1.0 - ld) * 0.4;
            let int_desc = 0.65 + 0.35 * ld;
            let _ = write!(
                s,
                "─ descent (deep-level effects) ─\n  level={}  vignette=+{}\n  atmos  fogMul={}  fog×={}  bg×={}  dust×{}\n  light  light×{}  int×{}  range×{}  panel×{}  amp×{}\n",
                self.level_num,
                fx(dread, 3),
                fx(fog_mul, 3),
                fx(cd, 3),
                fx(cd, 3),
                fx(dust_d, 3),
                fx(light_depth, 3),
                fx(int_desc, 3),
                fx(dist_descent, 3),
                fx(ld, 3),
                fx(panel_amp_boost, 3)
            );
        }
        {
            let src = self.audio.safe_room_lfo.as_ref().map_or_else(|| "-".into(), |n| fx(n.frequency().value(), 3));
            let flame = tables::flame_breath_amp_by_weather(wk).or(tables::flame_breath_amp_by_weather("normal")).unwrap();
            let slope = tables::level_depth_slope_by_weather(wk).or(tables::level_depth_slope_by_weather("normal")).unwrap();
            let _ = write!(
                s,
                "─ room breath (LFO drives all) ─\n  src={}Hz  vignette={}  panel={}  flame={}  levelDepth={}  chimeDepth={}  slope={}  descentDread={}  fogMul={}\n",
                src,
                fx(self.hum_pulse_amp_current, 3),
                fx(self.panel_lfo_amp_current, 3),
                fx(flame, 3),
                fx(self.level_depth_mul(), 3),
                fx(self.chime_depth_mul(), 3),
                fx(slope, 3),
                fx((1.0 - self.level_depth_mul()) * 0.8, 3),
                fx(1.0 + (1.0 - self.chime_depth_mul()) * 1.05, 3)
            );
        }
        // ─ sanity breakdown ─
        {
            let sv = self.player.sanity / SAN_MAX;
            let roll_active = sv < 0.50;
            let hue_active = sv < 0.20;
            let detune_active = sv < 0.20;
            let bright_active = sv < 0.30;
            let san_timer = if sv >= 0.30 { 1.00 } else { 1.0 / (1.0 + (1.0 - sv / 0.30) * 0.5) };
            let dsc_timer = 1.0 / self.descent_boost_mul(0.15);
            let san_gain = if sv >= 0.30 { 1.00 } else { 1.0 + (1.0 - sv / 0.30) * 0.35 };
            let dsc_gain = self.descent_boost_mul(0.25);
            let dread_period =
                tables::sanity_dread_period_ms_by_weather(wk).or(tables::sanity_dread_period_ms_by_weather("normal")).unwrap()
                    / self.descent_freq_boost();
            let _ = write!(
                s,
                "─ sanity breakdown ─\n  s={}%  gates: roll={}  hue={}  detune={}  bright={}  dreadT={}ms\n  muls   sanTimer={}×dscTimer={}  sanGain={}×dscGain={}\n  chimes rec={} imp={} brk={} mini={}\n",
                fx(sv * 100.0, 0),
                yn(roll_active),
                yn(hue_active),
                yn(detune_active),
                yn(bright_active),
                fx(dread_period, 0),
                fx(san_timer, 2),
                fx(dsc_timer, 2),
                fx(san_gain, 2),
                fx(dsc_gain, 2),
                ns(self.sanity_recovery_tally),
                ns(self.sanity_impaired_tally),
                ns(self.sanity_breaking_tally),
                ns(self.sanity_mini_tally)
            );
        }
        // ─ player rhythms ─
        {
            let idle = tables::idle_breath_by_weather(wk).or(tables::idle_breath_by_weather("normal")).unwrap();
            let active = if self.player.sanity < 50.0 { format!("y {}", fx(1.0 - self.player.sanity / 50.0, 2)) } else { "n".into() };
            let sv = self.player.sanity / SAN_MAX;
            let panic = if sv < 0.30 { 1.0 - sv / 0.30 } else { 0.0 };
            let stam_crouch_wobble =
                if self.player.crouch && self.player.stamina < 40.0 { fx(1.0 - self.player.stamina / 40.0, 2) } else { "-".into() };
            let row_dip_mag = tables::stamina_dip_mag_by_weather(wk).or(tables::stamina_dip_mag_by_weather("normal")).unwrap();
            let stam_dip = if !self.player.crouch && self.player.stamina < 30.0 {
                fx((1.0 - self.player.stamina / 30.0) * row_dip_mag, 3)
            } else {
                "-".into()
            };
            let _ = write!(
                s,
                "─ player rhythms ─\n  idleAmp={}  idleFreq={}Hz  crouchTilt={}rad  bobDsc={}  bobRate={}\n  sanityAmp={}  sanityFreq={}Hz  active={}\n  panicBreath  freqMul={}x  ampMul={}x  panic={}  stamWobble={}  stamDip={}rad\n",
                fx(idle.amp, 3),
                fx(idle.freq, 2),
                fx(self.crouch_tilt_mag_current, 3),
                fx(self.descent_amp_boost(), 3),
                fx(2.1 * self.descent_boost_mul(0.15), 3),
                fx(self.sanity_roll_amp_current, 3),
                fx(self.sanity_roll_freq_current, 2),
                active,
                fx(1.0 + panic * 0.6, 2),
                fx(1.0 - panic * 0.30, 2),
                fx(panic, 2),
                stam_crouch_wobble,
                stam_dip
            );
        }
        // ─ stamina breath ─
        {
            let br = tables::stamina_breath_by_weather(wk).or(tables::stamina_breath_by_weather("normal")).unwrap();
            let a = &self.audio;
            let g = a.stamina_breath_gain.as_ref().map_or_else(|| "-".into(), |n| fx(n.gain().value(), 4));
            let f = a.stamina_breath_lfo.as_ref().map_or_else(|| "-".into(), |n| fx(n.frequency().value(), 3));
            let lp = a.stamina_breath_lp.as_ref().map_or_else(|| "-".into(), |n| fx(n.frequency().value(), 0));
            let q = a.stamina_breath_lp.as_ref().map_or_else(|| "-".into(), |n| fx(n.q().value(), 2));
            let sg = a.stamina_breath_sub_gain.as_ref().map_or_else(|| "-".into(), |n| fx(n.gain().value(), 4));
            let sf = a.stamina_breath_sub_osc.as_ref().map_or_else(|| "-".into(), |n| fx(n.frequency().value(), 0));
            let pn = a.stamina_breath_panner.as_ref().map_or_else(|| "-".into(), |n| fx(n.pan().value(), 2));
            let _ = write!(
                s,
                "─ stamina breath ─\n  gain={}  freq={}Hz  lp={}Hz  q={}  sub={}@{}Hz  pan={}\n  peaks[{}]  g={}  rBase={}  rGain={}  sub={}@{}  pan={}@{}\n",
                g,
                f,
                lp,
                q,
                sg,
                sf,
                pn,
                if wk.is_empty() { "?" } else { wk },
                ns(br.gain),
                ns(br.rate_base),
                ns(br.rate_gain),
                ns(br.sub_gain),
                ns(br.sub_freq),
                ns(br.pan_depth),
                ns(br.pan_rate)
            );
        }
        // ─ rare events ─
        {
            let kt = tables::knock_timbre_by_weather(wk).or(tables::knock_timbre_by_weather("normal")).unwrap();
            let stagger = self.knock_flash_t > 0.3
                || self.door_opened_flash_t > 0.3
                || self.elevator_ding_flash_t > 0.3
                || self.voice_sample_flash_t > 0.3
                || self.static_burst_flash_t > 0.3;
            let age =
                if self.ac.is_some() && self.last_rare_fire_t > 0.0 { fx(self.ac_time() - self.last_rare_fire_t, 1) } else { "-".into() };
            let ta = |k: &str| ns(sum_vals(self.rare_event_tally.get(k)));
            let settle_cd =
                if self.amb_timers.settle_timer > 0.0 { format!("{}s", fx(self.amb_timers.settle_timer, 1)) } else { "-".into() };
            let door_dim = tables::door_dim_by_weather(wk).or(tables::door_dim_by_weather("normal")).unwrap();
            let ding_br = tables::ding_bright_by_weather(wk).or(tables::ding_bright_by_weather("normal")).unwrap();
            let voice_hue_r = tables::voice_hue_by_weather(wk).or(tables::voice_hue_by_weather("normal")).unwrap().r;
            let _ = write!(
                s,
                "─ rare events ─\n  knock  cd={}s  flashT={}  tintT={}  lastPan={}\n  timbre  freq={}Hz  noise={}Hz  gainMul={}\n  door   cd={}s  flashT={}  dimT={}\n  ding   cd={}s  flashT={}  brightT={}\n  voice  cd={}s  flashT={}\n  static cd={}s  flashT={}\n  shift  cd={}s  envT={}  settleCd={}\n  patt   cd={}s  envT={}\n  skip   cd={}s  envT={}\n  peaks  doorDim={}  dingBr={}  voiceHueR={}\n  meta   stagger={}  lastFireT={}s  age={}s\n  tally  k={}  d={}  b={}  v={}  s={}  sh={}  pt={}  sk={}\n",
                fx(self.amb_timers.distant_knock_timer, 0),
                fx(self.knock_flash_t, 2),
                fx(self.knock_tint_t, 2),
                fx(self.last_knock_pan, 2),
                ns(kt.freq),
                ns(kt.noise),
                ns(kt.gain_mul),
                fx(self.amb_timers.door_opened_timer, 0),
                fx(self.door_opened_flash_t, 2),
                fx(self.door_dim_pulse_t, 2),
                fx(self.amb_timers.elevator_ding_timer, 0),
                fx(self.elevator_ding_flash_t, 2),
                fx(self.ding_bright_pulse_t, 2),
                fx(self.amb_timers.voice_sample_timer, 0),
                fx(self.voice_sample_flash_t, 2),
                fx(self.amb_timers.static_burst_timer, 0),
                fx(self.static_burst_flash_t, 2),
                fx(self.amb_timers.reality_shift_timer, 0),
                fx(self.reality_shift_t, 2),
                settle_cd,
                fx(self.amb_timers.pattern_break_timer, 0),
                fx(self.pattern_break_t, 2),
                fx(self.amb_timers.clock_skip_timer, 0),
                fx(self.clock_skip_t, 2),
                fx(door_dim, 2),
                fx(ding_br, 2),
                fx(voice_hue_r, 2),
                yn(stagger),
                fx(self.last_rare_fire_t, 2),
                age,
                ta("knock"),
                ta("door"),
                ta("ding"),
                ta("voice"),
                ta("static"),
                ta("shift"),
                ta("pattern"),
                ta("skip")
            );
            // Full per-weather rare-event tally block
            let evs = [
                ("knock", "k"),
                ("door", "d"),
                ("ding", "b"),
                ("voice", "v"),
                ("static", "s"),
                ("shift", "sh"),
                ("pattern", "pt"),
                ("skip", "sk"),
            ];
            let rows = evs
                .iter()
                .map(|(e, ab)| {
                    let t = self.rare_event_tally.get(*e);
                    let g = |k: &str| ns(t.and_then(|t| t.get(k)).copied().unwrap_or(0.0));
                    format!(
                        "  {}byW  wet={} still={} elec={} haun={} der={} norm={}",
                        ab,
                        g("wet"),
                        g("still"),
                        g("electric"),
                        g("haunted"),
                        g("derelict"),
                        g("normal")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            let _ = writeln!(s, "{rows}");
        }
        // ─ death ─
        {
            let age = if self.ac.is_some() && self.last_death_t > 0.0 { fx(self.ac_time() - self.last_death_t, 1) } else { "-".into() };
            let cause = self.last_death_cause.clone().unwrap_or_else(|| "-".into());
            let ent_sum = sum_vals(self.death_tally.get("entity"));
            let san_sum = sum_vals(self.death_tally.get("sanity"));
            let _ = write!(
                s,
                "─ death ─\n  count={}  lastCause={}  lastT={}s  age={}s\n  tally  entity={}  sanity={}\n",
                ns(self.death_count),
                cause,
                fx(self.last_death_t, 2),
                age,
                ns(ent_sum),
                ns(san_sum)
            );
        }
        // ─ cry envelope ─
        {
            let active = yn(self.cry_dim_t > 0.0);
            let remain = if self.cry_dim_t > 0.0 { fx(self.cry_dim_t, 1) } else { "-".into() };
            let cool = if self.cry_cooldown > 0.0 { fx(self.cry_cooldown, 1) } else { "-".into() };
            let vig_peak = tables::cry_vignette_peak_by_weather(wk).or(tables::cry_vignette_peak_by_weather("normal")).unwrap();
            let beam_peak = tables::cry_beam_peak_by_weather(wk).or(tables::cry_beam_peak_by_weather("normal")).unwrap();
            let panel_peak = tables::cry_panel_peak_by_weather(wk).or(tables::cry_panel_peak_by_weather("normal")).unwrap();
            let l = self.cry_dim_lerp;
            let _ = write!(
                s,
                "─ cry envelope ─\n  active={}  remain={}s  cool={}s  lerp={}\n  peaks  beam={}  panel={}  vig={}\n  beam×{}  panel×{}  audio×{}  vig+{}\n",
                active,
                remain,
                cool,
                fx(l, 2),
                fx(beam_peak, 2),
                fx(panel_peak, 2),
                fx(vig_peak, 2),
                fx(1.0 - beam_peak * l, 3),
                fx(1.0 - panel_peak * l, 3),
                fx(1.0 - 0.25 * l, 3),
                fx(l * vig_peak, 3)
            );
        }
        // ─ ambient tally ─
        {
            let body = if self.ambient_tally.is_empty() {
                "  none".to_string()
            } else {
                format!(
                    "  {}",
                    self.ambient_tally.iter().map(|(k, per)| format!("{}={}", k, ns(per.values().sum()))).collect::<Vec<_>>().join("  ")
                )
            };
            let _ = write!(s, "─ ambient tally (session totals) ─\n{body}\n");
        }
        // ─ ambient log ─ (ASCII compass rose; markers fade over ~30 s)
        {
            let names = ["NW", "N", "NE", "W", "C", "E", "SW", "S", "SE"];
            let mut cells: Vec<char> = vec!['.', '.', '.', '.', 'o', '.', '.', '.', '.'];
            let now = self.clock_ms() / 1000.0;
            let mut positional: Vec<&crate::base::records::AmbientLogEntry> =
                self.ambient_log.iter().filter(|e| e.bearing.as_deref().is_some_and(|b| !b.is_empty())).collect();
            positional.reverse();
            let strength = |m: char| match m {
                '.' => 0,
                '+' => 1,
                '*' => 2,
                _ => 99,
            };
            for e in &positional {
                let age = now - e.at;
                if age >= 30.0 {
                    continue;
                }
                let mut m = if age < 5.0 {
                    '*'
                } else if age < 15.0 {
                    '+'
                } else {
                    '.'
                };
                let d = e.dist.filter(|d| *d != 0.0).unwrap_or(999.0);
                if d >= 10.0 && m == '*' {
                    m = '+';
                }
                if d >= 15.0 && m != '.' {
                    m = '.';
                }
                if let Some(ci) = names.iter().position(|n| Some(*n) == e.bearing.as_deref())
                    && strength(m) > strength(cells[ci])
                {
                    cells[ci] = m;
                }
            }
            let last = positional.first();
            let dist_str = last.map_or_default(|l| format!(" {}m", fx(l.dist.unwrap_or(f64::NAN), 1)));
            let last_s = last.map_or_else(|| "-".into(), |l| format!("{} {}{}", l.tag, l.bearing.clone().unwrap_or_default(), dist_str));
            let _ = write!(
                s,
                "─ ambient log ─\n  compass  {}{}{}   last: {}\n           {}{}{}\n           {}{}{}\n",
                cells[0], cells[1], cells[2], last_s, cells[3], cells[4], cells[5], cells[6], cells[7], cells[8]
            );
            let log = if self.ambient_log.is_empty() {
                "  none".to_string()
            } else {
                self.ambient_log
                    .iter()
                    .enumerate()
                    .map(|(i, e)| {
                        let pos = match &e.bearing {
                            Some(b) => format!(" @ {} {}m", b, fx(e.dist.unwrap_or(f64::NAN), 1)),
                            None => String::new(),
                        };
                        let pan = match e.pan {
                            Some(p) => format!(" pan={}{}", if p >= 0.0 { "+" } else { "" }, fx(p, 2)),
                            None => String::new(),
                        };
                        format!("  #{} t-{}s {}{}{}", i, fx(now - e.at, 1), e.tag, pos, pan)
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let _ = writeln!(s, "{log}");
        }
        // ─ candles ─
        {
            let tail = tables::tail_beat_specs(wk).or(tables::tail_beat_specs("normal")).unwrap().len();
            let _ = writeln!(s, "─ candles ({}) blowouts={}  tail={} ─", self.haunted_candles.len(), ns(self.candle_blowout_tally), tail);
            let rows = self
                .haunted_candles
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let extinguished = c.b.get("extinguished").copied().unwrap_or(!c.lit);
                    format!("  #{} {}", i, if extinguished { "OUT" } else { "LIT" })
                })
                .collect::<Vec<_>>()
                .join("\n");
            let _ = writeln!(s, "{}", if rows.is_empty() { "  none".to_string() } else { rows });
        }
        // ─ notes ─
        {
            let all_read = self.lore_found.len() >= LORE_ENTRIES.len();
            let all_arcs = self.lore_arcs_completed.len() >= LORE_ARCS.len();
            let flag = if all_read && all_arcs {
                "  *ARCHIVE*"
            } else if all_read {
                "  *READ*"
            } else if all_arcs {
                "  *ALL*"
            } else {
                ""
            };
            let _ = writeln!(
                s,
                "─ notes ({}) read={}/{} arcs={}/{}{} ─",
                self.lore_notes.len(),
                self.lore_found.len(),
                LORE_ENTRIES.len(),
                self.lore_arcs_completed.len(),
                LORE_ARCS.len(),
                flag
            );
            let mut rows: Vec<(usize, usize, Option<usize>)> =
                self.lore_notes.iter().enumerate().map(|(i, n)| (i, n.id, self.lore_arc_for(n.id))).collect();
            // Sort by arc name (no arc sorts as '~', before every arc), then by id.
            let key = |a: Option<usize>| -> (u8, &'static str) {
                match a {
                    Some(k) => (1, LORE_ARCS[k].name),
                    None => (0, "~"),
                }
            };
            rows.sort_by(|a, b| {
                let (ka, kb) = (key(a.2), key(b.2));
                if ka == kb { a.1.cmp(&b.1) } else { ka.cmp(&kb) }
            });
            let body = rows
                .iter()
                .map(|&(i, id, arc)| {
                    let n = &self.lore_notes[i];
                    let status = if n.taken {
                        "TKN"
                    } else if self.lore_found.contains(&id) {
                        "RD "
                    } else {
                        "NEW"
                    };
                    let wc = n.g.r().user.f.get("whisperCooldown").copied().unwrap_or(0.0);
                    let wcd = if wc > 0.0 { fx(wc, 1) } else { "-".into() };
                    let near = if n.g.r().user.get("wasNearRead") != 0.0 { "IN " } else { "   " };
                    let wf = self.whisper_for(arc, None);
                    format!(
                        "  #{} id={} {} arc={} whCD={} dur={} op={} {}",
                        i,
                        pad_start(&id.to_string(), 2, '0'),
                        status,
                        pad_end(arc.map_or("-", |k| LORE_ARCS[k].name), 11),
                        wcd,
                        fx(wf.duration, 1),
                        fx(wf.opacity, 2),
                        near
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            let _ = writeln!(s, "{}", if body.is_empty() { "  none".to_string() } else { body });
        }
        self.ui.debug.set_text(&s);
    }

    // ------------------------------------------------------------ overlays
    /// The sanity's overlays, eased every frame: the aberration layer's
    /// opacity and the scene's sanity filter (`body.low-sanity`,
    /// `.crit-sanity`). No noise: the screen is not a camera's (issue #14
    /// took the film grain out), and nothing here draws a number.
    pub fn update_overlays(&mut self, dt: f64) {
        let s = self.player.sanity / SAN_MAX;
        let ab_scalar = (1.0 - s).dpowf(1.8);
        let aberration_target = clamp(ab_scalar * 1.1, 0.0, 0.95);
        // Lerp toward target at ~2Hz half-life
        let k_lerp = (dt * 4.5).min(1.0);
        self.aberration_opacity_cur += (aberration_target - self.aberration_opacity_cur) * k_lerp;
        let ao = self.aberration_opacity_cur;
        self.ui.aberration.set_opacity(ao);
        // the scene's sanity filter: a saturation drop on the 3D view at low sanity
        let want_low = s < 0.55;
        let want_crit = s < 0.28;
        let b = &mut self.ui.body;
        if b.has_class("crit-sanity") != want_crit {
            b.toggle_class("crit-sanity", want_crit);
        }
        if b.has_class("low-sanity") != (want_low && !want_crit) {
            b.toggle_class("low-sanity", want_low && !want_crit);
        }
    }

    // ------------------------------------------------------------ messages
    pub fn show_msg(&mut self, text: &str, dur: f64) {
        self.msg_text = text.to_string();
        self.ui.msg.set_text(text);
        self.ui.msg.set_opacity(1.0);
        self.ui.msg.set_style("color", ""); // clear any prior whisper-flash tint
        self.ui.msg.set_style("textShadow", ""); // clear any prior whisper arc glow
        self.msg_t = dur;
    }
    /// A random line from the `key` text pool (one `choice` draw)
    pub fn pick_text(&self, key: &str) -> String {
        match text_pool(key) {
            Some(p) => choice(p).to_string(),
            None => String::new(),
        }
    }

    // ------------------------------------------------------------ anomalies
    pub fn scp_arrival(&mut self) {
        // the Building's floors: one quiet line of what kind of place it is
        if let Some(style) = crate::level::building::Style::of_level(self.level_num) {
            use crate::level::building::Style;
            let line = match style {
                Style::Well => "Washing hung across the drop. Nobody came for it.",
                Style::Halls => "Stairs that climb past the last of the light.",
                Style::Works => "Everything here was switched off, a long time ago.",
            };
            self.show_omen(line, 1.7, 7.0);
            return;
        }
        let Some(scp) = self.level_scp.clone() else { return };
        if let Some(text) = scp_omen(&scp) {
            self.show_omen(text, 1.7, 7.0);
        }
        if self.ac.is_none() {
            return;
        }
        fn wait(g: &mut Game, s: f64, f: impl FnOnce(&mut Game) + 'static) {
            g.schedule(s * 1000.0, move |g| {
                if g.state == "playing" {
                    f(g);
                }
            });
        }
        match scp.as_str() {
            "store" => wait(self, 2.0, |g| {
                g.blip(659.0, 0.9, "sine", 0.035, None, 0.0, 0.0);
                g.blip(523.0, 1.4, "sine", 0.03, None, 0.45, 0.0);
            }),
            "house" => wait(self, 2.4, |g| g.sfx_door()),
            "loop" => {
                for t in [1.8, 3.4, 5.0] {
                    wait(self, t, |g| g.blip(1900.0, 0.03, "square", 0.02, None, 0.0, 0.0));
                }
            }
            "stairwell" => wait(self, 2.2, |g| g.distant_sob()),
            _ => {}
        }
    }
    /// One sob from somewhere far off: a throwaway child voice through the reverb
    pub fn distant_sob(&mut self) {
        let Some(sc) = self.soundscape() else { return };
        let v = sc.create_child_voice(None);
        v.set_level(0.14, 0.3);
        let d = v.say("sob", None, 1.0, 0.6);
        self.schedule((d + 1.2) * 1000.0, move |_| v.stop());
    }

    // ------------------------------------------------------------ lore arcs
    /// Index into LORE_ARCS
    pub fn lore_arc_for(&self, id: usize) -> Option<usize> {
        LORE_ARCS.iter().position(|a| a.ids.contains(&id))
    }
    /// How long a lore whisper stays up: longer for a longer arc
    pub fn whisper_duration_for(&self, arc: Option<usize>) -> f64 {
        let w = match arc {
            Some(a) => (LORE_ARCS[a].ids.len() as f64 / 3.0).min(1.0).max(0.5),
            None => 1.0,
        };
        0.6 + 0.6 * w
    }
    /// A lore whisper's glow in its arc's colour (none outside an arc)
    pub fn whisper_glow_for(&self, arc: Option<usize>) -> Option<WhisperGlow> {
        let a = &LORE_ARCS[arc?];
        let w = (a.ids.len() as f64 / 3.0).min(1.0).max(0.5);
        Some(WhisperGlow {
            hex: hex6(a.color),
            alpha: 0.45 * w,
            blur: 6.0 * w,
            r: (a.color >> 16) & 0xff,
            g: (a.color >> 8) & 0xff,
            b: a.color & 0xff,
        })
    }
    pub fn whisper_for(&self, arc: Option<usize>, id: Option<usize>) -> Whisper {
        let w = match arc {
            Some(a) => (LORE_ARCS[a].ids.len() as f64 / 3.0).min(1.0).max(0.5),
            None => 1.0,
        };
        let glow = self.whisper_glow_for(arc);
        let mut out = Whisper {
            duration: self.whisper_duration_for(arc),
            glow: glow.as_ref().map(|g| g.hex.clone()),
            opacity: tables::WHISPER_MIN_OPACITY.max(0.25 + 0.10 * w), // 0.30 at w=0.5, 0.35 at w=1.0
            text: None,
            glow_alpha: glow.as_ref().map_or(0.0, |g| g.alpha),
            glow_blur: glow.as_ref().map_or(0.0, |g| g.blur),
            glow_rgb: glow.as_ref().map_or([0; 3], |g| [g.r, g.g, g.b]),
            glow_shadow: glow.as_ref().map(|g| format!("0 0 {}px rgba({}, {}, {}, {})", fx(g.blur, 1), g.r, g.g, g.b, fx(g.alpha, 2))),
        };
        if let Some(id) = id
            && let Some(entry) = LORE_ENTRIES.get(id)
        {
            out.text = Some(format!("...  {}  ...", entry.title.to_lowercase()));
        }
        out
    }
    /// Is any earlier id of an arc containing `id` found?
    pub fn lore_note_boosted(&self, id: usize) -> bool {
        for arc in LORE_ARCS.iter() {
            let Some(idx) = arc.ids.iter().position(|&i| i == id) else { continue };
            if idx == 0 {
                continue;
            } // the first — no boost
            for k in 0..idx {
                if self.lore_found.contains(&arc.ids[k]) {
                    return true;
                }
            }
        }
        false
    }

    // ------------------------------------------------------------ medals
    /// the shared "medal earned" beat: HUD medal on, the bloom flash for 0.9 s
    fn medal_on_and_flash(&mut self, id: &'static str) {
        if let Some(m) = self.ui.by_id(id) {
            m.add_class("on");
        }
        self.ui.achievement_flash.add_class("on");
        self.schedule(900.0, |g| g.ui.achievement_flash.remove_class("on"));
    }
    pub fn fire_storyteller_achievement(&mut self) {
        if self.storyteller_shown {
            return;
        }
        self.storyteller_shown = true;
        self.medal_on_and_flash("storytellerMedal");
        self.show_msg("STORYTELLER — EVERY THREAD IS PULLED", 3.2);
        if self.ac.is_some() {
            // triad rising + one high shimmer note
            self.blip(523.0, 1.6, "sine", 0.10, None, 0.0, 0.0);
            self.blip(659.0, 1.9, "sine", 0.08, None, 0.10, 0.0);
            self.blip(784.0, 2.2, "sine", 0.08, None, 0.20, 0.0);
            self.blip(1976.0, 2.5, "sine", 0.05, None, 0.40, 0.0);
        }
        self.save_game();
        self.check_completionist();
    }
    pub fn refresh_storyteller_medal(&mut self) {
        let on = self.storyteller_shown;
        self.ui.storyteller_medal.toggle_class("on", on);
    }
    /// The way out taken (W13): HER ADVICE - the run's other close, the
    /// medal of it, fired once whatever the run came to after
    pub fn fire_her_advice_achievement(&mut self) {
        if self.her_advice_shown {
            return;
        }
        self.her_advice_shown = true;
        self.refresh_her_advice_medal();
        self.medal_on_and_flash("herAdviceMedal");
        self.show_msg("HER ADVICE — YOU DID AS SHE ASKED", 3.2);
        if self.ac.is_some() {
            // the quiet chord of a thing let go: two notes, low and long
            self.blip(392.0, 2.6, "sine", 0.09, None, 0.0, 0.0);
            self.blip(523.3, 2.8, "sine", 0.07, None, 0.4, 0.0);
        }
    }

    pub fn fire_ironwill_achievement(&mut self) {
        if self.ironwill_shown {
            return;
        }
        self.ironwill_shown = true;
        self.medal_on_and_flash("ironwillMedal");
        self.show_msg("IRONWILL — FIVE FLOORS, NO DEATHS", 3.2);
        if self.ac.is_some() {
            // steady triad — grounded, resolute
            self.blip(523.0, 1.7, "sine", 0.10, None, 0.0, 0.0);
            self.blip(659.0, 1.9, "sine", 0.10, None, 0.10, 0.0);
            self.blip(1046.0, 2.2, "sine", 0.07, None, 0.24, 0.0);
        }
        self.save_game();
    }
    pub fn refresh_ironwill_medal(&mut self) {
        let on = self.ironwill_shown;
        self.ui.ironwill_medal.toggle_class("on", on);
    }
    pub fn refresh_her_advice_medal(&mut self) {
        let on = self.her_advice_shown;
        self.ui.her_advice_medal.toggle_class("on", on);
    }
    pub fn fire_completionist_achievement(&mut self) {
        if self.completionist_shown {
            return;
        }
        self.completionist_shown = true;
        self.medal_on_and_flash("completionistMedal");
        self.show_msg("COMPLETIONIST — YOU HAVE SEEN IT ALL", 3.6);
        if self.ac.is_some() {
            // rich prestige chord — five notes, both directions
            self.blip(392.0, 1.6, "sine", 0.08, None, 0.0, 0.0);
            self.blip(659.0, 1.9, "sine", 0.09, None, 0.08, 0.0);
            self.blip(880.0, 2.2, "sine", 0.09, None, 0.16, 0.0);
            self.blip(1319.0, 2.5, "sine", 0.08, None, 0.24, 0.0);
            self.blip(1976.0, 2.8, "sine", 0.06, None, 0.32, 0.0);
        }
        self.save_game();
    }
    pub fn refresh_completionist_medal(&mut self) {
        let on = self.completionist_shown;
        self.ui.completionist_medal.toggle_class("on", on);
    }
    /// After a save-load, re-flash each earned medal (staggered)
    pub fn replay_medal_highlight(&mut self) {
        let staggered: [(&'static str, bool, f64); 5] = [
            ("loreMedal", self.lore_archivist_shown, 0.0),
            ("survivorMedal", self.survivor_shown, 180.0),
            ("storytellerMedal", self.storyteller_shown, 360.0),
            ("completionistMedal", self.completionist_shown, 540.0),
            ("ironwillMedal", self.ironwill_shown, 720.0),
        ];
        for (id, shown, delay) in staggered {
            if !shown {
                continue;
            }
            self.schedule(delay, move |g| {
                if let Some(el) = g.ui.by_id(id) {
                    el.remove_class("medal-replay"); // force restart if it was already animating
                    el.add_class("medal-replay");
                }
                // clean up class after animation ends (1.4s)
                g.schedule(1500.0, move |g| {
                    if let Some(el) = g.ui.by_id(id) {
                        el.remove_class("medal-replay");
                    }
                });
            });
        }
    }
    pub fn check_completionist(&mut self) {
        if self.lore_archivist_shown && self.survivor_shown && self.storyteller_shown && !self.completionist_shown {
            // small defer so it doesn't clobber the just-fired medal's toast
            self.schedule(4500.0, |g| g.fire_completionist_achievement());
        }
    }
    pub fn fire_survivor_achievement(&mut self) {
        if self.survivor_shown {
            return;
        }
        self.survivor_shown = true;
        self.medal_on_and_flash("survivorMedal");
        self.show_msg("SURVIVOR — REACHED LEVEL 10", 3.2);
        if self.ac.is_some() {
            // cooler chord than the archivist chime — descending sines
            self.blip(1760.0, 1.8, "sine", 0.10, None, 0.0, 0.0);
            self.blip(1320.0, 2.0, "sine", 0.10, None, 0.10, 0.0);
            self.blip(880.0, 2.2, "sine", 0.10, None, 0.20, 0.0);
            self.blip(440.0, 2.4, "sine", 0.10, None, 0.30, 0.0);
        }
        self.save_game();
        self.check_completionist();
    }
    pub fn refresh_survivor_medal(&mut self) {
        let on = self.survivor_shown;
        self.ui.survivor_medal.toggle_class("on", on);
    }
    pub fn fire_archivist_achievement(&mut self) {
        if self.lore_archivist_shown {
            return;
        }
        self.lore_archivist_shown = true;
        self.medal_on_and_flash("loreMedal");
        self.show_msg("ARCHIVIST — ALL 30 NOTES FOUND", 3.2);
        if self.ac.is_some() {
            // brighter chime chord than the standard `sfx_chime`
            self.blip(880.0, 1.6, "sine", 0.13, None, 0.0, 0.0);
            self.blip(1320.0, 1.9, "sine", 0.10, None, 0.10, 0.0);
            self.blip(1760.0, 2.2, "sine", 0.08, None, 0.20, 0.0);
            self.blip(2640.0, 2.5, "sine", 0.05, None, 0.30, 0.0);
        }
        self.check_completionist();
    }
    pub fn refresh_lore_medal(&mut self) {
        let on = self.lore_archivist_shown;
        self.ui.lore_medal.toggle_class("on", on);
    }

    // ------------------------------------------------------------ overlay
    pub fn show_overlay(&mut self, title: &str, sub: &str, hint: &str) {
        self.ui.overlay_title.set_text(title);
        self.ui.overlay_sub.set_text(sub);
        self.ui.overlay_hint.set_text(hint);
        self.ui.overlay.remove_class("hidden");
    }
    pub fn hide_overlay(&mut self) {
        self.ui.overlay.add_class("hidden");
    }

    // ------------------------------------------------------------ per frame
    /// The meters, counters, the payphone's hint, toast timer, the
    /// interact prompt, then every prop animator and the TV / phone / clock.
    pub fn update_hud(&mut self, dt: f64) {
        self.update_rest(dt);
        let p = self.player.clone();
        self.ui.staminabar.set_style("width", &format!("{}%", ns(p.stamina.min(STAM_MAX))));
        self.ui.stamina.toggle_class("low", p.stamina < 25.0);
        self.ui.sanitybar.set_style("width", &format!("{}%", ns(p.sanity)));
        self.ui.sanity.toggle_class("low", p.sanity < 30.0);
        self.ui.batterybar.set_style("width", &format!("{}%", ns(p.battery)));
        self.ui.battery.toggle_class("low", p.battery < 25.0);
        self.ui.battery.toggle_class("off", !p.flashlight_on);
        let bt = if p.bottles > 0 { format!("ALMOND WATER ×{}  {}", p.bottles, self.item_hint_water) } else { String::new() };
        self.ui.bottles.set_text(&bt);
        let ct = if p.batteries > 0 { format!("BATTERIES ×{}  {}", p.batteries, self.item_hint_cell) } else { String::new() };
        self.ui.batteries.set_text(&ct);
        {
            let paper_txt = if p.papers > 0 { format!("PAPER ×{}  [Q] DROP", p.papers) } else { String::new() };
            let note_txt = if !self.lore_found.is_empty() {
                format!("  ·  NOTES {}/{}  [TAB]", self.lore_found.len(), LORE_ENTRIES.len())
            } else {
                String::new()
            };
            self.ui.papers.set_text(&(paper_txt + &note_txt));
        }
        self.ui.crouch_ind.toggle_class("on", p.crouch);

        // No compass: the way down is found by the place (the door's light
        // and sound, her trail) or by asking for help. The payphone's hint
        // (`answer_payphone` sets `hintUntil`) is answered the same way as a
        // cry for help that is heard: the place shows the way (`show_the_way`).
        let hint = self.phone_data.as_ref().map(|ph| (ph.f.get("hintUntil").copied().unwrap_or(0.0), ph.f.contains_key("hintShown")));
        if let Some((until, shown)) = hint
            && until != 0.0
            && self.perf_t < until
            && !shown
        {
            if let Some(ph) = self.phone_data.as_mut() {
                ph.f.insert("hintShown".into(), 1.0);
            }
            self.show_the_way();
        }

        if self.msg_t > 0.0 {
            self.msg_t -= dt;
            if self.msg_t <= 0.0 {
                self.ui.msg.set_opacity(0.0);
                self.ui.msg.set_style("color", "");
                self.ui.msg.set_style("textShadow", "");
            }
        }
        // the interactable you face (`interact_target`); the way in sets its own
        if !self.in_tunnel {
            let prompt = self.interact_target().map_or_default(|i| self.interactables[i].prompt.clone());
            self.ui.prompt.set_text(&prompt);
        }
        // prop animation + proximity devices
        let t = self.perf_t;
        self.run_hud_animators(dt, t);
        if let Some(tv) = self.tv_data.clone().filter(|t| t.on) {
            let d2 = tv.world.distance_to_squared(&self.player.pos);
            tv.light.set_intensity(if d2 < 900.0 { rand2(0.0, 2.6) } else { 0.0 });
            let mut redraw = false;
            if let Some(tvm) = self.tv_data.as_mut() {
                tvm.acc += dt;
                if d2 < 900.0 && tvm.acc > 0.09 {
                    tvm.acc = 0.0;
                    redraw = true;
                }
            }
            if redraw {
                self.draw_static();
            }
        }
        if self.phone_data.as_ref().is_some_and(|ph| !ph.answered) {
            let pos = self.player.pos;
            let ph = self.phone_data.as_mut().unwrap();
            let d = ph.world.distance_to_squared(&pos).sqrt();
            if d < 9.0 && !ph.ringing {
                ph.ringing = true;
            }
            ph.ring_t += dt;
            let on = ph.ringing && (ph.ring_t % 2.6) < 1.1;
            if let Some(pg) = &self.audio.phone_gain {
                let cur = pg.gain().value();
                pg.gain().set_value(cur + ((if on { clamp(0.14 - d * 0.012, 0.0, 0.14) } else { 0.0 }) - cur) * (dt * 10.0).min(1.0));
            }
        }
        let pos = self.player.pos;
        let mut tick: Option<f64> = None;
        if let Some(cd) = self.clock_data.as_mut() {
            cd.sec_pivot.rotation().z -= dt * (PI * 2.0 / 60.0);
            let d = cd.world.distance_to_squared(&pos).sqrt();
            cd.acc += dt;
            if d < 4.0 && cd.acc > 0.55 {
                cd.acc = 0.0;
                cd.tock = !cd.tock;
                tick = Some(clamp(1.0 - d / 4.0, 0.0, 1.0) * if cd.tock { 1.0 } else { 0.7 });
            }
        }
        if let Some(v) = tick {
            self.sfx_tick(v);
        }
    }
    /// Run every prop animator with (dt, t). The list in effect at the start is
    /// the one iterated; if an animator rebuilt the level (`world` and
    /// `animators` replaced), only the new level's list survives.
    fn run_hud_animators(&mut self, dt: f64, t: f64) {
        let world0 = self.world.clone();
        let mut anims = std::mem::take(&mut self.animators);
        for a in anims.iter_mut() {
            a(self, dt, t);
        }
        if self.world.ptr_eq(&world0) {
            anims.append(&mut self.animators);
            self.animators = anims;
        }
    }
    pub fn try_interact(&mut self) {
        if self.state != "playing" {
            return;
        }
        if self.in_stairwell {
            if self.stair_near_exit {
                self.exit_stairwell();
            }
            return;
        }
        if self.in_loop {
            if self.loop_near_exit {
                self.exit_loop();
            }
            return;
        }
        if self.in_tunnel {
            self.tunnel_interact();
            return;
        }
        let Some(i) = self.interact_target() else { return };
        // `on_use`: take the closure out while it runs (it may rebuild the level);
        // put it back only if its placeholder is still in the list.
        let marker = Rc::new(());
        let m2 = marker.clone();
        let ph: Box<dyn FnMut(&mut Game)> = Box::new(move |_g| {
            let _ = &m2;
        });
        let ph_ptr = &*ph as *const dyn FnMut(&mut Game) as *const u8;
        let mut f = std::mem::replace(&mut self.interactables[i].on_use, ph);
        f(self);
        if Rc::strong_count(&marker) == 2
            && let Some(it) = self.interactables.iter_mut().find(|it| (&*it.on_use as *const dyn FnMut(&mut Game) as *const u8) == ph_ptr)
        {
            it.on_use = f;
        }
    }

    /// The usable interactable in reach that you face most squarely (ties:
    /// the nearer), so with a drawer and a switch both in reach, E uses the
    /// one you look at; one in reach behind you still counts.
    pub fn interact_target(&self) -> Option<usize> {
        // (the floor behind the way in is not where you are)
        if self.in_tunnel {
            return None;
        }
        let pos = self.player.pos;
        let f = self.player.fwd();
        let mut best: Option<(usize, f64, f64)> = None;
        for (i, it) in self.interactables.iter().enumerate() {
            let d2 = it.pos.distance_to_squared(&pos);
            if d2 >= it.r * it.r || !(it.enabled)(self) {
                continue;
            }
            let (dx, dz) = (it.pos.x - pos.x, it.pos.z - pos.z);
            let l = hypot2(dx, dz);
            // within 0.3 m it is under you: faced whichever way you look
            let facing = if l < 0.3 { 1.0 } else { (dx * f.x + dz * f.z) / l };
            let better = match best {
                None => true,
                Some((_, bf, bd)) => facing > bf + 1e-6 || ((facing - bf).abs() <= 1e-6 && d2 < bd),
            };
            if better {
                best = Some((i, facing, d2));
            }
        }
        best.map(|b| b.0)
    }

    // ------------------------------------------------------------ HUD layers
    /// The HUD's layers over the 3D view this frame (vignette, tints, flash,
    /// fade, the HUD itself, the menu overlay, the journal), for a
    /// window of `w`×`h` CSS px at `dpr` device pixels per CSS px.
    pub fn hud_layers(&mut self, w: f64, h: f64, dpr: f64) -> Vec<crate::ui::model::HudLayer> {
        crate::ui::draw::hud_layers(self, w, h, dpr)
    }
    /// The element under a click at CSS px (x, y): 'btn-new', 'btn-continue',
    /// 'journal-prev', 'journal-next', 'overlay' or '' (the 3D view).
    pub fn hud_hit_test(&self, x: f64, y: f64) -> String {
        crate::ui::draw::hud_hit_test(self, x, y)
    }
}
