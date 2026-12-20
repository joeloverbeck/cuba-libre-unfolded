#!/usr/bin/env bash
# The cases of .claude/hooks/checkout-in-use-shell.sh, run by scripts/check. Most run the
# hook before and after a shell command in a scratch repository, whose linked worktrees a
# stand-in for scripts/checkout-runs reports as read by a run while a marker file lists them.
# The last check the hook's unit kinds against scripts/checkout-runs, and payloads it cannot
# use.
# Usage: .claude/hooks/checkout-in-use-shell-cases.sh
# The commands are literal and run in the first worktree with eval; the `before` cases only
# send them in the payload.
# shellcheck disable=SC2016
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
hook=$here/checkout-in-use-shell.sh
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT
repo=$tmp/repo wt=$tmp/busy wt2=$tmp/busy2 busy_file=$tmp/busy-checkouts
git_as_cases() { git -c user.name=cases -c user.email=cases@example.invalid "$@"; }
{
  git_as_cases init -q -b main "$repo" &&
    printf 'ignored/\n' > "$repo/.gitignore" && printf 'a\n' > "$repo/a.txt" &&
    printf 'b\n' > "$repo/b.txt" && git_as_cases -C "$repo" add -A &&
    git_as_cases -C "$repo" commit -q -m base &&
    git_as_cases -C "$repo" worktree add -q -b busy "$wt" &&
    git_as_cases -C "$repo" worktree add -q -b busy2 "$wt2"
} || { echo "checkout-in-use-shell cases: scratch repository setup failed" >&2; exit 1; }
base=$(git -C "$wt" rev-parse HEAD)
# The stand-in lists a native shard run's unit, as scripts/checkout-runs does but with a
# shorter instruction, and the heavy scope of its current shard while a second marker exists.
cat > "$tmp/runs" <<'EOF'
#!/usr/bin/env bash
[[ -f $CASES_BUSY_FILE ]] && grep -qxF -- "$1" "$CASES_BUSY_FILE" || exit 0
printf 'native-shards.cases.service\tsystemctl --user stop native-shards.cases.service ends it\n'
[[ ! -f $CASES_BUSY_FILE.shard ]] || printf 'run-cuba-heavy-cases.scope\tscripts/heavy --stop ends it\n'
EOF
chmod +x "$tmp/runs"
export CUBA_CHECKOUT_RUNS=$tmp/runs CUBA_SHELL_RECORDS=$tmp/records CASES_BUSY_FILE=$busy_file

