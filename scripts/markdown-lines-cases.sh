#!/usr/bin/env bash
# Fixture cases for scripts/markdown-lines, run by scripts/check (#685).
set -uo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
tool="$here/markdown-lines"
pass=0 total=0

tmp=$(mktemp -d) && tmp=$(cd -- "$tmp" && pwd -P) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT

git_as_cases() { git -c user.name=cases -c user.email=cases@example.invalid "$@"; }

repeat_str() {
  local count=$1 str=$2 out='' i
  for ((i = 0; i < count; i++)); do out+="$str"; done
  printf '%s' "$out"
}

ascii_1000=$(printf '%1000s' '' | tr ' ' a)
ascii_1001="${ascii_1000}b"
# 500 ASCII + 500 multi-byte UTF-8 chars (’ = 3 bytes, so 2000 bytes, 1000 chars).
utf8_500=$(repeat_str 500 '’')
utf8_1000="$(printf '%500s' '' | tr ' ' a)${utf8_500}"
utf8_1001="${utf8_1000}—"

fail() {
  printf 'FAIL %s: %s\n' "$1" "$2"
  [[ -z ${out:-} ]] || printf '  output: %s\n' "$out"
}

expect_run() {
  local name=$1 dir=$2 want_rc=$3 want_sub=$4 forbid_sub=$5
  shift 5
  local rc=0
  total=$((total + 1))
  out=$(cd "$dir" && "$tool" "$@" 2>&1) || rc=$?
  if ((rc != want_rc)); then
    fail "$name" "want exit $want_rc, got $rc"
    return
  fi
  if [[ -n $want_sub && $out != *"$want_sub"* ]]; then
    fail "$name" "expected output containing '$want_sub'"
    return
  fi
  if [[ -n $forbid_sub && $out == *"$forbid_sub"* ]]; then
    fail "$name" "unexpected output containing '$forbid_sub'"
    return
  fi
  pass=$((pass + 1))
}

# --- Base fixture repository ---
repo=$tmp/repo
outside_long=$tmp/outside-long.md
printf '%s\n' "$ascii_1001" > "$outside_long"

{
  git_as_cases init -q -b main "$repo" &&
    mkdir -p "$repo/docs/principles/modules" "$repo/art/atlas" \
      "$repo/.claude/skills/implement" "$repo/.github" "$repo/notes" "$repo/local" &&
    printf '/local/\n' > "$repo/.gitignore" &&
    printf '# README\n' > "$repo/README.md" &&
    printf '# CLAUDE\n' > "$repo/CLAUDE.md" &&
    ln -s CLAUDE.md "$repo/AGENTS.md" &&
    printf '# Guide\n' > "$repo/docs/guide.md" &&
    printf '# Spaced\n' > "$repo/docs/my doc.md" &&
    printf '# Atlas\n' > "$repo/art/atlas/TOP.md" &&
    printf '# Skill\n' > "$repo/.claude/skills/implement/SKILL.md" &&
    printf '# PR\n' > "$repo/.github/pull_request_template.md" &&
    printf '# Note\n' > "$repo/notes/guide.md" &&
    printf '%s\n' "$ascii_1001" > "$repo/docs/principles/principles-for-repos.md" &&
    printf '%s\n' "$ascii_1001" > "$repo/docs/principles/modules/fidelity.md" &&
    printf '%s\n' "$ascii_1001" > "$repo/notes.txt" &&
    printf '%s\n' "$ascii_1001" > "$repo/foo.md.bak" &&
    git_as_cases -C "$repo" add -A &&
    git_as_cases -C "$repo" commit -q -m 'base'
} || { echo "markdown-lines cases: scratch repository setup failed" >&2; exit 1; }

# 1. Clean baseline passes in both working-tree and --staged modes.
expect_run 'working tree: clean baseline with docs/principles and non-md long lines' \
  "$repo" 0 'no prose line over 1,000 characters in Markdown files outside docs/principles/' ''
expect_run 'staged: no staged markdown files passes' \
  "$repo" 0 'no staged prose line over 1,000 characters' '' --staged

