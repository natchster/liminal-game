---
name: visual-review
description: Run a blind A/B review of rendered frames (before vs after a change) in The Backrooms with a fresh reviewer that cannot tell which side is new, both orders, ties on disagreement, and the verdict logged for calibration.
---

# Blind visual review

Never grade your own frames. A reviewer that knows which side is new, or
sees one order only, mostly measures its own bias.

1. **Render both sides** headless into two folders with the same file names:
   - the goldens are the *before* of the current shot list
     (`crates/backrooms/tests/golden/`), and `cargo xtask shots` writes the
     *after* to `target/xtask/shots/`;
   - or render your own (`--fresh` so each frame repeats), e.g.
     `--dump-level DIR --views` on the old commit (`git stash` or a
     worktree) and on the new one.
2. **Prepare the pairs:**
   `cargo xtask ab prepare --before DIR1 --after DIR2 [--names a,b] [--question "…"]`.
   It writes each image twice, once in each order, under shuffled names in
   `target/xtask/ab/pairs/`, with `target/xtask/ab/pairs/questions.md`; the key stays in
   `target/xtask/ab/.key.json`. Ask one question per review (realism, dread,
   how frightening a creature is, what is broken). It prints how much of
   each image changed (pixels moved by more than 12/255 in a channel: `ab.rs`
   `CHANGED`) and warns
   when an image hardly differs: such a pair can only tie, so choose
   cameras where the change shows, or report its ties as "not seen", not
   as "no preference".
3. **Ask a reviewer — a fast pass, then the full round.** Copy
   `target/xtask/ab/pairs/` to a neutral folder outside the repository
   (the key, and the folder names you rendered into, are readable from
   inside it), and never tell the reviewer which side is new.
   - The **fast pass** (a first look, a small change, a loop still being
     steered): a fresh reviewer of the session's own family answers the
     pairs — the `glm-vision` reviewer in a GLM session, the `art-critic`
     reviewer (`.agents/agents/`) in a harness with subagents (Kimi Code
     CLI, MiniMax Code), and in any other (a DeepSeek session in a harness
     without them) the session's own eyes under the art critic's brief;
     score its answers under that name.
   - The **full round** (the verdict of record, a change of look that
     will be kept): the `mcode-critic` skill, MiniMax-M4 at `--effort
     high` — a different family, and a bench: it measures what it sees
     and holds both sides to the style's numeric bands. Score with
     `--reviewer mcode-critic`.
   - Same-model judges share blind spots: when the change matters, the
     full round runs even after a clean fast pass, and where the two
     disagree is read first.
   Save its JSON answers to a file.
4. **Score:** `cargo xtask ab score ANSWERS.json --reviewer art-critic`.
   Per image, both orders must agree for a preference; otherwise it is a
   tie. The verdicts are appended to
   `crates/backrooms/tests/review/verdicts.jsonl`.
5. **Report** the counts (after preferred / before preferred / tie) and the
   reviewer's evidence for any *before* verdict. A tie on most images means
   the change is not visible, not that it is good.
6. **People.** When the developer looks at the same pairs, score their
   answers too (`--reviewer human`) and add any disagreement with the
   reviewer, with their reason, to `.agents/agent-memory/art-critic/MEMORY.md`.
