#!/usr/bin/env bash
# 100-line source gate (docs/architecture.md section 2).
# Scope: hand-written kernel sources, tests and code scripts/installers.
# Excluded: docs, manifests, lockfiles, JSON/JSONC assets, fixtures, generated.
set -u
cd "$(dirname "$0")/.." || exit 1

LIMIT=100
ALLOWLIST=scripts/structure-allowlist.txt
fail=0
checked=0
allowed=0

list_sources() {
    find src tests -type f -name '*.rs' -not -path 'tests/fixtures/*' 2>/dev/null
    find scripts -type f \( -name '*.sh' -o -name '*.ps1' \) 2>/dev/null
    find . -maxdepth 1 -type f \( -name 'install*.sh' -o -name 'install*.ps1' \
        -o -name 'uninstall*.sh' -o -name 'uninstall*.ps1' \) 2>/dev/null | sed 's|^\./||'
}

sources=$(mktemp)
entries=$(mktemp)
trap 'rm -f "$sources" "$entries"' EXIT
list_sources | sed 's|^\./||' | sort -u > "$sources"
if [ -f "$ALLOWLIST" ]; then
    sed 's/#.*//' "$ALLOWLIST" | awk 'NF {print $1}' | sort -u > "$entries"
fi

while IFS= read -r entry; do
    if ! grep -Fxq "$entry" "$sources"; then
        echo "stale allowlist entry (file missing or out of scope): $entry"
        fail=1
    fi
done < "$entries"

while IFS= read -r file; do
    checked=$((checked + 1))
    lines=$(wc -l < "$file")
    if grep -Fxq "$file" "$entries"; then
        allowed=$((allowed + 1))
        if [ "$lines" -le "$LIMIT" ]; then
            echo "stale allowlist entry (now compliant): $file ($lines lines)"
            fail=1
        fi
    elif [ "$lines" -gt "$LIMIT" ]; then
        echo "source file exceeds $LIMIT lines: $file ($lines lines)"
        fail=1
    fi
done < "$sources"

echo "100-line gate: $checked files checked, $allowed allowlisted"
if [ "$fail" -eq 0 ]; then
    echo "STRUCTURE OK"
else
    echo "STRUCTURE FAILED"
fi
exit "$fail"
