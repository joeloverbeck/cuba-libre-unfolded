#!/usr/bin/env bash
# Fixture cases for .claude/skills/code-review/scripts/launch-review, run by scripts/check
# (#671 retro). A fake systemd-run records its options and runs the service command in place,
# so no user systemd is needed.
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
tool="$here/launch-review"
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT
mkdir -p "$tmp/bin" "$tmp/work"
cat > "$tmp/bin/systemd-run" <<'SH'
#!/usr/bin/env bash
dir=
for arg; do
  case $arg in
    --working-directory=*) dir=${arg#--working-directory=} ;;
  esac
done
printf '%s\n' "$@" > "$FAKE_SYSTEMD_ARGS"
while [[ $1 == --* ]]; do shift; done
cd -- "$dir" && exec "$@"
SH
chmod +x "$tmp/bin/systemd-run"
export PATH="$tmp/bin:$PATH" FAKE_SYSTEMD_ARGS="$tmp/args"

ok() {
  total=$((total + 1))
  if eval "$2"; then
    pass=$((pass + 1))
  else
    printf 'launch-review case failed: %s\n' "$1" >&2
  fi
}

printf 'review this\n' > "$tmp/prompt"
"$tool" review-a "$tmp/work" "$tmp/prompt" "$tmp/a.log" "$tmp/a.exit" \
  bash -c 'printf "read: "; cat; pwd' > /dev/null 2>&1
ok 'a passing command records exit 0' '[[ $(cat "$tmp/a.exit") == 0 ]]'
ok 'the prompt is stdin and output goes to the log' \
  '[[ $(cat "$tmp/a.log") == "read: review this"$'"'"'\n'"'"'"$tmp/work" ]]'
ok 'the unit and worktree reach systemd-run' \
  'grep -qx -- --unit=review-a "$tmp/args" && grep -qx -- "--working-directory=$tmp/work" "$tmp/args"'
ok 'no temporary receipt is left' '[[ ! -e $tmp/a.exit.tmp ]]'

status=0
"$tool" review-b "$tmp/work" "$tmp/prompt" "$tmp/b.log" "$tmp/b.exit" \
  bash -c 'echo failing >&2; exit 3' > /dev/null 2>&1 || status=$?
ok 'a failing command records its status' '[[ $(cat "$tmp/b.exit") == 3 && $status == 3 ]]'
ok 'stderr goes to the log' '[[ $(cat "$tmp/b.log") == failing ]]'

status=0
"$tool" review-c "$tmp/work" "$tmp/prompt" "$tmp/c.log" 2> "$tmp/usage" || status=$?
ok 'missing arguments exit 2 with usage' '[[ $status == 2 ]] && grep -q "^usage: launch-review" "$tmp/usage"'

echo "launch-review cases: $pass/$total passed"
[[ $pass -eq $total ]]
