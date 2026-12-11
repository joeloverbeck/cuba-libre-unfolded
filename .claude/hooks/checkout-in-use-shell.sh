#!/usr/bin/env bash
# PreToolUse, PostToolUse and PostToolUseFailure hook on Bash: reports a change to a checkout
# a run is reading (scripts/checkout-runs). checkout-in-use.sh refuses an Edit, Write or
# NotebookEdit beforehand, but what a shell command writes is known only after it runs.
# Beforehand, this refuses a command shaped like an edit (a perl script or in-place perl,
# sed -i, cargo fmt without --check, patch, or a git command that rewrites the working tree)
# whose working directory or text names a checkout a run reads: in the #563 delivery two perl
# edit scripts voided two full native suites. An in-place perl or sed whose file arguments are
# all git-ignored or elsewhere is allowed, and CUBA_EDIT_DURING_RUN=1 in the command allows
# any, such as a put-back.
# Before a command, this keeps a baseline of each such checkout for each run it has not seen
# yet: the commit and the content of each path that differs from it. After the command, or
# after it fails, it reports a checkout that differs from the baseline of its oldest run (a
# native shard run adds a heavy scope per shard), to each session and subagent, and again only
# when the state differs from the one it last reported to them or returns after a put-back,
# which clears those records. It cannot tell whose change it is: a change made otherwise, by a
# cancelled command or another tool or session, is reported after each one's next command, and
# a change put back goes unreported. In the #508 retrospective a perl edit voided a full native
# suite; putting the files back before the run's next check keeps the run from ending there. A
# command started in the background is compared when it starts.
# Cases: .claude/hooks/checkout-in-use-shell-cases.sh, run by scripts/check. There
# CUBA_CHECKOUT_RUNS replaces scripts/checkout-runs and skips the systemd pre-check, and
# CUBA_SHELL_RECORDS holds the baselines.
set -uo pipefail

input=$(cat)
mapfile -t field < <(jq -r '.hook_event_name // "", .cwd // "", .session_id // "", .agent_id // ""' \
  <<<"$input" 2> /dev/null)
event=${field[0]:-} cwd=${field[1]:-}
text=$(jq -r '.tool_input.command // ""' <<<"$input" 2> /dev/null) || text=''
# Who is told: the session, and the subagent within it.
who=$(printf '%s\t%s' "${field[2]:-}" "${field[3]:-}" | sha256sum | cut -c1-16)

hook_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
runs_script=${CUBA_CHECKOUT_RUNS:-$hook_root/scripts/checkout-runs}
records=${CUBA_SHELL_RECORDS:-${XDG_RUNTIME_DIR:-/tmp}/cuba-shell-records}
# The unit kinds scripts/checkout-runs lists; a case checks that they still match it.
run_units=('run-cuba-heavy-*' 'cuba-check.*' 'native-shards.*')

# Prints each checkout of this repository, or of the command's directory, that a run reads,
# then a tab and the units of those runs.
busy() {
  [[ -x $runs_script ]] || return 0
  if [[ -z ${CUBA_CHECKOUT_RUNS:-} ]]; then
    command -v systemctl > /dev/null || return 0
    [[ -n $(systemctl --user list-units --state=active --plain --no-legend "${run_units[@]}" \
      2> /dev/null) ]] || return 0
  fi
  local repo checkout units
  for repo in "$hook_root" "$cwd"; do
    [[ -n $repo && -d $repo ]] || continue
    git -C "$repo" worktree list --porcelain 2> /dev/null | sed -n 's/^worktree //p'
  done | sort -u | while IFS= read -r checkout; do
    units=$("$runs_script" "$checkout" 2> /dev/null | cut -f1 | paste -sd ' ')
    [[ -z $units ]] || printf '%s\t%s\n' "$checkout" "$units"
  done
}