# 2. Path coverage: root, nested skill, .github, arbitrary subdir, filename with spaces, untracked, gitignored.
for rel in CLAUDE.md .claude/skills/implement/SKILL.md .github/pull_request_template.md notes/guide.md 'docs/my doc.md'; do
  printf '%s\n' "$ascii_1001" > "$repo/$rel"
  expect_run "working tree: catches long line in $rel" "$repo" 1 "$rel:1: 1001 characters" ''
  git_as_cases -C "$repo" add -- "$rel"
  expect_run "staged: catches long line in $rel" "$repo" 1 "$rel:1: 1001 characters" '' --staged
  git_as_cases -C "$repo" reset -q HEAD -- "$rel"
  git_as_cases -C "$repo" checkout -q -- "$rel"
done

mkdir -p "$repo/.claude/skills/new-skill"
printf '# Short untracked skill\n' > "$repo/.claude/skills/new-skill/SKILL.md"
expect_run 'working tree: clean untracked skill markdown passes' \
  "$repo" 0 'no prose line over 1,000 characters' ''
printf '%s\n' "$ascii_1001" > "$repo/.claude/skills/new-skill/SKILL.md"
expect_run 'working tree: catches untracked skill markdown' \
  "$repo" 1 '.claude/skills/new-skill/SKILL.md:1: 1001 characters' ''
expect_run 'staged: ignores untracked skill markdown' \
  "$repo" 0 'no staged prose line over 1,000 characters' '' --staged
rm -rf -- "$repo/.claude/skills/new-skill"

printf '%s\n' "$ascii_1001" > "$repo/local/draft.md"
expect_run 'working tree: skips gitignored markdown' \
  "$repo" 0 'no prose line over 1,000 characters' ''
rm -f -- "$repo/local/draft.md"

# 3. docs/principles/ exclusion vs sibling prefix docs/principles-other/.
printf '%s\n%s\n' '# Updated' "$ascii_1001" > "$repo/docs/principles/principles-for-repos.md"
printf '%s\n%s\n' '# Updated' "$ascii_1001" > "$repo/docs/principles/modules/fidelity.md"
git_as_cases -C "$repo" add docs/principles/
expect_run 'staged: excludes top-level and nested docs/principles/' \
  "$repo" 0 'no staged prose line over 1,000 characters' '' --staged
git_as_cases -C "$repo" reset -q HEAD -- docs/principles/
git_as_cases -C "$repo" checkout -q -- docs/principles/

mkdir -p "$repo/docs/principles-other"
printf '%s\n' "$ascii_1001" > "$repo/docs/principles-other/note.md"
expect_run 'working tree: does not over-exclude docs/principles-other/' \
  "$repo" 1 'docs/principles-other/note.md:1: 1001 characters' ''
git_as_cases -C "$repo" add docs/principles-other/note.md
expect_run 'staged: does not over-exclude docs/principles-other/' \
  "$repo" 1 'docs/principles-other/note.md:1: 1001 characters' '' --staged
git_as_cases -C "$repo" reset -q HEAD -- docs/principles-other/note.md
rm -rf -- "$repo/docs/principles-other"

# 4. Staged vs working-tree mismatch, deletion, and rename.
printf '%s\n' "$ascii_1001" > "$repo/.claude/skills/implement/SKILL.md"
git_as_cases -C "$repo" add .claude/skills/implement/SKILL.md
printf '# Fixed in working tree\n' > "$repo/.claude/skills/implement/SKILL.md"
expect_run 'staged long + working tree short: --staged fails' \
  "$repo" 1 '.claude/skills/implement/SKILL.md:1: 1001 characters' '' --staged
expect_run 'staged long + working tree short: working tree passes' \
  "$repo" 0 'no prose line over 1,000 characters' ''

printf '# Clean staged\n' > "$repo/.claude/skills/implement/SKILL.md"
git_as_cases -C "$repo" add .claude/skills/implement/SKILL.md
printf '%s\n' "$ascii_1001" > "$repo/.claude/skills/implement/SKILL.md"
expect_run 'staged short + working tree long: --staged passes' \
  "$repo" 0 'no staged prose line over 1,000 characters' '' --staged
expect_run 'staged short + working tree long: working tree fails' \
  "$repo" 1 '.claude/skills/implement/SKILL.md:1: 1001 characters' ''
git_as_cases -C "$repo" reset -q HEAD -- .claude/skills/implement/SKILL.md
git_as_cases -C "$repo" checkout -q -- .claude/skills/implement/SKILL.md

