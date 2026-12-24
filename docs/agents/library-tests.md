# Library tests

Library tests are the `#[test]` functions of the library crate, in `src/` outside `src/bin/`, which `cargo test --lib` runs. The binaries' own tests, such as `cuba-tools`'s, are not among them. `scripts/check` runs them with the rest of `cargo test --locked --features tabletop`. Every ignored one is a native regression that `scripts/native` runs ([native-tests.md](native-tests.md)), so a library test that is a tool rather than a check is not ignored: it does nothing unless its environment variable is set. This guide covers those tools.

## Seat-text parity

A change that promises the text a seat reads stays the same, such as a refactor of how choices, briefings, step tags or popovers are built, cites a comparison of the seat surface over every explored state at the base and at the candidate. The text the change means to alter is listed in the PR; everything else the comparison reports is a defect or an unplanned change to name.

The surface dump is the library test `tabletop::surface_dump::dump_seat_surface` (`src/tabletop/surface_dump.rs`). It walks the states of `explore::all_explored()` plus a breadth-first walk of cards 18–22 that starts from card-18 states with a supported choice and stops at 3,000 states a card. The dump fails if the walk reaches no state with a supported choice on one of those cards. A state's record holds each choice's label, support, explanation, rule, rule notes, preview notes and remedies (remedies since #525's review, K7), the decision panel's briefings, the step tags (held steps included), the space and piece popovers, and the panel and column lines. Revisions inside choice ids are removed, so the same decision reads the same at both revisions.

Each line's key is a digest of `explore::key`, and several states can share one. A state whose record equals one already written under its key, with or without a `/N` suffix, is not written again. A state whose record differs from all of those is written under the key with the next unused suffix, `/2`, `/3` and so on, so suffixed keys pair across revisions by the order the walk meets them. A record identical to an earlier line's under another key is written as `same_as` that key. At `418b200`, `0e916d83` and `1c745ef8`, with #517's dump code, the dump held 194,934 states in 192,475 lines: 2,459 states repeated a written record, and no key took a suffix. Later revisions add note kinds and structured panel text, so their counts differ.

A claim covers only these states. Some supported text lies outside them. The walk's 3,000 card-19 states reach Government's Manifesto placement, the last, but not Directorio's choices that follow it, Pass included. Syndicate's card-17 removal mode is not reached either. The explorer (`tests/support/explore.rs`) does not follow `remove` during an Event outside the two Event starts (#517), nor in Syndicate's open Rally or Construct. Whether anything else keeps that mode out was not checked.

At `f3f25dcf` (2026-12-24) the dump held no card for five popover cases: The Twelve with any Guerrilla selected, a Cash holder's return, the same return in a pending Base exchange, a paid Rally's Base exchange with a Cash holder, and the protected tag that names a Cash holder. For the first four, compare the popovers that two complete native runs recorded, with [`native-table-diff --field popover`](native-timing.md#comparing-complete-runs). That covers only the routes those tests play; the run at `30ea1238` recorded all four. The fifth was in neither: the unit test `unsupported_cash_holder_removal_tag_reports_authority_refusal` builds it from a view fixture. When a change promises unchanged text for one of these cases and the native comparison cannot cover it, reopen #572, deferred until then; its [closing comment](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/572#issuecomment-8043605622) holds the counts.

The dump writes only to the new file `CUBA_SURFACE_DUMP` names, and does nothing without that variable; `scripts/check` unsets it. Each dump at `418b200`, `0e916d83` and `1c745ef8` was about 150 MB and took 124–145 s of test time after a build of about 26 s. Those times held on the owner's machine, with a warm target and one dump at a time (#517).

The walk once lost four of its cards without a sign: at `914b5af8` it held 12 card-18 states, none with a supported choice, and none on cards 19–22. Since #545 (2026-12-12) many explored card-18 states stop at that card's opening, and the walk started from the first twelve it met. A comparison made between #545 and the fix may cover cards 17 and 18 only, as #560's did. With the fix, on that revision, the dump held 265,992 lines (258 MB): 212,452 on card 17, 42,565 on card 18, and 2,965, 2,760, 2,765 and 2,485 on cards 19 to 22. It took 135 s of test time beside one other walk. When `surface_dump.rs` differs between base and candidate, put the candidate's copy in the base worktree before its dump, or the two walks differ.

Produce one dump at each revision, each in its own worktree, and compare them:

```sh
out="$(git rev-parse --path-format=absolute --git-common-dir)/../local/verification/issue-<N>/parity"
mkdir -p -- "$out"
# In the base worktree, then in the candidate worktree with cand.jsonl:
CUBA_SURFACE_DUMP="$out/base.jsonl" scripts/heavy cargo test --locked --features tabletop --lib -- \
  --exact tabletop::surface_dump::dump_seat_surface
scripts/heavy cargo run --locked --quiet -p cuba-dev -- \
  surface-diff "$out/base.jsonl" "$out/cand.jsonl"
```

A detached worktree has no branch to name its Cargo target, so set `CARGO_TARGET_DIR` to an existing target for it that nothing else is running from (`scripts/heavy` then rebuilds only this crate, and removes the programs other tests start: in #559, 19 integration tests running from the same target failed). The keys pair states while `Game`'s serialized form is unchanged; a change to it shows as keys on one side only.

A base from before the dump existed (before #517) gets a copy of the candidate's `surface_dump.rs`, with `#[cfg(test)] mod surface_dump;` after `mod supply;` in `src/tabletop.rs`. This was tried only at #516's base `0e916d83` and merge `1c745ef8`. There, only the two revision-dependent readers changed: `preview_notes` read string notes at the base, and `rule` returned `null` at both, since `Choice::rule` arrived with #516. Before `3c10715` (`LineKind`'s Serialize) and `d43bd34` (`PanelList.said`), the `panel` field also reads differently, so the copy needs those two changes or the comparison ignores `panel`. At another revision the copy also needs that revision's `tests/support/explore.rs` (`all_explored`, `explored`, `key`, `parallel`), `briefing::content`, `choice::{panel_rows, panel_lines, uses_briefing_tag, subtitle_note}`, `execution::{decision_panel, tag, lines}`, `popover::{content, piece_content}` and `targets::removal_targets`. Name every edit in the PR.

`cuba-dev surface-diff BASE CAND` prints the keys found on one side only, the changed fields with the number of records each, and the changed JSON paths with up to three different examples each, each item cut to 160 characters. Every distinct change goes to `CAND.diff.txt` (or `--list FILE`, refused when it resolves to either dump). It exits 0 when nothing differs, 1 when something does and 2 on an error. Neither side is an oracle: the comparison shows what changed, and the rules and the ticket say whether it should have (foundation 2). Dumps and lists stay under `local/verification/` and never enter Git. Cite the summary, the list's path and both revisions in the PR.

## Per-test timing

On this repository's pinned stable Rust toolchain, libtest's `-Z unstable-options --report-time` requires `RUSTC_BOOTSTRAP=1` on the test executable only—setting `RUSTC_BOOTSTRAP=1` on `cargo` itself rebuilds Bevy. Pass it through Cargo's target runner (as `scripts/native` does) or set it only when invoking an already-built test binary directly:

```sh
scripts/heavy cargo test --locked --features tabletop \
  --config "target.'cfg(target_os = \"linux\")'.runner=['env','RUSTC_BOOTSTRAP=1']" \
  --test integration --lib -- -Z unstable-options --report-time
```

When estimating 4-vCPU hosted CI test time locally, run with `--test-threads=4` rather than scaling linearly from 24-thread host CPU sums: in one cached `ubuntu-24.04` run on PR #619 (`f3f01cd4`, 2026-12-15), `scripts/check`'s `tests` phase (all targets, led by `--lib` and `--test integration`) took 329 s versus ~250 s extrapolated linearly from 24-thread host CPU sums.
