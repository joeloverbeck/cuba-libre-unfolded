#!/usr/bin/env bash
# The cases of the Antigravity PreToolUse hook adapters under .agents/hooks/
# (main-checkout.sh, checkout-in-use.sh, checkout-in-use-shell.sh) and .agents/hooks.json,
# run by scripts/check. Heavy-cargo's adapter is tested beside its target in
# .claude/hooks/heavy-cargo-cases.sh.
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
repo_src="$(cd -- "$here/../.." && pwd)"
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT
repo=$tmp/repo wt=$tmp/repo/ignored/wt
busy_file=$tmp/busy
export CUBA_MAIN_RECORDS=$tmp/main-records
export CUBA_SHELL_RECORDS=$tmp/shell-records

git_as_cases() { git -c user.name=cases -c user.email=cases@example.invalid "$@"; }
{
  git_as_cases init -q -b main "$repo" &&
    mkdir -p "$repo/.claude/hooks" "$repo/.agents/hooks" "$repo/scripts" &&
    cp -- "$repo_src/.claude/hooks/main-checkout.sh" "$repo/.claude/hooks/" &&
    cp -- "$repo_src/.claude/hooks/checkout-in-use-common.sh" "$repo/.claude/hooks/" &&
    cp -- "$repo_src/.claude/hooks/checkout-in-use.sh" "$repo/.claude/hooks/" &&
    cp -- "$repo_src/.claude/hooks/checkout-in-use-shell.sh" "$repo/.claude/hooks/" &&
    cp -- "$here/main-checkout.sh" "$here/checkout-in-use.sh" "$here/checkout-in-use-shell.sh" \
      "$repo/.agents/hooks/" &&
    chmod +x -- "$repo/.claude/hooks/"*.sh "$repo/.agents/hooks/"*.sh &&
    mkdir -p "$repo/docs" &&
    printf 'ignored/\n' > "$repo/.gitignore" &&
    printf 'a\n' > "$repo/a.txt" &&
    printf 'guide\n' > "$repo/docs/guide.md" &&
    git_as_cases -C "$repo" add -A &&
    git_as_cases -C "$repo" commit -q -m base &&
    git_as_cases -C "$repo" worktree add -q -b work "$wt" &&
    mkdir -p "$repo/ignored" "$wt/ignored" &&
    printf 'note\n' > "$repo/ignored/note.md" &&
    printf 'note\n' > "$wt/ignored/note.md"
} || { echo "antigravity hook cases: scratch repository setup failed" >&2; exit 1; }

cat > "$repo/scripts/checkout-runs" <<EOF
#!/usr/bin/env bash
set -euo pipefail
[[ -f "$busy_file" ]] || exit 0
target=\$(cd -- "\${1:-.}" && pwd -P)
if grep -Fxq -- "\$target" "$busy_file"; then
  if [[ -f "${busy_file}.check" ]]; then
    printf 'cuba-check.cases.service\tscripts/detached --wait check.cases\n'
  else
    printf 'native-shards.cases.service\tnative shard run\n'
  fi
fi
EOF
chmod +x -- "$repo/scripts/checkout-runs"
export CUBA_CHECKOUT_RUNS="$repo/scripts/checkout-runs"

fail() {
  printf 'FAIL %s: %s\n' "$1" "$2"
  [[ -z ${out:-} ]] || printf '  output: %s\n' "$out"
}

expect_decision() {
  local name=$1 hook=$2 want=$3 payload=$4 want_text=${5:-}
  total=$((total + 1))
  out=$(printf '%s' "$payload" | "$hook")
  local rc=$?
  if ((rc != 0)); then fail "$name" "exit $rc"; return; fi
  local got
  got=$(jq -er '.decision' <<<"$out" 2>/dev/null) || { fail "$name" "missing decision"; return; }
  if [[ $got != "$want" ]]; then fail "$name" "want decision $want, got $got"; return; fi
  if [[ -n $want_text ]]; then
    local reason
    reason=$(jq -er '.reason' <<<"$out" 2>/dev/null) || { fail "$name" "missing reason"; return; }
    if [[ $reason != *"$want_text"* ]]; then fail "$name" "reason lacks '$want_text'"; return; fi
  fi
  pass=$((pass + 1))
}

