# External-asset and import sanity checks (sourced by scripts/audit.sh).

seed_dir="$SRC/core/assets/base"
seeds=$(grep -rn 'include_str!(".*assets/themes/' "$seed_dir" 2>/dev/null | wc -l)
x_seeded=$(grep -rn 'assets/themes/x.jsonc' "$seed_dir" 2>/dev/null | wc -l)
echo "embedded theme seeds: $seeds (expect 1: x)"
[ "$seeds" -eq 1 ] || fail=1
[ "$x_seeded" -ge 1 ] || { echo "  ^ x missing from the embedded base seed"; fail=1; }

extra_theme_embeds=$(grep -rn 'include_str!(.*assets/themes/' "$SRC" | grep -v "$seed_dir/" | wc -l)
echo "theme include_str! outside the base seed: $extra_theme_embeds (must be 0)"
[ "$extra_theme_embeds" -eq 0 ] || fail=1

if [ -f catalog.json ]; then
    echo "catalog.json must live in the themes repo, not at the kernel root"
    fail=1
else
    echo "catalog.json: external (xtop-cli/themes)"
fi

echo "cross-area imports (info):"
grep -rn "use crate::" "$SRC" --include='*.rs' | awk -F'::' '{print $0}' | wc -l | xargs echo "  total use crate:: lines:"
