#!/usr/bin/env bash
# Drives scripts/find-words over a scratch repository, run by scripts/check (#755 retro).
# shellcheck disable=SC2016 # The backticks are Markdown.
set -euo pipefail
script=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/find-words

scratch=$(mktemp -d)
trap 'rm -rf -- "${scratch:?}"' EXIT
repo=$scratch/repo
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
git init -q "$repo"
cd -- "$repo"

failed=0
# find_case NAME STATUS EXPECTED ARGUMENT...: the exit status and the whole output.
find_case() {
  local name=$1 status=$2 expected=$3 actual rc=0
  shift 3
  actual=$("$script" "$@" 2> "$scratch/err") || rc=$?
  if [[ $rc -ne $status || $actual != "$expected" ]]; then
    printf 'find-words: %s: exit %s, not %s, or other output:\n%s\n%s\n' \
      "$name" "$rc" "$status" "$actual" "$(< "$scratch/err")" >&2
    failed=1
  fi
}

mkdir -p docs src
printf 'one\nno `NOT IN THIS TASK` pill\n' > docs/line.md
printf '  a briefing (no `NOT IN THIS\n  TASK` pill), 0 cost\n' > docs/wrapped.md
printf '> NOT IN\n> THIS TASK\n' > docs/quote.md
printf 'NOT **IN** `THIS` _TASK_\n' > docs/marked.md
printf '    /// NOT IN THIS\n    /// TASK\n' > src/outer.rs
printf '//! NOT IN\n//! THIS TASK\n' > src/inner.rs
printf 'let s = "NOT IN THIS \\\n    TASK";\n' > src/string.rs
printf '# NOT IN THIS\n# TASK\n' > src/script.sh
printf 'assert!(text == "NOT IN THIS\\nTASK");\n' > src/escaped.rs
printf 'NOT IN THIS\r\nTASK\r\n' > docs/crlf.md
printf 'NOT IN THIS\nTASK ends' > docs/unended.md
printf 'NOTIN THIS TASK\nNOT/IN THIS TASK\nNOT, IN THIS TASK\n' > src/near.txt
git add .

find_case 'one line' 0 'docs/line.md:2:no `NOT IN THIS TASK` pill' 'NOT IN THIS TASK' docs/line.md
find_case 'wrapped' 0 'docs/wrapped.md:1:  a briefing (no `NOT IN THIS⏎  TASK` pill), 0 cost' \
  'NOT IN THIS TASK' docs/wrapped.md
find_case 'block quote' 0 'docs/quote.md:1:> NOT IN⏎> THIS TASK' 'NOT IN THIS TASK' docs/quote.md
find_case 'Markdown marks' 0 'docs/marked.md:1:NOT **IN** `THIS` _TASK_' \
  'NOT IN THIS TASK' docs/marked.md
find_case 'outer doc comment' 0 'src/outer.rs:1:    /// NOT IN THIS⏎    /// TASK' \
  'NOT IN THIS TASK' src/outer.rs
find_case 'inner doc comment' 0 'src/inner.rs:1://! NOT IN⏎//! THIS TASK' \
  'NOT IN THIS TASK' src/inner.rs
find_case 'continued string' 0 'src/string.rs:1:let s = "NOT IN THIS \⏎    TASK";' \
  'NOT IN THIS TASK' src/string.rs
find_case 'shell comment' 0 'src/script.sh:1:# NOT IN THIS⏎# TASK' 'NOT IN THIS TASK' src/script.sh
find_case 'escaped line break' 0 'src/escaped.rs:1:assert!(text == "NOT IN THIS\nTASK");' \
  'NOT IN THIS TASK' src/escaped.rs
find_case 'carriage return' 0 $'docs/crlf.md:1:NOT IN THIS⏎TASK\r' 'NOT IN THIS TASK' docs/crlf.md
find_case 'last line without a break' 0 'docs/unended.md:1:NOT IN THIS⏎TASK ends' \
  'NOT IN THIS TASK' docs/unended.md
