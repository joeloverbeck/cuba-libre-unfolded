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
    mkdir -p "$repo/docs/sub" "$repo/docs-other" "$repo/art/atlas" "$repo/scripts" \
      "$repo/tools/src" "$repo/src" "$repo/foo.md" &&
    printf 'ignored/\n' > "$repo/.gitignore" &&
    printf 'a\n' > "$repo/a.txt" &&
    printf 'b\n' > "$repo/b.txt" &&
    printf 'readme\n' > "$repo/README.md" &&
    printf 'atlas\n' > "$repo/art/atlas/README.md" &&
    printf 'guide\n' > "$repo/docs/guide.md" &&
    printf 'other\n' > "$repo/docs-other/x.txt" &&
    printf 'fixtures\n' > "$repo/scripts/check-native-fixtures" &&
    printf 'base\n' > "$repo/scripts/check-pr-base" &&
    printf 'fn main() {}\n' > "$repo/tools/src/main.rs" &&
    printf 'pub fn f() {}\n' > "$repo/src/lib.rs" &&
    printf 'pub fn bar() {}\n' > "$repo/foo.md/bar.rs" &&
    git_as_cases -C "$repo" add -A &&
    git_as_cases -C "$repo" commit -q -m base &&
    git_as_cases -C "$repo" worktree add -q -b busy "$wt" &&
    git_as_cases -C "$repo" worktree add -q -b busy2 "$wt2"
} || { echo "checkout-in-use-shell cases: scratch repository setup failed" >&2; exit 1; }
base=$(git -C "$wt" rev-parse HEAD)
# The stand-in lists a native shard run's unit by default, as scripts/checkout-runs does
# but with a shorter instruction, plus optional companion units controlled by marker files.
cat > "$tmp/runs" <<'EOF'
#!/usr/bin/env bash
[[ -f $CASES_BUSY_FILE ]] && grep -qxF -- "$1" "$CASES_BUSY_FILE" || exit 0
if [[ ! -f $CASES_BUSY_FILE.no_shard ]]; then
  printf 'native-shards.cases.service\tscripts/heavy --stop ends it\n'
fi
[[ ! -f $CASES_BUSY_FILE.shard ]] || printf 'run-cuba-heavy-cases.scope\tscripts/heavy --stop ends it\n'
[[ ! -f $CASES_BUSY_FILE.shard2 ]] || printf 'run-cuba-heavy-cases-2.scope\tscripts/heavy --stop ends it\n'
[[ ! -f $CASES_BUSY_FILE.check ]] || printf 'cuba-check.cases.service\tscripts/detached --wait check.cases\n'
[[ ! -f $CASES_BUSY_FILE.unknown ]] || printf 'cuba-other.cases.service\tother unit\n'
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
  rm -rf -- "${CUBA_SHELL_RECORDS:?}" &&
    rm -f -- "$busy_file.shard" "$busy_file.shard2" "$busy_file.check" "$busy_file.no_shard" "$busy_file.unknown" &&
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

