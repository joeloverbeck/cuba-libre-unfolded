# Native focused selectors

Disclosed reference from [native-tests.md](native-tests.md) for map/camera preflight, persistent table controls, and card 17–21 advance/Event focused selectors.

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
