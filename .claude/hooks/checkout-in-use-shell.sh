#!/usr/bin/env bash
# PreToolUse, PostToolUse and PostToolUseFailure hook on Bash: reports a shell command that
# changed a checkout a run is reading (scripts/checkout-runs). checkout-in-use.sh refuses an
# Edit, Write or NotebookEdit beforehand, but what a shell command writes is known only after
# it runs. So before each command this records the commit and the differing files of every
# checkout of the repository that a run reads, keeping the first such record of each run as
# its baseline. Afterwards it reports a command that changed a checkout a run still reads and
# left it different from the baseline of the oldest of those runs (a native shard run adds a
# heavy scope per shard). In the #508 retrospective a perl edit voided a full native suite;
# putting the files back before the run's next check keeps the run, and a command that does
# so goes unreported.
# A command started in the background is compared when it starts, not when it ends.
# Cases: .claude/hooks/checkout-in-use-shell-cases.sh, run by scripts/check. There
# CUBA_CHECKOUT_RUNS replaces scripts/checkout-runs and skips the systemd pre-check, and
# CUBA_SHELL_GUARD_DIR holds the records.
set -uo pipefail

mapfile -t field < <(jq -r '.hook_event_name // "", .tool_use_id // "", .cwd // ""' 2> /dev/null)
event=${field[0]:-} id=${field[1]:-} cwd=${field[2]:-}
[[ $id =~ ^[A-Za-z0-9_-]+$ ]] || exit 0

hook_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
runs_script=${CUBA_CHECKOUT_RUNS:-$hook_root/scripts/checkout-runs}
records=${CUBA_SHELL_GUARD_DIR:-${XDG_RUNTIME_DIR:-/tmp}/cuba-shell-guard}
record=$records/$id

# Prints each checkout of this repository, or of the command's directory, that a run reads,
# then a tab and the units of those runs.
busy() {
  [[ -x $runs_script ]] || return 0
  if [[ -z ${CUBA_CHECKOUT_RUNS:-} ]]; then
    command -v systemctl > /dev/null || return 0
    [[ -n $(systemctl --user list-units --state=active --plain --no-legend \
      'run-cuba-heavy-*' 'cuba-check.*' 'native-shards.*' 2> /dev/null) ]] || return 0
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
state() {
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

before() {
  [[ -d $records ]] || mkdir -m 700 -- "$records" || return
  # Records of commands that never finished (refused, cancelled or interrupted) and
  # baselines of runs long ended.
  find "$records" -maxdepth 1 -type f -mmin +1440 -delete 2> /dev/null
  local checkouts checkout units unit unit_list key oldest now
  checkouts=$(busy)
  [[ -n $checkouts ]] || return
  while IFS=$'\t' read -r checkout units; do
    now=$(state "$checkout")
    oldest=
    read -ra unit_list <<<"$units"
    for unit in "${unit_list[@]}"; do
      key=$(printf '%s\t%s' "$checkout" "$unit" | sha256sum | cut -c1-16)
      [[ -f $records/base-$key ]] ||
        { printf '%s\n' "$now" > "$records/base-$key.tmp" && mv -- "$records/base-$key.tmp" "$records/base-$key"; }
      [[ -n $oldest && ! $records/base-$key -ot $records/base-$oldest ]] || oldest=$key
    done
    printf 'checkout %s %s\n%s\n' "$oldest" "$checkout" "$now"
  done <<<"$checkouts" > "$record.tmp" && mv -- "$record.tmp" "$record"
}

after() {
  [[ -f $record ]] || return
  local recorded still key checkout old base new heads paths listing report=
  recorded=$(< "$record")
  rm -f -- "${record:?}"
  still=$(busy | cut -f1)
  while read -r key checkout; do
    grep -qxF -- "$checkout" <<<"$still" || continue
    old=$(C="checkout $key $checkout" awk '$0 == ENVIRON["C"] {on = 1; next} /^checkout / {on = 0} on' <<<"$recorded")
    new=$(state "$checkout")
    # Unchanged by this command, or put back as the run was first seen.
    [[ $old == "$new" ]] && continue
    base=$old
    [[ -f $records/base-$key ]] && base=$(< "$records/base-$key")
    [[ $base == "$new" ]] && continue
    heads=$(sed -n 's/^head //p' <<<"$base"; sed -n 's/^head //p' <<<"$new")
    paths=$(diff <(printf '%s\n' "$base") <(printf '%s\n' "$new") |
      sed -n 's/^[<>] path [^ ]* //p' | sort -u |
      awk 'NR <= 10 { printf "%s%s", (NR > 1 ? " " : ""), $0 } END { if (NR > 10) printf " and %d more", NR - 10 }')
    listing=$("$runs_script" "$checkout" 2> /dev/null |
      awk -F'\t' '{ printf "%s%s (%s)", (NR > 1 ? "; " : ""), $1, $2 }')
    report+="${report:+ }$checkout changed while $listing reads it."
    [[ $(head -n 1 <<<"$heads") == "$(tail -n 1 <<<"$heads")" ]] ||
      report+=" Its commit moved from $(head -n 1 <<<"$heads") to $(tail -n 1 <<<"$heads")."
    [[ -z $paths ]] || report+=" Paths that differ from when the oldest of these runs was first seen: $paths."
  done < <(sed -n 's/^checkout //p' <<<"$recorded")
  [[ -n $report ]] || return
  report+=" A detached check or native shard run that finds its checkout changed at its next check ends without evidence."
  report+=" Before then, keep a copy of the change outside the checkout and put the commit and paths back, or stop the run (docs/agents/parallel-work.md, \"Detached local checks\")."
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
