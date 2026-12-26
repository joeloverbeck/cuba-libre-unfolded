# Parallel agent work

Several agents can share this machine at once: implementers in their own worktrees, a merger, an orchestrator. They share memory, disk, the GPU and the art editors. These rules keep them from overwriting, starving or freezing each other. The owner's terminal is in the same memory budget, so a runaway job freezes the owner too.

## Checkouts

The main checkout stays on `main`. Commit, switch branches and edit tracked files only in a worktree under `local/worktrees/<branch>`. In Claude Code, `.claude/hooks/main-checkout.sh` refuses an edit to a path there that Git does not ignore. After a shell command it reports a switch away from `main`, a commit `origin/main` lacks, and each such path that changed while the command ran. In Antigravity sessions, `.agents/hooks.json` routes `edit_file` and `write_file` through `.agents/hooks/main-checkout.sh` for the same PreToolUse refusal (post-command shell drift reporting stays Claude Code-only).

For a claim about a commit, read the file at that revision with `git show <sha>:<path>` (for example, `git show bbc49c1:README.md`). For a claim about working files, set the command’s working directory to the assigned worktree, including for reads before or after a check. Enter a worktree with a relative `cd local/worktrees/<branch> && scripts/heavy ...` prefix rather than an absolute checkout path so prefix-matched command approvals do not pause unattended runs. If the sandbox blocks `.git` writes (`git worktree`, `git commit`, `git branch`, `git pull`), request host execution for that command and reuse host execution for later `.git` writes in that session.

`.claude/settings.json` asks Claude Code to load the main checkout's `CLAUDE.md` alone, without a worktree's copy beside it (`claudeMdExcludes`). On a branch that changes `CLAUDE.md`, read the worktree's own.

After the production merge, pull `main` from the main checkout. Apply the "Disk" checks before cleanup. Use `git worktree remove local/worktrees/<branch>` for a worktree in scope. Use `git branch -d <branch>` for a local branch in scope after removing its worktree. A shell still inside the removed worktree loses its working directory and refuses the next command.

## Builds

- **Private target.** Each worktree builds into its own `CARGO_TARGET_DIR=<main checkout>/local/target-<branch>`, with the branch's slashes as dashes; `scripts/heavy` sets it. In a shared target the last build's `cuba-libre` and test binaries replace another worktree's, so a native run can execute another branch's code. Before trusting a native result, confirm that its test list includes a test only your branch has.
- **Disk.** Each target costs about 4 GB; during #58 about 18 of them filled the disk. A merger or review-fix agent reuses the target of the ticket it continues once that ticket's agent has finished. After handoff, whoever merges the ticket checks that its worktree is clean, its branch is merged, the merged tree passed its check, and retained evidence is present. Remove the worktree, branch and finished targets within the owner's recorded cleanup scope. Reclaim finished Cargo targets with `CARGO_TARGET_DIR=<target> cargo clean --manifest-path Cargo.toml` (works inside the sandbox, removes `<target>` itself with no follow-up `rm -r`, and avoids recursive `rm` denials). Keep a warm target for the next ticket, merger or review-fix agent. The orchestrator owns the final cleanup within that same scope.

  Put packaged playtest/review binaries under `local/review/issue-<N>-playtest/`, never inside `local/handoffs/` (keep `local/handoffs/` text-only so handoff notes never mix with ~450 MiB compiled executables), and remove closed-issue `local/review/issue-<N>-playtest/` packages at closeout.