find_case 'words that only stand near' 1 '' 'NOT IN THIS TASK' src/near.txt
find_case 'spaces in WORDS' 0 'docs/line.md:2:no `NOT IN THIS TASK` pill' $' NOT IN\n THIS TASK ' docs/line.md

# Case, characters that a pattern would read, and characters beyond ASCII.
printf 'Reads a.b (c) [d]\nReads axb (c) [d]\nEN CAMAGÜEY PROVINCE\n' > docs/literal.md
git add docs/literal.md
find_case 'literal characters' 0 'docs/literal.md:1:Reads a.b (c) [d]' 'a.b (c) [d]' docs/literal.md
find_case 'case matters' 1 '' 'en camagüey' docs/literal.md
find_case 'any case' 0 'docs/literal.md:3:EN CAMAGÜEY PROVINCE' -i 'en camagüey' docs/literal.md

# A long line shows 100 characters on each side of the words.
long=$(printf 'x%.0s' {1..100})
printf '%s here it is %s\n' "${long:0:100}" "${long:0:100}" > docs/long.md
git add docs/long.md
find_case 'long line' 0 "docs/long.md:1:…${long:0:99} here it is ${long:0:99}…" 'here it is' docs/long.md
printf '%s here it is %s\n' "${long:0:99}" "${long:0:99}" > docs/full.md
find_case '100 characters' 0 "docs/full.md:1:${long:0:99} here it is ${long:0:99}" 'here it is' docs/full.md

# Each match is one line, two on one line included.
printf 'go on, go on\ngo\non\n' > docs/twice.md
git add docs/twice.md
find_case 'every match' 0 $'docs/twice.md:1:go on, go on\ndocs/twice.md:1:go on, go on\ndocs/twice.md:2:go⏎on' \
  'go on' docs/twice.md

# The files: tracked and new ones; no ignored, binary, linked or deleted one.
printf 'ignored.md\n' > .gitignore
printf 'where words are\n' | tee ignored.md new.md 'a name.md' gone.md > /dev/null
printf 'where words are\0\n' > binary.bin
ln -s new.md link.md
git add .gitignore binary.bin link.md gone.md
rm gone.md
find_case 'files read' 0 $'a name.md:1:where words are\nnew.md:1:where words are' 'where words are'
cd docs
printf 'where words are\n' > here.md
find_case 'from a folder' 0 'here.md:1:where words are' 'where words are'
find_case 'a path beside it' 0 '../new.md:1:where words are' 'where words are' ../new.md
find_case 'two paths that overlap' 0 $'here.md:1:where words are\n../new.md:1:where words are' \
  'where words are' here.md '*.md' ../new.md
find_case 'a pathspec' 0 'here.md:1:where words are' 'where words are' '*.md'
cd ..

printf 'words of Raúl\n' > 'docs/Raúl.md'
printf -- '-x marks it\n' > docs/dash.md
find_case 'name beyond ASCII' 0 'docs/Raúl.md:1:words of Raúl' 'words of Raúl'
find_case 'words that look like an option' 0 'docs/dash.md:1:-x marks it' -- '-x marks' docs/dash.md

# A mistake is an error, never "no match".
find_case 'missing path' 2 '' 'where words are' new.md docs/absent.md
find_case 'no words' 2 ''
find_case 'empty words' 2 '' ' '
find_case 'unknown option' 2 '' -x new.md
find_case 'only links' 2 '' 'where words are' new.md link.md
if ((EUID != 0)); then
  printf 'where words are\n' > docs/locked.md
  chmod 000 docs/locked.md
  find_case 'unreadable file' 2 'new.md:1:where words are' 'where words are' docs/locked.md new.md
fi
cd -- "$scratch"
find_case 'outside a repository' 2 '' 'where words are'

((failed == 0)) || exit 1
echo 'find-words: words found over line breaks, comment markers and Markdown marks; mistakes refused'
