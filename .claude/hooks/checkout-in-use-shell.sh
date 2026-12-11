#!/usr/bin/env bash
# PreToolUse, PostToolUse and PostToolUseFailure hook on Bash: reports a change to a checkout
# a run is reading (scripts/checkout-runs). checkout-in-use.sh refuses an Edit, Write or
# NotebookEdit beforehand, but what a shell command writes is known only after it runs.
# Beforehand, it refuses a simple command shaped like an edit that reaches such a checkout
# (docs/agents/parallel-work.md, "Detached local checks", lists the shapes and exceptions): in
# the #563 delivery two perl edit scripts voided two full native suites.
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
command_text=$(jq -r '.tool_input.command // ""' <<<"$input" 2> /dev/null) || command_text=''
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

# Prints the command's simple commands, split at unquoted ; & | and newlines, one per line,
# each word ended by the unit separator, with quotes, backslashes and comments removed. A
# heuristic rather than a shell parser: expansions and redirections stay as written.
simple_commands() {
  local s=$1 out='' word='' quote='' c i n=${#1} started=''
  for ((i = 0; i < n; i++)); do
    c=${s:i:1}
    if [[ -n $quote ]]; then
      if [[ $c == "$quote" ]]; then
        quote=''
      elif [[ $quote == '"' && $c == '\' ]] && ((i + 1 < n)); then
        i=$((i + 1))
        word+=${s:i:1}
      else
        word+=$c
      fi
      continue
    fi
    case $c in
      "'" | '"') quote=$c started=yes ;;
      '\')
        if ((i + 1 < n)); then
          i=$((i + 1))
          word+=${s:i:1} started=yes
        fi
        ;;
      ' ' | $'\t') [[ -z $started ]] || out+=$word$'\x1f' word='' started='' ;;
      ';' | '&' | '|' | $'\n')
        [[ -z $started ]] || out+=$word$'\x1f' word='' started=''
        [[ -z $out ]] || printf '%s\n' "$out"
        out=''
        ;;
      '#')
        if [[ -z $started ]]; then
          while ((i + 1 < n)) && [[ ${s:i+1:1} != $'\n' ]]; do i=$((i + 1)); done
        else
          word+=$c
        fi
        ;;
      *) word+=$c started=yes ;;
    esac
  done
  [[ -z $started ]] || out+=$word$'\x1f'
  [[ -z $out ]] || printf '%s\n' "$out"
}

# WORD...: the shape of one simple command, after its assignments and wrappers: "cd", "inplace"
# for an in-place perl or sed, "edit" for another command that rewrites files (a perl script,
# cargo fmt without --check, patch, or git that rewrites the working tree), or nothing.
# CUBA_EDIT_DURING_RUN=1 among the assignments makes it nothing.
command_shape() {
  local -a word=("$@")
  local i=0 name rest
  while ((i < ${#word[@]})); do
    case ${word[i]} in
      CUBA_EDIT_DURING_RUN=1) return ;;
      [A-Za-z_]*=* | env | command | nohup | time | scripts/heavy | */scripts/heavy) ;;
      timeout) i=$((i + 1)) ;;
      *) break ;;
    esac
    i=$((i + 1))
  done
  name=${word[i]:-}
  rest=("${word[@]:i+1}")
  case ${name##*/} in
    cd) echo cd ;;
    perl)
      if printf '%s\n' "${rest[@]}" | grep -qE '\.pl$'; then
        echo edit
      elif printf '%s\n' "${rest[@]}" | grep -qE '^-[0-9aclnpsw]*i'; then
        echo inplace
      fi
      ;;
    sed) printf '%s\n' "${rest[@]}" | grep -qE '^(-[nrsuzE]*i|--in-place)' && echo inplace ;;
    cargo)
      printf '%s\n' "${rest[@]}" | grep -qxF fmt && ! printf '%s\n' "${rest[@]}" | grep -qxF -- --check &&
        echo edit
      ;;
    patch) printf '%s\n' "${rest[@]}" | grep -qxF -- --dry-run || echo edit ;;
    git) git_shape "${rest[@]}" ;;
  esac
}

