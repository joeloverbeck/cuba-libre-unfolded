#!/usr/bin/env bash
# Antigravity PreToolUse adapter for .claude/hooks/main-checkout.sh.
# Translates Antigravity's edit_file/write_file payload to Claude Code's Edit/Write
# PreToolUse shape and maps a deny response back to Antigravity's {decision, reason} JSON.
set -euo pipefail

allow() {
  printf '{"decision":"allow"}\n'
  exit 0
}

hook_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
target="$hook_dir/../../.claude/hooks/main-checkout.sh"
input=$(cat)

tool_name=$(jq -r '.toolCall.name // empty' <<<"$input" 2>/dev/null) || allow
case $tool_name in
  edit_file) claude_tool=Edit ;;
  write_file) claude_tool=Write ;;
  *) allow ;;
esac

path=$(jq -r '.toolCall.args.Path // empty' <<<"$input" 2>/dev/null) || allow
[[ -n $path ]] || allow
cwd=$(jq -r '.cwd // empty' <<<"$input" 2>/dev/null) || cwd=''

claude_input=$(jq -cn \
  --arg tool "$claude_tool" \
  --arg path "$path" \
  --arg cwd "$cwd" \
  '{hook_event_name: "PreToolUse", tool_name: $tool, cwd: $cwd, tool_input: {file_path: $path}}')
reply=$("$target" <<<"$claude_input") || allow

if [[ -n $reply ]] && jq -e '.hookSpecificOutput.permissionDecision == "deny"' <<<"$reply" >/dev/null 2>&1; then
  reason=$(jq -r '.hookSpecificOutput.permissionDecisionReason // "Edit tracked files only in a worktree under local/worktrees/<branch>."' <<<"$reply")
  jq -cn --arg reason "$reason" '{"decision":"deny","reason":$reason}'
else
  allow
fi
