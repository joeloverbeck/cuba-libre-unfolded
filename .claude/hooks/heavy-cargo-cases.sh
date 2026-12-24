#!/usr/bin/env bash
# The cases of .claude/hooks/heavy-cargo.sh (#388) and its Antigravity adapter
# .agents/hooks/heavy-cargo.sh, run by scripts/check. Each runs
# under mawk, Ubuntu's awk, which is required, and under gawk and busybox awk when
# they are installed.
# Usage: .claude/hooks/heavy-cargo-cases.sh
# The cases are literal commands, whose `$(`, backticks and `~` must not expand here.
# shellcheck disable=SC2016,SC2088
set -uo pipefail
hook="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/heavy-cargo.sh"
agy_hook="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)/.agents/hooks/heavy-cargo.sh"
pass=0 total=0

# Runs the hook on a payload; sets out and rc.
run() {
  out=$(printf '%s' "$1" | "$hook")
  rc=$?
}
fail() {
  printf 'FAIL [%s] %s: %q\n' "$flavour" "$1" "$2"
  [[ -z $out ]] || printf '  output: %s\n' "$out"
}
# deny SUB CMD: refused, naming `cargo SUB`, with the PreToolUse decision shape.
deny() {
  total=$((total + 1))
  run "$(jq -n --arg c "$2" '{tool_input: {command: $c}}')"
  if ((rc == 0)) && jq -e --arg sub "cargo $1" '
    (keys == ["hookSpecificOutput"]) and
    (.hookSpecificOutput | keys == ["hookEventName", "permissionDecision", "permissionDecisionReason"]) and
    .hookSpecificOutput.hookEventName == "PreToolUse" and
    .hookSpecificOutput.permissionDecision == "deny" and
    (.hookSpecificOutput.permissionDecisionReason | contains("Refused: \($sub).") and
      contains("scripts/heavy cargo test --locked --test integration seat_brief::") and
      contains("docs/agents/parallel-work.md"))' <<<"$out" >/dev/null 2>&1; then
    pass=$((pass + 1))
  else
    fail "want deny of cargo $1, exit $rc" "$2"
  fi
}
# deny_nested CMD: refused for a scripts/heavy inside another.
deny_nested() {
  total=$((total + 1))
  run "$(jq -n --arg c "$1" '{tool_input: {command: $c}}')"
  if ((rc == 0)) && jq -e '
    .hookSpecificOutput.permissionDecision == "deny" and
    (.hookSpecificOutput.permissionDecisionReason | startswith("Drop the inner scripts/heavy:"))' \
    <<<"$out" >/dev/null 2>&1; then
    pass=$((pass + 1))
  else
    fail "want deny of a nested scripts/heavy, exit $rc" "$1"
  fi
}
# allow CMD: exit 0 and no output.
allow() {
  total=$((total + 1))
  run "$(jq -n --arg c "$1" '{tool_input: {command: $c}}')"
  if ((rc == 0)) && [[ -z $out ]]; then pass=$((pass + 1)); else fail "want allow, exit $rc" "$1"; fi
}
# payload JSON: a payload with no command to check is allowed.
payload() {
  total=$((total + 1))
  run "$1"
  if ((rc == 0)) && [[ -z $out ]]; then pass=$((pass + 1)); else fail "want allow, exit $rc" "payload $1"; fi
}
# Antigravity PreToolUse adapter cases (.agents/hooks/heavy-cargo.sh).
agy_deny() {
  total=$((total + 1))
  out=$(jq -cn --arg c "$2" '{toolCall: {name: "run_command", args: {CommandLine: $c}}}' | "$agy_hook")
  rc=$?
  if ((rc == 0)) && jq -e --arg sub "cargo $1" '
    (keys == ["decision", "reason"]) and
    .decision == "deny" and
    (.reason | contains("Refused: \($sub).") and
      contains("scripts/heavy cargo test --locked --test integration seat_brief::") and
      contains("docs/agents/parallel-work.md"))' <<<"$out" >/dev/null 2>&1; then
    pass=$((pass + 1))
  else
    fail "want agy deny of cargo $1, exit $rc" "$2"
  fi
}
agy_allow() {
  total=$((total + 1))
  out=$(jq -cn --arg c "$1" '{toolCall: {name: "run_command", args: {CommandLine: $c}}}' | "$agy_hook")
  rc=$?
  if ((rc == 0)) && jq -e '(keys == ["decision"]) and .decision == "allow"' <<<"$out" >/dev/null 2>&1; then
    pass=$((pass + 1))
  else
    fail "want agy allow, exit $rc" "$1"
  fi
}
agy_payload() {
  total=$((total + 1))
  out=$(printf '%s' "$1" | "$agy_hook")
  rc=$?
  if ((rc == 0)) && jq -e '(keys == ["decision"]) and .decision == "allow"' <<<"$out" >/dev/null 2>&1; then
    pass=$((pass + 1))
  else
    fail "want agy allow on payload, exit $rc" "payload $1"
  fi
}

