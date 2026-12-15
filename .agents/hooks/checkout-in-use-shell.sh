#!/usr/bin/env bash
# Antigravity PreToolUse adapter for .claude/hooks/checkout-in-use-shell.sh.
# Translates Antigravity's run_command payload to Claude Code's Bash PreToolUse shape
# and maps a deny response back to Antigravity's {decision, reason} JSON.
set -euo pipefail

allow() {
  printf '{"decision":"allow"}\n'
  exit 0
}

hook_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
target="$hook_dir/../../.claude/hooks/checkout-in-use-shell.sh"
input=$(cat)

tool_name=$(jq -r '.toolCall.name // empty' <<<"$input" 2>/dev/null) || allow
[[ $tool_name == run_command ]] || allow

cmd=$(jq -r '.toolCall.args.CommandLine // empty' <<<"$input" 2>/dev/null) || allow
[[ -n $cmd ]] || allow
cwd=$(jq -r '.cwd // empty' <<<"$input" 2>/dev/null) || cwd=''
sid=$(jq -r '.conversationId // empty' <<<"$input" 2>/dev/null) || sid=''

claude_input=$(jq -cn \
  --arg cmd "$cmd" \
  --arg cwd "$cwd" \
  --arg sid "$sid" \
  '{hook_event_name: "PreToolUse", tool_name: "Bash", session_id: $sid, agent_id: "", cwd: $cwd, tool_input: {command: $cmd}}')
reply=$("$target" <<<"$claude_input") || allow

if [[ -n $reply ]] && jq -e '.hookSpecificOutput.permissionDecision == "deny"' <<<"$reply" >/dev/null 2>&1; then
  reason=$(jq -r '.hookSpecificOutput.permissionDecisionReason // "A run is reading this checkout; wait for it or stop it before editing."' <<<"$reply")
  jq -cn --arg reason "$reason" '{"decision":"deny","reason":$reason}'
else
  allow
fi
