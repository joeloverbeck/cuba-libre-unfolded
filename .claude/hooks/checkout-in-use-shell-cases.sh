#!/usr/bin/env bash
# The cases of .claude/hooks/checkout-in-use-shell.sh, run by scripts/check. Each case runs
# the hook before and after a shell command in a scratch repository, whose linked worktree a
# stand-in for scripts/checkout-runs reports as read by a run while a marker file names it.
# Usage: .claude/hooks/checkout-in-use-shell-cases.sh
# The commands are literal and run in the worktree with eval.
# shellcheck disable=SC2016
set -uo pipefail
hook="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/checkout-in-use-shell.sh"
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT
repo=$tmp/repo wt=$tmp/busy busy_file=$tmp/busy-checkout
g() { git -c user.name=cases -c user.email=cases@example.invalid "$@"; }
{
  g init -q -b main "$repo" &&
    printf 'ignored/\n' > "$repo/.gitignore" && printf 'a\n' > "$repo/a.txt" &&
    printf 'b\n' > "$repo/b.txt" && g -C "$repo" add -A && g -C "$repo" commit -q -m base &&
    g -C "$repo" worktree add -q -b busy "$wt"
} || { echo "checkout-in-use-shell cases: scratch repository setup failed" >&2; exit 1; }
base=$(git -C "$wt" rev-parse HEAD)
cat > "$tmp/runs" <<'EOF'
#!/usr/bin/env bash
[[ -f $CASES_BUSY_FILE && $1 == "$(cat -- "$CASES_BUSY_FILE")" ]] || exit 0
printf 'native-shards.cases.service\tscripts/detached --wait RUN\n'
[[ ! -f $CASES_BUSY_FILE.shard ]] || printf 'run-cuba-heavy-cases.scope\tscripts/heavy --stop ends it\n'
EOF
chmod +x "$tmp/runs"
export CUBA_CHECKOUT_RUNS=$tmp/runs CUBA_SHELL_GUARD_DIR=$tmp/records CASES_BUSY_FILE=$busy_file

# event EVENT ID CWD: runs the hook on one event's payload; sets out and rc.
event() {
  out=$(jq -n --arg e "$1" --arg id "$2" --arg cwd "$3" \
    '{hook_event_name: $e, tool_use_id: $id, cwd: $cwd, tool_name: "Bash", tool_input: {command: "x"}}' |
    "$hook")
  rc=$?
}
fail() {
  printf 'FAIL %s: %s\n' "$1" "$2"
  [[ -z $out ]] || printf '  output: %s\n' "$out"
}

