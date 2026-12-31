# Source-size checks (sourced by scripts/audit.sh).
# The hard limit is the 100-line gate; >250 lines is only a watch listing.

echo "-- files > 250 lines (watch):"
big300=$(find "$SRC" -name '*.rs' -exec wc -l {} + | awk '$1 > 250 && $2 != "total" {print "  "$2": "$1" lines"}')
if [ -n "$big300" ]; then
    echo "$big300"
else
    echo "  none > 250"
fi

echo "-- 100-line source gate:"
./scripts/structure.sh || fail=1
