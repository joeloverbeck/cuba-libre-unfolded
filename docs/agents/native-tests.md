# Native regressions

Sections:
- [Tickets and deliveries](#tickets-and-deliveries) — hardware gates, `native-changing` classification and `EVID-8` timing rules.
- [Before Vulkan](#before-vulkan) — fast integration selectors to run before native tests.
- [Evidence for exact review](#evidence-for-exact-review) — `--changed-since` discovery, authored layout comparisons and required records.
- [Desktop launch smoke](#desktop-launch-smoke) — `scripts/smoke-play` for launch, card-admission and refusal verification.
- [Map and camera preflight](#map-and-camera-preflight) — preflight checks for map/camera changes.
- [Persistent table controls](#persistent-table-controls) — main-view regression for persistent controls.
- [Card advances and Event decisions](#card-advances-and-event-decisions) — focused selectors for card 17–21 transitions and Events.
- [Software Vulkan](#software-vulkan) — software Vulkan fallback limits.
- [Paired focused timings](#paired-focused-timings) · [Comparing complete runs](#comparing-complete-runs) · [Measuring the parallel tail](#measuring-the-parallel-tail) — timing and shard-balance tools.
- [Regression catalogue](native-catalogue.md) — one bullet per ignored native regression (checked by `scripts/check`).

## Tickets and deliveries

Choose the cheapest interface that can expose the failure. A permanent native regression names the failure in the running game that it protects against. Keep a representative player route for each distinct interaction. Start additional cases from the nearest valid same-build position when the lead-up only supplies setup. Preserve the real lead-up, live input, clocks, restarts, client handoffs and captures wherever the claim depends on them.

| Handoff | Checks and record |
|---|---|
| Candidate to the owner for a playtest | Run `scripts/heavy scripts/check` and the focused native routes the change needs on that head, then hand the build over. The complete suite gates the delivery rows below, not this handoff. In #547, three handoffs that followed a complete suite reached the owner 34 to 37 minutes after their commits, and the one without it after 21 ([#605](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605)). |
| Reviewed child to its spec's integration branch | Run `scripts/heavy scripts/check`, the affected Rust selectors and the focused native routes the ticket needs. Record the revision, selector, result and required observation, capture or reopen in the ticket handoff. Run earlier full verification if the ticket calls for it or a high-risk harness change requires it. |
| Standalone native-changing PR to main | Run `scripts/heavy scripts/check`, the required hosted Rust check and a full private-card hardware suite on the reviewed delivery head, with four app workers on the owner's RTX 2080 Ti ([Detached native shards](parallel-work.md#detached-native-shards) has the command and the fallback). Record the native evidence in the PR. |
| Reviewed native-changing integration branch to main | Run the same delivery checks on the reviewed integration head. The PR links the child handoffs and records the complete hardware result. |

Finish any missing focused continuation before starting the complete standalone suite. Once the handoff links executed evidence for the changed routes, the complete suite may start on the candidate alongside exact review. It covers its own suite-input fingerprint: a review fix that changes a file the suite inputs hash voids it for the new head ([#368](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/368), [parallel-work.md](parallel-work.md#builds), "Native suite"). When that fix is limited to wording and the cards, renderer and environment match, the new head takes the [implement skill's](../../.claude/skills/implement/SKILL.md#delivery) focused native checks for its review.

A standalone delivery still closes only on a complete run whose suite inputs match the merged tree ([issue-tracker.md](issue-tracker.md#closing-issues), "Closing issues"). In #548, a rustdoc-only fix changed the suite inputs and the close waited on a second complete run. The earlier head's route evidence meets the focused-continuation condition above, so start the new head's complete run as soon as its repository check passes, alongside its focused checks.

A change is **native-changing** when it changes what the game app or `tests/native.rs` builds, runs or reads, such as game code, Atlas assets, layout records or the native harness. A change to code that neither reaches, such as a command that neither calls, is not native-changing ([#366](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/366#issuecomment-7311935783)).

Development commands that the harness never runs live in `cuba-dev`, a crate of their own in `tools/` that the native build neither compiles nor runs ([ADR 0005](../adr/0005-development-commands-live-in-their-own-crate.md)). The suite inputs exclude its sources, `tools/src`, so a change confined to them, a new command included, keeps the fingerprint and reads not native-changing; its manifest, `tools/Cargo.toml`, stays an input. The verdict cannot tell which of `cuba-tools`' modules the harness reaches, so it counts all of `cuba-tools` as game code, and a PR that changes it alters the `scripts/native --inputs` fingerprint and claims no earlier hardware run for its head.

Classify a delivery at exact review, from the diff, not at activation: in #370 an activation's "not native-changing" went stale when implementation moved a test helper into game code. `scripts/native --changed-since REV`, from the work's base, ends its report, before any regression runs, with a `native-changing verdict:` line and one line for each thing the verdict rests on (#384).

**Native-changing** names each changed game item, harness file or file that game or harness code includes by a literal `include_str!`, `include_bytes!` or `include!` path. **Cannot tell** names each path it cannot classify, such as `Cargo.toml`, `scripts/native`, a deleted file or an Atlas file no literal include in game or harness code names, and each file that includes another by a non-literal path; treat it as native-changing unless the owner rules otherwise for that delivery. **Not native-changing** means every changed path is test code, changes game code only in plain comments or layout, or lies outside what the app and harness build or read. A doc comment (`///`, `//!`) belongs to its item, so a change to one is native-changing to the verdict (#567); a review fix limited to such wording follows the paragraph after the table above.

The verdict classifies the files the suite inputs hash. The exclusions of the `among` pathspec in `scripts/native` (Markdown, `docs`, `.claude`, `.github`, `scripts/check`, `scripts/check-native-fixtures` and the others it names) are taken as paths the app and harness never build or read, and the verdict follows them. A changed file that game or harness code includes but the pathspec leaves out does not change the verdict; the report names it on a `note:` line after the verdict. The one such file is `docs/player-instructions.md`. In game code, only `cuba-tools player-folders` reads it, and the native suite never runs that command; #392's investigation also found a phrase of it absent from the app and native test binaries it built.

If the native suite comes to read an excluded file, add it to the suite inputs. A change that adds or alters an include in game or harness code is itself native-changing. This rule replaces the direct check that the owner's ruling 2 on #384 kept: the owner asked for an investigation and activated its result, [#392](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/392), on 2026-12-02.

**Whether the native suite reads a file.** A classification, ruling question or brief that rests on whether the app or the native harness reads a file cites a probe of three steps, each with its command and result. In #384 a ruling recommended without one was reversed by #392.

1. Find what includes or opens the file (`git grep -n -F -- 'FILE' src tests`), and follow its callers to an entry point: the app, a `cuba-player` or `cuba-tools` subcommand, or a test.
2. Search the harness for that entry point: `git grep -n -F -- 'ENTRY' tests/native.rs tests/native`.
3. Search the built binaries for a phrase of the file: `grep -c -F -- 'PHRASE' TARGET/debug/cuba-libre TARGET/debug/build/cuba-libre-unfolded/HASH/out/native-HASH`, with `TARGET` the worktree's Cargo target and `native-HASH` the native test binary (`cargo test --locked --features tabletop --no-run` prints its exact `Executable tests/native.rs (...)` path; use `TARGET/debug/cuba-libre`, not a `cuba_libre-*` unit-test binary). This step covers text compiled in, such as by `include_str!`: the linker drops code nothing calls, so a count of 0 shows the build never reaches that text, and a match shows only that it is linked. A file read at run time never shows here, so for one, steps 1 and 2 decide.

Code that only an exact `#[cfg(test)]` compiles, the library's native regressions included, is not native-changing, nor is the integration-test crate. `cuba-tools` counts as game code, every module of it, since the harness runs its `seat` and `seat-wait` commands. That replaced the exemption of its former `native_changes` module ([the owner's ruling of 2026-12-02](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/384#issuecomment-7335988693)) when the command moved to `cuba-dev` ([#575](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/575)). `cfg(any(test, …))` counts as game code. The library counts whole, whether or not the app calls an item. The `verdict` module of `native-changes` documents each rule.

A harness change delivered to main on its own runs its complete suite with one app worker ([Evidence for exact review](#evidence-for-exact-review)). Exact review may start once `scripts/heavy scripts/check` and the changed regressions run alone have passed, while that run continues. The merge waits for that run and the review. A passing one-worker run on the reviewed head is the delivery's complete hardware suite ([the owner's ruling of 2026-12-02](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/378#issuecomment-7333522194)).

Hosted Rust checks run on every PR, including an internal ticket PR. Keep the private cards and raw hardware evidence on the equipped machine. Report the verified revision, selection and result in the PR. Identify the retained run in the private handoff.

Use the [native suite reuse conditions](parallel-work.md#builds) for matching fingerprints, cards, renderer and environment, and the [narrow wording-follow-up procedure](../../.claude/skills/implement-spec/SKILL.md#small-follow-up) where it applies. Recompare evidence when the candidate changes. Keep a failed delivery pending, reproduce the failed selector, isolate the change, review the fix and verify the replacement head.

A complete warm four-worker run on the owner's RTX 2080 Ti more than 10% above the inspected baseline triggers inspection of ranked durations and gate frequency under `EVID-8`. The run still counts as correctness evidence when it passes. A one-worker run reports its time and triggers no inspection by length (the same ruling). Material decision delay can trigger inspection earlier.

The baseline is the mean runner time of the inspected suite's complete runs: 796 s, from #605's three four-worker runs of the 186 selectors, 800 s and 792 s at `c6a11692` and 796 s at `abd74df9`, so the trigger is 875 s. Load at launch was 20.6, 6.0 and 11.7; another project's CPU job was running at the first two. #605's inspection kept the gate, and the owner approved its move from two workers to four on 2026-12-14 ([activation](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/605#issuecomment-7701605953)): the two-worker baseline was 1172 s from #521's two 169-selector runs, and the last two-worker run before the change took 1228 s for 186 selectors at `1cd01dab`.

An inspection that keeps the gate records its suite's new mean here. A run above 25 minutes goes to the owner as an appetite decision, and no inspection moves the baseline above it. The [owner delegated this trigger](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521#issuecomment-7577894187) on 2026-12-10. It replaced a fixed 20 minutes, which fired on run-to-run spread: the unchanged 162-selector suite ran 1131–1208 s on `main`, a 6.8% spread, below the 10% margin.

For comparisons such as [#316](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/316), keep the hardware, cards, renderer, worker settings and target warmth comparable, and [compare complete runs](#comparing-complete-runs) from their records. `scripts/native-shards` and `scripts/native-pair` record the evidence filesystem and the load at launch. For any other run, record them yourself with `df -T` and `/proc/loadavg`. Distinguish lock or queue wait, build time, runner time, focused-test time and observed decision delay. Use the [paired timing script](#paired-focused-timings) for selected cases.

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
for Enter or Space with the expected focused identity. In the settled reply,
find the control in `table.controls`. When its `choice` is `true`, pass the
action without its revision prefix to `Native::choose`. For example,
`40:back-to-choice` means `Native::choose("back-to-choice")`. Use the full
name in a direct seat request's `choice` field. For a named component, pass
its name to `Native::activate`.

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

It does not compare a deleted file's items. Of the files the suite inputs hash (the `among` pathspec in `scripts/native`), it prints each deleted one under what it cannot tell, a module file moved under an unchanged declaration, from `x.rs` to `x/mod.rs`, included, and lists it with the changed paths outside the native tests, so the wider focused selectors apply to it too (#380). Write `--changed-since` first on the line, after `--test-threads=1` if that is given.

It prints affected regressions outside the runner's listing (such as those that require `occupancy-review`), a harness change, the changed paths outside the native tests, and the [native-changing verdict](#tickets-and-deliveries). Use `--choice ID` for direct literal references and choose wider focused selectors for other effects of game-code changes, as when #365 broke `native_inline_emblems_sit_on_their_baseline_inside_their_text`. Pass bare `native_<name>` filters from the [catalogue](native-catalogue.md), or confirm exact `module::` paths with `scripts/native --list` before starting a detached run. With nothing to run it says so and exits 0.

| Changed path | Wider focused native selectors |
|---|---|
| `src/tabletop/choice.rs` or `src/tabletop/popover.rs` (`map_focusable`, `pieces_focusable`, or Tab stops) | `focus_mark::native_focus_mark_is_on_what_enter_presses` |
| An opening action changes between inspection-only and playable, or its status pill changes | `native_action_choice_matches_layout_and_briefs_every_option` |
| `src/game/rally.rs` or `src/game/paid_rally.rs` serialized-shape changes | `rally::`, `card_advance::native_paid_rally_` |

To run one regression alone, use `scripts/heavy scripts/native --test-threads=1 --exact MODULE::TEST`. Read the table from the reply of the request that settled it: every full seat reply carries the whole observation and table, so an `observe` after a `settle` only repeats a request (#314). Give each launch probe its own socket. For a new held-client assertion, inspect the field in an actual retained reply before relying on its JSON path.

When a change touches most regressions, such as a harness change, a complete one-worker run with the [detached shard launcher](parallel-work.md#detached-native-shards) stands in for those runs, since it runs the regressions one at a time. A change that reaches a regression marked "requires `occupancy-review`" also runs that regression with its [catalogue command](native-catalogue.md), since `scripts/native` does not select it. A change to the harness (`tests/native.rs`, or the library harness in `src/tabletop/seat.rs`) needs both kinds of run. Delivered to main on its own, its exact review may run alongside the one-worker run ([Tickets and deliveries](#tickets-and-deliveries)).

The harness enforces it. A settled reply is the reply of a successful settle, advance or capture that reports the table settled; a capture's reply carries the table it drew (#367). `Native::request` panics on an `observe` or `settle` sent after a settled reply with no request between. `Native::table` and `Native::settled_table` return that reply instead, and `Native::settle` sends a settle under the guard. `Native::again(Again::OtherDriver)`, or `Native::settle_for_agents`, settles again only when another driver (an agent session, `seat-wait`, or a test's own connection, such as typed text) may have changed the table. `Again::Elapsed` does so only after real time the seat clocks read, such as a session's silence. To see a later frame of a settled table, `advance` it.

The library harness's `ask` applies the same guard to in-process replies (#315, #367). Its `settled` returns the kept reply. Frames the test runs itself (`app.update()`) let the next read through, and `table_changed` declares a change no reply shows: one made in process, such as a fixture's count or a resize, or through the test's own connection.

To find every site a changed guard trips, let it log its caller and still send the request, and record whether the repeated reply's `observation` and `table` differ from the kept reply. One complete run, with the opt-in regressions run alone, then lists the sites and the repeats whose `observation` or `table` differed (#367). Those sites need a fresh reply. So does a site whose change depends on timing, such as a poll of another driver, even when its repeats matched. Keep that logging out of the commit.

To add a step to an existing regression, first find the later assertions that compare `observation`, `save_bytes()` or a capture with an earlier reply. Insert the step after them and after the last capture a comparison uses, such as one compared with a shared frame. Where a later assertion must still run after the step, re-read its compared value after the step only when the assertion's claim, such as "a refused submission changes nothing", holds against the new value, and say so in a comment. #368's transfer step, first placed before such a capture, now runs after the mid-Construct restart and re-reads `paid_bytes`.

Before exact review, link an executed run in the ticket handoff for each procedure and player route the ticket requires. Identify how the position was reached, including any headless lead-up before native launch or a prepared rule fixture. For a preview, name the case shown. For a route that commits a decision, name the committed case and show the submission and resulting player observation. When the ticket requires reopening, say which committed case was reopened and in which run.

Point to the assertion or captured observation for each player-visible transition the ticket changes. In [#546's Limited March regression](../../tests/native/card_17_march.rs), 26July's Rally creates Directorio's Limited offer. The selector checks the map choices and the move preview with an empty removal list. It reopens the plan, commits Finish through the faction seat, checks the settlement, then reopens the committed result and advances to Government's opening decision on card 18. For a changed briefing or a route that offers removal, link the run that inspects that briefing or exercises the removal choice.

Choose preceding actions that change a legal choice, carry a different menu into execution, or change the completed result's wording. For #544, 26July's Rally adds a Camagüey Attack target. Its Attack with Ambush leaves an Event offer in Directorio's opening menu and must still be credited as Attack when Directorio finishes.

For an authored layout comparison, link the measured bounds and the native capture. Check each required fixed detail using the rendered pixels when the seat reports no bounds for it. The [paid Rally exchange regression](../../tests/native/card_advance.rs) checks the divider above the selected row this way.

When the ticket promises an owner package, link the [complete packaged rehearsal](seat.md#native-owner-handoff) before review. Show the promised previews, a committed result and reopening of its isolated run copy when the route includes those steps. Verify that reopening preserves the package seed.

For a changed decision panel, verify the bounds in that rehearsal at each step that changes the instruction, rows or headings. Check that the instruction clears the first control, the rows stay in order and clear one another, and any heading labels the choices still offered. The [Santiago-to-Havana regression](../../tests/native/card_17_attack.rs) checks these during selection, after payment, after the roll, with a removal left, and at Finish. The [human March regression](../../tests/native/card_17_infiltrate.rs) exercises the human-owned typography and checks rendered glyphs inside each option, the popover button, and the confirmation.

When extending a playable endpoint, check both the open action and the completed result. If the action can remain open after its last legal map choice, reach that state before completing it. Verify that no legal map choices remain and inspect the paid and excluded spaces, as applicable. At completion, check decision ownership in the held client, the map state and the recorded actions on the Sequence of Play. When the ticket requires reopening, compare the same observations after reopen.

## Desktop launch smoke

Use a fresh checkout of the exact candidate in the ordinary Ubuntu desktop session. Record the revision, selected save path, observed window and result, and log paths. Keep the private inputs and the source path out of Git and the PR.

For a newly required face, run the clean and prior-installation smoke in private X11 on the reviewed delivery SHA. Supply an isolated preceding `XDG_DATA_HOME` containing the installed cards, remembered source and a `task.json` that the candidate can replay with Pass or Advance offered. A save prepared by the candidate can seed this copy. The helper checks acquisition, camera movement, one checked choice and restart, and both face refusals. Inspect its captured windows.

```sh
scripts/heavy scripts/smoke-play "$CUBA_PRIVATE_CARD_SOURCE" \
  "$CUBA_LAUNCH_EVIDENCE" "$CUBA_PREVIOUS_PROFILE" card-21.png
```

Omit the last two arguments for the clean-install and restart checks alone. Use the manual steps for a save-selection change that needs an incompatible seed save.

### Clean data

Set `CUBA_PRIVATE_CARD_SOURCE` to the absolute path of the private originals and `CUBA_LAUNCH_EVIDENCE` to an unused directory under the main checkout's `local/verification/`. Isolate the per-user data so the command has to provision its cards and create a save.

```sh
mkdir -p -- "$CUBA_LAUNCH_EVIDENCE"
XDG_DATA_HOME="$CUBA_LAUNCH_EVIDENCE/data" \
  scripts/heavy scripts/play --card-source "$CUBA_PRIVATE_CARD_SOURCE" \
  >"$CUBA_LAUNCH_EVIDENCE/first-launch.log" 2>&1
XDG_DATA_HOME="$CUBA_LAUNCH_EVIDENCE/data" \
  scripts/heavy scripts/play \
  >"$CUBA_LAUNCH_EVIDENCE/restart.log" 2>&1
```

For each launch, verify that the **Cuba Libre Unfolded — tactical candidate** window displays the prepared table and close it without playing a move. Verify that the first launch creates `data/cuba-libre-unfolded/saves/task.json` and the second resumes it.

### Existing installation

For launcher changes or changes to the required private cards, also run the plain README command against an isolated copy of the preceding installation. Copy its installed cards, remembered source, default save and any adjacent `.previous` under `cuba-libre-unfolded/` and set `XDG_DATA_HOME` to that directory's parent. For a newly required card, verify that the launcher installs it with the admitted hash. For changes to save selection, use an incompatible default save for this case and verify that the launcher selects a separate save.

Verify that the table accepts camera movement and a player choice, and that relaunching with the README command resumes that choice. Record the revision before and after the choice and capture the restarted window showing its result. Use `cmp` against untouched reference copies to verify any refused save and its `.previous` are preserved byte for byte.

### Window and input

On X11, find visible candidates with `xdotool search --onlyvisible --name '^Cuba Libre Unfolded'`. Read `_NET_WM_NAME` and `_NET_WM_PID` with `xprop -id WINDOW` and require the exact UTF-8 title. Check the process's NUL-separated `/proc/PID/cmdline` for the isolated `--save` argument before capturing or closing the window. Use the window's close control or send `WM_DELETE_WINDOW` to that window when automating.

For agent-operated input, close the desktop window and open the selected save through the [development seat](seat.md#launch-and-connect). Observe the revision. Point at `space:las-villas` and settle the hover before right-dragging there. Compare the settled camera before and after the drag. Use the seat to pin and commit an offered choice, such as **Pass** on the prepared opening. Verify that the choice advances the revision, then close the seat before relaunching the desktop.

### Packaged resize and zoom

Before handing over a package that changes window sizing or text that scales during play, run the exact packaged binary on a playable checkpoint with visible quantities. Exercise both the owner's 3840×2160 reference and the observed 6010×3318 Xwayland window at 2×. Use private X11 on the NVIDIA renderer with `xvfb-run`, `xdotool`, `xprop`, `xrdb`, `xauth`, `dbus-run-session`, `nvidia-smi`, `jq`, `ffmpeg` and `rg` available.

```sh
scripts/heavy scripts/rehearse-review \
  "$package/cuba-libre" "$package/atlas" "$CUBA_TEST_CARDS" "$checkpoint" \
  "$evidence/zoom-3840" 3840x2160
```

Repeat with `"$evidence/zoom-6010" 6010x3318`. Use fresh evidence directories and a same-build save. Add `-- GAME_OPTIONS...` after the size when the packaged preview needs display options. The rehearsal checks the physical size reported by X11 and Bevy, samples only the game's GPU memory over twelve zoom and Home cycles, uses **Save · quit** and compares the disposable save with the input. Inspect `home.png`, `zoom.png` and `returned-home.png` for actual rendering and return. Retain them with `window.log`, `window-after-zoom.log`, `app.log`, `gpu.tsv`, `inputs.sha256` and the exact invocation and package manifest.

The default 128 MiB growth allowance is between the observed steady repaired build and the earlier 512 MiB growth on the RTX 2080 Ti in #268. The first zoom cycle provides the baseline. Set `CUBA_REVIEW_VRAM_GROWTH_MIB` to a measured allowance when the driver or workload warrants it. For another renderer, record the corresponding process-level measurements via its tooling during the same desktop exercise.

## Map and camera preflight

Before a broad suite for map geometry, camera, or projected piece labels, run the relevant in-process checks in a focused call. Use the actual ray-hit regression for piece placement and the rendered-border regression for a camera change that can alter the loading backdrop.

```sh
scripts/heavy scripts/native --test-threads=1 --exact \
  tabletop::seat::tests::motion::native_motion_leaves_the_new_active_target_pickable_during_terror \
  tabletop::seat::tests::native_the_slip_shows_loading_then_an_earlier_build_s_save_refused
```

For changes to bell framing, run `native_terror_bells_loop_seamlessly_out_of_step_and_hover_their_space` early as well. When reviewing a failure, inspect the actual ray hit or the measured pixels before attributing the result to gameplay. These focused controls complement the required final checks on the reviewed revision.

## Persistent table controls

When adding or moving a control visible on the ordinary table, run the 4K main-view regression before integrating the ticket. It checks the authored layout and exposed board areas as well as the controls' effects on picking and camera input. Set `CUBA_TEST_CARDS` to the [private card directory](../../README.md#where-files-live).

```sh
scripts/heavy scripts/native --exact main_view::native_main_view_fills_the_window_and_matches_its_layout
```

## Card advances and Event decisions

Set `CUBA_TEST_CARDS` to the [private card directory](../../README.md#where-files-live). Run the checks that reach the changed behavior before integrating the ticket.

Start the endpoint's first worked route with the retained playthrough's seed
and decisions when the ticket names one. For a newly displayed card, check
the public card facts, including the printed faction order, against the pinned
source page. Inspect one decision's preview in the native briefing, then
check the saved confirmation and the receiving faction's held seat view.
Compare the committed facts and action report after reopening at the
ticket's required point.

When extending play past the previous build end, run the seat-state regression on the extended build. It follows mixed human and agent seats through card advance, wakes a waiting agent for its owed placement, and verifies that a held Rally stays open after Directorio spends its last Resource. It stops on card 19, so it does not check the new endpoint: check the seat states there in that endpoint's own regression, as the Twelve regressions do for card 20.

```sh
scripts/heavy scripts/native --exact seat_controls::native_each_seat_state_is_shown_and_a_held_choice_is_taken_back
```

When the decision owner and choice owner can differ, exercise both directions of mixed seating. A human choice owner can confirm while the decision owner's agent holds the decision. A human decision owner can inspect an agent-held choice, with pointer and keyboard confirmation disabled. The Manifesto regressions cover those two directions in order.

```sh
scripts/heavy scripts/native --exact \
  card_advance::native_manifesto_side_decisions_refresh_the_map_and_resume_the_placement \
  card_advance::native_manifesto_declines_wake_held_syndicate_and_resume_in_order
```

When changing an Event result, exercise it with a human executor. Check that the completed result shows each affected faction's committed outcome and gives access to the next decision when no edition is available. Reopen the same-build save and check that the result and next decision are restored. The four-placement Manifesto regression covers this path.

```sh
scripts/heavy scripts/native --exact card_advance::native_manifesto_records_four_placements_and_restores_the_result
```

The paid Rally regression continues from a played Manifesto through pointer and keyboard controls at 3840 × 2160. It branches at the same saved pre-payment state, checks the fixed Pay geometry and both payments, reopens the result, then repeats zero with a held Directorio client.

```sh
scripts/heavy scripts/native --test-threads=1 --exact card_advance::native_paid_rally_previews_and_pays_for_camaguey_on_both_routes
```

For the advance from card 19, also run:

```sh
scripts/heavy scripts/native --test-threads=1 --exact card_advance::native_the_twelve_opens_on_the_played_havana_board_for_a_held_seat
```

For the advance from card 20's completed Construct to *Fangio* (#399), run `card_advance::native_fangio_opens_from_card_20_construct_with_raul_preview`: from card 20 Construct with Profit (carrying Cash and a card 20 public Proclamation forward), it verifies `card-22.png` (*Raúl*) admission and refusal before opening/creating a save, advances to *Fangio* (22 played, 30 deck, *Raúl* preview), checks Sequence of Play and Government's 1st Eligible explanation, compares both card tags (verifying *Raúl*'s two inactive lasting-effect alternatives fit cleanly above `hint`) and faction-seat facts, inspects both Event briefings, refuses repeated advances, and reopens and reconnects without repeating the advance. Evidence goes to `local/verification/issue-399/` when run directly.

```sh
scripts/heavy scripts/native --test-threads=1 --exact card_advance::native_fangio_opens_from_card_20_construct_with_raul_preview
```

For *Fangio*'s shaded Event and Directorio's 2nd Eligible handoff (#401), run `fangio_shaded::native_fangio_shaded_edits_commits_and_hands_off_to_directorio`. From card 20 Construct with Profit (Las Villas closed Casino + Havana Syndicate Cash carried forward), it opens shaded *Fangio*, checks single-line `reason_bounds` fit on space tags (open/cash, selected Cash, selected Open, refused Casino and non-Casino spaces), and inspects Las Villas's closed-only Casino popover and Havana's holder rows (including existing Cash stack).

It then edits, replaces and removes selections by pointer and keyboard (including panel `option:fangio:shaded:unselect:las-villas`) without board mutation, checks the combined `ON COMMIT` list, restarts while editing and after commit, asserts and captures the shaded Fangio Edition at 4K, compares faction-seat views and Directorio's `join` seat brief, checks Directorio's 2nd Eligible handoff panel, and refuses wrong-seat, stale and repeated submissions without mutation. Evidence goes to `local/verification/issue-401/` when run directly.

```sh
scripts/heavy scripts/native --test-threads=1 --exact fangio_shaded::native_fangio_shaded_edits_commits_and_hands_off_to_directorio
```

For Government's mid-Event side decisions during either *Fangio* text, generalized R 4.5.2 Cash-holder removal, obsolete shaded selection refusal/replacement, and inspection-only voluntary Cash transfer visibility (#402), run `fangio_side::native_fangio_side_decisions_and_cash_holder_removal`:

```sh
scripts/heavy scripts/native --test-threads=1 --exact fangio_side::native_fangio_side_decisions_and_cash_holder_removal
```

For The Twelve's shaded Event, also run:

```sh
scripts/heavy scripts/native --test-threads=1 --exact card_advance::native_the_twelve_removes_a_chosen_havana_mix_and_hands_play_to_syndicate
```

For 26July's side decisions during that Event, also run:

```sh
scripts/heavy scripts/native --test-threads=1 --exact card_advance::native_the_twelve_side_decisions_refresh_the_tie_and_resume_the_event
```

For Syndicate's 2nd Eligible action after that Event, the endpoint's own regression plays Construct in Las Villas by pointer, Havana through a held Syndicate client, and Finish, which ends card 20; it checks wrong-seat, duplicate and stale refusals, a restart mid-Construct and after the card ends, and every client's seat state there. Before Construct it pins both Construct briefings and captures them (`construct-briefing`, `construct-profit-briefing`): their values on their measured lines, the first ending "Government- or Syndicate-" (#356), and their titles beside their own rules, "R 3.3.5" and "R 3.3.5, 4.5.1" (#355, #508). From the same decision it Passes by keyboard and checks Government's held seat as 2nd Eligible. Evidence goes to `local/verification/issue-344/` when run directly.

```sh
scripts/heavy scripts/native --test-threads=1 --exact syndicate_card_20::native_syndicate_constructs_or_passes_on_card_20_and_the_seats_follow
```

Construct with Profit has its own regression from the same decision (#346): it pays Las Villas, opens Profit mode, checks the highlighted space, the side switch, the reason callouts (unmoved a frame after settling) and Havana's holder rows, selects by pointer, removes the selection with its × row by pointer and by keyboard, restarts in Profit mode, leaves and selects again by keyboard, refuses a wrong seat, an absent piece and a stale identity from held clients, commits through the held Syndicate client, restarts after the commit with the wad at rest, and finishes card 20 with the action drawn in the Operation + Special Activity box. Evidence goes to `local/verification/issue-346/` when run directly.

```sh
scripts/heavy scripts/native --test-threads=1 --exact syndicate_card_20::native_construct_with_profit_places_cash_in_havana
```

Profit's Close side has its own (#347): after Las Villas and a Place selection, the switch to Close clears it and draws a +3 tag per open Casino; it toggles La Habana's tag by pointer and Havana's on and off by keyboard, restarts in Close mode, refuses a wrong seat and an absent Casino from held clients, commits through the held Syndicate client (11 → 14, La Habana's Control gone and Construct refusing it), restarts after the commit and finishes card 20. Evidence goes to `local/verification/issue-347/` when run directly.

```sh
scripts/heavy scripts/native --test-threads=1 --exact syndicate_card_20::native_construct_with_profit_closes_la_habana_for_resources
```

A space popover's clash with the score tooltips has its own (#354): from the same decision it opens La Habana's Construct popover and rests on each faction's emblem and margin, then closes the popover and opens each tooltip, and reopens the popover by keyboard under an open tooltip; it also checks that the hover tags and the popover each draw on one layer (`table.layers`):

```sh
scripts/heavy scripts/native --test-threads=1 --exact syndicate_card_20::native_an_open_space_popover_keeps_every_score_tooltip_closed
```

A removed holder's Cash has its own regressions (#348): from the same Profit, prepared by checked decisions, Syndicate returns its Guerrilla holding the Cash. The first checks the piece popover's holder rows, the warning and Remove only on a chosen row, commits a transfer to Government's Troops by pointer with the wad departing and the Troop splitting midway, restarts with the wad at rest, reaches the rows and Cancel by keyboard from the saved position before it, refuses a wrong seat, a return without a destination, an absent receiver and a stale identity from held clients, and lets the held Syndicate give the Cash to Government's Police, its report stating it. The second plays the two-Directorio mix, where both Syndicate Guerrillas stay: the popover offers the Guerrilla holding none or the holder, and the pointer returns the holder with its Cash removed to Available. Evidence goes to `local/verification/issue-348/` when run directly.

```sh
scripts/heavy scripts/native --test-threads=1 cash_transfer::
```

For its crowded lists of more than four groups, which do not occur in play because only 26July's Guerrillas turn Active in this build (whether four groups occur is unchecked), and its zero result, which `persistence::` plays at the selection and after 26July's own removals, run the rule fixtures:

```sh
scripts/heavy scripts/native --test-threads=1 --exact \
  tabletop::seat::tests::the_twelve::native_prepared_crowded_twelve_keeps_remove_reachable \
  tabletop::seat::tests::the_twelve::native_prepared_twelve_with_no_guerrilla_resolves_without_a_space
```

## Software Vulkan

At normal shutdown, the detached-session harness keeps the session log and fails on any warning or error recorded there. For a software Vulkan run, set `CUBA_NATIVE_SOFTWARE_VULKAN=1` to permit Bevy's exact software-renderer warning. Every other warning and error still fails the check. The retained session logs include the original warning. Keep the command and renderer settings with the result.

Set `CUBA_TEST_CARDS` to the [private card directory](../../README.md#where-files-live). On a host with Mesa's llvmpipe Vulkan driver at the path below, run the restart regression.

```sh
CUBA_NATIVE_SOFTWARE_VULKAN=1 \
  VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json WGPU_BACKEND=vulkan \
  scripts/heavy scripts/native --test-threads=1 native_controls_hover_camera_finish_and_process_restarts
```

## Paired focused timings

Run `scripts/native-pair SELECTOR...` from the clean candidate with its own warmable Cargo target. Set `CUBA_TIMING_BASE_CHECKOUT` to a clean checkout of the fixed point, `CUBA_TIMING_BASE_TARGET` and `CUBA_TIMING_CANDIDATE_TARGET` to their separate target directories, and `CUBA_TEST_CARDS` to the verified private card directory. It is written for the owner's NVIDIA Vulkan host: it sets `WGPU_BACKEND=vulkan` and records `nvidia-smi`. It warms each side, then runs the selectors with one app worker on the base and then the candidate, and refuses a dirty or moved checkout. Each side's directory under the printed `native-pair.*` evidence keeps `warm.log`, `launch.log`, `run.log`, `cards.sha256` and `composition.tsv`.

`scripts/native-composition EVIDENCE_DIR...` prints that table for any native evidence: one row per test root with its launches and seat requests by operation. Use it to see what a slow regression spends its time on before deciding what to shorten.

For each side the script then prints the revision, load at launch, observed adapters and each selector's duration from the harness logs, and fails if a side recorded none. Quote those figures. Use the two launch records and runner logs together. Check that both runs are warm and account for every selected name. Compare the observed adapter, driver, filesystem and launch load. If a runner summary reports the adapter as `unreported`, read the app's `*-launch.stdout` records in that side's evidence directory. Use selector durations for the paired cost. Report Cargo time, lock wait and runner wall time from their own records. The card digests and raw logs stay in private evidence.

## Comparing complete runs

`scripts/native-compare [--group FILE] [--table] RUN_DIR...` reads each run's timing summaries and launch record. For each run it prints the revision, fingerprint, workers, renderer settings, adapter, evidence filesystem, launch load, lock wait, Cargo time, and runner time per summary and in total, then the passing selectors. Then come the conditions that differ between runs, and each later run's per-selector change against the first. Launch load is shown but never listed as differing. `mixed` means a run's own summaries disagree, for example when only some shards record `(working tree modified)`. Quote its rows instead of recomputing them, and disclose every `differs:` line. A run whose launcher wrote no labelled record of a condition shows `unrecorded` for it, as do runs from before #316's retrospective. For launches and seat requests by operation, use [`scripts/native-composition`](#paired-focused-timings) on the same directories.

On the owner's desktop, two serial runs at one fingerprint differed by 81.7 s of runner time (#316). The second run's last two shards ran with a documentation-only change in the tree. Measured against the first, the selectors changed by 7.5% on average and up to 54% for one case. In that evidence, one complete-suite pair could not resolve a suite difference below about a minute and a half. Run each side twice, or use [paired focused timings](#paired-focused-timings) for a setup claim.

Group selectors for a timing claim by what the diff changed: their own test functions and the helpers they call. An audit's disposition is not that group. In #316, nine selectors that #311 had kept still had shared Tab and Event-handoff helpers rewritten. Pass the group to `--group`.

Capture hashes cannot show that a change leaves the native suite's output unchanged: two captures of one position can differ ([seat.md](seat.md), `capture`). In #567, over 1,000 of 1,306 capture hashes differed between a baseline run and a candidate run whose recorded popovers matched. Compare two evidence kinds instead, each for its own claim:

- **Recorded table:** run `scripts/heavy cargo run --locked --quiet -p cuba-dev -- native-table-diff RUN_A RUN_B --field NAME --list FILE`, with each run's evidence directory (a `scripts/native-shards` directory is accepted whole; [Detached native shards](parallel-work.md#detached-native-shards) says where it is written) and the affected `table` field ([#571](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/571)). This shows only that the table recorded the same values. A brief's criterion reads "no seat table change in the native suite".
  - **Memory:** the command requires `--field` and refuses a call without one before reading either run, since comparing whole tables of two complete sharded runs peaked at 8.3 GiB where `--field popover` took 70 MiB ([#578](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/578)).
  - A test's key is its evidence directory's name without the random suffix, followed by the path of any subdirectory that holds its replies. For each key it compares the field's values across the settled replies, in order, with consecutive repeats collapsed. It ignores request numbers, which shift when a step settles in more requests, and the shard a test ran in. Directories sharing one key, such as a looping test's, compare in any order, and the summary names them. Test directories with no seat replies, such as capture-only tests, are counted and not compared.
  - It prints the first difference of up to 40 differing keys, with all of them in FILE, and exits 0 when nothing differs. Keep FILE under `local/verification/`. Quote its summary lines and exit status, and say which field it compared.
  - On #567's baseline and candidate runs, `--field popover` compared 199 keys, 6 of them shared by two or four directories, and found none differing.
- **Pixels:** crop the affected element by its recorded `bounds` in each capture and compare the regions. In #567, 104 of the 128 popovers open at a capture matched exactly. Of the other 24, 19 differed by at most 4/255 in at most 15 pixels, and 5 by 25/255 in six pixels on the region's edge column.

Count recorded popovers or rows by a structured field (`jq` on `table.popover.card.title` or a row's `kind` in `card.rows`), not by a phrase. In #567, "Cash holder ·" matched a paid Rally summary rather than a Protected tag, and a button label matched payment rows as well as the exchange commit.

## Measuring the parallel tail

When a full unsharded profile will inform a timing decision, save the selected catalogue with `scripts/heavy scripts/native --list` from the same checkout. When the runner prints its `timings:` directory, set `timing_dir` to that path in a second shell in the runner's checkout. Start the observer before the first app result and stop it after the app harness finishes.

```sh
trace=$(mktemp "$timing_dir/app-completions.XXXXXX.tsv")
printf 'App completion trace: %s\n' "$trace"
tail -n 0 -F -s 0.2 "$timing_dir/app.log" |
  while IFS= read -r row; do
    read -r completed _ < /proc/uptime
    printf '%s\t%s\n' "$completed" "$row"
  done > "$trace"
```

Use the trace to identify the last app tests and the observed gap between their completions. The timestamps measure observation time. A late attachment omits earlier rows, so compare the trace with `app.log` before using it. Reconcile the selected names with `app.log` and `library.log`, then match their outcomes and durations against `summary.txt`. Use the harness logs because renderer diagnostics can split console result lines. A tail gap describes that run. Measuring a suite-wide saving requires comparable before and after wall times.