# event EVENT CWD [COMMAND]: runs the hook on one event's payload from $session and, when set,
# its subagent $agent, for COMMAND (default `x`); sets out and rc.
session=cases-1 agent=''
event() {
  out=$(jq -n --arg e "$1" --arg cwd "$2" --arg s "$session" --arg a "$agent" --arg c "${3:-x}" \
    '{hook_event_name: $e, session_id: $s, tool_use_id: "toolu_cases", cwd: $cwd, tool_name: "Bash",
      tool_input: {command: $c}} + (if $a == "" then {} else {agent_id: $a} end)' |
    "$hook")
  rc=$?
}
fail() {
  printf 'FAIL %s: %s\n' "$1" "$2"
  [[ -z $out ]] || printf '  output: %s\n' "$out"
}
# expect NAME EVENT [TEXT...]: with no TEXT the hook stayed quiet; otherwise it reported in
# EVENT's shape, with each TEXT in the report.
expect() {
  local name=$1 after=$2
  shift 2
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

# fresh SETUP: committed worktrees, no baselines, a run newly reading the first, then SETUP.
fresh() {
  local checkout
  for checkout in "$wt" "$wt2"; do
    git_as_cases -C "$checkout" reset -q --hard "$base" && git_as_cases -C "$checkout" clean -qfdx ||
      return
  done
  rm -rf -- "${CUBA_SHELL_RECORDS:?}" && rm -f -- "$busy_file.shard" &&
    printf '%s\n' "$wt" > "$busy_file" && (cd -- "$wt" && eval "$1")
}
# step NAME EVENT CWD COMMAND [TEXT...]: runs the before event, COMMAND and the after EVENT;
# expects as `expect` does.
step() {
  local name=$1 after=$2 cwd=$3 command=$4
  shift 4
  total=$((total + 1))
  event PreToolUse "$cwd"
  if ((rc != 0)) || [[ -n $out ]]; then fail "$name" "before: want quiet, exit $rc"; return; fi
  (cd -- "$wt" && eval "$command")
  event "$after" "$cwd"
  expect "$name" "$after" "$@"
}
# check NAME EVENT CWD SETUP COMMAND [TEXT...]: one command, the first a fresh run sees.
check() {
  if ! fresh "$4"; then
    total=$((total + 1))
    fail "$1" "setup failed"
    return
  fi
  step "$1" "$2" "$3" "${@:5}"
}

reads="$wt changed, by this command or another, while native-shards.cases.service (systemctl --user stop native-shards.cases.service ends it) reads it."
first="Paths that differ from when the oldest of these runs was first seen:"
check "read-only command" PostToolUse "$repo" '' 'cat a.txt > /dev/null && git status -s'
check "tracked file edited" PostToolUse "$repo" '' 'printf "x\n" >> a.txt' "$reads" "$first a.txt." \
  'put the commit and paths back' 'Leave a change that is not yours to whoever made it.' \
  'A step that read a changed file meanwhile used the change.'
check "edit seen from the worktree" PostToolUse "$wt" '' 'printf "x\n" >> a.txt' "$reads" "$first a.txt."
check "tracked file deleted" PostToolUse "$repo" '' 'rm a.txt' "$first a.txt."
check "untracked file added" PostToolUse "$repo" '' 'printf n > new.txt' "$first new.txt."
check "ignored file added" PostToolUse "$repo" '' 'mkdir ignored && printf n > ignored/x'
check "dirty file changed again" PostToolUse "$repo" 'printf "y\n" >> b.txt' 'printf "z\n" >> b.txt' "$first b.txt."
check "dirty file left alone" PostToolUse "$repo" 'printf "y\n" >> b.txt' 'true'
check "dirty file put as committed" PostToolUse "$repo" 'printf "y\n" >> b.txt' 'git checkout -q -- b.txt' \
  "$first b.txt (as committed)." 'A path marked as committed differed already when the run was first seen'
check "commit moved" PostToolUse "$repo" '' 'git_as_cases commit -q --allow-empty -m moved' "Its commit moved from $base to"
check "many paths" PostToolUse "$repo" '' 'for i in $(seq 12); do printf x > "n$i.txt"; done' 'and 2 more.'
check "failed command" PostToolUseFailure "$repo" '' 'printf "x\n" >> a.txt; false' "$reads" "$first a.txt."
check "no run reads it" PostToolUse "$repo" 'rm -f -- "$busy_file"' 'printf "x\n" >> a.txt'
check "run ended during the command" PostToolUse "$repo" '' 'rm -f -- "$busy_file"; printf "x\n" >> a.txt'
check "two busy checkouts" PostToolUse "$repo" 'printf "%s\n" "$wt2" >> "$busy_file"' \
  'printf "x\n" >> a.txt; printf "x\n" >> "$wt2/b.txt"' "$reads" "$wt2 changed, by this command or another, while" "$first b.txt."

# One run across several commands: each is compared with the run's first sight of the
# checkout, and an agent is told again only when the state differs from what it was last told
# or returns after a put-back.
if fresh ''; then
  step "sequence: edit" PostToolUse "$repo" 'printf "x\n" >> a.txt' "$first a.txt."
  step "sequence: unrelated command" PostToolUse "$repo" 'git status -s > /dev/null'
  step "sequence: a second edit" PostToolUse "$repo" 'printf n > new.txt' "$first a.txt new.txt."
  # A shard's heavy scope joins the run; its first sight already has both changes.
  : > "$busy_file.shard"
  step "sequence: a shard begins" PostToolUse "$repo" 'git status -s > /dev/null'
  step "sequence: one put back" PostToolUse "$repo" 'git checkout -q -- a.txt' "$first new.txt."
  step "sequence: all put back" PostToolUse "$repo" 'rm new.txt'
  # A cancelled command fires no after event; the next command reports its change, once.
  total=$((total + 1))
  event PreToolUse "$repo"
  (cd -- "$wt" && printf "x\n" >> a.txt)
  expect "sequence: cancelled command" PreToolUse
  step "sequence: next command after it" PostToolUse "$repo" 'true' "$first a.txt."
  # A write by another tool or session, between commands.
  printf 'w\n' > "$wt/other.txt"
  step "sequence: write between commands" PostToolUse "$repo" 'true' "$first a.txt other.txt."
  step "sequence: reported once" PostToolUse "$repo" 'true'
  # Each other session, and each subagent, is told once too: a report reaches every agent.
  session=cases-2 step "sequence: another session is told" PostToolUse "$repo" 'true' "$first a.txt other.txt."
  session=cases-2 step "sequence: another session, once" PostToolUse "$repo" 'true'
  agent=sub-1 step "sequence: a subagent is told" PostToolUse "$repo" 'true' "$first a.txt other.txt."
  step "sequence: the first session, still once" PostToolUse "$repo" 'true'
  # Put back, then the same change made again: every agent is told anew.
  step "sequence: put back" PostToolUse "$repo" 'git checkout -q -- a.txt && rm other.txt'
  (cd -- "$wt" && printf "x\n" >> a.txt && printf 'w\n' > other.txt)
  session=cases-2 step "sequence: the same change again" PostToolUse "$repo" 'true' "$first a.txt other.txt."
else
  total=$((total + 1))
  fail "sequence" "setup failed"
fi

# before NAME CWD SETUP COMMAND [refused]: the before event for COMMAND, the first a fresh run
# sees, refuses it (naming the run, the remedy and the override) or stays quiet. These cases
# send the payload only: COMMAND never runs.
before() {
  total=$((total + 1))
  if ! fresh "$3"; then fail "$1" "setup failed"; return; fi
  event PreToolUse "$2" "$4"
  if [[ ${5:-} == refused ]]; then
    if ((rc == 0)) && jq -e --arg wt "$wt" '
      .hookSpecificOutput | select(.hookEventName == "PreToolUse" and .permissionDecision == "deny") |
      .permissionDecisionReason | contains("native-shards.cases.service reads \($wt), and") and
        contains("docs/agents/parallel-work.md") and contains("CUBA_EDIT_DURING_RUN=1")' \
      <<<"$out" > /dev/null 2>&1; then
      pass=$((pass + 1))
    else
      fail "$1" "want the command refused, exit $rc"
    fi
  else
    expect "$1" PreToolUse
  fi
}
ignored='mkdir -p ignored && printf i > ignored/x && printf j > ignored/y'
before "perl script" "$wt" '' 'perl ../edit.pl' refused
before "quoted perl script, then another command" "$wt" '' "perl '../edit.pl'; pwd" refused
before "in-place perl on a tracked file" "$wt" '' "perl -0pi -e 's/a/b/;' a.txt" refused
before "sed --in-place" "$wt" '' 'sed --in-place s/a/b/ a.txt' refused
before "sed -i naming the busy checkout" "$repo" '' "sed -i s/a/b/ '$wt/a.txt'" refused
before "sed -i on a sibling-relative path" "$wt2" '' 'sed -i s/a/b/ ../busy/a.txt' refused
before "cd into the busy checkout, then edit" "$repo" '' "cd '$wt' && sed -i s/a/b/ a.txt" refused
before "an allowed edit, then cargo fmt" "$wt" "$ignored" 'sed -i s/a/b/ ignored/x && cargo fmt --all' refused
before "cargo fmt, then cargo fmt --check" "$wt" '' 'cargo fmt --all && cargo fmt --all --check' refused
before "cargo fmt with --check in a comment" "$wt" '' 'cargo fmt --all # --check' refused
before "cargo fmt through scripts/heavy" "$wt" '' 'scripts/heavy cargo fmt --all' refused
before "patch from standard input" "$wt" '' 'patch < fix.diff' refused
before "git checkout put-back" "$wt" '' 'git checkout -q -- a.txt' refused
before "override printed, not assigned" "$wt" '' 'echo CUBA_EDIT_DURING_RUN=1; cargo fmt --all' refused
before "failed cd, then cargo fmt" "$wt" '' 'cd /dev/null; cargo fmt --all' refused
before "backgrounded cd, then cargo fmt" "$wt" '' 'cd .. & cargo fmt --all' refused
before "cd in a pipe, then cargo fmt" "$wt" '' 'cd /tmp | cat; cargo fmt --all' refused
before "dynamic operand beside an ignored file" "$wt" "$ignored" 'sed -i s/a/b/ ignored/x "$f"' refused
before "dynamic operand from an idle checkout" "$repo" '' 'sed -i s/a/b/ "$f"' refused
before "tracked glob from a sibling checkout" "$repo" '' 'sed -i s/a/b/ ../busy*/a.txt' refused
before "git apply --stat --apply" "$wt" '' 'git apply --stat --apply fix.patch' refused
before "continued line" "$wt" '' $'cargo \\\nfmt --all' refused
before "perl program without .pl" "$wt" '' 'perl ./edit' refused
before "perl reading a .pl file" "$wt" '' "perl -ne 'print' data.pl"
before "cargo run -- fmt" "$wt" '' 'cargo run -- fmt'
before "cargo test fmt" "$wt" '' 'cargo test fmt'
before "single-quoted variable in perl code" "$wt" "$ignored" "perl -0pi -e 's/\$ENV{OLD}/x/' ignored/x"
before "in-place perl on an ignored file" "$wt" "$ignored" "perl -0pi -e 's/a/b/' ignored/x"
before "sed -i on an ignored glob" "$wt" "$ignored" 'sed -i s/a/b/ ignored/*'
before "sed -i on a script elsewhere" "$wt" 'printf x > "$tmp/other.sh"' "sed -i s/a/b/ '$tmp/other.sh'"
before "sed -i in another checkout" "$wt2" '' 'sed -i s/a/b/ a.txt'
before "read-only sed" "$wt" '' 'sed -n 1p a.txt'
before "cargo fmt --check" "$wt" '' 'cargo fmt --all --check'
before "edit words printed" "$wt" '' "printf '%s\n' 'cargo fmt --all'"
before "git stash list" "$wt" '' 'git stash list'
before "git apply --check" "$wt" '' 'git apply --check fix.patch'
before "patch --dry-run" "$wt" '' 'patch --dry-run -i fix.patch'
before "put-back with the override" "$wt" '' 'CUBA_EDIT_DURING_RUN=1 git checkout -q -- a.txt'
before "edit with no run" "$wt" 'rm -f -- "$busy_file"' 'cargo fmt --all'

# When CUBA_SHELL_RECORDS and XDG_RUNTIME_DIR are unset, records fall back to TMPDIR
# before /tmp (Antigravity's sandbox mounts /tmp read-only and sets TMPDIR; #672 retro).
total=$((total + 1))
out=
if ! fresh ''; then
  fail "records fall back to TMPDIR when XDG_RUNTIME_DIR is unset" "setup failed"
else
  fallback_tmp=$tmp/fallback-tmp
  mkdir -p -- "$fallback_tmp"
  out=$(jq -n --arg cwd "$wt" \
    '{hook_event_name: "PreToolUse", session_id: "cases-tmp", tool_use_id: "toolu_tmp",
      cwd: $cwd, tool_name: "Bash", tool_input: {command: "x"}}' |
    env -u CUBA_SHELL_RECORDS -u XDG_RUNTIME_DIR TMPDIR="$fallback_tmp" "$hook" 2>&1)
  rc=$?
  if ((rc == 0)) && [[ -z $out && -d $fallback_tmp/cuba-shell-records && -n $(ls -A -- "$fallback_tmp/cuba-shell-records" 2> /dev/null) ]]; then
    pass=$((pass + 1))
  else
    fail "records fall back to TMPDIR when XDG_RUNTIME_DIR is unset" "want baseline under \$TMPDIR/cuba-shell-records, exit $rc"
  fi
