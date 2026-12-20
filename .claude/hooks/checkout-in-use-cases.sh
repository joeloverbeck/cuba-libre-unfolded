#!/usr/bin/env bash
# The cases of .claude/hooks/checkout-in-use.sh, run by scripts/check. Runs the hook on
# Edit, Write and NotebookEdit payloads in a scratch worktree whose stand-in for
# scripts/checkout-runs reports active runs from a fixture file.
# Usage: .claude/hooks/checkout-in-use-cases.sh
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
hook=$here/checkout-in-use.sh
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT
repo=$tmp/repo wt=$tmp/busy wt2=$tmp/busy2 outside=$tmp/outside runs_file=$tmp/active-runs runs_file_2=$tmp/active-runs-2
git_as_cases() { git -c user.name=cases -c user.email=cases@example.invalid "$@"; }
{
  git_as_cases init -q -b main "$repo" &&
    mkdir -p "$repo/docs/sub" "$repo/docs-other" "$repo/art/atlas" "$repo/scripts" \
      "$repo/tools/src" "$repo/src" "$repo/foo.md" "$outside" &&
    printf 'ignored/\n' > "$repo/.gitignore" &&
    printf 'a\n' > "$repo/a.txt" &&
    printf 'readme\n' > "$repo/README.md" &&
    printf 'atlas\n' > "$repo/art/atlas/README.md" &&
    printf 'guide\n' > "$repo/docs/guide.md" &&
    printf 'plain\n' > "$repo/docs/sub/plain.txt" &&
    printf 'other\n' > "$repo/docs-other/x.txt" &&
    printf 'check\n' > "$repo/scripts/check" &&
    printf 'fixtures\n' > "$repo/scripts/check-native-fixtures" &&
    printf 'base\n' > "$repo/scripts/check-pr-base" &&
    printf 'native\n' > "$repo/scripts/native" &&
    printf 'cargo\n' > "$repo/tools/Cargo.toml" &&
    printf 'fn main() {}\n' > "$repo/tools/src/main.rs" &&
    printf 'pub fn f() {}\n' > "$repo/src/lib.rs" &&
    printf 'pub fn bar() {}\n' > "$repo/foo.md/bar.rs" &&
    git_as_cases -C "$repo" add -A &&
    git_as_cases -C "$repo" commit -q -m base &&
    git_as_cases -C "$repo" worktree add -q -b busy "$wt" &&
    git_as_cases -C "$repo" worktree add -q -b busy2 "$wt2" &&
    mkdir -p "$wt/ignored" &&
    printf 'i\n' > "$wt/ignored/x" &&
    ln -s ../a.txt "$wt/docs/link.md" &&
    ln -s ../docs/guide.md "$wt/src/link.txt" &&
    ln -s ../src/missing.rs "$wt/docs/broken.md" &&
    ln -s ../src "$wt/docs/dirlink" &&
    ln -s ../src "$wt/ignored/dirlink" &&
    ln -s "$wt2/src/lib.rs" "$wt/docs/cross-hashed.md" &&
    ln -s "$wt2/docs/guide.md" "$wt/docs/cross-excluded.md" &&
    ln -s "$wt/src/lib.rs" "$outside/link-to-busy.rs" &&
    ln -s "$wt/docs/guide.md" "$outside/link-to-excluded.md"
} || { echo "checkout-in-use cases: scratch repository setup failed" >&2; exit 1; }

cat > "$tmp/runs" <<'EOF'
#!/usr/bin/env bash
if [[ -f $CASES_RUNS_FILE && $1 == "$CASES_WT" ]]; then
  cat -- "$CASES_RUNS_FILE"
elif [[ -f $CASES_RUNS_FILE_2 && $1 == "$CASES_WT2" ]]; then
  cat -- "$CASES_RUNS_FILE_2"
