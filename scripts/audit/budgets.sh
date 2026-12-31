# LOC budget checks (sourced by scripts/audit.sh).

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
