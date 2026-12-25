# Native runs and shards

Read this guide when a ticket builds or runs the native suite (`scripts/native`, `scripts/native-shards`), prunes or compacts native verification evidence, provokes a `6G/7G` shard, or runs serial diagnosis and fallback. [parallel-work.md](parallel-work.md) covers worktree rules ([Checkouts](parallel-work.md#checkouts)) and every build, shared lock, and warm target rule ([Builds](parallel-work.md#builds)).

## Native runs

- **Native suite.** `CUBA_TEST_CARDS=… scripts/heavy scripts/native` runs four apps at once. Before the full suite, use `df -h` on the volumes that hold the Cargo target and native evidence. Allow for build growth and captures, and use [Disk](parallel-work.md#builds) to reclaim inactive targets within the recorded cleanup scope if space is tight. Build first because a foreground command counts lock wait and compilation toward its 10-minute cap.
  For a complete run use the [detached shard launcher](#detached-native-shards). To retry an interrupted shard, retain its log and run `scripts/heavy scripts/native --test-threads=1 --shard K/3` in a fresh session with the same inputs.
  The 125 default regressions at `5d9af48` took 28m 42s and 30m 03s of serial runner time in two runs, and 15m 36s with two app workers, on an NVIDIA GeForce RTX 2080 Ti (Vulkan), excluding lock waits (#316). The 129 at `168c205` took 14m 50s with two and `WGPU_BACKEND=vulkan` (#298's delivery, analysed in #317). The 186 took 13m 20s and 13m 12s at `c6a11692` and 13m 16s at `abd74df9` with four, in three shards ([#605](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605)). A passing unfiltered run or all three passing shards with the same `suite inputs: <hash>` record cover that fingerprint. Compare the record with `scripts/native --inputs` in a later checkout. Delivery PRs usually quote the full hash of the run they record, so `gh pr list --state merged --search <hash>` finds them. A PR that quotes no hash does not appear. The command exits unsuccessfully when changed suite files prevent a fingerprint. A changed card, renderer or environment needs a new run.
  A changed byte of any file the suite inputs hash, a comment in `src/` or `tests/` included, voids earlier passes. That is why a delivery's complete suite runs on the reviewed head ([Tickets and deliveries](native-tests.md#tickets-and-deliveries)): in #368 a review fix stopped one started during review.
  The scripts that the `among` pathspec in `scripts/native` excludes, such as `scripts/check` and `scripts/native-compare`, sit outside the hardware fingerprint. When those files change, run the repository and hosted checks on the reviewed head. Reuse hardware evidence only with matching fingerprints, cards, renderer and environment.
- **Native evidence.** From a worktree, `scripts/native` writes to `<main checkout>/local/verification/native/<branch>/<revision>-<time>-<suffix>/`, or `<revision>-dirty-<time>-<suffix>/` from a tree that differs from the revision, and prints that path. Anything else a worktree keeps under its own `local/` is deleted with it: move it out before `git worktree remove`.
- **Keeping native evidence.** An uncompacted complete native suite writes about 2.6 GiB (captures plus `.jsonl` seat replies). To bound disk use under `EVID-8`, `scripts/native-shards` drops passing-shard PNG captures by default and packs each passing shard's remaining test evidence into `shard-N/evidence.tar.zst` (keeping `run.log`, `exit`, and `timing-*/` unpacked so `scripts/native-compare`, `scripts/detached --wait`, and `cuba-dev native-table-diff` work directly), bringing a passing complete run under the **100 MiB** `EVID-8` per-run ceiling. Pass `--keep-captures` or set `CUBA_NATIVE_KEEP_CAPTURES=1` to leave captures and test directories unpacked (for example when a ticket needs before-and-after images from a complete run). A failing or interrupted shard keeps every capture, seat reply, and runtime log unpacked. Focused `scripts/native` runs keep PNG captures and replies unpacked by default for Foundation 3 visual inspection and exact review.

  Before returning a worktree, the implementer names the passing run directories (or compacted shard run) in the existing private handoff, plus the path and purpose of any unique before/after image or failure evidence the handoff relies on. Drop `native-shards.<id>` path citations for superseded or interrupted shard runs from `local/handoffs/` once a clean replacement passes so `prune-verification` can reclaim their unpacked captures instead of pinning them (#687 retro). If a retained image is a copy, compare its SHA-256 with the original. Pin any run directory that automated pruning must keep even without a `local/handoffs/` citation by placing a `.keep` file inside it. A baseline that later tickets audit, including its per-test evidence roots, is kept under the main checkout's `local/verification/`, never in `/tmp`, which empties at reboot. #309's per-test roots are in `local/verification/issue-309/baseline-record/per-test/`.

  Before a failed or interrupted suite run is deleted, by hand or with `--include-failed`, copy its `run.log` and each `shard-N/run.log` to `local/verification/issue-<N>/<run id>/`. They hold the launch record (load, busiest processes, graphics card) and the regressions that failed, which a rerun cannot give (#737 retro). An app's own error and its time, such as the renderer running out of memory, are in the failed tests' `*-runtime.log` files, and a stopped run's logs do not hold them: note them in the handoff first.

  `scripts/native-shards` automatically prunes superseded passing runs under `local/verification/native-shards/` at launch (inside `scripts/heavy`), leaving failing runs untouched. To prune merged/gone-branch focused runs under `local/verification/native/`, stale `check.*`/`ci-*`/`native-diagnosis.*` directories (older than 7 days by default, `--older-than-days N`), or old unreferenced failing shard runs (`--include-failed`), run `scripts/heavy cargo run --locked --quiet -p cuba-dev -- prune-verification` (dry-run by default; pass `--apply` to delete). To prune one closed ticket's focused runs and nothing else, add `--branch <its branch>` once its worktree is removed. From the main checkout while unrelated worktrees exist, invoke an existing target's `debug/cuba-dev prune-verification` directly (or pass `CARGO_TARGET_DIR` pointing only to an unused warm target—never an active worktree's target, which `scripts/heavy` would clean and re-stamp for `main`).

  Pruning always protects the latest passing `main` run, the current branch's latest passing run, active detached services, any run cited under `local/handoffs/`, any run with a `.keep` marker, `local/verification/check-passes/`, and named baselines (`local/verification/issue-309/baseline-record/`). The declared `EVID-8` disk ceilings are **100 MiB per passing complete shard run** and **15 GiB steady-state total under `local/verification/` outside named baselines**; exceeding either prints an `EVID-8` warning without hard-failing a debug run.

  A focused run counts as cited wherever a handoff names its directory: in a path, alone, or in a file name, whole or shortened, as long as the six-character id that ends the name is there. It protects itself alone, so name each run to keep. A handoff that cites `native/<branch>` without naming a run on disk protects every run of that branch, and one cited run in `native/detached/` or `native/timing-*/` protects that whole folder, which is otherwise pruned by age (#559 retro).
- **Native timing.** The runner prints a timing directory when it reaches native test execution. `--help` and `--list` run no test, but they build the test binaries: outside `scripts/heavy` the runner reruns itself through it, as every other request does. CI, which has no user systemd, runs it in place. `--inputs` reads only Git and answers in place. See [native-timing.md](native-timing.md#comparing-complete-runs) for reading the results.
- **Native memory.** Four apps together took up to 5.6 GiB of anonymous memory, under the scope's 6 GiB (#190), and each takes up to 1.8 GB of graphics memory (#187). In #605's three complete four-worker shard runs, sampled every 5 s, a shard's scope held up to 5.5 GiB of anonymous memory and its `memory.peak` reached 6.8 GiB, with no `high` event in the 10G/12G scope all three got, and the card held up to 8.0 GiB of its 11.0 GiB, the desktop included.
  In #553, a four-worker shard run that fell back to `6G/7G` while a competing `cargo` job ran OOM-killed six Vulkan apps in shard 2; `scripts/heavy` now exports `CUBA_HEAVY_MEMORY_SCOPE`, and `scripts/native-shards` runs a four-worker shard that enters a `6G/7G` scope with two app workers ([#657](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/657#issuecomment-7814362510), [Detached native shards](#detached-native-shards)). Figures go here rather than in a comment of `scripts/native`, whose every byte the suite inputs hash (**Native suite** above).
- **Waiting for a quiet machine.** Before a timed native run, the script that waits for other sessions' builds to end prints the load and what holds it each minute, and the agent says what it waits for. `scripts/native-shards` records the load and the three busiest processes at its own launch ([Tickets and deliveries](native-tests.md#tickets-and-deliveries)).
- **A native app holds the lock.** The `cuba-libre` a native test launches inherits the heavy lock and keeps it until it quits, or until its seat ends it after 30 minutes without a request. So a test keeps its app's socket directory alive until the app is dropped, on a failing path too: build the directory before the app, and return the two from a helper as one `NativeRun` (`tests/native.rs`), which drops the app first so its `quit` still reaches the socket. In #145 a failing probe removed the socket first, and its app held the lock for half an hour.
- **Capture timeout.** Follow the [serial diagnosis and fallback](#serial-diagnosis-and-fallback).

## Detached native shards

From the candidate checkout, set `CUBA_TEST_CARDS` as in the [native test guide](native-tests.md) and start the detached sequence. With no option, each shard uses one app worker.

If the installed set is missing a required card, use `cuba-tools prepare-play` with your private source to prepare a fresh verification copy. Set `card_source` to that source as described in the [launch guide](../../README.md#build-and-launch).

```bash
git_common=$(git rev-parse --path-format=absolute --git-common-dir) &&
  verification="$(dirname -- "$git_common")/local/verification" &&
  mkdir -p -- "$verification" &&
  card_data=$(mktemp -d -- "$verification/native-cards.XXXXXX") &&
  scripts/heavy cargo run --locked --features tabletop --quiet --bin cuba-tools -- \
    prepare-play "$card_data" "$card_source" &&
  export CUBA_TEST_CARDS="$card_data/cards"
```

```bash
scripts/native-shards
```

For standalone delivery to `main` on the owner's RTX 2080 Ti with Vulkan, launch the complete gate with live-base checks and four app workers ([#605](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605)).

```bash
scripts/native-shards --test-threads=4 --check-live-base
```

Pass `--keep-captures` (or set `CUBA_NATIVE_KEEP_CAPTURES=1`) to skip passing-shard compaction and keep PNG captures and per-test directories unpacked. Use `--test-threads=2` after a capture timeout or renderer out-of-memory exit at four ([Serial diagnosis and fallback](#serial-diagnosis-and-fallback)).

Use `--test-threads=1` for a standalone harness change ([Tickets and deliveries](native-tests.md#tickets-and-deliveries)), for serial diagnosis, and on any other host. Every worker setting runs the shards in sequence and the library harness serially in shard 1.

With `--test-threads=4`, a shard that `scripts/heavy` leaves at `6G/7G` runs with two app workers rather than ending the run. `scripts/heavy` stays at `6G/7G` when, as the shard takes the lock, another cargo or rustc runs, less than 16 GB is available, or systemd refuses to raise the scope ([Builds](parallel-work.md#builds), "Heavy lock"). Each shard decides from its own scope, so a run can read 4, 2, 4 ([#657](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/657#issuecomment-7814362510)). The top-level `run.log` gets a `native shards: shard K/3 ran with 2 app threads (4 requested): memory scope 6G/7G: …` line for each such shard, and a passing run's receipt has `app threads by shard: A, B, C` just before `All three native shards passed.`.

As soon as the printed evidence directory's `run.log` has its header, confirm `check live base: true` for a standalone delivery. If it reads `false`, cancel the run as below and relaunch with `--check-live-base`. Inside the heavy lock for admission and each shard, the service checks the pinned revision and suite inputs around [the live base check](issue-tracker.md#final-base-check). A changed checkout, missing live base or failed lookup ends the sequence at that checkpoint and keeps any earlier shard records. Compare the native suite inputs after updating the candidate to decide whether prior evidence still applies.

The launcher prints the service name and evidence directory. Before any shard starts, the service uses the app's read-only asset admission on the selected cards and Atlas assets, then runs `cuba-dev prune-verification --native-shards-only --apply` inside the heavy lock to prune superseded passing runs under that evidence parent. An admission refusal names the failed input in the top-level `run.log` and ends the run.

The service runs one `scripts/heavy` scope per shard and stops at the first failure or changed revision or suite inputs. Each shard gets a `run.log` when it starts and an `exit` when it finishes or is interrupted; on pass (unless `--keep-captures` / `CUBA_NATIVE_KEEP_CAPTURES=1` is set), its non-PNG test evidence is packed and verified into `shard-N/evidence.tar.zst` before removing unpacked test directories. The top-level `run.log` gives the pinned revision, fingerprint, requested worker count, live-base flag, branch, and capture-retention mode. Once the runner creates its timing directory, the shard log points to it. The runner's summary records the app and library worker settings.

Check a detached run from a new shell using the evidence directory printed at launch.

```bash
run=/path/to/native-shards.XXXXXX
sed -n '1,4p; /^native regressions: shard /p' "$run/run.log"
if [[ -f $run/exit ]]; then
  printf 'Exit %s\n' "$(<"$run/exit")"
else
  systemctl --user is-active "${run##*/}.service"
fi
```

Exit 0 records a complete pass. The runner checks that each shard's selected app names appear exactly once as passing in its app log, with the same check for the library harness in shard 1. The launcher then requires matching revision, fingerprint, worker settings and a passing record from each shard. For a nonzero exit, open the top-level log and the last shard log it names. If the service has ended and the exit record is absent, inspect `journalctl --user -u SERVICE` and treat the run as unverified.

To receive shard transitions as they happen, run the waiter as a background command in a client that reports command completion. Set `run` to the evidence directory printed at launch. The waiter follows the native log, can read back a completed run, and returns the recorded exit status.

```bash
scripts/detached --wait "$run"
```

If the waiter ends before the run records `exit`, check the service as above and reattach with the same wait command while the service is active.

Evidence stays under the main checkout's `local/verification/native-shards/`. Set `CUBA_NATIVE_EVIDENCE` to choose another parent for the new run directory. The launcher refuses a parent on tmpfs: the owner's `/tmp` has a per-user quota, and in #316 a complete run there failed in shard 1 with `Disk quota exceeded`. It also refuses launch when free space on the evidence filesystem is below `CUBA_NATIVE_MIN_FREE_GIB` (default `10` GiB), and records `evidence available: <N> GiB` in the top-level `run.log`.

It preserves the shell's settings for `CARGO_TARGET_DIR`, `CARGO_HOME`, `RUSTUP_HOME`, `VK_DRIVER_FILES`, `VK_ICD_FILENAMES`, `CUBA_NATIVE_SOFTWARE_VULKAN` and `CUBA_NATIVE_KEEP_CAPTURES`, including unset values, and for `WGPU_BACKEND`, which defaults to `vulkan` when unset. After the revision, fingerprint, worker count, live-base flag, branch and capture-retention mode, the top-level `run.log` records the launch load, evidence filesystem, available space, renderer settings and GPU state, and ends a passing run with `retained bytes:` (and an `EVID-8` warning if above 100 MiB).

To cancel, run `scripts/heavy --stop` from the run's checkout and retain the logs. It ends the running shard and its apps, and the service then records exit 143 and ends. If it reports that nothing is running while the service is still active, the run is between scopes: repeat it. It stops every heavy command in that checkout, so when other work there should continue, identify the scope for admission or the shard and stop that one with `systemctl --user stop SCOPE`. Stopping the service instead leaves the running shard and its apps behind (#556).

### Taking turns on the graphics card

Two or more of this suite's apps do not fit on the graphics card beside poker-unfolded's large windows. Three complete suites met those windows on 2026-12-24 and 2026-12-25, with two or four apps, and all three ran out of graphics memory, as did windows of poker's ([#738](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/738)). So the two take turns. Whoever comes second waits for an exclusive `flock` on `poker-window-native.lock`, in `$XDG_RUNTIME_DIR`, or in `/tmp` where that is unset. Poker-unfolded's `scripts/check-window` and its native tests hold the same file, so its name and place can change only in both repositories together.

- **What takes the turn.** Each shard, and a `scripts/native` that chooses no tests, at every worker count. It takes the turn after its build and before its first app opens, and gives it back when its last test ends, so poker can play between two shards. Every other run takes no turn: `--exact`, a filter, `--changed-since`, and an option such as `--skip`, `-Z` or `--shuffle`, with which the runner does not count a run as complete. Before one that opens several apps, `fuser -v "$XDG_RUNTIME_DIR/poker-window-native.lock"` shows whether another native run holds it.
- **What the logs say.** A shard that has to wait writes `scripts/native: waiting for the native run that holds the graphics card (FILE)`, and every shard writes `scripts/native: took the turn on the graphics card after N s (FILE)`. The top-level `run.log` then has `native shards: shard K/3 waited N s for its turn on the graphics card`, or `did not take its turn` for a shard that ended before it. The runner wall time leaves the wait out.
- **While it waits.** The wait has no limit, since the lock goes when its holder ends. The shard keeps `local/heavy.lock` meanwhile, so this repository's other builds wait too. The heavy lock always comes first and the turn second, so the two cannot deadlock. `scripts/heavy --stop` ends a waiting shard as it ends a running one, and the run records exit 143.
- **When it cannot take the turn.** A lock file that cannot be opened or locked fails the shard before an app opens, and the message names the file.

### Provoking a `6G/7G` shard

When a launcher change needs hardware evidence that one shard drops to `6G/7G`, hold a real `rustc` process open on a FIFO rather than starting a second `cargo` build: `heavy-cargo.sh` refuses bare `cargo` builds, and a second `scripts/heavy` waits on `local/heavy.lock` instead of overlapping the active shard ([#657](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/657), PR #669). `scripts/heavy` checks for competitors with `pgrep -a -x rustc` across its 3-second retry loop. Running `rustc` directly outside `scripts/heavy` avoids `local/heavy.lock` and is admitted by `heavy-cargo.sh`; keeping the FIFO under gitignored `local/verification/` avoids dirtying the watched checkout (`checkout-in-use`).

For shard `K` (`2` or `3`), start the held `rustc` after shard `K−1` prints its `scripts/heavy: memory scope ` line and stop it after shard `K` prints its own, so shard `K−1` stays in `10G/12G` and any later shard returns to `10G/12G`. For shard `1`, start the held `rustc` before shard `1` takes the lock—either before launching `scripts/native-shards` (which also puts admission and `prune-verification` in `6G/7G`) or after `prune-verification`'s `scripts/heavy: memory scope ` line in `$run/run.log`—and stop it after `$run/shard-1/run.log` prints `scripts/heavy: memory scope `.

```bash
run=/path/to/native-shards.XXXXXX shard=2
run="$run" shard="$shard" bash -euo pipefail <<'EOF'
  ((shard == 2 || shard == 3)) || { echo 'use shard=2 or shard=3' >&2; exit 2; }
  main=$(dirname -- "$(git rev-parse --path-format=absolute --git-common-dir)")
  mkdir -p -- "$main/local/verification"
  tmp=$(mktemp -d -- "$main/local/verification/provoke-6g.XXXXXX")
  fifo=$tmp/stdin.fifo
  pid=
  cleanup() {
    if [[ -n $pid ]]; then
      kill "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
    fi
    exec 3>&- 2>/dev/null || true
    rm -f -- "$fifo"
    rmdir -- "$tmp" 2>/dev/null || true
  }
  trap cleanup EXIT
  trap 'exit 130' INT
  trap 'exit 143' TERM

  prev=$((shard - 1))
  deadline=$((SECONDS + 2400))
  until grep -q '^scripts/heavy: memory scope ' "$run/shard-$prev/run.log" 2>/dev/null; do
    ((SECONDS < deadline)) && [[ ! -f $run/exit ]] || exit 1
    sleep 2
  done

  mkfifo -- "$fifo"
  exec 3<>"$fifo"
  rustc --crate-name competing -o /dev/null - <&3 >/dev/null 2>&1 &
  pid=$!

  until grep -q '^scripts/heavy: memory scope ' "$run/shard-$shard/run.log" 2>/dev/null; do
    ((SECONDS < deadline)) && [[ ! -f $run/exit ]] && kill -0 "$pid" 2>/dev/null || exit 1
    sleep 1
  done
EOF
```

Keep the `EXIT` cleanup trap so an interrupted provoker stops `rustc` and removes the FIFO directory; a stray `rustc` left running would keep later `scripts/heavy` runs at `6G/7G`. This method proves `scripts/heavy`'s real `6G/7G` scope choice and reason line, `--check-scope` lowering four workers to two, and a real two-worker Vulkan shard. It does not prove memory pressure from a real competing build.

## Serial diagnosis and fallback

On a capture timeout, missing selector or renderer out-of-memory exit, keep the failed run, including the harness logs and any retained seat replies. If the failed test's output names a retained runtime log, read it to diagnose the app exit. From the same candidate, confirm the exact name with `scripts/heavy scripts/native --list` and set `name` to that selector. Keep the exact rerun's console output and exit status so an early refusal leaves a record even before the harness creates logs.

```bash
main=$(dirname -- "$(git rev-parse --path-format=absolute --git-common-dir)")
mkdir -p -- "$main/local/verification"
diagnosis=$(mktemp -d -- "$main/local/verification/native-diagnosis.XXXXXX")
status=0
CUBA_NATIVE_EVIDENCE="$diagnosis" scripts/heavy scripts/native --test-threads=1 --exact "$name" \
  >"$diagnosis/run.log" 2>&1 || status=$?
printf '%s\n' "$status" >"$diagnosis/exit"
```

For complete fallback evidence, start a fresh `scripts/native-shards` sequence with the same revision, cards and renderer at the next lower setting: two workers after a timeout or renderer out-of-memory exit at four, one worker after one at two. Report it separately from the failed attempt. A pass supports the result at its own worker count only.

Record a four-worker run that ends in a capture timeout or a renderer out-of-memory exit in the delivery's PR: two deliveries with one return the default to two workers until the cause is inspected ([#605](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605)).

The count started again on 2026-12-25, when the two deliveries that counted until then, #636 and #759, had been inspected ([#738](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/738)). #759's suite met poker-unfolded's windows ([Taking turns on the graphics card](#taking-turns-on-the-graphics-card)), as did those of #561 and #737, whose failed shards ran two apps. #636's shard ran four apps in a `6G/7G` scope and, by inference from the journal, reached that limit; since [#657](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/657) such a shard runs two. The [#252](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/252#issuecomment-7226100633) timeout came from a four-at-once `scripts/native` run ([PR #274](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/274)), before the shard launcher existed.