fi
exit 0
EOF
chmod +x "$tmp/runs"
export CUBA_CHECKOUT_RUNS=$tmp/runs CASES_RUNS_FILE=$runs_file CASES_RUNS_FILE_2=$runs_file_2 CASES_WT=$wt CASES_WT2=$wt2

set_runs() {
  if (($# == 0)); then
    rm -f -- "$runs_file"
  else
    printf '%s\n' "$@" > "$runs_file"
  fi
}
set_runs_2() {
  if (($# == 0)); then
    rm -f -- "$runs_file_2"
  else
    printf '%s\n' "$@" > "$runs_file_2"
  fi
}

fail() {
  printf 'FAIL %s: %s\n' "$1" "$2"
  [[ -z ${out:-} ]] || printf '  output: %s\n' "$out"
}

check_path() {
  local name=$1 want=$2 field=$3 path=$4
  total=$((total + 1))
  out=$(jq -cn --arg f "$field" --arg p "$path" '{tool_input: {($f): $p}}' | "$hook")
  local rc=$?
  if [[ $want == allow ]]; then
    if ((rc == 0)) && [[ -z $out ]]; then
      pass=$((pass + 1))
    else
      fail "$name" "want allow (quiet), exit $rc"
    fi
  else
    if ((rc == 0)) && jq -e '.hookSpecificOutput |
      select(.hookEventName == "PreToolUse" and .permissionDecision == "deny") |
      .permissionDecisionReason | contains("docs/agents/parallel-work.md")' \
      <<<"$out" > /dev/null 2>&1; then
      pass=$((pass + 1))
    else
      fail "$name" "want deny, exit $rc"
    fi
  fi
}

shard_unit=$'native-shards.cases.service\tsystemctl --user stop native-shards.cases.service ends it'
heavy_unit_1=$'run-cuba-heavy-cases-1.scope\tscripts/heavy --stop ends it'
heavy_unit_2=$'run-cuba-heavy-cases-2.scope\tscripts/heavy --stop ends it'
check_unit=$'cuba-check.cases.service\tscripts/detached --wait check.cases'

# Idle checkout allows everything.
set_runs
check_path "idle checkout allows hashed file" allow file_path "$wt/a.txt"

# Shard-only (native-shards.* alone): excluded paths allowed, hashed & escapes denied.
set_runs "$shard_unit"
check_path "shard alone allows docs/guide.md" allow file_path "$wt/docs/guide.md"
check_path "shard alone allows docs/sub/plain.txt" allow file_path "$wt/docs/sub/plain.txt"
check_path "shard alone allows root README.md" allow file_path "$wt/README.md"
check_path "shard alone allows nested art/atlas/README.md" allow file_path "$wt/art/atlas/README.md"
check_path "shard alone allows scripts/check" allow file_path "$wt/scripts/check"
check_path "shard alone allows scripts/check-native-fixtures" allow file_path "$wt/scripts/check-native-fixtures"
check_path "shard alone allows tools/src/main.rs" allow file_path "$wt/tools/src/main.rs"
check_path "shard alone allows new file under docs/" allow file_path "$wt/docs/new-sub/new.md"
check_path "shard alone allows traversal staying under docs/" allow file_path "$wt/docs/sub/../guide.md"
check_path "shard alone allows traversal resolving to docs/ (src/../docs/guide.md)" allow file_path "$wt/src/../docs/guide.md"
check_path "shard alone allows notebook_path under docs/" allow notebook_path "$wt/docs/notes.ipynb"
check_path "shard alone allows git-ignored file" allow file_path "$wt/ignored/x"
check_path "shard alone denies a.txt" deny file_path "$wt/a.txt"
check_path "shard alone denies src/lib.rs" deny file_path "$wt/src/lib.rs"
check_path "shard alone denies hashed file under wildcard-named dir foo.md/bar.rs" deny file_path "$wt/foo.md/bar.rs"
check_path "shard alone denies scripts/native" deny file_path "$wt/scripts/native"
check_path "shard alone denies prefix neighbor scripts/check-pr-base" deny file_path "$wt/scripts/check-pr-base"
check_path "shard alone denies prefix neighbor docs-other/x.txt" deny file_path "$wt/docs-other/x.txt"
check_path "shard alone denies tools/Cargo.toml" deny file_path "$wt/tools/Cargo.toml"
check_path "shard alone denies new file under src/" deny file_path "$wt/src/new.rs"
check_path "shard alone denies notebook_path under src/" deny notebook_path "$wt/src/nb.ipynb"
check_path "shard alone denies traversal escaping docs/ to a.txt" deny file_path "$wt/docs/../a.txt"
check_path "shard alone denies symlink from docs/ to hashed a.txt" deny file_path "$wt/docs/link.md"
check_path "shard alone denies symlink in src/ to docs/guide.md" deny file_path "$wt/src/link.txt"
check_path "shard alone denies broken symlink from docs/ to src/missing.rs" deny file_path "$wt/docs/broken.md"
check_path "shard alone denies path through dir symlink docs/dirlink/lib.rs" deny file_path "$wt/docs/dirlink/lib.rs"
check_path "shard alone denies path through ignored dir symlink ignored/dirlink/lib.rs" deny file_path "$wt/ignored/dirlink/lib.rs"

# Cross-checkout and outside-Git symlinks into a busy checkout.
set_runs_2 "$shard_unit"
check_path "symlink from shard-only wt1/docs/ to busy wt2/src/lib.rs denied" deny file_path "$wt/docs/cross-hashed.md"
check_path "symlink from shard-only wt1/docs/ to shard-only wt2/docs/guide.md allowed" allow file_path "$wt/docs/cross-excluded.md"
set_runs_2 "$check_unit"
check_path "symlink from shard-only wt1/docs/ to cuba-check wt2/docs/guide.md denied" deny file_path "$wt/docs/cross-excluded.md"
set_runs_2
check_path "symlink from outside Git to shard-only wt/src/lib.rs denied" deny file_path "$outside/link-to-busy.rs"
check_path "symlink from outside Git to shard-only wt/docs/guide.md allowed" allow file_path "$outside/link-to-excluded.md"
set_runs "$check_unit"
check_path "symlink from outside Git to cuba-check wt/docs/guide.md denied" deny file_path "$outside/link-to-excluded.md"
set_runs "$shard_unit"

# Shard-only with its active shard's heavy scope (1 heavy scope + native-shards.*).
set_runs "$shard_unit" "$heavy_unit_1"
check_path "shard + 1 heavy scope allows docs/guide.md" allow file_path "$wt/docs/guide.md"
check_path "shard + 1 heavy scope allows scripts/check-native-fixtures" allow file_path "$wt/scripts/check-native-fixtures"
check_path "shard + 1 heavy scope denies src/lib.rs" deny file_path "$wt/src/lib.rs"

# Full-checkout modes: cuba-check.* alone, cuba-check.* + shard, standalone heavy, shard + 2 heavy.
set_runs "$check_unit"
check_path "cuba-check denies docs/guide.md" deny file_path "$wt/docs/guide.md"
check_path "cuba-check denies scripts/check-native-fixtures" deny file_path "$wt/scripts/check-native-fixtures"
check_path "cuba-check allows git-ignored file" allow file_path "$wt/ignored/x"

set_runs "$shard_unit" "$check_unit"
check_path "shard + cuba-check denies docs/guide.md" deny file_path "$wt/docs/guide.md"

set_runs "$heavy_unit_1"
check_path "standalone heavy scope denies docs/guide.md" deny file_path "$wt/docs/guide.md"

set_runs "$shard_unit" "$heavy_unit_1" "$heavy_unit_2"
check_path "shard + 2 heavy scopes denies docs/guide.md" deny file_path "$wt/docs/guide.md"

echo "checkout-in-use hook: $pass/$total cases as expected"
((pass == total))
