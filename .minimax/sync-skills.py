#!/usr/bin/env python3
"""Generate `.minimax/skills/` from `.agents/skills/` (The Backrooms).

MiniMax Code reads `.minimax/skills/<name>/SKILL.md` in preference to
`.agents/skills/<name>/SKILL.md` (same names, the higher-priority root), so
each skill is copied here with the few steps that call a reviewer or the
hooks rewritten for MiniMax Code's own mechanics. `.agents/` is the source
and is never written: change a skill there, run this, commit both.

    python3 .minimax/sync-skills.py           # write the copies
    python3 .minimax/sync-skills.py --check   # exit 1 when a copy is stale

Every rewrite below must find its text exactly once; when a skill changes
so that one no longer matches, the script stops instead of writing a copy
that quietly keeps the old words.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / ".agents" / "skills"
TARGET = ROOT / ".minimax" / "skills"

MARK = "Generated from `.agents/skills/` by"

NOTE = """\
> **MiniMax Code.** Generated from `.agents/skills/` by
> `.minimax/sync-skills.py`: edit the original, run the script, commit both.
> Nothing runs the stop check here: run `cargo xtask check --fast` yourself
> before you say you are done. The edit hooks (`.minimax/hooks.json`) act
> only where the user has enabled them in Settings, and `.agents/rules/*.md`
> do not load by path: read the rule your change touches.
"""

NOTE_REVIEWERS = """\
> Start a reviewer with `task` (`agent_name`: `lore-keeper`, `art-critic`,
> `placement-critic`, `visual-inspector`, `code-reviewer`, `level-analyst`,
> `audio-analyst`; `.minimax/install-agents.sh` registers the names), told
> only what the step names; when `task` does not know a name, give a
> `verifier` child `.minimax/agents/<name>/agent.md` as its brief.
"""

NOTE_REGEN = """\
> MiniMax Code cannot mark a skill as the user's alone, so this is the rule:
> run it only when the user asks for it by name. When a recording fails
> after a change of your own, do not run this: say which recording failed
> and why it follows from the change, and ask.
"""

REVIEWERS = ("lore-keeper", "art-critic", "placement-critic", "visual-inspector", "code-reviewer", "level-analyst", "audio-analyst")

# (old words, new words) per skill: each `old` runs from the first changed
# word to the end of the line its last word is on, and each `new` is wrapped
# as that text should read. Whitespace in `old` is matched loosely, so a
# rewrap of the source does not break a rewrite.
REWRITES = {
    "add-cutscene": [
        (
            "Brief the `lore-keeper` before you build it (by brief: a general-purpose agent given `.agents/agents/lore-keeper.md`): the idea in three lines, the",
            'Brief\n   the `lore-keeper` before you build it (`task` with `agent_name:\n   "lore-keeper"`): the idea in three lines, the',
        ),
    ],
    "creature-motion": [
        (
            "re-recording them is the developer's (`/regen-fixtures`).",
            "re-recording\n    them is the developer's (the `regen-fixtures` skill, which only the\n    user starts).",
        ),
        (
            "the new against the copy, both orders, two fresh `art-critic`s; read",
            "the new against the copy, both orders, two fresh `art-critic`s (two\n    `task` calls); read",
        ),
    ],
    "implement-issue": [
        (
            "to another way. `--mark` notes, for the pre-edit hook (where the harness runs it), the issue this session works on (it adds or removes only this issue's entry). An issue the",
            "to another way. `--mark` notes, for the pre-edit hook (where `.minimax/hooks.json` is enabled), the issue this session works on\n   (it adds or removes only this issue's entry). An issue the",
        ),
        (
            "OFF-LIMITS, do not change them (the pre-edit hook refuses while the marker stands where the harness runs it, and the trust gate refuses the pull request). If the issue",
            "OFF-LIMITS, do not change them (the trust gate refuses the pull request,\n   and the pre-edit hook refuses the edit while the marker stands, where\n   `.minimax/hooks.json` is enabled; where it is not, nothing refuses the\n   edit: the rule is yours to keep). If the issue",
        ),
    ],
    "make-asset": [
        (
            "Have `lore-keeper` read it (general-purpose agent with `.agents/agents/lore-keeper.md` as its brief when the agents cannot be loaded) and fix what it finds.",
            'Have `lore-keeper` read it\n   (`task` with `agent_name: "lore-keeper"`) and fix what it finds.',
        ),
        (
            "ask a research agent for photographs and documents of the thing and of places with it in, both licences: `free` (CC0, public domain, CC BY with attribution: may be",
            "start an `explore` child (it has web\n   search) for photographs and documents of the thing and of places with it\n   in, both licences: `free` (CC0, public domain, CC BY with attribution:\n   may be",
        ),
        (
            "Give them to a fresh agent playtester (general-purpose, `.agents/agents/placement-critic.md` as its brief: it sees only the frames) and, when there are people, to the session script",
            'Give them to a fresh `placement-critic`\n   (`task` with `agent_name: "placement-critic"`: it sees only the frames)\n   and, when there are people, to the session script',
        ),
        (
            "(the reference levels and fixtures re-recorded with `regen-fixtures`, the reason said); a blind review against what it replaced, from the",
            "(the reference levels and fixtures re-recorded with the `regen-fixtures`\n   skill, which the user starts, the reason said); a blind review against\n   what it replaced, from the",
        ),
    ],
    "visual-playtest": [
        (
            "Brief a fresh general-purpose agent with the body of `.agents/agents/visual-inspector.md` (below its front matter) as its instructions; the project's agents do not load from the session root.",
            'Start a fresh `visual-inspector` with `task`\n   (`agent_name: "visual-inspector"`).',
        ),
        (
            "Say it is read-only: its `tools` line does not bind a general-purpose agent.",
            "It is read-only by its own `tools` line; say so anyway.",
        ),
    ],
    "visual-review": [
        (
            "a fresh reviewer of the session's own family answers the pairs — the `glm-vision` reviewer in a GLM session, the `art-critic` reviewer (`.agents/agents/`) in a harness with subagents (Kimi Code CLI, MiniMax Code), and in any other (a DeepSeek session in a harness without them) the session's own eyes under the art critic's brief; score its answers under that name.",
            'a fresh\n     `art-critic` with `task` (`agent_name: "art-critic"`) answers the\n     pairs; score its answers under that name.',
        ),
        (
            "add any disagreement with the reviewer, with their reason, to `.agents/agent-memory/art-critic/MEMORY.md`.",
            "add any disagreement with the\n   reviewer, with their reason, to `.agents/agent-memory/art-critic/MEMORY.md`\n   (the reviewer is read-only: you write it).",
        ),
    ],
}


def swap(text, old, new, skill):
    """Replace `old` (whitespace-insensitive) with `new`; it must occur once."""
    pattern = r"\s+".join(re.escape(word) for word in old.split())
    found = re.findall(pattern, text)
    if len(found) != 1:
        raise SystemExit(f"{skill}: expected one match for {old!r}, found {len(found)}: the skill changed; update sync-skills.py")
    return re.sub(pattern, lambda _: new, text)


def front_matter(text, skill):
    """(the front matter's lines, the rest); the file must open with one."""
    lines = text.split("\n")
    if not lines or lines[0].strip() != "---":
        raise SystemExit(f"{skill}: no front matter")
    for at in range(1, len(lines)):
        if lines[at].strip() == "---":
            return lines[1:at], lines[at + 1 :]
    raise SystemExit(f"{skill}: the front matter is not closed")


def generate(name):
    """The MiniMax copy of `.agents/skills/<name>/SKILL.md`."""
    source = (SOURCE / name / "SKILL.md").read_text(encoding="utf-8")
    head, body = front_matter(source, name)
    note = NOTE
    if any(reviewer in source for reviewer in REVIEWERS):
        note += ">\n" + NOTE_REVIEWERS
    if name == "regen-fixtures":
        # `disable-model-invocation` is not read by MiniMax Code
        head = [line for line in head if not line.startswith("disable-model-invocation:")]
        head = [line + " Only the user starts it; never choose it yourself." if line.startswith("description:") else line for line in head]
        note += ">\n" + NOTE_REGEN
    text = "\n".join(body)
    for old, new in REWRITES.get(name, []):
        text = swap(text, old, new, name)
    lines = text.split("\n")
    title = next((at for at, line in enumerate(lines) if line.startswith("# ")), None)
    if title is None:
        raise SystemExit(f"{name}: no title")
    rest = lines[title + 1 :]
    if rest and rest[0].strip() == "":
        rest = rest[1:]
    text = "\n".join(lines[: title + 1] + ["", *note.rstrip("\n").split("\n"), "", *rest])
    return "---\n" + "\n".join(head) + "\n---\n" + text


def main(argv):
    check = "--check" in argv[1:]
    if any(arg not in ("--check",) for arg in argv[1:]):
        raise SystemExit("usage: sync-skills.py [--check]")
    names = sorted(path.name for path in SOURCE.iterdir() if (path / "SKILL.md").is_file())
    if not names:
        raise SystemExit(f"no skills under {SOURCE}")
    stale = []
    for name in names:
        wanted = generate(name)
        target = TARGET / name / "SKILL.md"
        if target.is_file() and target.read_text(encoding="utf-8") == wanted:
            continue
        stale.append(name)
        if not check:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(wanted, encoding="utf-8")
    # a copy of a skill that no longer exists goes with it
    if TARGET.is_dir():
        for path in sorted(TARGET.iterdir()):
            skill = path / "SKILL.md"
            if path.is_dir() and path.name not in names and skill.is_file() and MARK in skill.read_text(encoding="utf-8"):
                stale.append(f"{path.name} (removed)")
                if not check:
                    skill.unlink()
                    path.rmdir()
    if check:
        if stale:
            print("stale: " + ", ".join(stale) + "\nrun `python3 .minimax/sync-skills.py`", file=sys.stderr)
            return 1
        print(f"{len(names)} skills in step with .agents/skills")
        return 0
    print(f"{len(names)} skills written to .minimax/skills" + (f"; changed: {', '.join(stale)}" if stale else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