- **Warm targets.** The warm target that stays after a merge also starts the next ticket's build. The orchestrator moves it to `<main checkout>/local/target-<next branch>` before that branch's first build, or copies it (`cp -a`) there for each of several tickets that start together. When a target was last used from another checkout, or has no stamp yet, `scripts/heavy` discards the builds of the game and, where the checkout has it, `cuba-dev`, so they alone recompile: Cargo trusts file times, and in #166 a copied target served another branch's binary as fresh. A probe's target moves the same way to the ticket implemented next. If no ticket follows, apply the cleanup scope under "Disk".

  The brief names those tickets' branches, since the path follows the branch name. To find an unused warm target from the main checkout, compare `ls -dt local/target-*` against `git worktree list`, falling back to the last ticket's activation handoff under `local/handoffs/` when needed. Prefer the newest unused target that already holds `debug/cuba-libre` (`ls -dt local/target-*/debug/cuba-libre`) rather than a doc or retro target that reused `scripts/check` phases without building tabletop artifacts (#687 retro). Check the executable path printed by Cargo in a retained test log. The native test binary can live under `debug/build/cuba-libre-unfolded/<hash>/out/`. If a refactor needs fixed-point rules checks and has no reusable warm target, run those checks before building the native asset admission tool. The [implement skill](../../.claude/skills/implement/NATIVE.md#activation) has it record its Cargo target and its verified `CUBA_TEST_CARDS` directory.
- **One target for tickets in turn.** When a spec's tickets run one at a time, its brief names one target, `<main checkout>/local/target-spec-<N>`. Every agent of the spec puts `CARGO_TARGET_DIR=<that path>` before its heavy commands, which `scripts/heavy` honours. The orchestrator applies the cleanup scope under "Disk" at the end.
- **Merged branches.** A ticket branch has no upstream, so `git branch -d` compares it with the branch of the checkout it runs in. For a branch in the recorded cleanup scope, run that command from the integration worktree after removing the ticket's worktree. The integration branch contains the ticket before it reaches `main`.
- **Breakage checks.** Commit before breaking anything for a failure check, so that a change found afterwards can only be the command's. Run the probe with `scripts/breakage RECEIPT FILE COUNT -- scripts/heavy cargo test …`, whose header gives its forms and receipt, with RECEIPT under the main checkout's `local/verification/issue-<N>/`, and cite the receipt in the handoff: a reviewer reads the probe there rather than taking a handoff's word (#666).
  The probe is unfolded-tabletop's `plant-fault`, which `cuba-dev` mounts (#716). It runs the command on the unbroken code first, so the command runs twice, and refuses one that fails there or whose shell script pipes without `pipefail`. It puts each file's bytes back from a copy it keeps, with a modification time later than the broken run. A saved copy put back with `mv` or `cp -p` brings its older mtime, so Cargo sees the source as unchanged since the broken build and reuses its binaries: #94's green run failed with the breakage's own lines. Before #716 the script restored with `git checkout`, which wrote `.git`'s index, and Antigravity sessions ran it with `BypassSandbox: true` for that (#673 retro). It needs host execution there still: it builds `cuba-dev` through `scripts/heavy`.
  A test normally stops at its first failure, so a caught breakage shows nothing about the assertions after it. Aim one breakage at each assertion the change relies on, and compare the receipt's `first panic:` line with the assertion you aimed at; name that assertion in the handoff. In #707, removing the fix stopped the test at an earlier tag check, before the hovers over Syndicate's wad it was meant to prove.
- **Before/after measurements.** Before editing, build the base and copy the binary you will measure under `local/verification/issue-<N>/`. Time built binaries under `scripts/heavy /usr/bin/time -v`, not a `cargo run` that may compile first. Give both runs identical arguments, output paths included, since a command's summary can print them ([#578](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/578)).
- **Heavy lock.** Every cargo build, `scripts/check`, test run and native suite runs alone, in a fresh memory scope, through `scripts/heavy` from the checkout it is for:

  ```sh
  scripts/heavy cargo test --locked --test integration -- seat_brief::
  scripts/heavy scripts/check
  ```

  It opens a `systemd-run` memory scope, takes `<main checkout>/local/heavy.lock`, and sets the worktree's private target. Stderr names the checkout when it starts waiting and reports elapsed wait time on every acquisition. Run one command per call and release the lock before editing or thinking. It runs the configured rustc wrapper, such as sccache, through `scripts/rustc-unlocked`, so a compiler server the wrapper starts does not hold the lock. When the wrapper is sccache and no server is listening, it first starts one in a transient user service unit of its own (with Cargo's `[env]` `SCCACHE_*` settings, `SCCACHE_IDLE_TIMEOUT=0` when unset, and a post-wait refresh if the server stopped while waiting for the lock; `sccache --stop-server` with the same endpoint ends it). A server started during the command instead stays in the command's scope until it idles out, and `scripts/checkout-runs` lists the checkout busy until then; `scripts/heavy --stop` ends it.
  The scope opens at 6G/7G (`MemoryHigh`/`MemoryMax`). With the lock held, it raises the scope to 10G/12G when no other cargo or rustc runs on the machine and at least 16 GB are available (the owner's ruling of 2026-11-18). Its stderr names the scope chosen and why.
  If the sandbox denies access to the user systemd bus, request host execution for the same `scripts/heavy` command. For later scoped runs in that session, request host execution directly. In Antigravity sessions, `scripts/heavy`, `scripts/native`, `scripts/detached`, `scripts/native-shards`, `scripts/route-diff`, and `scripts/breakage` need host execution (the user systemd bus for scopes, services, or status queries; `.git` writes for `scripts/route-diff`) and run directly with `BypassSandbox: true`. `scripts/heavy` refuses to build in the main checkout while any linked worktree outside `local/worktrees/route-diff/*` exists (skipped when `CUBA_ALLOW_MAIN_BUILD=1`, `CARGO_TARGET_DIR`, or `CI` is set), and `scripts/native --changed-since REV` fails fast before entering `scripts/heavy` (outside `CUBA_HEAVY_SCOPE`/`CI`) when `REV` matches clean `HEAD` (#552 retrospective).
  In Claude Code sessions, the project's `PreToolUse` hook `.claude/hooks/heavy-cargo.sh` refuses a Cargo command that can build, other than `cargo install`, unless `scripts/heavy` or `scripts/detached` runs it (build-free subcommands such as `cargo fmt`, `clean`, `update` and `metadata` run bare inside the sandbox); its header states what it reads and misses. In Antigravity sessions, `.agents/hooks.json` routes `run_command` through `.agents/hooks/heavy-cargo.sh` to enforce the same hook.
- **Manifest changes.** After adding or changing a dependency in `Cargo.toml`, run `cargo update -w --offline` in the worktree before the next heavy command. It records the manifest's change and any new crates in `Cargo.lock` without upgrading other packages. `--offline` needs the new crates in Cargo's cache already; drop it otherwise. When `scripts/heavy` finds the target unstamped or stamped for another checkout, it runs `cargo clean --locked`, which refuses while the lockfile is out of date (#369).
- **Older trees.** `scripts/route-diff` runs this checkout's `scripts/heavy` in a worktree at its base revision, so the scripts must work in a tree that predates the change. A change to the workspace layout or the package names (#575) checks each `cargo` argument the scripts add against the base tree's manifests, the root's and each member's (`git show BASE:Cargo.toml`, `git show BASE:tools/Cargo.toml`): Cargo refuses `-p` for a package the tree lacks. In #575 the first candidate's target clean named `-p cuba-dev` unconditionally; its `scripts/check` passed, and review found the defect.
- **Who holds the lock.** If a heavy command waits while no build runs, run `fuser -v local/heavy.lock` in the main checkout: `flock` is a waiting command, or a native shard that has the lock and waits for [its turn on the graphics card](native-runs.md#taking-turns-on-the-graphics-card), `exe` is an app, `sccache` is a compiler-cache daemon that inherited the lock descriptor, and `readlink /proc/<pid>/cwd` gives a process's checkout.
- **Stopping a heavy command.** `scripts/heavy --stop`, from the checkout whose command it was, ends that checkout's heavy commands and any apps they left. After interrupting a foreground or background run, let its remaining scope stop and release the lock before starting a replacement there. Commands in other checkouts have their own scopes and can then acquire the lock. If the checkout is gone or its other work should continue, identify the surviving process as above. Read its `run-cuba-heavy-*` scope in `/proc/<pid>/cgroup` and stop that specific scope with `systemctl --user stop`.
- **Corrupt incremental cache.** After a power cut or host crash, the next build can fail inside the compiler: `warning: corrupt incremental compilation artifact found at <target>/debug/incremental/…`, then `error: internal compiler error: …: failed to load disk-cached value for green node …`. rustc's warning adds that incremental compilation "may not deal well with OS crashes". The shutdown caused it, not the candidate, so classify it as infrastructure under `OPS-3`. Remove only that target's incremental cache and rerun the same check; `cargo clean` would discard the rest of the warm target too. With `target` set to the affected target, run:

  ```sh
  rm -rf -- "${target:?}/debug/incremental"
  ```

  The affected target is the one the warning's path names. `scripts/heavy` chooses it as `CARGO_TARGET_DIR` when set; otherwise the worktree's `<main checkout>/local/target-<branch>` (**Private target**), or Cargo's default `<main checkout>/target` in the main checkout. If the sandbox denies the recursive removal, request host execution for that command. In #657 a power cut left this failure, and removing the target's `debug/incremental` let the next check pass.

### Native runs and shards

Running `scripts/native` or `scripts/native-shards`, pruning or compacting native verification evidence (`prune-verification`), diagnosing capture timeouts or renderer OOMs, or provoking a `6G/7G` shard: read [native-runs.md](native-runs.md) (`Native runs`, `Detached native shards`, `Provoking a 6G/7G shard`, and `Serial diagnosis and fallback`).

### Detached local checks

Start a long check from its clean candidate checkout with `scripts/detached`, which runs `scripts/heavy` with its arguments as a user service and prints the service, the evidence directory and the wait command described below. The service survives the launching shell while the user systemd manager stays active. It uses the existing heavy lock and memory scope. The wait command prints the granted memory allowance and any competing build recorded at admission while the check is active.

Keep that checkout fixed until the check ends: while `scripts/checkout-runs` lists a run reading it (any `scripts/heavy` command for it, a detached check or a native shard run), the pre-commit hook refuses a commit there. In Claude Code, `.claude/hooks/checkout-in-use.sh` also refuses an Edit, Write or NotebookEdit to any of its files Git does not ignore. In Antigravity sessions, `.agents/hooks.json` routes `edit_file` and `write_file` through `.agents/hooks/checkout-in-use.sh` and `run_command` through `.agents/hooks/checkout-in-use-shell.sh` for the same PreToolUse refusals.

When `scripts/checkout-runs` lists only a native shard run (`native-shards.*`, no `cuba-check.*`, and at most one `run-cuba-heavy-*` scope for the active shard), `.claude/hooks/checkout-in-use.sh` allows edits and writes to paths excluded from `scripts/native --inputs` (such as `docs/`, `*.md`, and `scripts/check-native-fixtures`), unless the path or its resolved target is hashed ([#673](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/673)). Detached checks (`cuba-check.*`), standalone `scripts/heavy` runs, and mixed check+shard runs keep full-checkout refusals.

Before a Bash command runs, `.claude/hooks/checkout-in-use-shell.sh` splits it into simple commands and refuses the first one shaped like an edit that may reach such a checkout. The shapes are a perl program file, in-place perl or `sed`, `scripts/replace`, `replace-once` (a command of this machine, outside the repository), `scripts/breakage`, `cargo fmt` without `--check`, `patch` without `--dry-run`, and git `checkout`, `switch`, `restore`, `reset`, `merge`, `rebase`, `cherry-pick`, `revert`, `pull`, `am`, `stash` (not `list` or `show`) or `apply` (not `--check` or a summary without `--apply`).

A command reaches the checkout when it runs there, before or after any `cd` (a `cd` may fail or run apart), when a word names a path there, globs expanded, or when a word holds a `$` or backquote expansion whose value the hook cannot know.

An in-place perl or `sed`, a `scripts/replace` or a `replace-once`, with no `cd` before it, whose named files are all git-ignored or outside the checkout (or, during a shard-only run as above, outside `scripts/native --inputs`), may run. A `scripts/replace` or `replace-once` that names each FILE by an absolute path, all of them such files, may also run after a `cd`.

For a put-back, or a write the hook refuses wrongly, assign the override `CUBA_EDIT_DURING_RUN=1` in front of that simple command, which may then run. Exported, or in front of the `bash` that runs the edit, it does not count. Of `scripts/replace`, only FILE counts, not what `OLD` and `NEW` hold, and of `replace-once`, only the words that the split leaves in a FILE's place; `scripts/breakage` counts only for the checkout it runs in. A wrapper function that passes FILE as `"$3"` is refused: to edit an ignored or outside file during a run, name it literally or assign the override inside the wrapper. The split is a heuristic biased to refuse, not a shell parser; the report after the command remains the backstop.

The heuristic can miss an edit after a `cd` to an expansion (`cd "$dir"`), one whose command word is split by a line continuation, `cargo fmt` after a global option with a value (`cargo --color always fmt`) or with an attached `--manifest-path=`, a command after a shell keyword (`if true; then cargo fmt; fi`) or an opening parenthesis (`(cargo fmt)`), one in a function opened as `f () {` or `function f {`, and a script run as `bash scripts/replace` or `./replace`. It can also miss a file named with `~`, and a command run through `xargs`, `eval`, `exec`, `bash -c` or an `env` with options.

Of a `replace-once`, it can miss a FILE that stands after a redirection, after a text whose `$(…)` holds quotes of its own, or inside an array in the place of a text (`replace-once ignored/x "${rest[@]}" b`). It can refuse one on an ignored file when such quotes split a text: assign the text to a variable first.

The heuristic can refuse a here-document whose body holds an edit shape, since it judges each body line as a command. When `bash` runs the body and the hook refuses an edit in it wrongly, put the override on that edit's own line. When the body is text to be written, no override fits: wait for the run, or write the text with the Write tool when its destination is git-ignored (or, during a shard-only run, outside `scripts/native --inputs`), which `.claude/hooks/checkout-in-use.sh` allows.

Other writes are known only after a command runs, so the hook also reports a change to such a file or to the commit when a Bash command ends. It tells each session and subagent, and tells it again only when the state differs from what it was last told or returns after a put-back; it cannot tell whose change it is: one made by a cancelled command, another tool or another session is reported after each one's next command. Put your own change back before the run's next check, keeping a copy outside the checkout, and the run does not end there; a step that read a changed file in the meantime used the change. Leave a change that is not yours to whoever made it. The hook takes a run's checkout as it first sees it, so a change made before then, such as in the command that started the run, counts as part of the run's start. A command started in the background is compared when it starts.

During a shard-only run (`native-shards.*`, no `cuba-check.*`, and at most one `run-cuba-heavy-*` scope), `.claude/hooks/checkout-in-use-shell.sh` keeps a full baseline per run so a later check run does not lose visibility, but compares and reports only `HEAD` and paths hashed by `scripts/native --inputs`. Edits strictly outside the suite inputs stay quiet while `HEAD` is unchanged; a hashed-path or `HEAD` report omits excluded paths and notes that changes outside `scripts/native --inputs` do not end a native shard run. Commits still move `HEAD` and void a shard run, so the pre-commit hook and `HEAD`-move reports stay strict; detached checks (`cuba-check.*`), standalone `scripts/heavy` runs, and mixed check+shard runs keep full-checkout reporting.

A detached check whose revision or files change anyway ends with exit 2, and a native shard run fails. To abandon a run, use `scripts/heavy --stop` from its checkout, and the run records exit 143. `systemctl --user stop` signals only the service's own shell, which waits for the command in its heavy scope; after 90 s systemd kills that shell before it records an exit. In Claude Code and Antigravity sessions the shell guard refuses that stop, and `systemctl kill`, in their usual forms while the run is active. Pass any Cargo or Rustup environment overrides from the work brief with `--setenv=NAME=VALUE` before the command.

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

Each clean local full pass writes an atomic receipt under `<main checkout>/local/verification/check-passes/<hash>` (never on a dirty tree, never when covered inputs change mid-run, and never when `CI` is set). When a later local run has clean covered files matching a valid receipt, `scripts/check` runs `source checks` (including all Markdown, link, glossary, rule-pin, and hook checks), prints `check inputs: <hash>` and `reused covered phases from: …`, skips the covered phases (`fmt` through `native caller logs`), and runs the trailing `local targets notice`. A clean reviewed head that reuses covered phases locally satisfies the local delivery check. Pass `scripts/check --full` (or set `CUBA_CHECK_FULL=1`) to bypass reuse and refresh the recorded pass on a clean tree.

Hosted `Rust checks` runs every phase on each push to `main` and on each pull request, except one into `main` that changes only files outside `check inputs` and outside `.github/` ([#747](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/747): on 2026-12-24 the owner chose that document-only pull requests merge without the full run first). On that one it runs `source checks` and skips the covered phases. Its covered files are those of its base, which reached `main` through an up-to-date pull request that had passed. A pull request into another branch runs every phase: the workflow does not run when a pull request's target changes, so a pass that skipped phases would go with it to `main`. Once the source checks pass, a pull request's hosted log says `covered phases skipped: …` with the base's revision, or `every phase runs: …` with the reason, which includes any doubt about what changed.

The guard in `tools/src/check_inputs.rs` resolves only the forms of path that its header lists. A test that reads a document in another way escapes it. When a pull request's hosted run skipped the covered phases, an edit that breaks such a test shows in a run on `main` after the merge. A newer merge cancels an unfinished run on `main`, so the break may first show in the newer one's run.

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

## Art editors and Blender

Give the Craft MCP editors to one ticket at a time. Why, their write root and the move into a worktree are in [art-tools.md, "File boundaries"](art-tools.md#file-boundaries). Blender jobs take their own lock and memory scope, as described in [art-tools.md, "Blender from Claude Code"](art-tools.md#blender-from-claude-code).

## Briefs and ledgers

- **Briefs.** An orchestrator's per-spec brief lives under `local/handoffs/<spec>/`, is filled in from `.claude/skills/implement-spec/BRIEF.md`, and points here rather than restating these rules. Anything a brief learns that holds beyond its own spec belongs in this file.
- **Ledgers.** Count an appetite or allowance ("N active agent-hours") as wall-clock time since the activation comment, the owner's reading recorded in [#58's ledger correction](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/58#issuecomment-6942223994). Parallel agents' hours overlap, so their sum overstates the time spent. Compute the figure each time you state it. Time spent waiting for the owner counts; a pause the owner orders does not ([#197](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/197#issuecomment-7182212395)), so subtract each pause from its start to the resumption, both recorded on the spec:

  ```sh
  start=$(gh api repos/joeloverbeck/cuba-libre-unfolded/issues/comments/<activation comment id> --jq .created_at)
  echo "$(( ($(date -u +%s) - $(date -ud "$start" +%s)) / 60 )) minutes since activation, at $(date -u +%H:%MZ)"
  ```