# --- .agents/hooks.json sanity ---
total=$((total + 1))
out=''
if jq -e 'type == "object"' "$repo_src/.agents/hooks.json" >/dev/null 2>&1; then
  missing=0
  while IFS= read -r cmd; do
    if [[ ! -x "$repo_src/.agents/${cmd#./}" ]]; then
      out+="missing/non-executable: $cmd; "
      missing=1
    fi
  done < <(jq -r '.. | objects | .command? // empty' "$repo_src/.agents/hooks.json")
  if ((missing == 0)); then pass=$((pass + 1)); else fail "hooks.json commands" "$out"; fi
else
  fail "hooks.json" "invalid JSON"
fi

# --- main-checkout.sh adapter ---
mc="$repo/.agents/hooks/main-checkout.sh"
expect_decision "main-checkout denies edit_file on tracked main file" "$mc" deny \
  "$(jq -cn --arg p "$repo/a.txt" '{toolCall:{name:"edit_file",args:{Path:$p}},cwd:"/"}')" \
  "main checkout"
expect_decision "main-checkout denies write_file on relative main file via cwd" "$mc" deny \
  "$(jq -cn --arg c "$repo" '{toolCall:{name:"write_file",args:{Path:"a.txt"}},cwd:$c}')" \
  "main checkout"
expect_decision "main-checkout allows git-ignored file in main checkout" "$mc" allow \
  "$(jq -cn --arg p "$repo/ignored/note.md" '{toolCall:{name:"write_file",args:{Path:$p}},cwd:"/"}')"
expect_decision "main-checkout allows tracked file in linked worktree" "$mc" allow \
  "$(jq -cn --arg p "$wt/a.txt" '{toolCall:{name:"edit_file",args:{Path:$p}},cwd:"/"}')"
expect_decision "main-checkout allows unrelated tool" "$mc" allow \
  "$(jq -cn --arg p "$repo/a.txt" '{toolCall:{name:"read_file",args:{Path:$p}},cwd:"/"}')"
expect_decision "main-checkout allows malformed JSON" "$mc" allow 'not json'

# --- checkout-in-use.sh adapter ---
ciu="$repo/.agents/hooks/checkout-in-use.sh"
printf '%s\n' "$wt" > "$busy_file"
expect_decision "checkout-in-use denies edit_file in busy worktree" "$ciu" deny \
  "$(jq -cn --arg p "$wt/a.txt" '{toolCall:{name:"edit_file",args:{Path:$p}},cwd:"/"}')" \
  "native-shards.cases.service"
expect_decision "checkout-in-use denies relative write_file via cwd in busy worktree" "$ciu" deny \
  "$(jq -cn --arg c "$wt" '{toolCall:{name:"write_file",args:{Path:"a.txt"}},cwd:$c}')" \
  "native-shards.cases.service"
expect_decision "checkout-in-use allows git-ignored file in busy worktree" "$ciu" allow \
  "$(jq -cn --arg p "$wt/ignored/note.md" '{toolCall:{name:"write_file",args:{Path:$p}},cwd:"/"}')"
expect_decision "checkout-in-use allows edit_file on docs/guide.md during native shard run" "$ciu" allow \
  "$(jq -cn --arg p "$wt/docs/guide.md" '{toolCall:{name:"edit_file",args:{Path:$p}},cwd:"/"}')"
expect_decision "checkout-in-use allows write_file on new docs/new.md during native shard run" "$ciu" allow \
  "$(jq -cn --arg p "$wt/docs/new.md" '{toolCall:{name:"write_file",args:{Path:$p}},cwd:"/"}')"
