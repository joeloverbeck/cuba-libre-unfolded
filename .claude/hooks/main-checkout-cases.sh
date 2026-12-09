#!/usr/bin/env bash
# The cases of .claude/hooks/main-checkout.sh, run by scripts/check. A copy of the hook runs from
# a scratch repository with a linked worktree, so the scratch repository is its main checkout.
# Edits ask it about one path; shell commands run in the main checkout between its PreToolUse
# and PostToolUse (or PostToolUseFailure) calls.
# Usage: .claude/hooks/main-checkout-cases.sh
# The commands are literal and run with eval.
# shellcheck disable=SC2016
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT
repo=$tmp/repo wt=$tmp/repo/ignored/wt wt2=$tmp/wt2 other=$tmp/other hook=$tmp/repo/.claude/hooks/main-checkout.sh
# origin.git stands in for GitHub, and clone for another checkout that pushes to it.
origin=$tmp/origin.git clone=$tmp/clone
git_as_cases() { git -c user.name=cases -c user.email=cases@example.invalid "$@"; }
{
  git_as_cases init -q -b main "$repo" && mkdir -p "$repo/.claude/hooks" &&
    cp -- "$here/main-checkout.sh" "$hook" && printf 'ignored/\n' > "$repo/.gitignore" &&
    printf 'a\n' > "$repo/a.txt" && printf 'b\n' > "$repo/b.txt" &&
    printf '{}\n' > "$repo/n.ipynb" && git_as_cases -C "$repo" add -A &&
    git_as_cases -C "$repo" commit -q -m base && git init -q --bare -b main "$origin" &&
    git -C "$repo" remote add origin "$origin" && git -C "$repo" push -q -u origin main &&
    git clone -q "$origin" "$clone" &&
    git_as_cases -C "$repo" worktree add -q -b work "$wt" &&
    git_as_cases -C "$repo" worktree add -q -b work2 "$wt2" &&
    git_as_cases init -q -b main "$other" && printf 'o\n' > "$other/o.txt" &&
    git_as_cases -C "$other" add -A && git_as_cases -C "$other" commit -q -m base
} || { echo "main-checkout cases: scratch repository setup failed" >&2; exit 1; }
export CUBA_MAIN_RECORDS=$tmp/records

# call EVENT TOOL ID INPUT: runs the hook on one event's payload from the directory $cwd; sets
# out and rc.
cwd=/
call() {
  out=$(jq -n --arg e "$1" --arg t "$2" --arg id "$3" --argjson input "$4" --arg cwd "$cwd" \
    '{hook_event_name: $e, session_id: "cases", tool_use_id: $id, cwd: $cwd, tool_name: $t,
      tool_input: $input}' | "$hook")
  rc=$?
}
fail() {
  printf 'FAIL %s: %s\n' "$1" "$2"
  [[ -z $out ]] || printf '  output: %s\n' "$out"
}
quiet() {
  total=$((total + 1))
  if ((rc == 0)) && [[ -z $out ]]; then pass=$((pass + 1)); else fail "$1" "want quiet, exit $rc"; fi
}
# says NAME FILTER [TEXT...]: the hook answered in the shape FILTER selects, with each TEXT in
# what it said.
says() {
  local name=$1 filter=$2 text
  shift 2
  total=$((total + 1))
  if ((rc != 0)); then fail "$name" "exit $rc"; return; fi
  text=$(jq -er "$filter" <<<"$out" 2> /dev/null) || { fail "$name" "wrong shape"; return; }
  for want; do
    [[ $text == *"$want"* ]] || { fail "$name" "no '$want'"; return; }
  done
  pass=$((pass + 1))
}
deny='select(keys == ["hookSpecificOutput"] and .hookSpecificOutput.hookEventName == "PreToolUse"
  and .hookSpecificOutput.permissionDecision == "deny") | .hookSpecificOutput.permissionDecisionReason'
block='select(keys == ["decision", "reason"] and .decision == "block") | .reason'
context='select(keys == ["hookSpecificOutput"] and
  .hookSpecificOutput.hookEventName == "PostToolUseFailure") | .hookSpecificOutput.additionalContext'

