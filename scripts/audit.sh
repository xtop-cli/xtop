#!/usr/bin/env bash
# Structural audit for the xtop kernel (ROADMAP #47).
#
# Failing thresholds (exit 1 when violated):
#   - cfg(target_os) outside platform/ trees        : must be 0
#   - files over 500 lines                          : must be 0
#   - TODO/FIXME/XXX/HACK markers                   : must be 0
#   - `pub use ...::*` wildcard re-exports          : <= 30
#   - LOC per area/sub-area, platform/ excluded     : <= 2400
#   - LOC per platform/ tree                        : <= 2400
#   - core -> cli/tui references                    : must be 0
#   - plugins -> state references                   : must be 0
#   - core references to concrete adapters          : must be 0
#   - OS api/cfg outside platform/ trees            : must be 0
#   - tui -> cli references                         : must be 0
#   - cli -> tui references outside commands/tui.rs : must be 0
#   - dead src/cli/commands/plugins_dir_tmp/ tree   : must be absent
#   - base theme seed only (x) and catalog present  : must hold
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

# --- cfg(target_os) only inside platform/ trees ---------------------------------
bad_cfg=$(grep -rn "cfg(target_os" "$SRC" | grep -v "/platform/" | wc -l)
echo "cfg(target_os) outside platform/ trees: $bad_cfg (must be 0)"
[ "$bad_cfg" -ne 0 ] && fail=1

# --- plugin/state direction -------------------------------------------------------
plugins_state=$(grep -rn 'crate::core::state' "$SRC/core/plugins" 2>/dev/null | wc -l)
echo "plugins -> state references: $plugins_state (must be 0)"
[ "$plugins_state" -ne 0 ] && fail=1

core_adapters=$(grep -rnE '\bxtop_(plugin|widget|effect|extension|layout|wasm)[a-z0-9_]*' "$SRC/core" 2>/dev/null | wc -l)
echo "core external contract references: $core_adapters (must be 0)"
[ "$core_adapters" -ne 0 ] && fail=1

os_leaks=$(grep -rnE 'cfg\((unix|windows|target_[a-z_]+)\)|std::os::|libc::|windows_sys::|winapi::' "$SRC" 2>/dev/null | grep -v '/platform/' | wc -l)
echo "OS api/cfg outside platform/ trees: $os_leaks (must be 0)"
[ "$os_leaks" -ne 0 ] && fail=1

# --- frontend layering ------------------------------------------------------------
core_leaks=$(grep -rnE 'crate::(cli|tui)::' "$SRC/core" | wc -l)
echo "core -> cli/tui references: $core_leaks (must be 0)"
[ "$core_leaks" -ne 0 ] && fail=1

tui_leaks=$(grep -rn 'crate::cli::' "$SRC/tui" | wc -l)
echo "tui -> cli references: $tui_leaks (must be 0)"
[ "$tui_leaks" -ne 0 ] && fail=1

cli_tui_leaks=$(grep -rn 'crate::tui::' "$SRC/cli" | grep -v 'src/cli/commands/tui.rs' | wc -l)
echo "cli -> tui references outside commands/tui.rs: $cli_tui_leaks (must be 0)"
[ "$cli_tui_leaks" -ne 0 ] && fail=1

# --- oversized files --------------------------------------------------------------
echo "-- files > 250 lines (watch) and > 500 (fail):"
big600=$(find "$SRC" -name '*.rs' -exec wc -l {} + | awk '$1 > 500 && $2 != "total" {print $2": "$1" lines"}')
big300=$(find "$SRC" -name '*.rs' -exec wc -l {} + | awk '$1 > 250 && $2 != "total" {print $2": "$1" lines"}')
if [ -n "$big600" ]; then
    echo "$big600"
    echo "  ^ files over 500 lines"
    fail=1
fi
[ -n "$big300" ] && echo "$big300" || echo "  none > 300"

# --- TODO/FIXME markers -------------------------------------------------------------
todos=$(grep -rn "TODO\|FIXME\|XXX\|HACK" "$SRC" | wc -l)
echo "TODO/FIXME/XXX/HACK markers: $todos (must be 0)"
[ "$todos" -ne 0 ] && fail=1