: > "${busy_file}.check"
expect_decision "checkout-in-use denies edit_file on docs/guide.md during cuba-check run" "$ciu" deny \
  "$(jq -cn --arg p "$wt/docs/guide.md" '{toolCall:{name:"edit_file",args:{Path:$p}},cwd:"/"}')" \
  "cuba-check.cases.service"
rm -f -- "${busy_file}.check"
expect_decision "checkout-in-use allows idle checkout" "$ciu" allow \
  "$(jq -cn --arg p "$repo/a.txt" '{toolCall:{name:"edit_file",args:{Path:$p}},cwd:"/"}')"
expect_decision "checkout-in-use allows unrelated tool" "$ciu" allow \
  "$(jq -cn --arg p "$wt/a.txt" '{toolCall:{name:"read_file",args:{Path:$p}},cwd:"/"}')"
expect_decision "checkout-in-use allows malformed JSON" "$ciu" allow 'not json'

# --- checkout-in-use-shell.sh adapter ---
cius="$repo/.agents/hooks/checkout-in-use-shell.sh"
expect_decision "checkout-in-use-shell denies sed -i in busy worktree" "$cius" deny \
  "$(jq -cn --arg c "$wt" '{conversationId:"c1",cwd:$c,toolCall:{name:"run_command",args:{CommandLine:"sed -i s/a/b/ a.txt"}}}')" \
  "native-shards.cases.service"
expect_decision "checkout-in-use-shell denies cargo fmt in busy worktree" "$cius" deny \
  "$(jq -cn --arg c "$wt" '{conversationId:"c1",cwd:$c,toolCall:{name:"run_command",args:{CommandLine:"cargo fmt --all"}}}')" \
  "native-shards.cases.service"
expect_decision "checkout-in-use-shell allows read-only git status in busy worktree" "$cius" allow \
  "$(jq -cn --arg c "$wt" '{conversationId:"c1",cwd:$c,toolCall:{name:"run_command",args:{CommandLine:"git status --short"}}}')"
expect_decision "checkout-in-use-shell allows CUBA_EDIT_DURING_RUN override" "$cius" allow \
  "$(jq -cn --arg c "$wt" '{conversationId:"c1",cwd:$c,toolCall:{name:"run_command",args:{CommandLine:"CUBA_EDIT_DURING_RUN=1 git checkout -q -- a.txt"}}}')"
expect_decision "checkout-in-use-shell allows sed -i on docs/guide.md during native shard run" "$cius" allow \
  "$(jq -cn --arg c "$wt" '{conversationId:"c1",cwd:$c,toolCall:{name:"run_command",args:{CommandLine:"sed -i s/guide/g/ docs/guide.md"}}}')"
: > "${busy_file}.check"
expect_decision "checkout-in-use-shell denies sed -i on docs/guide.md during cuba-check run" "$cius" deny \
  "$(jq -cn --arg c "$wt" '{conversationId:"c1",cwd:$c,toolCall:{name:"run_command",args:{CommandLine:"sed -i s/guide/g/ docs/guide.md"}}}')" \
  "cuba-check.cases.service"
rm -f -- "${busy_file}.check"
rm -f -- "$busy_file"
expect_decision "checkout-in-use-shell allows edit command when checkout is idle" "$cius" allow \
  "$(jq -cn --arg c "$wt" '{conversationId:"c1",cwd:$c,toolCall:{name:"run_command",args:{CommandLine:"cargo fmt --all"}}}')"
expect_decision "checkout-in-use-shell allows unrelated tool" "$cius" allow \
  "$(jq -cn --arg c "$wt" '{conversationId:"c1",cwd:$c,toolCall:{name:"read_file",args:{Path:"a.txt"}}}')"
expect_decision "checkout-in-use-shell allows malformed JSON" "$cius" allow 'not json'

echo "antigravity hook adapters: $pass/$total cases as expected"
((pass == total))