# edit NAME TOOL PATH [TEXT...]: asks about an edit to PATH; with no TEXT it is allowed.
edit() {
  local name=$1 tool=$2 key=file_path
  [[ $tool != NotebookEdit ]] || key=notebook_path
  call PreToolUse "$tool" toolu_edit "$(jq -n --arg k "$key" --arg p "$3" '{($k): $p}')"
  shift 3
  if (($# == 0)); then quiet "$name"; else says "$name" "$deny" "$@"; fi
}
edit 'edit a tracked file of the main checkout' Edit "$repo/a.txt" \
  "$repo/a.txt is in the main checkout" 'local/worktrees/<branch>' 'docs/agents/parallel-work.md'
edit 'write a new file of the main checkout' Write "$repo/new/dir/c.txt" "$repo/new/dir/c.txt is in"
edit 'edit a notebook of the main checkout' NotebookEdit "$repo/n.ipynb" "$repo/n.ipynb is in"
edit 'edit an ignored path of the main checkout' Write "$repo/ignored/notes/x.md"
edit 'edit a file of a linked worktree' Edit "$wt/a.txt"
edit 'write a new file of a linked worktree' Write "$wt/new/c.txt"
edit 'edit a file of a linked worktree outside the main checkout' Edit "$wt2/a.txt"
edit 'edit a file of another repository' Edit "$other/o.txt"
edit 'edit a path outside any repository' Write "$tmp/loose.txt"
edit 'edit a path relative to a directory outside any repository' Edit a.txt
cwd=$repo
edit 'edit a path relative to the main checkout' Edit a.txt "$repo/a.txt is in"
cwd=$wt2
edit 'edit a path relative to a linked worktree' Edit a.txt
cwd=/

# shell NAME EVENT COMMAND [TEXT...]: runs COMMAND between the hook's calls before and after
# it; with no TEXT the hook stayed quiet after it.
n=0
shell() {
  local name=$1 after=$2 filter=$block
  [[ $after == PostToolUse ]] || filter=$context
  n=$((n + 1))
  call PreToolUse Bash "toolu_$n" '{"command": "x"}'
  [[ -z $out && $rc == 0 ]] || { total=$((total + 1)); fail "$name" "PreToolUse said something"; return; }
  (cd -- "$repo" && eval "$3") > /dev/null 2>&1
  call "$after" Bash "toolu_$n" '{"command": "x"}'
  shift 3
  if (($# == 0)); then quiet "$name"; else says "$name" "$filter" "$@"; fi
}
shell 'a command that changes nothing' PostToolUse 'git status'
shell 'a write to an ignored path' PostToolUse 'mkdir -p ignored && echo x > ignored/x'
shell 'a write in a linked worktree' PostToolUse 'echo x >> ignored/wt/a.txt'
shell 'a write to a tracked file' PostToolUse 'echo more >> a.txt' \
  "Paths of the main checkout $repo that differ from its commit newly or with new content, by this command or another: a.txt." \
  'local/worktrees/<branch>' 'tell the owner'
shell 'a command after the main checkout became dirty' PostToolUse 'git status'
shell 'the same path changed again' PostToolUse 'echo again >> a.txt' 'command or another: a.txt.'
shell 'a path put back' PostToolUse 'git checkout -- a.txt'
shell 'a failed command that left a new file' PostToolUseFailure 'echo c > c.txt; false' \
  'command or another: c.txt.'
shell 'a new file removed' PostToolUse 'rm c.txt'
shell 'a tracked file deleted' PostToolUse 'rm b.txt' 'command or another: b.txt.'
shell 'a deleted file put back' PostToolUse 'git checkout -- b.txt'
shell 'a switch away from main' PostToolUse 'git switch -q -c side' \
  "The main checkout $repo moved from main to side."
shell 'a switch back to main' PostToolUse 'git switch -q main'
shell 'a detached head' PostToolUse 'git switch -q --detach' "moved from main to detached "
shell 'main again' PostToolUse 'git switch -q main'
shell 'a commit on main' PostToolUse 'echo c >> a.txt && git_as_cases commit -q -am c' \
  "The main checkout's main moved to commit " ', which origin/main does not contain.'
shell 'main reset to origin/main' PostToolUse 'git reset -q --hard origin/main'
(cd -- "$clone" && echo p >> a.txt && git_as_cases commit -q -am p && git push -q origin main) \
  > /dev/null 2>&1 || echo "main-checkout cases: the push from another checkout failed" >&2
shell 'a pull of a commit pushed elsewhere' PostToolUse 'git -c pull.ff=only pull -q'
total=$((total + 1))
if [[ $(git -C "$repo" rev-parse HEAD) == "$(git -C "$clone" rev-parse HEAD)" ]]; then
  pass=$((pass + 1))
else
  out='' && fail 'the pull moved main' "main is not at the pushed commit"
fi
eleven='for i in $(seq 1 11); do echo "$i" > "f$i.txt"; done'
shell 'more than ten new paths' PostToolUse "$eleven" 'f1.txt f10.txt' ' and 1 more.'
rm -f -- "$repo"/f*.txt

# A PostToolUse with no record before it, a record that another command's finish leaves alone,
# and a payload the hook cannot use.
call PreToolUse Bash toolu_a '{"command": "x"}'
echo more >> "$repo/a.txt"
call PostToolUse Bash toolu_unseen '{"command": "x"}'
quiet 'a finish with no record before it'
call PostToolUse Bash toolu_a '{"command": "x"}'
says "another command's finish leaves the record" "$block" 'a.txt.'
git -C "$repo" checkout -q -- a.txt
out=$(printf 'not json' | "$hook")
rc=$?
quiet 'a payload that is not JSON'

printf 'main-checkout cases: %d/%d passed\n' "$pass" "$total"
((pass == total))
