---
name: mcode-critic
description: Run MiniMax Code's CLI (mcode) headless, on MiniMax-M4, as a second reviewer from another model family that looks first and measures second - the art critic on blind A/B pairs held to the genre's bar (cheap assets, varied and real textures, light that belongs to the place) and the style's numeric bands, the visual playtest inspector hunting tiling and flatness, and the known-answer calibration that measures it. Use it when a blind review wants a second family's eyes or a playtest a second inspector; never on a MiniMax Code session's own work.
---

# The MiniMax critic

> **MiniMax Code.** Generated from `.agents/skills/` by
> `.minimax/sync-skills.py`: edit the original, run the script, commit both.
> Nothing runs the stop check here: run `cargo xtask check --fast` yourself
> before you say you are done. The edit hooks (`.minimax/hooks.json`) act
> only where the user has enabled them in Settings, and `.agents/rules/*.md`
> do not load by path: read the rule your change touches.
>
> Start a reviewer with `task` (`agent_name`: `lore-keeper`, `art-critic`,
> `placement-critic`, `visual-inspector`, `code-reviewer`, `level-analyst`,
> `audio-analyst`; `.minimax/install-agents.sh` registers the names), told
> only what the step names; when `task` does not know a name, give a
> `verifier` child `.minimax/agents/<name>/agent.md` as its brief.

A reviewer under `.agents/agents/` is a brief; any model can hold it.
MiniMax Code — mcode — is a coding agent of another model family whose
CLI runs one task headless, so from this session it is the second
reviewer `visual-review` step 3 asks for (same-model judges share blind
spots) and a second inspector over a visual playtest. It is a vision
model that looks first and measures second: M4 takes images and video
natively, and its documented strength is verifying rendered output
programmatically, frame by frame and pixel by pixel — so it sees the
frame, then computes what it saw (colour, light, tiling, flatness,
sharpness) with code it writes in its own folder, and says the numbers
beside its judgement. It is held, as any reviewer, to the genre's bar:
no cheap assets, textures varied and real, light that belongs to the
place, a frame that would pass in a good liminal-horror game.
The two critics run side by side, neither grading the other; the
frames leave the machine either way, and people have the last word.