reads="$wt changed, by this command or another, while native-shards.cases.service (scripts/heavy --stop ends it) reads it."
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
        contains("docs/agents/parallel-work.md") and
        contains("`CUBA_EDIT_DURING_RUN=1 OLD=… NEW=… scripts/replace FILE COUNT`") and
        contains("use the Write tool for text in a here-document") and
        contains("`scripts/heavy --stop` from that checkout")' \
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
before "git options naming the busy checkout" "$repo" '' "git --git-dir='$repo/.git' --work-tree='$wt' checkout -q -- a.txt" refused
before "a git option that goes on after the busy checkout's name" "$repo" '' "git --git-dir='$wt/.git' checkout -q -- a.txt" refused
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
before "scripts/replace on a tracked file" "$wt" '' 'OLD=a NEW=b scripts/replace a.txt 1' refused
before "scripts/replace by absolute path" "$repo" '' "OLD=a NEW=b '$repo/scripts/replace' '$wt/a.txt' 1" refused
before "scripts/replace in a function" "$wt" '' $'r(){ OLD="$1" NEW="$2" scripts/replace "$3" 1; }\nr a b a.txt' refused
before "scripts/replace in a spaced function" "$wt" '' 'r() { OLD=a NEW=b scripts/replace a.txt 1; }; r' refused
before "scripts/replace in a here-document" "$wt" '' $'bash -euo pipefail <<\'RUN\'\nOLD=a NEW=b scripts/replace a.txt 1\nRUN' refused
before "scripts/replace on a dynamic file" "$repo" '' 'OLD=a NEW=b scripts/replace "$f" 1' refused
before "scripts/breakage" "$wt" '' 'OLD=a NEW=b scripts/breakage /tmp/receipt a.txt 1 -- true' refused
before "scripts/replace with a multi-line OLD" "$wt" '' $'OLD=\'a\nb\' NEW=c scripts/replace a.txt 1' refused
before "scripts/replace with a multi-line NEW" "$wt" '' $'OLD=a NEW="c\nd" scripts/replace a.txt 1' refused
before "multi-line texts in a here-document" "$wt" '' $'bash <<\'RUN\'\nOLD=\'a\nb\' NEW=c scripts/replace a.txt 1\nRUN' refused
before "scripts/breakage with a multi-line OLD" "$wt" '' $'OLD=\'a\nb\' NEW=c scripts/breakage /tmp/receipt a.txt 1 -- true' refused
before "scripts/breakage by absolute path" "$wt" '' "OLD=a NEW=b '$repo/scripts/breakage' /tmp/receipt a.txt 1 -- true" refused
before "scripts/breakage in an idle checkout, with a dynamic receipt" "$repo" '' 'OLD=a NEW=b scripts/breakage "$v/receipt" a.txt 1 -- true'
before "an edit named on a quoted line" "$wt" '' $'printf %s \'x\ncargo fmt --all\''
before "scripts/replace on an ignored file, with dynamic texts" "$wt" "$ignored" 'OLD="$old" NEW="$new" scripts/replace ignored/x 1 2>&1'
before "scripts/replace on a file elsewhere" "$wt" 'printf x > "$tmp/other.md"' "OLD=a.txt NEW=b scripts/replace '$tmp/other.md' 1"
before "scripts/replace on an absolute file elsewhere, after a cd" "$repo" 'printf x > "$tmp/other.md"' "cd '$wt' && OLD=a NEW=b scripts/replace '$tmp/other.md' 1"
before "scripts/replace on an absolute ignored file, after a cd" "$repo" "$ignored" "cd '$wt' && OLD=a NEW=b scripts/replace '$wt/ignored/x' 1"
before "scripts/replace on an absolute tracked file, after a cd" "$wt" '' "cd '$tmp' && OLD=a NEW=b scripts/replace '$wt/a.txt' 1" refused
before "scripts/replace on a relative file, after a cd into the busy checkout" "$repo" '' "cd '$wt' && OLD=a NEW=b scripts/replace a.txt 1" refused
before "scripts/replace on a dynamic absolute file, after a cd" "$repo" '' "cd '$wt' && OLD=a NEW=b scripts/replace \"$tmp/\$f\" 1" refused
before "sed -i on an absolute file elsewhere, after a cd" "$wt" 'printf x > "$tmp/other.md"' "cd '$tmp' && sed -i s/a/b/ '$tmp/other.md'" refused
before "the override exported" "$wt" '' 'export CUBA_EDIT_DURING_RUN=1; OLD=a NEW=b scripts/replace "$f" 1' refused
before "the override before bash" "$wt" '' $'CUBA_EDIT_DURING_RUN=1 bash <<\'RUN\'\nOLD=a NEW=b scripts/replace "$f" 1\nRUN' refused
before "the override in a here-document that bash reads" "$wt" '' $'bash <<\'RUN\'\nCUBA_EDIT_DURING_RUN=1 OLD=a NEW=b scripts/replace "$f" 1\nRUN'
before "scripts/replace with the override in a function" "$wt" '' 'r(){ CUBA_EDIT_DURING_RUN=1 OLD="$1" NEW="$2" scripts/replace "$3" 1; }'
before "scripts/replace without a file" "$wt" '' 'scripts/replace'
before "scripts/replace read, not run" "$wt" '' 'sed -n 1,9p scripts/replace'
# `replace-once FILE OLD NEW [FILE OLD NEW]...` edits each FILE; its texts are no paths.
before "replace-once on a tracked file" "$wt" '' 'replace-once a.txt a b' refused
before "replace-once by absolute path" "$repo" '' "'$tmp/bin/replace-once' '$wt/a.txt' a b" refused
before "replace-once with an empty NEW" "$wt" '' "replace-once a.txt a ''" refused
before "replace-once with multi-line texts in a here-document" "$wt" '' $'bash -euo pipefail <<\'RUN\'\nreplace-once a.txt \'a\nb\' "$new"\nRUN' refused
before "replace-once on a dynamic file" "$repo" '' 'replace-once "$f" a b' refused
before "replace-once with its words in a variable" "$repo" '' 'replace-once "${edits[@]}"' refused
before "replace-once with its last words in a variable" "$wt" "$ignored" 'replace-once ignored/x a b "${more[@]}"' refused
before "replace-once with a text that the split cuts in two" "$wt" "$ignored" 'replace-once ignored/x "$(printf %s "a b")" c a.txt a b' refused
before "replace-once on an ignored file, then a tracked one" "$wt" "$ignored" 'replace-once ignored/x a b a.txt a b' refused
before "replace-once on a relative file, after a cd into the busy checkout" "$repo" '' "cd '$wt' && replace-once a.txt a b" refused
before "replace-once on an absolute file elsewhere and a relative one, after a cd" "$repo" 'printf x > "$tmp/other.md"' "cd '$wt' && replace-once '$tmp/other.md' a b a.txt a b" refused
before "replace-once on ignored files, with dynamic texts" "$wt" "$ignored" 'replace-once ignored/x "$old" "$new" ignored/y a.txt b'
before "replace-once on an ignored file, with its output sent to a dynamic log" "$wt" "$ignored" 'replace-once ignored/x a b >"$log" 2>&1'
before "replace-once on an absolute file elsewhere, after a cd" "$repo" 'printf x > "$tmp/other.md"' "cd '$wt' && replace-once '$tmp/other.md' a b"
before "replace-once with the override" "$wt" '' 'CUBA_EDIT_DURING_RUN=1 replace-once a.txt a b'
before "replace-once without a whole edit" "$wt" '' 'replace-once a.txt a'
before "replace-once searched for, not run" "$wt" '' 'grep -n replace-once a.txt b.txt README.md'
before "another replace program" "$wt" '' 'replace a.txt 1'
before "perl reading a .pl file" "$wt" '' "perl -ne 'print' data.pl"
before "cargo run -- fmt" "$wt" '' 'cargo run -- fmt'
before "cargo test fmt" "$wt" '' 'cargo test fmt'
before "single-quoted variable in perl code" "$wt" "$ignored" "perl -0pi -e 's/\$ENV{OLD}/x/' ignored/x"
before "in-place perl on an ignored file" "$wt" "$ignored" "perl -0pi -e 's/a/b/' ignored/x"
before "sed -i on an ignored glob" "$wt" "$ignored" 'sed -i s/a/b/ ignored/*'
before "sed -i on a script elsewhere" "$wt" 'printf x > "$tmp/other.sh"' "sed -i s/a/b/ '$tmp/other.sh'"
before "sed -i in another checkout" "$wt2" '' 'sed -i s/a/b/ a.txt'
before "git -C on a checkout whose name starts with the busy one's" "$repo" '' "git -C '$wt2' checkout -q -- a.txt"
before "read-only sed" "$wt" '' 'sed -n 1p a.txt'
before "cargo fmt --check" "$wt" '' 'cargo fmt --all --check'
before "edit words printed" "$wt" '' "printf '%s\n' 'cargo fmt --all'"
before "git stash list" "$wt" '' 'git stash list'
before "git apply --check" "$wt" '' 'git apply --check fix.patch'
before "patch --dry-run" "$wt" '' 'patch --dry-run -i fix.patch'
before "put-back with the override" "$wt" '' 'CUBA_EDIT_DURING_RUN=1 git checkout -q -- a.txt'
before "edit with no run" "$wt" 'rm -f -- "$busy_file"' 'cargo fmt --all'

