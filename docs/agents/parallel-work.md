# Parallel agent work

Several agents can share this machine at once: implementers in their own worktrees, a merger, an orchestrator. They share memory, disk, the GPU and the art editors. These rules keep them from overwriting, starving or freezing each other. The owner's terminal is in the same memory budget, so a runaway job freezes the owner too.

## Checkouts

The main checkout stays on `main`. Commit, switch branches and edit tracked files only in a worktree under `local/worktrees/<branch>`. In Claude Code, `.claude/hooks/main-checkout.sh` refuses an edit to a path there that Git does not ignore. After a shell command it reports a switch away from `main`, a commit `origin/main` lacks, and each such path that changed while the command ran. In Antigravity sessions, `.agents/hooks.json` routes `edit_file` and `write_file` through `.agents/hooks/main-checkout.sh` for the same PreToolUse refusal (post-command shell drift reporting stays Claude Code-only).

For a claim about a commit, read the file at that revision with `git show <sha>:<path>` (for example, `git show bbc49c1:README.md`). For a claim about working files, set the command’s working directory to the assigned worktree, including for reads before or after a check. Enter a worktree with a relative `cd local/worktrees/<branch> && scripts/heavy ...` prefix rather than an absolute checkout path so prefix-matched command approvals do not pause unattended runs. If the sandbox blocks `.git` writes (`git worktree`, `git commit`, `git branch`, `git pull`), request host execution for that command and reuse host execution for later `.git` writes in that session.

After the production merge, pull `main` from the main checkout. Apply the "Disk" checks before cleanup. Use `git worktree remove local/worktrees/<branch>` for a worktree in scope. Use `git branch -d <branch>` for a local branch in scope after removing its worktree. A shell still inside the removed worktree loses its working directory and refuses the next command.

## Builds

- **Private target.** Each worktree builds into its own `CARGO_TARGET_DIR=<main checkout>/local/target-<branch>`, with the branch's slashes as dashes; `scripts/heavy` sets it. In a shared target the last build's `cuba-libre` and test binaries replace another worktree's, so a native run can execute another branch's code. Before trusting a native result, confirm that its test list includes a test only your branch has.
- **Disk.** Each target costs about 4 GB; during #58 about 18 of them filled the disk. A merger or review-fix agent reuses the target of the ticket it continues once that ticket's agent has finished. After handoff, whoever merges the ticket checks that its worktree is clean, its branch is merged, the merged tree passed its check, and retained evidence is present. Remove the worktree, branch and finished targets within the owner's recorded cleanup scope. Reclaim finished Cargo targets with `CARGO_TARGET_DIR=<target> cargo clean --manifest-path Cargo.toml` (works inside the sandbox, removes `<target>` itself with no follow-up `rm -r`, and avoids recursive `rm` denials). Keep a warm target for the next ticket, merger or review-fix agent. The orchestrator owns the final cleanup within that same scope.

  Put packaged playtest/review binaries under `local/review/issue-<N>-playtest/`, never inside `local/handoffs/` (keep `local/handoffs/` text-only so handoff notes never mix with ~450 MiB compiled executables), and remove closed-issue `local/review/issue-<N>-playtest/` packages at closeout.
