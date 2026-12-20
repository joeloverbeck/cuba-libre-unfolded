#!/usr/bin/env bash
# PreToolUse hook on Edit, Write and NotebookEdit: refuses a change to a guarded file of a
# checkout that a run is reading (scripts/checkout-runs; docs/agents/parallel-work.md,
# "Detached local checks"). Git-ignored paths are allowed; during a native shard run alone,
# paths outside scripts/native --inputs are also allowed.
# Cases: .claude/hooks/checkout-in-use-cases.sh, run by scripts/check.
set -uo pipefail

hook_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=checkout-in-use-common.sh
source "$hook_dir/checkout-in-use-common.sh"

path=$(jq -r '.tool_input.file_path // .tool_input.notebook_path // empty' 2> /dev/null) || exit 0
[[ $path == /* ]] || exit 0
dir=$(dirname -- "$path")
while [[ ! -d $dir ]]; do dir=$(dirname -- "$dir"); done
checkout=$(git -C "$dir" rev-parse --show-toplevel 2> /dev/null) || exit 0

runs_script=${CUBA_CHECKOUT_RUNS:-$(cd -- "$hook_dir/../.." && pwd)/scripts/checkout-runs}
[[ -x $runs_script ]] || exit 0
runs=$("$runs_script" "$checkout" 2> /dev/null) || exit 0
[[ -n $runs ]] || exit 0

mapfile -t units < <(cut -f1 <<<"$runs")
shard_only=no
if is_shard_only_units "${units[@]}"; then
  shard_only=yes
fi
checkout_real=$(realpath -- "$checkout" 2> /dev/null) || checkout_real=$checkout
path_allowed_in_checkout "$checkout_real" "$path" "$shard_only" && exit 0

listing=$(awk -F'\t' '{ printf "%s%s (%s)", (NR > 1 ? "; " : ""), $1, $2 }' <<<"$runs")
jq -n --arg r "A run is reading $checkout, and a change to $path would void it: $listing. Wait for it, or stop it before editing (docs/agents/parallel-work.md, \"Detached local checks\")." \
  '{hookSpecificOutput: {hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: $r}}'
