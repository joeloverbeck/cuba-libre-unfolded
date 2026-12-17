# Adding a Government Special Activity

Read this before making a Government Special Activity playable inside its card-17 Operations. Transport (#553) and Air Strike (#554) went through these steps; Reprisal (#555) is next.

Each step names the check that fails when it is skipped. A step is done when that check passes. Several of these failures show up only in a full `--test integration` run, so run it after wiring and work through each family it reports.

## Rules and state

1. **Module.** Add `src/game/<activity>.rs` with its `OPEN` and `CANCEL` actions, its offers, its apply step and its unit tests. `docs/local-rule-policies.md` cites them as `<activity>::tests::<fn>`, inline or in `<activity>/tests.rs`; `scripts/check-rule-policies` resolves both, and the pre-commit hook runs it.
2. **Registry.** Give the activity its `open` action in `government_activity::SPECIAL_ACTIVITIES`. The panel's instructions name it from there, and the discovery invariant in `src/tabletop/discovery.rs` fails when an offered activity goes unnamed, or when a Government `· Special Activity` menu row is missing from the list.
3. **Shared phases.** `src/game/government_activity.rs` decides when a Special Activity row belongs on an Operation's step list, where Limited and paid are classified, and how the record is kept. Its after-commit hook updates the open Operation. Extend `government_activity_phase` and the clears there. In each Operation that takes the activity (`train.rs`, `garrison.rs`, `sweep.rs`, `assault.rs`), add its offer line beside `transport_offer`. Checks: the activity's unit tests, and `transport::tests::every_government_operation_phase_offering_finish_also_offers_transport`.
4. **Record.** Add a `SpecialActivity` variant. The Operation's Finish records Operation + Special Activity through `record_with_special_activity`.
5. **Save format.** Persisting a new `Game` field changes the save shape. Bump `FORMAT` in `src/save.rs` and get the owner's decision at activation (implement skill, "Activation"). In `tests/integration/persistence.rs`, add the field and its types to the shape lists. The type-shape list is sorted by each shape's signature, which begins with its file path, so a new shape goes where its signature sorts. Then add a refusal test for the old format, one that leaves the save and its `.previous` byte for byte. Check: `persistence::save_format_matches_*`.
6. **Menu row.** Replace the `activity(...)` inspection row in `src/game.rs` with a card-17 preview, whose remedy is "Choose <Operations>". Check: `honest_hints::every_named_remedy_makes_its_choice_available`; add the remedy's performance there.

## Seat and tabletop

7. **Panel.** In `src/tabletop/choice.rs`, cover the title, the subtitle, the map line, the disabled pill (`special_activity_disabled_pill`) and the done item (`special_activity_done_item`, `<activity>-done`). In `popover.rs`, cover the head kind and the button. In `briefing.rs`, add the label.
8. **Reports.** `src/reports.rs`: a snapshot field and an `Item`. `src/reports/words.rs`: the sentence. `tests/integration/reports.rs` has an independent reader, which must parse the new action and its title.
9. **Explorer.** `tests/support/explore.rs`: prune the opener as `transport` and `air-strike` are pruned, and map its `government:` menu row. Without this the explored graph grows past its bound. `tests/integration/previews.rs`: decide which steps count as effects, and keep its search narrow.
10. **Seat docs and tests.** `tests/integration/seat_reference.rs` needs a pattern for each new choice shape, using the faction slugs from `Faction::slug` (`26july`, not `m26`), and a route that reaches it. `tests/integration/seat_briefs.rs` maps the row once it is playable.

## Documents

11. **Fact homes** (root `CLAUDE.md`, "Documenting a change"):
    - `docs/agents/seat.md`: choice ids, panel part names, and the Operation rows that say which Special Activities record Operation + Special Activity;
    - `docs/agents/saves.md`: the format bullet;
    - `docs/playing.md`: how to play it, including each Operation's "with or without …" wording;
    - `docs/local-rule-policies.md`: any narrowing, with its `EVID-9` recheck;
    - `docs/agents/native-catalogue.md`: each new native regression, which `scripts/check` requires.

## Before review

12. **Instruction parity.** `CODING_STANDARDS.md` holds the rule. The discovery invariant (step 2) checks it in explored states. Read the wording yourself in a phase the explorer prunes.
13. **Ended panel.** The panel after a settling Operation does not yet name its Special Activity (#656). Until that is fixed, state the gap in the PR.
