# Adding a Special Activity

Read this before making a Special Activity playable inside an Operation, or giving an existing Special Activity or Operation a new user. Government's Transport (#553), Air Strike (#554) and Reprisal (#555) went through the numbered steps. [Reusing an existing one](#reusing-an-existing-one) comes from Syndicate's Profit with Rally (#556). Syndicate's Muscle (#558) and Bribe (#559) followed both.

A step applies to any faction unless it opens with **Government only** or says what one faction's part of it is.

Each step names the check that fails when it is skipped, or says that review alone catches it. A step is done when its check passes. Several failures show up only in a full `--test integration` run, so run that after wiring and work through each family it reports.

## Rules and state

1. **Module.** Add `src/game/<activity>.rs` with its `OPEN` and `CANCEL` actions, its offers, its apply step and its unit tests. `docs/local-rule-policies.md` cites the tests as `<activity>::tests::<fn>`, whether they sit inline, in `<activity>/tests.rs` or in `<activity>/tests/mod.rs`. Only review checks this.
2. **Registry.** Set the activity's `open` in `special_activities::SPECIAL_ACTIVITIES` (`src/game/special_activities.rs`), which lists Government's and Syndicate's with 26July's Infiltrate and Directorio's Subvert. Those of Attack and Terror are not listed. A menu row that names its Operation, as the insurgents' do, leaves `menu` empty; covering a faction's other rows adds its menu prefix to the parity invariant.
   - **What reads it:** the panel's instructions, and the commit button's label when a refused opener ("<name> is unavailable") or menu row ("Choose an Operation first") is selected. Profit's opener is the exception: its label, "Profit is unavailable now", is its own arm. The pill reads the refusal instead (step 6).
   - **Check:** the parity invariant in `choice_panel_briefing_and_space_reason_invariants_hold_across_explored_states` (`src/tabletop/discovery.rs`), whose rustdoc says when it fails and which cards it reads.
   - **Later cards:** an Operation that takes the activity on a card whose instructions that invariant does not read needs its own panel test, as `card_20_construct_names_the_special_activities_while_they_are_offered` is.
3. **Shared phases.** **Government only**; a Syndicate Special Activity is offered by each Operation that takes it, as Construct, Rally and March call `use_profit_choice`, `use_muscle_choice` and `use_bribe_choice`, and Terror calls `use_bribe_choice` (#798). The open Operation holds one `SyndicateActivity` (`src/game/syndicate_activity.rs`), so a new one is a variant there; that file also holds the early-commit policy and the space it leaves owed.

   Give a new Syndicate activity its own arm in that file's `policy_source` and in the name of `Bound::SpecialActivity` (`src/game.rs`): both panic on an activity they do not list.

   `src/game/government_activity.rs` decides when a Special Activity row belongs on a Government Operation's step list, and its after-commit hook updates the open Operation. Extend `government_activity_phase` there. The activity itself is an `Activity` of the Operation's record in `src/game/operation.rs`, which ends with the card. In each Operation that takes the activity (`train.rs`, `garrison.rs`, `sweep.rs`, `assault.rs`), add its offer line beside `transport_offer`. Checks: the activity's unit tests, and `transport::tests::every_government_operation_phase_offering_finish_also_offers_transport`.
4. **Record.** Add a `SpecialActivity` variant (`src/game/sequence.rs`) with its name. Every Finish records what `OperationInProgress::special_activity` (`src/game/operation.rs`) returns. Checks: the compiler, for exhaustive matches such as `SpecialActivity::name`; and the activity's integration route, which asserts the recorded box. `action_detail` in `src/tabletop/eligibility.rs` lists the variants in a guarded arm with a `_` fallback, so a missing one compiles and takes the fallback wording: only review catches it.

   The same function gives `observation.special_activity`, from the commit until the Operation is recorded. An activity kept beside the Operation's steps needs a variant of `operation::Activity` and an arm in `Activity::committed`; one of Syndicate's needs an arm in `SyndicateActivity::committed`; one kept among an Operation's own steps needs an arm in the function itself. In `tests/integration/open_operation.rs`, name the activity's factions in `takers`, add it to `ALL` and add its route to `routes`. Checks: the compiler, for `takers`; and `open_operation::a_special_activity_is_named_from_its_commit_until_its_operation_is_recorded`, which fails for an activity of `ALL` without a route and reads the field before the commit, from it and once the Operation is recorded. An activity left out of `ALL` fails only the tests beside it that read every explored state and random matches, and only where one of those publishes it; otherwise only review catches it.
5. **Save format.** Persisting a new `Game` field changes the save shape. Bump `FORMAT` in `src/save.rs`, and get the owner's decision before you start. Add a refusal test for the old format that leaves the save and its `.previous` byte for byte. The earlier card-17 modules' refusal tests quote "this build reads format N", so update each to the new number (`grep -rn 'this build reads format' tests`). Add the format bullet to `docs/agents/saves.md`. Only review catches a format left as it was. A save that lacks a field of the position is refused anyway, but one that lacks an optional field deeper down can open.
6. **Menu row.** Government: replace the `activity(...)` inspection row in `src/game.rs` with a preview for a card of the deck whose remedy is "Choose <Operations>", and add the remedy's performance to `tests/integration/honest_hints.rs`. Syndicate: add its row to the menu in `src/game/role.rs` through `syndicate_activity_preview`, whose rows name the Operations that may take it ("Choose Rally, March or Construct" for Profit and Muscle; "Choose Rally, March, Terror or Construct" for Bribe). Check for a row with a remedy: `honest_hints::every_named_remedy_makes_its_choice_available`.

   State why each refused row is refused where you offer it, through `refused_as`, `after_step` or `needs_transfer` (`src/game/refusal.rs`): the opener, the menu row and the commit. The panel takes the pill and the button from that ([CHOICE.md, "Refused rows"](../../art/atlas/CHOICE.md#refused-rows)). Add the rows to `words_of_a_played_refusal` (`src/tabletop/discovery.rs`). Check: `a_refused_row_says_why_in_every_explored_decision_panel`, which fails on a refused row it meets that this build plays and that function does not list. Where the explorer prunes the opener (step 10), it meets no row of the open activity: give those a position in `a_refused_row_says_why_where_no_walk_goes`.
7. **Commit preview.** Add the activity's `ON COMMIT` items to the chain in `src/game/results.rs`, as `transport_commit_items` and `air_strike_commit_items` are. The preview reads removals and flips by comparing piece counts, which cannot tell one removed and one flipped from two removed; an activity that can do both to one group states them itself, as Bribe does through `bribe_changes` (`src/game/bribe.rs`). Check: the activity's integration route asserts its commit row carries a preview, as `card_17_air_strike::sweep_exposes_a_guerrilla_and_air_strike_removes_it` does.

   Nor can piece counts tell a moved piece from one returned, placed or flipped. Name a commit that moves pieces between spaces, and the pieces it moves, in `Game::moves` (`src/game.rs`), and add its route to `ROWS` in `tests/integration/moved_pieces.rs`. Check: `moved_pieces::a_commit_that_moves_pieces_lists_each_move_and_nothing_of_available_forces`, once the route is there. Without the route, `moved_pieces::every_preview_read_lists_what_available_forces_give_and_take` catches the commit only where a state it reads offers it, and it samples the explored states; otherwise only review does.

## Seat and tabletop

8. **Panel.** In `src/tabletop/choice.rs`, cover the title, the subtitle, the map line and the done item. Government's open panel, Finish briefing and ended panel use `committed_done` to name each ordered `CommittedStep` (`<activity>-done` for its Special Activity). Syndicate's modes share `activity_mode_lines`, and their done items `syndicate_activity_done` (`<activity>-record`). 26July's Infiltrate and Directorio's activities also use `CommittedStep` (`src/game/committed.rs`). Their commit calls `place_activity_after_its_steps`, so that the step stands where it came (#791, #813). A commit that waits for a selection takes its pill and words in `earlier_step`. In `popover.rs`, cover the head kind and the button. In `briefing.rs`, add the label. The tabletop discovery invariants check layout and parity. Read the done item and popover wording and inspect them in a 3840×2160 capture.
9. **Reports.** `src/reports.rs` gets a snapshot field and an `Item`, and `src/reports/words.rs` the sentence. Check: the independent reader in `tests/integration/reports.rs`, which must parse the new action and its title.
10. **Explorer.** In `tests/support/explore.rs`, prune the opener as `transport` and `air-strike` are pruned, and map its menu row. Profit, Muscle and Bribe are followed instead, each through one representative selection (`pruned_in_card_17_operation`). In `tests/integration/previews.rs`, decide which steps count as effects, and keep its search narrow. Check: the integration explorers' bounds, which a missing prune exceeds.
11. **Seat tests.** `tests/integration/seat_briefs.rs` maps the row once it is playable, and its `RULES` table then gives the played wording in place of `NOT`. A new `Observation` field needs its row in `docs/agents/seat.md`'s Observation fields table, and a new choice shape its row in the Choices table; no check compares either with the code. Check: `seat_briefs`.
12. **Test registration.** Register the new integration module in `tests/integration/main.rs`. An unregistered module compiles nothing and runs nothing, and no check reports that: confirm its tests appear in the run's output.

## Documents

13. **Fact homes** (root `CLAUDE.md`, "Documenting a change"). Only review checks these:
    - `docs/agents/seat.md`: choice ids, panel part names, and the Operation rows that say which Special Activities record Operation + Special Activity;
    - `docs/agents/saves.md`: the format bullet;
    - `docs/playing.md`: how to play it, including each Operation's "with or without …" wording;
    - `docs/local-rule-policies.md`: any narrowing, with its `EVID-9` recheck;
    - `GLOSSARY.md`: any new domain term.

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
- **Ended panel.** Government records `OperationProgress` when a Special Activity commits (R 4.1). `OperationInProgress::committed_steps` in `src/game/committed.rs` places the activity among the steps before the table assigns part names (#841). `CommittedStep::done` supplies its words and pieces. `OperationInProgress::finished_view` in `src/game/government_activity.rs` separately publishes the finished Operation for the seat (#656). See `execution::tests::a_settling_government_operation_lists_its_steps_and_special_activity` and `execution::tests::transport_between_sweep_activations_stays_there_through_finish` for the three views.
