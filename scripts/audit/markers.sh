# Marker and re-export checks (sourced by scripts/audit.sh).

todos=$(grep -rn "TODO\|FIXME\|XXX\|HACK" "$SRC" | wc -l)
echo "TODO/FIXME/XXX/HACK markers: $todos (must be 0)"
[ "$todos" -ne 0 ] && fail=1

wild=$(grep -rn "pub use .*::\*" "$SRC" | wc -l)
echo "wildcard 'pub use ...::*': $wild (allow <= 30)"
[ "$wild" -gt 30 ] && fail=1
