#!/usr/bin/env bash
# Probe cases for .claude/hooks/heavy-cargo.sh, from #387's review.
# Usage: .claude/hooks/heavy-cargo-cases.sh .claude/hooks/heavy-cargo.sh
hook=$1 pass=0 total=0
t() {
  out=$(jq -n --arg c "$2" '{tool_input:{command:$c}}' | "$hook")
  if [ -n "$out" ]; then got=deny; else got=allow; fi
  total=$((total + 1))
  if [ "$got" = "$1" ]; then pass=$((pass + 1)); else printf 'FAIL want %s: %q\n' "$1" "$2"; fi
}
for c in 'cargo test --locked' 'cd w && cargo run --quiet --bin x -- --help' \
  'timeout 600 cargo +1.100.0 check' 'FOO=1 cargo clippy' '(cd x; cargo build)' '{ cargo test; }' \
  'x=$(cargo run --bin y)' '~/.cargo/bin/cargo test' 'set -o pipefail; cargo test 2>&1 | tail -3' \
  'cargo t' 'cargo b' 'cargo r' 'cargo c' 'nice -n 10 cargo test' 'timeout -s KILL 600 cargo test' \
  'env -u X cargo build' 'cargo --manifest-path x/Cargo.toml test' 'cargo -C sub build' \
  'bash -c "cargo test"' 'sh -c "cargo test"' 'xargs cargo build' 'systemd-run --user --scope -- cargo build' \
  'stdbuf -oL cargo test' '/usr/bin/time -v cargo build' 'time -p cargo build' 'command -p cargo build' \
  'exec -a x cargo build' 'sudo cargo build' 'if true; then cargo build; fi' 'while true; do cargo test; done' \
  '! cargo test' '"cargo" build' $'cargo \\\n  build' 'cargo nextest run' 'cargo xtask verify' 'cargo fix' \
  'cargo miri test' 'cargo llvm-cov' $'cat <<< hi\ncargo test' $'x=$((1<<y))\ncargo test' 'cargo clean' \
  'cargo doc' 'cargo test --features tabletop --lib -- --ignored native_x' \
  'git commit -m "Fix (cargo test) flake"' 'gh pr comment 387 --body "cargo test passed"'; do
  t deny "$c"
done
for c in 'scripts/heavy cargo test --locked --test integration seat_brief::' \
  'CUBA_TEST_CARDS=/c timeout 900 scripts/heavy cargo test' 'cargo fmt --check' 'cargo update -w --offline' \
  'scripts/heavy scripts/check' "git commit -m 'run cargo test first'" $'cat > f <<EOF\ncargo test\nEOF' \
  $'cat > f <<\'EOF\'\ncargo build\nEOF\necho done' "command grep -n 'cargo test' README.md" \
  'systemd-run --user --scope -- scripts/heavy cargo build' $'scripts/heavy \\\n  cargo test --locked' \
  'x=$(scripts/heavy cargo run --bin y)' 'scripts/heavy CARGO_BUILD_JOBS=1 cargo build' 'cargo --version' \
  'cargo -V' 'cargo --list' 'cargo --explain E0425' 'cargo' 'cargo metadata --format-version 1' 'cargo tree -d' \
  'ls ~/.cargo/bin' 'cat docs/cargo-notes.md' 'echo $CARGO_HOME' 'gh pr create --body-file f.md' \
  'git -C w diff main...HEAD' 'scripts/native --changed-since abc --list' \
  'scripts/heavy scripts/native --changed-since abc' 'scripts/heavy cargo test --features tabletop --lib -- --ignored x'; do
  t allow "$c"
done
echo "$pass/$total as expected"
[ "$pass" = "$total" ]
