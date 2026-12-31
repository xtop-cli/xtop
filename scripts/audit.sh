#!/usr/bin/env bash
# Structural audit for the xtop kernel (ROADMAP #47).
#
# Failing checks (exit 1 when violated):
#   - OS cfg/API outside platform/ trees, frontend layering and dead trees
#   - hand-written source files over 100 lines outside the allowlist
#   - TODO/FIXME/XXX/HACK markers and wildcard re-exports
#   - LOC budgets per area/sub-area and external-asset seed rules
#
# Non-failing metrics are printed for tracking (LOC, module count).
# Not implemented (deferred): module dependency graph/cycles, unused-pub
# detection. See the ROADMAP R3 entry for the follow-up note.
set -u
cd "$(dirname "$0")/.." || exit 1
SRC=src
fail=0
total_loc=0

echo "== xtop structural audit =="
for part in layers size markers budgets assets; do
    # shellcheck source=/dev/null
    . "scripts/audit/$part.sh"
done

if [ "$fail" -eq 0 ]; then
    echo "AUDIT OK"
else
    echo "AUDIT FAILED"
fi
exit "$fail"
