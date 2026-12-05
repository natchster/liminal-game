#!/bin/sh
# Register The Backrooms' reviewers with MiniMax Code.
#
# MiniMax Code reads its agents from <data dir>/agents/<name>/agent.md and has
# no project agents, so the reviewers in .minimax/agents/ are copied there:
# once per machine, and again after a reviewer's definition changes. A new
# session sees them (a session's agents are fixed when it starts).
#
#   sh .minimax/install-agents.sh            # install or update
#   sh .minimax/install-agents.sh --force    # also replace a different file of the same name
#
# MINIMAX_DATA_DIR overrides the data directory (~/.minimax).
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
data=${MINIMAX_DATA_DIR:-${HOME}/.minimax}
force=0
if [ "${1:-}" = --force ]; then
    force=1
fi
status=0
for src in "$here"/agents/*/agent.md; do
    name=$(basename "$(dirname "$src")")
    dst="$data/agents/$name/agent.md"
    if [ -f "$dst" ] && cmp -s "$src" "$dst"; then
        echo "$name: already installed"
        continue
    fi
    if [ -e "$dst" ] || [ -L "$dst" ]; then
        if [ "$force" -ne 1 ]; then
            echo "$name: $dst exists and differs; left alone (use --force to replace it)" >&2
            status=1
            continue
        fi
        rm -f "$dst"
    fi
    # a real directory and a real file: MiniMax Code refuses a symlinked agent.md
    mkdir -p "$data/agents/$name"
    cp "$src" "$dst"
    echo "$name: installed"
done
exit "$status"
