# Local rule policies

This record lists each [local policy](../GLOSSARY.md) the app applies. The app labels each one as local policy where it explains a choice or refusal (foundation 2, `AUTH-3`).

Each entry gives the rule or case it interprets, the **Policy**, and where it was decided. An entry that narrows what the rules allow also gives **Narrowing and scope**, naming in backticks the tests or runs that recheck it (`EVID-9`), and **Decided**, saying who decided: the owner, a ticket, or the agent that adopted it. An agent's own adoption always gives **Decided**. `scripts/check-rule-policies` checks that every entry gives a **Policy**, that a narrowing names its recheck (and that every cited lowercase `mod::…::test_fn` resolves to a `<file_stem>::[submod::…]<test_fn>` `#[test]` in `src/` or `tests/`) and gives **Decided**, and that an agent's own adoption gives **Decided**. Review judges the rest of the form and whether the fields are accurate. Add a policy here when a change adopts one; README and the [play guide](playing.md) link here rather than restating them.

## Accepted by the owner

The owner's [acceptance of the rules baseline and tactical scenario](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/2#issuecomment-6885871005) names these two as accepted interpretations. The reasoning is in the [tactical handoff](research/tactical-slice-handoff.md), under "Commitment policy proposed for acceptance".

### Owed Terror after an early Kidnap

**Rules:** R 4.1 and 4.3.3 require Kidnap's accompanying Terror and allow flexible timing. They don't say what happens when a player tries to destroy that future obligation.