- **Warm targets.** The warm target that stays after a merge also starts the next ticket's build. The orchestrator moves it to `<main checkout>/local/target-<next branch>` before that branch's first build, or copies it (`cp -a`) there for each of several tickets that start together. When a target was last used from another checkout, or has no stamp yet, `scripts/heavy` discards the builds of the game and, where the checkout has it, `cuba-dev`, so they alone recompile: Cargo trusts file times, and in #166 a copied target served another branch's binary as fresh. A probe's target moves the same way to the ticket implemented next. If no ticket follows, apply the cleanup scope under "Disk".

  The brief names those tickets' branches, since the path follows the branch name. To find an unused warm target from the main checkout, compare `ls -dt local/target-*` against `git worktree list`, falling back to the last ticket's activation handoff under `local/handoffs/` when needed. For tabletop or native tickets, prefer the newest unused target that already holds `debug/cuba-libre` (`ls -dt local/target-*/debug/cuba-libre`) rather than a doc or retro target that reused `scripts/check` phases without building tabletop artifacts (#687 retro). Check the executable path printed by Cargo in a retained test log. The native test binary can live under `debug/build/cuba-libre-unfolded/<hash>/out/`. If a refactor needs fixed-point rules checks and has no reusable warm target, run those checks before building the native asset admission tool. The [implement skill](../../.claude/skills/implement/SKILL.md) has it record its Cargo target and its verified `CUBA_TEST_CARDS` directory.
- **One target for tickets in turn.** When a spec's tickets run one at a time, its brief names one target, `<main checkout>/local/target-spec-<N>`. Every agent of the spec puts `CARGO_TARGET_DIR=<that path>` before its heavy commands, which `scripts/heavy` honours. The orchestrator applies the cleanup scope under "Disk" at the end.
- **Merged branches.** A ticket branch has no upstream, so `git branch -d` compares it with the branch of the checkout it runs in. For a branch in the recorded cleanup scope, run that command from the integration worktree after removing the ticket's worktree. The integration branch contains the ticket before it reaches `main`.
- **Breakage checks.** Commit before breaking anything for a failure check, so a restore can only undo the breakage. Run the probe with `scripts/breakage RECEIPT FILE COUNT -- scripts/heavy cargo test …`, whose header gives its forms and receipt, with RECEIPT under the main checkout's `local/verification/issue-<N>/`, and cite the receipt in the handoff: a reviewer reads the probe there rather than taking a handoff's word (#666). It restores with `git checkout HEAD -- <path>`, which also undoes a staged breakage and gives the file a fresh mtime; in Antigravity sessions, run `scripts/breakage` with `BypassSandbox: true` because that restore writes `.git`'s index (#673 retro). A saved copy put back with `mv` or `cp -p` brings its older mtime, so Cargo sees the source as unchanged since the broken build and reuses its binaries: #94's green run failed with the breakage's own lines.
- **Before/after measurements.** Before editing, build the base and copy the binary you will measure under `local/verification/issue-<N>/`. Time built binaries under `scripts/heavy /usr/bin/time -v`, not a `cargo run` that may compile first. Give both runs identical arguments, output paths included, since a command's summary can print them ([#578](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/578)).
- **Heavy lock.** Every cargo build, `scripts/check`, test run and native suite runs alone, in a fresh memory scope, through `scripts/heavy` from the checkout it is for:

  ```sh
  scripts/heavy cargo test --locked --test integration -- seat_brief::
  scripts/heavy scripts/check
  ```

  It opens a `systemd-run` memory scope, takes `<main checkout>/local/heavy.lock`, and sets the worktree's private target. Stderr names the checkout when it starts waiting and reports elapsed wait time on every acquisition. Run one command per call and release the lock before editing or thinking. It runs the configured rustc wrapper, such as sccache, through `scripts/rustc-unlocked`, so a compiler server the wrapper starts does not hold the lock. When the wrapper is sccache and no server is listening, it first starts one in a transient user service unit of its own (with Cargo's `[env]` `SCCACHE_*` settings, `SCCACHE_IDLE_TIMEOUT=0` when unset, and a post-wait refresh if the server stopped while waiting for the lock; `sccache --stop-server` with the same endpoint ends it). A server started during the command instead stays in the command's scope until it idles out, and `scripts/checkout-runs` lists the checkout busy until then; `scripts/heavy --stop` ends it.
  The scope opens at 6G/7G (`MemoryHigh`/`MemoryMax`). With the lock held, it raises the scope to 10G/12G when no other cargo or rustc runs on the machine and at least 16 GB are available (the owner's ruling of 2026-11-18). Its stderr names the scope chosen and why.
  If the sandbox denies access to the user systemd bus, request host execution for the same `scripts/heavy` command. For later scoped runs in that session, request host execution directly. In Antigravity sessions, `scripts/heavy`, `scripts/native`, `scripts/detached`, `scripts/native-shards`, `scripts/route-diff`, and `scripts/breakage` need host execution (the user systemd bus for scopes, services, or status queries; `.git` writes for `scripts/route-diff` and `scripts/breakage`) and run directly with `BypassSandbox: true`. `scripts/heavy` refuses to build in the main checkout while any linked worktree outside `local/worktrees/route-diff/*` exists (skipped when `CUBA_ALLOW_MAIN_BUILD=1`, `CARGO_TARGET_DIR`, or `CI` is set), and `scripts/native --changed-since REV` fails fast before entering `scripts/heavy` (outside `CUBA_HEAVY_SCOPE`/`CI`) when `REV` matches clean `HEAD` (#552 retrospective).
  In Claude Code sessions, the project's `PreToolUse` hook `.claude/hooks/heavy-cargo.sh` refuses a Cargo command that can build, other than `cargo install`, unless `scripts/heavy` or `scripts/detached` runs it (build-free subcommands such as `cargo fmt`, `clean`, `update` and `metadata` run bare inside the sandbox); its header states what it reads and misses. In Antigravity sessions, `.agents/hooks.json` routes `run_command` through `.agents/hooks/heavy-cargo.sh` to enforce the same hook.
- **Manifest changes.** After adding or changing a dependency in `Cargo.toml`, run `cargo update -w --offline` in the worktree before the next heavy command. It records the manifest's change and any new crates in `Cargo.lock` without upgrading other packages. `--offline` needs the new crates in Cargo's cache already; drop it otherwise. When `scripts/heavy` finds the target unstamped or stamped for another checkout, it runs `cargo clean --locked`, which refuses while the lockfile is out of date (#369).
- **Older trees.** `scripts/route-diff` runs this checkout's `scripts/heavy` in a worktree at its base revision, so the scripts must work in a tree that predates the change. A change to the workspace layout or the package names (#575) checks each `cargo` argument the scripts add against the base tree's manifests, the root's and each member's (`git show BASE:Cargo.toml`, `git show BASE:tools/Cargo.toml`): Cargo refuses `-p` for a package the tree lacks. In #575 the first candidate's target clean named `-p cuba-dev` unconditionally; its `scripts/check` passed, and review found the defect.
- **Who holds the lock.** If a heavy command waits while no build runs, run `fuser -v local/heavy.lock` in the main checkout: `flock` is a waiting command, `exe` is an app, `sccache` is a compiler-cache daemon that inherited the lock descriptor, and `readlink /proc/<pid>/cwd` gives a process's checkout.
- **Stopping a heavy command.** `scripts/heavy --stop`, from the checkout whose command it was, ends that checkout's heavy commands and any apps they left. After interrupting a foreground or background run, let its remaining scope stop and release the lock before starting a replacement there. Commands in other checkouts have their own scopes and can then acquire the lock. If the checkout is gone or its other work should continue, identify the surviving process as above. Read its `run-cuba-heavy-*` scope in `/proc/<pid>/cgroup` and stop that specific scope with `systemctl --user stop`.
- **Corrupt incremental cache.** After a power cut or host crash, the next build can fail inside the compiler: `warning: corrupt incremental compilation artifact found at <target>/debug/incremental/…`, then `error: internal compiler error: …: failed to load disk-cached value for green node …`. rustc's warning adds that incremental compilation "may not deal well with OS crashes". The shutdown caused it, not the candidate, so classify it as infrastructure under `OPS-3`. Remove only that target's incremental cache and rerun the same check; `cargo clean` would discard the rest of the warm target too. With `target` set to the affected target, run:

  ```sh
  rm -rf -- "${target:?}/debug/incremental"
  ```

  The affected target is the one the warning's path names. `scripts/heavy` chooses it as `CARGO_TARGET_DIR` when set; otherwise the worktree's `<main checkout>/local/target-<branch>` (**Private target**), or Cargo's default `<main checkout>/target` in the main checkout. If the sandbox denies the recursive removal, request host execution for that command. In #657 a power cut left this failure, and removing the target's `debug/incremental` let the next check pass.

### Native runs

Read these when a ticket builds or runs the native suite (`scripts/native`, `scripts/native-shards`); the bullets above cover every build.

- **Native suite.** `CUBA_TEST_CARDS=… scripts/heavy scripts/native` runs four apps at once. Before the full suite, use `df -h` on the volumes that hold the Cargo target and native evidence. Allow for build growth and captures, and use **Disk** above to reclaim inactive targets within the recorded cleanup scope if space is tight. Build first because a foreground command counts lock wait and compilation toward its 10-minute cap.
  For a complete run use the [detached shard launcher](#detached-native-shards). To retry an interrupted shard, retain its log and run `scripts/heavy scripts/native --test-threads=1 --shard K/3` in a fresh session with the same inputs.
  The 125 default regressions at `5d9af48` took 28m 42s and 30m 03s of serial runner time in two runs, and 15m 36s with two app workers, on an NVIDIA GeForce RTX 2080 Ti (Vulkan), excluding lock waits (#316). The 129 at `168c205` took 14m 50s with two and `WGPU_BACKEND=vulkan` (#298's delivery, analysed in #317). The 186 took 13m 20s and 13m 12s at `c6a11692` and 13m 16s at `abd74df9` with four, in three shards ([#605](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605)). A passing unfiltered run or all three passing shards with the same `suite inputs: <hash>` record cover that fingerprint. Compare the record with `scripts/native --inputs` in a later checkout. Delivery PRs usually quote the full hash of the run they record, so `gh pr list --state merged --search <hash>` finds them. A PR that quotes no hash does not appear. The command exits unsuccessfully when changed suite files prevent a fingerprint. A changed card, renderer or environment needs a new run.
  A changed byte of any file the suite inputs hash, a comment in `src/` or `tests/` included, voids earlier passes. That is why a delivery's complete suite runs on the reviewed head ([Tickets and deliveries](native-tests.md#tickets-and-deliveries)): in #368 a review fix stopped one started during review.
  `scripts/check`, `scripts/check-native-fixtures` and the two tools that only read finished evidence, `scripts/native-compare` and `scripts/native-composition`, sit outside the hardware fingerprint. When those files change, run the repository and hosted checks on the reviewed head. Reuse hardware evidence only with matching fingerprints, cards, renderer and environment.
- **Native evidence.** From a worktree, `scripts/native` writes to `<main checkout>/local/verification/native/<branch>/<revision>-<time>-<suffix>/`, or `<revision>-dirty-<time>-<suffix>/` from a tree that differs from the revision, and prints that path. Anything else a worktree keeps under its own `local/` is deleted with it: move it out before `git worktree remove`.
- **Keeping native evidence.** An uncompacted complete native suite writes about 2.6 GiB (captures plus `.jsonl` seat replies). To bound disk use under `EVID-8`, `scripts/native-shards` drops passing-shard PNG captures by default and packs each passing shard's remaining test evidence into `shard-N/evidence.tar.zst` (keeping `run.log`, `exit`, and `timing-*/` unpacked so `scripts/native-compare`, `scripts/detached --wait`, and `cuba-dev native-table-diff` work directly), bringing a passing complete run under the **100 MiB** `EVID-8` per-run ceiling. Pass `--keep-captures` or set `CUBA_NATIVE_KEEP_CAPTURES=1` to leave captures and test directories unpacked (for example when a ticket needs before-and-after images from a complete run). A failing or interrupted shard keeps every capture, seat reply, and runtime log unpacked. Focused `scripts/native` runs keep PNG captures and replies unpacked by default for Foundation 3 visual inspection and exact review.

  Before returning a worktree, the implementer names the passing run directories (or compacted shard run) in the existing private handoff, plus the path and purpose of any unique before/after image or failure evidence the handoff relies on. Drop `native-shards.<id>` path citations for superseded or interrupted shard runs from `local/handoffs/` once a clean replacement passes so `prune-verification` can reclaim their unpacked captures instead of pinning them (#687 retro). If a retained image is a copy, compare its SHA-256 with the original. Pin any run directory that automated pruning must keep even without a `local/handoffs/` citation by placing a `.keep` file inside it. A baseline that later tickets audit, including its per-test evidence roots, is kept under the main checkout's `local/verification/`, never in `/tmp`, which empties at reboot. #309's per-test roots are in `local/verification/issue-309/baseline-record/per-test/`.

  `scripts/native-shards` automatically prunes superseded passing runs under `local/verification/native-shards/` at launch (inside `scripts/heavy`), leaving failing runs untouched. To prune merged/gone-branch focused runs under `local/verification/native/`, stale `check.*`/`ci-*`/`native-diagnosis.*` directories (older than 7 days by default, `--older-than-days N`), or old unreferenced failing shard runs (`--include-failed`), run `scripts/heavy cargo run --locked --quiet -p cuba-dev -- prune-verification` (dry-run by default; pass `--apply` to delete). From the main checkout while unrelated worktrees exist, invoke an existing target's `debug/cuba-dev prune-verification` directly (or pass `CARGO_TARGET_DIR` pointing only to an unused warm target—never an active worktree's target, which `scripts/heavy` would clean and re-stamp for `main`).

  Pruning always protects the latest passing `main` run, the current branch's latest passing run, active detached services, any run cited under `local/handoffs/`, `.keep` markers, `local/verification/check-passes/`, and named baselines (`local/verification/issue-309/baseline-record/`). The declared `EVID-8` disk ceilings are **100 MiB per passing complete shard run** and **15 GiB steady-state total under `local/verification/` outside named baselines**; exceeding either prints an `EVID-8` warning without hard-failing a debug run.
- **Native timing.** The runner prints a timing directory when it reaches native test execution. `--help` and `--list` run no test, but they build the test binaries: outside `scripts/heavy` the runner reruns itself through it, as every other request does. CI, which has no user systemd, runs it in place. `--inputs` reads only Git and answers in place. See [native-timing.md](native-timing.md#comparing-complete-runs) for reading the results.
- **Native memory.** Four apps together took up to 5.6 GiB of anonymous memory, under the scope's 6 GiB (#190), and each takes up to 1.8 GB of graphics memory (#187). In #605's three complete four-worker shard runs, sampled every 5 s, a shard's scope held up to 5.5 GiB of anonymous memory and its `memory.peak` reached 6.8 GiB, with no `high` event in the 10G/12G scope all three got, and the card held up to 8.0 GiB of its 11.0 GiB, the desktop included.
  In #553, a four-worker shard run that fell back to `6G/7G` while a competing `cargo` job ran OOM-killed six Vulkan apps in shard 2; `scripts/heavy` now exports `CUBA_HEAVY_MEMORY_SCOPE`, and `scripts/native-shards` runs a four-worker shard that enters a `6G/7G` scope with two app workers ([#657](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/657#issuecomment-7814362510), [Detached native shards](#detached-native-shards)). Figures go here rather than in a comment of `scripts/native`, whose every byte the suite inputs hash (**Native suite** above).
- **Waiting for a quiet machine.** Before a timed native run, the script that waits for other sessions' builds to end prints the load and what holds it each minute, and the agent says what it waits for. `scripts/native-shards` records the load and the three busiest processes at its own launch ([Tickets and deliveries](native-tests.md#tickets-and-deliveries)).
- **A native app holds the lock.** The `cuba-libre` a native test launches inherits the heavy lock and keeps it until it quits, or until its seat ends it after 30 minutes without a request. So a test keeps its app's socket directory alive until the app is dropped, on a failing path too: build the directory before the app, and return the two from a helper as one `NativeRun` (`tests/native.rs`), which drops the app first so its `quit` still reaches the socket. In #145 a failing probe removed the socket first, and its app held the lock for half an hour.
- **Capture timeout.** Follow the [serial diagnosis and fallback](#serial-diagnosis-and-fallback).

### Detached local checks

Start a long check from its clean candidate checkout with `scripts/detached`, which runs `scripts/heavy` with its arguments as a user service and prints the service, the evidence directory and the wait command described below. The service survives the launching shell while the user systemd manager stays active. It uses the existing heavy lock and memory scope. The wait command prints the granted memory allowance and any competing build recorded at admission while the check is active.

Keep that checkout fixed until the check ends: while `scripts/checkout-runs` lists a run reading it (any `scripts/heavy` command for it, a detached check or a native shard run), the pre-commit hook refuses a commit there. In Claude Code, `.claude/hooks/checkout-in-use.sh` also refuses an Edit, Write or NotebookEdit to any of its files Git does not ignore. In Antigravity sessions, `.agents/hooks.json` routes `edit_file` and `write_file` through `.agents/hooks/checkout-in-use.sh` and `run_command` through `.agents/hooks/checkout-in-use-shell.sh` for the same PreToolUse refusals.

When `scripts/checkout-runs` lists only a native shard run (`native-shards.*`, no `cuba-check.*`, and at most one `run-cuba-heavy-*` scope for the active shard), `.claude/hooks/checkout-in-use.sh` allows edits and writes to paths excluded from `scripts/native --inputs` (such as `docs/`, `*.md`, and `scripts/check-native-fixtures`), unless the path or its resolved target is hashed ([#673](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/673)). Detached checks (`cuba-check.*`), standalone `scripts/heavy` runs, and mixed check+shard runs keep full-checkout refusals.

Before a Bash command runs, `.claude/hooks/checkout-in-use-shell.sh` splits it into simple commands and refuses the first one shaped like an edit that may reach such a checkout. The shapes are a perl program file, in-place perl or `sed`, `cargo fmt` without `--check`, `patch` without `--dry-run`, and git `checkout`, `switch`, `restore`, `reset`, `merge`, `rebase`, `cherry-pick`, `revert`, `pull`, `am`, `stash` (not `list` or `show`) or `apply` (not `--check` or a summary without `--apply`).

A command reaches the checkout when it runs there, before or after any `cd` (a `cd` may fail or run apart), when a word names a path there, globs expanded, or when a word holds a `$` or backquote expansion whose value the hook cannot know. An in-place perl or `sed` with no `cd` before it, whose named files are all git-ignored or outside the checkout (or, during a shard-only run as above, outside `scripts/native --inputs`), may run. So may a simple command with `CUBA_EDIT_DURING_RUN=1` assigned before it, for a put-back or a write the hook refuses wrongly. The split is a heuristic biased to refuse, not a shell parser; the report after the command remains the backstop.

The heuristic can miss an edit after a `cd` to an expansion (`cd "$dir"`), one whose command word is split by a line continuation, `cargo fmt` after a global option with a value (`cargo --color always fmt`) or with an attached `--manifest-path=`, and a command after a shell keyword (`if true; then cargo fmt; fi`). It can refuse a here-document whose body holds an edit shape, since it judges each body line as a command, and the override cannot reach those lines: wait for the run, or write the text with the Write tool when its destination is git-ignored (or, during a shard-only run, outside `scripts/native --inputs`), which `.claude/hooks/checkout-in-use.sh` allows.

Other writes are known only after a command runs, so the hook also reports a change to such a file or to the commit when a Bash command ends. It tells each session and subagent, and tells it again only when the state differs from what it was last told or returns after a put-back; it cannot tell whose change it is: one made by a cancelled command, another tool or another session is reported after each one's next command. Put your own change back before the run's next check, keeping a copy outside the checkout, and the run does not end there; a step that read a changed file in the meantime used the change. Leave a change that is not yours to whoever made it. The hook takes a run's checkout as it first sees it, so a change made before then, such as in the command that started the run, counts as part of the run's start. A command started in the background is compared when it starts.

During a shard-only run (`native-shards.*`, no `cuba-check.*`, and at most one `run-cuba-heavy-*` scope), `.claude/hooks/checkout-in-use-shell.sh` keeps a full baseline per run so a later check run does not lose visibility, but compares and reports only `HEAD` and paths hashed by `scripts/native --inputs`. Edits strictly outside the suite inputs stay quiet while `HEAD` is unchanged; a hashed-path or `HEAD` report omits excluded paths and notes that changes outside `scripts/native --inputs` do not end a native shard run. Commits still move `HEAD` and void a shard run, so the pre-commit hook and `HEAD`-move reports stay strict; detached checks (`cuba-check.*`), standalone `scripts/heavy` runs, and mixed check+shard runs keep full-checkout reporting.

A detached check whose revision or files change anyway ends with exit 2, and a native shard run fails. To abandon a run, use `scripts/heavy --stop` from its checkout, and the run records exit 143. `systemctl --user stop` signals only the service's own shell, which waits for the command in its heavy scope; after 90 s systemd kills that shell before it records an exit. Pass any Cargo or Rustup environment overrides from the work brief with `--setenv=NAME=VALUE` before the command.

```bash
scripts/detached scripts/check
```

Run wider focused Vulkan selections from the clean candidate through the same
launcher. Pass the admitted card directory and renderer settings used for the
other runs on that candidate. The example uses the default Vulkan driver.
Forward any `VK_DRIVER_FILES`, `VK_ICD_FILENAMES` or `CUBA_NATIVE_SOFTWARE_VULKAN`
overrides as extra `--setenv=NAME=VALUE` arguments. Substitute the selected
filters and worker count for this example.

```bash
scripts/detached --setenv="CUBA_TEST_CARDS=$CUBA_TEST_CARDS" \
  --setenv="WGPU_BACKEND=${WGPU_BACKEND:-vulkan}" \
  scripts/native --test-threads=2 rally::
```

To be notified when it ends, either pass `--follow` at launch (`scripts/detached --follow scripts/check`, `scripts/detached --follow --ci PR`, or `scripts/native-shards --follow ...`) in a background command so the service detaches and waits in one step, or run the printed `Wait` line as a separate background command with `RUN` the evidence directory. It prints `exit`, the revision and working-tree lines (plus `evidence:` and `runner wall time:` when present for focused native runs) and the end of `run.log`, and exits with the run's status. For a check or CI run, each line it prints from `run.log` that is over 300 bytes is cut to at most 300, ending `... [+N bytes]` for the bytes cut. A failed run whose `run.log` has lines beginning with `error` adds the first of them, up to five, under `first error lines in run.log:`:

```bash
scripts/detached --wait RUN
```

If the waiter reports that it could not query the user service, use the approved host execution route to run the same wait against `RUN`. Its recorded `exit` remains the result of the original run.

After reconnecting to the candidate checkout, find the run even if its launch output is gone. Use the planned revision in place of `git rev-parse` if the checkout has moved.

```bash
main=$(dirname -- "$(git rev-parse --path-format=absolute --git-common-dir)")
revision=$(git rev-parse --verify HEAD)
rg -l -Fx -- "revision: $revision" "$main"/local/verification/check.*/start
```

Identify the run by checkout and start time in `start`. With `run` set to that file's directory, its service is `cuba-${run##*/}.service`. Read `exit` for the command's status. For a delivery pass, require exit `0` and check that `scripts/check` recorded a clean working tree and the same full revision in `run.log`. For nonzero exit, read `run.log`. While `exit` is absent, check `systemctl --user is-active SERVICE`. If the service ended before recording an exit, inspect `journalctl --user -u SERVICE` and treat the result as unverified. After a host OOM, compare the launch time with the kernel journal to distinguish the killed process from the check's outcome.

#### Reusing local `scripts/check` passes (`check inputs`)

`scripts/check` computes and prints a `check inputs: <hash>` fingerprint on every clean-covered run over every covered tracked file plus `rustc -vV`, `cargo -V`, `figcraft-cli --version` (or `absent`), and build-affecting compiler/Cargo environment variables (`RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `RUSTDOCFLAGS`, `RUSTC`, `RUSTUP_TOOLCHAIN`, `CARGO_PROFILE_*`, `CARGO_BUILD_*`), excluding `CARGO_TARGET_DIR` so worktrees share passes ([#611](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/611)). `scripts/check --inputs` prints that fingerprint and exits nonzero when any covered file is dirty or untracked. Reading and writing reuse receipts happen only locally when `CI` is unset.

Only `*.md` files outside the five Markdown files read by tests or covered check phases (`README.md`, `docs/player-instructions.md`, `docs/agents/saves.md`, `docs/agents/seat.md`, `docs/agents/native-catalogue.md`), plus `.claude/`, `.agents/`, `.codex/`, `.githooks/`, `.github/`, `.mcp.json`, and `LICENSE`, sit outside `check inputs`. Everything else—Rust sources, manifests, `scripts/`, non-Markdown `art/` assets, those five Markdown files, and any new file outside the exclusions—is covered by default.

Each clean local full pass writes an atomic receipt under `<main checkout>/local/verification/check-passes/<hash>` (never on a dirty tree, never when covered inputs change mid-run, and never when `CI` is set). When a later local run has clean covered files matching a valid receipt, `scripts/check` runs `source checks` (including all Markdown, link, glossary, rule-pin, and hook checks), prints `check inputs: <hash>` and `reused covered phases from: …`, skips the covered phases (`fmt` through `native caller logs`), and runs the trailing `local targets notice`. A clean reviewed head that reuses covered phases locally satisfies the local delivery check; hosted `Rust checks` runs every phase unconditionally on every PR as the clean-room oracle. Pass `scripts/check --full` (or set `CUBA_CHECK_FULL=1`) to bypass reuse and refresh the recorded pass on a clean tree.

If a check at the 6G/7G limit stops making progress, use `scripts/checkout-runs` from the check's checkout to find its heavy `.scope`. If several commands are listed, match the running command to this check with `systemctl --user status SCOPE`. Set `scope` to that unit and `run` to the check's evidence directory. Append a snapshot to its log while the scope is active, from a new `bash` (Claude Code's Bash tool ignores `set -e`).

```bash
scope="$scope" run="$run" bash -euo pipefail <<'EOF'
  cgroup=$(systemctl --user show --property=ControlGroup --value "$scope")
  if [[ $cgroup != */"$scope" || ! -f $run/run.log ]]; then
    echo 'Active heavy scope or check log missing.' >&2
    exit 1
  fi
  {
    printf 'memory snapshot: %s %s\n' "$(date -Iseconds)" "$scope"
    awk '
      /^check phase: / { phase = $0 }
      END { print phase ? "snapshot " phase : "snapshot phase: no check phase recorded" }
    ' "$run/run.log"
    for metric in memory.high memory.max memory.events memory.pressure; do
      printf '%s\n' "$metric"
      cat -- "/sys/fs/cgroup$cgroup/$metric" || exit 1
    done
  } | tee -a -- "$run/run.log"
EOF
```

If the log shows the command is still waiting for the shared build lock, check the lock holder first. Read `memory.events` and `memory.pressure` together. The `high` count is cumulative. If needed, take a second snapshot to see whether it is still growing. When continued pressure stalls the phase, stop the selected scope with `systemctl --user stop "$scope"` and retry after the competing build exits or memory becomes available. The retained `exit` file gives the run's result.

### Detached native shards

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

With `--test-threads=4`, a shard that `scripts/heavy` leaves at `6G/7G` runs with two app workers rather than ending the run. `scripts/heavy` stays at `6G/7G` when, as the shard takes the lock, another cargo or rustc runs, less than 16 GB is available, or systemd refuses to raise the scope ([Builds](#builds), "Heavy lock"). Each shard decides from its own scope, so a run can read 4, 2, 4 ([#657](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/657#issuecomment-7814362510)). The top-level `run.log` gets a `native shards: shard K/3 ran with 2 app threads (4 requested): memory scope 6G/7G: …` line for each such shard, and a passing run's receipt has `app threads by shard: A, B, C` just before `All three native shards passed.`.

As soon as the printed evidence directory's `run.log` has its header, confirm `check live base: true` for a standalone delivery. If it reads `false`, stop that service and relaunch with `--check-live-base`. Inside the heavy lock for admission and each shard, the service checks the pinned revision and suite inputs around [the live base check](issue-tracker.md#final-base-check). A changed checkout, missing live base or failed lookup ends the sequence at that checkpoint and keeps any earlier shard records. Compare the native suite inputs after updating the candidate to decide whether prior evidence still applies.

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

To cancel, stop the printed service with `systemctl --user stop SERVICE` and retain the top-level log and any shard logs. On a checkout dedicated to this run, use `scripts/heavy --stop` to end any remaining scope. It stops every heavy command in that checkout. On a shared checkout, identify the scope for admission or the shard and stop it with `systemctl --user stop SCOPE`.

#### Provoking a `6G/7G` shard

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

### Serial diagnosis and fallback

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

For complete fallback evidence, start a fresh `scripts/native-shards` sequence with the same revision, cards and renderer at the next lower setting: two workers after a timeout or renderer out-of-memory exit at four, one worker after one at two. Report it separately from the failed attempt. A pass supports the result at its own worker count only. Record a four-worker run that ends in a capture timeout or a renderer out-of-memory exit in the delivery's PR: two deliveries with one return the default to two workers until the cause is inspected ([#605](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605)). The [#252](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/252#issuecomment-7226100633) timeout came from a four-at-once `scripts/native` run ([PR #274](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/274)), before the shard launcher existed.

## Art editors and Blender

Give the Craft MCP editors to one ticket at a time. Why, their write root and the move into a worktree are in [art-tools.md, "File boundaries"](art-tools.md#file-boundaries). Blender jobs take their own lock and memory scope, as described in [art-tools.md, "Blender from Claude Code"](art-tools.md#blender-from-claude-code).

## Briefs and ledgers

- **Briefs.** An orchestrator's per-spec brief lives under `local/handoffs/<spec>/`, is filled in from `.claude/skills/implement-spec/BRIEF.md`, and points here rather than restating these rules. Anything a brief learns that holds beyond its own spec belongs in this file.
- **Ledgers.** Count an appetite or allowance ("N active agent-hours") as wall-clock time since the activation comment, the owner's reading recorded in [#58's ledger correction](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/58#issuecomment-6942223994). Parallel agents' hours overlap, so their sum overstates the time spent. Compute the figure each time you state it. Time spent waiting for the owner counts; a pause the owner orders does not ([#197](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/197#issuecomment-7182212395)), so subtract each pause from its start to the resumption, both recorded on the spec:

  ```sh
  start=$(gh api repos/joeloverbeck/cuba-libre-unfolded/issues/comments/<activation comment id> --jq .created_at)
  echo "$(( ($(date -u +%s) - $(date -ud "$start" +%s)) / 60 )) minutes since activation, at $(date -u +%H:%MZ)"
  ```
