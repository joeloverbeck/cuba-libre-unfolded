#!/usr/bin/env bash
# Fixture cases for scripts/usage, run by scripts/check (#671 retro). A Codex session log can
# hold a NUL byte; grep then treats it as binary and stops printing matches, and in #671 the
# meter read 68% from a stale record when the newest said 79%.
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
tool="$here/usage"
pass=0 total=0

tmp=$(mktemp -d) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT
mkdir -p "$tmp/codex/sessions/2026/12/18" "$tmp/home"

record() {
  printf '{"timestamp":"%s","payload":{"rate_limits":{"limit_id":"codex","primary":{"used_percent":%s,"window_minutes":10080,"resets_at":1797915751}}}}\n' "$1" "$2"
}

check() {
  local name=$1 expected=$2 output
  total=$((total + 1))
  output=$(CODEX_HOME="$tmp/codex" HOME="$tmp/home" "$tool" 2>&1)
  if [[ $output == *"$expected"* && $output != *'binary file'* ]]; then
    pass=$((pass + 1))
  else
    printf 'usage case failed: %s\n  expected: %s\n  output: %s\n' "$name" "$expected" "$output" >&2
  fi
}

log=$tmp/codex/sessions/2026/12/18/rollout.jsonl
{ record 2026-12-17T17:27:56Z 68.0; record 2026-12-18T10:48:59Z 79.0; } > "$log"
check 'text log: newest record' 'Codex: 79.0% of the 7-day window used'

# Enough records before the NUL byte that grep without -a prints some, and its last one is stale.
{ for _ in $(seq 2000); do record 2026-12-17T17:27:56Z 68.0; done; printf '{"note":"\0"}\n'; record 2026-12-18T10:48:59Z 79.0; } > "$log"
check 'a NUL byte before the newest record' 'Codex: 79.0% of the 7-day window used, resets 2026-12-22T05:02:31Z (read 2026-12-18T10:48:59Z)'

printf '{"note":"no meter"}\n' > "$log"
check 'no codex record' 'Codex: no codex rate-limit record in the newest session log'

echo "usage cases: $pass/$total passed"
[[ $pass -eq $total ]]