rm -f -- "$repo/notes/guide.md"
expect_run 'working tree: skips unstaged deleted file' \
  "$repo" 0 'no prose line over 1,000 characters' ''
git_as_cases -C "$repo" rm -q notes/guide.md
expect_run 'staged: skips staged deletion' \
  "$repo" 0 'no staged prose line over 1,000 characters' '' --staged
git_as_cases -C "$repo" reset -q HEAD -- notes/guide.md
git_as_cases -C "$repo" checkout -q -- notes/guide.md

printf '%s\n' "$ascii_1001" > "$repo/notes/guide.md"
git_as_cases -C "$repo" add notes/guide.md
git_as_cases -C "$repo" mv notes/guide.md notes/renamed.md
expect_run 'staged: checks renamed file at new path' \
  "$repo" 1 'notes/renamed.md:1: 1001 characters' 'notes/guide.md' --staged
git_as_cases -C "$repo" reset -q HEAD -- notes/guide.md notes/renamed.md
rm -f -- "$repo/notes/renamed.md"
git_as_cases -C "$repo" checkout -q -- notes/guide.md

# 5. Symlinks: valid to long, symlinked directory, broken, outside-root, and typechanges (symlink <-> regular).
mkdir -p "$repo/.agents"
ln -s ../.claude/skills "$repo/.agents/skills"
printf '%s\n' "$ascii_1001" > "$repo/.claude/skills/implement/SKILL.md"
expect_run 'working tree: skips symlinked directory and does not double-report target' \
  "$repo" 1 '.claude/skills/implement/SKILL.md:1: 1001 characters' '.agents/skills'
git_as_cases -C "$repo" add .agents/skills
expect_run 'staged: skips symlinked directory' \
  "$repo" 0 'no staged prose line over 1,000 characters' '' --staged
git_as_cases -C "$repo" reset -q HEAD -- .agents/skills
git_as_cases -C "$repo" checkout -q -- .claude/skills/implement/SKILL.md
rm -rf -- "$repo/.agents"

printf '%s\n' "$ascii_1001" > "$repo/long.md"
ln -s long.md "$repo/link-to-long.md"
ln -s missing.md "$repo/broken.md"
ln -s "$outside_long" "$repo/outside-link.md"
expect_run 'working tree: skips symlinks and does not double-report target' \
  "$repo" 1 'long.md:1: 1001 characters' 'link-to-long.md'
git_as_cases -C "$repo" add link-to-long.md broken.md outside-link.md
expect_run 'staged: skips added symlinks (valid, broken, outside-root)' \
  "$repo" 0 'no staged prose line over 1,000 characters' '' --staged
git_as_cases -C "$repo" reset -q HEAD -- link-to-long.md broken.md outside-link.md
rm -f -- "$repo/long.md" "$repo/link-to-long.md" "$repo/broken.md" "$repo/outside-link.md"

# Typechange: symlink -> regular file (AGENTS.md replaced with long regular file).
rm -f -- "$repo/AGENTS.md"
printf '%s\n' "$ascii_1001" > "$repo/AGENTS.md"
git_as_cases -C "$repo" add AGENTS.md
expect_run 'staged: catches symlink-to-regular-file typechange' \
  "$repo" 1 'AGENTS.md:1: 1001 characters' '' --staged
expect_run 'working tree: catches regular file replacing symlink' \
  "$repo" 1 'AGENTS.md:1: 1001 characters' ''
git_as_cases -C "$repo" reset -q HEAD -- AGENTS.md
git_as_cases -C "$repo" checkout -q -- AGENTS.md

# Typechange: regular file -> symlink (notes/guide.md replaced with symlink to outside_long).
rm -f -- "$repo/notes/guide.md"
ln -s "$outside_long" "$repo/notes/guide.md"
git_as_cases -C "$repo" add notes/guide.md
expect_run 'staged: skips regular-file-to-symlink typechange' \
  "$repo" 0 'no staged prose line over 1,000 characters' '' --staged
expect_run 'working tree: skips symlink replacing regular file' \
  "$repo" 0 'no prose line over 1,000 characters' ''
git_as_cases -C "$repo" reset -q HEAD -- notes/guide.md
git_as_cases -C "$repo" checkout -q -- notes/guide.md

