#!/usr/bin/env bash
# PreToolUse hook on Bash: Cargo builds go through scripts/heavy, which takes the
# shared build lock, opens a memory scope and sets the worktree's private target
# (docs/agents/parallel-work.md, "Builds"). In #378's retrospective a bare
# `cargo run` reached the shared target unchecked.
#
# The contract: outside single-quoted text and heredoc bodies, every `cargo` word
# whose subcommand can build (anything not in `reads` below, aliases included) is
# directly preceded by scripts/heavy (assignments may sit between). Double quotes
# are read through, so `bash -c "cargo test"` is refused, and so is a double-quoted
# mention of one: put such text in single quotes or a body file. After changing
# this hook, run .claude/hooks/heavy-cargo-cases.sh .claude/hooks/heavy-cargo.sh.
cmd=$(jq -r '.tool_input.command // ""' | awk '
  body { line = $0; sub(/^\t+/, "", line); if (line == term) body = 0; next }
  { print }
  match($0, /(^|[^<[:alnum:]])<<-?[[:space:]]*["'\'']?[A-Za-z_][A-Za-z0-9_]*/) {
    term = substr($0, RSTART, RLENGTH); sub(/^[^<]*<<-?[[:space:]]*["'\'']?/, "", term); body = 1
  }')
refused=$(printf '%s\n' "$cmd" | sed "s/'[^']*'//g" | awk '
  BEGIN {
    split("fmt update metadata tree version help search locate-project pkgid generate-lockfile fetch verify-project", r, " ")
    for (i in r) reads[r[i]] = 1
    split("-C --manifest-path --config --color -Z --explain", v, " ")
    for (i in v) valued[v[i]] = 1
  }
  { text = text " " $0 }
  END {
    gsub(/\\[[:space:]]/, " ", text); gsub(/"/, " ", text)
    gsub(/[;&|(){}<>`$!]/, " ", text)
    n = split(text, w, /[[:space:]]+/)
    for (i = 1; i <= n; i++) {
      word = w[i]; sub(/.*\//, "", word)
      if (word != "cargo") continue
      j = i - 1
      while (j > 0 && w[j] ~ /^[A-Za-z_][A-Za-z0-9_]*=/) j--
      if (j > 0 && w[j] ~ /(^|\/)heavy$/) continue
      k = i + 1; info = 0
      while (k <= n && w[k] ~ /^[+-]/) {
        if (w[k] ~ /^(-V|--version|-h|--help|--list|--explain)$/) info = 1
        if (w[k] in valued) k++
        k++
      }
      if (info || k > n || w[k] in reads) continue
      print "cargo " w[k]; exit
    }
  }')
[ -n "$refused" ] || exit 0
jq -n --arg r "Run Cargo through scripts/heavy from the checkout it is for, for example \`scripts/heavy cargo test --locked --test integration seat_brief::\`. It takes the shared build lock, opens a memory scope and sets the worktree's private target (docs/agents/parallel-work.md, \"Builds\"). Refused: ${refused}. Text that only mentions a Cargo build goes in single quotes or a body file." \
  '{hookSpecificOutput: {hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: $r}}'
exit 0
