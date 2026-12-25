#!/usr/bin/env bash
# PreToolUse, PostToolUse and PostToolUseFailure hook on Bash: reports a change to a checkout
# a run is reading (scripts/checkout-runs; docs/agents/parallel-work.md, "Detached local
# checks"). During a native shard run alone, PreToolUse allows explicit in-place edits
# outside scripts/native --inputs and PostToolUse/PostToolUseFailure compare only HEAD and
# hashed suite inputs. checkout-in-use.sh guards Edit, Write and NotebookEdit beforehand,
# while what a shell command writes is known only after it runs.
# Beforehand, it refuses a simple command shaped like an edit that reaches such a checkout
# (docs/agents/parallel-work.md, "Detached local checks", lists the shapes and exceptions): in
# the #563 delivery two perl edit scripts voided two full native suites.
# It also refuses `systemctl stop` or `kill` on the service of a check or shard run, which
# leaves the command running in its heavy scope, and names `scripts/heavy --stop` instead: three
# sessions stopped a service in three days, and a timed stop took 90 s (#559 retro). It misses a
# unit held whole in a variable, and a stop in an `if`, a loop, parentheses or `xargs`.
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

hook_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
hook_root=$(cd -- "$hook_dir/../.." && pwd)
# shellcheck source=checkout-in-use-common.sh
source "$hook_dir/checkout-in-use-common.sh"
runs_script=${CUBA_CHECKOUT_RUNS:-$hook_root/scripts/checkout-runs}
records=${CUBA_SHELL_RECORDS:-${XDG_RUNTIME_DIR:-${TMPDIR:-/tmp}}/cuba-shell-records}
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

# Filters checkout_state output to HEAD and paths hashed by scripts/native's `among`.
filter_suite_input_state() {
  local line rel
  while IFS= read -r line; do
    if [[ $line == 'head '* ]]; then
      printf '%s\n' "$line"
    elif [[ $line == 'path '* ]]; then
      rel=${line#path }
      rel=${rel#* }
      is_outside_suite_inputs "$rel" || printf '%s\n' "$line"
    fi
  done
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
# each word ended by the unit separator, with quotes, backslashes, line continuations and
# comments removed. A word with an unquoted or double-quoted expansion ($ or `) starts with
# the dynamic mark \x02, since its value is unknown here. A newline inside quotes prints as a
# space, so that a command stays on one line. A heuristic, not a shell parser.
simple_commands() {
  local s=$1 out='' word='' quote='' c i n=${#1} started='' dynamic=''
  for ((i = 0; i < n; i++)); do
    c=${s:i:1}
    if [[ $quote == "'" ]]; then
      case $c in
        "'") quote='' ;;
        $'\n') word+=' ' ;;
        *) word+=$c ;;
      esac
      continue
    fi
    if [[ $quote == '"' ]]; then
      case $c in
        '"') quote='' ;;
        '$' | '`') word+=$c dynamic=yes ;;
        $'\n') word+=' ' ;;
        '\')
          if ((i + 1 < n)); then
            i=$((i + 1))
            [[ ${s:i:1} == $'\n' ]] || word+=${s:i:1}
          fi
          ;;
        *) word+=$c ;;
      esac
      continue
    fi
    case $c in
      "'" | '"') quote=$c started=yes ;;
      '$' | '`') word+=$c started=yes dynamic=yes ;;
      '\')
        if ((i + 1 < n)); then
          i=$((i + 1))
          if [[ ${s:i:1} == $'\n' ]]; then
            [[ -z $started ]] || out+=${dynamic:+$'\x02'}$word$'\x1f' word='' started='' dynamic=''
          else
            word+=${s:i:1} started=yes
          fi
        fi
        ;;
      ' ' | $'\t') [[ -z $started ]] || out+=${dynamic:+$'\x02'}$word$'\x1f' word='' started='' dynamic='' ;;
      ';' | '&' | '|' | $'\n')
        [[ -z $started ]] || out+=${dynamic:+$'\x02'}$word$'\x1f' word='' started='' dynamic=''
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
  [[ -z $started ]] || out+=${dynamic:+$'\x02'}$word$'\x1f'
  [[ -z $out ]] || printf '%s\n' "$out"
}

