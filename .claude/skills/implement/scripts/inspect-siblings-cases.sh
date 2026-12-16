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
    make_sibling unfolded-tabletop lib.rs 'pub fn shared_token() {}' 'Tabletop note' &&
    make_sibling baseball-highlights-unfolded lib.rs 'pub fn baseball_token() {}' 'Baseball note' &&
    make_sibling campaign-unfolded lib.rs 'pub fn campaign_token() {}' 'Campaign note' &&
    make_sibling between-tides-unfolded tides_only.rs 'pub fn secret_tides_token() {}' 'secret_tides_md'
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
private_dir=$tmp/private
private_log=$private_dir/mudsong-inspect.log
tides_log=$private_dir/between-tides-unfolded-inspect.log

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
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --private-dir "$private_dir" 'token|fetched_marker' 2>&1)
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

if [[ $out != *"secret_tides"* && $out != *"tides_only.rs"* &&
  $out == *"between-tides-unfolded: "*"(private: 1 match(es) written to $tides_log)"* ]] &&
  [[ -f $tides_log ]] && grep -q "tides_only.rs" "$tides_log" && grep -q "secret_tides_token" "$tides_log" &&
  ! grep -q "secret_mudsong" "$tides_log" && ! grep -q "secret_tides" "$private_log"; then
  record "each private sibling's details go only to its own log" 1 ""
else
  record "each private sibling's details go only to its own log" 0 "unexpected stdout or private logs"
fi

if [[ $out == *"baseball-highlights-unfolded:"*"baseball_token"* && $out == *"campaign-unfolded:"*"campaign_token"* ]]; then
  record "public Baseball and Campaign siblings are searched" 1 ""
else
  record "public Baseball and Campaign siblings are searched" 0 "missing public sibling hits"
fi

# 3. --rust restricts matches to *.rs (drops NOTES.md hits in both public stdout and private log).
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --rust --private-dir "$private_dir" 'shared_token|secret_mudsong' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out != *"NOTES.md"* && $out == *"netrunner-unfolded:"*"(no matches)"* ]] &&
  [[ -f $private_log ]] && ! grep -q "secret_mudsong_md" "$private_log" && grep -q "secret_mudsong_token" "$private_log"; then
  record "--rust omits markdown matches in stdout and private log" 1 ""
else
  record "--rust omits markdown matches in stdout and private log" 0 "exit $rc"
fi

# 4. 0 matches in a private sibling clears its stale private log from an earlier run and notes
# no log was written.
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --private-dir "$private_dir" 'definitely_no_match_anywhere' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"mudsong:"*"(private: 0 matches; no log written)"* && ! -e $private_log ]] &&
  [[ $out == *"between-tides-unfolded:"*"(private: 0 matches; no log written)"* && ! -e $tides_log ]]; then
  record "0 private matches removes each stale private log" 1 ""
else
  record "0 private matches removes each stale private log" 0 "exit $rc or stale log present"
fi

# 5. Leading-dash pattern after `--` works.
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --rust --private-dir "$private_dir" -- '-dash_token' 2>&1)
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
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --private-dir "$private_dir" 'vendor_noise|principle_noise' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out != *"vendor_noise"* && $out != *"principle_noise"* ]]; then
  record "vendor/ and docs/principles/ excluded by default" 1 ""
else
  record "vendor/ and docs/principles/ excluded by default" 0 "exit $rc"
fi

out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --all-paths --private-dir "$private_dir" 'vendor_noise|principle_noise' 2>&1)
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
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --max-matches 2 --private-dir "$private_dir" 'cap_line' 2>&1)
rc=$?
header=$(head -n 7 <<<"$out")
if ((rc == 0)) &&
  [[ $header == *"arkham-unfolded: "* && $header == *"netrunner-unfolded: "* && $header == *"unfolded-tabletop: "* && $header == *"mudsong: "* ]] &&
  [[ $header == *"baseball-highlights-unfolded: "* && $header == *"campaign-unfolded: "* && $header == *"between-tides-unfolded: "* ]] &&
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
out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --max-matches 0 --private-dir "$private_dir" 'cap_line' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"cap_line 4"* && $out != *"more match(es) omitted"* ]]; then
  record "--max-matches 0 shows all matches without omitting" 1 ""
