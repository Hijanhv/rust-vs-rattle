#!/usr/bin/env bash
# Runs every Kani harness and checks for the result we expect, including the
# harness that has to fail. Logs go to target/kani-logs.
set -uo pipefail
cd "$(dirname "$0")/.."
logs=target/kani-logs
mkdir -p "$logs"
bad=0

check() {
    local harness=$1 want=$2 log="$logs/$1.log"
    shift 2
    cargo kani --exact --harness "proofs::$harness" "$@" >"$log" 2>&1
    local code=$? got=ERROR
    if [ "$code" -eq 0 ] && grep -q "VERIFICATION:- SUCCESSFUL" "$log"; then
        got=PASS
    elif [ "$code" -ne 0 ] && grep -q "VERIFICATION:- FAILED" "$log" &&
        [ "$(grep -c "^Failed Checks:" "$log")" -eq 1 ] &&
        grep -Eq '^Failed Checks: "?total supply changed"?$' "$log"; then
        got=BUG_FOUND
    fi
    printf '%-48s expected %-10s got %s\n' "$harness" "$want" "$got"
    if [ "$got" != "$want" ]; then
        bad=1
        tail -n 60 "$log"
    fi
}

# Also print the input that triggers the bug.
check naive_keeps_supply BUG_FOUND -Z concrete-playback --concrete-playback=print
check naive_keeps_supply_between_different_accounts PASS
check fixed_keeps_supply PASS
check fixed_moves_the_right_amount PASS

if ! grep -q "1 of 1 cover properties satisfied" "$logs/fixed_moves_the_right_amount.log"; then
    echo "the cover check was not satisfied"
    bad=1
fi
exit "$bad"