# --- wildcard re-exports -------------------------------------------------------------
wild=$(grep -rn "pub use .*::\*" "$SRC" | wc -l)
echo "wildcard 'pub use ...::*': $wild (allow <= 30)"
[ "$wild" -gt 30 ] && fail=1

# --- LOC budgets --------------------------------------------------------------------
check_budget() {
    local label="$1" dir="$2"
    local area_loc platform_loc loc
    area_loc=$(find "$dir" -name '*.rs' -exec cat {} + 2>/dev/null | wc -l)
    platform_loc=$(find "$dir" -path '*/platform/*' -name '*.rs' -exec cat {} + 2>/dev/null | wc -l)
    loc=$((area_loc - platform_loc))
    total_loc=$((total_loc + area_loc))
    echo "  $label: $loc"
    [ "$loc" -gt 2400 ] && { echo "    ^ exceeds 2400"; fail=1; }
    if [ "$platform_loc" -gt 0 ]; then
        echo "  $label/platform: $platform_loc"
        [ "$platform_loc" -gt 2400 ] && { echo "    ^ exceeds 2400"; fail=1; }
    fi
}

is_group_dir() {
    case "$1" in
        "$SRC/core"|"$SRC/core/addons"|"$SRC/cli"|"$SRC/cli/commands"|"$SRC/tui"|"$SRC/tui/packs") return 0 ;;
        *) return 1 ;;
    esac
}

check_tree() {
    local label="$1" dir="${2%/}"
    if is_group_dir "$dir"; then
        local root_loc
        root_loc=$(find "$dir" -maxdepth 1 -name '*.rs' -exec cat {} + 2>/dev/null | wc -l)
        total_loc=$((total_loc + root_loc))
        echo "  $label(root): $root_loc"
        [ "$root_loc" -gt 2400 ] && { echo "    ^ exceeds 2400"; fail=1; }
        for sub in "$dir"/*/; do
            [ -d "$sub" ] || continue
            check_tree "$label/$(basename "$sub")" "$sub"
        done
    else
        check_budget "$label" "$dir"
    fi
}

echo "-- LOC per area (platform/ budgeted separately):"
for area in "$SRC"/*; do
    [ -d "$area" ] || continue
    check_tree "$(basename "$area")" "$area"
done

main_loc=$(wc -l < "$SRC/main.rs")
lib_loc=$(wc -l < "$SRC/lib.rs")
total_loc=$((total_loc + main_loc + lib_loc))
echo "main.rs: $main_loc  lib.rs: $lib_loc  / total kernel: $total_loc"

# --- dead pre-monocrate leftover tree -------------------------------------------------
if [ -d "$SRC/cli/commands/plugins_dir_tmp" ]; then
    echo "dead src/cli/commands/plugins_dir_tmp/ tree still present (must be absent)"
    fail=1
else
    echo "dead src/cli/commands/plugins_dir_tmp/ tree: absent (ok)"
fi

# --- external assets: only the base theme/layout stay embedded ----------------------
seed_file="$SRC/core/assets/base.rs"
seeds=$(grep -c 'include_str!("../../../assets/themes/' "$seed_file")
x_seeded=$(grep -c 'assets/themes/x.jsonc' "$seed_file")
echo "embedded theme seeds: $seeds (expect 1: x)"
[ "$seeds" -eq 1 ] || fail=1
[ "$x_seeded" -ge 1 ] || { echo "  ^ x missing from the embedded base seed"; fail=1; }

extra_theme_embeds=$(grep -rn 'include_str!(.*assets/themes/' "$SRC" | grep -v 'src/core/assets/base.rs' | wc -l)
echo "theme include_str! outside the base seed: $extra_theme_embeds (must be 0)"
[ "$extra_theme_embeds" -eq 0 ] || fail=1

if [ ! -f catalog.json ]; then
    echo "catalog.json is missing at the repository root"
    fail=1
else
    echo "catalog.json: present"
fi

# --- module graph sanity (imports of kernel areas from lower layers) -------------------
echo "cross-area imports (info):"
grep -rn "use crate::" "$SRC" --include='*.rs' | awk -F'::' '{print $0}' | wc -l | xargs echo "  total use crate:: lines:"

if [ "$fail" -eq 0 ]; then
    echo "AUDIT OK"
else
    echo "AUDIT FAILED"
fi
exit $fail