# Prints a checkout's commit, then each path that differs from it with its content hash.
checkout_state() {
  local checkout=$1 entry path sum
  printf 'head %s\n' "$(git -C "$checkout" rev-parse --verify -q HEAD)"
  while IFS= read -r -d '' entry; do
    path=${entry:3}
    if [[ -f $checkout/$path ]]; then
      sum=$(sha256sum < "$checkout/$path")
      sum=${sum%% *}
    elif [[ -e $checkout/$path ]]; then
      sum=other
    else
      sum=gone
    fi
    printf 'path %s %s\n' "$sum" "$path"
  done < <(git -C "$checkout" --no-optional-locks status --porcelain=v1 -z \
    --untracked-files=all --no-renames 2> /dev/null)
}

# CHECKOUT UNITS: keeps a baseline for each run not seen before, then prints the key of the
# oldest run's baseline.
baseline_key() {
  local checkout=$1 unit key oldest='' now=''
  local -a units
  read -ra units <<<"$2"
  for unit in "${units[@]}"; do
    key=$(printf '%s\t%s' "$checkout" "$unit" | sha256sum | cut -c1-16)
    if [[ ! -f $records/base-$key ]]; then
      [[ -n $now ]] || now=$(checkout_state "$checkout")
      printf '%s\n' "$now" > "$records/base-$key.tmp" &&
        mv -- "$records/base-$key.tmp" "$records/base-$key"
    fi
    [[ -n $oldest && ! $records/base-$key -ot $records/base-$oldest ]] || oldest=$key
  done
  printf '%s\n' "$oldest"
}

# Whether the command is shaped like an edit; prints "inplace" for an in-place perl or sed,
# whose file arguments say where it writes, and "other" for the rest.
edit_shape() {
  local start='(^|[^[:alnum:]_./-])'
  local perl_inplace="${start}perl([[:space:]]|[[:space:]][^|;&]*[[:space:]])-[[:alnum:]]*i"
  local perl_script="${start}perl[[:space:]][^|;&]*\.pl([[:space:]]|$)"
  local sed_inplace="${start}sed([[:space:]]|[[:space:]][^|;&]*[[:space:]])-[[:alnum:]]*i"
  local fmt="${start}cargo[[:space:]]+(\+[^[:space:]]+[[:space:]]+)?fmt([[:space:]]|$)"
  local git_tree="${start}git[[:space:]]+(-C[[:space:]]+[^[:space:]]+[[:space:]]+)?"
  git_tree+='(checkout|switch|restore|reset|apply|am|merge|rebase|cherry-pick|revert|stash|pull)([[:space:]]|$)'
  local patch="${start}patch[[:space:]]+-"
  if [[ $text =~ $perl_script ]]; then
    echo other
  elif [[ $text =~ $perl_inplace || $text =~ $sed_inplace ]]; then
    echo inplace
  elif [[ $text =~ $fmt && ! $text =~ fmt[^\|\;\&]*--check ]] || [[ $text =~ $git_tree ]] ||
    [[ $text =~ $patch ]]; then
    echo other
  fi
}