# fresh SETUP: the committed worktree, a run newly reading it, then SETUP.
fresh() {
  g -C "$wt" reset -q --hard "$base" && g -C "$wt" clean -qfdx &&
    rm -f -- "$CUBA_SHELL_GUARD_DIR"/base-* && printf '%s\n' "$wt" > "$busy_file" &&
    (cd -- "$wt" && eval "$1")
}
# check NAME EVENT CWD SETUP COMMAND [TEXT...]: runs one command, the first a fresh run sees.
check() {
  local name=$1
  if ! fresh "$4"; then
    total=$((total + 1))
    fail "$name" "setup failed"
    return
  fi
  step "$1" "$2" "$3" "${@:5}"
}
# step NAME EVENT CWD COMMAND [TEXT...]: runs the before event, COMMAND and the after EVENT.
# With no TEXT the hook stays quiet; otherwise it reports in EVENT's shape, with each TEXT
# in the report.
step() {
  local name=$1 after=$2 cwd=$3 command=$4 id
  shift 4
  total=$((total + 1)) id=case$total
  event PreToolUse "$id" "$cwd"
  if ((rc != 0)) || [[ -n $out ]]; then fail "$name" "before: want quiet, exit $rc"; return; fi
  (cd -- "$wt" && eval "$command")
  event "$after" "$id" "$cwd"
  if [[ -e $CUBA_SHELL_GUARD_DIR/$id ]]; then fail "$name" "the record outlived the command"; return; fi
  if (($# == 0)); then
    if ((rc == 0)) && [[ -z $out ]]; then pass=$((pass + 1)); else fail "$name" "want quiet, exit $rc"; fi
    return
  fi
  if ((rc == 0)) && jq -e --arg e "$after" '
    (if $e == "PostToolUse" then
      select(keys == ["decision", "reason"] and .decision == "block") | .reason
    else
      select(keys == ["hookSpecificOutput"] and
        (.hookSpecificOutput | keys == ["additionalContext", "hookEventName"]) and
        .hookSpecificOutput.hookEventName == "PostToolUseFailure") |
      .hookSpecificOutput.additionalContext
    end) as $r |
    all($ARGS.positional[]; . as $t | $r | contains($t)) and
      ($r | contains("docs/agents/parallel-work.md"))' --args "$@" <<<"$out" > /dev/null 2>&1; then
    pass=$((pass + 1))
  else
    fail "$name" "want a $after report with: $*; exit $rc"
  fi
}
# payload NAME JSON: a payload the hook cannot use leaves it quiet, with no record.
payload() {
  total=$((total + 1))
  rm -f -- "$CUBA_SHELL_GUARD_DIR"/base-*
  out=$(printf '%s' "$2" | "$hook")
  rc=$?
  if ((rc == 0)) && [[ -z $out && -z $(ls -A -- "$CUBA_SHELL_GUARD_DIR" 2> /dev/null) ]]; then
    pass=$((pass + 1))
  else
    fail "$1" "want quiet and no record, exit $rc"
  fi
}

reads="$wt changed while native-shards.cases.service (scripts/detached --wait RUN) reads it."
check "read-only command" PostToolUse "$repo" '' 'cat a.txt > /dev/null && git status -s'
check "tracked file edited" PostToolUse "$repo" '' 'printf "x\n" >> a.txt' "$reads" 'Paths that differ from when the oldest of these runs was first seen: a.txt.'
check "edit seen from the worktree" PostToolUse "$wt" '' 'printf "x\n" >> a.txt' "$reads" 'Paths that differ from when the oldest of these runs was first seen: a.txt.'
check "tracked file deleted" PostToolUse "$repo" '' 'rm a.txt' 'Paths that differ from when the oldest of these runs was first seen: a.txt.'
check "untracked file added" PostToolUse "$repo" '' 'printf n > new.txt' 'Paths that differ from when the oldest of these runs was first seen: new.txt.'
check "ignored file added" PostToolUse "$repo" '' 'mkdir ignored && printf n > ignored/x'
check "dirty file changed again" PostToolUse "$repo" 'printf "y\n" >> b.txt' 'printf "z\n" >> b.txt' 'Paths that differ from when the oldest of these runs was first seen: b.txt.'
check "dirty file left alone" PostToolUse "$repo" 'printf "y\n" >> b.txt' 'true'
check "dirty file restored" PostToolUse "$repo" 'printf "y\n" >> b.txt' 'git checkout -q -- b.txt' 'Paths that differ from when the oldest of these runs was first seen: b.txt.'
check "commit moved" PostToolUse "$repo" '' 'g commit -q --allow-empty -m moved' "Its commit moved from $base to"
check "many paths" PostToolUse "$repo" '' 'for i in $(seq 12); do printf x > "n$i.txt"; done' 'and 2 more.'
check "failed command" PostToolUseFailure "$repo" '' 'printf "x\n" >> a.txt; false' "$reads" 'Paths that differ from when the oldest of these runs was first seen: a.txt.'
check "no run reads it" PostToolUse "$repo" 'rm -f -- "$busy_file"' 'printf "x\n" >> a.txt'
# One run across several commands: a command is compared with the run's first sight of the
# checkout, so putting a change back, or leaving it alone, goes unreported.
first="Paths that differ from when the oldest of these runs was first seen:"
if fresh ''; then
  step "sequence: edit" PostToolUse "$repo" 'printf "x\n" >> a.txt' "$first a.txt."
  step "sequence: unrelated command" PostToolUse "$repo" 'git status -s > /dev/null'
  step "sequence: a second edit" PostToolUse "$repo" 'printf n > new.txt' "$first a.txt new.txt."
  # A shard's heavy scope joins the run; its first sight already has both changes.
  : > "$busy_file.shard"
  step "sequence: a shard begins" PostToolUse "$repo" 'git status -s > /dev/null'
  step "sequence: one put back" PostToolUse "$repo" 'git checkout -q -- a.txt' "$first new.txt."
  step "sequence: all put back" PostToolUse "$repo" 'rm new.txt'
  rm -f -- "$busy_file.shard"
else
  total=$((total + 1))
  fail "sequence" "setup failed"
fi
check "run ended during the command" PostToolUse "$repo" '' 'rm -f -- "$busy_file"; printf "x\n" >> a.txt'
payload "not JSON" 'not json'
payload "no tool use id" "$(jq -cn --arg cwd "$repo" '{hook_event_name: "PreToolUse", cwd: $cwd}')"
payload "unsafe tool use id" "$(jq -cn --arg cwd "$repo" '{hook_event_name: "PreToolUse", tool_use_id: "../x", cwd: $cwd}')"
payload "after with no record" '{"hook_event_name": "PostToolUse", "tool_use_id": "unseen"}'

echo "checkout-in-use-shell hook: $pass/$total cases as expected"
((pass == total))