# WORD...: the shape of one simple command, after its assignments and wrappers: "cd", "inplace"
# for an in-place perl or sed, "replace" and each FILE, after unit separators, for
# scripts/replace and replace-once, which edit those files alone,
# "here" for scripts/breakage, which edits only the checkout it runs in, "stop" for a systemctl
# with a word stop or kill, "edit" for another
# command that may rewrite files (a perl program file, cargo fmt without --check, patch, or
# git that may rewrite the working tree), or nothing. The opening `f(){`, `f() {` or `{` is
# skipped, so the first command of a function on that line counts.
# CUBA_EDIT_DURING_RUN=1 among the assignments makes it nothing.
command_shape() {
  local -a word=("${@#$'\x02'}") marked=("$@")
  local i=0 name files=
  while ((i < ${#word[@]})); do
    case ${word[i]} in
      CUBA_EDIT_DURING_RUN=1) return ;;
      [A-Za-z_]*=* | env | command | nohup | time | scripts/heavy | */scripts/heavy) ;;
      '{' | [A-Za-z_]*'(){' | [A-Za-z_]*'()') ;;
      timeout) i=$((i + 1)) ;;
      *) break ;;
    esac
    i=$((i + 1))
  done
  name=${word[i]:-}
  local -a rest=("${word[@]:i+1}")
  case $name in
    scripts/replace | */scripts/replace)
      [[ $# -le $((i + 1)) ]] || printf 'replace\x1f%s\n' "${marked[i+1]}"
      return
      ;;
    replace-once | */replace-once)
      # FILE OLD NEW groups, up to a redirection. A count that leaves a group short writes
      # nothing, unless a dynamic word holds more words or was split wrongly.
      for ((i++; i < $#; i += 3)); do
        [[ ! ${word[i]} =~ ^[0-9]*[\<\>] ]] || break
        if ((i + 2 < $#)); then
          files+=$'\x1f'${marked[i]}
        elif [[ ${marked[*]} == *$'\x02'* ]]; then
          files+=$'\x1f\x02'
        fi
      done
      [[ -z $files ]] || printf 'replace%s\n' "$files"
      return
      ;;
    scripts/breakage | */scripts/breakage)
      echo here
      return
      ;;
  esac
  case ${name##*/} in
    cd) echo cd ;;
    perl) perl_shape "${rest[@]}" ;;
    sed) printf '%s\n' "${rest[@]}" | grep -qE '^(-[nrsuzE]*i|--in-place)' && echo inplace ;;
    cargo) cargo_shape "${rest[@]}" ;;
    patch) printf '%s\n' "${rest[@]}" | grep -qxF -- --dry-run || echo edit ;;
    git) git_shape "${rest[@]}" ;;
    systemctl) printf '%s\n' "${rest[@]}" | grep -qxE 'stop|kill' && echo stop ;;
  esac
}

