---
name: triage-shot
description: Triage rendered frames that look wrong while iterating - one mcode call on MiniMax-M4 at low effort with the frames attached (up to four), or the session's own eyes with the same prompt - and a structured verdict back in seconds: broken, where in the frame, what kind of fault, one thing to check. Use it the moment a render looks wrong (a placer, a prop, a cutscene, the tunnel); it is debugging, not review, and never the record.
---

# Shot triage

> **MiniMax Code.** Generated from `.claude/skills/` by
> `.minimax/sync-skills.py`: edit the original, run the script, commit both.
> Nothing runs the stop check here: run `cargo xtask check --fast` yourself
> before you say you are done. The edit hooks (`.minimax/hooks.json`) act
> only where the user has enabled them in Settings, and `.claude/rules/*.md`
> do not load by path: read the rule your change touches.

The slow part of iterating on a render is not the render — it is the
looking. A full round of the `mcode-critic` takes minutes and measures
everything; a playtest tours a floor; a blind review needs pairs and
fresh reviewers. What a broken frame needs while you work is seconds:
what is wrong, where in the picture, and what to check next. This is
triage, the step below the reviewers: it judges the *picture* (not the
code, not the taste), it is not blind (you know what you changed), and
nothing it says is scored or recorded.

1. **When.** You have just rendered a frame headless and it looks wrong
   — a placer, a prop's look, a cutscene stage, a level, the tunnel —
   or you want a fast check before a slower one. Run it in the loop:
   render, triage, fix, render again. When the frame stops being
   *broken* and the question becomes whether it is *good*, that goes up
   the ladder: the fast pass (`glm-vision`, the session's own family),
   then the full round (`mcode-critic`, MiniMax-M4 at high effort).
   Never use triage as a verdict: it sees one frame, unblinded.
2. **The call.** One command, any session, seconds — MiniMax-M4 at low
   effort, the frames attached (it takes four a message), a fixed
   prompt, JSON back:

   ```sh
   mcode exec --cwd /tmp --model minimax/MiniMax-M4 --effort low \
     --mode lightweight \
     --file FRAME.png [--file FRAME2.png …] \
     --output-format json --timeout 2m --max-steps 4 \
     "$TRIAGE_PROMPT" > result.json
   ```

   The reply is the output field of the JSON on stdout. Expect about
   ten seconds for one frame, about fifty for four; a few cents.
   `--output-schema` is not used: at low effort mcode 0.8.8 rejects the
   answer it asked for (`STRUCTURED_OUTPUT_INVALID`), so the JSON lives
   in the prompt and you check it yourself. The prompt, verbatim:

   ```text
   Triage these rendered frames of a dark liminal-horror game. For each
   image, in order, say what is wrong with the picture itself, nothing
   else. Kinds: nothing-rendered (magenta, pure black or empty where
   geometry should be); missing-geometry (a hole, a half-drawn thing, a
   seam to nothing); flat (a surface of one colour, no texture or
   wear); blown (clipped white, washed out); unreadable (nothing can be
   seen); z-fight (striped or speckled patches of two fighting
   surfaces); stretched (a texture smeared or magnified past sense);
   floating-or-clipped (a thing through a wall, off the floor or into
   another); toy (a placeholder shape among real things); camera-inside
   (the view from inside geometry). "where" names the region as
   fractions of the frame. Judge only the pictures; do not read files
   or run code. Dark is meant: a dim frame is fine unless nothing can
   be seen. "next" is one thing to check (a material, a mesh, a light,
   a camera). Answer with JSON only: {"results":[{"file":"…",
   "verdict":"broken|suspect|fine","faults":[{"kind":"…",
   "where":"…","what":"…"}],"next":"…"}]}
   ```
3. **The answer.** A verdict a frame — `broken` (fix before anything
   else), `suspect` (look closer), `fine` (nothing wrong at a glance) —
   and each fault with its kind, its place as fractions of the frame
   ("x 0.30–0.37, y 0.41–0.57"), one sentence of what, and one thing to
   check. The kinds are the picture's, not the code's: `z-fight` names
   the stripes, not the two meshes. Parse the JSON; if it will not
   parse, say so and look yourself — a triage that answers out of
   format is a triage to rerun, not to trust.
4. **The session's own eyes.** The same prompt, one frame at a time,
   answered in the same JSON, works with the session's own vision at
   no cost and no shell — the other model of the two. Use whichever is
   at hand; the mcode call is for when the session's eyes are busy, or
   many frames at once, or you want the other family's read.
5. **After triage.** Follow `next` into the code yourself: triage names
   the picture's fault and stops. What it finds repeatedly (the same
   fault across frames and fixes) is a finding for the record rounds —
   the visual playtest, the blind review — not something to keep
   triaging around. And when a frame is triaged `fine` but still feels
   wrong, that is the eye's question, not triage's: take it up the
   ladder in step 1.
6. **Gates.** None of its own: nothing scored, nothing in a ledger, no
   record. The gates it serves are the ones already in the loop —
   `cargo xtask check --fast` after the fix, evidence for what changed,
   and the record rounds for what ships.
