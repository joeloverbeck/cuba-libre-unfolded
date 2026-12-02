#!/usr/bin/env bash
# PreToolUse hook on Bash: a Cargo build, check, test or run goes through
# scripts/heavy, which takes the shared build lock, opens a memory scope and sets
# the worktree's private target (docs/agents/parallel-work.md, "Builds"). In #378's
# retrospective a bare `cargo run` reached the shared target unchecked.
# Heredoc bodies and single-quoted text are arguments, not commands, so they are
# dropped before matching; the line opening a heredoc is kept.
cmd=$(jq -r '.tool_input.command // ""' | awk '
  body { line = $0; sub(/^\t+/, "", line); if (line == term) body = 0; next }
  { print }
  match($0, /<<-?[[:space:]]*["'\'']?[A-Za-z_][A-Za-z0-9_]*/) {
    term = substr($0, RSTART, RLENGTH); sub(/^<<-?[[:space:]]*["'\'']?/, "", term); body = 1
  }')
# Each simple command's first word, after assignments and wrappers that run their
# argument (`timeout 600 cargo test`), is the command it runs.
bare=$(printf '%s\n' "$cmd" | sed "s/'[^']*'//g" | awk '
  BEGIN { split("command env exec nice nohup time", r, " "); for (i in r) wrapper[r[i]] = 1
          split("bench build check clippy doc run rustc test", h, " "); for (i in h) heavy[h[i]] = 1 }
  { n = split($0, segs, /;|&&|\|\||\||&|\$\(|`|[(){}]/)
    for (i = 1; i <= n; i++) {
      w = split(segs[i], words, /[[:space:]]+/)
      for (j = 1; j <= w; j++) {
        word = words[j]
        if (word == "" || word ~ /^[A-Za-z_][A-Za-z0-9_]*=/ || word in wrapper) continue
        if (word == "timeout") { while (j < w && words[j + 1] ~ /^(-|[0-9])/) j++; continue }
        break
      }
      if (j > w) continue
      sub(/.*\//, "", word)
      if (word != "cargo") continue
      for (k = j + 1; k <= w && words[k] ~ /^[+-]/; k++) ;
      if (words[k] in heavy) { s = segs[i]; sub(/^[[:space:]]+/, "", s); print s; exit }
    } }')
[ -n "$bare" ] || exit 0
jq -n --arg r "Run Cargo through scripts/heavy from the checkout it is for, for example \`scripts/heavy cargo test --locked --test integration seat_brief::\`. It takes the shared build lock, opens a memory scope and sets the worktree's private target (docs/agents/parallel-work.md, \"Builds\"). Refused: ${bare}" \
  '{hookSpecificOutput: {hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: $r}}'
exit 0
