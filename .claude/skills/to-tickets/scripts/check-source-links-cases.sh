#!/usr/bin/env bash
# Fixture cases for .claude/skills/to-tickets/scripts/check-source-links, run by scripts/check (#718).
set -uo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
source_tool=$here/check-source-links
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT

unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_CONFIG_PARAMETERS GIT_CONFIG_COUNT
export GIT_CONFIG_GLOBAL=/dev/null
export GIT_CONFIG_NOSYSTEM=1
export GIT_CEILING_DIRECTORIES=$tmp

repo=$tmp/repo
mkdir -p "$repo/.claude/skills/to-tickets/scripts" "$repo/dir"
cp -- "$source_tool" "$repo/.claude/skills/to-tickets/scripts/check-source-links"
tool=$repo/.claude/skills/to-tickets/scripts/check-source-links

printf 'line one\nline two\nline three\n' > "$repo/sample.txt"
printf '# Title\n\nBody.\n' > "$repo/notes.md"
printf 'spaced file\n' > "$repo/dir/a b.txt"
{
  git -C "$repo" init -q --object-format=sha1 &&
    git -C "$repo" add -A &&
    git -C "$repo" -c user.name=cases -c user.email=cases@example.invalid commit -q -m 'base'
} || { echo 'check-source-links cases: scratch repository setup failed' >&2; exit 1; }
sha=$(git -C "$repo" rev-parse HEAD)

base=https://github.com/joeloverbeck/cuba-libre-unfolded/blob/$sha
draft=$tmp/draft.md

fail() {
  printf 'FAIL %s: %s\n' "$1" "$2" >&2
  [[ -z ${out:-} ]] || printf '  output: %s\n' "$out" >&2
}

# Usage: expect_run NAME WANT_RC [NEEDLE | !FORBIDDEN ...] -- [ARGS...]
expect_run() {
  local name=$1 want_rc=$2 rc=0 check
  shift 2
  local -a checks=()
  while (( $# > 0 )); do
    if [[ $1 == -- ]]; then
      shift
      break
    fi
    checks+=("$1")
    shift
  done
  total=$((total + 1))
  out=$(bash "$tool" "$@" 2>&1) || rc=$?
  if ((rc != want_rc)); then
    fail "$name" "want exit $want_rc, got $rc"
    return
  fi
  for check in "${checks[@]}"; do
    if [[ $check == !* ]]; then
      local forbidden=${check#!}
      if [[ $out == *"$forbidden"* ]]; then
        fail "$name" "unexpected output containing '$forbidden'"
        return
      fi
    elif [[ $out != *"$check"* ]]; then
      fail "$name" "expected output containing '$check'"
      return
    fi
  done
  pass=$((pass + 1))
}

# 1. Single-quoted HTML href (file-only and line-range).
cat > "$draft" <<EOF
<a href='$base/sample.txt'>file</a>
<a href='$base/sample.txt#L1-L2'>range</a>
EOF
expect_run 'single-quoted HTML href' 0 '(file)' '1  line one' '2  line two' -- "$draft"

# 2. Bracketed bare URL (file-only and line-range).
cat > "$draft" <<EOF
See [$base/sample.txt] and [$base/sample.txt#L2-L3].
EOF
expect_run 'bracketed bare URL' 0 '(file)' '2  line two' '3  line three' -- "$draft"

# 3. Multiple citations on one line and repeat deduplication.
printf '[a](%s/sample.txt#L1-L3) and [b](%s/sample.txt#L1-L3)\n' "$base" "$base" > "$draft"
expect_run 'multiple citations and repeat dedup' 0 \
  '1  line one' '2  line two' '3  line three' '(already printed above)' -- "$draft"

# 4. Percent-escaped path (%20 and %2F) and unverified Markdown heading.
cat > "$draft" <<EOF
[spaced]($base/dir%2Fa%20b.txt#L1)
[heading]($base/notes.md#title)
EOF
expect_run 'percent-escaped path and unverified Markdown heading' 0 \
  '1  spaced file' 'file checked; heading #title unverified' -- "$draft"

# 5. Reversed range fails.
printf '[rev](%s/sample.txt#L3-L1)\n' "$base" > "$draft"
expect_run 'reversed range fails' 1 'cannot read the full range' -- "$draft"

# 6. Past-EOF range fails.
printf '[eof](%s/sample.txt#L1-L99)\n' "$base" > "$draft"
expect_run 'past-EOF range fails' 1 'cannot read the full range' -- "$draft"

# 7. Invalid URL encodings (%00 and %ZZ) fail.
printf '[nul](%s/dir/a%%00b.txt)\n' "$base" > "$draft"
expect_run 'NUL percent encoding fails' 1 'invalid URL encoding' -- "$draft"
printf '[badpct](%s/dir/a%%ZZb.txt)\n' "$base" > "$draft"
expect_run 'malformed percent encoding fails' 1 'invalid URL encoding' -- "$draft"

# 8. Missing file and short commit fail.
printf '[missing](%s/no-such.txt#L1)\n' "$base" > "$draft"
expect_run 'missing file fails' 1 'missing source file' -- "$draft"
printf '[short](https://github.com/joeloverbeck/cuba-libre-unfolded/blob/%s/sample.txt#L1)\n' "${sha:0:12}" > "$draft"
expect_run 'short commit fails' 1 'expected a full local commit' -- "$draft"

# 9. Draft with no Cuba Libre blob links fails; missing arguments exits 2.
printf 'No source links here.\n' > "$draft"
expect_run 'draft with no links fails' 1 'no Cuba Libre GitHub source links' -- "$draft"
expect_run 'missing arguments exits 2' 2 'usage:' --

printf 'check-source-links cases: %d/%d passed\n' "$pass" "$total"
((pass == total))