else
  record "--max-matches 0 shows all matches without omitting" 0 "exit $rc"
fi

out=$(CUBA_SIBLINGS_ROOT="$siblings" "$tool" --no-fetch --max-matches 08 --private-dir "$private_dir" 'cap_line' 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"cap_line 4"* ]]; then
  record "--max-matches 08 parses as decimal" 1 ""
else
  record "--max-matches 08 parses as decimal" 0 "exit $rc"
fi

# 12. The unlisted-checkout tripwire (its rule is above the script's loop over unlisted
# checkouts). Rows: each form a game or tool can write, comments, a `#` inside a string, letter
# case, CRLF endings, no origin/main; an uncommitted pin, a plain directory and a linked
# worktree are ignored.
drift_root=$tmp/drift
cp -a "$siblings" "$drift_root"
url='https://github.com/joeloverbeck/unfolded-tabletop'
add_checkout() {
  local name=$1 manifest=$2 manifest_path=${3:-Cargo.toml}
  git_as_cases init -q -b main "$drift_root/$name" &&
    mkdir -p "$(dirname -- "$drift_root/$name/$manifest_path")" &&
    printf '%s\n' "$manifest" > "$drift_root/$name/$manifest_path" &&
    printf 'pub fn unlisted_token() {}\n' > "$drift_root/$name/lib.rs" &&
    git_as_cases -C "$drift_root/$name" add -A &&
    git_as_cases -C "$drift_root/$name" commit -q -m init &&
    git -C "$drift_root/$name" update-ref refs/remotes/origin/main HEAD
}
{
  add_checkout new-game "[dependencies]
unfolded-tabletop = { git = \"$url\", rev = \"0123\" }" &&
    add_checkout new-tool "[dependencies.unfolded-dev-tools]
git = \"$url\"
rev = \"0123\"" &&
    add_checkout ssh-game "[workspace.dependencies]
unfolded-assets = { git = \"ssh://git@github.com/joeloverbeck/unfolded-tabletop.git\", rev = \"0123\" }" &&
    add_checkout nested-game "[dependencies]
unfolded-random = { git = \"$url\", rev = \"0123\" } # shared" crates/app/Cargo.toml &&
    add_checkout master-game "[dependencies]
unfolded-tabletop = { git = \"$url\", rev = \"0123\" }" &&
    git -C "$drift_root/master-game" update-ref -d refs/remotes/origin/main &&
    add_checkout dotted-game "[dependencies]
unfolded-lettering.git = \"$url\"
unfolded-lettering.rev = \"0123\"" &&
    add_checkout literal-game "[dependencies]
'unfolded-seat-client' = { git = '$url', rev = '0123' }" &&
    add_checkout patch-inline "# Borrowed from $url, like the games.
[patch.crates-io]
wgpu-hal = { git = \"$url\", rev = \"0123\" } # see $url" &&
    add_checkout patch-crlf "[patch.crates-io]"$'\r'"
wgpu-hal = { git = \"$url\", rev = \"0123\" }"$'\r' &&
    add_checkout comment-tail "[dependencies]
serde = \"1\" # see $url" &&
    add_checkout hash-string "[dependencies]
unfolded-tabletop = { branch = \"a#b\", git = \"$url\" }" &&
    add_checkout upper-game "[dependencies]
unfolded-tabletop = { git = \"https://github.com/JoelOverbeck/Unfolded-Tabletop\", rev = \"0123\" }" &&
    add_checkout patch-literal "[patch.crates-io]
  wgpu-hal = { git = '$url', rev = '0123' }" &&
    add_checkout patch-table "[patch.crates-io.wgpu-hal]
git = \"$url\"
rev = \"0123\"" &&
    add_checkout patch-dotted "[patch.crates-io]
wgpu-hal.git = \"$url\"
wgpu-hal.rev = \"0123\"" &&
    add_checkout patch-multiline "[patch.crates-io]
wgpu-hal = { git = \"$url\",
  rev = \"0123\" }" &&
    add_checkout patch-described "[package]
description = \"Built beside $url\"

[patch.crates-io]
wgpu-hal = { git = \"$url\", rev = \"0123\" }" &&
    add_checkout uncommitted 'name = "uncommitted"' &&
    printf 'unfolded-tabletop = { git = "%s" }\n' "$url" >> "$drift_root/uncommitted/Cargo.toml" &&
    mkdir -p "$drift_root/plain-dir" &&
    printf 'unfolded-tabletop = { git = "%s" }\n' "$url" > "$drift_root/plain-dir/Cargo.toml" &&
    git -C "$drift_root/new-game" worktree add -q "$drift_root/linked-tree" 2>/dev/null
} || { echo "inspect-siblings cases: drift setup failed" >&2; exit 1; }
out=$(CUBA_SIBLINGS_ROOT="$drift_root" "$tool" --no-fetch --private-dir "$private_dir" 'unlisted_token' 2>&1)
rc=$?
if ((rc == 0)) &&
  [[ $out == *"new-game names unfolded-tabletop"* && $out == *"new-tool names unfolded-tabletop"* ]] &&
  [[ $out == *"ssh-game names unfolded-tabletop"* && $out == *"nested-game names unfolded-tabletop"* ]] &&
  [[ $out == *"master-game names unfolded-tabletop"* && $out == *"dotted-game names unfolded-tabletop"* ]] &&
  [[ $out == *"literal-game names unfolded-tabletop"* ]] &&
  [[ $out == *"patch-table names unfolded-tabletop"* && $out == *"patch-described names unfolded-tabletop"* ]] &&
  [[ $out == *"patch-dotted names unfolded-tabletop"* && $out == *"patch-multiline names unfolded-tabletop"* ]] &&
  [[ $out == *"comment-tail names unfolded-tabletop"* && $out == *"hash-string names unfolded-tabletop"* ]] &&
  [[ $out == *"upper-game names unfolded-tabletop"* && $out != *"patch-crlf"* ]] &&
  [[ $out != *"patch-inline"* && $out != *"patch-literal"* && $out != *"uncommitted"* ]] &&
  [[ $out != *"plain-dir"* && $out != *"linked-tree"* && $out != *"lib.rs"* ]]; then
  record "unlisted unfolded-tabletop consumers warn and are not searched" 1 ""
else
  record "unlisted unfolded-tabletop consumers warn and are not searched" 0 "exit $rc"
fi

# 13. Foundation 3 and this script name the same siblings, and the same private ones. Foundation 3's
# "Before every feature" paragraph begins "Inspect the siblings"; its privacy paragraph holds
# "are private repositories". Each paragraph's first sentence is its list of names: a sibling
# name is a backticked word of lowercase letters, digits and hyphens there. Later sentences are
# not read, since they name other things (`wgpu-hal`).
foundation=$here/../../../../docs/foundation/03-engineering-and-reuse.md
names_in() {
  command grep -m1 -F -- "$1" "$foundation" | sed 's/\. .*//' |
    command grep -o '`[a-z0-9][a-z0-9-]*`' | tr -d '`' | sort -u
}
array_names() {
  command grep -m1 -E "^$1=\(" "$tool" | sed -E 's/^[a-z_]+=\(([^)]*)\).*/\1/' | tr ' ' '\n' | sed '/^$/d' | sort -u
}
doc_all=$(names_in 'Inspect the siblings')
doc_private=$(names_in 'are private repositories')
script_all=$( { array_names public_siblings; array_names private_siblings; } | sort -u)
script_private=$(array_names private_siblings)
if [[ -n $doc_all && -n $doc_private && $doc_all == "$script_all" && $doc_private == "$script_private" ]]; then
  record "foundation 3 and the script list the same siblings and private siblings" 1 ""
else
  out="foundation: $(tr '\n' ' ' <<<"$doc_all")| private: $(tr '\n' ' ' <<<"$doc_private")| script: $(tr '\n' ' ' <<<"$script_all")| private: $(tr '\n' ' ' <<<"$script_private")"
  record "foundation 3 and the script list the same siblings and private siblings" 0 "lists differ"
fi

# 14. Parallel fetch advances multiple siblings together and isolates private fetch stderr.
fetch_fail_root=$tmp/fetch-fail
cp -a "$siblings" "$fetch_fail_root"
# Advance a second remote (unfolded-tabletop) in parallel with a third (mudsong).
{
  git_as_cases clone -q "$remotes/unfolded-tabletop.git" "$tmp/pusher-tabletop" &&
    printf 'pub fn parallel_tabletop_marker() {}\n' >> "$tmp/pusher-tabletop/src/lib.rs" &&
    git_as_cases -C "$tmp/pusher-tabletop" add src/lib.rs &&
    git_as_cases -C "$tmp/pusher-tabletop" commit -q -m 'remote advance tabletop' &&
    git_as_cases -C "$tmp/pusher-tabletop" push -q origin main &&
    git_as_cases clone -q "$remotes/mudsong.git" "$tmp/pusher-mudsong" &&
    printf 'pub fn parallel_mudsong_marker() {}\n' >> "$tmp/pusher-mudsong/src/mudsong_only.rs" &&
    git_as_cases -C "$tmp/pusher-mudsong" add src/mudsong_only.rs &&
    git_as_cases -C "$tmp/pusher-mudsong" commit -q -m 'remote advance mudsong' &&
    git_as_cases -C "$tmp/pusher-mudsong" push -q origin main
} || { echo "inspect-siblings cases: parallel remote advance failed" >&2; exit 1; }
new_tabletop_sha=$(git -C "$remotes/unfolded-tabletop.git" rev-parse refs/heads/main)
new_mudsong_sha=$(git -C "$remotes/mudsong.git" rev-parse refs/heads/main)
out=$(CUBA_SIBLINGS_ROOT="$fetch_fail_root" "$tool" --private-dir "$tmp/parallel-private" 2>&1)
rc=$?
if ((rc == 0)) && [[ $out == *"unfolded-tabletop: $new_tabletop_sha"* && $out == *"mudsong: $new_mudsong_sha (private)"* ]]; then
  record "parallel fetch advances multiple sibling remotes in one run" 1 ""
else
  record "parallel fetch advances multiple sibling remotes in one run" 0 "exit $rc"
fi

# Break one public and one private remote; public stderr shows, private stderr stays in private log.
git -C "$fetch_fail_root/arkham-unfolded" remote set-url origin "$tmp/missing-public-remote.git"
git -C "$fetch_fail_root/mudsong" remote set-url origin "$tmp/secret-private-remote-url.git"
fail_private_dir=$tmp/fetch-fail-private
fail_mudsong_log=$fail_private_dir/mudsong-inspect.log
out=$(CUBA_SIBLINGS_ROOT="$fetch_fail_root" "$tool" --private-dir "$fail_private_dir" 2>&1)
rc=$?
if ((rc != 0)) &&
  [[ $out == *"inspect-siblings: git fetch failed in arkham-unfolded"* ]] &&
  [[ $out == *"missing-public-remote.git"* ]] &&
  [[ $out == *"inspect-siblings: git fetch failed in mudsong"* && $out == *"$fail_mudsong_log"* ]] &&
  [[ $out != *"secret-private-remote-url.git"* ]] &&
  [[ -f $fail_mudsong_log ]] && grep -q "secret-private-remote-url.git" "$fail_mudsong_log"; then
  record "parallel fetch reports public failure and isolates private fetch stderr" 1 ""
else
  record "parallel fetch reports public failure and isolates private fetch stderr" 0 "exit $rc"
fi

printf 'inspect-siblings cases: %d/%d passed\n' "$pass" "$total"
((pass == total))