# The words after `perl`: "edit" for a program file (no -e or -E), else "inplace" for -i.
perl_shape() {
  local word code='' inplace=''
  for word in "$@"; do
    [[ $word == -* ]] || break
    [[ $word =~ ^-[0-9aclnpsw]*[eE] ]] && code=yes
    [[ $word =~ ^-[0-9aclnpsw]*i ]] && inplace=yes
  done
  if [[ -z $code && $# -gt 0 ]] && printf '%s\n' "$@" | grep -qv -- '^-'; then
    echo edit
  elif [[ -n $inplace ]]; then
    echo inplace
  fi
}

# The words after `cargo`: "edit" when its subcommand is fmt without --check.
cargo_shape() {
  local -a word=("$@")
  local i=0
  while ((i < ${#word[@]})) && [[ ${word[i]} == +* || ${word[i]} == -* ]]; do i=$((i + 1)); done
  [[ ${word[i]:-} == fmt ]] && ! printf '%s\n' "$@" | grep -qxF -- --check && echo edit
}

# The words after `git`: "edit" for a subcommand that may rewrite the working tree.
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
    apply)
      if ! printf '%s\n' "$@" | grep -qxE -- '--(check|stat|numstat|summary)' ||
        printf '%s\n' "$@" | grep -qxF -- --apply; then
        echo edit
      fi
      ;;
  esac
}

# DIR WORD: each path WORD names from DIR, globs expanded; WORD itself when nothing matches.
paths_of() {
  local dir=$1 word=$2 path found=''
  if [[ $word == *[*?[]* ]]; then
    while IFS= read -r path; do
      [[ $path == /* ]] || path=$dir/$path
      printf '%s\n' "$path"
      found=yes
    done < <(cd -- "$dir" 2> /dev/null && compgen -G "$word" 2> /dev/null)
  fi
  [[ -n $found ]] && return
  [[ $word == /* ]] && printf '%s\n' "$word" || printf '%s\n' "$dir/$word"
}

# CHECKOUT DIRS WORD...: whether a simple command reaches CHECKOUT: one of DIRS (a
# newline-separated list) lies in it, a word names a path in it, or a word is dynamic.
reaches() {
  local checkout=$1 dirs=$2 dir word path
  shift 2
  while IFS= read -r dir; do
    [[ $dir == "$checkout" || $dir == "$checkout"/* ]] && return 0
  done <<<"$dirs"
  for word in "$@"; do
    # busy2 and busy-probe are not in busy, so its name must end where it stands in the word.
    [[ $word == $'\x02'* || $word == *"$checkout" ||
      $word == *"$checkout"[!A-Za-z0-9._-]* ]] && return 0
    [[ $word == -* || $word == *=* ]] && continue
    while IFS= read -r dir; do
      while IFS= read -r path; do
        path=$(realpath -m -- "$path" 2> /dev/null) || continue
        [[ $path == "$checkout" || $path == "$checkout"/* ]] && return 0
      done < <(paths_of "$dir" "$word")
    done <<<"$dirs"
  done
  return 1
}

# CHECKOUT DIR SHARD_ONLY WORD...: whether an in-place edit run in DIR names files,
# globs expanded, none of them a guarded file of CHECKOUT (git-ignored, outside CHECKOUT,
# or when SHARD_ONLY=yes outside scripts/native's suite inputs), and no dynamic word.
edits_only_allowed_paths() {
  local checkout=$1 dir=$2 shard_only=$3 word path named='' checkout_real
  shift 3
  checkout_real=$(realpath -- "$checkout" 2> /dev/null) || checkout_real=$checkout
  for word in "$@"; do
    [[ $word != $'\x02'* ]] || return 1
    [[ $word == -* ]] && continue
    while IFS= read -r path; do
      [[ -f $path || -L $path ]] || continue
      path_allowed_in_checkout "$checkout_real" "$path" "$shard_only" || return 1
      named=yes
    done < <(paths_of "$dir" "$word")
  done
  [[ -n $named ]]
}

# CHECKOUT SHARD_ONLY: the first simple command of this Bash call shaped like an edit that
# reaches CHECKOUT. A cd adds its directory and keeps the earlier ones, since it may fail
# or run apart; an absolute FILE of scripts/replace or replace-once is the same file from each.
first_edit() {
  local checkout=$1 shard_only=$2 dirs=$cwd edit_dirs shape to line dir file
  local -a word operand
  while IFS= read -r line; do
    IFS=$'\x1f' read -ra word <<<"$line"
    shape=$(command_shape "${word[@]}")
    operand=("${word[@]}")
    edit_dirs=$dirs
    # These two write their FILEs alone, so only the words that stand in a FILE's place count.
    if [[ $shape == replace$'\x1f'* ]]; then
      IFS=$'\x1f' read -ra operand <<<"${shape#*$'\x1f'}"
      shape=inplace
      edit_dirs=$cwd
      for file in "${operand[@]}"; do
        [[ $file == /* ]] || edit_dirs=$dirs
      done
    elif [[ $shape == here ]]; then
      operand=()
    fi
    case $shape in
      '' | stop) ;;
      cd)
        to=${word[-1]#$'\x02'}
        [[ $to != cd ]] || to=$HOME
        while IFS= read -r dir; do
          [[ $to == /* ]] && dirs+=$'\n'$(realpath -m -- "$to") || dirs+=$'\n'$(realpath -m -- "$dir/$to")
        done <<<"$dirs"
        ;;
      *)
        reaches "$checkout" "$dirs" "${operand[@]}" || continue
        if [[ $shape == inplace && $edit_dirs != *$'\n'* ]] &&
          edits_only_allowed_paths "$checkout" "$edit_dirs" "$shard_only" "${operand[@]}"; then
          continue
        fi
        printf '%s\n' "${word[*]//$'\x02'/}"
        return
        ;;
    esac
  done < <(simple_commands "$command_text")
}

# UNIT...: the first simple command of this Bash call that stops one of these check or shard run
# services by systemctl, by its name, a pattern or a name that holds an expansion.
first_service_stop() {
  local line name unit
  local -a word
  [[ $command_text == *systemctl* ]] || return
  while IFS= read -r line; do
    IFS=$'\x1f' read -ra word <<<"$line"
    [[ $(command_shape "${word[@]}") == stop ]] || continue
    for name in "${word[@]}"; do
      for unit in "$@"; do
        [[ $unit == cuba-check.* || $unit == native-shards.* ]] || continue
        # shellcheck disable=SC2053 # systemctl reads the name as a pattern too
        if [[ $unit == $name || $unit == $name.service ||
          $name == $'\x02'*"${unit%%.*}."* ]]; then
          printf '%s\n' "${word[*]//$'\x02'/}"
          return
        fi
      done
    done
  done < <(simple_commands "$command_text")
}

before() {
  [[ -d $records ]] || mkdir -m 700 -- "$records" || return
  # Baselines and reports of runs long ended.
  find "$records" -maxdepth 1 -type f -mmin +1440 -delete 2> /dev/null
  local checkout units edit shard_only reason='' stopped stops=''
  local -a unit_arr
  while IFS=$'\t' read -r checkout units; do
    baseline_key "$checkout" "$units" > /dev/null
    [[ -n $command_text && -n $cwd ]] || continue
    read -ra unit_arr <<<"$units"
    shard_only=no
    if is_shard_only_units "${unit_arr[@]}"; then shard_only=yes; fi
    stopped=$(first_service_stop "${unit_arr[@]}")
    [[ -z $stopped ]] ||
      stops+="${stops:+ }\`${stopped:0:120}\` reaches only the service's own processes and leaves the command running in its heavy scope. To end the run, run \`scripts/heavy --stop\` from $checkout, and repeat it if it finds nothing running."
    edit=$(first_edit "$checkout" "$shard_only")
    [[ -n $edit ]] || continue
    reason+="${reason:+ }$units reads $checkout, and \`${edit:0:120}\` is shaped like an edit that may change it."
  done < <(busy)
  if [[ -n $reason ]]; then
    reason+=" A detached check or native shard run that finds its checkout changed at its next check ends without evidence."
    reason+=" Wait for the run, or stop it first with \`scripts/heavy --stop\` from that checkout; a command that writes only outside the checkout, or puts a change back before the run's next check, may run with the override written in front of that edit itself, as in \`CUBA_EDIT_DURING_RUN=1 OLD=… NEW=… scripts/replace FILE COUNT\`; exported or in front of \`bash\`, it does not count, and use the Write tool for text in a here-document (docs/agents/parallel-work.md, \"Detached local checks\")."
  fi
  [[ -z $stops ]] ||
    reason+="${reason:+ }$stops See docs/agents/parallel-work.md, \"Detached local checks\"."
  [[ -n $reason ]] || return
  jq -n --arg r "$reason" \
    '{hookSpecificOutput: {hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: $r}}'
}

after() {
  [[ -d $records ]] || return
  local checkout units key base new base_cmp new_cmp mode reported_state
  local base_head new_head paths listing report='' committed='' shard_reported=''
  local -a unit_arr
  while IFS=$'\t' read -r checkout units; do
    key=$(baseline_key "$checkout" "$units")
    base=$(< "$records/base-$key")
    new=$(checkout_state "$checkout")
    read -ra unit_arr <<<"$units"
    if is_shard_only_units "${unit_arr[@]}"; then
      mode=shard
      base_cmp=$(filter_suite_input_state <<<"$base")
      new_cmp=$(filter_suite_input_state <<<"$new")
    else
      mode=full
      base_cmp=$base
      new_cmp=$new
    fi
    if [[ $new_cmp == "$base_cmp" ]]; then
      rm -f -- "$records/reported-$key-"*
      continue
    fi
    reported_state="mode $mode"$'\n'"$new_cmp"
    # Reported to this session or subagent already, and unchanged since.
    [[ -f $records/reported-$key-$who && $(< "$records/reported-$key-$who") == "$reported_state" ]] && continue
    printf '%s\n' "$reported_state" > "$records/reported-$key-$who"
    base_head=$(sed -n 's/^head //p' <<<"$base_cmp")
    new_head=$(sed -n 's/^head //p' <<<"$new_cmp")
    # Each path that differs, marked when it now matches the commit; ten at most.
    paths=$(diff <(printf '%s\n' "$base_cmp") <(printf '%s\n' "$new_cmp") |
      sed -n 's/^[<>] path [^ ]* //p' | sort -u | NEW=$new_cmp awk '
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
    [[ $mode != shard ]] || shard_reported=yes
  done < <(busy)
  [[ -n $report ]] || return
  report+=" A detached check or native shard run that finds its checkout changed at its next check ends without evidence."
  [[ -z $shard_reported ]] || report+=" Changes outside scripts/native --inputs do not end a native shard run."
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
