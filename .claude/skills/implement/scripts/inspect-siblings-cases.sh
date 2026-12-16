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
  make_sibling arkham-unfolded lib.rs 'pub fn shared_token() {} // -dash_token' 'Arkham note' &&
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

record() {
  local name=$1 ok=$2 detail=$3
  total=$((total + 1))
  if ((ok)); then
    pass=$((pass + 1))
  else
    fail "$name" "$detail"
  fi
}

# 1. --no-fetch keeps old origin/main, prints all 4 SHAs, and works from outside the repo CWD.
out=$(cd "$tmp" && CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"arkham-unfolded: $old_arkham_sha"* && $out == *"mudsong:"* ]]; then
  record "no-fetch from outside repo lists old arkham origin/main" 1 ""
else
  record "no-fetch from outside repo lists old arkham origin/main" 0 "exit $rc"
fi

# 2. Default fetch advances arkham-unfolded and keeps mudsong private details off stdout.
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --private-log "$private_log" 'token|fetched_marker' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"arkham-unfolded: $remote_arkham_sha"* && $out == *"fetched_marker"* && $out == *"NOTES.md"* ]]; then
  record "fetch advances origin/main and shows public hits" 1 ""
else
  record "fetch advances origin/main and shows public hits" 0 "exit $rc"
fi

if [[ $out != *"secret_mudsong_token"* && $out != *"mudsong_only.rs"* && $out == *"mudsong:"*"1 match(es) written to $private_log"* ]]; then
  record "mudsong private paths and code stay off stdout" 1 ""
else
  record "mudsong private paths and code stay off stdout" 0 "unexpected stdout"
fi

if [[ -f $private_log ]] && grep -q "mudsong_only.rs" "$private_log" && grep -q "secret_mudsong_token" "$private_log"; then
  record "mudsong private details are written to private log" 1 ""
else
  record "mudsong private details are written to private log" 0 "missing expected private log lines"
fi

# 3. --rust restricts matches to *.rs (drops NOTES.md hits in both public stdout and private log).
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --rust --private-log "$private_log" 'shared_token|secret_mudsong' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out != *"NOTES.md"* && $out == *"netrunner-unfolded:"*"(no matches)"* ]] &&
  [[ -f $private_log ]] && ! grep -q "secret_mudsong_md" "$private_log" && grep -q "secret_mudsong_token" "$private_log"; then
  record "--rust omits markdown matches in stdout and private log" 1 ""
else
  record "--rust omits markdown matches in stdout and private log" 0 "exit $rc"
fi

# 4. 0 mudsong matches clears any stale private log from an earlier run and notes no log was written.
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --private-log "$private_log" 'definitely_no_match_anywhere' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"mudsong:"*"(private: 0 matches; no log written)"* && ! -e $private_log ]]; then
  record "0 mudsong matches removes stale private log" 1 ""
else
  record "0 mudsong matches removes stale private log" 0 "exit $rc or stale log present"
fi

# 5. Leading-dash pattern after `--` works.
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --rust --private-log "$private_log" -- '-dash_token' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"-dash_token"* ]]; then
  record "leading-dash pattern after -- matches" 1 ""
else
  record "leading-dash pattern after -- matches" 0 "exit $rc"
fi

# 6. Missing origin/main reports the sibling name cleanly.
no_origin=$tmp/no-origin
cp -a "$siblings" "$no_origin"
git -C "$no_origin/mudsong" update-ref -d refs/remotes/origin/main
rc=0
out=$(CUBA_SIBLINGS_ROOT="$no_origin" "$tool" --no-fetch 2>&1) || rc=$?
if ((rc != 0)) && [[ $out == *"missing origin/main in mudsong"* ]]; then
  record "missing origin/main names sibling cleanly" 1 ""
else
  record "missing origin/main names sibling cleanly" 0 "exit $rc"
fi

# 7. Missing sibling checkout fails non-zero.
empty_root=$tmp/empty
mkdir -p "$empty_root"
rc=0
out=$(CUBA_SIBLINGS_ROOT="$empty_root" "$tool" --no-fetch 2>&1) || rc=$?
if ((rc != 0)) && [[ $out == *"missing git checkout"* ]]; then
  record "missing sibling exits non-zero" 1 ""