# stop NAME COMMAND [refused]: the before event for COMMAND in an idle checkout, while a check
# reads the first worktree and a shard run its sibling; a refusal says how to stop that run.
stop() {
  total=$((total + 1))
  if ! fresh ': > "$busy_file.check"'; then fail "$1" "setup failed"; return; fi
  event PreToolUse "$repo" "$2"
  if [[ ${3:-} != refused ]]; then
    expect "$1" PreToolUse
  elif ((rc == 0)) && jq -e --arg wt "$wt" '
    .hookSpecificOutput | select(.hookEventName == "PreToolUse" and .permissionDecision == "deny") |
    .permissionDecisionReason | contains("run `scripts/heavy --stop` from \($wt)") and
      contains("docs/agents/parallel-work.md") and (contains("shaped like an edit") | not)' \
    <<<"$out" > /dev/null 2>&1; then
    pass=$((pass + 1))
  else
    fail "$1" "want the stop refused, exit $rc"
  fi
}
stop "a check's service" 'systemctl --user stop cuba-check.cases.service' refused
stop "a check's service without its suffix" 'systemctl --user stop cuba-check.cases' refused
stop "a shard run's service" 'systemctl --user stop native-shards.cases.service' refused
stop "a stop after other commands" 'pwd; systemctl --user stop cuba-check.cases.service; pwd' refused
stop "a stop through a wrapper" 'timeout 20 systemctl --user stop cuba-check.cases.service' refused
stop "a kill" 'systemctl --user kill cuba-check.cases.service' refused
stop "every check by pattern" "systemctl --user stop 'cuba-check.*'" refused
stop "a check named by an expansion" 'systemctl --user stop "cuba-check.$id.service"' refused
stop "one check among other units" 'systemctl --user stop a.service cuba-check.cases.service' refused
stop "the heavy scope alone" 'systemctl --user stop run-cuba-heavy-cases-1.scope'
stop "another check's service" 'systemctl --user stop cuba-check.ended.service'
stop "a CI watcher" 'systemctl --user stop cuba-ci-731.cases.service'
stop "a check's status" 'systemctl --user status cuba-check.cases.service'
stop "a check's properties" 'systemctl --user show cuba-check.cases.service -p ActiveState'
stop "a stop only printed" "echo 'systemctl --user stop cuba-check.cases.service'"
stop "the documented stop" 'scripts/heavy --stop'

