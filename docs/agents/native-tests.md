# Native regressions

Sections:
- [Tickets and deliveries](#tickets-and-deliveries) — hardware gates, `native-changing` classification and `EVID-8` timing rules.
- [Before Vulkan](#before-vulkan) — fast integration selectors to run before native tests.
- [Evidence for exact review](#evidence-for-exact-review) — `--changed-since` discovery, authored layout comparisons and required records.
- [Desktop launch smoke](native-desktop-smoke.md#desktop-launch-smoke) — `scripts/smoke-play` for launch, card-admission, save-selection, and packaged resize/zoom verification.
- [Map and camera preflight](native-selectors.md#map-and-camera-preflight) · [Persistent table controls](native-selectors.md#persistent-table-controls) · [Card advances and Event decisions](native-selectors.md#card-advances-and-event-decisions) — focused selectors for map/camera, persistent controls, and card 17–21 transitions and Events.
- [Software Vulkan](#software-vulkan) — software Vulkan fallback limits.
- [Paired focused timings](native-timing.md#paired-focused-timings) · [Comparing complete runs](native-timing.md#comparing-complete-runs) · [Measuring the parallel tail](native-timing.md#measuring-the-parallel-tail) — timing and shard-balance tools.
- [Regression catalogue](native-catalogue.md) — one bullet per ignored native regression (checked by `scripts/check`).

## Tickets and deliveries

Choose the cheapest interface that can expose the failure. A permanent native regression names the failure in the running game that it protects against. Keep a representative player route for each distinct interaction. Start additional cases from the nearest valid same-build position when the lead-up only supplies setup. Preserve the real lead-up, live input, clocks, restarts, client handoffs and captures wherever the claim depends on them.

| Handoff | Checks and record |
|---|---|
| Candidate to the owner for a playtest | Run `scripts/heavy scripts/check` and the focused native routes the change needs on that head, then hand the build over. The complete suite gates the delivery rows below, not this handoff. In #547, three handoffs that followed a complete suite reached the owner 34 to 37 minutes after their commits, and the one without it after 21 ([#605](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605)). |
| Reviewed child to its spec's integration branch | Run `scripts/heavy scripts/check`, the affected Rust selectors and the focused native routes the ticket needs. Record the revision, selector, result and required observation, capture or reopen in the ticket handoff. Run earlier full verification if the ticket calls for it or a high-risk harness change requires it. |
| Standalone native-changing PR to main | Run `scripts/heavy scripts/check`, the required hosted Rust check and a full private-card hardware suite on the reviewed delivery head, with four app workers on the owner's RTX 2080 Ti ([Detached native shards](native-runs.md#detached-native-shards) has the command and the fallback). A shard that ran with two app workers in a `6G/7G` scope still counts toward the complete suite ([#657](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/657#issuecomment-7814362510)). Record the native evidence in the PR, with the run's `app threads by shard:` line. |
| Reviewed native-changing integration branch to main | Run the same delivery checks on the reviewed integration head. The PR links the child handoffs and records the complete hardware result. |

Start the complete standalone suite once the handoff links executed evidence for the changed routes and exact review clears. In #556, the first review took about 4 minutes and the follow-up about 75 seconds, against about 14 minutes for the four-worker suite; review fixes voided both suites started alongside them. The one-worker run of a harness change delivered on its own may still overlap its review (below). A run covers its own suite-input fingerprint: a review fix that changes a file the suite inputs hash, a test comment included, voids it for the new head ([#368](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/368), [native-runs.md](native-runs.md#native-runs), "Native suite"). When that fix is limited to wording and the cards, renderer and environment match, the new head takes the [implement skill's](../../.claude/skills/implement/NATIVE.md#delivery) focused native checks for its review.

Hold a complete suite, a replacement run included, while a playtest is with the owner or about to go to them, unless they say they are not about to play. Start it once they accept and the conditions for it hold.

The hold is there because the game and four apps leave too little room on the graphics card ([#738](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/738)). At 6144×3456, the largest image the game draws on [the owner's display](seat.md#the-owners-display), the packaged game took up to about 2,400 MiB on a private X11 screen. Four apps and the desktop, measured without the game, took up to 8,142 MiB ([#605](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605)). Of the 10,835 MiB that programs could use on 2026-12-25, the two together leave about 300 MiB, and #738 asks for 500 MiB to cover peaks between two samples. On the owner's desktop less may be left: a copy of the window that the compositor keeps is not in these figures and was not measured.

The two suites that ran out of graphics memory on 2026-12-24 had met poker-unfolded's windows, which now [take turns with this suite](native-runs.md#taking-turns-on-the-graphics-card). By the times recorded the owner's game was open too, but its part was never shown.

A standalone delivery still closes only on a complete run whose suite inputs match the merged tree ([issue-tracker.md](issue-tracker.md#closing-issues), "Closing issues"). In #548, a rustdoc-only fix changed the suite inputs and the close waited on a second complete run. The earlier head's route evidence meets the focused-continuation condition above, so start the new head's complete run once its repository check passes and the fix's review clears.

A change is **native-changing** when it changes what the game app or `tests/native.rs` builds, runs or reads, such as game code, Atlas assets, layout records or the native harness. A change to code that neither reaches, such as a command that neither calls, is not native-changing ([#366](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/366#issuecomment-7311935783)).

Development commands that the harness never runs live in `cuba-dev`, a crate of their own in `tools/` that the native build neither compiles nor runs ([ADR 0005](../adr/0005-development-commands-live-in-their-own-crate.md)). The suite inputs exclude its sources, `tools/src`, so a change confined to them, a new command included, keeps the fingerprint and reads not native-changing; its manifest, `tools/Cargo.toml`, stays an input. The verdict cannot tell which of `cuba-tools`' modules the harness reaches, so it counts all of `cuba-tools` as game code, and a PR that changes it alters the `scripts/native --inputs` fingerprint and claims no earlier hardware run for its head.

Classify a delivery at exact review, from the diff, not at activation: in #370 an activation's "not native-changing" went stale when implementation moved a test helper into game code. `scripts/native --changed-since REV`, from the work's base, ends its report, before any regression runs, with a `native-changing verdict:` line and one line for each thing the verdict rests on (#384). For a change to Markdown alone, the [implement skill](../../.claude/skills/implement/SKILL.md#candidate-verification) has a command that prints that verdict without building the native tests.

**Native-changing** names each changed game item, harness file (`tests/native.rs` and its declared modules, including `tests/native/` and the `tests/support/` modules it declares) or file that game or harness code includes by a literal `include_str!`, `include_bytes!` or `include!` path. **Cannot tell** names each path it cannot classify, such as `Cargo.toml`, `scripts/native`, a deleted file or an Atlas file no literal include in game or harness code names, and each file that includes another by a non-literal path; treat it as native-changing unless the owner rules otherwise for that delivery or **New exclusions** applies. **Not native-changing** means every changed path is test code, changes game code only in plain comments or layout, or lies outside what the app and harness build or read. A doc comment (`///`, `//!`) belongs to its item, so a change to one is native-changing to the verdict (#567); a review fix limited to such wording follows the paragraph after the table above.

The verdict classifies the files the suite inputs hash. The exclusions of the `among` pathspec in `scripts/native` (Markdown, `docs`, `.claude`, `.github`, `scripts/check`, `scripts/check-native-fixtures` and the others it names) are taken as paths the app and harness never build or read, and the verdict follows them. A changed file that game or harness code includes but the pathspec leaves out does not change the verdict; the report names it on a `note:` line after the verdict. The one such file is `docs/player-instructions.md`. In game code, only `cuba-tools player-folders` reads it, and the native suite never runs that command; #392's investigation also found a phrase of it absent from the app and native test binaries it built.

**New exclusions.** An edit to `scripts/native` that only adds files under `scripts/` to the `among` exclusions, with the comment that describes them, is not native-changing when the probe below finds no reader of any added file and no other hashed file changes, although the verdict says "cannot tell" ([the owner's ruling of 2026-12-20](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/694#issuecomment-7891390679)). The PR gives the probe. Add the same paths to `suite_input_exclusions` in `.claude/hooks/checkout-in-use-common.sh`, which a hook check compares with `among`.

If the native suite comes to read an excluded file, add it to the suite inputs. A change that adds or alters an include in game or harness code is itself native-changing. This rule replaces the direct check that the owner's ruling 2 on #384 kept: the owner asked for an investigation and activated its result, [#392](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/392), on 2026-12-02.

**Whether the native suite reads a file.** A classification, ruling question or brief that rests on whether the app or the native harness reads a file cites a probe of three steps, each with its command and result. In #384 a ruling recommended without one was reversed by #392.

1. Find what includes or opens the file (`git grep -n -F -- 'FILE' src tests`), and follow its callers to an entry point: the app, a `cuba-player` or `cuba-tools` subcommand, or a test. For a data file, search its directory and the stem of its name too: `src/tabletop.rs` builds `water/water-c-{frame:05}.png` in code, so a search for `water-c-00005.png` finds nothing.
2. Search the harness for that entry point: `git grep -n -F -- 'ENTRY' tests/native.rs tests/native`.

   For a script, also search the native runners, and the scripts they call, for its bare name: `git grep -n -w -F -- 'NAME' scripts/native scripts/native-shards scripts/native-pair scripts/heavy scripts/rustc-unlocked scripts/detached scripts/detached-wait scripts/wait-ci scripts/checkout-runs scripts/check-pr-base scripts/native-composition`. The script's own `among` line, and a word such as `usage` in help text, are not readers. A search for `scripts/NAME` misses a call through a variable, such as `"$scripts_dir/checkout-runs"` in `scripts/heavy` (#694).
3. Search the built binaries for a phrase of the file, and for a control phrase that each is known to hold, such as `CUBA_`: `command grep -a -c -F -- 'PHRASE' TARGET/debug/cuba-libre TARGET/debug/build/cuba-libre-unfolded/HASH/out/native-HASH`, with `TARGET` the worktree's Cargo target and `native-HASH` the native test binary (`cargo test --locked --features tabletop --no-run` prints its exact `Executable tests/native.rs (...)` path; use `TARGET/debug/cuba-libre`, not a `cuba_libre-*` unit-test binary). This step covers text compiled in, such as by `include_str!`: the linker drops code nothing calls, so a count of 0 shows the build never reaches that text, and a match shows only that it is linked.

   A count of 0 is evidence only for a binary where the control matches. Claude Code's own `grep` skips binary files and prints no count, so keep `command` and `-a`. A file read at run time never shows here, so for one, steps 1 and 2 decide.

Code that only an exact `#[cfg(test)]` compiles, the library's native regressions included, is not native-changing, nor is the integration-test crate. `cuba-tools` counts as game code, every module of it, since the harness runs its `seat` and `seat-wait` commands. That replaced the exemption of its former `native_changes` module ([the owner's ruling of 2026-12-02](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/384#issuecomment-7335988693)) when the command moved to `cuba-dev` ([#575](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/575)). `cfg(any(test, …))` counts as game code. The library counts whole, whether or not the app calls an item. The `verdict` module of `native-changes` documents each rule.

A harness change delivered to main on its own runs its complete suite with one app worker ([Evidence for exact review](#evidence-for-exact-review)). Exact review may start once `scripts/heavy scripts/check` and the changed regressions run alone have passed, while that run continues. The merge waits for that run and the review. A passing one-worker run on the reviewed head is the delivery's complete hardware suite ([the owner's ruling of 2026-12-02](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/378#issuecomment-7333522194)).

Hosted Rust checks run on every PR, including an internal ticket PR, and never read or write local `check inputs` reuse receipts. On a local delivery checkout whose changes stay outside `check inputs`, `scripts/check` may reuse its covered phases from an earlier clean local pass with the same fingerprint while still running `source checks` on the clean reviewed head ([Reusing local `scripts/check` passes](parallel-work.md#reusing-local-scriptscheck-passes-check-inputs)); pass `--full` or `CUBA_CHECK_FULL=1` to force every phase. Keep the private cards and raw hardware evidence on the equipped machine. Report the verified revision, selection and result in the PR. Identify the retained run in the private handoff.

Use the [native suite reuse conditions](native-runs.md#native-runs) for matching fingerprints, cards, renderer and environment, and the [narrow wording-follow-up procedure](../../.claude/skills/implement-spec/SKILL.md#small-follow-up) where it applies. Recompare evidence when the candidate changes. Keep a failed delivery pending, reproduce the failed selector, isolate the change, review the fix and verify the replacement head.

A complete warm four-worker run on the owner's RTX 2080 Ti more than 10% above the inspected baseline triggers inspection of ranked durations and gate frequency under `EVID-8`. The run still counts as correctness evidence when it passes. A one-worker run reports its time and triggers no inspection by length (the same ruling). Material decision delay can trigger inspection earlier.

The baseline is the mean runner time of the inspected suite's complete runs: 796 s, from #605's three four-worker runs of the 186 selectors, 800 s and 792 s at `c6a11692` and 796 s at `abd74df9`, so the trigger is 875 s. Load at launch was 20.6, 6.0 and 11.7; another project's CPU job was running at the first two. #605's inspection kept the gate, and the owner approved its move from two workers to four on 2026-12-14 ([activation](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605#issuecomment-7701605953)): the two-worker baseline was 1172 s from #521's two 169-selector runs, and the last two-worker run before the change took 1228 s for 186 selectors at `1cd01dab`.

An inspection that keeps the gate records its suite's new mean here. A run above 25 minutes goes to the owner as an appetite decision, and no inspection moves the baseline above it. The [owner delegated this trigger](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521#issuecomment-7577894187) on 2026-12-10. It replaced a fixed 20 minutes, which fired on run-to-run spread: the unchanged 162-selector suite ran 1131–1208 s on `main`, a 6.8% spread, below the 10% margin.

For comparisons such as [#316](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/316), keep the hardware, cards, renderer, worker settings and target warmth comparable, and [compare complete runs](native-timing.md#comparing-complete-runs) from their records. `scripts/native-shards` and `scripts/native-pair` record the evidence filesystem and the load at launch. For any other run, record them yourself with `df -T` and `/proc/loadavg`. Distinguish lock or queue wait, build time, runner time, focused-test time and observed decision delay. Use the [paired timing script](native-timing.md#paired-focused-timings) for selected cases.

`scripts/native-shards` also records the three busiest processes by CPU over the second after it reads the load (`busiest at launch:`, or `unrecorded` when `top`'s table cannot be read; `top` itself can be one of the three). The load's first figure is a one-minute average, so it still carries a build that has just ended, which that second does not show. A statement about other work beside a run's launch cites the processes line.

## Before Vulkan

Run affected integration selectors when changing a report article, choice family, seat brief, or faction-view field. Use `scripts/heavy cargo test --locked --test integration -- -q <selector>...` to run the affected selectors in one scope with compact passing output. `-q` prints only counts. To confirm a test the ticket names, rerun with `--exact MODULE::TEST` after the `--`, replacing the selectors; the full path includes its file's module, such as `fangio_rally::`. Apply the rest of the checks for the [ticket's handoff](#tickets-and-deliveries).

| Change | Selectors |
|---|---|
| Report articles, summaries, or committed facts | `reports::` |
| Choice families or seat briefs | `seat_reference::`, `seat_briefs::` |
| Static seat brief text | `faction_seats::no_brief_depends_on_what_is_hidden` |
| Faction-view projection or choice ownership | `faction_seats::` |

When changing how a report receives committed facts, cover the whole action, a continuation starting after a relevant request or reply, and a cancelled attempt when the rules allow one. For a behavior-preserving change, run those assertions against the starting revision before changing the handoff.

A change that promises unchanged seat text cites the surface dump and comparison in [library-tests.md](library-tests.md#seat-text-parity).

A change that promises unchanged play, such as a refactor of the Sequence of Play, a dispatch table or a handoff, runs `scripts/route-diff BASE` from its candidate checkout before review, with the revision it started from as `BASE`, and records the printed summary and evidence directory in its handoff. It replays the named played routes (`tests/support/routes.rs`) at both revisions and compares the full `Observation` after every decision; it exits 0 when nothing differs, 1 when something does and 2 on an error. Each listed difference is an intended change named in the PR, or a defect to fix before review. Neither side is an oracle: the comparison shows only what changed, and rule expectations still come from the sources (foundation 2). It covers only the positions those routes reach. The script's header describes its worktrees, targets and output.

Before citing `scripts/route-diff` as evidence for a changed state, count the steps whose dumps hold that state by its field, for example `jq -c 'select(.record.paid_rally.pending_exchange != null)' DIR/candidate.jsonl | wc -l`. In #535's `scripts/route-diff 1c32283 b80a6ee` ([PR #538](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/538)), the routes reached paid Rally in 9 of 70 steps (`.record.paid_rally != null`), but a pending Base exchange in none.

`scripts/route-diff` keeps its two worktrees, `local/worktrees/route-diff/{base,candidate}`, and their targets, `local/target-route-diff-{base,candidate}` (about 350 MB each), on purpose, so the next run builds warm. They belong to no branch, so a cleanup that matches targets to branches misses them: remove them with `git worktree remove --force local/worktrees/route-diff/<side>` and `CARGO_TARGET_DIR=local/target-route-diff-<side> cargo clean --manifest-path Cargo.toml` when no run holds `local/route-diff.lock`.

A change that refuses, renames or relabels a choice can reach unchanged native regressions through game code. Supply each affected action with a repeatable `--choice ID` to include tests that quote it in their own bodies. The scanner matches exact string literals, including seat forms such as `option:directorio:terror`, `step:end-assault` and `9:end-assault`. For example, `scripts/native --changed-since BASE --choice directorio:terror --list` lists the inherited Kidnap handoff test that first failed in #549's full suite. Use the same arguments without `--list` to run the selected tests alone.

Search the native test sources (`tests/native.rs`, `tests/native/` and the library's native regressions under `src/`) for computed IDs, test helpers and prior serialized values such as `"unavailable"`. Run each affected test alone before the full suite and count it in the handoff. The literal scan covers directly quoted IDs.

When a briefing infers several choices from board state, play a qualifying position and a near miss that shares the premise but fails another required condition. Check each choice's explanation and support status in the match observation before Vulkan. The [#299 wording regression](../../tests/integration/persistence.rs) checks the explanations when Underground Guerrillas in Oriente qualify it for Terror while the space lacks an enemy piece for Ambush and the location required by Kidnap.

## Evidence for exact review

For the first probe of a new seat regression, run that selector alone. Reuse
the request patterns in [`commit_advance`](../../tests/native/card_advance.rs)
for a revision-bound Advance and [`map_keys::press`](../../tests/native/map_keys.rs)
for Enter or Space with the expected focused identity. In the settled reply, find the control in `table.controls`. When its `choice` is `true`, pass the action without its revision prefix to `Native::choose`. For example, `40:back-to-choice` means `Native::choose("back-to-choice")`. Use the full name in a direct seat request's `choice` field. For a named component, pass its name to `Native::activate`. Three common harness pitfalls (#552 retrospective): `construct::choose_row(&mut app, action)` toggles `option:<action>` before committing, so call `app.choose(action)` directly if you already pinned that row; `observation.spaces[*]` does not serialize Control (check rendered Control via `app.point("space:<id>")["table"]["status"]["control"]` after dismissing any open newspaper edition with `app.activate("edition", rev)`); and `tag_text(&briefing)` joins `title`, `entries[*]`, and `rules` without `briefing["rule"]` (assert `briefing["rule"]` directly).

When extending a playable endpoint, read the first settled reply from the
played position before freezing the first candidate for broader checks. Use
the offered choices and their owners to update the ticket's existing route
inventory. In the isolated probe, exercise each applicable distinct procedure,
any change of control between players, and the last legal map choice when the
action can still remain open after it. Compare the owner shown at the table
with the checked choice owner in each of those states. Exercise the applicable
submission, cancellation or refusal through the rendered controls. When the
played route cannot reach a required case, run the smallest prepared native
fixture before wider checks and mark it in the route inventory. The first
Raúl reply offered Base exchange and recovery alongside recruitment. The
revised probe also exercised the requester's withdrawal after the giver set
a transfer request aside and reached the exhausted map before finishing.
[#453](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/453)

Run every new or changed native regression alone before the broader focused selectors. Let the runner choose them by running `scripts/native --changed-since REV` through the [detached launcher](parallel-work.md#detached-local-checks) (forwarding `CUBA_TEST_CARDS` and the renderer `--setenv` overrides described there): it lists them in both test binaries, the library tests under the seat module included, runs them one at a time, and keeps the verdict log under `local/verification/` for exact review. `scripts/heavy scripts/native --changed-since REV --list` only prints the list.

REV is the work's base, such as `git merge-base HEAD origin/main` or the integration branch the ticket started from. A regression is listed when it is new, its own code changed, or its code names a changed or removed item of the native test sources, an import included, directly or through other test items. Names are matched without type or trait resolution, so a same-named item elsewhere can add regressions to the list. The runner also prints what it cannot tell: a changed or removed trait-impl item such as `Drop::drop`, which the compiler calls where no code names it, a changed glob import, a changed or removed module declaration, and a changed item no regression names.

When editing a single regression in a shared `tests/native/` module, qualify new paths (such as `std::io::BufRead::read_line`) or scope `use` imports inside that test function rather than at module level: a module-level import can match shared helpers by identifier (in #614, top-level `use std::io::Read` matched `Asked::ended` and pulled in 82 extra regressions, 83 total) and a trait import whose method calls do not name the trait identifier lands under `cannot tell`.

It does not compare a deleted file's items. Of the files the suite inputs hash (the `among` pathspec in `scripts/native`), it prints each deleted one under what it cannot tell, a module file moved under an unchanged declaration, from `x.rs` to `x/mod.rs`, included, and lists it with the changed paths outside the native tests, so the wider focused selectors apply to it too (#380). Write `--changed-since` first on the line, after `--test-threads=1` if that is given.

It prints affected regressions outside the runner's listing (such as those that require `occupancy-review`), a harness change, the changed paths outside the native tests, and the [native-changing verdict](#tickets-and-deliveries). Use `--choice ID` for direct literal references and choose wider focused selectors for other effects of game-code changes, as when #365 broke `native_inline_emblems_sit_on_their_baseline_inside_their_text`. Pass bare `native_<name>` filters from the [catalogue](native-catalogue.md), or confirm exact `module::` paths with `scripts/native --list` before starting a detached run. With nothing to run it says so and exits 0.

| Changed path | Wider focused native selectors |
|---|---|
| `src/tabletop/choice.rs` or `src/tabletop/popover.rs` (`map_focusable`, `pieces_focusable`, or Tab stops) | `focus_mark::native_focus_mark_is_on_what_enter_presses` |
| An opening action changes between inspection-only and playable, or its status pill changes | `native_action_choice_matches_layout_and_briefs_every_option` |
| `src/game/rally.rs` or `src/game/paid_rally.rs` serialized-shape changes | `rally::`, `card_advance::native_paid_rally_` |

To run one regression alone, use `scripts/heavy scripts/native --test-threads=1 --exact MODULE::TEST`. Read the table from the reply of the request that settled it: every full seat reply carries the whole observation and table, so an `observe` after a `settle` only repeats a request (#314). Give each launch probe its own socket. For a new held-client assertion, inspect the field in an actual retained reply before relying on its JSON path.

When a change touches most regressions, such as a harness change, a complete one-worker run with the [detached shard launcher](native-runs.md#detached-native-shards) stands in for those runs, since it runs the regressions one at a time. A change that reaches a regression marked "requires `occupancy-review`" also runs that regression with its [catalogue command](native-catalogue.md), since `scripts/native` does not select it. A change to the harness (`tests/native.rs`, or the library harness in `src/tabletop/seat.rs`) needs both kinds of run. Delivered to main on its own, its exact review may run alongside the one-worker run ([Tickets and deliveries](#tickets-and-deliveries)).

When initial review takes only a few minutes, waiting for it before launching the one-worker run avoids discarding an in-progress shard and unpacked captures on review fixes while still overlapping hosted CI with the shard run on the confirmed head (in #687, the RTX 2080 Ti one-worker run took 37m 24s for 174 app and 25 library tests, and interrupting shard 1 after 5 minutes left 446.5 MiB unpacked; #687 retro).

The harness enforces it. A settled reply is the reply of a successful settle, advance or capture that reports the table settled; a capture's reply carries the table it drew (#367). `Native::request` panics on an `observe` or `settle` sent after a settled reply with no request between. `Native::table` and `Native::settled_table` return that reply instead, and `Native::settle` sends a settle under the guard. `Native::again(Again::OtherDriver)`, or `Native::settle_for_agents`, settles again only when another driver (an agent session, `seat-wait`, or a test's own connection, such as typed text) may have changed the table. `Again::Elapsed` does so only after real time the seat clocks read, such as a session's silence. To see a later frame of a settled table, `advance` it.

The library harness's `ask` applies the same guard to in-process replies (#315, #367). Its `settled` returns the kept reply. Frames the test runs itself (`app.update()`) let the next read through, and `table_changed` declares a change no reply shows: one made in process, such as a fixture's count or a resize, or through the test's own connection.

The table's clock steps until loading settles, for a number of frames that can differ between runs, so a looping model, such as a Cash wad or a Terror bell, can be anywhere in its loop when a test starts. Before hovering over one, timing it or capturing it, step the clock to a chosen point of its loop, read from its `seek` in `table.wads` or `table.terror`; `to_frame` in [`src/tabletop/seat/tests/cash.rs`](../../src/tabletop/seat/tests/cash.rs) does this. #707's regression hovered from wherever loading had left the loop, and failed in some runs only.

To find every site a changed guard trips, let it log its caller and still send the request, and record whether the repeated reply's `observation` and `table` differ from the kept reply. One complete run, with the opt-in regressions run alone, then lists the sites and the repeats whose `observation` or `table` differed (#367). Those sites need a fresh reply. So does a site whose change depends on timing, such as a poll of another driver, even when its repeats matched. Keep that logging out of the commit.

To add a step to an existing regression, first find the later assertions that compare `observation`, `save_bytes()` or a capture with an earlier reply. Insert the step after them and after the last capture a comparison uses, such as one compared with a shared frame. Where a later assertion must still run after the step, re-read its compared value after the step only when the assertion's claim, such as "a refused submission changes nothing", holds against the new value, and say so in a comment. #368's transfer step, first placed before such a capture, now runs after the mid-Construct restart and re-reads `paid_bytes`.

Before exact review, link an executed run in the ticket handoff for each procedure and player route the ticket requires. Identify how the position was reached, including any headless lead-up before native launch or a prepared rule fixture. For a preview, name the case shown. For a route that commits a decision, name the committed case and show the submission and resulting player observation. When the ticket requires reopening, say which committed case was reopened and in which run.

Point to the assertion or captured observation for each player-visible transition the ticket changes. In [#546's Limited March regression](../../tests/native/card_17_march.rs), 26July's Rally creates Directorio's Limited offer. The selector checks the map choices and the move preview with an empty removal list. It reopens the plan, commits Finish through the faction seat, checks the settlement, then reopens the committed result and advances to Government's opening decision on card 18. For a changed briefing or a route that offers removal, link the run that inspects that briefing or exercises the removal choice.

Choose preceding actions that change a legal choice, carry a different menu into execution, or change the completed result's wording. For #544, 26July's Rally adds a Camagüey Attack target. Its Attack with Ambush leaves an Event offer in Directorio's opening menu and must still be credited as Attack when Directorio finishes.

For an authored layout comparison, link the measured bounds and the native capture. Check each required fixed detail using the rendered pixels when the seat reports no bounds for it. The [paid Rally exchange regression](../../tests/native/card_advance.rs) checks the divider above the selected row this way. When capturing a new or changed space popover button variant, include a longest-named reachable space (such as an Economic Center or `camaguey-province`) alongside any route space so horizontal overflow and subtitle wrapping are visually checked.

When the ticket promises an owner package, link the [complete packaged rehearsal](seat.md#native-owner-handoff) before review. Show the promised previews, a committed result and reopening of its isolated run copy when the route includes those steps. Verify that reopening preserves the package seed.

For a changed decision panel, verify the bounds in that rehearsal at each step that changes the instruction, rows or headings. Check that the instruction clears the first control, the rows stay in order and clear one another, and any heading labels the choices still offered. The [Santiago-to-Havana regression](../../tests/native/card_17_attack.rs) checks these during selection, after payment, after the roll, with a removal left, and at Finish. The [human March regression](../../tests/native/card_17_infiltrate.rs) exercises the human-owned typography and checks rendered glyphs inside each option, the popover button, and the confirmation.

When extending a playable endpoint, check both the open action and the completed result. If the action can remain open after its last legal map choice, reach that state before completing it. Verify that no legal map choices remain and inspect the paid and excluded spaces, as applicable. At completion, check decision ownership in the held client, the map state and the recorded actions on the Sequence of Play. When the ticket requires reopening, compare the same observations after reopen.

## Software Vulkan

At normal shutdown, the detached-session harness retains each session's distinct
`*-quit-runtime.log` before any restart or teardown and fails on any unexpected
warning or error recorded there. Every native test must finish each launched
session explicitly (through `Native::quit`, `Native::quit_by_request`, or
`Native::finish_session`, routing successful recovery and occupancy launches
through `Native`); launching while a session is live or returning with a live
session panics (#687). For a software Vulkan run, set
`CUBA_NATIVE_SOFTWARE_VULKAN=1` to permit Bevy's exact software-renderer
warning. Every other warning and error still fails the check. The retained
session logs include the original warning. Keep the command and renderer
settings with the result.

Set `CUBA_TEST_CARDS` to the [private card directory](../../README.md#where-files-live). On a host with Mesa's llvmpipe Vulkan driver at the path below, run the restart regression.

```sh
CUBA_NATIVE_SOFTWARE_VULKAN=1 \
  VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json WGPU_BACKEND=vulkan \
  scripts/heavy scripts/native --test-threads=1 native_controls_hover_camera_finish_and_process_restarts
```