else
  record "missing sibling exits non-zero" 0 "exit $rc"
fi

# 8. Unknown option exits 2.
rc=0
out=$("$tool" --bogus 2>&1) || rc=$?
if ((rc == 2)) && [[ $out == *"unknown option"* ]]; then
  record "unknown option exits 2" 1 ""
else
  record "unknown option exits 2" 0 "exit $rc"
fi

# 9. vendor/ and docs/principles/ are excluded by default and included with --all-paths.
{
  mkdir -p "$siblings/unfolded-tabletop/vendor/wgpu" "$siblings/unfolded-tabletop/docs/principles" &&
    printf 'pub fn vendor_noise() {}\n' > "$siblings/unfolded-tabletop/vendor/wgpu/lib.rs" &&
    printf 'principle_noise\n' > "$siblings/unfolded-tabletop/docs/principles/rules.md" &&
    git_as_cases -C "$siblings/unfolded-tabletop" add -A &&
    git_as_cases -C "$siblings/unfolded-tabletop" commit -q -m 'add vendor and principles' &&
    git_as_cases -C "$siblings/unfolded-tabletop" push -q origin main
} || { echo "inspect-siblings cases: vendor setup failed" >&2; exit 1; }
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --private-log "$private_log" 'vendor_noise|principle_noise' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out != *"vendor_noise"* && $out != *"principle_noise"* ]]; then
  record "vendor/ and docs/principles/ excluded by default" 1 ""
else
  record "vendor/ and docs/principles/ excluded by default" 0 "exit $rc"
fi

out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --all-paths --private-log "$private_log" 'vendor_noise|principle_noise' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"vendor_noise"* && $out == *"principle_noise"* ]]; then
  record "--all-paths includes vendor/ and docs/principles/" 1 ""
else
  record "--all-paths includes vendor/ and docs/principles/" 0 "exit $rc"
fi

# 10. All four SHAs print before grep output, --max-matches caps lines, and invalid value exits 2.
{
  printf 'cap_line 1\ncap_line 2\ncap_line 3\ncap_line 4\n' >> "$pusher/NOTES.md" &&
    git_as_cases -C "$pusher" add NOTES.md &&
    git_as_cases -C "$pusher" commit -q -m 'add cap lines' &&
    git_as_cases -C "$pusher" push -q origin main
} || { echo "inspect-siblings cases: cap_line setup failed" >&2; exit 1; }
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --max-matches 2 --private-log "$private_log" 'cap_line' 2>&1)
rc=$?
header=$(head -n 4 <<<"$out")
if ((rc == 0)) &&
  [[ $header == *"arkham-unfolded: "* && $header == *"netrunner-unfolded: "* && $header == *"unfolded-tabletop: "* && $header == *"mudsong: "* ]] &&
  [[ $out == *"2 more match(es) omitted"* ]] &&
  [[ $out != *"cap_line 3"* ]]; then
  record "SHAs print first and --max-matches caps per-sibling output" 1 ""
else
  record "SHAs print first and --max-matches caps per-sibling output" 0 "exit $rc"
fi

rc=0
out=$("$tool" --max-matches abc 2>&1) || rc=$?
if ((rc == 2)) && [[ $out == *"non-negative integer"* ]]; then
  record "invalid --max-matches exits 2" 1 ""
else
  record "invalid --max-matches exits 2" 0 "exit $rc"
fi

# 11. --max-matches 0 is unlimited and leading zeros (e.g. 08) parse as base-10, not octal.
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --max-matches 0 --private-log "$private_log" 'cap_line' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"cap_line 4"* && $out != *"more match(es) omitted"* ]]; then
  record "--max-matches 0 shows all matches without omitting" 1 ""
else
  record "--max-matches 0 shows all matches without omitting" 0 "exit $rc"
fi

out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --max-matches 08 --private-log "$private_log" 'cap_line' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"cap_line 4"* ]]; then
  record "--max-matches 08 parses as decimal" 1 ""
else
  record "--max-matches 08 parses as decimal" 0 "exit $rc"
fi

printf 'inspect-siblings cases: %d/%d passed\n' "$pass" "$total"
((pass == total))