# Shard-only suite-input filtering (#673): after(), before(), unit classification, and drift.
shard_note='Changes outside scripts/native --inputs do not end a native shard run.'
check "shard-only: docs edit stays quiet" PostToolUse "$repo" '' 'printf "x\n" >> docs/guide.md'
check "shard-only: docs add stays quiet" PostToolUse "$repo" '' 'printf "n\n" > docs/new.md'
check "shard-only: docs delete stays quiet" PostToolUse "$repo" '' 'rm docs/guide.md'
check "shard-only: nested md edit stays quiet" PostToolUse "$repo" '' 'printf "x\n" >> art/atlas/README.md'
check "shard-only: check-native-fixtures edit stays quiet" PostToolUse "$repo" '' 'printf "x\n" >> scripts/check-native-fixtures'
check "shard-only: tools/src edit stays quiet" PostToolUse "$repo" '' 'printf "// x\n" >> tools/src/main.rs'
check "shard-only + 1 heavy scope: docs edit stays quiet" PostToolUse "$repo" ': > "$busy_file.shard"' 'printf "x\n" >> docs/guide.md'
check "shard-only failed command: docs edit stays quiet" PostToolUseFailure "$repo" '' 'printf "x\n" >> docs/guide.md; false'
check "shard-only failed command: hashed edit reports" PostToolUseFailure "$repo" '' 'printf "x\n" >> a.txt; false' "$reads" "$first a.txt." "$shard_note"
check "shard-only: prefix neighbor scripts/check-pr-base reports" PostToolUse "$repo" '' 'printf "x\n" >> scripts/check-pr-base' "$first scripts/check-pr-base." "$shard_note"
check "shard-only: prefix neighbor docs-other/x.txt reports" PostToolUse "$repo" '' 'printf "x\n" >> docs-other/x.txt' "$first docs-other/x.txt." "$shard_note"
check "shard-only: wildcard-named dir foo.md/bar.rs reports" PostToolUse "$repo" '' 'printf "// x\n" >> foo.md/bar.rs' "$first foo.md/bar.rs." "$shard_note"
check "shard-only: HEAD move from docs-only commit reports" PostToolUse "$repo" '' \
  'printf "x\n" >> docs/guide.md && git_as_cases add docs/guide.md && git_as_cases commit -q -m docs-only' \
  "Its commit moved from $base to" "ends without evidence" "$shard_note"

