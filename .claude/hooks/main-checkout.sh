#!/usr/bin/env bash
# PreToolUse hook on Edit, Write and NotebookEdit, and PreToolUse, PostToolUse and
# PostToolUseFailure hook on Bash: keeps this repository's main checkout on main and clean
# (docs/agents/parallel-work.md, "Checkouts"). It refuses an edit to a path of the main checkout
# that Git does not ignore, resolving a relative path from the payload's directory. What a shell
# command writes is known only after it runs: before the command it records the main checkout's
# branch, its commit and each path that differs from that commit, and after the command, or after
# it fails, it reports a switch away from main, a commit on main that origin/main lacks, and each
# path that differs newly or with new content. It cannot tell whose change it is, and a command
# started in the background is compared when it starts. In the #521 retrospective a triage
# session had left a glossary entry uncommitted in the main checkout, for a later session to find
# and carry through a pull request.
# Cases: .claude/hooks/main-checkout-cases.sh, run by scripts/check. There CUBA_MAIN_RECORDS
# holds the records.
set -uo pipefail
export LC_ALL=C

mapfile -t field < <(jq -r '.hook_event_name // "", .tool_name // "", .session_id // "",
  .tool_use_id // "", .tool_input.file_path // .tool_input.notebook_path // "", .cwd // ""' \
  2> /dev/null)
event=${field[0]:-} tool=${field[1]:-} path=${field[4]:-} cwd=${field[5]:-}

# The main checkout is the first worktree Git lists for the repository holding this hook.
hook_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)
main=$(git -C "$hook_root" worktree list --porcelain 2> /dev/null | sed -n '1s/^worktree //p')
[[ -n $main && -d $main ]] || exit 0
main=$(cd -- "$main" && pwd -P)
records=${CUBA_MAIN_RECORDS:-${XDG_RUNTIME_DIR:-/tmp}/cuba-main-checkout}
# One record for each shell command, from before it to after it.
record=$records/$(printf '%s\t%s' "${field[2]:-}" "${field[3]:-}" | sha256sum | cut -c1-16)
rule='The main checkout stays on main, and commits and changes to tracked files happen only in a worktree under local/worktrees/<branch> (docs/agents/parallel-work.md, "Checkouts").'

edit() {
  [[ $path == /* || -z $path || $cwd != /* ]] || path=$cwd/$path
  [[ $path == /* ]] || return 0
  local dir checkout
  dir=$(dirname -- "$path")
  while [[ ! -d $dir ]]; do dir=$(dirname -- "$dir"); done
  checkout=$(git -C "$dir" rev-parse --show-toplevel 2> /dev/null) || return 0
  [[ $(cd -- "$checkout" && pwd -P) == "$main" ]] || return 0
  git -C "$main" check-ignore -q -- "$path" 2> /dev/null && return 0
  jq -n --arg r "$path is in the main checkout. $rule Make the change in the worktree of the work it belongs to. Git-ignored paths, such as local/handoffs/, can change here." \
    '{hookSpecificOutput: {hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: $r}}'
}

# Prints the main checkout's branch and commit, then each path that differs from that commit
# with its content hash.
state() {
  local branch entry sum
  branch=$(git -C "$main" symbolic-ref -q --short HEAD) ||
    branch="detached $(git -C "$main" rev-parse --short HEAD 2> /dev/null)"
  printf 'branch %s\nhead %s\n' "$branch" "$(git -C "$main" rev-parse -q --verify HEAD)"
  while IFS= read -r -d '' entry; do
    if [[ -f $main/${entry:3} ]]; then
      sum=$(sha256sum < "$main/${entry:3}")
      sum=${sum%% *}
    elif [[ -e $main/${entry:3} ]]; then
      sum=other
    else
      sum=gone
    fi
    printf 'path %s %s\n' "$sum" "${entry:3}"
  done < <(git -C "$main" --no-optional-locks status --porcelain=v1 -z --untracked-files=all \
    --no-renames 2> /dev/null)
}

before() {
  [[ -d $records ]] || mkdir -m 700 -- "$records" || return
  # Records of commands that never finished, such as one a permission refusal stopped.
  find "$records" -maxdepth 1 -type f -mmin +1440 -delete 2> /dev/null
  state > "$record.tmp" && mv -- "$record.tmp" "$record"
}

after() {
  [[ -f $record ]] || return 0
  local base new old_branch branch old_head head paths report=''
  base=$(< "$record")
  rm -f -- "$record"
  new=$(state)
  [[ $new != "$base" ]] || return 0
  old_branch=$(sed -n 's/^branch //p' <<<"$base") branch=$(sed -n 's/^branch //p' <<<"$new")
  old_head=$(sed -n 's/^head //p' <<<"$base") head=$(sed -n 's/^head //p' <<<"$new")
  [[ $branch == main || $branch == "$old_branch" ]] ||
    report="The main checkout $main moved from $old_branch to $branch."
  # A pull or a reset to origin/main moves main within origin/main; a commit moves it beyond.
  if [[ $branch == main && $head != "$old_head" ]] &&
    ! git -C "$main" merge-base --is-ancestor "$head" refs/remotes/origin/main 2> /dev/null; then
    report+="${report:+ }The main checkout's main moved to commit ${head:0:7}, which origin/main does not contain."
  fi
  # Each path that differs newly or with new content; ten at most.
  paths=$(comm -13 <(grep '^path ' <<<"$base" | sort) <(grep '^path ' <<<"$new" | sort) |
    sed 's/^path [^ ]* //' | sort | awk '
      NR <= 10 { printf "%s%s", (NR > 1 ? " " : ""), $0 }
      END { if (NR > 10) printf " and %d more", NR - 10 }')
  [[ -z $paths ]] ||
    report+="${report:+ }Paths of the main checkout $main that differ from its commit newly or with new content, by this command or another: $paths."
  [[ -n $report ]] || return 0
  report+=" $rule If this command made the change, carry it to that worktree and put the main checkout back. Leave another session's change in place and tell the owner."
  if [[ $event == PostToolUse ]]; then
    jq -n --arg r "$report" '{decision: "block", reason: $r}'
  else
    jq -n --arg r "$report" '{hookSpecificOutput: {hookEventName: "PostToolUseFailure", additionalContext: $r}}'
  fi
}

case $event:$tool in
  PreToolUse:Bash) before ;;
  PostToolUse:Bash | PostToolUseFailure:Bash) after ;;
  PreToolUse:Edit | PreToolUse:Write | PreToolUse:NotebookEdit) edit ;;
esac
exit 0