cases() {
  # d7b4c58's refused cases (#387), unchanged.
  deny test 'cargo test --locked'
  deny run 'cd w && cargo run --quiet --bin x -- --help'
  deny check 'timeout 600 cargo +1.100.0 check'
  deny clippy 'FOO=1 cargo clippy'
  deny build '(cd x; cargo build)'
  deny test '{ cargo test; }'
  deny run 'x=$(cargo run --bin y)'
  deny test '~/.cargo/bin/cargo test'
  deny test 'set -o pipefail; cargo test 2>&1 | tail -3'
  deny t 'cargo t'
  deny b 'cargo b'
  deny r 'cargo r'
  deny c 'cargo c'
  deny test 'nice -n 10 cargo test'
  deny test 'timeout -s KILL 600 cargo test'
  deny build 'env -u X cargo build'
  deny test 'cargo --manifest-path x/Cargo.toml test'
  deny build 'cargo -C sub build'
  deny test 'bash -c "cargo test"'
  deny test 'sh -c "cargo test"'
  deny build 'xargs cargo build'
  deny build 'systemd-run --user --scope -- cargo build'
  deny test 'stdbuf -oL cargo test'
  deny build '/usr/bin/time -v cargo build'
  deny build 'time -p cargo build'
  deny build 'command -p cargo build'
  deny build 'exec -a x cargo build'
  deny build 'sudo cargo build'
  deny build 'if true; then cargo build; fi'
  deny test 'while true; do cargo test; done'
  deny test '! cargo test'
  deny build '"cargo" build'
  deny build $'cargo \\\n  build'
  deny nextest 'cargo nextest run'
  deny xtask 'cargo xtask verify'
  deny fix 'cargo fix'
  deny miri 'cargo miri test'
  deny llvm-cov 'cargo llvm-cov'
  deny test $'cat <<< hi\ncargo test'
  deny test $'x=$((1<<y))\ncargo test'
  deny doc 'cargo doc'
  deny test 'cargo test --features tabletop --lib -- --ignored native_x'

  # d7b4c58's allowed cases, unchanged.
  allow 'scripts/heavy cargo test --locked --test integration seat_brief::'
  allow 'CUBA_TEST_CARDS=/c timeout 900 scripts/heavy cargo test'
  allow 'cargo fmt --check'
  allow 'cargo update -w --offline'
  allow 'scripts/heavy scripts/check'
  allow "git commit -m 'run cargo test first'"
  allow $'cat > f <<EOF\ncargo test\nEOF'
  allow $'cat > f <<\'EOF\'\ncargo build\nEOF\necho done'
  allow "command grep -n 'cargo test' README.md"
  allow 'systemd-run --user --scope -- scripts/heavy cargo build'
  allow $'scripts/heavy \\\n  cargo test --locked'
  allow 'x=$(scripts/heavy cargo run --bin y)'
  allow 'scripts/heavy CARGO_BUILD_JOBS=1 cargo build'
  allow 'cargo --version'
  allow 'cargo -V'
  allow 'cargo --list'
  allow 'cargo --explain E0425'
  allow 'cargo'
  allow 'cargo metadata --format-version 1'
  allow 'cargo tree -d'
  allow 'ls ~/.cargo/bin'
  allow 'cat docs/cargo-notes.md'
  allow 'echo $CARGO_HOME'
  allow 'gh pr create --body-file f.md'
  allow 'git -C w diff main...HEAD'
  allow 'scripts/native --changed-since abc --list'
  allow 'scripts/heavy scripts/native --changed-since abc'
  allow 'scripts/heavy cargo test --features tabletop --lib -- --ignored x'

  # d7b4c58 refused these; #388 allows them.
  allow 'git commit -m "Fix (cargo test) flake"'
  allow 'gh pr comment 387 --body "cargo test passed"'
  allow 'cargo clean'

  # #388's review cases and nested wrappers: refused.
  deny build $'echo "don\'t" && cargo build && echo "won\'t"'
  deny build $'x=$(( a << b ))\ncargo build'
  deny build '/tmp/heavy cargo build'
  deny build 'scripts/heavy echo "$(cargo build)"'
  deny test 'scripts/detached --ci 320 && cargo test'
  deny test 'scripts/heavy cargo build && cargo test'
  deny build "'cargo' build"
  deny build '\cargo build'

  # #388's review cases and nested wrappers: allowed.
  allow $'git commit -m \'Line one\ncargo test fixes the flake\''
  allow $'cat<<EOF\ncargo test is named here\nEOF'
  allow $'cat<<\\EOF\ncargo test\nEOF'
  allow 'grep -rn cargo scripts'
  allow 'grep -c cargo README.md'
  allow 'command -v cargo >/dev/null && echo ok'
  allow 'which cargo'
  allow 'echo cargo test'
  allow 'scripts/heavy timeout 900 cargo test'
  allow 'scripts/heavy bash -c "cargo test"'
  allow 'scripts/detached cargo test'
  allow 'scripts/detached --setenv=CARGO_BUILD_JOBS=1 cargo test'
  allow 'cargo install --path apps/vectorcraft-cli --locked'
  allow "echo '\$(cargo build)'"

  # The rest of the contract in the hook's header, one case per construct.
  deny build 'echo `cargo build`'
  deny build 'diff <(cargo build) f'
  deny build 'git commit -m "$(cargo build)"'
  allow 'echo "\$(cargo build)"'
  deny build "\$'cargo' build"
  deny build 'bash -lc "cargo build"'
  deny test "bash -o pipefail -c 'cargo test'"
  allow 'bash script.sh cargo'
  deny build 'sudo -u x cargo build'
  deny build 'env FOO=1 timeout 5 cargo build'
  deny build 'nohup cargo build &'
  deny build '>log 2>&1 cargo build'
  deny test 'scripts/heavy cargo build | cargo test'
  deny build 'for ((i = 0; i < 3; i++)); do cargo build; done'
  deny build 'case x in a) cargo build;; esac'
  deny build 'f() { cargo build; }'
  deny test 'cargo --color always --config x=1 test'
  deny build $'cat <<-EOF\n\tcargo test\n\tEOF\ncargo build'
  deny build $'cat <<A <<"B"\ncargo x\nA\ncargo y\nB\ncargo build'
  deny build $'echo "a\nb" && cargo build'
  allow '# cargo build'
  allow 'x=(cargo build)'
  allow 'cargo test --help'
  allow 'cargo +nightly fmt'
  allow 'cargo help build'
  allow './scripts/heavy cargo build'
  allow '../../scripts/heavy cargo t'
  allow 'scripts/detached --wait RUN'
  allow 'command -V cargo'
  allow $'cat <<"EOF"\n$(cargo build)\nEOF'

  # Exact review 1 (#388): substitutions inside other constructs, and the gaps.
  deny build $'git commit -m "$(cat <<\'EOF\'\nDon\'t flake (a)\nEOF\n)" && cargo build'
  allow $'git commit -m "$(cat <<\'EOF\'\nDon\'t run cargo build (a\nEOF\n)"'
  deny build 'x=${y:-$(cargo build)}'
  deny build 'echo "${y:-$(cargo build)}"'
  deny build 'x=($(cargo build))'
  deny build 'echo $(( $(cargo build) + 1 ))'
  deny build '(( $(cargo build) ))'
  deny build 'x=$(case a in a) cargo build;; esac)'
  deny build 'echo $(case a in (a) echo; esac; case a in a) cargo build;; esac)'
  allow 'x=$(case a in a) echo cargo build;; esac)'
  deny build "env -S 'cargo build'"
  deny build 'env --split-string="cargo build"'
  allow 'cargo build -V'
  allow 'cargo build --version'
  allow 'cargo -h'
  allow 'cargo --help'
  deny build 'false || cargo build'
  deny build 'true |& cargo build'
  deny build 'if false; then :; elif true; then :; else cargo build; fi'
  allow 'echo "a \"x\" \\ && cargo build"'
  deny build 'echo "`cargo build`"'
  allow 'echo a#b cargo build'
  allow $'cat << \'EOF\'\ncargo build\nEOF'
  deny build 'cargo -Z unstable-options build'
  deny build '/bin/bash -c "cargo build"'
  allow './scripts/detached cargo test'
  allow '/home/u/repo/scripts/detached cargo test'
  allow 'cargo version'
  allow 'cargo search serde'
  allow 'cargo locate-project'
  allow 'cargo pkgid'
  allow 'cargo generate-lockfile'
  allow 'cargo fetch'
  allow 'cargo verify-project'

  # Exact review 2 (#388): `case` and `#` as plain words, and two missed forms.
  deny build 'echo "$(echo case)"; cargo build'
  deny build 'echo "$(git log --grep case)" && cargo build'
  deny build $'r="$(echo case)"\ncargo build'
  deny test 'scripts/heavy cargo build && echo "$(echo case)" && cargo test'
  allow 'git commit -m "$(grep -c case f) cargo build notes"'
  deny build 'x=$(if true; then case a in a) cargo build;; esac; fi)'
  deny build 'echo ${x:-a #b}; cargo build'
  deny build 'echo "$(echo ${x:-a #b})"; cargo build'
  deny build $'echo "$(echo hi # a comment\n)"; cargo build'
  deny build 'x=${x:-"don'"'"'t $(cargo build)"}'
  deny build 'a=(<(cargo build))'

  # A scripts/heavy inside scripts/detached or scripts/heavy (#560).
  deny_nested 'scripts/detached scripts/heavy cargo test --locked --features tabletop --no-run 2>&1 | tail -4'
  deny_nested 'scripts/heavy scripts/heavy true'
  deny_nested './scripts/detached ./scripts/heavy scripts/check'
  deny_nested 'scripts/detached --follow --setenv=CUBA_TEST_CARDS=/c scripts/heavy scripts/native'
  deny_nested 'scripts/detached timeout 900 scripts/heavy cargo test'
  deny_nested 'scripts/heavy env A=1 scripts/heavy cargo test'
  deny_nested 'cd local/worktrees/x && scripts/detached scripts/heavy scripts/check'
  allow 'scripts/detached scripts/check'
  allow 'scripts/detached --follow --setenv=A=b scripts/native --changed-since abc'
  allow 'scripts/detached --ci 320'
  allow 'scripts/heavy --stop'
  allow 'scripts/heavy cat scripts/heavy'
  allow "scripts/heavy env -S 'cargo test --locked'"
  allow "scripts/detached env -S 'A=1 cargo build'"
  deny build "scripts/heavy env -S 'cargo test' && cargo build"
  allow 'scripts/heavy true && scripts/heavy cargo build'
  allow 'echo scripts/detached scripts/heavy cargo test'

  # Payloads with no command to check.
  payload ''
  payload '{}'
  payload '{"tool_input": {}}'
  payload '{"tool_input": {"command": ""}}'
  payload 'not json'

  # Antigravity PreToolUse adapter (.agents/hooks/heavy-cargo.sh).
  agy_deny test 'cargo test --locked'
  agy_deny build 'cd local/worktrees/x && cargo build'
  agy_allow 'scripts/heavy cargo test --locked'
  agy_allow 'CARGO_TARGET_DIR=local/target-x cargo clean --manifest-path Cargo.toml'
  agy_allow 'git status --short'
  agy_payload ''
  agy_payload '{}'
  agy_payload '{"toolCall": {"name": "read_file", "args": {"Path": "Cargo.toml"}}}'
  agy_payload '{"toolCall": {"name": "run_command", "args": {}}}'
  agy_payload '{"toolCall": {"name": "run_command", "args": {"CommandLine": ""}}}'
  agy_payload 'not json'
}

command -v mawk >/dev/null || { echo "heavy-cargo cases: mawk is required" >&2; exit 1; }
tmp=$(mktemp -d) || exit 1
trap 'rm -rf -- "${tmp:?}"' EXIT
for flavour in mawk gawk busybox; do
  real=$(command -v "$flavour") || continue
  mkdir -- "$tmp/$flavour" && ln -s -- "$real" "$tmp/$flavour/awk" || exit 1
  PATH="$tmp/$flavour:$PATH" cases
done
echo "heavy-cargo hook: $pass/$total cases as expected"
((pass == total))