1. **When.** It is the full rounds' reviewer: a fast pass (a first look,
   a small change, a loop still being steered) stays in the session's
   own family — the `glm-vision` reviewer for a GLM session — and when
   the change matters (the verdict of record, a change of look that will
   be kept, a playtest's record round), this critic runs, at `--effort
   high`. Below both tiers, a frame that is merely broken while
   iterating is not a review at all: it is triage (`triage-shot`,
   seconds, unblinded, the picture only) — never this critic. A blind
   review's verdict matters (`visual-review`, its step 3), a
   playtest's flags want a second reader (`visual-playtest`, step 6),
   or a reviewer is to be measured (`cargo xtask calibrate`). What
   it adds over the first critic is the part a question of taste cannot
   reach: the genre's bar — whether a frame would pass in a good
   liminal-horror game, with the cheap assets, unvaried textures and
   light that does not belong named — the style's numeric bands held
   to both sides of a pair, the difference localised to its pixels,
   and the tiling, flatness and speckle no detector measures. From a MiniMax Code session the critic
   is of the same family, not another: say so, and let the user choose
   the model or the in-session reviewer. Never on a MiniMax Code
   session's own work.
2. **The tool.** mcode, installed and signed in (`mcode login`, or
   `mcode login --region global`; the binary sits in the home folder's
   .minimax-code/bin when it is not on the PATH). One reviewer a run,
   headless:

   ```sh
   scratch=$(mktemp -d)
   mcode exec --cwd "$scratch" --model minimax/MiniMax-M4 \
     --system-prompt-file "$brief" --append-system-prompt-file "$addendum" \
     --output-format json --timeout 30m --max-steps 60 "$prompt" > "$out"
   ```

   The reply is the output field of the JSON on stdout (or `-o FILE`,
   which writes it after the run). A headless run never waits to ask: a
   reviewer that reaches for more than its evidence — a permission, a
   question — fails the run, and that is the read-only guard. The
   account's default model (a Flash variant) is not the reviewer of
   record: pass the model as above. M4's thinking is always on and
   only its depth moves: `--effort high` for a full round (the
   reviewer of record), `--effort low` for a cheap pass over many
   pairs (no temperature or top-p on M4; there is nothing to tune). M4
   takes four attachments a message, so a set of frames is read from
   the folder, not attached — and it takes video as well as images: a
   sequence whose motion or light over time is the question (a
   cutscene, a recorded walk) goes in as one file, an mp4 built from
   its frames (ffmpeg -framerate 10 -i DIR/frame_%04d.png clip.mp4,
   under 50 MB a file) and passed with `--file`; the addendum's
   criteria apply to it frame by frame. Expect minutes, not seconds: 24 pairs ran
   five to eight minutes and about a million tokens (most cached), a
   floor of 180 views about seven — about twenty cents a run at list.
   At `--effort low` the same pairs judged the same in a sixth of the
   time, its numbers drifting a little: the deltas hold, the absolutes
   can move between runs (one frame read 19.6 and 23.7 by two), so a
   band broken by one run only is a question, not a fault.
3. **The brief, the addendum, the folder.** The brief is a reviewer's
   file under `.agents/agents/`, its body below the front matter:

   ```sh
   awk 'n==2{print} /^---$/{n++}' .agents/agents/art-critic.md > "$brief"
   ```

   The addendum is the block below, saved verbatim to a file and passed
   after the brief: brief and addendum become one system prompt, the
   repo's own words first and the measures second.

   The reviewer stands in a scratch folder outside the repository,
   holding its evidence and the few files its brief names, at the paths
   the brief names them. Nothing of the repository is in reach — not
   the A/B key, not the git state — so the critic is blind by where it
   stands, not only by what it is told. It measures what it sees and
   writes scratch of its own while it works (M4 crops the regions it
   compares, and its scripts live beside them): the folder is its whole
   world, and the repository is never touched. What it holds:

   | The critic | Its brief | The scratch folder holds |
   |---|---|---|
   | art critic | `.agents/agents/art-critic.md` | the pairs (pairNN.png and questions.md), `docs/design/STYLE.md`, `docs/design/PILLARS.md`, `.agents/agent-memory/art-critic/MEMORY.md` |
   | inspector | `.agents/agents/visual-inspector.md` | report.md and the floors of `target/xtask/playtest/visual/`, `docs/engineering/VISUAL_PLAYTEST.md`, `docs/design/STYLE.md`, `docs/design/PILLARS.md` |

   Copy the named docs in at the same relative paths, and the memory
   with them: read-only by construction, and people's verdicts are
   recorded by the session, never by the reviewer.

   The addendum, verbatim:

   ```text
   You are a vision model: the eye comes first, the bench second.
   Look at every image before any script runs, and say what you see;
   the numbers follow the eyes, they never replace them. Write and run
   code in this folder to measure, and let the numbers stand beside
   your judgement.

   For every pair, and every frame you judge:

   1. The genre's bar. Ask of the whole frame whether it would pass as
      a frame from a good liminal-horror game - the genre's corridor,
      its yellow rooms done well, the empty-places photography it
      comes from - and name what would give it away as a cheap one:
      - a cheap asset: a thing that looks bought, not made - a
        plastic primitive, a prop of one flat colour with no wear, an
        asset-store silhouette among photographed surfaces;
      - texture variety and realism: the same map on two
        neighbouring things, a repeat that shows within one glance,
        grime that repeats identically, a texture too
        low-resolution for how close it is, a seam in a photograph;
        a big surface whose photograph shows again and again in rows,
        each repeat framed by a seam or a border (count the stains:
        two alike on one floor is a fault); a floor running into a
        wall with no edge (no skirting, kerb or line), which shows
        the repeat the more;
      - light: whether it belongs to the place - one direction, a
        falloff, contact shadows where things stand, real darkness
        kept, nothing glowing that should not, no flat wash that
        kills the depth.
      Say, for each frame you judge, where it stands against that
      bar: on par, or what keeps it off it.
   2. Measure each side: colourfulness (Hasler-Susstrunk on 8-bit
      sRGB, the scale of the style's ceilings), mean relative
      luminance (0-1, linear), deep-shadow share (pixels under a
      sixteenth of full brightness), contrast (the spread of
      luminance), and sharpness (variance of the Laplacian) where a
      side looks soft. Say the numbers in your evidence.
   3. Localise the difference: pixel-diff the two sides (the share of
      pixels changed, the mean delta, the region where it sits). A pair
      that differs only in a small region is judged on that region; a
      pair that differs nowhere is a tie, whatever the question hopes.
   4. Hold every side to the style's bands: docs/design/STYLE.md ends
      with a JSON block of look bands (a colourfulness ceiling for any
      frame, a luminance ceiling for level views, a band per zone
      purpose). A side over a ceiling is named in your evidence, even
      when the question is about something else. The numeric look gate,
      not you, is the authority on drift.
   5. Hunt what an eye alone misses on a big surface:
      - tiling: autocorrelate the far surfaces at short offsets; a
        periodic peak (a blotch grid, a seam rhythm) where a surface
        should be unrepeated is a fault;
      - flat colour: a region of one colour with no gradient and no
        wear (its gradient variance near zero) is a thing without a
        picture;
      - void rectangles: a pure black or magenta block is a hole where
        nothing rendered;
      - speckle: noise at a vanishing point or along a hard edge is
        aliasing, not texture.
   6. The verdict does not change: the brief's answer (A, B or tie),
      the brief's JSON at the end. The numbers are evidence, not the
      verdict: a side may measure better and still lose to the
      brief's question, and you say so.

   Write your scripts and crops only inside this folder, and say in
   your reply what you measured and how.
   ```
4. **The art critic.** Prepare the pairs as `visual-review` says, copy
   the pairs folder into the scratch folder, and run the critic with a
   prompt that names only its folder and the question file: judge every
   pair as the brief says, and end with the JSON. Never say which side
   is new, in the prompt or in anything the folder's names tell. Save
   the JSON answers, score them
   (`cargo xtask ab score ANSWERS.json --reviewer mcode-critic`) and
   report the counts, the measured numbers of any pair that decided,
   and the evidence of any *before* verdict, as `visual-review` step 5
   does. A tie on most images means the change is not visible, not
   that it is good.
5. **Calibration, before it is trusted.** `cargo xtask calibrate
   prepare` (and `prepare --mild`, where a reviewer stops seeing a
   regression) writes pairs whose answer is known; hand them to the
   critic exactly as step 4 does — the truth stays inside the
   repository — then `cargo xtask calibrate score ANSWERS.json
   --reviewer mcode-critic`. Its accuracy and kappa land in
   `crates/backrooms/tests/review/calibration.jsonl` beside the art
   critic's own: read both before trusting either. Each prepare
   rewrites the pairs folder, so score any live review first.
6. **The playtest inspector.** Run the tour (`visual-playtest`), copy
   the playtest folder into the scratch folder with the three docs, and
   brief the inspector as step 3 does. It returns each finding with its
   kind, views, severity, confidence and whether it confirms the
   detector's flag; the addendum's tiling and flatness hunt is where it
   earns its keep (its first run found the concrete blotch grid on the
   far walls, which no detector measures). Treat it exactly as the
   session's own `visual-inspector`: a filter, never the gate; reproduce each finding
   with `--shots-at` before acting on it; record what it found in the
   playtest's record; never tell it what changed or what you hope it
   finds.
7. **Gates, evidence, ledger.** Nothing here runs in the check (the
   login is one machine's, not CI's). The evidence is the scored
   verdicts in `crates/backrooms/tests/review/verdicts.jsonl`, the
   calibration line in `crates/backrooms/tests/review/calibration.jsonl`,
   and the inspector's findings in the playtest's record
   (`docs/research/playtests/visual/`). When a person disagrees with
   the critic, their verdict and reason go to
   `.agents/agent-memory/art-critic/MEMORY.md`: one memory, one taste,
   both critics corrected by it.
