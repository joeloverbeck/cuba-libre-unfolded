# Cuba Libre Unfolded

Terms for the game and its players, following the accepted [mission](docs/foundation/01-mission-and-scope.md), [rules source](docs/foundation/02-rules-and-verification.md), [development playtesting boundary](docs/foundation/03-engineering-and-reuse.md), and [player and proclamation policy](docs/foundation/05-players-and-proclamations.md). Rule terms follow the March 2019 Living Rules pinned by the accepted [rules baseline](docs/research/rules-baseline-and-candidates.md).

## Language

**Faction**:
One of the game's four sides: Government, 26July, Directorio, or Syndicate, each with its own victory objective.
_Avoid_: Team (when referring collectively to factions opposing the human)

**Dual-use Event**:
An Event with an unshaded text and a shaded text. The faction executing the Event chooses one of the two, regardless of its faction identity.
_Avoid_: Two-part Event

**Current card**:
The card being played: the top card of the played pile. An Event card's faction order and Event govern the factions' choices on it; a Propaganda card brings a Propaganda Round instead.
_Avoid_: Active card, card in play

**Preview card**:
The draw deck's top card, turned face up, which is played next. It still belongs to the draw deck and counts in its number.
_Avoid_: Next card (R 2.3.8's name for the step that plays it), upcoming card

**Played pile**:
The face-up pile of cards played so far, with the current card on top. Its contents are open to inspection. A Government Momentum card whose Event is in effect stays beside the board, and Reset places it on the pile.
_Avoid_: Discard pile, card history, played cards (when meaning only the cards beneath the current card)

**Draw deck**:
The cards not yet played, face down except for the preview card on top. Its number of cards is open to inspection.
_Avoid_: Draw pile, stock

**Faction seat**:
The player role responsible for one faction's decisions, held by a human or by one external agent session, which holds no other faction seat.
_Avoid_: Development seat, built-in bot

**Seat brief**:
What an agent session is given to play its faction seat: the information that seat needs to decide, and only the knowledge that seat may have. It is distinct from a briefing, the panel's explanation of an option, and from the brief form of a development seat's reply.
_Avoid_: Faction brief, player brief

**Action report**:
What one faction's action did, as committed facts in fixed words, from one revision of the match to another. An action belongs to the faction whose action it is, a Pass too, even while another faction decides inside it. A faction seat's view lists the match's action reports as its recent results, and an edition prints one.
_Avoid_: Notice (the table's line on one decision), news

**Done result**:
One change of the game state that the action on the table has already committed, such as a space paid for, a Resource change or the box recorded, listed under DONE while that action executes and once it has ended. It is one fact of that action's action report; an earlier action's committed facts, shown while another faction decides, are rule notes.
_Avoid_: Record, record line

**On-commit result**:
One change of the game state that committing the offered choice will make, listed under ON COMMIT before that commit is made, beside any done results of the action under way. An option's preview holds its on-commit results, whole and in order, and its rule notes.
_Avoid_: Preview line, pending result, outcome line

**Rule note**:
A line beside an action's results that explains or cites a rule, gives a limit, a reason or what stays unchanged, or recalls an earlier action, and states no change that the action has committed or the offered commit will make. Rule notes follow the results.
_Avoid_: Informational line, quiet line, rules note

**Edition**:
A newspaper page the app writes, from committed results only, to tell the human what a faction the human does not play has done. It is distinct from a proclamation, which a faction writes, and from the edition of the rules.
_Avoid_: Newspaper report, news page

**Development seat**:
The agent-operated playtesting role for inspecting and exercising the actual application, distinct from playing an assigned faction.
_Avoid_: Faction seat, opponent

**Proclamation**:
A public written communication attributed to its issuing faction, including rhetoric, offers, or nonbinding promises. Its claims are distinct from actual game consequences.
_Avoid_: Private dispatch, authoritative game record

**Victory standing**:
A faction's current position against its victory requirements, including contributing totals, thresholds and any additional conditions.
_Avoid_: Victory margin (when referring to the complete set of requirements)

**Victory margin**:
The faction-specific numerical measure defined by the rules for ranking factions. It is distinct from satisfying every condition for a Propaganda victory check.
_Avoid_: Victory standing, automatic win

**Operation**:
A faction action such as Terror, resolved through the choices and effects allowed for that action. Completing an Operation does not necessarily complete the current Event card.
_Avoid_: Turn, complete card (when referring only to an Operation), full Operation, Full Terror

**Limited Operation**:
An Operation with no Special Activity that selects a single space; a Garrison, Sweep or March may still draw pieces from several spaces into its one destination. It counts as an Operation.
_Avoid_: Partial Operation, cheap Operation

**Operation in progress**:
The Operation whose faction has begun it and not yet finished it. At most one other Operation, of the same faction, waits for it (R 2.3.6).
_Avoid_: current action

**Operation Only**:
The record that the 1st Eligible faction executed an Operation without a Special Activity, which limits the 2nd Eligible faction to Pass or a Limited Operation.
_Avoid_: Plain Operation

**Operation + Special Activity**:
The Sequence of Play box, and the record in it, for a 1st Eligible faction's Operation with a Special Activity, the rules' "Op & Special Activity" (R 2.3.4). It also allows the 2nd Eligible faction the Event. A 2nd Eligible Operation that follows the 1st Eligible faction's Event has its own box, Operation after the Event.
_Avoid_: Operation and Special Activity box, Operation with Special Activity (as the box's name)

**Limited Operation or Event**:
The Sequence of Play box, and the record in it, for whatever a 2nd Eligible faction executes after the 1st Eligible faction's Operation with a Special Activity: a Limited Operation, or the Event (R 2.3.4). It is the printed board's "2nd Faction LimOp or Event" box. A Limited Operation after an Operation without a Special Activity goes in the Limited Operation box.
_Avoid_: Limited Operation, Event (as this box's name)

**Operation after the Event**:
The Sequence of Play box, and the record in it, for a 2nd Eligible faction's Operation that follows the 1st Eligible faction's Event, with or without a Special Activity. It is the printed board's "2nd Faction Op, May add Special Activity" box.
_Avoid_: Operation + Special Activity, Operation Only (for this case)

**Eligible faction**:
A faction that started the current card in the Eligible box. In the card's faction order the leftmost is the 1st Eligible and the next is the 2nd Eligible; when one Passes, the next Eligible faction takes its place.
_Avoid_: Active faction, current player

**Pass**:
An Eligible faction's choice not to act on the card, gaining +1 Resource (+3 for the Government) and remaining Eligible.
_Avoid_: Skip, end turn, zero-space Operation

**Underground Guerrilla**:
A Guerrilla in its concealed state. Terror requires one in each selected space.
_Avoid_: Hidden Guerrilla, inactive Guerrilla

**Active Guerrilla**:
A Guerrilla in its exposed state. It still counts for Control and for outnumbering Police.
_Avoid_: Revealed Guerrilla, used Guerrilla

**Exposed piece**:
What Air Strike may target in a Province or Economic Center: an Active Guerrilla, or a Base or open Casino of a faction with no Guerrilla, Active or Underground, in that space (R 4.2.2; Oerjan Ariander, BGG, 13 Jul 2017 and 24 Aug 2019).
_Avoid_: Visible piece, revealed Base

**Activate**:
To flip an Underground Guerrilla to Active; unless the text specifies an Underground Guerrilla, an already Active one also counts and stays Active. It concerns a piece, never Resources.
_Avoid_: Spend, use (when meaning flipping a Guerrilla)

**Executing faction**:
The faction currently carrying out an Operation, Special Activity or Event. Passing is not executing. Two factions execute while one makes a free Operation that the other's Event grants it.
_Avoid_: Active player, current turn (when meaning execution)

**Resource transfer**:
A voluntary movement of Resources from a giver to a recipient, decided by the giver, permitted only while the giver or the recipient is an executing faction. Movements the rules require, such as Kidnap proceeds, are not Resource transfers.
_Avoid_: Donation, gift, payment

**Transfer request**:
One faction's nonbinding ask that another give it Resources. It moves nothing; only the giver's authorization makes a Resource transfer.
_Avoid_: Petition, demand, pending transfer

**Cash request**:
The acting faction's nonbinding ask that another faction spend one of its Cash markers for the acting faction's Launder. The asked faction agrees by choosing the marker, or declines.
_Avoid_: Offer, loan, Transfer request

**Available Forces**:
A faction's pieces not on the map, counted by kind: Troops, Police, Guerrillas, and Bases or Casinos. A piece is placed or replaced only from them, and a removed piece returns to them. A closed Casino is on the map, not Available.
_Avoid_: Supply, reserve, pool

**Voluntary removal**:
The executing faction's return of its own on-map pieces, Casinos included, to Available Forces during its Operation, Special Activity or Event. The rules set no count limit, and the Syndicate may instead close a Casino.
_Avoid_: Retreat, casualty, elimination

**Special Activity**:
A faction-specific activity that may accompany an eligible Operation, subject to its own timing and location restrictions. Kidnap is a 26July Special Activity that accompanies Terror, in a space that was or will be selected for that Terror.
_Avoid_: Separate turn, mandatory continuation

**Cash Ransom**:
The 1 Cash marker that Kidnap takes, to a 26July Guerrilla in the space, in place of a roll for Resources where its target holds Cash there. The target is not asked (R 4.3.3).
_Avoid_: Kidnap roll, Cash transfer

**Resources**:
A faction's tracked spendable amount, used to pay costs such as Terror and transferable when the rules permit.
_Avoid_: Cash

**Cash**:
A marker carried by a cube or Guerrilla, with specific transfer and use rules. Possessing Cash is distinct from having Resources available to pay a cost. The faction of the piece holding it owns it (R 4.5.2); four markers exist, and those on no piece are Cash Available.
_Avoid_: Resources, spendable balance, supply (for Cash Available)

**Cash transfer**:
The owner's voluntary move of its Cash to another Guerrilla or cube in the same space, of any faction, whose faction then owns it (R 4.5.2). It moves no Resources and no piece.
_Avoid_: Resource transfer, giving Cash away, laundering

**Launder**:
Removing one Cash marker, during or right after an Operation that a 1st or 2nd Eligible faction pays Resources for, to give that faction one additional, free Limited Operation of any type except Construct (R 2.3.6). The marker is the acting faction's own or one that another faction agrees to spend. An Operation with a Special Activity allows none, a free Operation earns none, and a faction benefits from at most one on each card.
_Avoid_: Cash transfer, Profit, free Operation (for the act of removing the Cash)

**Cash question**:
What an action that removes a piece holding Cash asks before the piece leaves: the piece's owner, for each marker, to transfer it to another Guerrilla or cube in the space or let it go (R 4.5.2); then the acting faction, where to place what was let go, if its rules let it take Cash. It takes it as Seizure in Assault (R 3.2.4), Captured Goods in Attack (R 3.3.3), Commandeer in Infiltrate and Assassinate (R 4.3.1, 4.4.3), and Contraband in Bribe (R 4.5.4).
_Avoid_: Cash transfer (for an answer to it), looting

**Cash holder**:
The cube or Guerrilla holding a Cash marker. Holders of one faction, kind and face in a space are told apart by their order: "holder 1", "holder 2" in seat ids, while player-facing text names the first plainly and a later one by its ordinal ("the 2nd Guerrilla holding Cash", "the 2nd Underground holder's Cash"). In the rows of Profit's Close side and the words of its +3 tags, each face's first is named by its face where Syndicate's Underground and Active Guerrillas in the space both hold Cash ("the Underground holder's Cash", "the Active holder's Cash"). Returning a holder moves its Cash to another Guerrilla or cube in the space, or to Available (R 4.5.2). Reprisal's relocation and Bribe's pieces instead name a holder by the Cash it holds (`cash:<n>`), since taking either of two that hold equal Cash leaves the same position. The rows of Terror, Ambush, Garrison, Sweep, Transport, Muscle, Bribe, March, Infiltrate, Assault, Garrison's free Assault and Air Strike, where a player picks which Guerrillas or cubes turn, move or are removed, tell them apart by amount ("holding 2 Cash", "no Cash"), whatever their seat ids name. So do the Base exchanges of the free Rally ("2 Cash, no Cash"), and the destination rows of a Cash question ("Government Troop (1 Cash)", "Syndicate Underground (1 Cash)"), and the rows of *The Twelve* ("1 Underground, 2 Cash"). A Cash transfer's text tells holders apart by amount too, the giver by the Cash that moves ("Transfer 2 Cash in Havana from Government Police", or "Transfer 1 of 2 Cash in Havana from Government Police" for a partial transfer) and a receiver by what it holds ("Government Police · holding 2 Cash"), though its seat id keeps the order. The enemy pieces that Attack, Ambush and Assassinate list in the decision panel are drawn with their Cash and named by it ("Government Police · holding 1 Cash"), and the commit says it shortly ("Remove Government Police · 1 Cash").
_Avoid_: carrier, Cash piece

**Profit mode**:
The state of Syndicate's Rally, March or Construct while Syndicate chooses Profit on the map: the Operation pauses, and resumes once Profit commits or Syndicate leaves the mode with nothing done. Profit takes one of two sides (R 4.5.1): **Place Cash**, one Cash under a chosen holder in each of 1 or 2 spaces with an open Casino, or **Close**, closing chosen open Casinos and removing chosen Syndicate Cash for +3 Resources each, to at most 49.
_Avoid_: Profit screen, Profit dialog

**Muscle mode**:
The state of Syndicate's Rally, March or Construct while Syndicate chooses Muscle on the map: the Operation pauses, and resumes once Muscle commits or Syndicate leaves the mode with nothing done. Syndicate chooses one destination, then 1 or 2 Government cubes from one or two other spaces: Police to a City with an open Casino, or Troops to a Province with an open Casino or to an economic center (R 4.5.3).
_Avoid_: Muscle screen, Muscle dialog

**Bribe mode**:
The state of Syndicate's Rally, March, Terror or Construct while Syndicate chooses Bribe on the map: the Operation pauses, and resumes once Bribe commits or Syndicate leaves the mode with nothing done. In one space, for 3 Resources, Syndicate chooses up to 2 cubes to remove, up to 2 Guerrillas to remove or flip, or another faction's Base to remove (R 4.5.4).
_Avoid_: Bribe screen, Bribe dialog

**+3 tag**:
The button that the Close side of Profit mode draws on the map for each open Casino and each Syndicate Cash; selecting it toggles that item in the selection. A space's +3 tags stand together in its **tray**, which names the space. A tag shows its piece, and its words ("Casino +3", "Active holder's Cash +3") under the pointer or the keyboard focus.
_Avoid_: Profit button, Close marker

**Aid**:
Foreign assistance: a single level from 0 to 49 that adds to the Government's Resources in Propaganda Round earnings and when an Event says so. Aid itself is not Resources and cannot pay a cost.
_Avoid_: Government Resources, US Alliance

**US Alliance**:
The United States' stance toward the Government, at one of three ordered levels: Firm, Reluctant or Embargoed. A worse level makes the Government's COIN Operations cost more and, at Embargoed, forbids Air Strike.
_Avoid_: Aid, Alliance (on its own)

**Terror marker**:
A marker in a City or Province that hinders later efforts to build Support or Opposition there; Civic Action or Agitation must remove the space's Terror markers before shifting it. Placed by the Terror Operation and by Government Reprisal. Several may occupy one space, and all are removed at Reset.
_Avoid_: Terror (when meaning the marker rather than the Operation), Sabotage marker

**Sabotage marker**:
A marker on an economic center that blocks the Government's earnings from it. Placed by Terror in an economic center or during Government Earnings; at most one may occupy an economic center, and all are removed at Reset. It comes from the marker supply, as a Terror marker does.
_Avoid_: Terror marker

**Marker supply**:
The Terror and Sabotage markers not on the map, out of the 20 the two kinds share. A marker is placed only from it: with all 20 on the map, Terror places none (R 3.3.4). Civic Action, Agitation and Reset return markers to it.
_Avoid_: Terror limit, marker pool, tokens, uses

**Local policy**:
An interpretation this project applies where the rules are silent, or do not define how software should handle a case. It is not a publisher ruling, and is owner-accepted only where that acceptance is recorded.
_Avoid_: House rule, local ruling

**Save**:
The record of one match on disk, from which the match resumes.
_Avoid_: Savegame, save state

**Disposable save**:
A save written by a build of another commit, which no build promises to open. A save the same build wrote is not disposable.
_Avoid_: Legacy save, older save

**Exact-replay admission**:
Opening a save by replaying its decisions from its recorded start through the rules, and requiring the result to equal the saved position. It converts nothing: a save of another format is refused, never migrated.
_Avoid_: Replay check, replay validation

**Recorded start**:
The position and deck that a match began from, written in its save as the table stood when a card opened, before any faction had acted on it. A start that breaks the game's rules is refused before replay.
_Avoid_: Snapshot, checkpoint, scenario

**Standard start**:
The recorded start of the printed Standard Deployment with a deck shuffled from the match's seed.
_Avoid_: New game, default setup

**Played route**:
A sequence of decisions submitted through the rules from the app's opening position or a recorded start, by which a test reaches a position through legal play. A rule fixture differs: it edits a position in memory for a case no played route sets up.
_Avoid_: Script, golden path

**Layout**:
The arrangement of interface areas on a screen or written document: which areas exist, where they sit, their sizes, grouping and spacing, and how they adapt to the display.
_Avoid_: Graphic, mockup (when referring to the selected arrangement rather than a proposal)

**Graphic**:
A single drawn visual element, such as an icon, marker, region outline, frame or ornament, that a layout places.
_Avoid_: Layout, asset (when referring only to drawn elements)

**Reference pixels**:
The unit in which interface sizes are authored, and in which an interface area's distance from the window edge or centre it is anchored to is kept. One reference pixel is the smaller of the window's width divided by 1920 and its height divided by 1280; on the owner's display it is 1.6875 pixels.
_Avoid_: Reference units, design pixels

**Owner's display**:
The physical monitor on which the owner plays and judges layouts, measured in its own pixels and real size.
_Avoid_: Owner's screen, owner's monitor