# Shard-only mixed edit: reports only the hashed path, omits excluded docs/guide.md.
total=$((total + 1))
if fresh ''; then
  event PreToolUse "$repo"
  (cd -- "$wt" && printf 'x\n' >> docs/guide.md && printf 'x\n' >> a.txt)
  event PostToolUse "$repo"
  if ((rc == 0)) && jq -e --arg f "$first a.txt." --arg n "$shard_note" '
    select(.decision == "block") | .reason |
    contains($f) and contains($n) and (contains("docs/guide.md") | not)' <<<"$out" > /dev/null 2>&1; then
    pass=$((pass + 1))
  else
    fail "shard-only: mixed edit omits excluded path" "want a.txt and note without docs/guide.md, exit $rc"
  fi
else
  fail "shard-only: mixed edit omits excluded path" "setup failed"
fi

# Shard-only sequence: excluded edit after hashed report does not re-report; reverting
# hashed path while excluded stays dirty clears reported state; mode switch to cuba-check
# reports the previously quiet excluded edit from the preserved baseline.
if fresh ''; then
  step "shard sequence: hashed edit reports" PostToolUse "$repo" 'printf "x\n" >> a.txt' "$first a.txt." "$shard_note"
  step "shard sequence: excluded edit does not re-report" PostToolUse "$repo" 'printf "x\n" >> docs/guide.md'
  step "shard sequence: reverting hashed clears reported while excluded stays dirty" PostToolUse "$repo" 'git checkout -q -- a.txt'
  step "shard sequence: hashed edit again reports anew" PostToolUse "$repo" 'printf "x\n" >> a.txt' "$first a.txt." "$shard_note"
  step "shard sequence: revert hashed again" PostToolUse "$repo" 'git checkout -q -- a.txt'
  # cuba-check joins while docs/guide.md is still dirty from earlier in the run.
  : > "$busy_file.check"
  step "shard sequence: cuba-check joining reports excluded edit" PostToolUse "$repo" 'true' "$first docs/guide.md." "ends without evidence"
else
  total=$((total + 1))
  fail "shard sequence" "setup failed"
fi

# Full-checkout modes: cuba-check alone (no shard disclaimer), cuba-check + shard,
# standalone heavy scope, shard + 2 heavy scopes, and shard + unknown unit.
total=$((total + 1))
if fresh ': > "$busy_file.no_shard" && : > "$busy_file.check"'; then
  event PreToolUse "$repo"
  (cd -- "$wt" && printf 'x\n' >> docs/guide.md)
  event PostToolUse "$repo"
  if ((rc == 0)) && jq -e --arg f "$first docs/guide.md." --arg n "$shard_note" '
    select(.decision == "block") | .reason |
    contains("cuba-check.cases.service") and contains($f) and contains("ends without evidence") and (contains($n) | not)' \
    <<<"$out" > /dev/null 2>&1; then
    pass=$((pass + 1))
  else
    fail "cuba-check alone: docs edit reports without shard note" "want full-checkout report without shard note, exit $rc"
  fi
