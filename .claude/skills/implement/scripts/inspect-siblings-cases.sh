#!/usr/bin/env bash
# Fixture cases for .claude/skills/implement/scripts/inspect-siblings, run by scripts/check (#604 retro).
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
tool="$here/inspect-siblings"
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT

remotes=$tmp/remotes
siblings=$tmp/siblings
mkdir -p "$remotes" "$siblings"
git_as_cases() { git -c user.name=cases -c user.email=cases@example.invalid "$@"; }

make_sibling() {
  local name=$1 rs_file=$2 rs_line=$3 md_line=$4
  git_as_cases init -q --bare -b main "$remotes/$name.git" &&
    git_as_cases clone -q "$remotes/$name.git" "$siblings/$name" 2>/dev/null &&
    mkdir -p "$siblings/$name/src" &&
    printf '%s\n' "$rs_line" > "$siblings/$name/src/$rs_file" &&
    printf '%s\n' "$md_line" > "$siblings/$name/NOTES.md" &&
    git_as_cases -C "$siblings/$name" add -A &&
    git_as_cases -C "$siblings/$name" commit -q -m "init $name" &&
    git_as_cases -C "$siblings/$name" push -q -u origin main
}

{
  make_sibling arkham-unfolded lib.rs 'pub fn shared_token() {}' 'Arkham note' &&
    make_sibling mudsong mudsong_only.rs 'pub fn secret_mudsong_token() {}' 'secret_mudsong_md' &&
    make_sibling netrunner-unfolded lib.rs 'pub fn other() {}' 'shared_token in docs' &&
    make_sibling unfolded-tabletop lib.rs 'pub fn shared_token() {}' 'Tabletop note'
} || { echo "inspect-siblings cases: scratch setup failed" >&2; exit 1; }

# Push a second commit to arkham-unfolded remote from a temp clone so fetch can be verified.
pusher=$tmp/pusher
{
  git_as_cases clone -q "$remotes/arkham-unfolded.git" "$pusher" &&
    printf 'pub fn fetched_marker() {}\n' >> "$pusher/src/lib.rs" &&
    git_as_cases -C "$pusher" add src/lib.rs &&
    git_as_cases -C "$pusher" commit -q -m 'remote advance' &&
    git_as_cases -C "$pusher" push -q origin main
} || { echo "inspect-siblings cases: remote advance failed" >&2; exit 1; }

remote_arkham_sha=$(git -C "$remotes/arkham-unfolded.git" rev-parse refs/heads/main)
old_arkham_sha=$(git -C "$siblings/arkham-unfolded" rev-parse origin/main)
private_log=$tmp/private/mudsong.log

fail() {
  printf 'FAIL %s: %s\n' "$1" "$2"
  [[ -z ${out:-} ]] || printf '  output: %s\n' "$out"
}

check_case() {
  local name=$1 cond=$2
  total=$((total + 1))
  if eval "$cond"; then
    pass=$((pass + 1))
  else
    fail "$name" "condition failed: $cond"
  fi
}

# 1. --no-fetch keeps old origin/main and prints all 4 SHAs.
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch 2>&1)
rc=$?
check_case "no-fetch lists old arkham origin/main" \
  '((rc == 0)) && [[ $out == *"arkham-unfolded: $old_arkham_sha"* && $out == *"mudsong:"* ]]'

# 2. Default fetch advances arkham-unfolded and keeps mudsong private details off stdout.
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --private-log "$private_log" 'token|fetched_marker' 2>&1)
rc=$?
check_case "fetch advances origin/main and shows public hits" \
  '((rc == 0)) && [[ $out == *"arkham-unfolded: $remote_arkham_sha"* && $out == *"fetched_marker"* && $out == *"NOTES.md"* ]]'
check_case "mudsong private paths and code stay off stdout" \
  '[[ $out != *"secret_mudsong_token"* && $out != *"mudsong_only.rs"* && $out == *"mudsong:"*"1 match(es) written to $private_log"* ]]'
check_case "mudsong private details are written to private log" \
  '[[ -f $private_log ]] && grep -q "mudsong_only.rs" "$private_log" && grep -q "secret_mudsong_token" "$private_log"'

# 3. --rust restricts matches to *.rs (drops netrunner-unfolded NOTES.md hit).
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --rust --private-log "$private_log" 'shared_token|secret_mudsong' 2>&1)
rc=$?
check_case "--rust omits markdown matches" \
  '((rc == 0)) && [[ $out != *"NOTES.md"* && $out == *"netrunner-unfolded:"*"(no matches)"* ]]'

# 4. Missing sibling fails non-zero.
empty_root=$tmp/empty
mkdir -p "$empty_root"
rc=0
out=$(CUBA_SIBLINGS_ROOT="$empty_root" "$tool" --no-fetch 2>&1) || rc=$?
check_case "missing sibling exits non-zero" \
  '((rc != 0)) && [[ $out == *"missing git checkout"* ]]'

# 5. Unknown option exits 2.
rc=0
out=$("$tool" --bogus 2>&1) || rc=$?
check_case "unknown option exits 2" \
  '((rc == 2)) && [[ $out == *"unknown option"* ]]'

printf 'inspect-siblings cases: %d/%d passed\n' "$pass" "$total"
((pass == total))
