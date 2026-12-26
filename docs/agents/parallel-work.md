# Parallel agent work

Several agents can share this machine: its memory, disk, graphics card and art editors. The owner's desktop is in the same budget, so a runaway job freezes the owner too.

## Checkouts

The main checkout stays on `main` and clean. Edit and commit in a worktree of your own, `local/worktrees/<branch>`. After a merge, pull `main` in the main checkout, then remove the merged worktree, its branch and its `local/target-<branch>`, once you have checked that nothing in them is unsaved or somebody else's.

`.claude/settings.json` has Claude Code load the main checkout's `CLAUDE.md` alone. On a branch that changes `CLAUDE.md`, read the worktree's own.

## Builds

Run each command that compiles or tests through `scripts/heavy`, from the checkout it is for:

```sh
scripts/heavy cargo test --locked --test integration -- seat_brief::
scripts/heavy scripts/check
```

It runs one build of this repository at a time, under a memory limit, and gives each worktree its own Cargo target, since worktrees that shared one would run each other's programs. `cargo fmt` needs none of that.

- **Which check, when.** While you work, run the tests of what you change. Run `scripts/check` once, on the commit that you will merge. Where a skill says "the full test suite", it means `scripts/check`. [Native tests](native-tests.md) are not part of it.
- **Do not copy or move a target between branches.** Cargo goes by file times and can serve the other branch's program as fresh (#166). The compiler cache makes a new target quick to fill.
- **Changed dependencies.** After editing a dependency in `Cargo.toml`, run `cargo update -w` before the next `--locked` command.
- **A command that waits while nothing builds.** `fuser -v local/heavy.lock` in the main checkout names who holds the lock.
- **After a power cut**, a build can fail with `failed to load disk-cached value`. Delete `debug/incremental` in the target that the message names, and build again.

## Art editors and Blender

Give the Craft editors to one ticket at a time ([art-tools.md, "File boundaries"](art-tools.md#file-boundaries)). Blender jobs take their own lock and memory limit ([art-tools.md, "Blender from Claude Code"](art-tools.md#blender-from-claude-code)).

## Appetites

The owner reads an appetite such as "4 active agent-hours" as elapsed time since the activation comment, not as the sum of parallel agents' hours ([#58](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/58#issuecomment-6942223994)). Waiting for the owner counts, and a pause that the owner orders does not ([#197](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/197#issuecomment-7182212395)).