else
  fail "cuba-check alone: docs edit reports without shard note" "setup failed"
fi
check "shard + cuba-check: docs edit reports" PostToolUse "$repo" ': > "$busy_file.check"' 'printf "x\n" >> docs/guide.md' "$first docs/guide.md." "ends without evidence"
check "standalone heavy scope: docs edit reports" PostToolUse "$repo" ': > "$busy_file.no_shard" && : > "$busy_file.shard"' 'printf "x\n" >> docs/guide.md' "$first docs/guide.md." "ends without evidence"
check "shard + 2 heavy scopes: docs edit reports" PostToolUse "$repo" ': > "$busy_file.shard" && : > "$busy_file.shard2"' 'printf "x\n" >> docs/guide.md' "$first docs/guide.md." "ends without evidence"
check "shard + unknown unit: docs edit reports" PostToolUse "$repo" ': > "$busy_file.unknown"' 'printf "x\n" >> docs/guide.md' "$first docs/guide.md." "ends without evidence"

# PreToolUse before() under shard-only vs full-checkout.
symlinks='ln -s ../a.txt docs/link.md && ln -s ../docs/guide.md src/link.txt && ln -s ../src/missing.rs docs/broken.md'
before "shard-only: sed -i on docs/guide.md allowed" "$wt" '' 'sed -i s/guide/g/ docs/guide.md'
before "shard-only: perl -i on scripts/check-native-fixtures allowed" "$wt" '' "perl -0pi -e 's/fixtures/f/' scripts/check-native-fixtures"
before "shard-only: sed -i on docs/*.md glob allowed" "$wt" '' 'sed -i s/guide/g/ docs/*.md'
before "shard-only + 1 heavy scope: sed -i on docs/guide.md allowed" "$wt" ': > "$busy_file.shard"' 'sed -i s/guide/g/ docs/guide.md'
before "shard-only: mixed sed -i (docs + hashed) refused" "$wt" '' 'sed -i s/a/b/ docs/guide.md a.txt' refused
before "shard-only: sed -i on prefix neighbor scripts/check-pr-base refused" "$wt" '' 'sed -i s/base/b/ scripts/check-pr-base' refused
before "shard-only: sed -i on wildcard-named dir foo.md/bar.rs refused" "$wt" '' 'sed -i s/bar/baz/ foo.md/bar.rs' refused
before "shard-only: sed -i traversal docs/../a.txt refused" "$wt" '' 'sed -i s/a/b/ docs/../a.txt' refused
before "shard-only: sed -i symlink docs/link.md -> a.txt refused" "$wt" "$symlinks" 'sed -i s/a/b/ docs/link.md' refused
before "shard-only: sed -i symlink src/link.txt -> docs/guide.md refused" "$wt" "$symlinks" 'sed -i s/guide/g/ src/link.txt' refused
before "shard-only: sed -i broken symlink docs/broken.md -> src/missing.rs refused" "$wt" "$symlinks" 'sed -i s/a/b/ docs/broken.md' refused
before "shard-only: sed -i cross-worktree symlink wt2/docs/cross.md -> wt/src/lib.rs refused" "$wt2" 'ln -s "$wt/src/lib.rs" "$wt2/docs/cross.md"' 'sed -i s/f/g/ docs/cross.md' refused
before "shard-only: cd then sed -i on docs/guide.md refused" "$wt" '' 'cd docs && sed -i s/guide/g/ guide.md' refused
before "shard-only: git checkout on docs/guide.md refused" "$wt" '' 'git checkout -q -- docs/guide.md' refused

