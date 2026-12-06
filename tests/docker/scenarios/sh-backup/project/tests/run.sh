#!/bin/bash
# Every test is a function named test_*; a failed assertion ends the run.
set -euo pipefail
cd "$(dirname "$0")/.."
fail() { echo "FAIL: $1" >&2; exit 1; }

test_usage_error() {
  local code=0
  bash bin/rotate.sh --nope >/dev/null 2>&1 || code=$?
  [ "$code" = 2 ] || fail "a wrong option must exit 2, got $code"
}

test_nothing_to_remove() {
  local d; d=$(mktemp -d)
  touch "$d/backup-1.tar"
  bash bin/rotate.sh --dir "$d" --keep 5 >/dev/null
  [ -f "$d/backup-1.tar" ] || fail "a single backup must stay"
  rm -rf "$d"
}

n=0
for t in $(declare -F | awk '{print $3}' | grep '^test_'); do $t; n=$((n + 1)); done
echo "OK: $n tests"
