# Local rule policies

This record lists each [local policy](../GLOSSARY.md) the app applies. The app labels each one as local policy where it explains a choice or refusal (foundation 2, `AUTH-3`).

Each entry gives the rule or case it interprets, the **Policy**, and where it was decided. An entry that narrows what the rules allow also gives **Narrowing and scope**, naming in backticks the tests that recheck it (`EVID-9`), and **Decided**, saying who decided: the owner, a ticket, or the agent that adopted it. An agent's own adoption always gives **Decided**.

From 2026-12-24, a narrowing that is added or changed also says how the build plays the same rule on its other cards ([rules-doubts.md](agents/rules-doubts.md)).

Add a policy here when a change adopts one. Review judges each entry, since no check reads them. README and the [play guide](playing.md) link here rather than restating them.

## Accepted by the owner

The owner's [acceptance of the rules baseline and tactical scenario](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/2#issuecomment-6885871005) names two accepted interpretations: [Owed Terror after an early Kidnap](#owed-terror-after-an-early-kidnap) and a zero-space Operation Only, which the owner's decision on #563 replaced with [An ordinary Operation needs an executed space](#an-ordinary-operation-needs-an-executed-space). The reasoning is in the [tactical handoff](research/tactical-slice-handoff.md), under "Commitment policy proposed for acceptance".

### Owed Terror after an early Kidnap

**Rules:** R 4.1 and 4.3.3 require Kidnap's accompanying Terror and allow flexible timing. They don't say what happens when a player tries to destroy that future obligation.

