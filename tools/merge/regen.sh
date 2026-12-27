#!/bin/sh
# A mergetool for the files a deterministic build writes: both sides rebuilt
# `prop_meshes.bin`, `cutscenes.json`, `lines.tsv` …, and the only right
# answer is the build of the merged sources, never either side's bytes. A
# merge driver cannot do it (git runs drivers before the worktree holds the
# merged sources); `git mergetool` runs after, so this runs there, from the
# worktree as it stands merged:
#
#     git mergetool -y                 # (merge.tool = regen: `cargo xtask session start` sets it)
#
# git calls it as `regen.sh $LOCAL $REMOTE $MERGED` (the file to write last).
# It runs the command that writes the file from the sources, which write
# `$MERGED` themselves (and the manifest's entries beside them), and says so.
# A build that fails, or has no command here, exits 1: the conflict stays for
# a hand. `docs/plan/CONCURRENCY.md`, C7.
set -u
merged=${3:-}
root=$(git rev-parse --show-toplevel) || exit 1
cd "$root" || exit 1
path=$(cd "$(dirname "$merged")" 2>/dev/null && pwd | sed "s|^$root/||")/$(basename "$merged")
case "$path" in
    crates/game/assets/prop_meshes.bin) cargo xtask assets props --write ;;
    crates/game/assets/bodies.bin) cargo xtask assets creatures --write ;;
    crates/game/assets/cutscenes.json) cargo xtask cutscene write ;;
    crates/game/assets/placement.json) cargo xtask asset write ;;
    crates/game/assets/voice/lines.tsv)
        for p in assets/src/voice/personas/*.toml; do
            cargo xtask voice write --persona "$(basename "$p" .toml)" || exit 1
        done
        ;;
    crates/game/assets/voice/*/*.wav)
        cargo xtask voice write --persona "$(basename "$(dirname "$path")")"
        ;;
    *)
        echo "regen: no build is named for $path (tools/merge/regen.sh)" >&2
        exit 1
        ;;
esac || exit 1
if [ ! -s "$merged" ]; then
    echo "regen: $path was not written by its build" >&2
    exit 1
fi
echo "regen: $path rebuilt from the merged sources (what the build wrote beside it, the manifest's entries, is the merge's too: commit them)"
exit 0
