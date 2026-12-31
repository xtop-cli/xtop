# Layering, OS isolation and dead-tree checks (sourced by scripts/audit.sh).

bad_cfg=$(grep -rn "cfg(target_os" "$SRC" | grep -v "/platform/" | wc -l)
echo "cfg(target_os) outside platform/ trees: $bad_cfg (must be 0)"
[ "$bad_cfg" -ne 0 ] && fail=1

plugins_state=$(grep -rn 'crate::core::state' "$SRC/core/plugins" 2>/dev/null | wc -l)
echo "plugins -> state references: $plugins_state (must be 0)"
[ "$plugins_state" -ne 0 ] && fail=1

core_adapters=$(grep -rnE '\bxtop_(plugin|widget|effect|extension|layout|wasm)[a-z0-9_]*' "$SRC" 2>/dev/null | wc -l)
echo "legacy API/external contract references: $core_adapters (must be 0)"
[ "$core_adapters" -ne 0 ] && fail=1

for stale in core/plugin_contract core/render core/addons/contract; do
    if [ -e "$SRC/$stale" ]; then
        echo "internal contract copy still present: src/$stale (must be absent)"
        fail=1
    fi
done

os_leaks=$(grep -rnE 'cfg\((unix|windows|target_[a-z_]+)\)|std::os::|libc::|windows_sys::|winapi::' "$SRC" 2>/dev/null | grep -v '/platform/' | wc -l)
echo "OS api/cfg outside platform/ trees: $os_leaks (must be 0)"
[ "$os_leaks" -ne 0 ] && fail=1

core_leaks=$(grep -rnE 'crate::(cli|tui)::' "$SRC/core" | wc -l)
echo "core -> cli/tui references: $core_leaks (must be 0)"
[ "$core_leaks" -ne 0 ] && fail=1

tui_leaks=$(grep -rn 'crate::cli::' "$SRC/tui" | wc -l)
echo "tui -> cli references: $tui_leaks (must be 0)"
[ "$tui_leaks" -ne 0 ] && fail=1

cli_tui_leaks=$(grep -rn 'crate::tui::' "$SRC/cli" | grep -v 'src/cli/commands/tui.rs' | wc -l)
echo "cli -> tui references outside commands/tui.rs: $cli_tui_leaks (must be 0)"
[ "$cli_tui_leaks" -ne 0 ] && fail=1

if [ -d "$SRC/cli/commands/plugins_dir_tmp" ]; then
    echo "dead src/cli/commands/plugins_dir_tmp/ tree still present (must be absent)"
    fail=1
else
    echo "dead src/cli/commands/plugins_dir_tmp/ tree: absent (ok)"
fi