**Policy:**
- A Kidnap before Santiago's Terror commits 26July to that Terror. Its 1-Resource payment and one Santiago Underground Guerrilla must be guaranteed before rolling. Feasibility is judged without assuming a donation or a favourable die.
- Until Santiago's Terror resolves, spending or transfers cannot consume the reserved Resource, and End Terror is refused.
- While that Terror is owed, only the last Santiago Underground Guerrilla is protected from removal. Unrelated removal remains legal.
- Before any Terror is owed, nothing is protected: removal can defeat strict outnumbering or remove every piece.
- After the Terror resolves, End Terror is always possible, even after every remaining piece is removed or every Resource is given away.
- A transfer already received counts in the balance the guarantee reads; one not yet made is not assumed. The Kidnap roll, not a transfer, commits 26July: before the roll a transfer owes nothing, and 26July may still go back until its first effect, a resolved Terror, the Kidnap roll or a removal ([Going back from Terror](#going-back-from-terror), #531); after the roll Back is closed and the reserve above holds 26July's outgoing transfers.

### Zero-space Operation Only

**Rules:** R 3.1 and 3.3.4 set no minimum number of Terror spaces, whereas R 4.1 requires at least one space for a Special Activity.

**Policy:** End Terror with no resolved space and no Kidnap is an Operation Only, and earns no Pass income.

**Rules consequences, not policy:** as after any Operation Only, Directorio may only Pass or take a Limited Operation, and 26July is Ineligible after the card. The preview warns of all of this.

### Zero-space Government Assault on card 18

**Rules:** R 3.1 and 3.2.4 allow selection of any spaces and require payment for each selected space. They state no explicit minimum. R 2.3.3 gives Government income for Pass.

**Policy:** In this continuation Government may open Assault and deliberately finish without selecting a space, even with fewer Resources than the space cost. Finish records Operation Only, earns no Pass income, and preserves any side decisions already committed. Each selected space still requires its full payment. The owner accepted this interpretation for card 18. [Owner ruling on #127](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/127#issuecomment-7080815790)

Syndicate becomes 2nd Eligible and may Pass or choose a Limited Operation under R 2.3.4.

Spec [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521) extends the same policy to Government's Assault on card 17 (*Alberto Bayo*): as 1st Eligible, after 26July and Directorio Pass, and as 2nd Eligible after the 1st Eligible's Event; [#524](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/524) applies it. A zero-space Finish as 1st Eligible records Operation Only and makes Syndicate 2nd Eligible with Pass or a Limited Operation. After an Event it records the Operation in the [Operation + Special Activity box](#the-operation--special-activity-box-after-an-event) and settles the card.

A Limited Assault has no zero-space Finish: it is an Operation in just one space (R 2.3.5), so Finish waits for that paid space, and before its first Operation effect Government may go back instead ([Leaving Limited Construct](#leaving-limited-construct-on-card-18), [Partial funding](#partial-funding-for-limited-construct)). The owner's decision of 2026-12-10 ([#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530)) removed the zero-space exit that #521's repair A had adopted for a Limited Assault committed by a transfer: a transfer no longer commits it.

### Zero-space Syndicate Construct on cards 18 and 20

**Rules:** R 3.1 and 3.3.5 allow selection of qualifying spaces and require payment in each selected space. They state no minimum for Operation Only.

**Policy:** After Government Passes, Syndicate may finish Construct with zero payments. It records Operation Only, earns no Pass income, and keeps any side effects already committed. Syndicate becomes Ineligible and Government stays Eligible for card 19 (R 2.3.7). [Spec #215](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/215)

The same applies to Syndicate's Construct without a Special Activity as 2nd Eligible on card 20, after 26July's Event: Finish with zero payments records the Operation in the [Operation + Special Activity box](#the-operation--special-activity-box-after-an-event), earns no Pass income and makes Syndicate Ineligible for card 21. Spec [#343](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/343) applies the existing policy there; [#344](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/344) implements it.

Spec [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521) extends the same policy to Syndicate's Construct (not Limited Construct) on card 17 (*Alberto Bayo*); [#525](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/525) applies it. As 1st Eligible after 26July, Directorio and Government Pass, Finish with zero payments records Operation Only; as 2nd Eligible after the 1st Eligible's Event, it records the Operation in the [Operation + Special Activity box](#the-operation--special-activity-box-after-an-event). Either way it earns no Pass income, makes Syndicate Ineligible and settles the card, since Syndicate acts last there. Once Profit is committed, Finish waits for a paid space ([Profit before Construct](#profit-before-construct-on-card-20)). A Limited Construct has no zero-space Finish.

### Zero-space Directorio Rally on cards 19 and 21

**Rules.** R 3.1 and 3.3.1 charge 1 Resource per selected space and specify no minimum for this Rally. R 2.3.7 makes Directorio Ineligible once it executes the Operation.

**Policy.** The owner approved an extension of the zero-space precedent to Directorio's ordinary Rally without a Special Activity on card 19, and spec [#432](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/432) extends the same policy to Directorio's ordinary Rally on card 21 (*Fangio*). Finish can commit with no paid spaces, costs zero Resources, earns no Pass income, and preserves earlier committed side effects. Paying to recruit zero still costs 1 Resource and uses the selected space. [Owner approval recorded on #285](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/285#issuecomment-7241674058) · [Spec #432](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/432)

Spec #521 extends it to *Alberto Bayo* (card 17) without an owner ruling: see [Zero-space Directorio Rally on Alberto Bayo](#zero-space-directorio-rally-on-alberto-bayo).

### Leaving Limited Construct on card 18

**Rules:** R 2.3.5 requires a Limited Operation to take place in one space. R 3.3.5 requires full payment in every selected space, and R 2.3.7 makes Syndicate Ineligible after it executes Construct.

**Policy:** Before the first Operation effect, Syndicate may choose **Back to the action choice** and reconsider. An Operation effect is a paid space or a change Syndicate makes to its own pieces: a Casino placed, opened, closed or removed. A Resource transfer in either direction is not one: it moves at once, stands, and leaves Syndicate free to go back, keeping what it was given and not getting back what it gave (R 1.5.1).

A request, a decline or an answer of zero commits nothing either. Going back withdraws any pending request. Before payment, Casino management must leave at least one legal plan Syndicate can pay for. Once that management has committed the attempt, Syndicate's outgoing transfers must leave 5 Resources for the space it owes; before it, they are limited only by the balance and the recipient's cap.

After payment, the ordinary transfer limits apply. [Spec #215](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/215) · [Owner's decision, #530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530)

**Narrowing and scope (`EVID-9`):** The policy narrows choices the rules leave unconditioned before a Limited Operation's one payment: Syndicate's Casino management, which must leave a legal plan it can pay for, and its outgoing transfers once that management has committed the Limited Construct (5 kept); on card 17, Government's removal of its own pieces, which waits until it holds 2 Resources, and its outgoing transfers once a removal has committed the Limited Assault (2 kept). Each would otherwise leave a committed Limited Operation that cannot finish. A transfer alone narrows nothing (#530).

Rechecked by `raul::raul_limited_construct_partial_funding_management_transfers_and_settlement` (management, then the reserve of 5 on an outgoing transfer, on card 22), `raul::tests::syndicate_limited_construct_funding_cap_and_last_legal_space_fixtures` (management that would leave no payable space, card 22 fixtures) and `card_17_assault::a_limited_assault_goes_back_until_its_first_operation_effect` (a removal closes Back, after which the reserve of 2 applies). Not examined: the management narrowing on cards 17 and 18 in a played position, and Government's refused removal below 2 Resources.

**Decided:** spec [#215](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/215) adopted the policy for card 18, and specs #477 and #521 extended it as below. The owner decided on 2026-12-10 that a transfer commits no Limited Operation ([#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530)); no owner ruling on the narrowings is recorded.

Spec [#477](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/477) extends the same local policy to Syndicate's 2nd Eligible Limited Construct on card 22 (*Raúl*); [#479](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/479) and [#480](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/480) apply it there (including Back withdrawal, decline and zero replies, outgoing transfer limits, and Casino management before and after payment).

Spec [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521) extends the same local policy to Syndicate's Limited Construct on card 17 (*Alberto Bayo*), as 2nd Eligible after any 1st Eligible Operation, with or without a Special Activity, and whoever Passed in between; [#525](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/525) applies it unchanged, with Back, its withdrawal, Casino management and the outgoing transfer reserve of 5 once that management has committed the attempt, as on card 18.

The same spec extends it to Government's Limited Assault on card 17 (*Alberto Bayo*), as 2nd Eligible after the 1st Eligible's Operation, at Assault's cost of 2 Resources per space under Firm US Alliance; [#524](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/524) applies it. Before the first Operation effect (a paid space or a removal), Government may choose **Back to the action choice**, which withdraws any pending request. A Resource transfer in either direction stands and does not commit the Limited Assault (#530). Finish is refused until the one space is paid, so a Limited Assault has no zero-space Finish, and no second space is offered.

Before the first Operation effect, removing Government's own pieces waits until Government holds 2 Resources, since a removal commits the attempt. Once a removal has committed it, Government's outgoing transfers leave it 2 Resources until it pays. Every space has a plan Assault may pay for, the one that removes nothing included (R 3.2.4), so a legal plan remains while 2 Resources do. A Government that cannot pay goes back and may Pass for its Pass Resources (R 2.3.3), keeping any transfer it received.

### Partial funding for Limited Construct

**Rules:** R 1.5.1 lets Resources be given "at any time that the giving or receiving Faction is executing an Operation, Special Activity, or Event", and "the rules do not bind players to agreements". R 3.1: the executing faction "must have enough Resources to pay for the Operation, including in each selected space". R 2.3.5: a Limited Operation "is an Operation in just 1 space". R 2.3.3 gives a faction that Passes its Pass Resources.

**Policy:** A Resource transfer to or from a faction executing a Limited Operation moves as soon as the giver authorizes it, whatever its amount: nothing is held, conditioned or refunded. A transfer commits nothing, so a faction still short of its one space's cost may go back to its action choice and Pass (R 2.3.3) or choose another offered action, keeping what it was given; the giver's Resources are not returned. A Limited Operation that cannot pay for its one space is not executed (R 3.1, 2.3.5). This applies on every card where the build offers a Limited Operation, not only to Limited Construct as the heading says: Limited Construct on cards 17, 18 and 22, Government's Limited Assault on card 17 and Directorio's Limited Rally on card 17. Card 20's Construct is recorded in the Operation + Special Activity box and is not Limited. Operations that are not Limited keep their zero-space policies above.

On 2026-12-10 the owner also decided that Operations that are not Limited follow the same rule ([#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531)): a transfer is not an effect of 26July's Terror ([Going back from Terror](#going-back-from-terror)), of 26July's paid Rally ([26July's zero-space Rally](#26julys-zero-space-rally-on-alberto-bayo-and-raúl)) or of Directorio's paid Rally ([Leaving Directorio's paid Rally](#leaving-directorios-paid-rally-on-cards-17-19-and-21)). Back stays offered after one, and the faction may go back and Pass (R 2.3.3), keeping what it was given. Construct and Assault that are not Limited offer no Back; a transfer commits neither.

**Decided:** the owner, on 2026-12-10, after reading the rules on [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521); [#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530) applies it. It replaces the held conditional authorizations that [spec #215](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/215) adopted for Limited Construct (extended by [#477](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/477) to card 22 and by #521 to card 17), the clause of Leaving Limited Construct that made a nonzero transfer commit the attempt, and the zero-space Limited Assault exit of #521's repair A. The orchestrator's in-session web search of 2026-12-10, [recorded on #521 with its queries](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521#issuecomment-7572751470), found no published ruling on this situation from GMT or on BoardGameGeek.

### Next Propaganda assumes equal piles

**Rules:** Deck Preparation splits the Event cards "into 4 roughly (or, if desired, exactly) equal piles" and shuffles one Propaganda card into each. R 2.2 opens the played cards and the deck's number to inspection, not the order of the deck.

**Policy:** The draw deck's tag says how soon the next Propaganda card can come assuming the deck was prepared with exactly equal piles of 12 Events, as this build's prepared deck was. The n-th Propaganda card then lies in the n-th pile of 13 cards, and the figure follows from the cards played, the Propaganda cards among them and the face-up preview alone. The tag states the assumption. With roughly equal piles the true place can lie outside the figure.

**Decided:** the owner accepted the line "Next Propaganda within the next 8 cards" with this assumption stated when selecting the main view and card tags ([decision record](../art/proposals/main-view-cards/README.md), [#136](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/136)); spec #137 and ticket #144 record it.

### Voluntary Cash transfers

**Rules:** R 4.5.2: "The owner may transfer the Cash to another Guerrilla or cube in the same space at any time (even as the Guerrilla is removed or replaced and including to another Faction's piece)", and "If a piece holding Cash is removed, the owner must immediately transfer the Cash marker to another Guerrilla or cube or remove it." R 1.5.1 limits the timing of Resource transfers only.

**Official reading:** a Cash owner may move its Cash to another Guerrilla or cube in the same space, of any faction, at any time, including during another faction's action. The readings recorded on [#343](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/343) (RulesPal's Cuba Libre FAQ and BGG threads 1041922 and 2253585) agree; no designer ruling or errata was found in them or in the pinned rules.

**Policy:** this build offers a standalone voluntary Cash transfer for inspection only. While any Cash is held on the board, **Transfer Cash** (`cash-transfer`) is listed and refused on Construct's action list and piece management (card 20), at *Fangio*'s opening decision, during Government's execution of either *Fangio* Event text and its voluntary removal (card 21), and at Directorio's card 21 handoff, paid Rally (including removal mode and pending Base-exchange Cash destination steps) and pending Launder decision, citing R 1.5.1, R 4.5.2 and this entry; faction-seat views expose the same refused offer to both the deciding seat and every Cash-owning seat.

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
  - Profit's Cash under Syndicate's Guerrilla in Havana on the split mix: `holder_return::tests::returning_the_played_holder_names_where_its_cash_goes`, `tests/integration/cash_transfer.rs` and native `cash_transfer::native_a_returned_holder_s_cash_moves_where_syndicate_chooses`, each finishing Construct or restarting after the Cash moves.
  - The same on the two-Directorio mix, where both Syndicate Guerrillas stay: `holder_return::tests::syndicate_chooses_whether_the_holder_or_the_other_guerrilla_returns`, `cash_transfer::syndicate_returns_the_holder_while_its_other_guerrilla_stays` and native `cash_transfer::native_syndicate_returns_the_holder_while_its_other_guerrilla_stays`.
  - Profit's Cash under Government's Troops or Directorio's Guerrilla: `profit::tests::cash_under_a_government_cube_or_directorio_guerrilla_is_theirs` (it selects Police too, but commits under Troops), where no Syndicate piece holds Cash and no return involves it.
- **Card 21 played routes (rechecked for #398 / #402 and #432 / #435 / #436):**
  - *Cash carried from card 20 Profit into card 21:*
    - Syndicate-owned Cash in Havana carried onto *Fangio*: `fangio_side::evid9_voluntary_cash_transfer_inspection_visible_to_affected_seats_on_card_21` checks inspection-only `cash-transfer` (`supported: false`, citing R 4.5.2, R 1.5.1 and this policy) for both Government (deciding) and Syndicate (Cash owner) at card 21 opening, during shaded *Fangio* execution, and in Government's removal mode (refused without mutation for both seats).
    - Other card 21 carried-Cash routes: `fangio_advance::construct_with_profit_carries_cash_forward_onto_fangio` and native `card_advance::native_fangio_opens_from_card_20_construct_with_raul_preview` check `cash-transfer` at card 21 opening with carried Syndicate Cash; `fangio_unshaded::unshaded_fangio_shifts_havana_and_hands_play_to_directorio_with_reports_editions_and_reopen` checks `cash-transfer` in Government's choices during unshaded *Fangio* and at Directorio's handoff; `fangio_shaded::mixed_pair_restarts_while_editing_and_after_commit_with_directorio_handoff` checks `cash-transfer` at Directorio's handoff.
    - Government-owned Cash on Havana Troops carried from card 20 Profit: `fangio_side::shaded_fangio_removes_selected_government_cash_holder_and_refuses_obsolete_commit` exercises all three R 4.5.2 destination classes on the played route (Government Police, another faction's piece in Havana, and Cash Available) and refuses the obsolete shaded selection without partial Event effect; `fangio_shaded::tests::removing_selected_cash_holder_during_shaded_fangio_applies_r452_and_refuses_obsolete_commit` and native `fangio_side::native_fangio_side_decisions_and_cash_holder_removal` commit the Government Police transfer (with the native popover also inspecting the Available row) and refuse committing the obsolete shaded selection without partial Event effect.
  - *Newly placed Cash by shaded Fangio held by another faction:* Cash placed with Directorio's Guerrilla (`fangio_shaded::native_fangio_shaded_edits_commits_and_hands_off_to_directorio` and `fangio_side::evid9_voluntary_cash_transfer_inspection_visible_to_affected_seats_on_card_21`), with Government's Troops (`fangio_side::evid9_voluntary_cash_transfer_inspection_visible_to_affected_seats_on_card_21`), and stacked to 2 Cash on Government's Police (`fangio_side::native_fangio_side_decisions_and_cash_holder_removal`), each committing atomically and handing off cleanly.
  - *Directorio's card 21 handoff:* `fangio_side::evid9_voluntary_cash_transfer_inspection_visible_to_affected_seats_on_card_21` checks Directorio (deciding, and on its Directorio-holder branch also Cash owner) and each Cash-owning faction (Syndicate, Government, and Directorio across its two branches) inspecting `cash-transfer` (`supported: false`, citing R 4.5.2, R 1.5.1 and this policy) alongside Directorio's handoff options; native `fangio_side::native_fangio_side_decisions_and_cash_holder_removal` checks Directorio (deciding) and Government (holding 2 stacked Cash) inspecting `cash-transfer` (`supported: false`, citing R 4.5.2, R 1.5.1 and this policy) at handoff.
  - *Directorio's card 21 paid Rally, pending Base-exchange Cash destination choices, and pending R 2.3.6 Launder decision (#435, #436):*
    - `fangio_rally::evid9_voluntary_cash_transfer_recheck_across_card_21_rally_occurrences` rechecks inspection-only `cash-transfer` (`supported: false`, refusal without mutation) for Directorio (deciding) and every affected Cash owner across unshaded open Rally, shaded open Rally, shaded Rally removal mode, shaded Rally after Cash transfers to Syndicate, pending R 2.3.6 Launder after a paid space, pending Base exchange awaiting Cash destination, pending Base exchange ready to commit, after Base exchange transfers Cash to Government Police, and the two-Casino no-Cash challenge position (absent when `cash_available == 4`).
    - Voluntary removal of Directorio's Havana Cash holder in the accepted shaded *Fangio* position (transfer to Syndicate's Guerrilla, stacking on Government's Troop holder, return to Cash Available, and reopen): `fangio_rally::shaded_fangio_rally_voluntary_removal_moves_havana_cash_holder_and_reopens` and native `fangio_rally::native_directorio_rally_cash_removal_and_base_exchange_at_4k`.
    - Played Havana Base exchange with a Cash holder (`PaidRally` → `HolderReturn` → `PaidRally` payment preview, Cancel, atomic commit, DONE items, and reopen): `fangio_rally::played_havana_base_exchange_with_cash_holder_commits_atomically_and_reopens` and native `fangio_rally::native_directorio_rally_cash_removal_and_base_exchange_at_4k`.
    - Pending R 2.3.6 Launder decision (both own + other faction Cash and own-only Cash routes): `fangio_rally::launder_inspection_decline_reopen_seats_and_own_only_route` and native `fangio_rally::native_directorio_rally_launder_inspects_reopens_and_finishes_without_laundering`.
- **Card 21 rule fixtures (labelled separately from played routes):**
  - Stacked Cash (2 Cash on one Government Troop with a second Troop holder in Havana) removed mid-Event during shaded *Fangio*, transferring both Cash markers onto the remaining holder (2 + 1 = 3 Cash) or returning both to Cash Available (1 → 3) while marking the removed holder's pending selection obsolete even after slot shift: `fangio_shaded::tests::stacked_cash_government_holder_removal_preserves_accounting_and_invalidates_shifted_slot`.
  - Directorio Rally flip carrying stacked Cash (2 + 1 = 3 Cash) Underground while preserving ownership, and Base exchange with holder/non-holder mixes, two-holder stacked Cash exchange, Cancel, obsolete holder/destination (including slot shift), and Base/Casino/other-space refusals, each rechecking `cash-transfer` visibility on affected seats: `paid_rally::tests::flip_carries_all_cash_markers_underground_and_preserves_ownership` and `paid_rally::tests::base_exchange_distinguishes_holders_moves_cash_atomically_and_refuses_invalid`.

- **Card 22 played route (#454).** `raul::raul_cash_rally_recruits_four_and_reopens_before_declining_launder`
  and `card_advance::native_raul_cash_rally_reopens_launder_and_hands_off`
  recheck payment, removal and pending Launder with Government and Directorio
  Cash in Havana. They keep the same holders through the Syndicate handoff.
- **Card 22 Syndicate Limited Construct and handoffs played routes (rechecked for #477 / #481).**
  `raul::raul_limited_construct_cash_launder_after_26july_decline_and_zero_space_rally`,
  `raul::raul_evid9_voluntary_cash_transfer_and_holder_return_recheck` and native
  `card_advance::native_raul_limited_construct_pays_reopens_and_settles_at_4k`
  recheck inspection-only `cash-transfer` visibility and non-mutating refusal for
  the deciding seat and every Cash-owning seat across Syndicate's 2nd Eligible
  handoff, Directorio's 2nd Eligible handoff after Syndicate Passes, open Limited
  Construct, piece management, and pending Construct Launder — covering arrival
  after 26July's **Finish without laundering** and after zero-space Rally, with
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
  checks inspection during the pending exchange. `cash::native_raul_own_cash_launder_is_inspection_only`
  checks own Cash after a paid flip. These 26July holders are prepared in memory.
- **Not examined on card 22:** 26July's 1st Eligible opening on *Raúl*,
  Syndicate's 1st Eligible decision after 26July Passes, and Construct's
  funding/transfer modal (Resource transfer offers during Limited Construct; the
  conditional funding examined then was removed by #530); those occurrences remain
  unproven under `EVID-9`.

**Decided:** the owner selected spec #343, which decides this for the build, kept it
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

## Specified in a ticket, without a separate owner ruling

The first three were specified in [#61](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/61), part of #58, and merged in PR #76. #61's labelling criterion names the first two; the withdrawal is specified in its body. The other six come from #451 (26July's zero-space Rally, extended by #522), #284 (leaving Directorio's paid Rally), spec #521 through #523 (Limited Rally, and the zero-space Directorio Rally on *Alberto Bayo*), #346 (Profit before Construct) and #301 (The Twelve with no Guerrilla), each cited in its entry. #346 specifies only part of its policy, and the agent that implemented it adopted the rest, as that entry says; the agent implementing #523 worked out what Limited Rally's policies mean at its cost, as that entry says. The app labels all nine as local policy. No owner ruling on them as rules interpretations is recorded.

### Going back from Terror

**Case:** 26July chooses Terror and wants to reconsider before anything has happened.

**Policy:** 26July may go back from Terror to the action choice until the first real effect. A real effect is a resolved Terror, a Kidnap roll or a removal. A Resource transfer in either direction, a declined or zero request, a Wait, and a cancelled removal or Kidnap are not effects. A transfer moves at once and stays: after going back 26July keeps what it was given, the giver does not get it back, and 26July may then Pass for its Pass Resource (R 2.3.3) or choose another offered action.

**Rules:** R 1.5.1 lets Resources be given "at any time that the giving or receiving Faction is executing an Operation…", and "the rules do not bind players to agreements". R 2.3.3 gives a faction that Passes +1 Resource.

**Decided:** #61 specified going back until the first real effect, with an authorized nonzero transfer among those effects. The owner decided on 2026-12-10 that Operations that are not Limited follow [Partial funding for Limited Construct](#partial-funding-for-limited-construct) too: a transfer commits no Operation ([#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531)).

### Transfers open once Terror is chosen

**Rules:** R 1.5.1 permits Resource transfers only while a faction is executing.

**Policy:** 26July is executing from the moment it chooses Terror until End Terror, so transfers are offered only then. There are none at the action choice and none after Pass.

### A pending Transfer request is withdrawn

**Case:** 26July stops executing while a Transfer request it made is still unanswered.

**Policy:** Going back or ending Terror withdraws a pending Transfer request. 26July may do either while the giver is still deciding.

### 26July’s zero-space Rally on Alberto Bayo and Raúl

[#451](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/451) extends
the zero-space and return-to-choice precedents to 26July’s ordinary paid Rally on
*Raúl* (card 22). [#522](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/522),
under spec #521, extends the same policy to 26July’s Rally as 1st Eligible on
*Alberto Bayo* (card 17).
**Policy.** Before the first paid space or voluntary removal, 26July may
return to its action choice and withdraw a pending request. A Resource transfer
does not close Back: it stays, and after going back 26July keeps what it was
given (R 1.5.1; owner's decision of 2026-12-10,
[#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531), which
removed "nonzero transfer" from the effects that close Back). Finishing with zero
payments records Operation Only and earns no Pass income. Earlier side effects
stand. Paying to recruit zero still costs 1 Resource and uses that space.
The next Eligible faction is 2nd Eligible, with Pass or a Limited Operation under
R 2.3.4–5: Syndicate on *Raúl*, Directorio on *Alberto Bayo*.

### Leaving Directorio’s paid Rally on cards 17, 19 and 21

**Policy:** Before the first paid space or voluntary removal, Directorio may go back to the action choice. This also withdraws its pending request. A Resource transfer in either direction does not close Back: it moves at once and stays, so after going back Directorio keeps what it was given and may Pass for its Pass Resource (R 2.3.3) or choose another offered action, and a giver does not get back what it gave (R 1.5.1). After a committed effect, Directorio can withdraw a later request and continue Rally. The effect stands. [Rally side decisions (#284)](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/284) · [Spec #432](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/432)

**Decided:** #284 specified going back before the first paid space, nonzero transfer or voluntary removal. The owner decided on 2026-12-10 that a transfer commits no Operation: [#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530) applied it to Limited Rally and [#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531) to Directorio's Rally on cards 17, 19 and 21.

Spec #521 extends it, through [#523](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/523), to Directorio's Rally and Limited Rally on *Alberto Bayo* (card 17), where going back returns to Directorio's 1st or 2nd Eligible menu.

### Limited Rally on Alberto Bayo

**Rules:** R 2.3.5 requires a Limited Operation to take place in just 1 space. R 3.3.1 charges 1 Resource for that space. R 1.5.1 lets Directorio give and receive Resources, and R 1.4.1 lets it remove its own pieces, while it executes; the giver decides each amount.

**Policy:** Spec [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521) applies [Leaving Limited Construct](#leaving-limited-construct-on-card-18) and [Partial funding for Limited Construct](#partial-funding-for-limited-construct) to Directorio's Limited Rally as 2nd Eligible after 26July's Operation, at a cost of 1 Resource ([#523](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/523)):
- Before the first Operation effect, a paid space or a removal, Directorio may go back to its 2nd Eligible menu, as under [Leaving Directorio’s paid Rally](#leaving-directorios-paid-rally-on-cards-17-19-and-21). A Resource transfer in either direction is not one: it stands, and Directorio keeps what it was given ([Partial funding](#partial-funding-for-limited-construct), owner's decision of 2026-12-10, [#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530)).
- **Finish Rally** needs the one paid space. After it, no other space is offered, and a second payment is refused.
- Before paying, Directorio may remove its own pieces only while it holds 1 Resource, since a removal commits the attempt; once one has, its outgoing transfers must leave that Resource until it pays. Before that, its transfers keep no reserve. Removing a Guerrilla never takes away a legal space, since it raises Directorio's Available Guerrillas, which a space without a Directorio Base needs to place one. Removing a Base while Directorio has no Available Guerrilla could; no card-17 position was searched for one.
- Any authorization moves at once and commits nothing, as does a request, a decline or an answer of zero ([Partial funding](#partial-funding-for-limited-construct)).

**Narrowing and scope (`EVID-9`):** The policy narrows two of Directorio's choices that the rules leave unconditioned, before its Limited Rally's payment on card 17: removing pieces while it holds no Resource, and, once a removal has committed the Limited Rally, giving away its last Resource. Both would leave a committed Limited Rally that cannot finish. Since #530 a transfer alone narrows nothing: before a removal Directorio may give its last Resource away and go back.

Examined: the worked case after 26July's Rally (`card_17_directorio_rally::limited_rally_in_camaguey_after_m26_rally_settles_at_the_boundary`), Limited Rally after Terror with and without Kidnap (`card_17_directorio_rally::limited_rally_follows_terror_with_or_without_kidnap`), and Directorio at 0 Resources funded by a reduced authorization, then free to give it away or to go back and Pass (`card_17_directorio_rally::limited_rally_funding_back_and_giving_follow_the_limited_construct_policies`). These tests play the payment and the transfers before it; no test plays a removal before the payment followed by a refused transfer; they do not assert that every transfer and removal is open again after the payment. Not examined: positions where no faction can give Directorio a Resource; there Directorio can still go back and Pass.

**Decided:** spec #521 extends the Limited Construct policies to Limited Rally; the agent implementing #523 worked out what they mean at a cost of 1. The owner decided on 2026-12-10 that a transfer commits no Limited Operation ([#530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530)); no owner ruling on the rest is recorded.

### Zero-space Directorio Rally on Alberto Bayo

**Policy:** The [zero-space Directorio Rally](#zero-space-directorio-rally-on-cards-19-and-21) of cards 19 and 21 applies on *Alberto Bayo* (card 17) too: as 1st Eligible after 26July Passes, where it records Operation Only and makes Government 2nd Eligible with Pass or a Limited Operation, and as 2nd Eligible after 26July's Event. Finish commits with no paid space, costs zero Resources and earns no Pass income. A [Limited Rally](#limited-rally-on-alberto-bayo) cannot finish with zero spaces. No owner ruling on the card-17 extension is recorded.

**Decided:** spec [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521), through [#523](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/523).

### Profit before Construct on card 20

**Rules:** R 4.1 allows a Special Activity only with an Operation executed in at least 1 space, at any one time immediately before, during or immediately after it. R 4.5.1 lets Profit accompany Construct, and R 3.3.5 costs Construct 5 Resources per space in a City or Province that Government or Syndicate Controls. While executing, Syndicate may transfer Resources (R 1.5.1) and remove its own pieces, Casinos included (R 1.4.1), and Control changes with that removal (R 1.7).

**Official reading:** The pinned rules let Syndicate use Profit before Construct with no further condition. They do not say what happens when, after an early Profit, Syndicate gives away the Resources or removes the pieces that the space its Construct still needs depends on, so that the Operation can no longer reach the 1 space R 4.1 requires.

**Policy:** Syndicate may commit Profit before its first Construct payment only while a legal space can still be paid after the Profit's own effect: Place Cash changes neither Resources nor Control, while Close's +3 per Casino or Cash (to at most 49) can fund a space, and its closed Casinos can take away the Control a space needs. A commit that leaves no payable space is refused. **Use Profit** and the switch to a side are refused when neither side, or that side, can commit: Place Cash where no space can be paid now, and Close where no selection of its open Casinos and Syndicate Cash leaves a space that can be paid (#347). Until Construct pays for a space after an early Profit:
- **Finish Construct** is refused.
- Syndicate's outgoing Resource transfers must leave 5 Resources, or give nothing when no legal space remains.
- Syndicate's own-piece management (returning pieces, closing Casinos) is refused where it would leave no legal space Syndicate can afford.

The last two match Limited Construct before its payment. Leaving Profit mode before committing changes nothing, and until Profit is committed **Finish Construct** follows [Zero-space Syndicate Construct on cards 18 and 20](#zero-space-syndicate-construct-on-cards-18-and-20).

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
- **2nd Eligible after 26July's shaded Event at 15 Resources:** Construct with Profit is offered (`card_17_construct::after_the_event_syndicate_constructs_in_the_operation_and_special_activity_box`).
- **Challenge set, after Syndicate gave 26July 15 or 11 Resources during the shaded Event (0 or 4 left):** no space can be paid now, so the policy refuses Place Cash before Construct, which the rules allow; Close of the three open Casinos (+9) is accepted, Havana is paid and Finish records Operation with Special Activity (`card_17_construct::profit_before_construct_without_funds_accepts_only_a_close_that_pays_for_a_space`). These are the two examined instances on card 17; they come from a played route, not random play.

Not examined on card 17: other transfer amounts between 1 and 14, the unshaded Event's routes (where Construct with Profit is only offered and finished with Profit unused, `card_17_construct::construct_with_profit_finishes_with_profit_unused_after_the_unshaded_event`), Syndicate giving Resources away during its own 1st Eligible Construct before Profit, Syndicate's own Voluntary removal before Profit, and the transfer and own-piece management narrowings after an early Profit, which no card-17 test plays.

**Decided:** [#346](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/346) specifies only that a committed Profit refuses Finish until Construct has paid for a space. The agent that implemented #346 adopted the commit guard and the transfer and management limits. Spec #343's review-fix agent recorded the recheck. For the Close side (#347), spec #343's orchestrator directed that the guard be judged after the Profit's own effect.

### The Twelve with no Guerrilla on the map

**Rules:** R 5.1.3 implements what an Event's text can do. With no Guerrilla on the map, no space has the most, and half of none is none.

**Policy:** 26July may still select the shaded Event of *The Twelve* (card 20). It opens as 26July's Event like any other, so the executing faction's side decisions keep their timing, and it resolves through one decision, **Remove no Guerrillas**, that names no space and returns nothing. Syndicate is then 2nd Eligible. [#301](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/301)

## Adopted by an implementing agent, without a ticket or owner ruling

The agents implementing #346 and #347 adopted these two while implementing spec #343; no ticket specifies them and no owner ruling on them is recorded. The app labels both as local policy.

### The Operation + Special Activity box after an Event

**Rules:** R 2.3.4 lets the 2nd Eligible faction execute an Operation, "with a Special Activity if desired", after the 1st Eligible faction's Event. R 2.2's record steps place each faction's cylinder "into the Sequence of Play track's appropriate box", and the rules text names no box for this case.

**Policy:** Syndicate's Construct as 2nd Eligible on card 20, after 26July's Event, is recorded in the [Operation + Special Activity](../GLOSSARY.md) box, with or without Profit, including a Construct finished with zero payments. On card 17 (*Alberto Bayo*), an Operation without a Special Activity as 2nd Eligible after the 1st Eligible's Event is recorded in the same box; Government's Assault ([#524](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/524)) and Directorio's Rally ([#523](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/523)), including a Rally finished with zero payments, take it.

Syndicate's Construct after the 1st Eligible's Event is recorded there with or without Profit, as on card 20 ([#525](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/525)). A 1st Eligible Construct on card 17 is not this case: it records Operation with Special Activity once Profit is committed, and Operation Only otherwise (R 2.3.4). The Sequence of Play projection (`Sequence::operation_without_activity`) applies it.

Cards 19 and 21 differ. There Directorio's ordinary Rally as 2nd Eligible after the 1st Eligible's Event records Operation Only, with the box not shown. Those cards keep their existing supported text.

**Decided:** the agent implementing [#346](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/346) adopted it after spec #343's first review. The agent implementing [#443](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/443) extended it to card 17, which spec [#521](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/521)'s table states (its corrections item 7 flags it again for Directorio's Rally) and [#524](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/524) and [#523](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/523) record. No owner ruling on it is recorded.

### An empty Profit Close

**Rules:** R 4.5.1: "Alternatively, close any Casinos desired and remove any Syndicate-owned Cash desired and add +3 Resources … for each". Read literally, a Close of nothing is allowed; it changes nothing but uses Profit.

**Policy:** Profit's Close side commits only with at least one open Casino or Syndicate Cash selected. **Leave Profit mode** does nothing as well and keeps Profit unused.

**Narrowing and scope (`EVID-9`):** the excluded occurrence is an empty Close commit during Syndicate's Construct with Profit on card 20. In every position it is dominated: it leaves the map and Resources as leaving Profit mode does, and also spends Profit for the action, so no instance survives in which a player gains by it. Every played Close selects at least one item and survives unchanged: La Habana's Casino closed before Construct in `syndicate_card_20::construct_with_profit_closes_la_habana_for_resources_and_restarts_exactly` and native `syndicate_card_20::native_construct_with_profit_closes_la_habana_for_resources`. No played route commits an empty Close.

Spec #521 extends it to Syndicate's Construct with Profit on card 17. Rechecked there for [#525](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/525): with the Close side chosen and nothing selected, the commit is not offered as supported, while a Close of La Habana's Casino commits (`card_17_construct::a_1st_eligible_profit_close_before_construct_loses_la_habana_and_needs_a_space`), and so does a Close of all three open Casinos at 0 and 4 Resources (`card_17_construct::profit_before_construct_without_funds_accepts_only_a_close_that_pays_for_a_space`). The excluded empty Close stays dominated on card 17 as on card 20: it changes neither the map nor Resources and spends Profit, so no instance survives in which a player gains by it.

**Decided:** the agent implementing [#347](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/347) adopted it; spec #343's final review asked that it be recorded. No owner ruling on it is recorded.

### Committing a voluntary removal before 26July pays for Attack on Alberto Bayo

**Rules:** The executing player may return its own forces to Available (§1.4.1). Attack selects a space containing a friendly Guerrilla and an enemy piece and costs one Resource (§§3.1, 3.3.3). Ambush requires an Underground 26July Guerrilla in the unresolved Attack space (§4.3.2). See the [printed examples and developer clarifications](research/zero-space-attack.md).

**Policy:** At the card-17 opening, Santiago is the only qualifying space. Before paying, 26July may ask for funding and reconsider. Transfers stand. A voluntary return of a piece commits the Operation under [#531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531). To keep that commitment executable, the return requires 26July to hold one Resource and leave a Guerrilla in Santiago. Once a return commits Attack, outgoing transfers must preserve that Resource until payment.

**Narrowing and scope (`EVID-9`):** The protection ends when 26July pays for Santiago. From then on the player may return its last Guerrilla. Ambush requires an Underground Guerrilla at the moment it is chosen. An ordinary roll against zero fails on every face. The separate captured-goods instruction still places an Available Guerrilla on a 1. Recheck the funding and return choices, both sides of payment, and the strength-zero outcome in `persistence::santiago_attack_voluntary_removal_preserves_its_owed_space`.

**Decided:** The implementing agent applied the existing reconsideration and payment commitments to this position in [#543](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/543). The owner supplied the two forum discussions. The strength-zero result is the agent’s reading of §3.3.3.