**Policy:**
- A Kidnap before Santiago's Terror commits 26July to that Terror. Its 1-Resource payment and one Santiago Underground Guerrilla must be guaranteed before rolling. Feasibility is judged without assuming a donation or a favourable die.
- Until Santiago's Terror resolves, spending or transfers cannot consume the reserved Resource, and End Terror is refused.
- While that Terror is owed, only the last Santiago Underground Guerrilla is protected from removal. Unrelated removal remains legal.
- Before any Terror is owed, only the executed-space safeguard protects a piece: while Terror has resolved no space, 26July's last Underground Guerrilla in a Terror space stays ([An ordinary Operation needs an executed space](#an-ordinary-operation-needs-an-executed-space)). Otherwise removal can defeat strict outnumbering.
- After the Terror resolves, End Terror is always possible, even after every remaining piece is removed or every Resource is given away.
- A transfer already received counts in the balance the guarantee reads; one not yet made is not assumed. The Kidnap roll, not a transfer, commits 26July: before the roll a transfer owes nothing, and 26July may still go back until its first effect, a resolved Terror, the Kidnap roll or a removal ([Going back from Terror](#going-back-from-terror), #531); after the roll Back is closed and the reserve above holds 26July's outgoing transfers.

### An ordinary Operation needs an executed space

**Rules:** R 2.3.4–5 distinguish a Pass, an Operation and a Limited Operation. R 3.1 has the executing faction select and pay for the spaces of its Operation, and R 4.1 lets a Special Activity accompany only an Operation executed in at least 1 space. Oerjan Ariander, credited by GMT as a developer of *Cuba Libre*, explains that a player who executes nothing in any space has executed no Operation ([forum discussion, search for "Can I do an operation in zero spaces"](https://boardgamegeek.com/boardgame/111799/cuba-libre/forums/66) · [GMT developer credit](https://www.gmtgames.com/p-1227-cuba-libre-5th-printing.aspx)).

**Policy:** An ordinary Operation cannot finish until it has executed at least one space: 26July's Terror needs a resolved Terror space, and 26July's Rally, Directorio's Rally, Government's Train, Government's Garrison, Government's Sweep, Government's Assault, Syndicate's Construct and Syndicate's Rally a paid space. Finish stays offered but refused, with its reason and, where one can be reached, a remedy; the refused Finish changes nothing. A paid space whose effect is nothing still counts: paying to recruit zero costs 1 Resource and uses the space, Train may place zero cubes in a selected space, Sweep may select a space with no moves or Activation, and an Assault plan may remove nothing.

Before its first effect (a resolved or paid space, a Kidnap roll, committed Infiltrate or Subvert, a removal, or Syndicate's Casino management or committed Profit, Muscle or Bribe) the faction may go back to its action choice; a Resource transfer is not an effect ([#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530), [#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531)). Limited Operations keep their one paid space (R 2.3.5). Free Operations granted by an Event or by Launder are unchanged.

A Rally that has no space to select is refused at the action choice, as a rule and not as local policy ([#818](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/818)). "26July may only select spaces at Neutral or Opposition, not those with Support", and "Directorio may only select Neutral or Passive spaces, not those with Active Support or Active Opposition" (R 3.3.1). Syndicate has no such limit. Directorio's full Rally opens without a space while it Controls a Province, since Subvert may come "immediately before" the Rally and "set the space to Neutral" (R 4.1, 4.4.1). This holds on every card but 18 to 22: cards 19, 21 and 22 open their Rally without asking for a space, and cards 18 and 20 play no Rally.

The app cites these Finish refusals as "R 2.3.4, 3.1, 4.1; developer clarification, #563", not as verified official fidelity, and each safeguard below as local policy.

**Safeguards (local policy):** so that no side decision strands an Operation that has committed but executed no space:
- In a Rally that has no space to select, a voluntary removal is refused, since it would commit the Rally ([#818](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/818)). R 1.4.1 lets a faction "while executing an Operation, Special Activity, or Event" remove its own pieces. A full Rally that Directorio opens only for Subvert is such a Rally until Subvert gives it a space, and so is any that cards 19, 21 and 22 open without one.
- A voluntary removal before the first space waits until the faction holds that space's cost: 1 Resource for Terror or Rally, 2 (or 3 at Reluctant, 4 at Embargoed, R 6.3.1) for Train, Garrison (flat total), Sweep (per space) or Assault. The Resource transfer remedy is offered where a giver can make it up. This follows [Committing a voluntary removal before 26July pays for Attack on Alberto Bayo](#committing-a-voluntary-removal-before-26july-pays-for-attack-on-alberto-bayo). In Garrison and Sweep, a prepayment removal also clears uncommitted planned destinations or moves so no stale cube count survives.
- Once a removal has committed the Operation, the faction's outgoing transfers keep that cost until it pays: the Resource transfer limit names the reserve.
- March applies the same safeguard to its first move. A voluntary removal clears the uncommitted plan and must leave an affordable legal move. If only paid destinations remain, the committed March keeps 1 Resource until Finish. A move into an EC counts when it commits at zero cost (R 3.3.2). See [#546](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/546) and `card_17_march::voluntary_removal_releases_the_plan_and_keeps_march_committed`.
- Infiltrate before the first Rally or March space uses the same commitment safeguard. Keep the Resource for Rally or a legal affordable March destination until the first space. March's destination is judged after each choice's effect, so with 0 Resources an Infiltrate may place the Guerrilla that then Marches to an EC, and one that leaves no such March is refused (R 4.1, 4.3.1; #791, `m26_march::an_early_infiltrate_may_place_the_guerrilla_that_marches`). An Infiltrate choice commits an effect, and Back stays closed afterward. See [#547](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/547) and `card_17_infiltrate::santiago_infiltrate_reopens_with_a_rally_space_owed`.
- Directorio's Subvert before the first Rally or March space is offered only where, after its gain, Directorio can still pay for a Rally space or reach a legal March destination; it commits an effect, and Back stays closed afterward. See [#548](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/548) and `card_17_subvert::subvert_before_rally_reopens_with_the_rally_owed_and_hands_government_the_event`.
- While Terror has no resolved space, 26July's last Underground Guerrilla in a Terror space stays until Terror resolves one.
- Before its first paid space, Syndicate's own-piece management must leave an affordable legal Construct space, as before a Limited Construct's payment ([Partial funding for Limited Construct](#partial-funding-for-limited-construct)). In its Rally, that management must leave a Rally space it can pay for ([#556](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/556)).

**Narrowing and scope (`EVID-9`):** the safeguards narrow choices the rules leave unconditioned before an ordinary Operation's first space: removals while the faction cannot pay (every Rally, Terror, Train, Garrison, Sweep and Assault), removals in a Rally that has no space yet (26July's and Directorio's), giving away the cost after a removal, removing Terror's last eligible Guerrilla, and Syndicate's unpaid management. Rechecked by:
- the refusal, Back and continuation tests of each row (`position::end_terror_needs_a_resolved_space_and_refuses_wrong_authority`, `previews::end_terror_before_a_resolved_space_is_refused_and_back_ends_with_an_effect`, `removal::all_own_pieces_can_return_to_available_once_terror_has_resolved_a_space`, `card_17_rally::an_unpaid_rally_cannot_finish_and_giving_away_the_last_resource_leaves_back`, `persistence::directorio_cannot_finish_card_19_without_paying_for_a_space`, `fangio_rally::paid_no_effect_finish_unpaid_refusal_and_side_decisions_work_across_open_rally`, `card_17_train::back_transfers_unpaid_finish_removal_reserve_and_quiet_zero_effect_space_work`, `card_17_assault::an_empty_1st_eligible_assault_is_refused_and_government_may_go_back_and_pass`, `card_17_construct::an_empty_1st_eligible_construct_is_refused_and_syndicate_may_go_back_and_pass`, `syndicate_card_20::an_empty_construct_is_refused_and_syndicate_may_go_back`);
- for a Rally without a space: `rally_space::subvert_makes_directorio_a_space_to_rally_in`, and on *Raúl* `raul::tests::a_rally_without_a_space_keeps_its_way_back`;
- for the removal wait: `persistence::a_refused_end_terror_or_unfunded_removal_leaves_the_save_and_previous_record` (Terror), `removal::a_committed_removal_keeps_the_first_space_cost_out_of_outgoing_transfers` (Rally), `train::tests::reluctant_and_embargoed_alliance_rates_govern_cost_removal_wait_and_transfer_reserve` (Train across Reluctant and Embargoed), `garrison::tests::origin_is_ec_movement_and_reluctant_embargoed_alliance_rates` and `card_17_garrison::back_transfers_prepayment_removal_reserve_and_postpayment_recalculation` (Garrison across Firm, Reluctant and Embargoed), `sweep::tests::reluctant_and_embargoed_alliance_rates_govern_cost_removal_wait_and_transfer_reserve` and `card_17_sweep::back_transfers_prepayment_removal_reserve_and_postpayment_recalculation` (Sweep across Firm, Reluctant and Embargoed), `persistence::pact_of_caracas_assault_without_funds_goes_back_or_finishes_after_a_funded_space` (Assault);
- for the reserve after a removal: `removal::a_committed_removal_keeps_the_first_space_cost_out_of_outgoing_transfers` (Terror, Rally, Assault), `card_17_train::back_transfers_unpaid_finish_removal_reserve_and_quiet_zero_effect_space_work` and `train::tests::reluctant_and_embargoed_alliance_rates_govern_cost_removal_wait_and_transfer_reserve` (Train), `card_17_garrison::back_transfers_prepayment_removal_reserve_and_postpayment_recalculation` and `garrison::tests::origin_is_ec_movement_and_reluctant_embargoed_alliance_rates` (Garrison), `card_17_sweep::back_transfers_prepayment_removal_reserve_and_postpayment_recalculation` and `sweep::tests::reluctant_and_embargoed_alliance_rates_govern_cost_removal_wait_and_transfer_reserve` (Sweep), and `assault::ordinary_construct_management_keeps_the_first_space_cost_out_of_transfers` (Construct);
- for both in Syndicate's Rally: `card_17_syndicate_rally::managing_pieces_before_the_first_space_needs_and_keeps_one_resource`;
- for Terror's last Guerrilla: `removal::terror_keeps_its_last_underground_guerrilla_until_a_space_resolves`;
- for Syndicate's management: `management::tests::the_last_affordable_space_blocks_ordinary_management_until_paid` (Construct) and the rule fixture `syndicate_rally::the_last_open_casino_stays_open_until_rally_pays_when_no_guerrilla_is_available` (Rally);
- `honest_hints::every_disabled_choice_s_remedies_are_exactly_what_this_task_allows`, which checks that each refusal names exactly the remedies reachable within its task from the explored positions, and `honest_hints::every_named_remedy_makes_its_choice_available`, which performs each named remedy;
- the seat explorations (`faction_seats::no_view_depends_on_what_is_hidden_and_together_they_carry_every_choice`, `seat_briefs::what_a_brief_says_this_build_plays_is_what_the_authority_offers`).

Where earlier tests reached a position with no Guerrilla by removing every piece during an empty Terror, they now place and return pieces, or resolve a space first. Not examined: positions where no faction can give a Resource, where the faction can still go back before an effect; a played position where a removal keeps Rally's Resource but leaves no payable Rally procedure (none was found; only rule fixtures reach one, for Syndicate, and the Rallies that #818 found had no space from the start); and a removal before Directorio's Terror at no cost in an economic center (R 3.3.4).

**Decided:** the owner, on 2026-12-11, on [#563](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/563): "My decision is to replace the zero-space rulings, as it was proven by the words of one of the game designers that we were wrong in our implementation. Proceed as you recommend."

This replaces the zero-space rulings: Operation Only Terror (the owner's acceptance on [#2](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/2#issuecomment-6885871005)), Government's Assault ([owner ruling on #127](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/127#issuecomment-7080815790)), Syndicate's Construct ([#215](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/215), [#343](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/343)), Directorio's Rally ([owner approval on #285](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/285#issuecomment-7241674058), [#432](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/432)), 26July's Rally ([#451](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/451)) and their card-17 extensions under spec [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521).

The safeguards are the [agent brief's](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/563#issuecomment-7607257532) recommendation to extend the existing ones, which the owner's "Proceed as you recommend" above adopted. The agent implementing [#556](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/556) applied the policy and its safeguards to Syndicate's Rally on card 17. On 2026-12-27 the owner accepted the refusal of a Rally without a space, and the removal's wait for Subvert, with "Proceed as you recommend." That was said in the triage session of #818, and [its agent brief](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/818#issuecomment-8128999667) records what was accepted. The agent implementing it kept the same refusal of a removal on cards 19, 21 and 22.

### Leaving Limited Construct on card 18

**Rules:** R 2.3.5 requires a Limited Operation to take place in one space. R 3.3.5 requires full payment in every selected space, and R 2.3.7 makes Syndicate Ineligible after it executes Construct.

**Policy:** Before the first Operation effect, Syndicate may choose **Back to the action choice** and reconsider. An Operation effect is a paid space or a change Syndicate makes to its own pieces: a Casino placed, opened, closed or removed. A Resource transfer in either direction is not one: it moves at once, stands, and leaves Syndicate free to go back, keeping what it was given and not getting back what it gave (R 1.5.1).

A request, a decline or an answer of zero commits nothing either. Going back withdraws any pending request. Before payment, Casino management must leave at least one legal plan Syndicate can pay for. Once that management has committed the attempt, Syndicate's outgoing transfers must leave 5 Resources for the space it owes; before it, they are limited only by the balance and the recipient's cap.

After payment, the ordinary transfer limits apply. [Spec #215](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/215) · [Owner's decision, #530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530)

**Narrowing and scope (`EVID-9`):** The policy narrows choices the rules leave unconditioned before a Limited Operation's one payment: Syndicate's Casino management, which must leave a legal plan it can pay for, and its outgoing transfers once that management has committed the Limited Construct (5 kept); on card 17, Government's removal of its own pieces, which waits until it holds its cost (2 under Firm US Alliance, 3 Reluctant, 4 Embargoed), and its outgoing transfers once a removal has committed Limited Train, Limited Garrison, Limited Sweep or Limited Assault (that cost kept). Each would otherwise leave a committed Limited Operation that cannot finish. A transfer alone narrows nothing (#530).

Rechecked by:
- `raul::raul_limited_construct_partial_funding_management_transfers_and_settlement` (management, then the reserve of 5 on an outgoing transfer, on card 22) and `raul::tests::syndicate_limited_construct_funding_cap_and_last_legal_space_fixtures` (management that would leave no payable space, card 22 fixtures);
- `card_17_train::back_transfers_unpaid_finish_removal_reserve_and_quiet_zero_effect_space_work`, `card_17_train::pending_transfer_withdrawal_refusals_reopens_and_two_police_base_exchange` and `train::tests::reluctant_and_embargoed_alliance_rates_govern_cost_removal_wait_and_transfer_reserve` (Train removal wait, Back withdrawal and outgoing transfer reserve across US Alliance rates);
- `card_17_garrison::back_transfers_prepayment_removal_reserve_and_postpayment_recalculation` and `garrison::tests::origin_is_ec_movement_and_reluctant_embargoed_alliance_rates` (Garrison removal wait, plan clear, Back withdrawal and outgoing transfer reserve across US Alliance rates);
- `card_17_sweep::back_transfers_prepayment_removal_reserve_and_postpayment_recalculation` and `sweep::tests::reluctant_and_embargoed_alliance_rates_govern_cost_removal_wait_and_transfer_reserve` (Sweep removal wait, plan clear, Back withdrawal and outgoing transfer reserve across US Alliance rates);
- `card_17_transport::early_transport_before_assault_opens_event_and_reserves_cost`, `transport::tests::reluctant_and_embargoed_rates_gate_early_transport_and_reserve_outgoing_transfers`, and `transport::tests::prepayment_transport_clears_uncommitted_garrison_and_sweep_moves_keeping_sweep_destinations` (early Transport prepayment wait, Back closure, move-plan clear and outgoing transfer reserve across US Alliance rates);
- `card_17_assault::a_limited_assault_goes_back_until_its_first_operation_effect` (a removal closes Back, after which the reserve of 2 applies).

Not examined: the management narrowing on cards 17 and 18 in a played position, and Government's refused removal below 2 Resources during Assault.

**Decided:** spec [#215](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/215) adopted the policy for card 18, and specs #477 and #521 extended it as below. The owner decided on 2026-12-10 that a transfer commits no Limited Operation ([#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530)); no owner ruling on the narrowings is recorded.

Spec [#477](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/477) extends the same local policy to Syndicate's 2nd Eligible Limited Construct on card 22 (*Raúl*); [#479](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/479) and [#480](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/480) apply it there (including Back withdrawal, decline and zero replies, outgoing transfer limits, and Casino management before and after payment).

Spec [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521) extends the same local policy to Syndicate's Limited Construct on card 17 (*Alberto Bayo*), as 2nd Eligible after any 1st Eligible Operation, with or without a Special Activity, and whoever Passed in between; [#525](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/525) applies it unchanged, with Back, its withdrawal, Casino management and the outgoing transfer reserve of 5 once that management has committed the attempt, as on card 18.

The same spec extends it to Government's Limited Assault on card 17 (*Alberto Bayo*), as 2nd Eligible after the 1st Eligible's Operation, at Assault's cost of 2 Resources per space under Firm US Alliance; [#524](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/524) applies it. Before the first Operation effect (a paid space or a removal), Government may choose **Back to the action choice**, which withdraws any pending request. A Resource transfer in either direction stands and does not commit the Limited Assault (#530). Finish is refused until the one space is paid, and no second space is offered.

Before the first Operation effect, removing Government's own pieces waits until Government holds 2 Resources, since a removal commits the attempt. Once a removal has committed it, Government's outgoing transfers leave it 2 Resources until it pays. Every space has a plan Assault may pay for, the one that removes nothing included (R 3.2.4), so a legal plan remains while 2 Resources do. A Government that cannot pay goes back and may Pass for its Pass Resources (R 2.3.3), keeping any transfer it received.

Spec [#542](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/542) through [#550](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/550) applies the same policy to Government's Limited Train on card 17 (*Alberto Bayo*), at the current US Alliance cost (`2`/`3`/`4`, R 6.3.1): Back withdraws any pending request before the first paid space or removal, Finish waits for that one paid space (optional follow-up in that space remains legal), prepayment removal waits until Government holds that cost, and a committed removal reserves that cost in outgoing transfers until payment.

[#551](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/551) applies the same flat-cost commitment boundary to Government's Garrison and Limited Garrison on card 17: Back withdraws any pending request before payment or voluntary removal, prepayment removal waits until Government holds the flat US Alliance cost, clears uncommitted planned moves, closes Back, and reserves that cost in outgoing transfers until `garrison:commit-moves` pays it.

[#552](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/552) applies the same per-space commitment boundary to Government's Sweep and Limited Sweep on card 17: Back withdraws any pending request before payment or voluntary removal, prepayment removal waits until Government holds 1 space's US Alliance cost (`2`/`3`/`4`), clears uncommitted destinations and planned Troop moves, closes Back, and reserves 1 space's cost in outgoing transfers until `sweep:commit` pays it.

[#553](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/553) applies the same commitment boundary to Government's Transport before its accompanying Operation's first paid space (Train, Garrison, Sweep or Assault on card 17): opening Transport before payment waits until Government holds 1 space's (or Garrison's flat) US Alliance cost (`2`/`3`/`4`, with Resource transfer remedy when fundable), and committing Transport before payment closes Back, clears uncommitted Garrison/Sweep planned moves (keeping selected Sweep destinations), and reserves that cost in outgoing transfers until payment.

[#554](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/554) applies the same boundary to Government's Air Strike before its accompanying Garrison, Sweep or Assault pays: opening Air Strike before payment waits until Government holds that cost (with the Resource transfer remedy when fundable), and committing it closes Back and reserves the cost in outgoing transfers until payment. Air Strike moves no cube, so uncommitted Garrison and Sweep move plans stand. Rechecked by `air_strike::tests::early_air_strike_commits_the_operation_and_reserves_its_cost`, `air_strike::tests::early_air_strike_keeps_an_uncommitted_sweep_plan` and `card_17_air_strike::garrison_with_an_early_air_strike_closes_a_casino_and_finishes`.

[#555](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/555) applies the same boundary to Government's Reprisal before its accompanying Garrison, Sweep or Assault pays: opening Reprisal before payment waits until Government holds that cost (with the Resource transfer remedy when fundable), and committing it closes Back and reserves the cost in outgoing transfers until payment. Choosing a space with Guerrillas commits nothing until the relocation. Reprisal moves no cube, so uncommitted Garrison and Sweep move plans stand. Rechecked by `reprisal::tests::early_reprisal_commits_the_operation_and_reserves_its_cost` and `card_17_reprisal::garrison_with_an_early_reprisal_relocates_from_santiago_and_finishes`.

### Limited Garrison with zero cubes moved

**Rules:** R 3.2.2 says of Garrison: "If a Limited Operation (2.3.5), all moving cubes must end on a single destination space. … Then, in each Economic Center (whether or not a cube just moved there), Activate 1 Guerrilla for each cube there. Then, if desired, Assault (3.2.4) in 1 Economic Center at no added cost. If a Limited Operation (2.3.5), the Assault must be in the destination Economic Center." The 2013 Errata (p. 1) and designer Volko Ruhnke (BGG #1039558) confirm that Limited Garrison still Activates in all Economic Centers with cubes, while restricting the free Assault to the single destination Economic Center; the rules do not state whether moving `0` cubes during a Limited Garrison selects any destination Economic Center.

**Policy:** Moving `0` cubes during a Limited Garrison sets no destination Economic Center: Government pays the flat US Alliance cost, all-EC Activation still runs wherever Government already has cubes and Underground Guerrillas, and **no free Assault is offered**. Moving cubes to a City likewise sets no destination Economic Center and offers no free Assault. In an ordinary (non-Limited) Garrison, moving `0` cubes still permits the optional free Assault in any 1 Economic Center.

**Narrowing and scope (`EVID-9`):** This narrows only a 0-cube Limited Garrison (where no cube moves to any destination EC) by offering no free Assault while preserving flat payment and all-EC Activation. Ordinary Garrison with 0 cubes moved and Limited Garrison moving cubes into an EC are unaffected. Rechecked by `garrison::tests::limited_garrison_city_or_zero_moves_activates_ecs_and_forbids_assault` (fixture with pre-existing EC cubes and Underground Guerrillas confirming Activation runs while Assault is forbidden), `card_17_garrison::second_eligible_limited_garrison_after_op_with_sa_zero_moves_offers_no_assault` (played card-17 route), and `garrison::tests::ordinary_garrison_zero_cubes_activates_and_assaults_any_ec` (control verifying ordinary Garrison still permits Assault after 0 moves). It is the same on every card where Government plays Garrison ([#790](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/790)).

**Decided:** the owner, on 2026-12-15, during triage on [#551](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/551).

### Partial funding for Limited Construct

**Rules:** R 1.5.1 lets Resources be given "at any time that the giving or receiving Faction is executing an Operation, Special Activity, or Event", and "the rules do not bind players to agreements". R 3.1: the executing faction "must have enough Resources to pay for the Operation, including in each selected space". R 2.3.5: a Limited Operation "is an Operation in just 1 space". R 2.3.3 gives a faction that Passes its Pass Resources.

**Policy:** A Resource transfer to or from a faction executing a Limited Operation moves as soon as the giver authorizes it, whatever its amount: nothing is held, conditioned or refunded. A transfer commits nothing, so a faction still short of its one space's cost may go back to its action choice and Pass (R 2.3.3) or choose another offered action, keeping what it was given; the giver's Resources are not returned. A Limited Operation that cannot pay for its one space is not executed (R 3.1, 2.3.5). This applies to every playable Limited Operation in this build — not only to Limited Construct on cards 17, 18 and 22, as the heading says, but also to every playable Limited Operation on card 17 (see [docs/playing.md](playing.md#what-the-task-covers)). Card 20's Construct is recorded in the Operation + Special Activity box and is not Limited.

Operations that are not Limited need at least one executed space ([An ordinary Operation needs an executed space](#an-ordinary-operation-needs-an-executed-space)).

On 2026-12-10 the owner also decided that Operations that are not Limited follow the same rule ([#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531)): a transfer is not an effect of 26July's Terror ([Going back from Terror](#going-back-from-terror)), of 26July's paid Rally ([Leaving 26July's paid Rally](#leaving-26julys-paid-rally)) or of Directorio's paid Rally ([Leaving Directorio's paid Rally](#leaving-directorios-paid-rally)). Back stays offered after one, and the faction may go back and Pass (R 2.3.3), keeping what it was given. Since [#563](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/563), Construct and Assault that are not Limited also offer Back before their first effect, and a transfer commits neither ([An ordinary Operation needs an executed space](#an-ordinary-operation-needs-an-executed-space)).

**Decided:** the owner, on 2026-12-10, after reading the rules on [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521); [#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530) applies it. It replaces the held conditional authorizations that [spec #215](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/215) adopted for Limited Construct (extended by [#477](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/477) to card 22 and by #521 to card 17), the clause of Leaving Limited Construct that made a nonzero transfer commit the attempt, and the zero-space Limited Assault exit of #521's repair A. The orchestrator's in-session web search of 2026-12-10, [recorded on #521 with its queries](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521#issuecomment-7572751470), found no published ruling on this situation from GMT or on BoardGameGeek.

### Next Propaganda assumes equal piles

**Rules:** Deck Preparation splits the Event cards "into 4 roughly (or, if desired, exactly) equal piles" and shuffles one Propaganda card into each. R 2.2 opens the played cards and the deck's number to inspection, not the order of the deck.

**Policy:** The draw deck's tag says how soon the next Propaganda card can come assuming the deck was prepared with exactly equal piles of 12 Events, as this build's prepared deck was. The n-th Propaganda card then lies in the n-th pile of 13 cards, and the figure follows from the cards played, the Propaganda cards among them and the face-up preview alone. The tag states the assumption. With roughly equal piles the true place can lie outside the figure. A game may start without some of the 52 cards; its deck has no such piles, so the tag then gives no figure, and where no Propaganda card is left in the deck it says that.

**Decided:** the owner accepted the line "Next Propaganda within the next 8 cards" with this assumption stated when selecting the main view and card tags ([decision record](../art/proposals/main-view-cards/README.md), [#136](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/136)); spec #137 and ticket #144 record it.

### Voluntary Cash transfers

**Rules:** R 4.5.2: "The owner may transfer the Cash to another Guerrilla or cube in the same space at any time (even as the Guerrilla is removed or replaced and including to another Faction's piece)", and "If a piece holding Cash is removed, the owner must immediately transfer the Cash marker to another Guerrilla or cube or remove it." R 1.5.1 limits the timing of Resource transfers only.

**This build's reading:** a Cash owner may move its Cash to another Guerrilla or cube in the same space, of any faction, at any time, including during another faction's action. The readings recorded on [#343](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/343) (RulesPal's Cuba Libre FAQ and BGG threads 1041922 and 2253585) say the same. One published reading differs: Oerjan Ariander, not a designer, wrote on [19 July 2016](https://boardgamegeek.com/thread/1050185/article/23228802#23228802) that "with the reprint rules, you can only do so when either the giving or the receiving Faction is executing an OP, SA or Event", of both Cash and Resources. No designer answered it, and no errata settles it. The printed R 1.5.1 puts that limit on "Resources only", which this build follows.

**Policy:** every card but 18 to 22 plays the transfer ([#560](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/560) on card 17, [#790](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/790) on the rest); cards 20 to 22 list it for inspection only. Where it is played:

1. **At any time.** While Cash is on the map, until the card settles, each faction holding Cash may transfer it at every decision, whichever faction decides, as often as it likes. Two factions may transfer Cash to each other during a third one's turn, which Ariander's reading would bar. Under that reading the limit would last a faction's whole turn: Jeff Grossman, a designer, [agreed](https://boardgamegeek.com/thread/2076118/article/30314289#30314289), of Resources, that a faction is executing "From when their turn starts until it ends, as long as it doesn't end because they Pass."
2. **The owner alone decides.** The faction whose piece receives the Cash is told and cannot refuse it. The rules do not say whether it could, so this is a reading. Volko Ruhnke, a designer, [answered in September 2013](https://boardgamegeek.com/thread/1043410/cash-money) that an owner may hand Cash to any faction in the space ("yes (cop could hand it off)"); that post concerns a removed holder and an earlier printing, and nobody asked him about refusing. Rally the Troops' [online *Andean Abyss*](https://www.rally-the-troops.com/andean-abyss/rules.js), another game of the series and not an official ruling, never asks the receiver of a Shipment (read 2026-12-23).
3. **Asked once at Finish.** "At any time" gives no moment at which an owner has declined. When Syndicate finishes, each other faction whose Cash could be transferred is asked once, in turn, to transfer it or keep it, and then the action ends. A 2nd Eligible faction's Finish later on the same card asks again. Syndicate is not asked: it could transfer before finishing. The Finish of 26July's or Directorio's paid Rally asks the others in the same way. This build has not extended the question to the other Operations, whose Finish asks nobody: there an owner can transfer at each decision before it (`recorded_start::a_finish_asks_every_other_cash_owner_and_not_the_faction_that_finished`).

A transfer to a piece like the holder (from one Police cube to another) would change nothing and is not offered. Where several transfers in a space leave the same position, since pieces of one faction, kind and face are alike but for their Cash, only the first is offered and the others are refused with that reason (#824): with 1 Cash under each of two Police, one of them offers its transfers for both, and the second Police gives nothing that the first does not. Reprisal offers its destinations by the same rule. Cash with no other Guerrilla or cube in its space, or with only pieces like its holder there, is refused with that reason. While Assassinate asks where a removed piece's Cash goes, no transfer is offered for that Cash or for another holder of the same group there, since only their order tells those apart; the question's own answers move the Cash (#787).

**Narrowing and scope (`EVID-9`):** decision 3 narrows "at any time" to the card's decisions and one question, and Assassinate's question withholds the transfers named above while it is open (`recorded_start::assassinate_s_question_is_the_only_way_to_move_the_cash_it_asks_about`). Offering equal results once (#824) withholds no position: over 150 drawn boards, with the 4 Cash markers under pieces drawn at random, three in Havana and one anywhere, and at each new board of the shuffled games that `tests/integration/cash_transfer_offers.rs` plays, the offers reach each position that a transfer worked out piece by piece reaches, each once. The played games gather little Cash, so the drawn boards carry this. A save made before #824 that holds a refused repeat no longer opens ([saves](agents/saves.md)); no played save was searched for one. On every card that plays it, over 60 shuffled games, the transfers offered at each decision are exactly each owner's to each other group beside its holder (`any_role::an_owner_may_hand_over_its_cash_at_every_decision_on_any_card`). On card 17 the library and integration tests play the twelve transfers between Havana's four groups, transfers at each kind of decision Construct and Rally wait at once Profit has placed the Cash (before the first payment, before and after another paid space, piece management, choosing a Resource transfer, and a request awaiting its giver), and Finish after three Passes and after each text of 26July's Event (`tests/integration/card_17_cash_transfer.rs`).

In every explored card-17 position the supported transfers are exactly the holder's to each other group in its space, and none gives 26July Cash, puts two Cash in one space or offers a transfer outside Havana (`card_17_cash_transfer::every_explored_position_offers_exactly_the_owner_s_transfers`). La Habana's Cash, which that graph does not reach, has no piece to go to on the played Rally route (`cash_without_another_guerrilla_or_cube_beside_it_stays`).

The graph prunes branches other modules cover, so positions only those branches reach are unproven. Cash carried on to card 18 stops at its opening ([#545](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/545)) and was not examined further.

**On cards 20 to 22** this build offers a standalone voluntary Cash transfer for inspection only. While any Cash is held on the board, **Transfer Cash** (`cash-transfer`) is listed and refused on Construct's action list and piece management (card 20), at *Fangio*'s opening decision, during Government's execution of either *Fangio* Event text and its voluntary removal (card 21), and at Directorio's card 21 handoff, paid Rally (including removal mode and pending Base-exchange Cash destination steps) and pending Launder decision, citing R 1.5.1, R 4.5.2 and this entry; faction-seat views expose the same refused offer to both the deciding seat and every Cash-owning seat.

A removed or replaced holder's Cash is played in full and is not narrowed: any executing faction returning its own piece holding Cash (Syndicate returning a Guerrilla during Construct on card 20, Government returning a Troop or Police cube during *Fangio* on card 21, or Directorio removing or exchanging Cash-holding Guerrillas for a Base during Rally on card 21) names its destination — any other Guerrilla or cube in the space of any faction, or Available (R 4.5.2), preserving stacked Cash accounting, and flipping Cash-holding Guerrillas Underground carries every Cash marker with them.

During 26July's paid Rally on *Raúl*, the deciding seat and Cash owners see
**Transfer Cash** for inspection while Cash is held during payment choices,
removal, pending Base exchange and pending Launder. Returning a holder still
allows a destination choice, and flipping a holder Underground keeps its Cash.
The same applies at Syndicate's and Directorio's 2nd Eligible handoffs on *Raúl*
and during Syndicate's Limited Construct (payment choices, piece management and
pending R 2.3.6 Launder): returning a Cash-holding Syndicate Guerrilla during
piece management names its R 4.5.2 destination in full, while standalone
voluntary Cash transfer stays inspection-only.

**Narrowing and scope (EVID-9):** the excluded occurrence is a Cash owner choosing
to move its existing Cash to another piece in the same space with no piece removed,
during card 20 Construct, card 21 (*Fangio* opening, execution, Directorio's
handoff, Directorio's paid Rally, pending Base-exchange Cash destination choices,
and pending R 2.3.6 Launder decision), or card 22 (*Raúl*: 26July's paid Rally and
Launder, Syndicate's and Directorio's 2nd Eligible handoffs, and Syndicate's
Limited Construct, piece management and pending R 2.3.6 Launder decision).
Rechecked separately on the played routes and rule fixtures listed below — for
card 20 Construct, for card 21 (*Fangio* opening, execution, Directorio's handoff,
Directorio's paid Rally, pending Base exchange, and pending Launder), and for the
examined card 22 (*Raúl*) occurrences (26July's paid Rally, Syndicate's and
Directorio's 2nd Eligible handoffs, and Syndicate's Limited Construct payment,
piece management, R 4.5.2 Cash-holder return, and pending R 2.3.6 Launder). None
of those examined card 21 or card 22 occurrences blocks Government's unshaded or
shaded *Fangio* Event, Government's mid-Event removal or Resource transfers,
Directorio's handoff, Directorio's or 26July's paid Rally (including Cash carry on
flip, voluntary removal of Cash holders, and Cash-bearing Base exchange), or
Syndicate's Limited Construct on *Raúl* (including R 4.5.2 Cash-holder return
during piece management, pending Launder inspection and **Finish without
laundering**):

- **Card 20 played routes:**
  - Profit's Cash under Syndicate's Guerrilla in Havana on the split mix: `holder_return::tests::returning_the_played_holder_names_where_its_cash_goes` and `tests/integration/cash_transfer.rs`, each finishing Construct or restarting after the Cash moves.
  - The same on the two-Directorio mix, where both Syndicate Guerrillas stay: `holder_return::tests::syndicate_chooses_whether_the_holder_or_the_other_guerrilla_returns` and `cash_transfer::syndicate_returns_the_holder_while_its_other_guerrilla_stays`.
  - Profit's Cash under Government's Troops or Directorio's Guerrilla: `profit::tests::cash_under_a_government_cube_or_directorio_guerrilla_is_theirs` (it selects Police too, but commits under Troops), where no Syndicate piece holds Cash and no return involves it.
- **Card 21 played routes (rechecked for #398 / #402 and #432 / #435 / #436):**
  - *Cash carried from card 20 Profit into card 21:*
    - Syndicate-owned Cash in Havana carried onto *Fangio*: `fangio_side::evid9_voluntary_cash_transfer_inspection_visible_to_affected_seats_on_card_21` checks inspection-only `cash-transfer` (`supported: false`, citing R 4.5.2, R 1.5.1 and this policy) for both Government (deciding) and Syndicate (Cash owner) at card 21 opening, during shaded *Fangio* execution, and in Government's removal mode (refused without mutation for both seats).
    - Other card 21 carried-Cash routes: `fangio_advance::construct_with_profit_carries_cash_forward_onto_fangio` checks `cash-transfer` at card 21 opening with carried Syndicate Cash; `fangio_unshaded::unshaded_fangio_shifts_havana_and_hands_play_to_directorio_with_reports_editions_and_reopen` checks `cash-transfer` in Government's choices during unshaded *Fangio* and at Directorio's handoff; `fangio_shaded::mixed_pair_restarts_while_editing_and_after_commit_with_directorio_handoff` checks `cash-transfer` at Directorio's handoff.
    - Government-owned Cash on Havana Troops carried from card 20 Profit: `fangio_side::shaded_fangio_removes_selected_government_cash_holder_and_refuses_obsolete_commit` exercises all three R 4.5.2 destination classes on the played route (Government Police, another faction's piece in Havana, and Cash Available) and refuses the obsolete shaded selection without partial Event effect; `fangio_shaded::tests::removing_selected_cash_holder_during_shaded_fangio_applies_r452_and_refuses_obsolete_commit` commits the Government Police transfer and refuses committing the obsolete shaded selection without partial Event effect.
  - *Newly placed Cash by shaded Fangio held by another faction:* Cash placed with Directorio's Guerrilla (`fangio_side::evid9_voluntary_cash_transfer_inspection_visible_to_affected_seats_on_card_21`), with Government's Troops (the same test), and stacked to 2 Cash on Government's Police (`fangio_side::shaded_fangio_removes_selected_government_cash_holder_and_refuses_obsolete_commit`), each committing atomically and handing off cleanly.
  - *Directorio's card 21 handoff:* `fangio_side::evid9_voluntary_cash_transfer_inspection_visible_to_affected_seats_on_card_21` checks Directorio (deciding, and on its Directorio-holder branch also Cash owner) and each Cash-owning faction (Syndicate, Government, and Directorio across its two branches) inspecting `cash-transfer` (`supported: false`, citing R 4.5.2, R 1.5.1 and this policy) alongside Directorio's handoff options. Nothing rechecks Government's inspection at the handoff with 2 Cash stacked on its Police since 2026-12-26, when the native test that did was removed.
  - *Directorio's card 21 paid Rally, pending Base-exchange Cash destination choices, and pending R 2.3.6 Launder decision (#435, #436):*
    - `fangio_rally::evid9_voluntary_cash_transfer_recheck_across_card_21_rally_occurrences` rechecks inspection-only `cash-transfer` (`supported: false`, refusal without mutation) for Directorio (deciding) and every affected Cash owner across unshaded open Rally, shaded open Rally, shaded Rally removal mode, shaded Rally after Cash transfers to Syndicate, pending R 2.3.6 Launder after a paid space, pending Base exchange awaiting Cash destination, pending Base exchange ready to commit, after Base exchange transfers Cash to Government Police, and the two-Casino no-Cash challenge position (absent when `cash_available == 4`).
    - Voluntary removal of Directorio's Havana Cash holder in the accepted shaded *Fangio* position (transfer to Syndicate's Guerrilla, stacking on Government's Troop holder, return to Cash Available, and reopen): `fangio_rally::shaded_fangio_rally_voluntary_removal_moves_havana_cash_holder_and_reopens`.
    - Played Havana Base exchange with a Cash holder (`PaidRally` → `HolderReturn` → `PaidRally` payment preview, Cancel, atomic commit, DONE items, and reopen): `fangio_rally::played_havana_base_exchange_with_cash_holder_commits_atomically_and_reopens`.
    - Pending R 2.3.6 Launder decision (both own + other faction Cash and own-only Cash routes): `fangio_rally::launder_inspection_decline_reopen_seats_and_own_only_route`.
- **Card 21 rule fixtures (labelled separately from played routes):**
  - Stacked Cash (2 Cash on one Government Troop with a second Troop holder in Havana) removed mid-Event during shaded *Fangio*, transferring both Cash markers onto the remaining holder (2 + 1 = 3 Cash) or returning both to Cash Available (1 → 3) while marking the removed holder's pending selection obsolete even after slot shift: `fangio_shaded::tests::stacked_cash_government_holder_removal_preserves_accounting_and_invalidates_shifted_slot`.
  - Directorio Rally flip carrying stacked Cash (2 + 1 = 3 Cash) Underground while preserving ownership, and Base exchange with holder/non-holder mixes, two-holder stacked Cash exchange, Cancel, obsolete holder/destination (including slot shift), and Base/Casino/other-space refusals, each rechecking `cash-transfer` visibility on affected seats: `paid_rally::tests::flip_carries_all_cash_markers_underground_and_preserves_ownership` and `paid_rally::tests::base_exchange_distinguishes_holders_moves_cash_atomically_and_refuses_invalid`.

- **Card 22 played route (#454).** `raul::raul_cash_rally_recruits_four_and_reopens_before_declining_launder`
  rechecks payment, removal and pending Launder with Government and Directorio
  Cash in Havana. It keeps the same holders through the Syndicate handoff.
- **Card 22 Syndicate Limited Construct and handoffs played routes (rechecked for #477 / #481).**
  `raul::raul_limited_construct_cash_launder_after_26july_decline_and_no_effect_rally` and
  `raul::raul_evid9_voluntary_cash_transfer_and_holder_return_recheck`
  recheck inspection-only `cash-transfer` visibility and non-mutating refusal for
  the deciding seat and every Cash-owning seat across Syndicate's 2nd Eligible
  handoff, Directorio's 2nd Eligible handoff after Syndicate Passes, open Limited
  Construct, piece management, and pending Construct Launder — covering arrival
  after 26July's **Finish without laundering** and after a no-effect paid Rally, with
  Syndicate own-faction Cash (carried from card 20 Profit), Government Cash, and
  Directorio Cash (placed by shaded *Fangio*). Returning a Cash-holding Syndicate
  Guerrilla during card 22 Construct piece management moves its Cash in full under
  R 4.5.2 (to another faction's piece or to Cash Available, letting Construct
  finish directly as Cash-free when no Cash remains on the map). Because standalone
  voluntary Cash transfer does not affect Construct's 5-Resource payment, Control,
  Casino open/place, funding/withdrawal, or **Finish without laundering** (and
  actual R 2.3.6 laundering is out of scope for #477), the restriction does not
  invalidate the player task.
- **Card 22 rule fixtures (#454).** `cash::native_raul_cash_holder_exchange_keeps_26july_controls`
  checks inspection during the pending exchange. A second fixture checked own Cash after a paid
  flip; it was a native test, removed on 2026-12-26, and nothing rechecks that case since. These
  26July holders are prepared in memory.
- **Not examined on card 22:** 26July's 1st Eligible opening on *Raúl*,
  Syndicate's 1st Eligible decision after 26July Passes, and Construct's
  funding/transfer modal (Resource transfer offers during Limited Construct; the
  conditional funding examined then was removed by #530); those occurrences remain
  unproven under `EVID-9`.

**Decided:** the owner decided card 17's play on 2026-12-23 when approving
[#560](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/560#issuecomment-8002697463),
and pasted the forum threads quoted above. Recheck it if a designer rules on when Cash may
be transferred voluntarily under the reprint, or on refusing Cash. For the later cards the
owner selected spec #343, which decides this for the build, kept it
in the [2026-11-30 ruling](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/343#issuecomment-7290409652)
on a removed holder's Cash ([#348](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/348)),
selected spec [#398](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/398)
keeping standalone voluntary Cash transfer inspection-only pending an `EVID-9`
recheck on card 21 (performed in [#402](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/402)),
selected spec [#432](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/432)
requiring an `EVID-9` recheck across Directorio's card 21 Rally and Launder
occurrences (performed in [#435](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/435)
and [#436](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/436)), and
selected spec [#477](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/477)
requiring an `EVID-9` recheck across Syndicate's card 22 Limited Construct and
Launder occurrences (performed in [#481](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/481)).

### Transfers between one player's factions

**Rules:** R 1.5: "Players may not voluntarily transfer (1.5.1) anything between their own Factions (including Cash, 4.5.2)."

**Policy:** each faction counts as its own player. This build does not refuse a transfer of Resources, or on card 17 of Cash, between two factions the same person plays. The rules authority does not know who holds a seat, and a seat may change hands during a match, so it cannot tell one player's factions from two players'. A person who plays several factions keeps R 1.5 themselves.

**Narrowing and scope (`EVID-9`):** this policy refuses nothing: it allows more than the rule does, for every Resource transfer this build plays and for card 17's Cash. Examined: Government's Cash transferred to Directorio and back in one match, with nothing asked about who plays either (`card_17_cash_transfer::a_new_owner_is_asked_in_turn_and_nobody_twice`), and Resources between Syndicate and Government during Construct (`card_17_seats::syndicate_s_construct_wakes_government_for_the_transfer_reply`). Transfers between other pairs were not rechecked for this entry.

**Decided:** the owner, on 2026-12-23, when approving [#560](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/560#issuecomment-8002697463).

### Who opens a Resource transfer

**Rules:** R 1.5.1 lets players "voluntarily transfer" Resources "at any time that the giving or receiving Faction is executing an Operation, Special Activity, or Event", and R 1.8 says such a transfer "may only be to or from a Faction executing" one. Neither asks for a request first, and R 8.1.2's play note lets players "transfer (1.5.1) to Non-player Factions normally", which never ask. The rules do not say whether the receiver may refuse.

**Policy:** only an executing faction opens a Resource transfer. It gives its own Resources at once, or asks another faction, which then authorizes any amount from 0 to its limit, whatever amount was asked, or declines. This restriction is this build's own, and the rules allow what it leaves out: an unrequested transfer from a faction that is not executing.

A faction willing to give can say so at the table, and an executing faction can then ask. What is lost is a transfer that the executing faction does not want or does not ask for. Rally the Troops' [online *Andean Abyss*](https://www.rally-the-troops.com/andean-abyss/rules.js), another game of the series and not an official ruling, also lets only the acting faction give or ask (read 2026-12-24). No designer's answer on unrequested transfers, or on refusing one, was found. BoardGameGeek thread [1565730](https://boardgamegeek.com/thread/1565730/question-about-deal-and-trading-of-resources-betwe), read the same day, confirms only that voluntary Resource transfers are allowed.

**Two factions execute during a free Rally, an interpretation:** while another faction makes the free Rally of *Alberto Bayo*'s unshaded text, both it and the Event's executor are executing here. Each opens transfers, and each may remove its own pieces: R 1.4.1 gives that to "[a] player Faction while executing an Operation, Special Activity, or Event", and R 1.4.5 adds that the Syndicate "may voluntarily remove or close Casinos (1.4.1)".

- **The Event's executor:** R 5.5 has the free Operation interrupt "the usual sequence of play", so the Event is not over while it lasts. Oerjan Ariander, credited in the playbook under Development, wrote on 17 March 2017 in BoardGameGeek thread [1610222](https://boardgamegeek.com/thread/1610222), about card 19: "the 1.4.1 option to remove the Faction's pieces is only available to the Faction that is currently using its Sequence of Play option." During this Rally that is the Event's executor. In thread [2076118](https://boardgamegeek.com/thread/2076118), on Resource transfers, he reads "executing" as "From when their turn starts until it ends", and the designer Jeff Grossman is "In absolute agreement".
- **The Rallying faction:** read literally, the 2017 sentence would leave it out. R 3.1.2 speaks of free Operations "executed by a Faction other than the one playing an Event", so this build treats it as executing an Operation too. Neither removal thread read (1610222 and page 1 of [1264689](https://boardgamegeek.com/thread/1264689)) discusses a free Operation granted to another faction.

Card 19 follows the same reading: 26July, which executes the Manifesto, keeps its transfers and removals while another faction places. That faction executes no Operation, so it opens neither. On every other card one faction executes at a time.

**Narrowing and scope (`EVID-9`):** the restriction applies on every card where this build plays Resource transfers. Over the whole-card check's worked routes and random plays of card 17, each choice to give, ask or remove belongs to a faction that the decisions so far have executing, only the asked giver answers a request, and the amount moves between the faction that opened the transfer and the one it named (`card_17_whole::only_an_executing_faction_opens_a_transfer_or_a_removal`). Over 60 shuffled games only an executing faction opens a transfer, on any card (`any_role::only_the_executing_faction_opens_a_transfer_on_any_card`). `card_17_worked` plays both factions' choices during the free Rally for each executor. Directorio's own free Rally cannot arise on this card: it never has a Base there, so naming it ends the Event.

**Decided:** the owner, on 2026-12-24, on [unrequested transfers](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/561#issuecomment-8025829074) during #561 and, by [#737](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/737), on the free Rally. #737 replaced a [decision of the same day](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/561#issuecomment-8027619819) that had left the executor's transfers out. Recheck the restriction if a designer rules on unrequested transfers or on refusing Resources, and the interpretation if one rules on who executes during a free Operation.

### Bribe refuses a piece that holds Cash

**Rules:** R 4.5.2: "If a piece holding Cash is removed, the owner must immediately transfer the Cash marker to another Guerrilla or cube or remove it." R 4.5.4 lets Bribe remove any cube, or remove or flip any Guerrilla, in its space.

**Policy:** Bribe may neither remove nor flip a cube or Guerrilla that holds Cash. The row is listed disabled with its reason where every piece of its group in the space holds Cash, and a submission is refused without mutation. A piece beside a holder may still be chosen, and the holder does not count as another piece that [a second pick](#how-many-pieces-bribe-takes) would owe. Letting an owner transfer its Cash as another faction removes the holder (R 4.5.2) is not built; [#509](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/509), the refactor before it, waits for the first spec that needs it.

**Narrowing and scope (`EVID-9`):** From the app's opening no Bribe meets Cash: on card 17 only Syndicate's own Profit puts Cash on the map, and an Operation that takes Profit takes no Bribe (R 4.1). A save that starts with Cash on the map does meet it, and there the refusal applies in play (#787). Rechecked by `card_17_bribe::no_cash_is_on_the_map_wherever_bribe_is_offered`, over the explored card-17 graph, and by the rule fixture `bribe::tests::a_piece_that_holds_cash_is_no_target_and_obliges_no_second`. That graph prunes branches other modules cover (transfers, other plans, some Special Activities), so positions only those branches reach are unproven.

**Decided:** specified in the [#559](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/559) Agent Brief, which the owner approved on 2026-12-23.

### How many pieces Bribe takes

**Rules:** R 4.5.4 lets Bribe remove "up to 2" cubes, or remove or flip "up to 2" Guerrillas. R 1.4.1: "Once an enemy Faction is targeted, removal or Activation of pieces to the extent of the executing Faction's ability is required." The rules do not say whether the second limits the first.

**Policy:** one piece is enough, except in two cases. It removes an enemy faction's cube or Guerrilla while that faction has another cube or Guerrilla there; Troops and Police are both cubes. Or it turns an enemy faction's Guerrilla from Underground to Active while that faction has another Underground one there. Syndicate must then choose a second piece, which may be any that Bribe allows, another faction's Guerrilla or its own included. Turning a Guerrilla Underground, and anything done to Syndicate's own, may stop at one. The check has one place, `second_piece_owed` in `src/game/bribe.rs`.

**Evidence.**
- For it: the text of R 1.4.1, and R 3.1 for Operations: "Once targeted, a Faction's pieces are affected to the maximum extent possible (1.4.1)." Attack in Santiago follows the same reading here ([#543](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/543)).
- For it on removals only, and secondary: Rally the Troops' [online *Andean Abyss*](https://www.rally-the-troops.com/andean-abyss/rules.js), read 2026-12-23, does not let Bribe or Attack stop at one removal while the targeted faction has another eligible piece. It lets a flip stop at one. It is not an official ruling.
- Perhaps against it: Volko Ruhnke (designer), 17 Jan 2014, on the Cartels' Bribe in *Andean Abyss*: "Remove 1 or 2 cubes", "Remove 1 or 2 Guerrillas", "Flip 1 or 2 Guerrillas" ([thread](https://boardgamegeek.com/thread/944006/exactly-what-may-be-done-on-a-bribe)). He was not asked about R 1.4.1, which that game's [2012 rules](https://www.gmtgames.com/andeanabyss/AARules-1c.pdf) already contained for removals.
- Settled by the designers for *Cuba Libre* ([thread](https://boardgamegeek.com/thread/1034449/bribe), Sep 2013), and followed here: no cube together with a Guerrilla, Active may be turned Underground, a protected Base may be removed, and one Guerrilla may be removed and another flipped, Syndicate's own included.

**Narrowing and scope (`EVID-9`):** the policy refuses single picks that R 4.5.4's "up to 2" may allow. Examined: at the prepared opening after three Passes, one cube of Santiago de Cuba, and one of its two 26July Guerrillas removed or Activated; after 26July's shaded Event, one of the two Active ones removed. Each is refused with the reason and commits with a second piece, and turning one of those two Underground commits alone (`card_17_bribe::one_piece_is_refused_where_the_rules_require_two`, `the_worked_positions_hold_in_the_preview_and_after_the_commit`). Single picks of a lone Guerrilla, a Base and Syndicate's own are accepted. Every selection of one or two pieces in one prepared space is compared with an oracle written from this policy (`bribe::tests::every_selection_is_accepted_or_refused_as_the_rules_say`). The check is the same on every card where Syndicate plays Bribe ([#790](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/790)). Not examined: whether players expect the single pick.

**Decided:** proposed at triage and approved by the owner on 2026-12-23 ([#559](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/559)). Recheck it if a designer or developer rules on Bribe or Attack together with R 1.4.1.

## Specified in a ticket, without a separate owner ruling

The first three were specified in [#61](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/61), part of #58, and merged in PR #76. #61's labelling criterion names the first two; the withdrawal is specified in its body, and the owner extended it in #757. The others come from #451 (leaving 26July's paid Rally, extended by #522), #284 (leaving Directorio's paid Rally), spec #521 through #523 (Limited Rally), #346 (Profit before Construct), #301 (The Twelve with no Guerrilla), #553 (Transport quantity and mid-Sweep Phase-1 destinations), #554 (Air Strike's closed-Casino targets and Cash guard), #555 (Reprisal without a Guerrilla), and spec #785 through #789 (the shuffled deck), each cited in its entry.

#346 specifies only part of its policy, and the agent that implemented it adopted the rest, as that entry says; the agent implementing #523 worked out what Limited Rally's policies mean at its cost, as that entry says. The app labels each as local policy. Except where an entry names an owner's decision, no separate owner ruling comment on them as rules interpretations is recorded on the issues.

### Going back from Terror

**Case:** 26July chooses Terror and wants to reconsider before anything has happened.

**Policy:** 26July may go back from Terror to the action choice until the first real effect. A real effect is a resolved Terror, a Kidnap roll or a removal. A Resource transfer in either direction, a declined or zero request, a Wait, and a cancelled removal or Kidnap are not effects. A transfer moves at once and stays: after going back 26July keeps what it was given, the giver does not get it back, and 26July may then Pass for its Pass Resource (R 2.3.3) or choose another offered action.

**Rules:** R 1.5.1 lets Resources be given "at any time that the giving or receiving Faction is executing an Operation…", and "the rules do not bind players to agreements". R 2.3.3 gives a faction that Passes +1 Resource.

**Decided:** #61 specified going back until the first real effect, with an authorized nonzero transfer among those effects. The owner decided on 2026-12-10 that Operations that are not Limited follow [Partial funding for Limited Construct](#partial-funding-for-limited-construct) too: a transfer commits no Operation ([#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531)).

### Transfers open once Terror is chosen

**Rules:** R 1.5.1 permits Resource transfers only while a faction is executing.

**Policy:** 26July is executing from the moment it chooses Terror until End Terror, so transfers are offered only then. There are none at the action choice and none after Pass.

### A pending Transfer request is withdrawn

**Case:** A faction asks another for Resources during its Operation or an Event, and the giver has not answered.

**Rules:** R 1.5.1: "Players may make any mutual arrangements within the rules but may voluntarily transfer only Resources (1.8) or Cash (4.5.2)", and "The rules do not bind players to agreements." An unanswered request has moved nothing.

**Policy:** Until the giver answers, the faction that asked may withdraw its request. The request closes, nothing moves, and completed transfers and earlier effects stand.
- **In an Operation that may still go back,** before its first effect, the withdrawal is its **Back to the action choice**. This holds for every Operation, Limited Operations included.
- **After the first effect** the request closes and the Operation continues, again for every Operation.
- **During an Event** the request closes and the Event continues. For the faction making the free Rally that *Alberto Bayo* grants, the Rally continues.
- **Ending Terror** also withdraws 26July's request. End Terror stays refused until Terror has resolved a space ([An ordinary Operation needs an executed space](#an-ordinary-operation-needs-an-executed-space)) and while Santiago's Terror is owed ([Owed Terror after an early Kidnap](#owed-terror-after-an-early-kidnap)).

**Decided:** #61 specified it for 26July's Terror, and [#284](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/284) for Directorio's paid Rally before and after a committed effect. In the other Operations the withdrawal before the first effect is their Back, which a pending request does not close, since the owner decided that a transfer is not an effect ([#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530), [#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531)). On 2026-12-26 the owner extended the withdrawal after a committed effect to every Operation, and withdrawal to requests made during an Event ([#757](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/757)).

### Leaving 26July’s paid Rally

[#451](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/451) extends
the return-to-choice precedent to 26July’s ordinary paid Rally on
*Raúl* (card 22). [#522](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/522),
under spec #521, extends the same policy to 26July’s Rally as 1st Eligible on
*Alberto Bayo* (card 17), and [#790](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/790)
to its Rally in either role on every card of the shuffled deck.

**Policy.** Before the first paid space or voluntary removal, 26July may
return to its action choice and withdraw a pending request. A Resource transfer
does not close Back: it stays, and after going back 26July keeps what it was
given (R 1.5.1; owner's decision of 2026-12-10,
[#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531), which
removed "nonzero transfer" from the effects that close Back). Finish needs a
paid space ([An ordinary Operation needs an executed space](#an-ordinary-operation-needs-an-executed-space),
which replaced #451's zero-space Finish); paying to recruit zero still costs
1 Resource and uses that space.

### Leaving Directorio’s paid Rally

**Policy:** Before the first paid space, voluntary removal or Subvert (#548), Directorio may go back to the action choice. This also withdraws its pending request. A Resource transfer in either direction does not close Back: it moves at once and stays, so after going back Directorio keeps what it was given and may Pass for its Pass Resource (R 2.3.3) or choose another offered action, and a giver does not get back what it gave (R 1.5.1). After a committed effect, Directorio can withdraw a later request and continue Rally. The effect stands. [Rally side decisions (#284)](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/284) · [Spec #432](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/432)

**Decided:** #284 specified going back before the first paid space, nonzero transfer or voluntary removal. The owner decided on 2026-12-10 that a transfer commits no Operation: [#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530) applied it to Limited Rally and [#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531) to Directorio's Rally on cards 17, 19 and 21.

Spec #521 extends it, through [#523](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/523), to Directorio's Rally and Limited Rally on *Alberto Bayo* (card 17), where going back returns to Directorio's 1st or 2nd Eligible menu, and [#790](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/790) to every card of the shuffled deck.

### Limited Rally

**Rules:** R 2.3.5 requires a Limited Operation to take place in just 1 space. R 3.3.1 charges 1 Resource for that space. R 1.5.1 lets Directorio give and receive Resources, and R 1.4.1 lets it remove its own pieces, while it executes; the giver decides each amount.

**Policy:** Spec [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521) applies [Leaving Limited Construct](#leaving-limited-construct-on-card-18) and [Partial funding for Limited Construct](#partial-funding-for-limited-construct) to Directorio's Limited Rally as 2nd Eligible after an Operation, at a cost of 1 Resource ([#523](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/523)):
- Before the first Operation effect, a paid space or a removal, Directorio may go back to its 2nd Eligible menu, as under [Leaving Directorio’s paid Rally](#leaving-directorios-paid-rally). A Resource transfer in either direction is not one: it stands, and Directorio keeps what it was given ([Partial funding](#partial-funding-for-limited-construct), owner's decision of 2026-12-10, [#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530)).
- **Finish Rally** needs the one paid space. After it, no other space is offered, and a second payment is refused.
- Before paying, Directorio may remove its own pieces only while it holds 1 Resource, since a removal commits the attempt; once one has, its outgoing transfers must leave that Resource until it pays. Before that, its transfers keep no reserve. Removing a Guerrilla never takes away a legal space, since it raises Directorio's Available Guerrillas, which a space without a Directorio Base needs to place one. Removing a Base while Directorio has no Available Guerrilla could; no card-17 position was searched for one.
- Any authorization moves at once and commits nothing, as does a request, a decline or an answer of zero ([Partial funding](#partial-funding-for-limited-construct)).

Syndicate's Limited Rally follows the same points ([#556](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/556)), and so does 26July's ([#790](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/790)). All three hold on every card of the shuffled deck. Closing a Casino in place counts as a removal, and before paying, its own-piece management must leave a space it can pay for.

**Narrowing and scope (`EVID-9`):** The policy narrows two of Directorio's choices that the rules leave unconditioned, before its Limited Rally's payment: removing pieces while it holds no Resource, and, once a removal has committed the Limited Rally, giving away its last Resource. Both would leave a committed Limited Rally that cannot finish. Since #530 a transfer alone narrows nothing: before a removal Directorio may give its last Resource away and go back.

Examined: the worked case after 26July's Rally (`card_17_directorio_rally::limited_rally_in_camaguey_after_m26_rally_settles_and_advances_to_pact`), Limited Rally after Terror with and without Kidnap (`card_17_directorio_rally::limited_rally_follows_terror_with_or_without_kidnap`), and Directorio at 0 Resources funded by a reduced authorization, then free to give it away or to go back and Pass (`card_17_directorio_rally::limited_rally_funding_back_and_giving_follow_the_limited_construct_policies`). These tests play the payment and the transfers before it; no test plays a removal before the payment followed by a refused transfer; they do not assert that every transfer and removal is open again after the payment. Not examined: positions where no faction can give Directorio a Resource; there Directorio can still go back and Pass.

For Syndicate, the same two choices and its own-piece management are narrowed. Examined on card 17 after 26July's Terror: at 0 Resources own-piece management waits, and at 2 a closed Casino leaves 1 that a transfer must keep (`card_17_syndicate_rally::managing_pieces_before_the_first_space_needs_and_keeps_one_resource`); Back, the one space and Finish (`card_17_syndicate_rally::a_limited_rally_after_an_operation_pays_one_space_and_takes_no_profit`). Not examined: management that would leave a Limited Rally no payable space, which only an ordinary Rally's fixture reaches.

**Decided:** spec #521 extends the Limited Construct policies to Limited Rally; the agent implementing #523 worked out what they mean at a cost of 1. The owner decided on 2026-12-10 that a transfer commits no Limited Operation ([#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530)); no owner ruling on the rest is recorded. The agent implementing #556 applied it to Syndicate.

### Profit before Construct on card 20

**Rules:** R 4.1 allows a Special Activity only with an Operation executed in at least 1 space, at any one time immediately before, during or immediately after it. R 4.5.1 lets Profit accompany Construct, and R 3.3.5 costs Construct 5 Resources per space in a City or Province that Government or Syndicate Controls. While executing, Syndicate may transfer Resources (R 1.5.1) and remove its own pieces, Casinos included (R 1.4.1), and Control changes with that removal (R 1.7).

**Official reading:** The pinned rules let Syndicate use Profit before Construct with no further condition. They do not say what happens when, after an early Profit, Syndicate gives away the Resources or removes the pieces that the space its Construct still needs depends on, so that the Operation can no longer reach the 1 space R 4.1 requires.

**Policy:** Syndicate may commit Profit before its first Construct payment only while a legal space can still be paid after the Profit's own effect: Place Cash changes neither Resources nor Control, while Close's +3 per Casino or Cash (to at most 49) can fund a space, and its closed Casinos can take away the Control a space needs. A commit that leaves no payable space is refused. **Use Profit** and the switch to a side are refused when neither side, or that side, can commit: Place Cash where no space can be paid now, and Close where no selection of its open Casinos and Syndicate Cash leaves a space that can be paid (#347). Until Construct pays for a space after an early Profit:
- **Finish Construct** is refused.
- Syndicate's outgoing Resource transfers must leave 5 Resources, or give nothing when no legal space remains.
- Syndicate's own-piece management (returning pieces, closing Casinos) is refused where it would leave no legal space Syndicate can afford.

The last two match Limited Construct before its payment. Leaving Profit mode before committing changes nothing; with or without Profit, **Finish Construct** needs a paid space ([An ordinary Operation needs an executed space](#an-ordinary-operation-needs-an-executed-space)).

**Narrowing and scope:** The policy narrows three of Syndicate's decisions that the rules leave unconditioned: when Profit may be committed, its outgoing transfers and its own-piece management. It applies to Syndicate's Construct with Profit as 2nd Eligible on card 20 and, under spec #521, on card 17 as 1st Eligible or 2nd Eligible after the 1st Eligible's Event, between an early Profit commit and Construct's first payment.

**Recheck (`EVID-9`):** Rerun after the Close side was judged by its best selection (spec #343's final review round), by an instrumented run of the library and integration tests (reverted) that, at each Syndicate decision on card 20, opened Construct with Profit and recorded whether **Use Profit** and each side were accepted, and a replay of one native route. Examined:
- **The Havana tie route,** after each of the four removals The Twelve's shaded Event offers there (three mixes in Havana, one in Camagüey Province). Syndicate holds 16 Resources and six spaces can be paid.
- **The #302 native route:** the three-way tie in which 26July returns an Active Guerrilla from Santiago de Cuba, Government declines a request, Syndicate gives 26July 2 Resources and 26July returns the Havana split. Syndicate holds 14 Resources and five spaces can be paid. It was replayed by its decisions, not natively.
- **Every other position at this decision that a library or integration test reaches,** including the sole-maximum, odd-tie and no-Guerrilla routes and the Havana tie after transfers. Syndicate holds 10 to 49 Resources and a space can be paid in each.

Findings:
- On the two named routes **Use Profit** and both sides are accepted before any payment, and the Close commit of La Habana's Casino before payment is played (`construct_with_profit_closes_la_habana_for_resources_and_restarts_exactly`). Every examined played position survives.
- As a challenge set, 400 seeded random matches (`reports::every_report_of_random_matches_says_what_was_committed`) reach the decision with 1 to 21 Resources. At 4 of them (1, 1, 3 and 4 Resources) no space can be paid now: the policy refuses Place Cash there before Construct, which the rules allow, and accepts Close, which can fund a space. These positions come from random play, not a played route.
- Where the run found **Use Profit** refused at a payable position, no open Casino or Syndicate Cash was on the map and no space with an open Casino had a holder (R 4.5.1), not this policy.
- Rule fixtures commit an early Close of one Casino at 2 Resources (2 → 5) and pay for Las Villas, and, where closing both of Syndicate's lone Casinos would leave no Control, commit the Close of one and pay in the other.

Not examined: the native regressions themselves and the owner's saves.

**Card 17 (*Alberto Bayo*), rechecked for [#525](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/525) (`EVID-9`):** spec #521 extends the policy unchanged to Syndicate's Construct with Profit on card 17, as 1st Eligible after three Passes and as 2nd Eligible after the 1st Eligible's Event. Syndicate is last in card 17's order, so it reaches that decision with its 15 opening Resources, less what it authorized to and plus what it received from factions executing earlier on the card. Examined:
- **1st Eligible at 15 Resources** after three Passes, with six payable spaces: Use Profit and both sides are accepted before any payment, Place Cash reaches Havana alone, and an early Close of La Habana's Casino (15 → 18) is played and Construct then refuses La Habana (`card_17_construct::a_1st_eligible_profit_close_before_construct_loses_la_habana_and_needs_a_space`); Profit after a paid Havana space places Cash under a Government Police cube (`card_17_construct::a_1st_eligible_construct_with_profit_places_cash_in_havana_and_settles_once`).
- **2nd Eligible after 26July's shaded Event at 15 Resources:** Construct is offered, with Profit inside it since [#558](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/558) (`card_17_construct::after_the_event_syndicate_constructs_in_the_operation_and_special_activity_box`).
- **Challenge set, after Syndicate gave 26July 15 or 11 Resources during the shaded Event (0 or 4 left):** no space can be paid now, so the policy refuses Place Cash before Construct, which the rules allow; Close of the three open Casinos (+9) is accepted, Havana is paid and Finish records Operation + Special Activity (`card_17_construct::profit_before_construct_without_funds_accepts_only_a_close_that_pays_for_a_space`). These are the two examined instances on card 17; they come from a played route, not random play.

Not examined on card 17: other transfer amounts between 1 and 14, the unshaded Event's routes (where Construct is only offered and finished with Profit unused, `card_17_construct::construct_finishes_with_profit_unused_after_the_unshaded_event`), Syndicate giving Resources away during its own 1st Eligible Construct before Profit, Syndicate's own Voluntary removal before Profit, and the transfer and own-piece management narrowings after an early Profit, which no card-17 test plays.

**Rally on card 17 ([#556](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/556)):** the same policy applies to Syndicate's Rally with Profit, as 1st Eligible or as 2nd Eligible after the 1st Eligible's Event, at Rally's cost of 1 Resource per City or Province (R 3.3.1). Before Rally's first paid space, Profit commits only if a legal Rally space can still be paid after the Profit's own effect. Until a space is paid, **Finish Rally** is refused, Syndicate's outgoing transfers must leave 1 Resource, and its own-piece management may not remove the last Rally space it can pay for. A Limited Rally takes no Profit (R 2.3.5).

Rechecked for Rally (`EVID-9`). Examined:
- **1st Eligible at 15 Resources** after three Passes: Place Cash before any payment is accepted and played under a Government Police cube in Havana. Finish is then refused, a transfer may give at most 14, and the paid Havana space settles the debt (`card_17_syndicate_rally::cash_placed_before_rally_belongs_to_government_and_leaves_a_space_owed`).
- **Challenge set, as 2nd Eligible after 26July's shaded Event, at 1 and at 0 Resources** after Syndicate gave the rest away: at 1, Place Cash is accepted. At 0 the policy refuses Place Cash before Rally, which the rules allow, and accepts a Close, whose +3 pays for a space (`card_17_syndicate_rally::profit_before_rally_commits_only_while_one_resource_remains_for_a_space`).
- **An early Close at 15 Resources** as 1st Eligible: La Habana's Casino closes (15 → 18), Syndicate loses Control and the flip there, and the space is then paid (`card_17_syndicate_rally::an_early_close_ends_control_and_the_flip_and_leaves_a_space_owed`).
- **Own-piece management after an early Profit,** with no Guerrilla Available and one open Casino left, a rule fixture: closing that Casino is refused, since it would leave no space to pay for (`syndicate_rally::after_an_early_profit_the_last_open_casino_stays_open_until_rally_pays`).

Early Profit survives at every examined position with at least 1 Resource. Not examined: other transfer amounts, early Profit after the unshaded Event or after another faction's Event, and a played position where the own-piece limit applies.

**Muscle on card 17 ([#558](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/558)):** the same policy applies to Syndicate's Muscle with Construct or Rally, as 1st Eligible or as 2nd Eligible after the 1st Eligible's Event. Muscle neither pays nor gains Resources, but the cubes it moves change Control, which Construct needs (R 1.7, 3.3.5). Before the first paid space, Muscle commits only if the Operation can still pay for a legal space after the move; **Use Muscle** and a destination are refused where no relocation leaves one. Until a space is paid, **Finish** is refused, Syndicate's outgoing transfers must leave the Operation's cost (5 Resources for Construct, 1 for Rally), and its own-piece management may not remove the last space it can pay for. It narrows the same three decisions as for Profit: when Muscle may be committed, outgoing transfers and own-piece management.

Rechecked for Muscle (`EVID-9`). Examined:
- **1st Eligible at 15 Resources** after three Passes, with each Operation: a Police cube from each of Camagüey City and Santiago de Cuba to Havana commits before any payment. Finish is then refused, a transfer may give at most 10 (Construct) or 14 (Rally), and the paid Havana space settles the debt (`card_17_muscle::an_early_muscle_owes_a_space_until_one_is_paid`).
- **Challenge set, 1st Eligible after giving Resources away,** at 4 with Construct and at 0 with Rally: the policy refuses Muscle there, which the rules allow, and names the transfer that makes it available (`card_17_muscle::an_early_muscle_is_refused_without_the_operation_s_cost`).
- **Control, by rule fixtures:** where Las Villas's 2 Troops hold the only space Construct can pay for, moving 1 commits and moving both is refused; where no space can be paid for, moving 1 Police to Havana gives Construct one (`muscle::tests::an_early_muscle_leaves_construct_its_only_payable_space`, `an_early_muscle_may_create_construct_s_only_payable_space`).
- **Own-piece management after an early Muscle,** by rule fixtures for both Operations: closing the Casino that the last payable space needs is refused until the Operation pays (`muscle::tests::after_an_early_muscle_the_casino_the_owed_space_needs_stays_open`).

Early Muscle survives at every examined played position that holds the Operation's cost. Not examined: an early Muscle after an Event (Muscle is played there after the first paid space), other transfer amounts, and a played position where the Control or own-piece limit applies.

**Bribe on card 17 ([#559](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/559)):** the same policy applies to Syndicate's Bribe with Construct or Rally, as 1st Eligible or as 2nd Eligible after the 1st Eligible's Event. Bribe costs 3 Resources and its pieces can change Control or Syndicate's Available Guerrillas, so the policy is judged after both. Before the first paid space, Bribe needs at least 4 Resources with Rally or 8 with Construct, and a legal space left to pay for; **Use Bribe** and a piece are refused where no Bribe with it leaves one. Until a space is paid, **Finish** is refused, Syndicate's outgoing transfers must leave the Operation's cost, and its own-piece management may not remove the last space it can pay for.

Rechecked for Bribe (`EVID-9`). Examined:
- **1st Eligible at 15 Resources** after three Passes, with each Operation: a Troop and the Police cube of Santiago de Cuba are removed before any payment (15 → 12). Finish is then refused, a transfer may give at most 7 (Construct) or 11 (Rally), and the paid Havana space settles the debt (`card_17_bribe::an_early_bribe_owes_a_space_until_one_is_paid`).
- **2nd Eligible after either text of 26July's Event at 15 Resources,** with each Operation: the same Bribe before any payment, then the paid Havana space (`card_17_bribe::bribe_accompanies_either_operation_after_each_event_text`).
- **Challenge set, 1st Eligible after giving Resources away,** at 3 with Rally and at 7 with Construct: the policy refuses Bribe there, which the rules allow, and names the transfer that makes it available; at 4 and at 8 it is accepted and the owed space is paid with the last Resource (`card_17_bribe::an_early_bribe_needs_its_own_cost_and_a_space_s`).
- **Control and Available Guerrillas, by rule fixtures:** where Las Villas's 2 Troops hold the only space Construct can pay for, removing them is refused; where no space can be paid for, removing Directorio's 2 Guerrillas from Havana gives Construct one; with no Casino on the map and no Guerrilla Available, removing one of Syndicate's own gives Rally one (`bribe::tests::an_early_bribe_leaves_construct_its_only_payable_space`, `an_early_bribe_may_create_construct_s_only_payable_space`, `an_early_bribe_may_give_rally_a_guerrilla_to_place`).
- **Own-piece management after an early Bribe,** by rule fixtures for both Operations: closing the Casino that the last payable space needs is refused until the Operation pays (`bribe::tests::after_an_early_bribe_the_casino_the_owed_space_needs_stays_open`).

Early Bribe survives at every examined played position that holds both costs. Not examined: transfer amounts other than those that leave 3, 4, 7 or 8, an early Bribe after an Event below 15 Resources, and a played position where the Control, Guerrilla or own-piece limit applies.

**Decided:** [#346](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/346) specifies only that a committed Profit refuses Finish until Construct has paid for a space. The agent that implemented #346 adopted the commit guard and the transfer and management limits. Spec #343's review-fix agent recorded the recheck. For the Close side (#347), spec #343's orchestrator directed that the guard be judged after the Profit's own effect. The owner approved the extension to Rally on 2026-12-20 ([#556](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/556)), to Muscle on 2026-12-21 ([#558](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/558)) and to Bribe on 2026-12-23 ([#559](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/559)).

### The Twelve with no Guerrilla on the map

**Rules:** R 5.1.3 implements what an Event's text can do. With no Guerrilla on the map, no space has the most, and half of none is none.

**Policy:** 26July may still select the shaded Event of *The Twelve* (card 20). It opens as 26July's Event like any other, so the executing faction's side decisions keep their timing, and it resolves through one decision, **Remove no Guerrillas**, that names no space and returns nothing. Syndicate is then 2nd Eligible. [#301](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/301)

### Transport requires moving 1 to 3 Troops

**Rules:** R 4.2.1 says Government may Transport "up to 3 Troops" from 1 City or Base to any 1 other space. Read literally, "up to 3" could be read to allow moving `0` Troops; COIN community rules rulings (Oerjan Ariander, BGG `#2578005`, `#2758829`, `#3757095`) establish that a Special Activity that does nothing cannot be used to claim Operation + Special Activity (e.g., to open the Event to the 2nd Eligible faction without executing a Special Activity).

**Policy:** Transport commits only when moving `1`, `2`, or `3` Government Troops (bounded by Troops at the chosen origin). **Back to Operation** leaves Transport unused without changing the board or Sequence of Play box.

**Narrowing and scope (`EVID-9`):** Excludes a `0`-Troop Transport commit inside Government's Train, Garrison, Sweep and Assault on card 17. Matches the rules interpretation that a no-op Special Activity cannot open the Event to the 2nd Eligible faction. Rechecked by `transport::tests::origin_legality_requires_city_or_government_base_with_troops_and_no_control_requirement` (confirming only `1..=3` move choices are offered and `0` is refused), `transport::tests::reluctant_and_embargoed_rates_gate_early_transport_and_reserve_outgoing_transfers` and `card_17_transport::early_transport_before_assault_opens_event_and_reserves_cost` (confirming `Back to Operation` leaves Transport unused and a positive 2-Troop commit opens the Event to Syndicate).

**Decided:** specified in the [#553](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/553) Agent Brief after interactive triage grilling on 2026-12-16; no separate owner ruling comment is recorded on `#553`.

### Mid-Sweep Transport does not add new Sweep destinations after commitment

**Rules:** R 4.1 permits Transport immediately before, during or immediately after Sweep. R 3.2.3 resolves all Sweep Troop movement before Activation begins, and Oerjan Ariander (BGG `#1849404`, `#2239116`) notes that Transporting Troops during Sweep's Activation step lets those Troops Activate Guerrillas in another selected Sweep space—and in paper play, an unpaid space can still be paid and selected later for Activation without Sweep movement.

**Policy:** Sweep keeps [#552](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/552)'s two-phase flow: all Sweep destinations are selected and paid together in Phase 1 (`sweep:commit`). Committing Transport during Phase 2 (`Activating` or `Done`) immediately recomputes unresolved Activations across the already-selected Sweep destinations (adding any unresolved selected destination that now has Activation capacity and Underground Guerrillas—re-entering `Activating` from `Done` when needed—and dropping any pending space whose capacity fell to `0`), but does not add new Sweep destinations after `sweep:commit`.

**Narrowing and scope (`EVID-9`):** Affects only a player who wishes to commit Sweep without selecting a space in Phase 1, then Transport Troops into that unselected space and pay to add it as a new Sweep destination afterward. Selecting that space in Phase 1 before `sweep:commit` (even with `0` Troops initially present, since Sweep permits quiet zero-effect destinations) and then Transporting Troops into it during `Activating` or `Done` is fully supported. Rechecked by `card_17_transport::sweep_with_transport_early_and_mid_activating` (covering early Transport before Sweep and mid-Sweep Transport after Havana Activation reopening Oriente), `transport::tests::mid_sweep_activating_drops_depleted_origin_and_activates_destination`, and `transport::tests::sweep_moved_troops_into_city_can_transport_and_reenter_activating_in_another_selected_space` (rule fixture covering post-Sweep-move Transport from Camagüey City to Oriente).

**Decided:** specified in the [#553](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/553) Agent Brief after interactive triage grilling on 2026-12-16; no separate owner ruling comment is recorded on `#553`.

### Air Strike offers no closed Casino as its only target

**Rules:** R 4.2.2 lets Air Strike "remove or close 1 of its Bases" where the targeted faction has no Guerrillas in the space; R 1.4.5 says a closed Casino is unaffected by such effects, so striking it would change nothing. A player in the BoardGameGeek thread "How many airstrikes can the govt use in one turn?" (7 Aug 2019) quotes the Government aid: "Remove any 1 Active Guerrilla or Base (Bases last, including closing a Casino)."

**Policy:** Air Strike offers a Syndicate Casino only while it is open. A space where Syndicate's only possible target is a closed Casino offers no Syndicate target, and a submission naming one is refused without mutation, like any other no-effect Special Activity (compare [Transport requires moving 1 to 3 Troops](#transport-requires-moving-1-to-3-troops)).

**Narrowing and scope (`EVID-9`):** Excludes only a strike whose sole target is a closed Casino in a card-17 Garrison, Sweep or Assault; an open Casino in the same space stays a target. Rechecked by `air_strike::tests::a_base_is_exposed_only_when_its_own_faction_has_no_guerrilla_there` (Camagüey Province with a closed Casino alone offers no target and refuses `casino`) and `air_strike::tests::a_strike_removes_or_closes_one_piece_and_updates_control` (an open Casino closes). Both are in-memory fixtures: no played card-17 position was searched for a closed Casino standing alone, so whether real play reaches the excluded case is unproven.

**Decided:** specified in the [#554](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/554) Agent Brief, and ratified by the owner with the activation terms, which list it ([activation](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/554#issuecomment-7796224646)); there is no ruling comment of its own.

### Air Strike refuses a Cash-holding Guerrilla

**Rules:** R 4.5.2: "If a piece holding Cash is removed, the owner must immediately transfer the Cash marker to another Guerrilla or cube or remove it." Government takes such Cash only by Seizure, a step of Assault's procedure (R 3.2.4); Air Strike (R 4.2.2) has none.

**Policy:** Air Strike may not remove an Active Guerrilla when every Active Guerrilla of that faction in the space holds Cash; the row is listed disabled with its reason and a submission is refused without mutation. A non-holder beside a holder may still be struck. Letting an owner transfer its Cash as another faction removes the holder (R 4.5.2) is not built; [#509](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/509), the refactor before it, waits for the first spec that needs it.

**Narrowing and scope (`EVID-9`):** The refusal applies in play on any card once Profit has placed Cash ([#790](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/790)), and in a save that starts with Cash (#787). On the prepared card 17 no Cash was found on the map wherever the explored graph offers a playable Air Strike. Rechecked by `card_17_air_strike::no_cash_is_on_the_map_wherever_air_strike_is_playable` and `air_strike::tests::a_cash_holding_guerrilla_is_refused_but_a_non_holder_beside_it_is_not`.

**Decided:** specified in the [#554](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/554) Agent Brief, and ratified by the owner with the activation terms, which list it ([activation](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/554#issuecomment-7796224646)); there is no ruling comment of its own.

### Reprisal without a Guerrilla there

**Rules:** R 4.2.3: "Reprisal reduces Opposition and displaces Guerrillas. It may only accompany Garrison, Sweep, or Assault (3.2.2-.4) and occur in 1 Govt-Controlled space (1.7). PROCEDURE: Place a Terror marker in the selected space. Shift Opposition (if any) 1 level toward Neutral. Relocate 1 Guerrilla from there to an adjacent space." The selection condition names only Government Control; the procedure does not say what happens when no Guerrilla is there. Niko, answering Trevor Short's "Government Reprisal Questions" on BoardGameGeek (15 Oct): "A guerilla is not listed as a requirement for selecting the space, so it isn't one. But if one is there you must relocate it. Generally, do as much as you can and skip the rest." Niko is not a developer.

**Policy:** Reprisal may select any Government-Controlled Province or City, with or without Guerrillas. Where none is there it places the marker and shifts, and relocates nothing (`reprisal:here:<space>`). Where one is there the relocation is mandatory: Reprisal commits only with a Guerrilla moved to an adjacent space, and `reprisal:here:<space>` is refused. Economic Centers are never Controlled (R 1.7), so they never qualify. When all 20 markers are on the map, Reprisal still shifts and relocates and places no marker: Oerjan Ariander (developer), "Terror vs Rally and March", 28 Jul 2020: "You can still use Terror or Reprisal actions to shift a space even if there is no more Terror marker left to place." The app cites that as a developer clarification, not as this local policy.

**Narrowing and scope (`EVID-9`):** Widens the selection, and narrows nothing the rules allow in a space with Guerrillas. Rechecked by `reprisal::tests::a_space_without_guerrillas_takes_the_marker_and_the_shift_only`, `reprisal::tests::an_empty_marker_supply_still_shifts_and_relocates` and `card_17_reprisal::sweep_into_sierra_maestra_and_reprisal_without_a_guerrilla`.

**Decided:** specified in the [#555](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/555) Agent Brief.

### The shuffled deck of this build

**Rules:** Deck Preparation shuffles all 48 Event cards and puts one Propaganda card into each of four piles, for 52 cards. The game is decided in the Propaganda Rounds: in a Victory Phase in which a faction meets its victory condition (R 6.1), or by R 7.3 after the last Propaganda card's Round (R 2.4.1).

**Policy:** the app's new game (`Start::standard`) plays 43 Events and no Propaganda card. Cards 18 to 22 stay out because their Events still run on code that expects the prepared position's order. When the last card settles, the game ends and names no winner, since no Propaganda Round has checked victory. It offers no choice after that. The table and the seats say so in those words.

**Narrowing and scope (`EVID-9`):** this is an unfinished game and not a reading of the rules. What this build does not play yet, such as an Event or 26July's Attack, is refused in those words. Only the shuffled deck is concerned: the prepared test position's deck holds all 52 cards. Rechecked by `shuffled_deck::*` in the integration tests.

**Decided:** spec [#785](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/785), which the owner accepted, leaves out the Propaganda cards and ends the game without a winner. Its ticket [#789](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/789) leaves out cards 18 to 22, and later tickets of the spec put each of them in. Propaganda Rounds belong to the next spec.

## Adopted by an implementing agent, without a ticket or owner ruling

The agent implementing #347 adopted the first while implementing spec #343; no ticket specifies it and no owner ruling on it is recorded. The app labels it as local policy.

### An empty Profit Close

**Rules:** R 4.5.1: "Alternatively, close any Casinos desired and remove any Syndicate-owned Cash desired and add +3 Resources … for each". Read literally, a Close of nothing is allowed; it changes nothing but uses Profit.

**Policy:** Profit's Close side commits only with at least one open Casino or Syndicate Cash selected. **Leave Profit mode** does nothing as well and keeps Profit unused.

**Narrowing and scope (`EVID-9`):** the excluded occurrence is an empty Close commit during Syndicate's Construct with Profit on card 20. In every position it is dominated: it leaves the map and Resources as leaving Profit mode does, and also spends Profit for the action, so no instance survives in which a player gains by it. Every played Close selects at least one item and survives unchanged: La Habana's Casino closed before Construct in `syndicate_card_20::construct_with_profit_closes_la_habana_for_resources_and_restarts_exactly`. No played route commits an empty Close.

Spec #521 extends it to Syndicate's Construct with Profit on card 17. Rechecked there for [#525](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/525): with the Close side chosen and nothing selected, the commit is not offered as supported, while a Close of La Habana's Casino commits (`card_17_construct::a_1st_eligible_profit_close_before_construct_loses_la_habana_and_needs_a_space`), and so does a Close of all three open Casinos at 0 and 4 Resources (`card_17_construct::profit_before_construct_without_funds_accepts_only_a_close_that_pays_for_a_space`). The excluded empty Close stays dominated on card 17 as on card 20: it changes neither the map nor Resources and spends Profit, so no instance survives in which a player gains by it.

It applies to Syndicate's Rally with Profit on card 17 too ([#556](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/556)). Rechecked there (`EVID-9`): a Close of two Casinos commits (`card_17_syndicate_rally::closing_two_casinos_during_rally_gains_six_and_ends_their_flips`), an empty one is refused (`syndicate_rally::an_empty_close_during_rally_is_refused`), and it is dominated for the same reason. Since [#790](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/790) both hold on every card of the shuffled deck.

**Decided:** the agent implementing [#347](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/347) adopted it; spec #343's final review asked that it be recorded. The owner approved the extension to Rally on 2026-12-20 ([#556](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/556)). No owner ruling on Construct's is recorded.

### Actions that Cash blocks

**Rules:** R 4.5.2 has Cash move with its piece and stay with it when it turns. If the piece is removed, the owner transfers the Cash or removes it, and Attack, Ambush, Assault, Infiltrate and other actions take Cash that is removed (R 3.2.4, 3.3.3, 4.3.1). R 1.4.1 requires removal "to the extent of the executing Faction's ability" once an enemy faction is targeted.

**Policy:** This build does not yet do all of that with every action. An action that would move, turn or remove a piece without dealing with its Cash is refused with that reason before anyone takes it, and names a Cash transfer where one would open it. An Attack that has only Cash holders left to remove may finish without them, which R 1.4.1 does not allow: refusing Finish as well would leave the faction with no way on. A voluntary removal that would leave March only Guerrillas whose Cash no other piece there could take is refused too.

**Narrowing and scope (`EVID-9`):** Reached on any card once Syndicate's Profit has placed Cash, which stays on the map from card to card ([#790](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/790)); cards 18 to 22 run the same check. Attack is played in the prepared test position alone. Rechecked by `any_role::an_action_that_cash_blocks_is_refused_with_that_reason_on_an_unprepared_card`, `recorded_start::an_action_that_cash_blocks_is_refused_with_that_reason`, `an_attack_finishes_where_only_a_cash_holder_is_left` and `a_removal_never_leaves_march_without_a_move`. Not examined: whether players would rather wait for the Cash's owner to transfer it. [#800](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/800) to [#804](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/804) build the rules and end this entry.

**Decided:** the owner's spec [#785](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/785), story 54, asks for the refusal. The agent implementing [#787](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/787) adopted the early Finish and the removal guard.

### Committing a voluntary removal before 26July pays for Attack on Alberto Bayo

**Rules:** The executing player may return its own forces to Available (§1.4.1). Attack selects a space containing a friendly Guerrilla and an enemy piece and costs one Resource (§§3.1, 3.3.3). Ambush requires an Underground 26July Guerrilla in the unresolved Attack space (§4.3.2). See the [printed examples and developer clarifications](research/zero-space-attack.md).

**Policy:** At the card-17 opening, Santiago is the only qualifying space. Before paying, 26July may ask for funding and reconsider. Transfers stand. A voluntary return of a piece commits the Operation under [#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531). To keep that commitment executable, the return requires 26July to hold one Resource and leave a Guerrilla in Santiago. Once a return commits Attack, outgoing transfers must preserve that Resource until payment.

**Narrowing and scope (`EVID-9`):** The protection ends when 26July pays for Santiago. From then on the player may return its last Guerrilla. Ambush requires an Underground Guerrilla at the moment it is chosen. An ordinary roll against zero fails on every face. The separate captured-goods instruction still places an Available Guerrilla on a 1. Recheck the funding and return choices, both sides of payment, and the strength-zero outcome in `persistence::santiago_attack_voluntary_removal_preserves_its_owed_space`.

**Decided:** The implementing agent applied the existing reconsideration and payment commitments to this position in [#543](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/543). The owner supplied the two forum discussions. The strength-zero result is the agent’s reading of §3.3.3.

[#544](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/544) uses the same commitment for Directorio. A prepayment return must leave one legal Attack space. One Resource is reserved after a return commits the Operation. After payment, a voluntary return can leave no Directorio Guerrilla. Ambush then has no qualifying Underground Guerrilla and the ordinary roll uses the resulting strength.
