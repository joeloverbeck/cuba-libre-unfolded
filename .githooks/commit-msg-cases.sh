#!/usr/bin/env bash
# Fixture cases for .githooks/commit-msg, run by scripts/check (#604 retro).
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
hook="$here/commit-msg"
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT

repo=$tmp/repo
git_as_cases() { git -c user.name=cases -c user.email=cases@example.invalid "$@"; }
{
  git_as_cases init -q -b main "$repo" &&
    printf 'a\n' > "$repo/a.txt" &&
    git_as_cases -C "$repo" add a.txt &&
    git_as_cases -C "$repo" commit -q -m 'base'
} || { echo "commit-msg hook cases: scratch repository setup failed" >&2; exit 1; }

fail() {
  printf 'FAIL %s: %s\n' "$1" "$2"
  [[ -z ${out:-} ]] || printf '  output: %s\n' "$out"
}

expect_hook() {
  local name=$1 want_rc=$2 msg=$3 want_err=${4:-}
  local msg_file=$tmp/msg.txt rc=0
  total=$((total + 1))
  printf '%b' "$msg" > "$msg_file"
  # Git sets GIT_EDITOR=: for the hook when no editor opens, as with -m and -F.
  out=$(cd "$repo" && GIT_EDITOR=${editor:-:} "$hook" "$msg_file" 2>&1) || rc=$?
  if ((rc != want_rc)); then
    fail "$name" "want exit $want_rc, got $rc"
    return
  fi
  if [[ -n $want_err ]]; then
    if [[ $out != "$want_err" ]]; then
      fail "$name" "want stderr '$want_err', got '$out'"
      return
    fi
  elif [[ -n $out ]]; then
    fail "$name" "expected empty output, got '$out'"
    return
  fi
  pass=$((pass + 1))
}

# Non-issue branch passes without an issue reference.
expect_hook "non-issue branch (main) allows bare message" 0 'Clarify hook message\n'

# Switch to an issue branch for enforcement cases.
git_as_cases -C "$repo" checkout -q -b issue-604 || exit 1
expected_err='Start a commit message line with "For #604." or "Part of #604." for issue-604.'

expect_hook "mid-line For #604. is rejected with line-start error" 1 \
  'Update hook For #604. clarify error\n' "$expected_err"
expect_hook "missing issue ref is rejected with line-start error" 1 \
  'Clarify hook message\n' "$expected_err"
expect_hook "wrong issue number is rejected" 1 \
  'For #605. Wrong issue\n' "$expected_err"
expect_hook "comma after issue number is rejected" 1 \
  'For #604, comma rejected\n' "$expected_err"

expect_hook "line-start For #604. is accepted" 0 \
  'For #604. Clarify commit-msg error\n'
expect_hook "line-2 Part of #604 is accepted" 0 \
  'Clarify commit-msg error\n\nPart of #604\n'

# A second line without a blank before it joins the subject in every one-line log (#703 retro).
blank_err='Leave the second line of the commit message blank: Git joins it to the subject.'
expect_hook "a body right under the subject is rejected" 1 \
  'Clarify commit-msg error\nPart of #604.\n\nBody\n' "$blank_err"
expect_hook "a # line right under a -m or -F subject is kept by Git, so rejected" 1 \
  'For #604. Clarify error\n# Heading\n\nBody\n' "$blank_err"
expect_hook "a -m or -F subject that starts with # is the subject" 0 \
  '#604 clarified\n\nFor #604. Body one\nBody two\n'
editor=vi expect_hook "Git's comment lines under the subject are accepted" 0 \
  'For #604. Clarify error\n# Please enter the commit message\n'
editor=vi expect_hook "a verbose commit's diff is not the body" 0 \
  'For #604. Clarify error\n# ------------------------ >8 ------------------------\ndiff --git a/a.txt b/a.txt\n'
git_as_cases -C "$repo" checkout -q main || exit 1
expect_hook "a branch without an issue needs the blank line too" 1 \
  'Clarify commit-msg error\nBody\n' "$blank_err"
git_as_cases -C "$repo" checkout -q issue-604 || exit 1

# Merge commits (MERGE_HEAD present) are exempt on issue branches.
git_as_cases -C "$repo" rev-parse HEAD > "$repo/.git/MERGE_HEAD" || exit 1
expect_hook "merge commit (MERGE_HEAD) is exempt" 0 \
  "Merge branch 'main' into issue-604\n"
rm -f -- "$repo/.git/MERGE_HEAD"

printf 'commit-msg hook cases: %d/%d passed\n' "$pass" "$total"
((pass == total))
