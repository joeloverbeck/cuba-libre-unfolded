#!/usr/bin/env bash
# Antigravity PreToolUse adapter for .claude/hooks/checkout-in-use.sh.
# Translates Antigravity's edit_file/write_file payload to Claude Code's Edit/Write
# shape (resolving a relative Path against cwd) and maps deny back to Antigravity JSON.
set -euo pipefail

allow() {
  printf '{"decision":"allow"}\n'
  exit 0
}

hook_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
target="$hook_dir/../../.claude/hooks/checkout-in-use.sh"
input=$(cat)

tool_name=$(jq -r '.toolCall.name // empty' <<<"$input" 2>/dev/null) || allow
case $tool_name in
  edit_file|write_file) ;;
  *) allow ;;
esac

path=$(jq -r '.toolCall.args.Path // empty' <<<"$input" 2>/dev/null) || allow
[[ -n $path ]] || allow
cwd=$(jq -r '.cwd // empty' <<<"$input" 2>/dev/null) || cwd=''
if [[ $path != /* && $cwd == /* ]]; then
  path=$cwd/$path
fi

claude_input=$(jq -cn --arg path "$path" '{tool_input: {file_path: $path}}')
reply=$("$target" <<<"$claude_input") || allow

if [[ -n $reply ]] && jq -e '.hookSpecificOutput.permissionDecision == "deny"' <<<"$reply" >/dev/null 2>&1; then
  reason=$(jq -r '.hookSpecificOutput.permissionDecisionReason // "A run is reading this checkout; wait for it or stop it before editing."' <<<"$reply")
  jq -cn --arg reason "$reason" '{"decision":"deny","reason":$reason}'
else
  allow
fi
