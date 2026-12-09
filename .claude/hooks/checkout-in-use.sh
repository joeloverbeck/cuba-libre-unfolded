#!/usr/bin/env bash
# PreToolUse hook on Edit, Write and NotebookEdit: refuses a change to a file of a checkout
# that a run is reading (scripts/checkout-runs: a scripts/heavy command running or waiting
# for the lock, a detached check or a native shard run). The run would end without
# evidence: in the #507 retrospective an edit voided a complete one-worker native suite
# and a baseline. Git-ignored paths, such as local/handoffs/, are allowed.
set -uo pipefail

path=$(jq -r '.tool_input.file_path // .tool_input.notebook_path // empty' 2> /dev/null) || exit 0
[[ $path == /* ]] || exit 0
dir=$(dirname -- "$path")
while [[ ! -d $dir ]]; do dir=$(dirname -- "$dir"); done
checkout=$(git -C "$dir" rev-parse --show-toplevel 2> /dev/null) || exit 0
git -C "$checkout" check-ignore -q -- "$path" 2> /dev/null && exit 0

runs_script="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)/scripts/checkout-runs"
[[ -x $runs_script ]] || exit 0
runs=$("$runs_script" "$checkout" 2> /dev/null) || exit 0
[[ -n $runs ]] || exit 0

listing=$(awk -F'\t' '{ printf "%s%s (%s)", (NR > 1 ? "; " : ""), $1, $2 }' <<<"$runs")
jq -n --arg r "A run is reading $checkout, and a change to $path would void it: $listing. Wait for it, or stop it before editing (docs/agents/parallel-work.md, \"Detached local checks\")." \
  '{hookSpecificOutput: {hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: $r}}'
