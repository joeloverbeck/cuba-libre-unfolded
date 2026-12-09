# Library tests

Library tests are the `#[test]` functions inside `src/`, run by `scripts/check` with the rest of `cargo test --locked --features tabletop`. Every ignored one is a native regression that `scripts/native` runs ([native-tests.md](native-tests.md)), so a library test that is a tool rather than a check is not ignored: it does nothing unless its environment variable is set. This guide covers those tools.

## Seat-text parity

A change that promises the text a seat reads stays the same, such as a refactor of how choices, briefings, step tags or popovers are built, cites a comparison of the seat surface over every explored state at the base and at the candidate. The text the change means to alter is listed in the PR; everything else the comparison reports is a defect or an unplanned change to name.

The surface dump is the library test `tabletop::surface_dump::dump_seat_surface` (`src/tabletop/surface_dump.rs`). It walks the states of `explore::all_explored()` plus a bounded walk of cards 18–22, and writes one JSON line per state: each choice's label, support, explanation, rule, rule notes and preview notes, the decision panel's briefings, the step tags (held steps included), the space and piece popovers, and the panel and column lines. Revisions inside choice ids are removed, so the same decision reads the same at both revisions. A claim covers only these states: some supported text lies outside them, such as Syndicate executing the card-17 Event and one of Directorio's card-19 Pass explanations. #516 changed both, and no dump shows it. It writes only to the new file `CUBA_SURFACE_DUMP` names, and does nothing without that variable. A dump of the 192,475 states at `418b200` is about 150 MB and takes about 2.5 minutes after the build.

Produce one dump at each revision, each in its own worktree, and compare them:

```sh
out="$(git rev-parse --path-format=absolute --git-common-dir)/../local/verification/issue-<N>/parity"
mkdir -p -- "$out"
# In the base worktree, then in the candidate worktree with cand.jsonl:
CUBA_SURFACE_DUMP="$out/base.jsonl" scripts/heavy cargo test --locked --features tabletop --lib -- \
  --exact tabletop::surface_dump::dump_seat_surface
scripts/heavy cargo run --locked --quiet --features tabletop --bin cuba-tools -- \
  surface-diff "$out/base.jsonl" "$out/cand.jsonl"
```

A detached worktree has no branch to name its Cargo target, so set `CARGO_TARGET_DIR` to an existing target for it (`scripts/heavy` then rebuilds only this crate). A base from before the dump existed (before #517) gets a copy of the candidate's `surface_dump.rs`, with `#[cfg(test)] mod surface_dump;` after `mod supply;` in `src/tabletop.rs`. Change only its two revision-dependent readers, `preview_notes` and `rule`, when that revision's types differ, and name the edit in the PR. The keys pair states while `Game`'s serialized form is unchanged; a change to it shows as keys on one side only.

`cuba-tools surface-diff BASE CAND` prints the keys found on one side only, the changed fields with the number of records each, and the changed JSON paths with up to three different examples each. Every distinct change goes to `CAND.diff.txt` (or `--list FILE`). It exits 0 when nothing differs, 1 when something does and 2 on an error. Neither side is an oracle: the comparison shows what changed, and the rules and the ticket say whether it should have (foundation 2). Dumps and lists stay under `local/verification/` and never enter Git. Cite the summary, the list's path and both revisions in the PR.
