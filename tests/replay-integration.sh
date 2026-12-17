#!/bin/sh
# End-to-end contract for two explicitly supplied, built CLI executables.
set -eu
if [ "$#" -ne 2 ]; then
    echo 'usage: replay-integration.sh SIMULATOR REPLAY' >&2
    exit 2
fi
sim=$1
replay=$2
if [ ! -x "$sim" ] || [ ! -x "$replay" ]; then
    echo 'both binary paths must be executable' >&2
    exit 2
fi
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT HUP INT TERM
cat > "$work/scenario" <<'SCENARIO'
4 step a
1 send a first
1 down a
1 send a lost
2 step a
2 send b π
2 step b
3 up a
5 step a
SCENARIO
printf '%s\t%s\t%s\t%s\n' \
    0 a queue '1 first' \
    1 a down 1 \
    2 a drop '1 lost' \
    3 a paused 2 \
    4 b queue '2 π' \
    5 b receive '2 π' \
    6 a up 3 \
    7 a receive '4 first' \
    8 a idle 5 > "$work/expected"
"$sim" --replay-tsv < "$work/scenario" > "$work/actual"
"$sim" --replay-tsv < "$work/scenario" > "$work/repeated"
cmp "$work/expected" "$work/actual"
cmp "$work/actual" "$work/repeated"
"$replay" "$work/expected" "$work/actual" > "$work/result"
printf 'matched 9 events\n' > "$work/result.expected"
cmp "$work/result.expected" "$work/result"
# Check the first difference, not just the final exit status.
sed 's/2 π/2 changed/' "$work/expected" > "$work/mutated"
status=0
"$replay" "$work/actual" "$work/mutated" > "$work/result" || status=$?
test "$status" -eq 1
grep -q '^event 4:' "$work/result"
sed '$d' "$work/expected" > "$work/short"
status=0
"$replay" "$work/actual" "$work/short" > "$work/result" || status=$?
test "$status" -eq 1
grep -q '^event 8:' "$work/result"
printf '1\ta\tidle\t0\n' > "$work/invalid"
status=0
"$replay" "$work/actual" "$work/invalid" > "$work/result" 2> "$work/error" || status=$?
test "$status" -eq 2
test ! -s "$work/result"
grep -q 'consecutive sequence' "$work/error"
: > "$work/empty"
"$sim" --replay-tsv < "$work/empty" > "$work/actual"
test ! -s "$work/actual"
"$replay" "$work/empty" "$work/actual" > "$work/result"
printf 'matched 0 events\n' > "$work/result.expected"
cmp "$work/result.expected" "$work/result"
echo 'SIMULATOR_REPLAY_INTEGRATION_PASS'