# CHECKOUT: whether the command's existing file arguments all lie outside CHECKOUT's tracked
# files: git-ignored or elsewhere, with at least one such argument and no script among them.
writes_elsewhere() {
  local checkout=$1 word path seen=''
  local -a words
  read -ra words <<<"${text//$'\n'/ }"
  for word in "${words[@]}"; do
    word=${word//[\'\"]/}
    [[ $word == /* ]] && path=$word || path=$cwd/$word
    [[ -f $path ]] || continue
    [[ $path != *.pl && $path != *.sh && $path != *.py ]] || return 1
    path=$(realpath -- "$path")
    if [[ $path == "$checkout"/* ]] && ! git -C "$checkout" check-ignore -q -- "$path" 2> /dev/null; then
      return 1
    fi
    seen=yes
  done
  [[ -n $seen ]]
}

before() {
  [[ -d $records ]] || mkdir -m 700 -- "$records" || return
  # Baselines and reports of runs long ended.
  find "$records" -maxdepth 1 -type f -mmin +1440 -delete 2> /dev/null
  local checkout units shape here='' listing reason=''
  shape=$(edit_shape)
  [[ -z $shape || $text != *CUBA_EDIT_DURING_RUN=1* ]] || shape=''
  [[ -z $shape || -z $cwd ]] || here=$(git -C "$cwd" rev-parse --show-toplevel 2> /dev/null)
  while IFS=$'\t' read -r checkout units; do
    baseline_key "$checkout" "$units" > /dev/null
    [[ -n $shape ]] || continue
    [[ $checkout == "$here" || $text == *"$checkout"* ||
      ($checkout == "$hook_root"/* && $text == *"${checkout#"$hook_root"/}"*) ]] || continue
    [[ $shape == inplace ]] && writes_elsewhere "$checkout" && continue
    listing=$("$runs_script" "$checkout" 2> /dev/null |
      awk -F'\t' '{ printf "%s%s (%s)", (NR > 1 ? "; " : ""), $1, $2 }')
    reason+="${reason:+ }A run is reading $checkout: $listing."
  done < <(busy)
  [[ -n $reason ]] || return
  reason+=" This command looks like it edits files there, which would void the run. Wait for the run, or stop it first (docs/agents/parallel-work.md, \"Detached local checks\")."
  reason+=" For a command that writes only outside the checkout, or one that puts your change back before the run's next check, add CUBA_EDIT_DURING_RUN=1 to it."
  jq -n --arg r "$reason" \
    '{hookSpecificOutput: {hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: $r}}'
}

after() {
  [[ -d $records ]] || return
  local checkout units key base new base_head new_head paths listing report='' committed=''
  while IFS=$'\t' read -r checkout units; do
    key=$(baseline_key "$checkout" "$units")
    base=$(< "$records/base-$key")
    new=$(checkout_state "$checkout")
    if [[ $new == "$base" ]]; then
      rm -f -- "$records/reported-$key-"*
      continue
    fi
    # Reported to this session or subagent already, and unchanged since.
    [[ -f $records/reported-$key-$who && $(< "$records/reported-$key-$who") == "$new" ]] && continue
    printf '%s\n' "$new" > "$records/reported-$key-$who"
    base_head=$(sed -n 's/^head //p' <<<"$base")
    new_head=$(sed -n 's/^head //p' <<<"$new")
    # Each path that differs, marked when it now matches the commit; ten at most.
    paths=$(diff <(printf '%s\n' "$base") <(printf '%s\n' "$new") |
      sed -n 's/^[<>] path [^ ]* //p' | sort -u | NEW=$new awk '
        BEGIN {
          n = split(ENVIRON["NEW"], line, "\n")
          for (i = 1; i <= n; i++) if (sub(/^path [^ ]* /, "", line[i])) differs[line[i]] = 1
        }
        NR <= 10 { printf "%s%s%s", (NR > 1 ? " " : ""), $0, ($0 in differs ? "" : " (as committed)") }
        END { if (NR > 10) printf " and %d more", NR - 10 }')
    listing=$("$runs_script" "$checkout" 2> /dev/null |
      awk -F'\t' '{ printf "%s%s (%s)", (NR > 1 ? "; " : ""), $1, $2 }')
    report+="${report:+ }$checkout changed, by this command or another, while $listing reads it."
    [[ $base_head == "$new_head" ]] || report+=" Its commit moved from $base_head to $new_head."
    [[ -z $paths ]] || report+=" Paths that differ from when the oldest of these runs was first seen: $paths."
    [[ $paths != *"(as committed)"* ]] || committed=yes
  done < <(busy)
  [[ -n $report ]] || return
  report+=" A detached check or native shard run that finds its checkout changed at its next check ends without evidence."
  report+=" Before then, keep a copy of your change outside the checkout and put the commit and paths back, or stop the run (docs/agents/parallel-work.md, \"Detached local checks\"). Leave a change that is not yours to whoever made it."
  [[ -z $committed ]] ||
    report+=" A path marked as committed differed already when the run was first seen; a run that started from a clean checkout needs it as committed."
  report+=" A step that read a changed file meanwhile used the change."
  if [[ $event == PostToolUse ]]; then
    jq -n --arg r "$report" '{decision: "block", reason: $r}'
  else
    jq -n --arg r "$report" '{hookSpecificOutput: {hookEventName: "PostToolUseFailure", additionalContext: $r}}'
  fi
}

case $event in
  PreToolUse) before ;;
  PostToolUse | PostToolUseFailure) after ;;
esac
exit 0
