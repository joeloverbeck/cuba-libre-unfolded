#!/usr/bin/env bash
# Antigravity PreToolUse adapter for .claude/hooks/heavy-cargo.sh.
# Translates Antigravity's run_command hook payload to Claude Code's Bash hook
# shape and maps a deny response back to Antigravity's {decision, reason} JSON.
set -euo pipefail

hook_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
target="$hook_dir/../../.claude/hooks/heavy-cargo.sh"
input=$(cat)

tool_name=$(jq -r '.toolCall.name // empty' <<<"$input" 2>/dev/null) || {
  printf '{"decision":"allow"}\n'
  exit 0
}
if [[ $tool_name != run_command ]]; then
  printf '{"decision":"allow"}\n'
  exit 0
fi

cmd=$(jq -r '.toolCall.args.CommandLine // empty' <<<"$input" 2>/dev/null) || {
  printf '{"decision":"allow"}\n'
  exit 0
}
if [[ -z $cmd ]]; then
  printf '{"decision":"allow"}\n'
  exit 0
fi

claude_input=$(jq -cn --arg c "$cmd" '{tool_input: {command: $c}}')
reply=$("$target" <<<"$claude_input") || {
  printf '{"decision":"allow"}\n'
  exit 0
}

if [[ -n $reply ]] && jq -e '.hookSpecificOutput.permissionDecision == "deny"' <<<"$reply" >/dev/null 2>&1; then
  reason=$(jq -r '.hookSpecificOutput.permissionDecisionReason // "Run Cargo through scripts/heavy."' <<<"$reply")
  jq -cn --arg reason "$reason" '{"decision":"deny","reason":$reason}'
else
  printf '{"decision":"allow"}\n'
fi
