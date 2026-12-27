# Voices

Grade: **C** (partly covered). The grades' meanings and the history of
their moves are in [`../QUALITY.md`](../QUALITY.md); a grade moves only with an
entry there saying why. The drift sweep writes nothing here: the evidence and
what is open are the session's and people's, this file the subsystem's own
(`docs/plan/CONCURRENCY.md`, C2).

## Evidence

`docs/design/VOICES.md`: a pipeline on locally run text-to-speech models licensed for sale (14 models pinned, `voice doctor`); the first persona (you, the cry for help) with a designed voice and a terrified reference; a bake-off of four models (Chatterbox 10/10 lines, VoxCPM2 8, Ming-3.0 7, Qwen3-TTS 2); every take judged on words, emotion (arousal, valence), pitch, tone (CLAP), voice (ECAPA), synthetic (AudioSet), the evaluation held to seven known answers (`voice selftest`); every shipped line in the manifest and the index; the cry heard 25.9 dB over the room, never clipping (`listen.rs`); your asides (`you_aside`, his voice under the breath: 79 lines over fourteen uses, chosen by a voice director, `audio::asides`; I4: the startle's seven lines, the aftermath's three and "What's that siren for?" are gone, and the body answers a startle and the aftermath): the evaluation held to five more known answers (all twelve right), every line passing its gate; the director's rules held by its unit tests, `tests/asides.rs` (a floor's arrival, sudden sounds, a retry and a Continue never saying a line again, every hook telling it), `tests/pacing.rs` (nothing chosen said in a peak, the relief in the relief, the Building's siren and cell; eight runs: 2.5 lines a 4-minute floor, every run's words its own, 9 % shared between two), the arrival heard 18 dB over the room and 7 dB under the cry (`listen.rs`); every line through `lore-keeper` before it was made

## Open

Nobody has listened to a line; the emotion recognisers hear frightened shouting as anger (arousal gates instead); speaker similarity cannot tell his shout from another man's; CLAP hears synthetic screams as cartoons, and how far that is CLAP and how far the takes is unknown; one persona only (the Stairwell child next); the asides: nobody has listened to one; CLAP cannot tell a mutter from a narrator on lines this short (no phrase, nor AudioSet, parts them); the startle's lines, the aftermath's and "What's that siren for?" are gone (I4: the body speaks for them); 21 other lines pass their tone check by less than the least known-good margin (her camp's only line among them), kept and flagged: what to do with them is the maintainer's call