# Full-checkout PreToolUse refusals on docs/guide.md (cuba-check alone, shard + cuba-check,
# standalone heavy scope, shard + 2 heavy scopes).
before_refused_with() {
  local name=$1 setup=$2 cmd=$3 want_unit=$4
  total=$((total + 1))
  if fresh "$setup"; then
    event PreToolUse "$wt" "$cmd"
    if ((rc == 0)) && jq -e --arg wt "$wt" --arg u "$want_unit" '
      .hookSpecificOutput | select(.hookEventName == "PreToolUse" and .permissionDecision == "deny") |
      .permissionDecisionReason | contains($u) and contains("reads \($wt), and") and
        contains("docs/agents/parallel-work.md") and contains("CUBA_EDIT_DURING_RUN=1")' \
      <<<"$out" > /dev/null 2>&1; then
      pass=$((pass + 1))
    else
      fail "$name" "want deny mentioning $want_unit, exit $rc"
    fi
  else
    fail "$name" "setup failed"
  fi
}
before_refused_with "cuba-check alone: sed -i on docs/guide.md refused" \
  ': > "$busy_file.no_shard" && : > "$busy_file.check"' 'sed -i s/guide/g/ docs/guide.md' 'cuba-check.cases.service'
before_refused_with "shard + cuba-check: sed -i on docs/guide.md refused" \
  ': > "$busy_file.check"' 'sed -i s/guide/g/ docs/guide.md' 'cuba-check.cases.service'
before_refused_with "standalone heavy scope: sed -i on docs/guide.md refused" \
  ': > "$busy_file.no_shard" && : > "$busy_file.shard"' 'sed -i s/guide/g/ docs/guide.md' 'run-cuba-heavy-cases.scope'
before_refused_with "shard + 2 heavy scopes: sed -i on docs/guide.md refused" \
  ': > "$busy_file.shard" && : > "$busy_file.shard2"' 'sed -i s/guide/g/ docs/guide.md' 'run-cuba-heavy-cases-2.scope'

# Drift check and differential Git pathspec oracle against scripts/native's among=(...).
native_source=$here/../../scripts/native
common_source=$here/checkout-in-use-common.sh
load_native_among() {
  local native_among
  native_among=$(awk '/^among=\(/ { in_among = 1 } in_among { print; if (/\)$/) exit }' "$native_source")
  [[ -n $native_among ]] || { echo "missing among=(...) in scripts/native"; return 1; }
  among=()
  eval "$native_among"
  # shellcheck source=checkout-in-use-common.sh
  source "$common_source"
}

total=$((total + 1))
out=
if [[ -f $common_source ]] && out=$(
  load_native_among || exit 1
  [[ ${#among[@]} -ge 2 && ${among[0]} == "." ]] || { echo "unexpected among[0]: ${among[0]:-}"; exit 1; }
  expected=()
  for item in "${among[@]:1}"; do
    if [[ $item != ':(exclude)'* ]]; then
      echo "non-exclude pathspec in scripts/native among: $item"
      exit 1
    fi
    expected+=("${item#':(exclude)'}")
  done
  diff -u --label scripts/native --label checkout-in-use-common.sh \
    <(printf '%s\n' "${expected[@]}") <(printf '%s\n' "${suite_input_exclusions[@]}")
); then
  pass=$((pass + 1))
else
  fail "suite input exclusions match scripts/native among" "suite_input_exclusions drifted from scripts/native"
fi

# Differential oracle: is_outside_suite_inputs agrees with Git's own pathspec evaluation
# of scripts/native's `among` on every tracked file in the scratch repository (including
# wildcard-named directories like foo.md/bar.rs, prefix neighbors, and nested *.md).
total=$((total + 1))
out=
if [[ -f $common_source ]] && out=$(
  load_native_among || exit 1
  git_hashed=$(git -C "$repo" ls-files -- "${among[@]}" | LC_ALL=C sort)
  hook_hashed=$(git -C "$repo" ls-files | while IFS= read -r rel; do
    is_outside_suite_inputs "$rel" || printf '%s\n' "$rel"
  done | LC_ALL=C sort)
  diff -u --label "git ls-files -- among" --label "is_outside_suite_inputs" \
    <(printf '%s\n' "$git_hashed") <(printf '%s\n' "$hook_hashed")
); then
  pass=$((pass + 1))
else
  fail "is_outside_suite_inputs matches Git pathspec oracle" "semantic mismatch vs git ls-files -- among"
fi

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
