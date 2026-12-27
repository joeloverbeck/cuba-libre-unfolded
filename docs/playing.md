# Playing this build

What you can do in the current build and how to operate it. [README](../README.md) says how to build and launch it. It names a rule effect only where you need it to operate the build; the in-game briefings and the [rules baseline](research/rules-baseline-and-candidates.md) are the rules authority. It does not describe the visuals: each selected design's spec in [`art/atlas/`](../art/atlas/) covers those. Rule interpretations this project made are in [local-rule-policies.md](local-rule-policies.md). An agent driving the build reads [the seat reference](agents/seat.md) instead.

## What the task covers

The app opens on the prepared scenario below. A second game is under construction: the [shuffled deck](#the-shuffled-deck), which only a prepared save opens so far.

The native task begins with 26July's decision as 1st Eligible on card 17, *Alberto Bayo*. In faction order, the card shows 26July, Directorio, Government and Syndicate. [First task (#8)](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/8) · [Directorio continuation (#117)](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/117)

- **Playable:** Pass in card order (26July, Directorio, Government and Syndicate, as 1st or 2nd Eligible), both Event texts of *Alberto Bayo* (unshaded and shaded) wherever a faction earns the Event (1st Eligible or 2nd Eligible after Kidnap, Ambush or Infiltrate), 26July's Attack with optional Ambush and Terror with optional Kidnap in Santiago, 26July's paid Rally and March with optional [Infiltrate](#infiltrate-with-rally-or-march), Directorio's [Attack](#directorios-attack-on-alberto-bayo) and [paid Rally](#directorios-rally-on-alberto-bayo) in every role card 17 gives them, [Terror](#directorios-terror-on-alberto-bayo), with optional [Subvert](#subvert-with-directorios-rally-or-march) in Rally or March,
  Government's [Train](#governments-train-on-alberto-bayo), [Garrison](#governments-garrison-on-alberto-bayo), [Sweep](#governments-sweep-on-alberto-bayo) and [Assault](#governments-assault-on-alberto-bayo) with optional [Transport](#transport-with-governments-operations) or, with Garrison, Sweep and Assault, [Air Strike](#air-strike-with-governments-operations) or [Reprisal](#reprisal-with-governments-operations), and Syndicate's [Construct](#syndicates-construct-on-alberto-bayo) and [Rally](#syndicates-rally-on-alberto-bayo), each with or without Profit, [Muscle](#syndicates-muscle-on-alberto-bayo) or [Bribe](#syndicates-bribe-on-alberto-bayo), in each role they can take, Resource transfers and voluntary piece removal (including Syndicate Casino management when Syndicate executes).
- **At 26July's opening decision**, Pass, both Event texts of *Alberto Bayo* (unshaded and shaded), Terror, Attack, Rally and [March](#march-on-alberto-bayo) are playable. Choose Infiltrate from within Rally or March. Its opening rows explain the accompanying Operations.
- **Attack in Santiago.** Choose Attack, request 1 Resource, then select Santiago on the map and pay. In the prepared position, ordinary Attack Activates both Guerrillas and succeeds on a 1 or 2. Ambush Activates one and succeeds without rolling. On either success, remove two Government cubes. Choose both Troops or one Troop and one Police. After the removals, a roll of 1 or an Ambush places one Available Guerrilla Underground in Santiago.
  Finish Attack to give Directorio its choice. A failed roll still executes the paid Operation. If funding is refused, you can reconsider before your first Operation effect. The [voluntary-removal policy](local-rule-policies.md#committing-a-voluntary-removal-before-26july-pays-for-attack-on-alberto-bayo) explains which choices change when you pay.
- **Passes and handoffs:** each Passing faction gains its own Pass income (+3 Resources for Government, +1 for others, capped at 49; R 1.8, 2.3.3), stays Eligible and hands the same role (1st or 2nd Eligible) to the next Eligible faction in card order.
- **Event texts and 2nd Eligible menus:** after a 1st Eligible Event (unshaded or shaded, when another Eligible faction remains), the next Eligible receives Pass and its Operations/Special Activities, with no second Event offered (R 2.3.4): each faction can execute any of its playable Operations listed under **Playable** above, while Syndicate's March and Terror are [refused in every role](#syndicates-march-and-terror-on-alberto-bayo).
  After 26July uses Ambush or Kidnap, Directorio can execute either text of *Alberto Bayo*, take any playable Limited Operation listed above, or Pass to Government and then Syndicate (each of whom can execute either text of *Alberto Bayo*, Pass, or play its Limited Operations listed above).
  After 26July's ordinary Attack, Terror without Kidnap, Rally or March (Operation Only), Directorio, Government, and Syndicate as 2nd Eligible can Pass or play their Limited Operations listed above, with no Event offered.
- **Shaded restriction and settlement:** shaded keeps 26July Ineligible through Pact of Caracas even if 26July Passed earlier. When card 17 settles, it shows all four Eligibility reasons and offers [Advance to Pact of Caracas](#advancing-to-pact-of-caracas) from any ending.

## The shuffled deck

A game from the printed Standard Deployment, with a deck that its seed shuffles ([#789](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/789)). To open one, write the save first and then launch on it, with `<N>` a seed of your choice:

```sh
cargo run --locked --bin cuba-tools -- replay-save /absolute/path/to/shuffled.json --standard --seed <N>
scripts/play --save /absolute/path/to/shuffled.json
```

- **The deck** holds 43 Events: neither the four Propaganda cards nor cards 18 to 22 are in it yet ([local policy](local-rule-policies.md#the-shuffled-deck-of-this-build)).
- **On every card but *Alberto Bayo*,** each Eligible faction can Pass. The Event, the Operations and the Special Activities are listed for inspection only, and each says that this build does not play it there yet. The Event's own text is on the card's picture: hover the card to read it.
- **On *Alberto Bayo* (card 17),** wherever it turns up, every choice listed under **Playable** above is open. Those sections name spaces of the prepared position; in this game most legal spaces follow from the position you have reached. Three Operations still offer fixed ones: 26July's Attack in Santiago, its Terror in Santiago and Oriente, and Directorio's Attack in Havana and Camagüey Province.
- **After the last card** the draw deck is empty and no card lies in the preview's place. Once that card settles, the panel says that the game has ended. It names no winner, since the Propaganda rounds that decide one are not built.

## Reading the table

- **Map:** the map fills the window, and every panel lies over it ([MAIN-VIEW.md](../art/atlas/MAIN-VIEW.md)). **Home** shows all thirteen spaces clear of every panel.
- **Spaces:** hover a space, its pieces or a count for a tag that names what kind of space it is: a City, a Province with its terrain (Forest, Grassland or Mountain), or an Economic center. A city's or province's tag adds its Control, political opinion and population contribution ([STATUS.md](../art/atlas/STATUS.md)). While Terror, Rally or Assault offers spaces, the tag ends with a line saying why the space is in its state: what would open it, why nothing can act there, that Terror is owed there, or what the space already paid. Clicking a space does nothing except while Terror, Rally or Assault offers spaces.
- **Victory standings:** the four emblems at the top show official victory margins. Hover one for its calculation, contributions and conditions ([VICTORY.md](../art/atlas/VICTORY.md)). While a space or piece popover is open the popover wins: hovering a score opens no tooltip until the popover closes. Zero is the threshold, and a positive Government margin still requires every City at Active Support. No Propaganda victory check runs in this build.
- **Top display:** Aid and the US Alliance at top left; each faction's Resources and the Cash supply at top right. Hover any of them for what it does and what it costs ([TOP.md](../art/atlas/TOP.md)).
- **Marker supply:** in the top band between the US Alliance track and the standings, the number of Terror and Sabotage markers available, of 20 (R 3.3.4). Each Terror places one, so the number falls by one; a hovered or pinned preview leaves it as it is ([TOP.md](../art/atlas/TOP.md#the-marker-supply) shows how it is drawn, at 0 too). It is the one place the count is shown. Hover it, or focus it with Tab, for its tag: the Terror and the Sabotage markers on the map and the number available of 20, that Terror places no marker when all 20 are on the map, and that Civic Action, Agitation and the Reset Phase return markers. It closes when the pointer or focus leaves.
- **Available Forces:** the ledger left of the Resources ledger gives, on each faction's row, the pieces it can still place (R 1.4.1): Troops, Police and Bases for the Government, Guerrillas and Bases for 26July and Directorio, Guerrillas and Casinos for the Syndicate, each kind drawn as its piece with its count. A kind with none left keeps its piece, dimmed, beside "0". The counts are the committed match's: a hovered or pinned preview leaves them as they are ([AVAILABLE.md](../art/atlas/AVAILABLE.md)). Hover a faction's row, or focus it with Tab, for its tag: each kind as "3 of 15 · 12 on the map" (Available, of the faction's pieces of that kind, and how many are on the map, a closed Casino included), then the rule that pieces are placed only from Available Forces and that a faction executing may return its own pieces. It opens left of both ledgers and closes when the pointer or focus leaves.
- **Sequence of Play.** The panel at the left, over the sea west of the island, shows the card's printed faction order, starting Eligibility and live `1st` / `2nd` role ribbons above, and a chronological record of completed actions below. Hover a completed row or reach it with **Tab** to see its full Sequence of Play category and what it allowed the next faction to do. When the card settles, the upper roster names the preview card and spells out Eligible or Ineligible for each faction (R 2.3.7), while the completed action record stays visible until you advance. [Eligibility layout](../art/atlas/ELIGIBILITY.md)
- **Cards:** the two piles at the bottom left are the played pile, with the current card face up on top, and the draw deck, with the preview card face up on top (R 2.2). Each pile is as thick as its cards, and the disc on it gives their number: the played pile's counts the current card and the draw deck's the preview, so at rest the two make the whole deck (52 in the prepared scenario, 43 in the [shuffled deck](#the-shuffled-deck)); a played card crossing between them is in neither. The pips beside them show how many of the four Propaganda cards have been played; the prepared scenario ends at the fourth. The piles stay in place while the map moves ([main view](../art/atlas/MAIN-VIEW.md#the-card-piles)).
- **Card tags:** hover the current or the preview card on its pile, or focus it with Tab, for its tag: the face at reading size, its number and title, whether it is the current card or the preview, the faction order, the kind of Event, where the Event stands, any lasting Capability or Momentum, and the rule references ([CARD-TAG.md](../art/atlas/CARD-TAG.md)). Click the card (or press Enter on it) to keep the tag open; Escape closes it.
- **Piles:** hover a pile (its count disc, its side or its caption), or focus it with Tab, for the pile's tag ([PILE-TAGS.md](../art/atlas/PILE-TAGS.md)). The played pile's tag lists every card played, most recent first, by number and title, with the current card marked and the Propaganda cards in bold, and counts the Propaganda cards played; a long list runs into columns. The draw deck's tag gives its count with the preview, the cards face down, the Propaganda cards left and how soon the next can come. That last figure assumes the deck was prepared with exactly equal piles of 12 Events ([local rule policies](local-rule-policies.md#next-propaganda-assumes-equal-piles)). In the shuffled deck the tag says instead that no Propaganda card is in it. The order of the face-down cards is never shown.
- **Faction names:** running text, such as a briefing or a refusal on the notice slip, names factions by their emblems ([VICTORY.md, "Inline text emblems"](../art/atlas/VICTORY.md#inline-text-emblems)).

## Choosing an action

Hover an option, or focus it with Tab, to open its briefing beside the panel: what it does, why a faction takes it, its cost, what Directorio may do next and the rule reference ([CHOICE.md](../art/atlas/CHOICE.md)). Click an option (or press Enter on it) to pin its briefing. The button at the panel's foot commits only the pinned option.

- **Pass** gives 26July +1 Resource and keeps it Eligible; Directorio becomes 1st Eligible (R 2.3.3), and Directorio, Government and Syndicate may each Pass in turn.
- **Terror** makes 26July the executing faction until End Terror. You can go back to the action choice until the first real effect: a resolved Terror, a Kidnap roll or a removal. A Resource transfer is not one; it stays when you go back, and you may then Pass for +1 or take the Event ([local policy](local-rule-policies.md#going-back-from-terror)).
- **Rally** makes 26July the executing faction until **Finish Rally** ([Rally at the opening](#rally-at-the-opening)).

## Rally at the opening

**Rally** opens 26July's paid Rally, as on *Raúl*: choose a Neutral or Opposition City or Province on the map, and its popover shows the 1-Resource payment and the pieces before you commit. Spaces at Support and Economic centers are excluded, each with its reason in the space's tag. 26July starts with 0 Resources, so every space first says it needs 1 26July Resource: use **Resource transfer** to ask another faction, which authorizes any amount up to its limit, declines or waits. Sierra Maestra, with 26July's Base and Population 1, can take up to four Guerrillas. Each space can be paid once. Transfers and **Remove own pieces** update the spaces and their procedures.

Before the first paid space or removal, **Back to the action choice** returns to the opening and withdraws a pending request; a Resource transfer does not close it and stays ([local policy](local-rule-policies.md#leaving-26julys-paid-rally-on-alberto-bayo-and-raúl)).

**Finish Rally** needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)); it earns no Pass income. Directorio becomes 2nd Eligible with Pass or a Limited Operation. Using Infiltrate also opens the Event (R 2.3.4). Government and then Syndicate follow if Directorio Passes. When no Eligible faction remains, the card settles once with 26July Ineligible for *Pact of Caracas*, ready to [advance](#advancing-to-pact-of-caracas).

## March on Alberto Bayo

Choose **March**, then choose an origin and an adjacent destination on the map. In the destination popover, adjust the numbers of Underground and Active Guerrillas and confirm **Plan**. The row shows the group's faces on arrival. Choose another origin or finish, or remove a planned group and select it again. A Limited March can move Guerrillas from several origins into one destination.

**Finish March** shows the total cost and commits the moves together. Each City or Province costs 1 Resource even if several groups enter it, and an EC costs 0. For a paid move at 26July's opening, request Resources before finishing. A selected group is counted once and only Guerrillas already in an origin can be selected. A restart of this build restores the current plan. Returning a piece to Available Forces clears the plan so you can select the remaining Guerrillas. See the [commitment policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space).

## Infiltrate with Rally or March

Choose **Infiltrate** while 26July is executing Rally or March. Choose a highlighted space on the map, then use its popover to remove or replace the eligible Government cube. The popover shows the change before confirmation. Infiltrate is available once. If used before the first Operation space, finish that space before ending the Operation. Fund a first paid Rally space before committing early Infiltrate.

To move first during March, confirm **Move groups before Infiltrate**. The confirmed groups move and count against their destinations once. March stays open so you can choose Infiltrate on the changed board, plan any remaining groups, or finish. A Guerrilla that has already moved cannot move again. Finish after Infiltrate to hand Directorio its choice of Pass, a Limited Operation or the Event.

## Directorio's Attack on Alberto Bayo

After 26July Passes or plays either Event text, choose **Attack · Operation**. After a 26July Operation, choose **Attack · Limited Operation**. Select Havana on the map by mouse or keyboard and pay one Resource. The Limited Operation pays for one space and offers only the ordinary roll. If 26July's Rally placed its Guerrilla in Camagüey Province, choose either that province or Havana. In Camagüey Province, Directorio's one Guerrilla succeeds on a 1, removing the opposing 26July Guerrilla and placing one Available Directorio Guerrilla Underground.

With both prepared Guerrillas present, the ordinary roll Activates both and succeeds on 1 or 2. Ambush, when offered in the paid unresolved space, Activates one Underground Guerrilla and succeeds without a roll. The six Troops and four Police protect Havana's open Casino. Choose either kind for each of the two removals. A roll of 1 or an Ambush places an Available Directorio Guerrilla Underground when the removals are complete.

After 26July's Pass, **Finish Attack** gives Government Pass or a Limited Operation. If Directorio Ambushed, Government also gets either text of *Alberto Bayo*. If Directorio Attacked as 2nd Eligible, finishing settles card 17. Reopening after an ordinary roll resumes its committed face and outstanding choices.

## Directorio's Rally on Alberto Bayo

Directorio's Rally works as on *Fangio*: choose a Neutral or Passive City or Province on the map, pay 1 Resource there, and place a Guerrilla, replace 2 Guerrillas with a Base, or, where Directorio has a Base, recruit up to its Bases plus the Population or flip its Guerrillas Underground. Active Support, Active Opposition and Economic centers are excluded, each with its reason. **Resource transfer** and **Remove own pieces** stay open while Directorio executes. Card 17 offers it in three roles (R 2.3.4–5):

- **1st Eligible, after 26July Passes:** **Rally · Operation** in any number of affordable spaces, with optional [Subvert](#subvert-with-directorios-rally-or-march). **Finish Rally** needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)); without Subvert it records Operation Only, and Government becomes 2nd Eligible with Pass or any of its playable Limited Operations listed under **Playable** above.
- **2nd Eligible, after 26July's Event:** **Rally · Operation** in any number of spaces, with optional Subvert. It is recorded in the Operation + Special Activity box ([local policy](local-rule-policies.md#the-operation--special-activity-box-after-an-event)), and Finish settles the card.
- **2nd Eligible, after 26July's Operation:** **Rally · Limited Operation**, in exactly one space. After its payment the map offers no other space and marks each "Limited Rally: 1 space"; **Finish Rally** needs that payment (its hint names "Pay for one Rally space"), records Limited Operation and settles the card. After Terror with Kidnap it sits beside both Event texts. Directorio can also take Limited Attack, March or Terror.

Before the first paid space, removal or Subvert, **Back to the action choice** returns to Directorio's menu ([local policy](local-rule-policies.md#leaving-directorios-paid-rally-on-cards-17-19-and-21)); a Resource transfer does not close it, in a Rally or a Limited Rally, and stays. A Limited Rally follows the [Limited Rally policy](local-rule-policies.md#limited-rally-on-alberto-bayo).

When Directorio's Rally settles the card, its panel lists the paid spaces, the recorded box and each faction's Eligibility for *Pact of Caracas*, recalls 26July's action, and names the faction at whose *Pact of Caracas* decision this build stops. In the worked case, 26July's Rally in Sierra Maestra followed by Directorio's Limited Rally in Camagüey Province (5 → 4 Resources, one Guerrilla) leaves Government 1st Eligible for *Pact of Caracas*.

## Directorio's Terror on Alberto Bayo

Choose **Terror**, then choose a space on the map with an Underground Directorio
Guerrilla. A City or Province costs 1 Resource. The Operation Activates one
Guerrilla, places a Terror marker if one is available, and shifts opinion one
level toward Neutral. An economic center costs 0 Resources and receives one
Sabotage marker if it has none and one is available.

After 26July Passes or plays the Event, Directorio may Terror in more than one
space before choosing **Finish Terror**. After a 26July Operation, Directorio can
take Limited Terror in one space. Assassinate is available only in full Terror
and only when Directorio Guerrillas outnumber Police in a selected space with a
legal enemy target. The prepared *Alberto Bayo* routes offer no such target.

## Subvert with Directorio's Rally or March

Choose **Subvert** while Directorio executes Rally or March on card 17, as 1st Eligible after 26July Passes or as 2nd Eligible after 26July's Event. It is offered while Directorio Controls a Province: its pieces there outnumber all others combined, an open Casino counting. Choose a highlighted Province on the map; its popover shows the Resources gained, the level set to Neutral and the victory standing that changes, and the option's briefing gives Total Support and Total Opposition before and after. Subvert is available once per action, before, during or after the Operation, and Control is read when it executes: a paid Rally space or **Move groups before Subvert** in March can create a target, and moving the Guerrilla out of a Province removes one. If used before the first Operation space, finish that space before ending the Operation. A Limited Rally or March lists Subvert refused (R 2.3.5).

At the prepared opening, Subvert in Camagüey Province takes Directorio from 5 to 6 Resources and lowers Total Opposition from 6 to 5. Finishing with Subvert records Operation + Special Activity, and Government then chooses Pass, a Limited Operation or either text of *Alberto Bayo*. After 26July's Event, finishing settles the card.

## Reading results

The decision and execution panels, the briefings and the space and piece popovers keep an action's results apart from what to do and from explanations. Each design note shows how its surface draws them: [the panels and briefings](../art/atlas/CHOICE.md#result-lists-d--ruled-headings), [the execution panel](../art/atlas/EXECUTION.md#result-lists-361) and [its ended panels](../art/atlas/EXECUTION.md#ended-panels), and [the popovers](../art/atlas/HIGHLIGHTS.md#result-lists-d--ruled-headings-362).

- **Order:** the instruction, what to do now, comes first. The results follow, DONE before ON COMMIT, then the rule notes. In a panel the option rows start a clear gap below the last line, so no line reads as an option.
- **DONE** lists what the action has already committed: each space paid for, in the order paid, with what it paid and what it did there, and once the action ends, the Resources it moved and the standing they changed, the box it recorded where the match keeps one (card 21 Pass records Pass for Directorio; card 19 and card 21 Rally and card 17's shaded Event keep no box), and each faction's Eligibility for the next card.
- **ON COMMIT** lists what the pinned option, or the chosen popover row, will do when you commit it: each change of Resources, pieces, Cash, Control, standings, the box or Eligibility on its own line. Nothing in it has happened yet. It is that commit's whole list, the same wherever it is shown.
- **Items** are worded by the rules authority, one effect each; a paid space under DONE is one step, naming the space, the payment and what was placed or removed. An item that wraps carries its mark on its first line only.
- **Rule notes** follow: the rule references, limits, why a choice is unavailable, and what stays as it is, or what a decision left unchanged, such as a declined placement. While the next faction decides, what the previous action did, such as Government's Pass or the Manifesto's placements, is a rule note too: it is not the deciding faction's action.
- **Not lists:** the paid Rally popover keeps its **If you pay** grid, and the Resource transfer modal its two balances.

## Executing Terror

Terror's spaces are chosen on the map, and only there: Santiago and Oriente are no rows in the panel. The panel lists the other steps: Kidnap in Santiago; Resource transfer and Remove own pieces; End Terror and Back to the action choice ([EXECUTION.md](../art/atlas/EXECUTION.md)). Above Kidnap, a line sends you to the map, and each Terror you resolve is listed under DONE with what it paid, in the order resolved, with the rolled Kidnap after them ([Reading results](#reading-results)).

- **Previews:** hover or focus a step for its preview, and click to pin it; the foot button commits the pinned step. It never commits a Terror. A preview is computed by the rules authority on a copy of the match. Under ON COMMIT it lists Resources, flipped Guerrillas, returned pieces, Terror markers, support and Control shifts, standings and the recorded box; its rule notes give the choices that would become unavailable and Directorio's options. Reading a preview changes nothing, including randomness.
- **The map:** each space is marked selectable, blocked (an in-task action would allow it), unpayable (only its cost stops it, and nothing here can pay) or not involved ([HIGHLIGHTS.md](../art/atlas/HIGHLIGHTS.md)). Hovering a space shows its tag; click any of them but a not-involved one to open its popover. The popover lists every action there with its preview and the one button that acts: to resolve a Terror, click Santiago or Oriente, choose the Terror row, and press its button.
- **Choosing a space with the keyboard:** Tab past the panel's controls reaches the selectable spaces, then the blocked ones, then the unpayable ones, each focused space showing its tag. Enter or Space opens its popover, or closes it, as a click does. Tab then reaches the popover's rows and its button: Enter on a row shows its preview, and Enter on the button commits. Escape closes the popover and returns to its space.
- **Unavailable targets:** a target 26July cannot act on now, but an in-task action would allow, is marked blocked on the map, and its popover gives the reason and those remedies: "Request a Resource transfer", and for Santiago "Kidnap here first" while Kidnap would take at least 1 Resource. A target already resolved, or lost to removal, has none: the map veils the space when nothing else is offered there, and a resolved one stays in the panel's list with what it paid. While Santiago's Terror is owed, End Terror says so, and Santiago's popover names it.
- **Each Terror** costs 1 Resource, activates one Underground Guerrilla, places a Terror marker and shifts toward Active Opposition. Santiago and Oriente can each resolve once, in either order you can afford.
- **End Terror** records Operation Only without Kidnap, which shows Directorio's Pass and Limited Rally. With Kidnap it records Operation + Special Activity and opens Directorio's options, including the Event (R 2.3.4, 5.2). End Terror needs a resolved Terror space, and until then a removal waits for the Resource that space costs ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)).
- The [BRIEFING ribbon](../art/atlas/CHOICE.md) on the panel's top edge reopens the Terror and Kidnap briefings.

## Inspecting the handoff to Directorio

After Kidnap and End Terror, hover or focus Pass, Limited Rally, the other Limited Operations or either Event text for its briefing. Click or press Enter to pin it. The board and saved position stay at the handoff while you read.

Pin the shaded Event to see the recorded Terror and Kidnap result, the pending activations and the restriction on 26July. Commit
**Choose shaded Event** to open Directorio's execution. You can transfer Resources or
remove Directorio's pieces before you commit **Resolve shaded Event**. Then inspect
the flips and each faction's eligibility for card 18. Card 18 stays in preview until you advance.

## Kidnap in Santiago

Kidnap takes two steps (R 4.1, 4.3.3).

1. **Open** shows the stakes without rolling: Government as the target, the possible proceeds (`min(die, Government's Resources)` for each face), the guaranteed minimum, any Santiago Terror it will owe, and card 17's Event for Directorio. While it is open, only Roll and Cancel are offered. Cancel changes nothing.
2. **Roll** commits the die and transfers up to its result from Government, zero if Government is depleted. The die then tumbles in the panel's tray and lands on the committed face ([KIDNAP.md](../art/atlas/KIDNAP.md)). Click the tray, or press Space or Enter, to land it at once. **Continue Terror** (or Enter) returns to the steps.

Rolling before Santiago's Terror commits 26July to that Terror ([local policy](local-rule-policies.md#owed-terror-after-an-early-kidnap)). Outnumbering and that commitment gate opening and rolling alike.

## Resource transfers

The Resource transfer step opens the transfer modal ([TRANSFER.md](../art/atlas/TRANSFER.md)). Pick the other faction by its emblem tab, then Give to or Ask from, then the amount: type it, or use 1, 2, Max or the slider. Both balances and the limits update as you go, and an amount beyond a limit is refused with its reason.

Only an executing faction opens a transfer: another faction gives only when asked ([local policy](local-rule-policies.md#who-opens-a-resource-transfer)).

- **Give** moves Resources from the executing faction on confirmation.
- **Ask** creates a Transfer request that moves nothing yet. The modal turns to the giver's colours. The giver authorizes any amount from 0 to its limit, declines, or waits.
- **Wait** closes the modal and keeps the request pending, also across Save · quit; its tab in the top band reopens it.
- **Withdraw** takes your own unanswered request back ([local policy](local-rule-policies.md#a-pending-transfer-request-is-withdrawn)). The row stands in the decision panel while an agent plays the giver, or after you select Wait for a giver that you play yourself. Before the Operation's first effect it goes back to the action choice; after it, or during an Event, **Withdraw request** closes the request and you continue. In 26July's Terror the row is one of the steps: pin it, then confirm. Resources already transferred and earlier effects stand.

Repeated transfers are allowed, and zero is a deliberate non-transfer. A transfer can fund either Terror target without Kidnap, or make Kidnap possible during or after Terror. 26July can transfer Resources once it chooses Terror. Ending Terror also withdraws a pending request. During the Event its executor can transfer Resources, and during the free Rally the Rallying faction can as well. They are made by whoever plays the faction. [Transfer timing](local-rule-policies.md#transfers-open-once-terror-is-chosen)

Syndicate can transfer Resources while Construct is open. Every authorized amount moves at once, even one short of what Limited Construct needs, and stays with Syndicate if it goes back. Ask the same or another giver, or use **Back to the action choice** before the first paid space or Casino management. Once Casino management has committed Limited Construct, Syndicate's outgoing Resource transfers must leave the 5 Resources its space needs. [Partial funding](local-rule-policies.md#partial-funding-for-limited-construct) · [Limited Construct commitment](local-rule-policies.md#leaving-limited-construct-on-card-18)

## Writing a proclamation

While a card is open and both a human and an agent hold faction seats, choose **Draft dispatch** beneath the Sequence of Play or press **P**. If the Kidnap die is on the table, choose **Continue** after it lands to return to writing. Select your faction under **Writing as**. The sheet shows that faction's allowance for the card and counts the draft as you type, up to 400 characters for publication.

Choose **Publish proclamation** to send the exact wording to all four factions. A refusal appears below the field and keeps the draft there. If a new proclamation interrupts the Publish press, the composer asks you to press Publish again after reading. If you take back the last agent-held seat with a draft open, you can keep writing and publish once an agent holds a seat again on that card. **Return to choice** or **Escape** keeps the draft for this card. Publication leaves the pending decision in place, so a Resource promise still needs the giver's authorization and a separate legal payment.

## Removing your own pieces

"Remove own pieces" opens removal mode (#73). The map marks the executing faction's removable pieces and dims spaces holding none of its pieces ([HIGHLIGHTS.md, "Removal mode"](../art/atlas/HIGHLIGHTS.md#removal-mode-73)). Click a marked piece for the preview, Remove and Cancel, and a quantity selector when it is in a stack. Each Remove returns that many pieces to Available. The mode stays open until Done and survives Save · quit. After resuming, click a piece to reopen its popover.

Supply, Control, standings and legal choices update at once. Earlier Terror, support shifts and Kidnap results stay. While Santiago Terror is owed, its last Underground Guerrilla is locked ([local policy](local-rule-policies.md#owed-terror-after-an-early-kidnap)). During card 17's Event, the faction that executes it can remove its own pieces (and Syndicate can close open Casinos in place or return Casinos) before resolving shaded or choosing the Rally beneficiary. While the beneficiary Rallies, both can remove their own.

## Alberto Bayo’s unshaded Event

Whichever faction earns the Event on card 17 can select **Event · unshaded** and commit it to open beneficiary selection. Inspect **Grant Rally to 26July** and **Grant Rally to Directorio** to compare each faction’s qualifying Base spaces. The Event executor can transfer Resources or remove its own pieces (including Syndicate Casino management when Syndicate executes) before choosing. The chosen beneficiary then directs the free Rally. Until it ends, both factions can do these: the Rallying faction with its own pieces and Resources, and the Event’s executor with its own ([both execute](local-rule-policies.md#who-opens-a-resource-transfer), R 1.4.1, 1.5.1). The panel names the faction on each of these choices. When one closes, 26July goes on with the Rally from the board as it then stands. A Resource request moves nothing until the giver authorizes it.

At the untouched opening, Sierra Maestra is 26July’s only qualifying Base space, so its procedures appear in the panel. When more than one qualifying Base space exists, spaces are chosen on the map and nowhere else: click a highlighted space or reach it with Tab and press Enter to open its popover, pick a procedure row, and confirm. Each preview shows the placement ceiling from Bases and population, Available Guerrillas only where fewer remain than the ceiling, the change to Available Forces, and the zero Resource cost. **Place 0 Underground Guerrillas** resolves that qualifying space with its pieces and Available Forces unchanged. Each qualifying space counts as Neutral only for the Rally; actual Support or Opposition stays in place. If the beneficiary has no qualifying Base, the Event finishes without a Rally decision.

You can save and resume while the Rally or a transfer is pending. After the last required effect, play resumes with the 2nd Eligible faction (if a 1st Eligible faction executed the Event and another Eligible faction remains) or reports card 17’s settled result and card 18’s Eligibility. The free Rally consumes no additional card action and adds no Eligibility penalty for the beneficiary (R 3.1.2, 5.5).

## Government's Train on Alberto Bayo

Government can Train on card 17 in three roles ([#550](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/550)): as 1st Eligible after 26July and Directorio Pass (**Train · Operation**), as 2nd Eligible after the 1st Eligible's Event (**Train · Operation**, recorded in the Operation + Special Activity box under [local policy](local-rule-policies.md#the-operation--special-activity-box-after-an-event)), and as 2nd Eligible after the 1st Eligible's Operation (**Train · Limited Operation**, restricted to one space under R 2.3.5).

Each selected City or Province costs 2 Resources at Firm US Alliance (3 at Reluctant, 4 at Embargoed, R 6.3.1); Economic centers are excluded. In a City or a Province with a Government Base, choose up to 4 Available Troops and Police before confirming payment. A Province without a Government Base pays and places 0 cubes, which still qualifies that space for a follow-up (R 3.2.1).

After selecting spaces, Government may choose at most one follow-up in one already-selected space, which closes further space selection ("First ... Then", R 3.2.1):

- **Replace 2 cubes with 1 Government Base:** choose a selected space with fewer than 2 non-Casino Bases (Casinos do not count, R 1.4.2), at least 2 Government cubes and an Available Government Base. Pick which 2 cubes to return; if a replaced cube holds Cash, assign its Cash under R 4.5.2 before committing.
- **Civic Action:** choose a selected Government-Controlled space containing both Government Troops and Police, and pay 4 Resources per step to remove 1 Terror marker first or, once no Terror markers remain there, shift 1 level toward Active Support (R 6.3.2). Repeat in that same space while it still qualifies and Government can pay 4 Resources.

**Resource transfer** and **Remove own pieces** remain available while Train is open. **Finish Train** requires at least one paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)). Before the first paid space or voluntary removal, **Back to the action choice** returns to Government's menu while keeping any Resource transfer made (R 1.5.1).

## Government's Garrison on Alberto Bayo

Government can Garrison on card 17 in three roles ([#551](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/551)): as 1st Eligible after 26July and Directorio Pass (**Garrison · Operation**), as 2nd Eligible after the 1st Eligible's Event (**Garrison · Operation**, recorded in the Operation + Special Activity box under [local policy](local-rule-policies.md#the-operation--special-activity-box-after-an-event)), and as 2nd Eligible after the 1st Eligible's Operation (**Garrison · Limited Operation**, R 2.3.5).

Garrison costs a flat US Alliance rate once total (`2` Firm, `3` Reluctant, `4` Embargoed, R 6.3.1), not per space, and executes in three phases (R 3.2.2):

1. **Plan and commit cube moves:** click any space containing unassigned Government cubes on the map, pick any different City or Economic Center as its destination (no adjacency required; during a Limited Garrison every moving group must end in the same single destination space), and adjust Troops and Police in the panel before adding the group to the plan. Planned moves are reversible and removable until **Move cubes · pay N Resources** (or **Move no cubes · pay N Resources** for a 0-cube Garrison), which pays the flat cost once, moves all planned groups simultaneously, recalculates Control, and closes **Back to the action choice**.
2. **All-EC Guerrilla Activation:** in every Economic Center holding both Government cubes and Underground Guerrillas (whether or not a cube just moved there, including during Limited Garrison), click the Economic Center on the map to Activate up to 1 Underground Guerrilla per Government cube there. Targeting follows R 3.1/1.4.1 (choose an ordered subset of enemy factions, exhausting each targeted faction before spilling capacity to the next, or ignore all factions; already-Active Guerrillas do not consume capacity).
3. **Optional free Assault or Finish:** Assault (R 3.2.4) in up to 1 eligible Economic Center at no added Resource cost (`Troops + Police` capacity, ordered exhaust-one-faction-first targeting), or choose **Finish Garrison** to end without Assaulting. Eligible Economic Centers with no removable Active Guerrillas remain quietly inspectable on the map. During a Limited Garrison, any free Assault must take place in the single destination Economic Center; moving cubes to a City or moving 0 cubes leaves no destination Economic Center and offers no Assault ([local policy](local-rule-policies.md#limited-garrison-with-zero-cubes-moved)).

**Resource transfer** and **Remove own pieces** remain available throughout Garrison. Before payment, voluntary removal waits until Government holds the flat cost, clears uncommitted planned moves, closes **Back to the action choice**, and reserves the flat cost in outgoing transfers until payment. After payment, voluntary removals recalculate Control, pending EC Activations, and Assault eligibility immediately.

## Government's Sweep on Alberto Bayo

Government can Sweep on card 17 in three roles ([#552](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/552)): as 1st Eligible after 26July and Directorio Pass (**Sweep · Operation**), as 2nd Eligible after the 1st Eligible's Event (**Sweep · Operation**, recorded in the Operation + Special Activity box under [local policy](local-rule-policies.md#the-operation--special-activity-box-after-an-event)), and as 2nd Eligible after the 1st Eligible's Operation (**Sweep · Limited Operation**, R 2.3.5).

Sweep costs the US Alliance rate (`2` Firm, `3` Reluctant, `4` Embargoed, R 6.3.1) **per selected City or Province** (Economic Centers are excluded as destinations) and executes in two phases (R 3.2.3):

1. **Select destinations and plan adjacent Troop moves:** click any City or Province on the map to add it as a Sweep destination (capped at 1 destination during Limited Sweep; zero-effect Cities and Provinces stay quietly selectable). Clicking a selected destination lets you choose **Move adjacent Troops here** — highlighting adjacent Cities, Provinces and Economic Centers with unassigned Troops (Police never move in Sweep) — or **Remove from Sweep**. Eligible Troops may stay in place, split across multiple adjacent selected destinations, or leave one selected destination for another adjacent selected destination. Planned destinations and moves are reversible until **Commit Sweep · pay N Resources**, which pays for all selected destinations, applies all planned Troop moves simultaneously (no Troop moves twice), updates Control immediately, and closes **Back to the action choice**.
2. **Terrain-aware Guerrilla Activation and Finish:** in each selected space holding Government cubes (`Troops + Police`, moved or already present) and Underground Guerrillas, click the space on the map to Activate up to `1` Guerrilla per cube outside Forest, or `1` Guerrilla per `2` cubes rounded down in Forest, using R 3.1/1.4.1 ordered exhaust-one-faction-first targeting (or ignore all factions; already-Active Guerrillas do not consume capacity). Selected spaces with `0` Activation capacity or `0` Underground Guerrillas auto-skip. Choose **Finish Sweep** once all pending Activations resolve.

**Resource transfer** and **Remove own pieces** remain available throughout Sweep. Before payment, voluntary removal waits until Government holds 1 space's US Alliance cost, clears uncommitted destinations and moves, closes **Back to the action choice**, and reserves 1 space's cost in outgoing transfers until payment. After payment, voluntary removals recalculate Control and pending Activation capacities immediately.

## Government's Assault on Alberto Bayo

Government can Assault on card 17 in three roles ([#524](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/524)). Spaces are chosen on the map as on [Pact of Caracas](#advancing-to-pact-of-caracas), at 2 Resources each.

- **1st Eligible**, after 26July and Directorio Pass: **Assault · Operation**. Pay for any spaces you can afford; Finish needs at least one ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)), and before the first effect **Back to the action choice** returns to the menu. Finish records Operation Only, and Syndicate becomes 2nd Eligible with Pass or a Limited Operation.
- **2nd Eligible after the 1st Eligible's Event:** **Assault · Operation** (an Assault rather than a Limited Assault, with or without Transport, Air Strike or Reprisal). Finish records it in the Operation + Special Activity box ([local policy](local-rule-policies.md#the-operation--special-activity-box-after-an-event)) and settles the card.
- **2nd Eligible after the 1st Eligible's Operation**, such as 26July's Terror: **Assault · Limited Operation**. Pay for exactly one space; no other space is then offered. Finish waits for that payment. Until Government pays for its space or removes a piece, **Back to the action choice** returns to its action choice: Pass and Limited Assault, and either Event text after Terror with Kidnap ([local policy](local-rule-policies.md#leaving-limited-construct-on-card-18)). Resources given or received stay where they moved and do not close Back, so a Government still short of a space's 2 Resources goes back and may Pass ([Partial funding](local-rule-policies.md#partial-funding-for-limited-construct)). Finish settles the card.

## Transport with Government's Operations

On card 17 (*Alberto Bayo*), Government may accompany any ordinary (non-Limited) **Train**, **Garrison**, **Sweep** or **Assault** with **Transport** (R 4.1, 4.1.1, 4.2.1; [#553](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/553)). Limited Government Operations list Transport disabled (`R 2.3.5, 4.1, 4.2.1`). Transport costs 0 Resources and executes once per Operation, immediately before, during, or immediately after the Operation:

1. Open **Transport** inside the open Operation. (Before the Operation's first payment, Transport waits until Government holds the US Alliance cost for its accompanying Operation and, once committed, closes **Back to the action choice**, clears uncommitted Garrison/Sweep planned moves while keeping selected Sweep destinations, and reserves that cost in outgoing transfers until payment; [local policy](local-rule-policies.md#leaving-limited-construct-on-card-18).)
2. Click any qualifying origin on the map—a **City** or a **Province with a Government Base** holding at least `1` Government Troop (no Government Control required; Police never move by Transport, and Insurgent Bases and Syndicate Casinos do not qualify).
3. Click any other map space (City, Province or Economic Center; no adjacency required) and choose **Transport 1 Troop**, **Transport 2 Troops** or **Transport 3 Troops** (bounded by Troops at origin; [no 0-Troop commit](local-rule-policies.md#transport-requires-moving-1-to-3-troops)). Control updates immediately (R 1.7; Economic Centers remain uncontrolled). Choose **Change origin** to pick a different origin, or **Back to Operation** to leave Transport unused.

Mid-Operation Transport immediately updates Train cube availability (so Transported Troops can build a Base in a selected Train space), Garrison's pending Economic Center Activations and free Assault capacity, Sweep's pending Activations across already-selected spaces (re-entering Activation from Done if Transport supplies Troops to an unresolved selected space with Underground Guerrillas; [local policy](local-rule-policies.md#mid-sweep-transport-does-not-add-new-sweep-destinations-after-commitment)), and Assault's cube counts. When Government acts as 1st Eligible, finishing an Operation with Transport records **Operation + Special Activity** and opens the Event to Syndicate alongside Pass and a Limited Operation (R 2.3.4).

## Air Strike with Government's Operations

On card 17 (*Alberto Bayo*), Government may accompany an ordinary (non-Limited) **Garrison**, **Sweep** or **Assault** with **Air Strike** (R 4.1, 4.1.1, 4.2.2; [#554](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/554)). It costs 0 Resources, strikes once per Operation, and replaces Transport for that Operation: after either Special Activity, neither is offered again. Train, Limited Operations and an Embargoed US Alliance list Air Strike disabled with their rule (R 4.2.2, 2.3.5, 6.3.1); inside Train, **Go back and choose Garrison, Sweep or Assault** names the way to it while Back is open.

1. Open **Air Strike** inside the open Operation, immediately before, during or after it. (Before the Operation's first payment, Air Strike waits until Government holds the US Alliance cost for its Operation and, once committed, closes **Back to the action choice** and reserves that cost in outgoing transfers until payment; [local policy](local-rule-policies.md#leaving-limited-construct-on-card-18). Uncommitted Garrison and Sweep move plans stand.)
2. Click any Province or Economic Center on the map, inside the Operation's spaces or not. Cities never qualify. A space that offers nothing says why: **No exposed piece**, or **Guerrillas protect the Base** when that faction's Underground Guerrillas there hide its Base or open Casino, or **Cash on the target** when every Active Guerrilla that could be struck [holds Cash](local-rule-policies.md#air-strike-refuses-a-cash-holding-guerrilla).
3. Choose the target: **Remove 26July Active Guerrilla** (or another faction's), or, where that faction has no Guerrilla in the space, **Remove 26July Base** (or Directorio's) or **Close Syndicate Casino**. Removed pieces return to Available; Control updates at once (R 1.7). A closed Casino alone is [no target](local-rule-policies.md#air-strike-offers-no-closed-casino-as-its-only-target). **Back to Operation** leaves Air Strike unused.

An Air Strike changes what the Operation can still do: an Assault, or Garrison's free Assault, re-reads its targets, so striking a faction's last Active Guerrilla lets the Assault reach its Base. Finishing the Operation records **Operation + Special Activity** with Air Strike. When Government was 1st Eligible, that opens the Event to Syndicate as 2nd Eligible (R 2.3.4).

## Reprisal with Government's Operations

On card 17 (*Alberto Bayo*), Government may accompany an ordinary (non-Limited) **Garrison**, **Sweep** or **Assault** with **Reprisal** (R 4.1, 4.1.1, 4.2.3; [#555](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/555)). It costs 0 Resources, happens once per Operation, and replaces Transport and Air Strike for that Operation: after any one of them, none is offered again. Train and Limited Operations list Reprisal disabled with their rule (R 4.1.1, 4.2.3 and R 2.3.5, 4.1, 4.2.3); inside Train, **Go back and choose Garrison, Sweep or Assault** names the way to it while Back is open.

1. Open **Reprisal** inside the open Operation, immediately before, during or after it. (Before the Operation's first payment, Reprisal waits until Government holds the US Alliance cost for its Operation and, once committed, closes **Back to the action choice** and reserves that cost in outgoing transfers until payment; [local policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space). Uncommitted Garrison and Sweep move plans stand.)
2. Click any Government-Controlled Province or City on the map, inside the Operation's spaces or not. Economic Centers are never Controlled, so they never qualify; other spaces say **Not Government-controlled**. Where no Guerrilla is there, **Reprisal in …** commits at once: a Terror marker and Opposition 1 level toward Neutral, nothing relocated ([local policy](local-rule-policies.md#reprisal-without-a-guerrilla-there)). With all 20 markers on the map, it still shifts.
3. Where Guerrillas are there, **Reprisal here · choose the Guerrilla** asks for the relocation, which is then required: click an adjacent space (City, Province or Economic Center; it says **Relocate here**) and choose **Move 1 26July Underground Guerrilla here** (or another faction or face). The Guerrilla keeps its face. Where some Guerrillas like it hold Cash, the rows read **… without Cash here** and **… holding 1 Cash here** (one row for each Cash count held), and a holder's Cash moves with it (R 4.5.2). Reprisal then commits the marker, the shift and the move; Control updates in both spaces (R 1.7). **Change space** picks another space, and **Back to Operation** leaves Reprisal unused.

A Reprisal changes what the Operation can still do: Garrison's and Sweep's pending Activations and an Assault's targets re-read the board, so a Guerrilla moved away is no longer there to Activate or remove. Finishing the Operation records **Operation + Special Activity** with Reprisal. When Government was 1st Eligible, that opens the Event to Syndicate as 2nd Eligible (R 2.3.4).

## Syndicate's Construct on Alberto Bayo

Syndicate acts last on card 17, so its Construct always settles the card ([#525](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/525)). Construct works as on [card 20](#syndicates-pass-or-construct-on-card-20): 5 Resources per City or Province that Government or Syndicate Controls, chosen on the map, with Resource transfers and **Manage own pieces**. Inside it, **Use Profit** opens Profit's two sides, **Use Muscle** opens [Muscle](#syndicates-muscle-on-alberto-bayo) ([#558](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/558)) and **Use Bribe** opens [Bribe](#syndicates-bribe-on-alberto-bayo) ([#559](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/559)); one Construct takes one of them, before, between or after its paid spaces.

- **1st Eligible**, after 26July, Directorio and Government Pass: **Construct · Operation**. Finish records Operation Only, or Operation + Special Activity once Profit, Muscle or Bribe is committed. Finish needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)), and before the first effect **Back to the action choice** returns to the menu.
- **2nd Eligible after the 1st Eligible's Event:** **Construct · Operation**, recorded in the Operation + Special Activity box either way ([local policy](local-rule-policies.md#the-operation--special-activity-box-after-an-event)).
- **2nd Eligible after the 1st Eligible's Operation**, such as 26July's Terror or Government's Assault: **Construct · Limited Operation**, even when Government Passed in between. Pay for exactly one space, without Profit, Muscle or Bribe (R 2.3.5); Finish waits for it. **Back to the action choice** is offered until the first paid space or Casino management; a Resource transfer does not close it and stays. It returns to Syndicate's action choice, either Event text included after Terror with Kidnap ([local policy](local-rule-policies.md#leaving-limited-construct-on-card-18)). After Government's Havana Assault closes its Casino, Limited Construct can reopen it for 5.

At the prepared opening, Place Cash reaches Havana alone, the one open Casino with a Guerrilla or cube beside it. Once Profit places Cash, its owner may [transfer it](#transferring-cash-on-alberto-bayo). No Launder decision appears on card 17. In the action choice Syndicate's Profit, Muscle and Bribe say to choose Rally or Construct first.

## Transferring Cash on Alberto Bayo

The faction whose piece holds Cash owns it, and from Profit's commit until card 17 settles it may move that Cash to another Guerrilla or cube in the same space, of any faction (R 4.5.2, [#560](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/560), [local policy](local-rule-policies.md#voluntary-cash-transfers)). The receiving piece's faction then owns it and cannot refuse it. It costs nothing, and the decision that was open stays open.

- **While Syndicate decides:** the panel lists a row for each transfer of every faction you play, such as **Transfer Government's Cash in Havana to Directorio Guerrilla · Underground**, even while an agent plays Syndicate. Click it, or reach it with Tab and press Enter; the briefing names the piece that holds the Cash, the piece that receives it and who owns the Cash afterwards. **Transfer the Cash** commits it. While your own Resource transfer window is open, cancel it or set it aside first.
- **When Syndicate finishes:** each other faction that could transfer Cash is asked once, before the card settles. Choose one of its transfers or **Keep the Cash**. A faction that receives the Cash then is asked next, unless it is Syndicate or has been asked already.

An agent's faction sees and makes its own transfers in its session, and is woken when it is asked.

## Syndicate's Muscle on Alberto Bayo

Choose **Use Muscle** inside Syndicate's Rally or Construct on card 17 to move 1 or 2 of Government's cubes, from any spaces, to protect a Casino or an economic center (R 4.5.3; [#558](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/558)). The Operation waits while you choose:

1. Choose the destination on the map: a City with an open Casino takes Police; a Province with an open Casino, or an economic center, takes Troops.
2. Choose 1 or 2 cubes in another space. Choose a second space to take one cube from each. A selected space is listed in the panel, where **×** removes it, and **Change destination** starts again.
3. Commit Muscle. **ON COMMIT** lists what leaves each space and what arrives, and Control changes with the cubes.

**Leave Muscle mode · nothing done** returns to the Operation with Muscle still unused. Muscle costs nothing and needs none of Syndicate's Guerrillas.

- An Operation takes one of Profit, Muscle and Bribe (R 4.1), and a Limited Rally or Limited Construct takes none (R 2.3.5).
- Before the first paid space, Muscle commits only while the Operation keeps a space it can pay for, and Finish then waits for that space ([local policy](local-rule-policies.md#profit-before-construct-on-card-20)).

## Syndicate's Bribe on Alberto Bayo

Choose **Use Bribe** inside Syndicate's Rally or Construct on card 17 to pay 3 Resources and act on pieces in one space (R 4.5.4; [#559](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/559)). Bribe does one of these:

- remove up to 2 of Government's cubes, Troops and Police in any mix;
- remove or turn over up to 2 Guerrillas of any faction, Syndicate's included; one may be removed and the other turned over;
- remove 1 Base of 26July, Directorio or Government, even beside its Guerrillas or cubes.

The Operation waits while you choose:

1. Choose a space on the map, then a piece and what happens to it. The space need not be one the Operation pays for.
2. Choose a second cube or Guerrilla there if you want one. The panel lists each chosen piece, where **×** takes it out, and **Clear selection** starts again.
3. Commit Bribe. **ON COMMIT** lists the cost, each piece and any change of Control. Removed pieces return to Available Forces.

**Leave Bribe mode · nothing done** returns to the Operation with Bribe still unused.

- One piece is not enough where it removes another faction's cube or Guerrilla while that faction has another there, or turns one Active while that faction has another Underground there. The commit then asks for a second piece, which may be any that Bribe allows ([local policy](local-rule-policies.md#how-many-pieces-bribe-takes)).
- An Operation takes one of Profit, Muscle and Bribe (R 4.1), and a Limited Rally or Limited Construct takes none (R 2.3.5).
- Before the first paid space, Bribe commits only while the Operation keeps a space it can pay for: at least 4 Resources with Rally and 8 with Construct. Finish then waits for that space ([local policy](local-rule-policies.md#profit-before-construct-on-card-20)).

## Syndicate's March and Terror on Alberto Bayo

Both are listed and refused in every role, because Syndicate has no Guerrilla on the map when it acts ([#557](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/557)). March moves Guerrillas already there (R 3.3.2), and Terror needs an Underground one in the space (R 3.3.4). March's briefing says that there is none to move and Terror's that no space has an Underground one; the button for either reads **No Guerrilla on the map**.

## Syndicate's Rally on Alberto Bayo

Syndicate acts last on card 17, so its Rally always settles the card ([#556](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/556)). Pay 1 Resource per City or Province, at any Support level, and choose each space on the map. In each, place one Guerrilla from Available Forces or, where Syndicate has an open Casino, turn all its Guerrillas there Underground instead (R 3.3.1). Resource transfers and **Manage own pieces** work as in Construct.

- **1st Eligible**, after 26July, Directorio and Government Pass: **Rally · Operation**, with **Use Profit**, [**Use Muscle**](#syndicates-muscle-on-alberto-bayo) and [**Use Bribe**](#syndicates-bribe-on-alberto-bayo) offered before, between or after the paid spaces. Finish records Operation Only, or Operation + Special Activity once one of them is committed.
- **2nd Eligible after the 1st Eligible's Event:** the same, recorded in the Operation + Special Activity box either way ([local policy](local-rule-policies.md#the-operation--special-activity-box-after-an-event)).
- **2nd Eligible after the 1st Eligible's Operation:** **Rally · Limited Operation**, beside Limited Construct: exactly one space, without Profit, Muscle or Bribe (R 2.3.5).

Finish needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)). Profit, Muscle or Bribe used before the first paid space leaves that space owed ([policy](local-rule-policies.md#profit-before-construct-on-card-20)). **Back to the action choice** is offered until the first paid space, Casino management or committed Profit, Muscle or Bribe; a Resource transfer does not close it and stays.

A Guerrilla that Rally places beside an open Casino can hold Profit's Cash at once. At the prepared opening Place Cash reaches Havana alone; after Rally in La Habana and Pinar del Río it reaches them too.

## Advancing to Pact of Caracas

At the completed Alberto Bayo result, inspect the board, the Event effects and each faction's eligibility. Choose **Advance to Pact of Caracas** to play card 18. The advance is saved at once, and then you see it: Pact of Caracas lifts off the draw deck and crosses to the played pile, and the card under it, Sierra Maestra Manifesto, turns over where it lies, its back showing as it turns ([the card advance](../art/atlas/MAIN-VIEW.md#the-card-advance)). The count discs are not shown while a card is in the air; they are back as the cards land, reading 19 and 33. A click anywhere, Space or Enter lands the cards at once and does nothing else. No card or pile tag shows while a card is in the air; a pinned one is back as the cards land. Pact of Caracas then lies on the played pile as the current card and Sierra Maestra Manifesto on the draw deck as the preview, and each card's tag reads it. The Pact's Capability takes effect only if its Event executes.

The advance carries the board, Resources, Cash and its holders, Control and card 17's Event restriction unchanged; each faction's Eligibility on card 18 is the one shown at settlement (R 2.3.7–2.3.8). The 1st Eligible is the leftmost Eligible faction in Pact of Caracas's order (26July, Directorio, Government, Syndicate). Only one ending plays on into card 18: 26July's Terror with Kidnap followed by Directorio's Event, described below. After any other ending, Pact of Caracas opens at its 1st Eligible faction's decision and this build stops there: the table and every faction seat say so, and no faction can act. Depending on the ending, that faction is 26July (after all Pass, for example), Directorio, Government or Syndicate (when the shaded text holds 26July Ineligible after its Pass and Directorio and Government both acted). Restarting resumes the same opening, and a repeated advance is refused.

After 26July's Terror with Kidnap and Directorio's Event, Government is 1st Eligible and Syndicate is 2nd Eligible: neither had a decision on card 17, whose two acting factions were 26July and Directorio. Terror and the Event made 26July and Directorio Ineligible. On the shaded branch, Alberto Bayo expressly keeps 26July Ineligible through card 18.

Hover or focus Government's options to see what the rules allow and why a choice is unavailable. Pin **Pass** to review the current balance, the 3-Resource income and the balance after the 49-Resource cap. Select the **Pass** button to commit. Government's marker moves to the Pass box, and the next decision shows the credited income.

Syndicate takes over as 1st Eligible on Pact of Caracas. It can Pass, choose Construct as Operation Only, or inspect its other options.

Choose **Assault · Operation**. The space is then chosen on the map and nowhere else. The map marks every space for the open Assault ([HIGHLIGHTS.md](../art/atlas/HIGHLIGHTS.md) shows how each state is drawn):

- **Selectable:** Assault would remove or close a piece there and Government can pay.
- **Blocked:** it would, but Government cannot pay. Resource transfers open the space: together the other factions can give it enough.
- **Veiled:** Assault would remove nothing there, the space was already assaulted in this Operation, or it would act there but Government cannot pay and cannot be given enough. The last still opens, to show what Assault would do and why it cannot be paid; only a space already assaulted does not.

A selectable space's tag says what the best Assault there would do, such as "Can close 1 Casino".

Click a space to open its popover, or reach it with Tab and press Enter ([Camera and keys](#camera-and-keys)). Tab reaches the selectable spaces first, then the blocked ones, then the veiled ones that can still be chosen. The popover lists the space's plans, one row each: the factions a plan targets (exhausting each targeted faction's reachable pieces before leftover capacity spills over to another, with counts shown when multiple distinct spillover outcomes target the same factions), and last the plan that removes nothing. Choose a row to see how many pieces the local Troops, Police and terrain let you affect, what remains protected, and what the payment will do. Looking decides nothing and saves nothing. The one button pays and resolves the space at once: **Pay 2 · Assault in Havana**, or **Pay 2 · Assault removes nothing**.

A veiled space where Assault would remove nothing stays choosable: its popover holds the one plan that removes nothing, which pays the space's cost and changes nothing else (R 3.2.4). A space already assaulted opens nothing (R 3.1), nor does one nothing can pay for; its tag says why.

With the inherited cubes still in place, targeting Syndicate in Havana closes the open Casino in place. In Santiago, the Event determines whether one or two 26July Guerrillas return to Available Forces. Voluntary removal of Government cubes can reduce either city's capacity to zero, and the map follows at once.

The panel keeps what is not a place: Government's Resources and the cost per space, a DONE item for each space already assaulted, in the order paid, with what it paid and what was removed or closed, and the rows **Finish Assault**, **Resource transfer** and **Remove own pieces**, with **Back to the action choice** before the first effect.

Under Firm US Alliance, each payment costs 2 Resources and resolves that space once. Continue in any order you can afford, or choose **Finish Assault**. **Finish Assault** needs at least one paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)); until then a removal waits until Government holds 2 Resources. Government earns no Pass income. Syndicate can Pass or choose Limited Construct as 2nd Eligible.

Once Government opens Assault, **Resource transfer** lets Government give or request Resources. Pending requests keep their giver's decision across a restart. The authorized amount changes the balance available for the next space, and a blocked space turns selectable as soon as Government can pay. While a transfer is under way or removal mode is open, the map marks no space.

**Remove own pieces** opens the map's voluntary removal controls for Government. Click a marked Troop or Police stack, select a quantity and confirm to return it to Available Forces. Choose **Done** to return to Assault and inspect its removal capacity with the remaining cubes.

### Syndicate passes

Pin **Pass** to preview the balance after gaining 1 Resource, up to 49, and see the four factions’ Eligibility for card 19. Select the **Pass** button to commit. Syndicate, Directorio and 26July are Eligible. Government is Eligible if it Passed and Ineligible if it executed Assault. Pact of Caracas stays current and Sierra Maestra Manifesto stays in preview. The saved result is ready to inspect again after restarting the game.

### Syndicate chooses Construct

After Government Passes, choose **Construct · Operation**. After Government finishes Assault, choose **Construct · Limited Operation**. Click a marked city or province, or reach it with Tab and press Enter. Select **Open 1 closed Casino** or **Place 1 closed Casino** when offered, then use the **Pay 5** button. Check the payment and Casino counts before committing. The preview explains when the other plan is unavailable.

The panel shows the remaining balance and lists each payment under DONE, in order. In Operation Only, select another unpaid space or choose **Finish Construct** once a space is paid ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)). Government stays Eligible. In Limited Construct, pay in one space, then choose **Finish Construct**. Government becomes Ineligible. **Back to the action choice** is available in either Construct before the first paid space or Casino management; a Resource transfer does not close it.

Finishing makes Syndicate Ineligible for card 19. A restarted game restores the paid spaces, balance and remaining choices.

**Manage own pieces** opens the Syndicate's piece controls. Select an open Casino on the map to compare **Close 1 Casino in place** with **Return 1 Casino to Available**. Closing leaves a closed Casino in that space. Returning frees its slot and increases the Available Forces count. The popover shows changes to Control, open Casinos and the remaining Construct plans. Select a closed Casino to return it, and use the stepper when the selected group holds more than one piece. Tab reaches the group and its controls, and Enter or Space activates each control. **Cancel** or Escape closes the popover without committing. Select **Done** to return to Construct.

An unpaid Limited Construct can refuse a piece action that would leave no affordable legal payment. The popover explains when to pay first. Management stays available after payment, and a paid space remains used even when its Casino changes.

### Continue to Sierra Maestra Manifesto

After Syndicate Passes or finishes Construct, the panel shows the result and Eligibility for card 19. Select **Advance to Sierra Maestra Manifesto** to continue from that position. The Manifesto crosses to the played pile, **The Twelve** turns face up on the draw deck, and the pile counts settle at 20 and 32. 26July is 1st Eligible. Pin an option to see what the rules allow and what this build supports. Reopen the same save to resume at that decision, with the cards at rest and earlier proclamations in the public record.

Pin **Event** and select **Choose Event**. 26July executes it, and the placement decision passes through 26July, Directorio, Syndicate and Government in that order. A faction decides even if it is Ineligible for the card action.

Choose a highlighted map space where the deciding faction already has a piece. The popover names its pieces there, including a closed Casino if that is what qualifies the space. Select a mix to see what comes from Available Forces and how Control and standings would change. Select **Place these pieces** to commit. The Event places two non-Casino pieces together at no Resource cost. If the faction can place only one, the popover offers that mix with **Place this piece**. Tab reaches the same spaces, mixes and confirmation control, and Enter activates them.

Pin **Decline placement** to see who goes next, then select **Decline placement** to commit. Restarting between decisions restores the pending faction.

While 26July executes the Event, it can also pin **26July · Remove own pieces** or **26July · Resource transfer** and select the matching confirmation. In removal mode, click a marked 26July piece, preview the removal and confirm. If it was the faction’s only piece in a space, that space no longer qualifies for its placement. Select **Done · leave removal mode** to resume the pending placement. On a transfer request, the giver decides the amount or declines. Once the request is answered or withdrawn, the same faction resumes its placement.

While the Event is open, the panel lists each placement made so far under DONE, and each decline as a rule note, since it changed nothing. When the Event ends, Directorio's panel recalls them in order as rule notes and shows that 26July stays Eligible. Directorio is next as 2nd Eligible. Pin **Rally · Operation** and select the matching confirmation to open Rally. Pass and other Operations have inspection briefings.

Choose a highlighted space on the map. In Camagüey Province, placing a Base during the Manifesto gives Directorio a recruitment ceiling of two from one Base and one population, limited by Available Forces. A qualifying space without a Directorio Base offers ordinary single recruitment. Use the quantity controls inside **Recruit Guerrillas** to choose an amount, then read **If you pay**. Tab reaches the same space, quantity controls and Pay button.

Choose **Exchange 2 Guerrillas for 1 Base** when Directorio can return two Guerrillas, has a Base Available and the space has a free Base slot. If there are several mixes of Active and Underground Guerrillas, choose which to return inside the exchange row. With a Directorio Base in the space, **Turn all Guerrillas Underground** shows how many Guerrillas will change face.

During Rally, pin **Resource transfer** or **Remove own pieces** and select its confirmation. A request leaves balances as they were until the giver authorizes an amount. The giver can select **Wait** to set the request aside, and Directorio can [withdraw it](#resource-transfers): its first committed effect is a paid space or a removal, and a Resource transfer is not one. Leaving removal mode refreshes the map and the Rally procedures.

Select **Pay 1** to resolve the chosen procedure and use the space. Recruiting zero or Rallying where all Guerrillas are already Underground still costs 1 Resource and uses the space. The panel lists each payment under DONE, in order. Restarting restores the paid spaces, changed forces and remaining choices.

Pin **Finish Rally**, then select **Finish Rally** to confirm. Finish needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)). The result retains the Manifesto's placements and declines and shows Eligibility for *The Twelve*.

Select **Advance to The Twelve** to continue from that result. *The Twelve* crosses to the played pile and *Fangio* turns face up on the draw deck. 26July is 1st Eligible. Pin either Event text or another action to inspect it. This build plays the shaded Event; the other options are for inspection.

### The Twelve's shaded Event

Pin **Event · shaded** and select **Choose shaded Event**. The map highlights every space tied for the most Guerrillas, counting every faction's Guerrillas, Active and Underground, and labels each with its name and count, such as **Havana · 4**; the label of the space whose popover is open turns dark. The panel names them and the number to remove: half, rounded up. Open a highlighted space. Its popover has one row per faction and face present there. Set how many of each return with **−** and **+**; each stops at what is there and at the required total. Once the selection is complete, ON COMMIT lists what goes to Available Forces and any change of Control or standings, and a rule note says what stays and who keeps Control. **Back** discards the selection. **Remove N Guerrillas** commits it, and the pieces return to their owners' Available Forces. Tab reaches each space, each **−** and **+**, **Back** and **Remove**; Enter activates them.

A refusal, such as **Remove** before the selection is complete, stays on its slip until the next **−** or **+**. A long count or result line breaks onto a second line and moves what follows down. When the popover would not fit between the top of the map and the cards, it is drawn smaller so that all of it, **Remove** included, stays above them. In a 16:9 window that happens with four or more groups, and with three when several of its lines break. When no Guerrilla is on the map, at the selection or after 26July's own removals, no space is highlighted and the Event removes none ([local policy](local-rule-policies.md#the-twelve-with-no-guerrilla-on-the-map)): pin **Remove no Guerrillas** in the panel and confirm it.

While the Event is open, 26July is executing it, so the panel also offers **26July · Remove own pieces** and **26July · Resource transfer** (R 1.4.1, 1.5.1). Removing its own Guerrillas returns them to 26July's Available Forces and does not count toward the Event's return. If it changes which spaces have the most Guerrillas, the removal's preview says so, and after **Done** the map, the quota and the popover's rows follow the new board. A transfer request goes to its giver, who authorizes or declines, unless 26July withdraws it first; 26July then continues the Event from the balances left. Transfers close when the Event's return is committed.

Syndicate's panel then recalls the return as a rule note and shows Syndicate as 2nd Eligible. Restarting during the Event or after it resumes the same position.

### Syndicate's Pass or Construct on card 20

Syndicate may Pass, Construct without a Special Activity, or Construct with Profit. As 2nd Eligible after 26July's Event, its Construct is recorded in the Operation + Special Activity box either way ([local policy](local-rule-policies.md#the-operation--special-activity-box-after-an-event)). Rally, March, Terror, Muscle and Bribe have inspection briefings only.

Pin **Pass** to see the gain, 1 Resource up to 49, then select its confirmation. Syndicate stays Eligible, its cylinder goes to the Pass box, and Government becomes 2nd Eligible with its options for inspection. This build ends at Government's decision.

Pin **Construct · Operation** and select its confirmation to open Construct. It works as card 18's Operation Only Construct: the map highlights every City and Province that Government or Syndicate controls, each space's popover offers placing a closed Casino or opening one at Pay 5, and the preview says that a closed Casino counts for neither Control nor Syndicate's open Casinos. Each space is paid once, and **Resource transfer** and **Manage own pieces** stay available. Choose **Finish Construct** when done, after at least one paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)).

Pin **Construct · with Profit** instead to Construct with Profit. The panel then also offers **Use Profit**, before the first paid space, between spaces or after the last (R 4.1). It opens Profit mode and pauses Construct until Profit is committed or left. Profit takes one side or the other (R 4.5.1), and the panel's switch states each side's reach: **Place Cash · N spaces** and **Close · up to +X**. Profit mode opens on Place Cash where it can place Cash, else on Close. Switching sides clears the other side's selection.

- **Place Cash:** the map highlights each space with an open Casino where Profit can place Cash, and tags each other open-Casino space with its reason, such as "Pinar del Río: no Guerrilla or cube". A highlighted space's popover lists one row per Guerrilla or cube group there, naming the faction that would own the Cash. Its button selects that piece. Choosing another piece in the same space replaces the selection. Select one or two spaces, then commit **Profit · Place N Cash**.
- **Close:** each open Casino and each Syndicate Cash on the map carries a **+3** tag. A click on a tag adds it to the selection or drops it. Commit **Profit · Close N Casinos (+X)**: the chosen Casinos close and the chosen Cash returns to Available, for +3 Resources each, to at most 49.
- The panel lists the paid spaces under DONE, the selection, each item removable by its row, and under ON COMMIT the outcome: who would hold each Cash and Cash Available, or Syndicate's Resources (with the cap when it applies), open Casinos, Control and standings that would change. The commit applies the whole selection at one moment, and Profit is used for this action. **Leave Profit mode · nothing done** returns to Construct with Profit still unused.
- The keyboard reaches the same spaces, rows, tags and controls with Tab and Enter.

In **Manage own pieces**, the popover of a Syndicate group holding Cash offers its pieces holding none, if any, and the Guerrilla holding the Cash. Returning that Guerrilla names where its Cash goes (R 4.5.2): every other Guerrilla or cube in the space, of any faction, each naming who would own the Cash, and **Remove the Cash to Available**. It warns when no Syndicate Guerrilla would stay, since a transfer then gives the Cash away. Choose a row to see its preview, then **Remove**: the piece returns and its Cash moves at one moment. **Transfer Cash**, moving Cash otherwise, is listed for inspection only ([local policy](local-rule-policies.md#voluntary-cash-transfers)).

Profit needs Construct in at least one space (R 4.1): after Profit commits, **Finish Construct** waits for a paid space ([local policy](local-rule-policies.md#profit-before-construct-on-card-20)). Closing a Casino can take Control away from Syndicate, and Construct then refuses that space with the reason.

Finishing Construct (with or without Profit, after at least one paid space) ends card 20. The panel lists under DONE what Construct and Profit did, the box recorded and Eligibility for card 21: 26July and Syndicate are Ineligible, Directorio and Government Eligible. Select **Advance to Fangio** to continue from that result (Syndicate's Pass still stops on card 20 at Government's 2nd Eligible decision). Restarting during Construct or after it resumes the same position.

### Fangio (card 21)

**Advance to Fangio** moves *Fangio* (card 21) to the played pile and reveals *Raúl* (card 22, showing its inactive Insurgent Capability and Government Momentum alternatives) on the draw deck, with piles at 22 and 30. Because 26July and Syndicate acted on card 20, Government is 1st Eligible and Directorio is 2nd Eligible. Government may execute either text of *Fangio*; Pass and its Operations and Special Activities are listed for inspection.

- **Event · unshaded:** pick a City on the map (Provinces and Economic Centers are excluded). Its popover previews the shift toward Active Opposition (1 level, or 2 levels if any 26July piece is there, bounded at Active Opposition; a City already at Active Opposition stays choosable with no shift and a rule note explaining why) and any standing changes. Confirming commits the shift, records Government's Event and hands card 21 to Directorio.
- **Event · shaded:** pick up to two distinct spaces with any Casino (open or closed) on the map; refused Casino spaces show a reason callout beside the space. Each highlighted space's popover offers opening 1 closed Casino for free (0 Resources) or placing 1 Cash Available with a chosen Guerrilla or cube (owned by that piece's faction, with no Profit income). Editing, replacing or removing selections in the panel changes nothing until **Fangio · ...** (or **Resolve Fangio · no effect** when no Casino space can resolve under R 5.1.3) commits them at once, records Government's Event and hands card 21 to Directorio.
- **Side decisions during either Event text:** while *Fangio* is unresolved, Government retains **Resource transfer** (R 1.5.1, with the giver deciding every request) and **Remove own pieces** (R 1.4.1). Returning a Government Troop or Police cube holding Cash moves its Cash — including stacked Cash — immediately to any other Guerrilla or cube in that space or back to Available (R 4.5.2). If a removal eliminates a holder already selected for shaded *Fangio*, the commit is refused without partial effect until Government replaces or removes the obsolete selection. While any Cash is held on the board, **Transfer Cash** is listed for inspection only ([local policy](local-rule-policies.md#voluntary-cash-transfers)).

At Directorio's 2nd Eligible handoff, the panel recalls Government's committed Fangio result and offers **Pass** and **Rally · Operation**, with March, Attack, Terror, Subvert, Ambush and Assassinate (and **Transfer Cash** when Cash is held) listed for inspection:

- **Pass:** grants +1 Resource up to the 49-Resource cap (R 1.8, 2.3.3), records Directorio in the Pass box, keeps Directorio Eligible, and settles card 21 with Eligibility adjusted once for card 22 (*Raúl*, R 2.3.7).
- **Rally · Operation:** opens ordinary paid Rally (without a Special Activity) on the map (R 3.1, 3.3.1), using the same Neutral/Passive space selection, 1-Resource cost per space, single or Base-limited recruitment, Base exchange, flip recovery, side decisions (**Resource transfer** and **Remove own pieces**), and [executed-space](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space) / [Back and withdrawal](local-rule-policies.md#leaving-directorios-paid-rally-on-cards-17-19-and-21) policies as card 19. When no Cash is held on the map, **Finish Rally** settles card 21 directly (recording no Sequence of Play box and marking Government and Directorio Ineligible while 26July and Syndicate return to Eligible for *Raúl*).
  - **Cash during Rally (R 4.5.2):** flipping Active Guerrillas Underground carries every Cash marker with them and preserves Directorio ownership. Voluntarily removing a Cash-holding Guerrilla moves its Cash to any surviving Guerrilla or cube in the space or back to Available. Exchanging Guerrillas for a Base distinguishes Cash holders from non-holders, steps through Cash destination selection for each returned holder, returns to the payment preview showing destinations and resulting ownership, and commits payment, returns, Base placement and all Cash movements atomically.
- **Launder after paid Rally (R 2.3.6):** when at least one space was paid (including a paid no-effect procedure) and any faction holds Cash on the map, **Finish Rally** closes the payment step and opens the pending Launder decision before Eligibility adjusts. Inspect the applicable own-faction and/or other-faction Cash Launder options (explaining the free additional Limited Operation and its Construct exclusion, R 3.3.5), then confirm **Finish without laundering** to settle card 21 while leaving all Cash with its current holders. Taking Launder and another faction's authorization of its Cash stay outside the executable choices.

Once card 21 settles, proclamations close for *Fangio*. Select **Advance to Raúl** as the human host, even if an agent holds a faction seat. Restarting mid-Event, at the handoff, during Rally, or after card 21 settles resumes the same position.

### Raúl (card 22)

*Raúl* becomes current, revealing *Radio Rebelde* in preview, with 23 cards played and 29 in the draw deck. 26July is 1st Eligible and Syndicate is 2nd Eligible. Government is Ineligible, and Directorio stays Eligible if it Passed on *Fangio*.

**Pass** gives 26July 1 Resource up to 49 and preserves its Eligibility for the next card. Syndicate then becomes 1st Eligible. It can inspect Pass, either Event text, and its Operation and Special Activity options. The build stops at this open decision on *Raúl*. Both lasting effects are inactive. Restarting resumes the saved decision.

Select **Rally · Operation** to play without a Special Activity.
Choose a Neutral or Opposition City or Province on the map. Its popover shows
the 1-Resource payment and the effects before you commit. With a 26July Base
there, recruitment can use up to twice the number of Bases plus twice the
population, limited by Available Guerrillas. The popover also shows the
applicable Base exchanges and the option to turn Guerrillas Underground.
Resource transfers and own-piece removal update the available procedures.
Turning a Guerrilla Underground carries its Cash with it. When a removal or
Base exchange returns a Cash holder, choose a surviving Guerrilla or cube
in the same space or return the Cash to Available. The exchange preview shows
the payment, pieces and resulting Cash ownership together before you commit.

**Finish Rally** needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)) and earns no Pass income. A
space paid for zero recruits still costs 1 Resource and counts. After a payment, if any faction holds Cash,
**Finish Rally** opens Launder for inspection. **Finish without laundering**
leaves the Cash with its current holders. With no Cash held,
**Finish Rally** goes directly to the handoff. Each finish records Operation Only.
Syndicate then becomes 2nd Eligible and can **Pass** (+1 Resource up to 49,
keeping Eligibility), choose **Construct · Limited Operation**, or inspect its
other Limited Operations in one space. If Directorio Passed on *Fangio*,
Syndicate's Pass skips Ineligible Government and hands Directorio the open 2nd
Eligible decision (Pass and Limited Operation for inspection, Eligibility
adjustment pending). If Directorio rallied on *Fangio*, Syndicate's Pass settles
*Raúl* once so only 26July is Ineligible for the next card. With **Construct ·
Limited Operation**, Syndicate chooses one Government- or
Syndicate-controlled City or Province on the map (by pointer or keyboard) to
open a closed Casino or place a closed one for 5 Resources; funding, **Back to
the action choice**, outgoing transfers and **Manage own pieces** follow the
same Limited Construct policies as card 18 ([leaving Limited
Construct](local-rule-policies.md#leaving-limited-construct-on-card-18) ·
[partial funding](local-rule-policies.md#partial-funding-for-limited-construct)).
With no Cash held on the map,
**Finish Construct** records Limited Operation and settles *Raúl* once after
either *Fangio* history so Government and Directorio are Eligible and 26July and
Syndicate are Ineligible for card 23. When Cash is held on the map after payment
on *Raúl*, **Finish Construct** closes Construct's payment step and opens the
pending R 2.3.6 Launder decision so Syndicate can inspect applicable own- or
other-faction Cash Launder options (and **Transfer Cash** for inspection) and
explicitly choose **Finish without laundering**, leaving every Cash marker with
its current holder before adjusting Eligibility for card 23. In every outcome
*Raúl* stays current and *Radio Rebelde* remains in preview. Restarting resumes
the saved Rally, handoff, pending request, paid Construct or settled position.

## Handing a faction to an agent

An external Claude Code or Codex session can play a faction for you. The four cards along the bottom say who plays each faction ([SEATS.md](../art/atlas/SEATS.md)). **Hand over** gives a faction to an agent, **Copy its line** copies the one line to [paste in its session](#opening-a-session), and **Take back** makes it yours again. F1 to F4 hand Government, 26July, Directorio and Syndicate over and take them back too. A session joins on the game's socket, by default `cuba-libre-players.sock` in `$XDG_RUNTIME_DIR`, or where you launched with `--player-socket`. The game starts no session.

- **One session plays one faction.** A faction nobody joined as waits and never acts. A silent agent's card and panel say for how many minutes it was not heard from; nothing moves for it until it does, or you take its faction back. As it joins, a session is given its faction's seat brief: its objective and standing, its forces, its actions under the rules and which of them this build plays, and its rivals' standings. The brief gives no advice and tells nothing that faction may not know.
- **While an agent's faction decides,** the panel says whose decision it is and its options can be read and not chosen; the map, with its popovers, the cards and the standings too. You turn the card yourself, whichever factions you play.
- **The line to copy** stays on its sheet until a session joins, you take the faction back, you press Escape or you click the map.
- **An agent's choice waits** for a card or the Kidnap die to come to rest and for a landed die to show its result for 2 seconds (Continue ends that sooner). A popover, a pinned or opened briefing, a pinned card tag, a due or open [edition](#the-newspaper), the transfer modal while it asks you to decide, an open proclamation composer and an open Broadsheet also hold the choice. If you decide first and the match moves on, the agent chooses again.
- **Transfer requests** go to whoever plays the giver. An agent that asked can [withdraw its request](#resource-transfers) while you, as the giver, decide, and so can you while an agent does.
- **Alberto Bayo’s free Rally** has two executing factions, 26July and the one that executes the Event, unless 26July executes it itself. When you play the Event’s faction and an agent plays 26July, your own transfer and removal stay on the panel while 26July chooses its Rally. When an agent plays the Event’s faction, it reads in its view that it has the same two choices, but it is not called for them. While one faction’s transfer or removal is open, the other can only answer a request put to it.
- **The socket's path:** `$CUBA_LIBRE_PLAYER_SOCKET`, when it is set, replaces the default for the game and for `cuba-player` alike, and without `$XDG_RUNTIME_DIR` the default is in the temporary directory. `--player-socket` overrides both for the game.
- **Taking a faction back** ends its session and cancels its pending choice. Use F1 to F4 when a page covers the seat card.
- **Save · quit** ends every session. After a relaunch you play all four factions. The same decisions produce the same game position whoever made them.

### Opening a session

1. Once for each computer, and again when you update the checkout, run `cargo build --locked && cargo run --locked --bin cuba-tools -- player-folders`. It installs the session's program, `cuba-player`, and writes two folders, `claude-code` and `codex`, in `${XDG_DATA_HOME:-$HOME/.local/share}/cuba-libre-unfolded/player`. Each holds the [player instructions](player-instructions.md) and that tool's permission for that program alone. The paths of the data directory, the checkout and your home directory may hold only ASCII letters, digits, `/`, `.`, `_` and `-`. A file the command did not write is refused and named, notes aside: look at it, then remove it.
2. Open a fresh terminal for each faction you want an agent to play. Run either launch command printed by `player-folders`. It changes to the installed player folder and starts Claude Code or Codex there. Either tool can play any faction. It asks once whether it may trust the folder.
3. In the game, hand the faction over, copy its line and paste it there. One session plays one faction; open another for the next, in the same folder.

- **Waiting costs nothing.** A session waits inside one command until its faction decides ([ADR 0004](adr/0004-agent-sessions-are-woken-and-do-not-poll.md)). Keep a Codex window open and its turn running: an interrupted turn is not woken until you type.
- **What a session may read.** The game tells it what its faction may know, and its instructions tell it to read nothing else. Claude Code's file tools are also denied the checkout, the saves directory beside the player folder, and the saves directory in the README launch command. A save elsewhere can still be read. Codex cannot be denied a file without losing the permission for its program, so there the instructions are all that keeps a session from the save, which holds the dice and the deck. Your own instructions for every session (`~/.claude/CLAUDE.md`, `~/.codex/AGENTS.md`) and your MCP servers reach a player too.
- **What a session may do.** Codex's sandbox writes only its own folder, and nothing is escalated; an option on its command line can undo that. Claude Code runs no command but `cuba-player` where its sandbox cannot start, as on an Ubuntu that restricts user namespaces, and needs `bubblewrap` and `socat`; in `auto` mode its file tools may write elsewhere if its approval model agrees. In the measured sessions the tools refused writes to the protected files that were tried, including the client program. The checks did not cover `.agents`, `.claude.json` or `AGENTS.md`. [The shared library](https://github.com/joeloverbeck/unfolded-tabletop/blob/cb5c74a184339c39dc555608c92468a1193026b7/agent-players/src/folder.rs) says what was measured.

## The newspaper

When a faction you do not play completes an action, an edition of *El Correo de la Isla* opens over the table and says what changed ([NEWSPAPER.md](../art/atlas/NEWSPAPER.md)): the faction, the action and the spaces, the pieces, Resources, Support and Opposition, Control, markers, standings, eligibility and a die roll. The game writes it from the committed result. One opens partway when you must decide inside another faction's action, such as on a Transfer request or a Rally, and the next one tells only what followed. There is none for a faction you play. A faction that changes hands during its action is told from where it became an agent's, and one you take back is yours from your first decision for it. Until then nothing its agent did is lost: the next edition tells it if you hand the faction over again, or if agents end the action.

- **It opens** once the pieces and the die have come to rest; a hover or the camera does not delay it. While it is open, your controls, the camera and the keys beneath it do nothing, and an agent's next choice waits. F1 to F4 still hand factions over and take them back. A decision you make before it opens is refused with a notice, and nothing is decided.
- **Putting it away** takes a click anywhere, Escape, Enter or Space, and decides nothing. A long edition continues on a second page: Left and Right turn it.
- **Reading it again:** the pile beside the Propaganda pips holds the current card's editions. Click it, or Tab to it and press Enter, for the latest. With more than one, each has a tab under the folio line: click one, or press Tab for the next. The pile goes when you turn the card.
- **Editions are not saved.** One you had not read when you quit is not shown again.

## Read faction proclamations

A faction player's publication opens as a public Broadsheet. Read the issuer, card and the faction's own words. **Return to choice**, Escape, Enter or Space acknowledges it. If another proclamation is waiting, **Next proclamation** opens it in publication order. You can return to the table with later proclamations still unread. While the page is open, agent choices wait. Your pending decision and keyboard focus resume when you return to the table.

Select **Take back** on a faction's seat card while reading to reclaim it and cancel any choice that its agent submitted while the reader held moves.

Select **Proclamations** or press R to reread the public record. Use the previous and next buttons or Left and Right to browse it. If a proclamation extends below the reading area, use the wheel or Up and Down. The factual newspaper reports committed actions under its own masthead.

Reopening a match restores the public record and its unread count. **Proclamations** opens the first unread document, or the first in the record if all have been read. A proclamation you publish is already read. If the table cannot save an acknowledgement, the document stays open so you can retry.

## Camera and keys

| Input | Effect |
|---|---|
| Right-drag | Orbit over the map |
| Wheel or `+`/`-` | Zoom |
| `W` `A` `S` `D` | Pan |
| `Home` | Restore the map framing; also brings back hover tags that extreme framing hid |
| `Tab`, `Shift+Tab` | Move focus through options, steps and controls, then the spaces the open decision offers on the map (selectable, then blocked, then no effect, then those nothing can pay for) and an open popover's rows and button, then the marker supply, the four Available Forces rows, Draft dispatch when available, the current and the preview card, the two piles, the card's editions, the seat cards' buttons and Save · quit. A reopened edition turns to the card's next one |
| `P`, `R` | Open the proclamation composer or public archive |
| `Enter`, `Space` | Acknowledge an open Broadsheet, put an edition away, land a moving card, or activate the focused control. A dark line marks the button, row or option that Enter would press. In the transfer modal that is the main button until Tab reaches another control. A focused space, card, pile, marker supply or Available Forces row shows its tag. [Focus mark](../art/atlas/FOCUS-MARK.md) |
| `Left`, `Right` | Browse proclamations in an open Broadsheet, turn an open edition's pages, or orbit the map |
| `Up`, `Down` | Scroll an open Broadsheet or orbit the map |
| `F1`, `F2`, `F3`, `F4` | Hand Government, 26July, Directorio or Syndicate to an agent, or take it back ([above](#handing-a-faction-to-an-agent)) |
| `Escape` | Acknowledge an open Broadsheet, keep the current draft and close the composer, put an edition away, close a card tag or the sheet with a seat's line, unpin a briefing, cancel an open transfer, or close a tag or popover. A space popover closed from the keyboard leaves focus on its space |

The camera answers wherever the pointer is over the map. A scroll, a drag or a click on a panel stays with that panel: it neither moves the camera nor reaches the space beneath. The transfer modal, an open edition and an open Broadsheet take camera input while open.

## Saving and quitting

Every decision is saved as it is made. Reading, previews, camera moves and cancelling have no effect on the match. Reading cards never undoes an effect or rerolls.

**Save · quit**, in the bottom-right corner, closes the game. Hover it, or focus it with Tab, for its tag; click it, or press Enter on it, to quit. Relaunching with the same `--save` resumes that record, including an open Kidnap, a landed die and a pending request. A card that was still moving when you quit is already played: the cards lie at rest and nothing is replayed. README covers recovering a damaged save.

**Notices.** A slip above the seat cards and Save · quit says why a decision or a control was refused, shows an error such as a save changed in another session (reload before continuing), and before the match opens says that the assets are loading and no save has been created, or why launch stopped. A decision that succeeded shows no slip: its result is on the map, the ledgers and the Sequence of Play track. Click the slip to dismiss it; the next notice replaces it. The loading state and a launch error stay until the match opens or you quit ([MAIN-VIEW.md, "Save · quit and the notice slip"](../art/atlas/MAIN-VIEW.md#save--quit-and-the-notice-slip)).