# 6. Exact character-count boundaries (ASCII + multi-byte UTF-8), no trailing newline, fences, tables.
printf '%s\n' "$ascii_1000" > "$repo/notes/guide.md"
git_as_cases -C "$repo" add notes/guide.md
expect_run 'working tree: exact 1,000 ASCII chars passes' "$repo" 0 'no prose line over 1,000 characters' ''
expect_run 'staged: exact 1,000 ASCII chars passes' "$repo" 0 'no staged prose line over 1,000 characters' '' --staged

printf '%s\n' "$utf8_1000" > "$repo/notes/guide.md"
git_as_cases -C "$repo" add notes/guide.md
expect_run 'working tree: exact 1,000 UTF-8 chars (>1,000 bytes) passes' "$repo" 0 'no prose line over 1,000 characters' ''
expect_run 'staged: exact 1,000 UTF-8 chars (>1,000 bytes) passes' "$repo" 0 'no staged prose line over 1,000 characters' '' --staged

printf '%s\n' "$utf8_1001" > "$repo/notes/guide.md"
git_as_cases -C "$repo" add notes/guide.md
expect_run 'working tree: 1,001 UTF-8 chars fails' "$repo" 1 'notes/guide.md:1: 1001 characters' ''
expect_run 'staged: 1,001 UTF-8 chars fails' "$repo" 1 'notes/guide.md:1: 1001 characters' '' --staged

printf '%s' "$ascii_1001" > "$repo/notes/guide.md"
git_as_cases -C "$repo" add notes/guide.md
expect_run 'working tree: long final line without trailing newline fails' "$repo" 1 'notes/guide.md:1: 1001 characters' ''
expect_run 'staged: long final line without trailing newline fails' "$repo" 1 'notes/guide.md:1: 1001 characters' '' --staged

{
  printf '```bash\n%s\n```\n' "$ascii_1001"
  printf '  ~~~\n%s\n  ~~~\n' "$ascii_1001"
  printf '| col | %s |\n' "$ascii_1001"
  printf '  | indented | %s |\n' "$ascii_1001"
} > "$repo/notes/guide.md"
git_as_cases -C "$repo" add notes/guide.md
expect_run 'working tree: skips fenced code blocks and table rows' "$repo" 0 'no prose line over 1,000 characters' ''
expect_run 'staged: skips fenced code blocks and table rows' "$repo" 0 'no staged prose line over 1,000 characters' '' --staged

printf '%s\n' "$ascii_1001" >> "$repo/notes/guide.md"
git_as_cases -C "$repo" add notes/guide.md
expect_run 'working tree: catches prose line after closing fence' "$repo" 1 'notes/guide.md:9: 1001 characters' ''
expect_run 'staged: catches prose line after closing fence' "$repo" 1 'notes/guide.md:9: 1001 characters' '' --staged
git_as_cases -C "$repo" reset -q HEAD -- notes/guide.md
git_as_cases -C "$repo" checkout -q -- notes/guide.md

# 7. Unborn HEAD and zero-file repos.
unborn=$tmp/unborn
git_as_cases init -q -b main "$unborn" || exit 1
expect_run 'working tree: empty repo fails with found no Markdown files' \
  "$unborn" 1 'found no Markdown files to check' ''
ln -s "$outside_long" "$unborn/only-link.md"
git_as_cases -C "$unborn" add only-link.md
expect_run 'working tree: symlink-only repo fails with found no Markdown files' \
  "$unborn" 1 'found no Markdown files to check' ''
expect_run 'staged: unborn HEAD with only symlink passes' \
  "$unborn" 0 'no staged prose line over 1,000 characters' '' --staged
printf '# Short\n' > "$unborn/README.md"
git_as_cases -C "$unborn" add README.md
expect_run 'staged: unborn HEAD with short regular file passes' \
  "$unborn" 0 'no staged prose line over 1,000 characters' '' --staged
printf '%s\n' "$ascii_1001" > "$unborn/README.md"
git_as_cases -C "$unborn" add README.md
expect_run 'staged: unborn HEAD with long regular file fails' \
  "$unborn" 1 'README.md:1: 1001 characters' '' --staged

# 8. CLI usage error.
expect_run 'unknown CLI option exits 2' "$repo" 2 'usage: scripts/markdown-lines [--staged]' '' --bogus

printf 'markdown-lines cases: %d/%d passed\n' "$pass" "$total"
((pass == total))
