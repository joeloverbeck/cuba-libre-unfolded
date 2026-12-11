---
status: accepted
---

# Development commands live in their own crate

Commands that check or compare this repository's own work, and that the native harness never runs, belong to `cuba-dev`: a package of its own in `tools/` and a member of the Cargo workspace. `native-changes`, `surface-diff` and `native-table-diff` are its first commands. A new development command goes there. `cuba-tools` keeps the seat commands the native harness runs, the commands players and play setup use, and the older development commands until a change needs to move one. The owner chose this layout when activating [#575](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/575#issuecomment-7622808220).

## Why

The native harness runs `cuba-tools seat` and `seat-wait`, so the native-changing verdict counts every module of `cuba-tools` as game code. Outside the `native_changes` module, which was exempt, a change to a development command kept there read `native-changing` unless it touched only test code, plain comments or layout. Every new command read `native-changing` too. In #571 (PR #574), `native-table-diff` and a visibility change in `surface-diff` produced 21 `native-changing:` lines. Settling that delivery took a hand-run probe and an owner decision. Four of the seven development commands were added between 2026-12-01 and 2026-12-11.

The issue first proposed a reachability analysis: work out from `cuba-tools`' dispatch which modules the two harness commands reach. That would not have cleared #574. Adding a command also changes the module declarations, the usage text that `seat` and `seat-wait` print on bad arguments, and the dispatch function both go through. Code the harness runs reaches all three.

A crate boundary avoids that by construction:

- `cargo test --test native` builds only the root package's targets, so it never compiles `cuba-dev`.
- Cargo sets `CARGO_BIN_EXE_<name>` only for binaries of the same package, so the harness cannot run it either.
- The root build loads every workspace member's manifest. `tools/Cargo.toml` names `cuba-dev`'s one target and turns off target discovery, so that load reads no file under `tools/src`. With discovery on, a missing `tools/src/main.rs` failed the game's workspace load. `scripts/native` therefore excludes `tools/src` from the suite inputs, and keeps `tools/Cargo.toml`.

A change confined to `tools/src` keeps the hardware fingerprint, and it never reaches the verdict. That holds for a new command too. The sibling repositories already keep their tools in separate workspace crates: `arkham-unfolded`'s and `netrunner-unfolded`'s `tools`, and `unfolded-tabletop`'s `dev-tools`.

## Consequences

- The crate's sources leave the native suite inputs, so editing them voids no earlier hardware run. Cargo commands run from the checkout root build only the game package unless they name `-p cuba-dev` or `--workspace`, so `scripts/check` lints and tests `cuba-dev` on its own. [parallel-work.md, "Builds"](../agents/parallel-work.md#builds) says what a target from another checkout loses.
- `cuba-dev` takes nothing from the game package today. A development command that needs game code can still go there and depend on the game library: the native harness neither builds nor runs `cuba-dev` either way. The older development commands that use game code, such as `layout-record` and `replay-save`, stay in `cuba-tools` until a change needs to move one. Until then, the verdict counts them as game code.
- `tools/Cargo.toml` is a suite input, so a change to it, such as a new dependency, reads "cannot tell" like the root manifest. So does the shared `Cargo.lock`.
