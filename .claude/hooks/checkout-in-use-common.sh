#!/usr/bin/env bash
# Shared unit classification and suite-input path matching for checkout-in-use.sh and
# checkout-in-use-shell.sh (docs/agents/parallel-work.md, "Detached local checks").
# Kept in step with `among` in scripts/native; checkout-in-use-shell-cases.sh checks parity.

suite_input_exclusions=(
  '*.md'
  'docs'
  'LICENSE'
  '.agents'
  '.claude'
  '.codex'
  '.github'
  '.githooks'
  '.mcp.json'
  'scripts/breakage'
  'scripts/check'
  'scripts/check-breakage'
  'scripts/check-glossary'
  'scripts/check-markdown-links'
  'scripts/check-native-fixtures'
  'scripts/check-replace'
  'scripts/check-rule-policies'
  'scripts/check-wait-ci'
  'scripts/detached-wait'
  'scripts/find-words'
  'scripts/find-words-cases.sh'
  'scripts/markdown-lines'
  'scripts/markdown-lines-cases.sh'
  'scripts/native-compare'
  'scripts/native-composition'
  'scripts/package-review-binaries'
  'scripts/rehearse-review'
  'scripts/replace'
  'scripts/rules-text'
  'scripts/seat-steps'
  'scripts/smoke-play'
  'scripts/usage'
  'scripts/usage-cases.sh'
  'tools/src'
)

# UNITS...: returns 0 when the active units for a checkout are a native shard run alone
# (at least one native-shards.*, no cuba-check.*, at most one run-cuba-heavy-* for the
# active shard, and no unknown unit kind).
is_shard_only_units() {
  local unit shards=0 heavy=0
  for unit in "$@"; do
    [[ -n $unit ]] || continue
    case $unit in
      native-shards.*) shards=$((shards + 1)) ;;
      run-cuba-heavy-*) heavy=$((heavy + 1)) ;;
      cuba-check.*) return 1 ;;
      *) return 1 ;;
    esac
  done
  ((shards >= 1 && heavy <= 1))
}

# REL_PATH: returns 0 when REL_PATH (relative to the checkout root) is excluded by
# scripts/native's `among` pathspec. Literal entries match the path or anything beneath it;
# wildcard entries (such as `*.md`) match the pattern alone without appending `/*`, as Git's
# pathspec does (`foo.md/bar.rs` stays hashed).
is_outside_suite_inputs() {
  local rel=$1 pat
  [[ -n $rel ]] || return 1
  for pat in "${suite_input_exclusions[@]}"; do
    if [[ $pat == *[*?[]* ]]; then
      # shellcheck disable=SC2053
      [[ $rel == $pat ]] && return 0
    elif [[ $rel == "$pat" || $rel == "$pat"/* ]]; then
      return 0
    fi
  done
  return 1
}

# CHECKOUT_REAL PATH SHARD_ONLY: returns 0 when PATH touches no guarded path of
# CHECKOUT_REAL (outside the checkout, git-ignored, or, when SHARD_ONLY=yes, outside
# scripts/native's suite inputs). Checks both the symlink entry and its resolved target
# so neither can target a guarded path of CHECKOUT_REAL.
path_allowed_in_checkout() {
  local checkout_real=$1 path=$2 shard_only=$3
  local phys entry_dir entry candidate rel
  phys=$(realpath -m -- "$path" 2> /dev/null) || return 1
  entry_dir=$(realpath -m -- "$(dirname -- "$path")" 2> /dev/null) || return 1
  entry="$entry_dir/$(basename -- "$path")"
  for candidate in "$phys" "$entry"; do
    [[ $candidate == "$checkout_real" ]] && return 1
    [[ $candidate == "$checkout_real"/* ]] || continue
    if git -C "$checkout_real" check-ignore -q -- "$candidate" 2> /dev/null; then
      continue
    fi
    if [[ $shard_only == yes ]]; then
      rel=${candidate#"$checkout_real"/}
      is_outside_suite_inputs "$rel" && continue
    fi
    return 1
  done
  return 0
}