fi

# The hook's systemd pre-check names the unit kinds scripts/checkout-runs lists.
total=$((total + 1))
runs_source=$here/../../scripts/checkout-runs
out=
if [[ $(grep -cE '^done < <\(active (scope|service) ' "$runs_source") == 3 ]] &&
  grep -qF "printf 'run-cuba-heavy-%s" "$runs_source" && grep -qF "active service 'cuba-check.*'" "$runs_source" &&
  grep -qF "active service 'native-shards.*'" "$runs_source" &&
  grep -qxF "run_units=('run-cuba-heavy-*' 'cuba-check.*' 'native-shards.*')" "$hook"; then
  pass=$((pass + 1))
else
  fail "unit kinds" "scripts/checkout-runs lists other unit kinds than the hook's run_units"
fi

# payload NAME JSON: a payload the hook cannot use, or one with no run, leaves it quiet with no
# record.
payload() {
  total=$((total + 1))
  rm -rf -- "${CUBA_SHELL_RECORDS:?}" "$busy_file"
  out=$(printf '%s' "$2" | "$hook")
  rc=$?
  if ((rc == 0)) && [[ -z $out && -z $(ls -A -- "$CUBA_SHELL_RECORDS" 2> /dev/null) ]]; then
    pass=$((pass + 1))
  else
    fail "$1" "want quiet and no record, exit $rc"
  fi
}
payload "not JSON" 'not json'
payload "another event" "$(jq -cn --arg cwd "$repo" '{hook_event_name: "Stop", cwd: $cwd}')"
payload "after with no record" "$(jq -cn --arg cwd "$repo" '{hook_event_name: "PostToolUse", cwd: $cwd}')"

echo "checkout-in-use-shell hook: $pass/$total cases as expected"
((pass == total))
