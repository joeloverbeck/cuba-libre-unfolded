# Adding a Special Activity

Read this before making a Special Activity playable inside an Operation, or giving an existing Special Activity or Operation a new user. Government's Transport (#553), Air Strike (#554) and Reprisal (#555) went through the numbered steps. [Reusing an existing one](#reusing-an-existing-one) comes from Syndicate's Profit with Rally (#556). Syndicate's Muscle (#558) and Bribe (#559) followed both.

A step applies to any faction unless it opens with **Government only** or says what one faction's part of it is.

Each step names the check that fails when it is skipped, or says that review alone catches it. A step is done when its check passes. Several failures show up only in a full `--test integration` run, so run that after wiring and work through each family it reports.

## Rules and state

1. **Module.** Add `src/game/<activity>.rs` with its `OPEN` and `CANCEL` actions, its offers, its apply step and its unit tests. `docs/local-rule-policies.md` cites the tests as `<activity>::tests::<fn>`, whether they sit inline, in `<activity>/tests.rs` or in `<activity>/tests/mod.rs`. Check: `scripts/check-rule-policies`, which the pre-commit hook runs.
2. **Registry.** Set the activity's `open` in `special_activities::SPECIAL_ACTIVITIES` (`src/game/special_activities.rs`), which lists Government's and Syndicate's. 26July's and Directorio's are not listed; covering a faction adds its rows there and its menu prefix to the parity invariant.
   - **What reads it:** the panel's instructions, and the commit button's label when a refused opener ("<name> is unavailable") or menu row ("Choose an Operation first") is selected. Profit's opener is the exception: its label, "Profit is unavailable now", is its own arm. The pill reads the refusal instead (step 6).
   - **Check:** the parity invariant in `choice_panel_briefing_and_space_reason_invariants_hold_across_explored_states` (`src/tabletop/discovery.rs`), whose rustdoc says when it fails and which cards it reads.
   - **Later cards:** an Operation that takes the activity on a card whose instructions that invariant does not read needs its own panel test, as `card_20_construct_names_profit_while_it_is_offered` is.
3. **Shared phases.** **Government only**; a Syndicate Special Activity is offered by each Operation that takes it, as Construct and Rally each call `use_profit_choice`, `use_muscle_choice` and `use_bribe_choice`. The open Operation holds one `SyndicateActivity` (`src/game/syndicate_activity.rs`), so a new one is a variant there; that file also holds the early-commit policy and the space it leaves owed.

   Give a new Syndicate activity its own arm in that file's `policy_source` and in the name of `Bound::SpecialActivity` (`src/game.rs`): both panic on an activity they do not list.

   `src/game/government_activity.rs` decides when a Special Activity row belongs on an Operation's step list, where Limited and paid are classified, and how the record is kept. Its after-commit hook updates the open Operation. Extend `government_activity_phase` and the clears there. In each Operation that takes the activity (`train.rs`, `garrison.rs`, `sweep.rs`, `assault.rs`), add its offer line beside `transport_offer`. Checks: the activity's unit tests, and `transport::tests::every_government_operation_phase_offering_finish_also_offers_transport`.
4. **Record.** Add a `SpecialActivity` variant (`src/game/sequence.rs`) with its name. A Government Operation's Finish records Operation + Special Activity through `record_with_special_activity`; Construct and Syndicate's Rally record what `syndicate_activity_committed` returns. Checks: the compiler, for exhaustive matches such as `SpecialActivity::name`; and the activity's integration route, which asserts the recorded box. `card_17_detail` in `src/tabletop/eligibility.rs` lists the variants in a guarded arm with a `_` fallback, so a missing one compiles and takes the fallback wording: only review catches it.

   `Game::committed_special_activity` (`src/game.rs`) publishes the activity as `observation.special_activity` from its commit until its Operation is recorded. It reads Government's through `government_special_activity` and Syndicate's through `syndicate_activity_committed`; give one of 26July's or Directorio's its own arm. In `tests/integration/open_operation.rs`, name the activity's factions in `takers`, add it to `ALL` and add its route to `routes`. Checks: the compiler, for `takers`; and `open_operation::a_special_activity_is_named_from_its_commit_until_its_operation_is_recorded`, which fails for an activity of `ALL` without a route and reads the field before the commit, from it and once the Operation is recorded. An activity left out of `ALL` fails only the tests beside it that read every explored state and random matches, and only where one of those publishes it; otherwise only review catches it.
5. **Save format.** Persisting a new `Game` field changes the save shape. Bump `FORMAT` in `src/save.rs`, and get the owner's decision at activation (implement skill, "Activation"). In `tests/integration/persistence.rs`, add the field and its types to the shape lists. The type-shape list is sorted by each shape's signature, which begins with its file path, so a new shape goes where its signature sorts. Then add a refusal test for the old format that leaves the save and its `.previous` byte for byte. The earlier card-17 modules' refusal tests quote "this build reads format N", so update each to the new number (`grep -rn 'this build reads format' tests`). Add the format bullet to `docs/agents/saves.md` now: `persistence::save_format_matches_the_serialized_payload_and_game_fields` fails until it names the new format. Check: `persistence::save_format_matches_*`.
6. **Menu row.** Government: replace the `activity(...)` inspection row in `src/game.rs` with a card-17 preview whose remedy is "Choose <Operations>", and add the remedy's performance to `tests/integration/honest_hints.rs`. Syndicate: in the card's menu in `src/game.rs`, replace the activity's inspection row (`syndicate_inspection` or `syndicate_bribe_inspection`), as card 17 does through `syndicate_activity_preview`, whose rows are refused with the remedy "Choose Rally or Construct" (card 20's `construct_profit_choice` replaces Profit's instead). Check for a row with a remedy: `honest_hints::every_named_remedy_makes_its_choice_available`. Only review catches a Syndicate row left as inspection.

   State why each refused row is refused where you offer it, through `refused_as`, `after_step` or `needs_transfer` (`src/game/refusal.rs`): the opener, the menu row and the commit. The panel takes the pill and the button from that ([CHOICE.md, "Refused rows"](../../art/atlas/CHOICE.md#refused-rows)). Add the rows to `words_of_a_played_refusal` (`src/tabletop/discovery.rs`). Check: `a_refused_row_says_why_in_every_explored_decision_panel`, which fails on a refused row it meets that this build plays and that function does not list. Where the explorer prunes the opener (step 10), it meets no row of the open activity: give those a position in `a_refused_row_says_why_where_no_walk_goes`.
7. **Commit preview.** Add the activity's `ON COMMIT` items to the chain in `src/game/results.rs`, as `transport_commit_items` and `air_strike_commit_items` are. The preview reads removals and flips by comparing piece counts, which cannot tell one removed and one flipped from two removed; an activity that can do both to one group states them itself, as Bribe does through `bribe_changes` (`src/game/bribe.rs`). Check: the activity's integration route asserts its commit row carries a preview, as `card_17_air_strike::sweep_exposes_a_guerrilla_and_air_strike_removes_it` does.

   Nor can piece counts tell a moved piece from one returned, placed or flipped. Name a commit that moves pieces between spaces, and the pieces it moves, in `Game::moves` (`src/game.rs`), and add its route to `ROWS` in `tests/integration/moved_pieces.rs`. Check: `moved_pieces::a_commit_that_moves_pieces_lists_each_move_and_nothing_of_available_forces`, once the route is there. Without the route, `moved_pieces::every_preview_read_lists_what_available_forces_give_and_take` catches the commit only where a state it reads offers it, and it samples the explored states; otherwise only review does.

## Seat and tabletop

8. **Panel.** In `src/tabletop/choice.rs`, cover the title, the subtitle, the map line and the done item. Government's done item is `special_activity_done_item` (`<activity>-done`); Syndicate's modes share `activity_mode_lines`, and their done items `syndicate_activity_done` (`<activity>-record`). A commit that waits for a selection takes its pill and words in `earlier_step`. In `popover.rs`, cover the head kind and the button. In `briefing.rs`, add the label. Checks: the tabletop discovery invariants (layout and parity); the done item and popover wording are checked only by the native regression's assertions and by review of its 3840×2160 captures.
9. **Reports.** `src/reports.rs` gets a snapshot field and an `Item`, and `src/reports/words.rs` the sentence. Check: the independent reader in `tests/integration/reports.rs`, which must parse the new action and its title.
10. **Explorer.** In `tests/support/explore.rs`, prune the opener as `transport` and `air-strike` are pruned, and map its menu row. Profit, Muscle and Bribe are followed instead, each through one representative selection (`pruned_in_card_17_operation`). In `tests/integration/previews.rs`, decide which steps count as effects, and keep its search narrow. Check: the integration explorers' bounds, which a missing prune exceeds.
11. **Seat tests.** `tests/integration/seat_reference.rs` needs a pattern for each new choice shape, using the faction slugs from `Faction::slug` (`26july`, not `m26`), and a route that reaches it. `tests/integration/seat_briefs.rs` maps the row once it is playable, and its `RULES` table then gives the played wording in place of `NOT`. A new `Observation` field needs its row in `docs/agents/seat.md`'s Observation fields table, which `seat_reference::the_seat_reference_lists_every_observation_field` compares with the serialized keys. Check: those two test modules.
12. **Test registration.** Register the new integration module in `tests/integration/main.rs` and the native one in `tests/native.rs`. An unregistered module compiles nothing and runs nothing, and no check reports that: confirm its tests appear in the run's output.

## Documents

13. **Fact homes** (root `CLAUDE.md`, "Documenting a change"). Review checks these, except where an entry names its check:
    - `docs/agents/seat.md`: choice ids (the Choices table is checked by step 11's seat test), panel part names, and the Operation rows that say which Special Activities record Operation + Special Activity;
    - `docs/agents/saves.md`: the format bullet (checked; step 5);
    - `docs/playing.md`: how to play it, including each Operation's "with or without …" wording;
    - `docs/local-rule-policies.md`: any narrowing, with its `EVID-9` recheck (`scripts/check-rule-policies` resolves the cited test paths);
    - `GLOSSARY.md`: any new domain term (`scripts/check-glossary` scans for its `_Avoid_` terms);
    - `docs/agents/native-catalogue.md`: each new native regression (checked by `scripts/check`).

## Reusing an existing one

When a Special Activity gains another faction or Operation, or an Operation gains another Special Activity, code written for the first one usually still compiles, and its wording goes stale unnoticed. #556 gave Profit and paid Rally to Syndicate's Rally. #558 put Muscle beside Profit, and #559 Bribe beside both. Each review found such places by reading.

- **Search the wording.** Search the documents and doc comments for phrases that name only the earlier users, and correct each one that is no longer true. Let the search match a phrase wrapped between any two words, across comment markers:

  ```sh
  rg -nU "during[\s/!*]+Construct|26July.s[\s/!*]+and[\s/!*]+Directorio.s" src tests docs GLOSSARY.md
  ```

  Where an Operation gains a second activity, search for phrases that name only the first one:

  ```sh
  rg -nUi "(with or without|without|committed|no|or|names?|naming|for|which)[\s/!*]+Profit\b" src tests docs GLOSSARY.md
  ```

  On `3c7af4bf`, which #558's reviewers read, this prints 91 lines, against 1,398 for the bare word. It still misses stale wordings such as "Profit is offered inside it", "a Profit mode step" and a list of values ("`"Kidnap"` or `"Profit"`"). So also read the rustdoc of what you change and the rows for it in `seat.md`.

  Record in the handoff each command run, and each hit left as it is with the reason. Only review checks this wording, apart from what `honest_hints::no_offered_choice_denies_the_committed_special_activity` reads.
- **Close the old reader.** When a shared reader replaces one activity's own, make the old one private to its module, so the compiler names each caller you missed. `syndicate_activity_committed` replaced `profit_committed` in #558, but one caller kept the old one: Finish Rally then said that a Rally with Muscle took no Special Activity.
- **Search the instructions.** Read the instruction of every Operation that takes the Special Activity, the earlier ones included. Construct had offered Profit without naming it until #703.

## Before review

- **Instruction wording.** Read the wording yourself in phases the explorer prunes. `CODING_STANDARDS.md` holds the rule.
- **Ended panel.** **Government only.** The panel after a settling Operation lists its Special Activity where it committed among the Operation's steps (#656). A new Special Activity keeps its outcome in `government_activity::FinishedOperation` at Finish and words its `DONE` entry in `choice::activity_item`. Check: a route for it in `execution::tests::a_settling_government_operation_lists_its_steps_and_special_activity`.