# The words after `git`: "edit" for a subcommand that rewrites the working tree.
git_shape() {
  while [[ ${1:-} == -* ]]; do
    case $1 in -C | -c) shift ;; esac
    shift
  done
  local sub=${1:-}
  shift
  case $sub in
    checkout | switch | restore | reset | merge | rebase | cherry-pick | revert | pull | am) echo edit ;;
    stash) [[ ${1:-} == list || ${1:-} == show ]] || echo edit ;;
    apply) printf '%s\n' "$@" | grep -qxE -- '--(check|stat|numstat|summary)' || echo edit ;;
  esac
}

# CHECKOUT DIR WORD...: whether a simple command run in DIR reaches CHECKOUT: DIR lies in it,
# or a word names a path in it.
reaches() {
  local checkout=$1 dir=$2 word path
  shift 2
  [[ $dir == "$checkout" || $dir == "$checkout"/* ]] && return 0
  for word in "$@"; do
    [[ $word == *"$checkout"* ]] && return 0
    [[ $word == -* || $word == *=* ]] && continue
    [[ $word == /* ]] && path=$word || path=$dir/$word
    path=$(realpath -m -- "$path" 2> /dev/null) || continue
    [[ $path == "$checkout" || $path == "$checkout"/* ]] && return 0
  done
  return 1
}

# CHECKOUT DIR WORD...: whether an in-place perl or sed run in DIR names files, globs
# expanded, and none of them is a file of CHECKOUT that Git does not ignore.
edits_only_elsewhere() {
  local checkout=$1 dir=$2 word path named=''
  shift 2
  for word in "$@"; do
    [[ $word == -* ]] && continue
    while IFS= read -r path; do
      [[ $path == /* ]] || path=$dir/$path
      [[ -f $path ]] || continue
      path=$(realpath -- "$path")
      if [[ $path == "$checkout"/* ]] && ! git -C "$checkout" check-ignore -q -- "$path" 2> /dev/null; then
        return 1
      fi
      named=yes
    done < <(cd -- "$dir" 2> /dev/null && compgen -G "$word" 2> /dev/null)
  done
  [[ -n $named ]]
}

# CHECKOUT: the first simple command of this Bash call that would rewrite files of CHECKOUT,
# following each cd.
first_edit() {
  local checkout=$1 dir=$cwd line shape
  local -a word
  while IFS= read -r line; do
    IFS=$'\x1f' read -ra word <<<"$line"
    shape=$(command_shape "${word[@]}")
    case $shape in
      '') ;;
      cd)
        local to=${word[-1]}
        [[ ${word[-1]} != cd ]] || to=$HOME
        [[ $to == /* ]] || to=$dir/$to
        dir=$(realpath -m -- "$to")
        ;;
      *)
        reaches "$checkout" "$dir" "${word[@]}" || continue
        [[ $shape == inplace ]] && edits_only_elsewhere "$checkout" "$dir" "${word[@]}" && continue
        printf '%s\n' "${word[*]}"
        return
        ;;
    esac
  done < <(simple_commands "$command_text")
}

before() {
  [[ -d $records ]] || mkdir -m 700 -- "$records" || return
  # Baselines and reports of runs long ended.
  find "$records" -maxdepth 1 -type f -mmin +1440 -delete 2> /dev/null
  local checkout units edit reason=''
  while IFS=$'\t' read -r checkout units; do
    baseline_key "$checkout" "$units" > /dev/null
    [[ -n $command_text && -n $cwd ]] || continue
    edit=$(first_edit "$checkout")
    [[ -n $edit ]] || continue
    reason+="${reason:+ }$units reads $checkout, and \`${edit:0:120}\` would change it."
  done < <(busy)
  [[ -n $reason ]] || return
  reason+=" A detached check or native shard run that finds its checkout changed at its next check ends without evidence."
  reason+=" Wait for the run, or stop it first; a command that writes only outside the checkout, or puts a change back before the run's next check, may run with CUBA_EDIT_DURING_RUN=1 assigned before it (docs/agents/parallel-work.md, \"Detached local checks\")."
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
