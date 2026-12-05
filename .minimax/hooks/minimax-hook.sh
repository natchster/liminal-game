#!/bin/sh
# MiniMax Code's edit hooks (.minimax/hooks.json): finds python3 and runs
# minimax-hook.py with the repository's root. See .minimax/README.md.
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P) || exit 1
root=$(dirname -- "$(dirname -- "$here")")
for python in python3 /usr/bin/python3 /opt/homebrew/bin/python3 /usr/local/bin/python3; do
    if command -v "$python" >/dev/null 2>&1; then
        exec "$python" "$here/minimax-hook.py" "$root" "$@"
    fi
done
echo "The edit hooks need python3 (on PATH or at /usr/bin/python3): install it, or turn the hooks off in Settings." >&2
if [ "$1" = pre-edit ]; then
    exit 2
fi
exit 0
