# Parallel agent work

Several agents can share this machine at once: implementers in their own worktrees, a merger, an orchestrator. They share memory, disk, the GPU and the art editors. These rules keep them from overwriting, starving or freezing each other. The owner's terminal is in the same memory budget, so a runaway job freezes the owner too.

## Checkouts

The main checkout stays on `main`. Commit, switch branches and edit tracked files only in a worktree under `local/worktrees/<branch>`.

For a claim about a commit, read the file at that revision with `git show <sha>:<path>` (for example, `git show bbc49c1:README.md`). For a claim about working files, set the command’s working directory to the assigned worktree, including for reads before or after a check.

After the production merge, pull `main` from the main checkout. Apply the "Disk" checks before cleanup. Use `git worktree remove local/worktrees/<branch>` for a worktree in scope. Use `git branch -d <branch>` for a local branch in scope after removing its worktree. A shell still inside the removed worktree loses its working directory and refuses the next command.

## Builds

- **Private target.** Each worktree builds into its own `CARGO_TARGET_DIR=<main checkout>/local/target-<branch>`, with the branch's slashes as dashes; `scripts/heavy` sets it. In a shared target the last build's `cuba-libre` and test binaries replace another worktree's, so a native run can execute another branch's code. Before trusting a native result, confirm that its test list includes a test only your branch has.
- **Disk.** Each target costs about 4 GB; during #58 about 18 of them filled the disk. A merger or review-fix agent reuses the target of the ticket it continues once that ticket's agent has finished. After handoff, whoever merges the ticket checks that its worktree is clean, its branch is merged, the merged tree passed its check, and retained evidence is present. Remove the worktree, branch and finished targets within the owner's recorded cleanup scope. Keep a warm target for the next ticket, merger or review-fix agent. The orchestrator owns the final cleanup within that same scope.
- **Keeping native evidence.** A native suite's captures take about 1 GB. Before returning the worktree, the implementer names the passing run directories (all passing shards when sharded) in the existing private handoff, plus the path and purpose of any unique before/after image or failure evidence the handoff relies on. If a retained image is a copy, compare its SHA-256 with the original. At ticket close, add the final passing runs and verify the listed evidence is present before pruning superseded runs from that ticket's branch. Move unique evidence out of a directory being pruned and update its handoff path first. Evidence of tickets closed on or before 2026-11-24 is deleted only after asking the owner.
- **Warm targets.** The warm target that stays after a merge also starts the next ticket's build. The orchestrator moves it to `<main checkout>/local/target-<next branch>` before that branch's first build, or copies it (`cp -a`) there for each of several tickets that start together. When a target was last used from another checkout, or has no stamp yet, `scripts/heavy` discards this crate's build, so it alone recompiles: Cargo trusts file times, and in #166 a copied target served another branch's binary as fresh. A probe's target moves the same way to the ticket implemented next. If no ticket follows, apply the cleanup scope under "Disk". The brief names those tickets' branches, since the path follows the branch name.
- **One target for tickets in turn.** When a spec's tickets run one at a time, its brief names one target, `<main checkout>/local/target-spec-<N>`. Every agent of the spec puts `CARGO_TARGET_DIR=<that path>` before its heavy commands, which `scripts/heavy` honours. The orchestrator applies the cleanup scope under "Disk" at the end.
- **Merged branches.** A ticket branch has no upstream, so `git branch -d` compares it with the branch of the checkout it runs in. For a branch in the recorded cleanup scope, run that command from the integration worktree after removing the ticket's worktree. The integration branch contains the ticket before it reaches `main`.
- **Breakage checks.** Commit before breaking anything for a failure check, so a restore can only undo the breakage. Restore with `git checkout HEAD -- <path>`, which also undoes a staged breakage and gives the file a fresh mtime. A saved copy put back with `mv` or `cp -p` brings its older mtime, so Cargo sees the source as unchanged since the broken build and reuses its binaries: #94's green run failed with the breakage's own lines. Confirm `git status` shows no change before the green run.
- **Native timing.** The runner prints a timing directory when it reaches native test execution. `--help`, `--list` and `--inputs` are informational. See [native-tests.md](native-tests.md#regression-catalogue) for reading the results.
- **Heavy lock.** Every cargo build, `scripts/check`, test run and native suite runs alone, in a fresh memory scope, through `scripts/heavy` from the checkout it is for:

  ```sh
  scripts/heavy cargo test --locked --test integration seat_brief::
  scripts/heavy scripts/check
  ```

  It opens a `systemd-run` memory scope, takes `<main checkout>/local/heavy.lock`, and sets the worktree's private target. Stderr names the checkout when it starts waiting and reports elapsed wait time on every acquisition. Run one command per call and release the lock before editing or thinking.
- **Native suite.** `CUBA_TEST_CARDS=… scripts/heavy scripts/native` runs four apps at once. Before the full suite, use `df -h` on the volumes that hold the Cargo target and native evidence. Allow for build growth and captures, and use **Disk** above to reclaim inactive targets within the recorded cleanup scope if space is tight. Build first because a foreground command counts lock wait and compilation toward its 10-minute cap.
  For serial verification, use `--test-threads=1` with `--shard 1/3`, `2/3` and `3/3`. Start each shard in its own background execution session with its own log and exit status. Use the [detached launch recipe](#detached-native-shards) when the command session can end before a shard completes. Start the next shard after the current one exits. If a session is interrupted, keep its log and rerun that shard in a fresh session.
  The 102 regressions at `52b321a` took 22m 32s of serial runner time on an NVIDIA GeForce RTX 2080 Ti (Vulkan), excluding lock waits. A passing unfiltered run or all three passing shards with the same `suite inputs: <hash>` record cover that fingerprint. Compare the record with `scripts/native --inputs` in a later checkout. The command exits unsuccessfully when changed suite files prevent a fingerprint. A changed card, renderer or environment needs a new run.
- **Capture timeout.** Retain the failed capture's seat reply and rerun the named regression at the same revision with `--test-threads=1 --exact NAME`. If it passes, use all three serial shards for full-suite evidence. Start serial on a machine that previously timed out under comparable capture conditions. [#252](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/252#issuecomment-7226100633) records the four-app timeout and serial result.
- **Native memory.** Four apps together took up to 5.6 GiB of anonymous memory, under the scope's 6 GiB (#190), and each takes up to 1.8 GB of graphics memory (#187). Figures go here: a changed byte of any file the suite inputs hash, such as a comment of `scripts/native`, voids earlier passes.
- **Waiting for a quiet machine.** Before a timed native run, the script that waits for other sessions' builds to end prints the load and what holds it each minute, and the agent says what it waits for.
- **Native evidence.** From a worktree, `scripts/native` writes to `<main checkout>/local/verification/native/<branch>/<revision>-<time>-<suffix>/`, or `<revision>-dirty-<time>-<suffix>/` from a tree that differs from the revision, and prints that path. Anything else a worktree keeps under its own `local/` is deleted with it: move it out before `git worktree remove`.
- **A native app holds the lock.** The `cuba-libre` a native test launches inherits the heavy lock and keeps it until it quits, or until its seat ends it after 30 minutes without a request. So a test keeps its app's socket directory alive until the app is dropped, on a failing path too: build the directory before the app, and return the two from a helper as one `NativeRun` (`tests/native.rs`), which drops the app first so its `quit` still reaches the socket. In #145 a failing probe removed the socket first, and its app held the lock for half an hour.
- **Who holds the lock.** If a heavy command waits while no build runs, run `fuser -v local/heavy.lock` in the main checkout: `flock` is a waiting command, `exe` is an app, and `readlink /proc/<pid>/cwd` gives a process's checkout.
- **Stopping a heavy command.** `scripts/heavy --stop`, from the checkout whose command it was, ends every heavy command of that checkout, running or waiting, and any app they left, another session's included. Run it after stopping a background heavy command, whose scope may outlive it. For a checkout that is gone, `/proc/<pid>/cgroup` names the process's `run-cuba-heavy-*` scope; stop that with `systemctl --user stop`.

### Detached native shards

From the candidate worktree, set `CUBA_TEST_CARDS` as in the [native test guide](native-tests.md) and run the block for one shard at a time. Set `shard` to 2 and then 3 for the later launches. Pass any target, renderer or evidence overrides your native run uses with additional `--setenv=NAME=VALUE` flags.

```bash
shard=1
mkdir -p local/verification &&
run=$(mktemp -d "$PWD/local/verification/native-shard-$shard.XXXXXX") &&
systemd-run --user --collect --property=Type=exec --unit="${run##*/}" \
  --working-directory="$PWD" \
  --setenv="PATH=$PATH" --setenv="CUBA_TEST_CARDS=${CUBA_TEST_CARDS:?set the card directory}" \
  /bin/bash -c '
    status=0
    scripts/heavy scripts/native --test-threads=1 --shard "$1/3" >"$2/run.log" 2>&1 || status=$?
    printf "%s\n" "$status" >"$2/exit.tmp" && mv -- "$2/exit.tmp" "$2/exit" || exit 1
    exit "$status"
  ' bash "$shard" "$run"
```

The user service keeps running after the launching shell exits. The launcher reports whether the service started. Read `$run/exit` for the shard's exit status and `$run/run.log` for the result. A passing shard with unchanged inputs also logs its `suite inputs:` record. If the unit has ended without an exit file, check `journalctl --user -u "${run##*/}.service"` for the interruption. Retain the logs with the run evidence before removing the worktree.

## Art editors and Blender

Give the Craft MCP editors to one ticket at a time. Why, their write root and the move into a worktree are in [art-tools.md, "File boundaries"](art-tools.md#file-boundaries). Blender jobs take their own lock and memory scope, as described in [art-tools.md, "Blender from Claude Code"](art-tools.md#blender-from-claude-code).

## Briefs and ledgers

- **Briefs.** An orchestrator's per-spec brief lives under `local/handoffs/<spec>/`, is filled in from `.claude/skills/implement-spec/BRIEF.md`, and points here rather than restating these rules. Anything a brief learns that holds beyond its own spec belongs in this file.
- **Ledgers.** Count an appetite or allowance ("N active agent-hours") as wall-clock time since the activation comment, the owner's reading recorded in [#58's ledger correction](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/58#issuecomment-6942223994). Parallel agents' hours overlap, so their sum overstates the time spent. Compute the figure each time you state it. Time spent waiting for the owner counts; a pause the owner orders does not ([#197](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/197#issuecomment-7182212395)), so subtract each pause from its start to the resumption, both recorded on the spec:

  ```sh
  start=$(gh api repos/joeloverbeck/cuba-libre-unfolded/issues/comments/<activation comment id> --jq .created_at)
  echo "$(( ($(date -u +%s) - $(date -ud "$start" +%s)) / 60 )) minutes since activation, at $(date -u +%H:%MZ)"
  ```
