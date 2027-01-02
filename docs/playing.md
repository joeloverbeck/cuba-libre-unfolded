# Playing this build

What you can do in the current build and how to operate it. [README](../README.md) says how to build and launch it. It names a rule effect only where you need it to operate the build; the in-game briefings and the [rules baseline](research/rules-baseline-and-candidates.md) are the rules authority. It does not describe the visuals: each selected design's spec in [`art/atlas/`](../art/atlas/) covers those. Rule interpretations this project made are in [local-rule-policies.md](local-rule-policies.md). An agent driving the build reads [the seat reference](agents/seat.md) instead.

## What the task covers

The app opens a new game: the printed Standard Deployment, with a deck that a new seed shuffles ([the shuffled deck](#the-shuffled-deck)). On each card the Eligible factions decide in the printed order, and what each may do comes from its role and from what was done before it (R 2.3.2 to 2.3.7), whatever the card:

- **1st Eligible:** Pass, the Event, or an Operation, with a Special Activity if desired.
- **2nd Eligible after an Operation:** Pass or a Limited Operation, and the Event too when the Operation had a Special Activity. A Limited Operation takes one space, or one destination that its pieces may reach from several spaces, and no Special Activity (R 2.3.5).
- **2nd Eligible after the Event:** Pass or an Operation, with a Special Activity if desired, recorded in the Operation after the Event box.
- **After a Pass,** the next Eligible faction has the same choices. Each Pass earns its own income (+3 Resources for Government, +1 for the others, capped at 49; R 1.8, 2.3.3) and keeps the faction Eligible.

**Operations and Special Activities on every card**

| Faction | Operations | Special Activities |
| --- | --- | --- |
| Government | [Train](#governments-train), [Garrison](#governments-garrison), [Sweep](#governments-sweep), [Assault](#governments-assault) | [Transport](#transport-with-governments-operations), [Air Strike](#air-strike-with-governments-operations), [Reprisal](#reprisal-with-governments-operations) |
| 26July | [Rally](#26julys-rally), [March](#march), [Attack](#attack-and-ambush), [Terror](#terror) | [Infiltrate](#infiltrate-with-rally-or-march), [Ambush](#attack-and-ambush), [Kidnap](#kidnap) |
| Directorio | [Rally](#directorios-rally), [March](#march), [Attack](#attack-and-ambush), [Terror](#terror) | [Subvert](#subvert-with-directorios-rally-or-march), [Ambush](#attack-and-ambush), [Assassinate](#terror) |
| Syndicate | [Rally](#syndicates-rally), [March](#march), [Terror](#terror), [Construct](#syndicates-construct) | [Profit](#syndicates-profit), [Muscle](#syndicates-muscle), [Bribe](#syndicates-bribe) |

All four factions can [Launder](#launder) during a paid Operation without a Special Activity, even a Limited Operation. Choose it before finishing the Operation.

Resource transfers and voluntary removals are open while a faction executes, Syndicate's Casino management included. These Events are playable wherever a faction may take the Event: both texts of *Alberto Bayo* (card 17), whose shaded text keeps 26July Ineligible through the next card, even if 26July Passed; the [*Sierra Maestra Manifesto*](#sierra-maestra-manifestos-event) (card 19), which keeps the faction that executes it Eligible; the shaded text of [*The Twelve*](#the-twelves-shaded-event) (card 20); and both texts of [*Fangio*](#fangios-event) (card 21).

**Not built yet** marks every other Event and *The Twelve*'s unshaded text.

### The prepared test position

Tests, and saves written for them, can begin at a prepared position instead: 26July's decision on card 17, with *Pact of Caracas* as the preview and 0 Resources for 26July. Its cards then follow in order and it ends with card 23. They play there as in any deck. The app never opens this position by itself: write such a save with `cuba-tools replay-save` without `--standard`, and launch on it.

## The shuffled deck

The deck holds the 48 Events; the four Propaganda cards are not in it yet ([local policy](local-rule-policies.md#the-shuffled-deck-of-this-build)). To play a deck you can name, write the save with its seed first and then launch on it, with `<N>` a seed of your choice:

```sh
cargo run --locked --bin cuba-tools -- replay-save /absolute/path/to/shuffled.json --standard --seed <N>
scripts/play --save /absolute/path/to/shuffled.json
```

- **An Event that is not built** is listed for inspection only. Its own text is on the card's picture: hover the card to read it.
- **After the last card** the draw deck is empty and no card lies in the preview's place. Once that card settles, the panel says that the game has ended. It names no winner, since the Propaganda rounds that decide one are not built.

## Reading the table

- **Map:** the map fills the window, and every panel lies over it ([MAIN-VIEW.md](../art/atlas/MAIN-VIEW.md)). **Home** shows all thirteen spaces clear of every panel.
- **Spaces:** hover a space, its pieces or a count for a tag that names what kind of space it is: a City, a Province with its terrain (Forest, Grassland or Mountain), or an Economic center. A city's or province's tag adds its Control, political opinion and population contribution ([STATUS.md](../art/atlas/STATUS.md)), and an Economic center's its Economic value. While Terror, Rally or Assault offers spaces, the tag ends with a line saying why the space is in its state: what would open it, why nothing can act there, that Terror is owed there, or what the space already paid. When the panel asks you to choose on the map, click a highlighted space to open its choices. For example, choose a Sweep destination there or select the piece that will pay for another faction’s Launder.
- **Victory standings:** the four emblems at the top show official victory margins. Hover one for its calculation, contributions and conditions ([VICTORY.md](../art/atlas/VICTORY.md)). While a space or piece popover is open the popover wins: hovering a score opens no tooltip until the popover closes. Zero is the threshold, and a positive Government margin still requires every City at Active Support. No Propaganda victory check runs in this build.
- **Top display:** Aid and the US Alliance at top left; each faction's Resources and the Cash supply at top right. Hover any of them for what it does and what it costs ([TOP.md](../art/atlas/TOP.md)).
- **Marker supply:** in the top band between the US Alliance track and the standings, the number of Terror and Sabotage markers available, of 20 (R 3.3.4). Each Terror places one, so the number falls by one; a hovered or pinned preview leaves it as it is ([TOP.md](../art/atlas/TOP.md#the-marker-supply) shows how it is drawn, at 0 too). It is the one place the count is shown. Hover it, or focus it with Tab, for its tag: the Terror and the Sabotage markers on the map and the number available of 20, that Terror places no marker when all 20 are on the map, and that Civic Action, Agitation and the Reset Phase return markers. It closes when the pointer or focus leaves.
- **Available Forces:** the ledger left of the Resources ledger gives, on each faction's row, the pieces it can still place (R 1.4.1): Troops, Police and Bases for the Government, Guerrillas and Bases for 26July and Directorio, Guerrillas and Casinos for the Syndicate, each kind drawn as its piece with its count. A kind with none left keeps its piece, dimmed, beside "0". The counts are the committed match's: a hovered or pinned preview leaves them as they are ([AVAILABLE.md](../art/atlas/AVAILABLE.md)). Hover a faction's row, or focus it with Tab, for its tag: each kind as "3 of 15 · 12 on the map" (Available, of the faction's pieces of that kind, and how many are on the map, a closed Casino included), then the rule that pieces are placed only from Available Forces and that a faction executing may return its own pieces. It opens left of both ledgers and closes when the pointer or focus leaves.
- **Sequence of Play.** The panel at the left, over the sea west of the island, shows the card's printed faction order, starting Eligibility and live `1st` / `2nd` role ribbons above, and a chronological record of completed actions below. Hover a completed row or reach it with **Tab** to see its full Sequence of Play category and what it allowed the next faction to do. When the card settles, the upper roster names the preview card and spells out Eligible or Ineligible for each faction (R 2.3.7), while the completed action record stays visible until you advance. [Eligibility layout](../art/atlas/ELIGIBILITY.md)
- **Cards:** the two piles at the bottom left are the played pile, with the current card face up on top, and the draw deck, with the preview card face up on top (R 2.2). Each pile is as thick as its cards, and the disc on it gives their number: the played pile's counts the current card and the draw deck's the preview, so at rest the two make the whole deck (48 in the [shuffled deck](#the-shuffled-deck), 52 in the prepared position); a played card crossing between them is in neither. The pips beside them show how many of the four Propaganda cards have been played; the prepared position's deck ends at the fourth. The piles stay in place while the map moves ([main view](../art/atlas/MAIN-VIEW.md#the-card-piles)).
- **Card tags:** hover the current or the preview card on its pile, or focus it with Tab, for its tag: the face at reading size, its number and title, whether it is the current card or the preview, the faction order, the kind of Event, where the Event stands, any lasting Capability or Momentum, and the rule references ([CARD-TAG.md](../art/atlas/CARD-TAG.md)). Click the card (or press Enter on it) to keep the tag open; Escape closes it.
- **Piles:** hover a pile (its count disc, its side or its caption), or focus it with Tab, for the pile's tag ([PILE-TAGS.md](../art/atlas/PILE-TAGS.md)). The played pile's tag lists every card played, most recent first, by number and title, with the current card marked and the Propaganda cards in bold, and counts the Propaganda cards played; a long list runs into columns. The draw deck's tag gives its count with the preview, the cards face down, the Propaganda cards left and how soon the next can come. That last figure assumes the deck was prepared with exactly equal piles of 12 Events ([local rule policies](local-rule-policies.md#next-propaganda-assumes-equal-piles)). In the shuffled deck the tag says instead that no Propaganda card is in it. The order of the face-down cards is never shown.
- **Faction names:** running text, such as a briefing or a refusal on the notice slip, names factions by their emblems ([VICTORY.md, "Inline text emblems"](../art/atlas/VICTORY.md#inline-text-emblems)).

## Choosing an action

Hover an option, or focus it with Tab, to open its briefing beside the panel: what it does, why a faction takes it, its cost, what the next faction may do and the rule reference ([CHOICE.md](../art/atlas/CHOICE.md)). Click an option (or press Enter on it) to pin its briefing. The button at the panel's foot commits only the pinned option.

- **Pass** earns the faction its Pass Resources and keeps it Eligible, and hands its role to the next Eligible faction (R 2.3.3).
- **An Operation** makes the faction the executing one until it finishes. Until the first real effect, **Back to the action choice** returns to its menu.
- **A Resource transfer** is not such an effect: it stays when you go back, and you may then Pass or take the Event.

### Choosing a space on the map

An Operation's spaces are chosen on the map, and only there. A line in the panel sends you to it.

- **What the map marks:** each space is selectable, blocked (something you can do in this action would allow it), unpayable (only its cost stops it, and nothing here can pay) or not involved ([HIGHLIGHTS.md](../art/atlas/HIGHLIGHTS.md)). Hovering a space shows its tag. Click any of them but a not-involved one to open its popover, which lists every action there with its preview and the one button that acts.
- **Previews:** the rules authority computes a preview on a copy of the match. Reading one changes nothing, including randomness.
- **With the keyboard:** Tab past the panel's controls reaches the selectable spaces, then the blocked ones, then the unpayable ones, each focused space showing its tag. Enter or Space opens its popover, or closes it, as a click does. Tab then reaches the popover's rows and its button: Enter on a row shows its preview, and Enter on the button commits. Escape closes the popover and returns to its space.
- **A blocked space's popover** gives the reason and what would open the space, such as "Request a Resource transfer".

## 26July's Rally

**Rally** is unavailable while every City and Province has Support, since 26July then has no space to Rally in (R 3.3.1). Otherwise it opens 26July's paid Rally: choose a Neutral or Opposition City or Province on the map, and its popover shows the 1-Resource payment and the pieces before you commit. Spaces at Support and Economic centers are excluded, each with its reason in the space's tag. A space that 26July cannot pay for says that it needs 1 26July Resource: use **Resource transfer** to ask another faction, which authorizes any amount up to its limit, declines or waits. A space with a 26July Base takes up to twice its Bases plus twice its Population: four Guerrillas in Sierra Maestra at the start. Each space can be paid once. Transfers and **Remove own pieces** update the spaces and their procedures.

Before the first paid space or removal, **Back to the action choice** returns to 26July's menu and withdraws a pending request; a Resource transfer does not close it and stays ([local policy](local-rule-policies.md#leaving-26julys-paid-rally)).

**Finish Rally** needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)); it earns no Pass income. As 1st Eligible, it leaves the 2nd Eligible faction Pass or a Limited Operation, and Infiltrate opens the Event too (R 2.3.4).

## March

26July, Directorio and Syndicate March on any card, in any role (R 3.3.2).

Choose **March**, then choose an origin and an adjacent destination on the map. In the destination popover, adjust the numbers of Underground and Active Guerrillas—separately for Guerrillas holding no Cash and each Cash amount when any hold Cash (R 4.5.2)—and confirm **Plan move**. The panel lists the group under [PLANNED](#reading-results), with the faces its Guerrillas arrive with and any Cash they carry. Choose another origin or finish, or remove a planned group and select it again. A Limited March can move Guerrillas from several origins into one destination.

**Finish March** shows the total cost and commits the moves together; Cash moves with its Guerrilla into any legal destination (economic centers included) and stays with it if the group Activates (R 4.5.2). Each City or Province costs 1 Resource even if several groups enter it, and an EC costs 0. If the faction cannot pay, request Resources before finishing. A selected group is counted once and only Guerrillas already in an origin can be selected. A restart of this build restores the current plan. Returning a piece to Available Forces clears the plan, and transferring Cash onto or off the marching faction's Guerrillas (or Profit adding or removing Cash on Syndicate's) drops planned groups from that origin so you can select the remaining Guerrillas again. See the [commitment policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space).

## Infiltrate with Rally or March

Choose **Infiltrate** while 26July is executing Rally or March. In a Limited Operation it is listed refused (R 2.3.5). Choose a highlighted space on the map, then use its popover to remove or replace the eligible Government cube. The popover shows the change before confirmation. Infiltrate is available once. If used before the first Operation space, finish that space before ending the Operation. Fund a first paid Rally space before committing early Infiltrate. An early Infiltrate must leave a March that 26July can pay for, which may be that of the Guerrilla it places. Cash that the cube held goes to a 26July Guerrilla there unless Government [gives it to another piece](#cash-of-a-removed-piece).

To move first during March, confirm **Move groups before Infiltrate**. The confirmed groups move and count against their destinations once. March stays open so you can choose Infiltrate on the changed board, plan any remaining groups, or finish. A Guerrilla that has already moved cannot move again. Finish after Infiltrate to leave the 2nd Eligible faction Pass, a Limited Operation or the Event.

## Attack and Ambush

26July or Directorio chooses **Attack**, then a space on the map where it has a Guerrilla and another faction has a piece. The space's popover pays 1 Resource for it. The panel then takes the space through its steps, and only then offers the next one:

- **Roll for Attack** Activates all the faction's Guerrillas there and rolls one die. It succeeds on their number or less.
- **Ambush** stands beside the roll while the space has an Underground Guerrilla. It Activates one of them and succeeds without a roll. One space of an Operation can have it, and a Limited Operation none (R 2.3.5).
- **Removals.** After a success, choose up to two enemy pieces, one after the other. You may take none with **Remove nothing here**, or stop after one with **Remove no more here**. A second piece comes from the same faction while that one has another that you can take. Otherwise it may be another faction's ([policy](local-rule-policies.md#how-many-pieces-attack-removes)). The panel shows the pieces themselves: those that you can remove by owner, to click, and below them those that you cannot, with the reason. Pieces that hold Cash stand apart from those that hold none, and a removed one's Cash goes to one of your Guerrillas there unless its owner [gives it to another piece](#cash-of-a-removed-piece).
- **The captured goods.** A roll of 1 or an Ambush places an Available Guerrilla once the removals are done. With none Available, the panel says so: return one of your Guerrillas from the map first (**Remove own pieces**), or place none.

**Finish Attack** opens once a space is resolved. Until you pay for the first one you can go back to the action choice, and a piece returned before that keeps a space and its Resource for the Attack ([local policy](local-rule-policies.md#committing-a-voluntary-removal-before-paying-for-attack)).

## Directorio's Rally

Choose a Neutral or Passive City or Province on the map, pay 1 Resource there, and place a Guerrilla, replace 2 Guerrillas with a Base, or, where Directorio has a Base, recruit up to its Bases plus the Population or flip its Guerrillas Underground. Active Support, Active Opposition and Economic centers are excluded, each with its reason. While they leave no space at all, Rally is unavailable, unless Subvert can first set a Province that Directorio Controls to Neutral. **Resource transfer** and **Remove own pieces** stay open while Directorio executes, except that a removal waits for that Subvert. It has three roles (R 2.3.4–5):

- **1st Eligible:** **Rally · Operation** in any number of affordable spaces, with optional [Subvert](#subvert-with-directorios-rally-or-march). **Finish Rally** needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)); without Subvert it records Operation Only.
- **2nd Eligible after the Event:** **Rally · Operation** in any number of spaces, with optional Subvert. It is recorded in the Operation after the Event box (R 2.3.4), and Finish settles the card.
- **2nd Eligible after an Operation:** **Rally · Limited Operation**, in exactly one space. After its payment the map offers no other space and marks each "Limited Rally: 1 space"; **Finish Rally** needs that payment (its hint names "Pay for one Rally space"), records it and settles the card.

Before the first paid space, removal or Subvert, **Back to the action choice** returns to Directorio's menu ([local policy](local-rule-policies.md#leaving-directorios-paid-rally)); a Resource transfer does not close it, in a Rally or a Limited Rally, and stays. A Limited Rally follows the [Limited Rally policy](local-rule-policies.md#limited-rally).

When Directorio's Rally settles the card, its panel lists the paid spaces, the recorded box and each faction's Eligibility for the next card, and recalls what the 1st Eligible did.

## Terror

26July, Directorio or Syndicate chooses **Terror**, then a space on the map where it has an Underground Guerrilla (R 3.3.4). The space's popover shows the result and has the one button that acts. Each Terror Activates one of those Guerrillas:

- **In a City or Province** it costs 1 Resource, places a Terror marker and shifts Support or Opposition one level. Directorio and Syndicate shift toward Neutral. 26July chooses, in the popover, between **toward Active Opposition** and **toward Neutral**. Where the space has Support both are the same shift, so the popover has one row.
- **In an economic center** it costs nothing and places a Sabotage marker, unless the space already has one. The marker is a smoking ruin on the center's gold disc, in place of its value, which the center's hover tag gives ([SABOTAGE.md](../art/atlas/SABOTAGE.md)).
- **With all 20 markers on the map** none is placed, and the rest still happens.

Before you commit, the popover also says what will not change: a marker that cannot be placed, or a level that already stands at the end you chose.

A space can be chosen once per Operation, and again in a later one: Terror markers stack. Each result stands before you choose the next space, and the panel lists it under DONE. **Finish Terror** opens once a space is resolved; a Limited Terror takes one space and no Special Activity (R 2.3.5). Until the first effect, a resolved Terror, a Special Activity or a removal, you can go [back to the action choice](local-rule-policies.md#going-back-from-terror).

Directorio may use **Assassinate** before, between or after its Terrors, in one space of them where its Guerrillas outnumber Police and an enemy piece can go; a Directorio Guerrilla there takes the piece's Cash unless its owner [gives it to another piece](#cash-of-a-removed-piece). 26July can [Kidnap](#kidnap) in one of its Terror spaces. Using either before its space's Terror [owes that Terror](local-rule-policies.md#owed-terror-after-an-early-kidnap). Syndicate may use [**Bribe**](#syndicates-bribe) before, between or after its Terrors (R 4.5.4), including before its first Terror to flip an Active Syndicate Guerrilla Underground.

## Subvert with Directorio's Rally or March

Choose **Subvert** while Directorio executes Rally or March, as 1st Eligible or as 2nd Eligible after the Event. It is offered while Directorio Controls a Province: its pieces there outnumber all others combined, an open Casino counting. Choose a highlighted Province on the map; its popover shows the Resources gained, the level set to Neutral and the victory standing that changes, and the option's briefing gives Total Support and Total Opposition before and after. Subvert is available once per action, before, during or after the Operation, and Control is read when it executes: a paid Rally space or **Move groups before Subvert** in March can create a target, and moving the Guerrilla out of a Province removes one. If used before the first Operation space, finish that space before ending the Operation. A Limited Rally or March lists Subvert refused (R 2.3.5).

At the start, Subvert in Camagüey Province takes Directorio from 5 to 6 Resources and lowers Total Opposition from 6 to 5. As 1st Eligible, finishing with Subvert records Operation + Special Activity, and the 2nd Eligible faction then chooses Pass, a Limited Operation or the Event.

## Reading results

The decision panel, the briefings and the space and piece popovers keep an action's results apart from what to do and from explanations. Each design note shows how its surface draws them: [the panel and briefings](../art/atlas/CHOICE.md#result-lists-d--ruled-headings), [the ended panels](../art/atlas/EXECUTION.md#ended-panels), and [the popovers](../art/atlas/HIGHLIGHTS.md#result-lists-d--ruled-headings-362).

- **Order:** the instruction, what to do now, comes first. The results follow, DONE before ON COMMIT, then the rule notes. In a panel the option rows start a clear gap below the last line, so no line reads as an option.
- **DONE** lists what the action has already committed: each space paid for, in the order paid, with what it paid and what it did there, and once the action ends, the Resources it moved and the standing they changed, the box it recorded, and each faction's Eligibility for the next card.
- **ON COMMIT** lists what the pinned option, or the chosen popover row, will do when you commit it: each change of Resources, pieces, Cash, Control, standings, the box or Eligibility. Changes of pieces come first. Nothing in it has happened yet. It is that commit's whole list, the same wherever it is shown.
- **PLANNED** lists the groups that a March, a Garrison or a Sweep will move when you commit it, each with its pieces, its origin and, in bold, its destination. To take one out, click its line, or reach it with Tab and press Enter, then press **Remove plan**. A long plan has pages: turn them with **Next** and **Previous**, or with the mouse wheel over the list.
- **Pieces** are drawn, not named, each kind with its number: first the pieces, then the space in bold and what happened to them. A star on a Guerrilla means Active, and an arrow between pieces says what became what. Changes without pieces stay in words.
- **Items** are one effect each; a paid space under DONE is one step, and takes a second line where it had two effects on pieces. An item of several lines carries its mark on its first line only.
- **A long DONE list** has pages too. It opens on what was done last: **Previous** shows what came before, and the mouse wheel over the list turns it as well. A long list in a briefing shows its newest lines and says how many the panel has.
- **Rule notes** follow: the rule references, limits, why a choice is unavailable, and what stays as it is, or what a decision left unchanged, such as a declined placement. While the next faction decides, what the previous action did, such as Government's Pass or the Manifesto's placements, is a rule note too: it is not the deciding faction's action.
- **Not lists:** the paid Rally popover keeps its **If you pay** grid, and the Resource transfer modal its two balances.

## Inspecting the handoff to Directorio

In the [prepared test position](#the-prepared-test-position), have 26July Kidnap during Terror on card 17 and finish Terror. Directorio is now 2nd Eligible and card 18 is next. In a shuffled game, follow the order and Eligibility on the table. As Directorio, hover or focus Pass, Limited Rally, the other Limited Operations or either Event text for its briefing. Click or press Enter to pin it. The board and saved position stay at the handoff while you read.

Pin the shaded Event to see the recorded Terror and Kidnap result, the pending activations and the restriction on 26July. Commit
**Choose shaded Event** to open Directorio's execution. You can transfer Resources or
remove Directorio's pieces before you commit **Resolve shaded Event**. Then inspect
the flips and each faction's eligibility for card 18. Card 18 stays in preview until you advance.

## Kidnap

During 26July's Terror, choose a space where its Active and Underground Guerrillas together outnumber Police. You can Kidnap once per Operation, before, between or after its Terrors. Limited Operations have no Special Activity (R 2.3.5, 4.1, 4.3.3).

1. **Open** the target's row in the space's popover. Choose Government in a City or economic center, or Syndicate wherever there is an open Casino. A City with an open Casino offers both.
2. **Roll** to take the die result in Resources, up to the target's balance. Anything above 49 is lost.
   **Where the target holds Cash there**, Kidnap takes 1 Cash as ransom instead and rolls nothing. Choose the piece that loses it and the 26July Guerrilla that takes it. The target is not asked ([local policy](local-rule-policies.md#cash-that-an-action-removes)).
3. Either way one open Casino there closes, whichever faction paid. Until you roll or take the Cash, **Cancel** leaves the activity available.

The [die](../art/atlas/KIDNAP.md) lands on the saved result. Click the tray or press Space or Enter to land it at once. **Continue Terror** or Enter returns to the Operation.

The proceeds can pay for more Terrors. Even at 0 Resources, 26July can roll first if it can carry out Terror there on every roll. A ransom brings no Resources, so 26July must already be able to pay for the Terror there. Until [that Terror](local-rule-policies.md#owed-terror-after-an-early-kidnap) resolves, keep its last Underground Guerrilla and the Resource it costs. An economic center costs nothing. Finish Terror must wait.

## Resource transfers

The Resource transfer step opens the transfer modal ([TRANSFER.md](../art/atlas/TRANSFER.md)). Pick the other faction by its emblem tab, then Give to or Ask from, then the amount: type it, or use 1, 2, Max or the slider. Both balances and the limits update as you go, and an amount beyond a limit is refused with its reason.

Only an executing faction opens a transfer: another faction gives only when asked ([local policy](local-rule-policies.md#who-opens-a-resource-transfer)).

- **Give** moves Resources from the executing faction on confirmation.
- **Ask** creates a Transfer request that moves nothing yet. The modal turns to the giver's colours. The giver authorizes any amount from 0 to its limit, declines, or waits.
- **Wait** closes the modal and keeps the request pending, also across Save · quit; its tab in the top band reopens it.
- **Withdraw** takes your own unanswered request back ([local policy](local-rule-policies.md#a-pending-transfer-request-is-withdrawn)). The row stands in the decision panel while an agent plays the giver, or after you select Wait for a giver that you play yourself. Before the Operation's first effect it goes back to the action choice; after it, or during an Event, **Withdraw request** closes the request and you continue. Resources already transferred and earlier effects stand.

Repeated transfers are allowed, and zero is a deliberate non-transfer. A faction can transfer Resources once it chooses its Operation. During the Event its executor can transfer Resources, and during the free Rally the Rallying faction can as well. They are made by whoever plays the faction. [Transfer timing](local-rule-policies.md#transfers-open-once-terror-is-chosen)

Syndicate can transfer Resources while Construct is open. Every authorized amount moves at once, even one short of what Limited Construct needs, and stays with Syndicate if it goes back. Ask the same or another giver, or use **Back to the action choice** before the first paid space or Casino management. Once Casino management has committed Limited Construct, Syndicate's outgoing Resource transfers must leave the 5 Resources its space needs. [Partial funding](local-rule-policies.md#partial-funding-for-limited-construct) · [Limited Construct commitment](local-rule-policies.md#leaving-limited-construct-on-card-18)

## Writing a proclamation

While a card is open and both a human and an agent hold faction seats, choose **Draft dispatch** beneath the Sequence of Play or press **P**. If the Kidnap die is on the table, choose **Continue** after it lands to return to writing. Select your faction under **Writing as**. The sheet shows that faction's allowance for the card and counts the draft as you type, up to 400 characters for publication.

Choose **Publish proclamation** to send the exact wording to all four factions. A refusal appears below the field and keeps the draft there. If a new proclamation interrupts the Publish press, the composer asks you to press Publish again after reading. If you take back the last agent-held seat with a draft open, you can keep writing and publish once an agent holds a seat again on that card. **Return to choice** or **Escape** keeps the draft for this card. Publication leaves the pending decision in place, so a Resource promise still needs the giver's authorization and a separate legal payment.

## Removing your own pieces

"Remove own pieces" opens removal mode (#73). The map marks the executing faction's removable pieces and dims spaces holding none of its pieces ([HIGHLIGHTS.md, "Removal mode"](../art/atlas/HIGHLIGHTS.md#removal-mode-73)). Click a marked piece for the preview, Remove and Cancel, and a quantity selector when it is in a stack. Each Remove returns that many pieces to Available. The mode stays open until Done and survives Save · quit. After resuming, click a piece to reopen its popover.

Supply, Control, standings and legal choices update at once. Earlier Terror, support shifts and Kidnap results stay. While a Terror is owed, the last Underground Guerrilla in its space is locked ([local policy](local-rule-policies.md#owed-terror-after-an-early-kidnap)). During card 17's Event, the faction that executes it can remove its own pieces (and Syndicate can close open Casinos in place or return Casinos) before resolving shaded or choosing the Rally beneficiary. While the beneficiary Rallies, both can remove their own.

## Alberto Bayo’s unshaded Event

Whichever faction earns the Event on card 17 can select **Event · unshaded** and commit it to open beneficiary selection. Inspect **Grant Rally to 26July** and **Grant Rally to Directorio** to compare each faction’s qualifying Base spaces. The Event executor can transfer Resources or remove its own pieces (including Syndicate Casino management when Syndicate executes) before choosing. The chosen beneficiary then directs the free Rally. Until it ends, both factions can do these: the Rallying faction with its own pieces and Resources, and the Event’s executor with its own ([both execute](local-rule-policies.md#who-opens-a-resource-transfer), R 1.4.1, 1.5.1). The panel names the faction on each of these choices. When one closes, the chosen beneficiary continues the Rally from the changed board. A Resource request moves nothing until the giver authorizes it.

In the prepared test position, Sierra Maestra is 26July’s only qualifying Base space, so its procedures appear in the panel. When more than one qualifying Base space exists, spaces are chosen on the map and nowhere else: click a highlighted space or reach it with Tab and press Enter to open its popover, pick a procedure row, and confirm. Each preview shows the placement ceiling from Bases and population, Available Guerrillas only where fewer remain than the ceiling, the change to Available Forces, and the zero Resource cost. **Place 0 Underground Guerrillas** resolves that qualifying space with its pieces and Available Forces unchanged. Each qualifying space counts as Neutral only for the Rally; actual Support or Opposition stays in place. If the beneficiary has no qualifying Base, the Event finishes without a Rally decision.

Where Guerrillas that a Base could replace hold Cash, a row says what each of the two holds, as in **2 Cash, no Cash**, and the space is chosen on the map even when it is the only one. A row with Cash opens the exchange first: choose where that Cash goes, then confirm, as in a paid Rally. Until then nothing moves, and **Cancel Base exchange** in the panel leaves the space open ([#800](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/800)).

You can save and resume while the Rally or a transfer is pending. After the last required effect, play resumes with the 2nd Eligible faction (if a 1st Eligible faction executed the Event and another Eligible faction remains) or reports card 17’s settled result and each faction’s Eligibility for the next card. The free Rally consumes no additional card action and adds no Eligibility penalty for the beneficiary (R 3.1.2, 5.5).

## Government's Train

Government can Train in three roles ([#550](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/550)): as 1st Eligible (**Train · Operation**), as 2nd Eligible after the 1st Eligible's Event (**Train · Operation**, recorded in the Operation after the Event box, R 2.3.4), and as 2nd Eligible after the 1st Eligible's Operation (**Train · Limited Operation**, restricted to one space under R 2.3.5).

Each selected City or Province costs 2 Resources at Firm US Alliance (3 at Reluctant, 4 at Embargoed, R 6.3.1); Economic centers are excluded. In a City or a Province with a Government Base, choose up to 4 Available Troops and Police before confirming payment. A Province without a Government Base pays and places 0 cubes, which still qualifies that space for a follow-up (R 3.2.1). While a [Launder](#launder) is possible, its payment waits for a second click, so that the Launder can come between paying and placing.

After selecting spaces, Government may choose at most one follow-up in one already-selected space, which closes further space selection ("First ... Then", R 3.2.1):

- **Replace 2 cubes with 1 Government Base:** choose a selected space with fewer than 2 non-Casino Bases (Casinos do not count, R 1.4.2), at least 2 Government cubes and an Available Government Base. Pick which 2 cubes to return; if a replaced cube holds Cash, assign its Cash under R 4.5.2 before committing.
- **Civic Action:** choose a selected Government-Controlled space containing both Government Troops and Police, and pay 4 Resources per step to remove 1 Terror marker first or, once no Terror markers remain there, shift 1 level toward Active Support (R 6.3.2). Repeat in that same space while it still qualifies and Government can pay 4 Resources.

**Resource transfer** and **Remove own pieces** remain available while Train is open, except that removal [pauses in a Launder](#launder). **Finish Train** requires at least one paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)). Before the first paid space or voluntary removal, **Back to the action choice** returns to Government's menu while keeping any Resource transfer made (R 1.5.1).

## Government's Garrison

Government can Garrison in three roles ([#551](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/551)): as 1st Eligible (**Garrison · Operation**), as 2nd Eligible after the 1st Eligible's Event (**Garrison · Operation**, recorded in the Operation after the Event box, R 2.3.4), and as 2nd Eligible after the 1st Eligible's Operation (**Garrison · Limited Operation**, R 2.3.5).

Garrison costs a flat US Alliance rate once total (`2` Firm, `3` Reluctant, `4` Embargoed, R 6.3.1), not per space, and executes in three phases (R 3.2.2):

1. **Plan and commit cube moves:** click any space containing unassigned Government cubes on the map, pick any different City or Economic Center as its destination (no adjacency required; during a Limited Garrison every moving group must end in the same single destination space), and adjust Troops and Police in the destination's popover before adding the group to the plan. Where cubes at the origin hold Cash, bare cubes and each Cash stack appear separately (**no Cash**, **holding 2 Cash**, …), and carried Cash moves with its cube without merging distinct stacks (R 4.5.2; [#803](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/803)). Planned moves stand under [PLANNED](#reading-results) and can be removed until **Move cubes · pay N Resources** (or **Move no cubes · pay N Resources** for a 0-cube Garrison), which pays the flat cost once (unless a [Launder](#launder) had it paid), moves all planned groups simultaneously, recalculates Control, and closes **Back to the action choice**.
2. **All-EC Guerrilla Activation:** in every Economic Center holding both Government cubes and Underground Guerrillas (whether or not a cube just moved there, including during Limited Garrison), click the Economic Center on the map to Activate up to 1 Underground Guerrilla per Government cube there. Targeting follows R 3.1/1.4.1 (choose an ordered subset of enemy factions, exhausting each targeted faction before spilling capacity to the next, or ignore all factions; already-Active Guerrillas do not consume capacity).
3. **Optional free Assault or Finish:** Assault (R 3.2.4) in up to 1 eligible Economic Center at no added Resource cost (`Troops + Police` capacity, ordered exhaust-one-faction-first targeting), or choose **Finish Garrison** to end without Assaulting. Until the free Assault is taken, a Special Activity opens Activation again in each Economic Center that has not had it: Transported Troops can Activate there, and so can cubes that face a Guerrilla which a Reprisal moved in. Eligible Economic Centers with no removable Active Guerrillas remain quietly inspectable on the map. During a Limited Garrison, any free Assault must take place in the single destination Economic Center; moving cubes to a City or moving 0 cubes leaves no destination Economic Center and offers no Assault ([local policy](local-rule-policies.md#limited-garrison-with-zero-cubes-moved)).

**Resource transfer** and **Remove own pieces** remain available throughout Garrison, except that removal [pauses in a Launder](#launder). Before payment, voluntary removal waits until Government holds the flat cost, clears uncommitted planned moves, closes **Back to the action choice**, and reserves the flat cost in outgoing transfers until payment. After payment, voluntary removals recalculate Control, pending EC Activations, and Assault eligibility immediately.

## Government's Sweep

Government can Sweep in three roles ([#552](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/552)): as 1st Eligible (**Sweep · Operation**), as 2nd Eligible after the 1st Eligible's Event (**Sweep · Operation**, recorded in the Operation after the Event box, R 2.3.4), and as 2nd Eligible after the 1st Eligible's Operation (**Sweep · Limited Operation**, R 2.3.5).

Sweep costs the US Alliance rate (`2` Firm, `3` Reluctant, `4` Embargoed, R 6.3.1) **per selected City or Province** (Economic Centers are excluded as destinations) and executes in two phases (R 3.2.3):

1. **Select destinations and plan adjacent Troop moves:** click any City or Province on the map to add it as a Sweep destination (capped at 1 destination during Limited Sweep; zero-effect Cities and Provinces stay quietly selectable). Clicking a selected destination lets you choose **Move adjacent Troops here** — highlighting adjacent Cities, Provinces and Economic Centers with unassigned Troops (Police never move in Sweep) — or **Remove from Sweep**. After choosing an origin, adjust Troops in the destination's popover (bare Troops and each Cash stack appear separately when Troops hold Cash, carrying their Cash without merging distinct stacks, R 4.5.2; [#803](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/803)). Eligible Troops may stay in place, split across multiple adjacent selected destinations, or leave one selected destination for another adjacent selected destination. Planned moves stand under [PLANNED](#reading-results), and destinations and moves are reversible until **Commit Sweep · pay N Resources** (destinations only until they are paid for, where a [Launder](#launder) comes first), which pays for all selected destinations that are not paid for yet, applies all planned Troop moves simultaneously (no Troop moves twice), updates Control immediately, and closes **Back to the action choice**.
2. **Terrain-aware Guerrilla Activation and Finish:** in each selected space holding Government cubes (`Troops + Police`, moved or already present) and Underground Guerrillas, click the space on the map to Activate up to `1` Guerrilla per cube outside Forest, or `1` Guerrilla per `2` cubes rounded down in Forest, using R 3.1/1.4.1 ordered exhaust-one-faction-first targeting (or ignore all factions; already-Active Guerrillas do not consume capacity). Selected spaces with `0` Activation capacity or `0` Underground Guerrillas auto-skip. Choose **Finish Sweep** once all pending Activations resolve.

**Resource transfer** and **Remove own pieces** remain available throughout Sweep, except that removal [pauses in a Launder](#launder). Before payment, voluntary removal waits until Government holds 1 space's US Alliance cost, clears uncommitted destinations and moves, closes **Back to the action choice**, and reserves 1 space's cost in outgoing transfers until payment. After payment, voluntary removals recalculate Control and pending Activation capacities immediately.

## Government's Assault

Government can Assault in three roles ([#524](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/524)). Each space costs 2 Resources under Firm US Alliance and is resolved once.

- **1st Eligible:** **Assault · Operation**. Pay for any spaces you can afford; Finish needs at least one ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)), and before the first effect **Back to the action choice** returns to the menu. Finish records Operation Only, or Operation + Special Activity with Transport, Air Strike or Reprisal.
- **2nd Eligible after the 1st Eligible's Event:** **Assault · Operation** (an Assault rather than a Limited Assault, with or without Transport, Air Strike or Reprisal). Finish records it in the Operation after the Event box (R 2.3.4) and settles the card.
- **2nd Eligible after the 1st Eligible's Operation:** **Assault · Limited Operation**. Pay for exactly one space; no other space is then offered. Finish waits for that payment. Until Government pays for its space or removes a piece, **Back to the action choice** returns to its action choice ([local policy](local-rule-policies.md#leaving-limited-construct-on-card-18)). Resources given or received stay where they moved and do not close Back, so a Government still short of a space's 2 Resources goes back and may Pass ([Partial funding](local-rule-policies.md#partial-funding-for-limited-construct)). Finish settles the card.

The space is chosen on the map and nowhere else. The map marks every space for the open Assault ([HIGHLIGHTS.md](../art/atlas/HIGHLIGHTS.md) shows how each state is drawn):

- **Selectable:** Assault would remove or close a piece there and Government can pay.
- **Blocked:** it would, but Government cannot pay. Resource transfers open the space: together the other factions can give it enough.
- **Veiled:** Assault would remove nothing there, the space was already assaulted in this Operation, or it would act there but Government cannot pay and cannot be given enough. The last still opens, to show what Assault would do and why it cannot be paid; only a space already assaulted does not.

A selectable space's tag says what the best Assault there would do, such as "Can close 1 Casino".

Click a space to open its popover, or reach it with Tab and press Enter ([Camera and keys](#camera-and-keys)). Tab reaches the selectable spaces first, then the blocked ones, then the veiled ones that can still be chosen. The popover lists the space's plans, one row each: the factions a plan targets (exhausting each targeted faction's reachable pieces before leftover capacity spills over to another, with counts shown when multiple distinct spillover outcomes target the same factions, and separate bare/Cash-holder rows where Government removes fewer than all Active Guerrillas of a faction with Cash holders), and last the plan that removes nothing. Choose a row to see how many pieces the local Troops, Police and terrain let you affect, what remains protected, and what the payment will do. Looking decides nothing and saves nothing. The one button pays the space's cost (**Pay 2 · Assault in Havana**, or **Pay 2 · Assault removes nothing**). If no removed Guerrilla holds Cash, the space resolves at once; if one or more removed Guerrillas hold Cash (in Assault or Garrison's free Assault), before those pieces leave their owner is asked per marker in the decision panel to transfer the Cash to any surviving Guerrilla or cube in the space or let it go (R 4.5.2), and Government places any let-go Cash onto a chosen Government cube there by Seizure (R 3.2.4; skipped where only one outcome exists). While that question is open, voluntary Cash transfers pause in that space only ([local policy](local-rule-policies.md#voluntary-cash-transfers)).

A veiled space where Assault would remove nothing stays choosable: its popover holds the one plan that removes nothing, which pays the space's cost and changes nothing else (R 3.2.4). A space already assaulted opens nothing (R 3.1), nor does one nothing can pay for; its tag says why.

Voluntary removal of Government cubes can reduce a space's capacity to zero, and the map follows at once. While a transfer is under way or removal mode is open, the map marks no space.

The panel keeps what is not a place: Government's Resources and the cost per space, a DONE item for each space already assaulted, in the order paid, with what it paid and what was removed or closed, and the rows **Finish Assault**, the Special Activities, **Launder**, **Resource transfer** and **Remove own pieces**, with **Back to the action choice** before the first effect.

## Transport with Government's Operations

Government may accompany any ordinary (non-Limited) **Train**, **Garrison**, **Sweep** or **Assault** with **Transport** (R 4.1, 4.1.1, 4.2.1; [#553](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/553)). Limited Government Operations list Transport disabled (`R 2.3.5, 4.1, 4.2.1`). Transport costs 0 Resources and executes once per Operation, immediately before, during, or immediately after the Operation:

1. Open **Transport** inside the open Operation. (Before the Operation's first payment, Transport waits until Government holds the US Alliance cost for its accompanying Operation and, once committed, closes **Back to the action choice**, clears uncommitted Garrison/Sweep planned moves while keeping selected Sweep destinations, and reserves that cost in outgoing transfers until payment; [local policy](local-rule-policies.md#leaving-limited-construct-on-card-18).)
2. Click any qualifying origin on the map—a **City** or a **Province with a Government Base** holding at least `1` Government Troop (no Government Control required; Police never move by Transport, and Insurgent Bases and Syndicate Casinos do not qualify).
3. Click any other map space (City, Province or Economic Center; no adjacency required) and choose **Transport 1 Troop**, **Transport 2 Troops** or **Transport 3 Troops** (bounded by Troops at origin; [no 0-Troop commit](local-rule-policies.md#transport-requires-moving-1-to-3-troops)). When Troops at the origin hold Cash, each distinct mix of bare and Cash-holding Troops is listed with its Cash pick, and carried Cash stays with its Troop without merging distinct stacks (R 4.5.2; [#803](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/803)). Control updates immediately (R 1.7; Economic Centers remain uncontrolled). Choose **Change origin** to pick a different origin, or **Back to Operation** to leave Transport unused.

Mid-Operation Transport immediately updates Train cube availability (so Transported Troops can build a Base in a selected Train space), Garrison's pending Economic Center Activations and free Assault capacity, Sweep's pending Activations across already-selected spaces (re-entering Activation from Done if Transport supplies Troops to an unresolved selected space with Underground Guerrillas; [local policy](local-rule-policies.md#mid-sweep-transport-does-not-add-new-sweep-destinations-after-commitment)), and Assault's cube counts. When Government acts as 1st Eligible, finishing an Operation with Transport records **Operation + Special Activity** and opens the Event to the 2nd Eligible faction alongside Pass and a Limited Operation (R 2.3.4).

## Air Strike with Government's Operations

Government may accompany an ordinary (non-Limited) **Garrison**, **Sweep** or **Assault** with **Air Strike** (R 4.1, 4.1.1, 4.2.2; [#554](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/554)). It costs 0 Resources, strikes once per Operation, and replaces Transport for that Operation: after either Special Activity, neither is offered again. Train, Limited Operations and an Embargoed US Alliance list Air Strike disabled with their rule (R 4.2.2, 2.3.5, 6.3.1); inside Train, **Go back and choose Garrison, Sweep or Assault** names the way to it while Back is open.

1. Open **Air Strike** inside the open Operation, immediately before, during or after it. (Before the Operation's first payment, Air Strike waits until Government holds the US Alliance cost for its Operation and, once committed or when its Cash question opens, closes **Back to the action choice** and reserves that cost in outgoing transfers until payment; [local policy](local-rule-policies.md#leaving-limited-construct-on-card-18). Uncommitted Garrison and Sweep move plans stand, except in an origin space where a Cash transfer from the Air Strike alters a Government cube's Cash, which clears that origin's uncommitted plan so Government re-plans with the new Cash holders.)
2. Click any Province or Economic Center on the map, inside the Operation's spaces or not. Cities never qualify. A space that offers nothing says why: **No exposed piece**, or **Guerrillas protect the Base** when that faction's Underground Guerrillas there hide its Base or open Casino.
3. Choose the target: **Remove 26July Active Guerrilla** (or another faction's, with separate bare/Cash-holder rows where some Active Guerrillas of that faction there hold Cash), or, where that faction has no Guerrilla in the space, **Remove 26July Base** (or Directorio's) or **Close Syndicate Casino**. When the struck Active Guerrilla holds Cash and another Guerrilla or cube survives in the space, before removal its owner chooses per marker in the decision panel to transfer the Cash to a surviving piece or remove it to Cash Available (R 4.5.2; with no other Guerrilla or cube there, the Cash returns to Available directly). Removed pieces return to Available; Control updates when the strike commits (R 1.7). A closed Casino alone is [no target](local-rule-policies.md#air-strike-offers-no-closed-casino-as-its-only-target). **Back to Operation** leaves Air Strike unused.

An Air Strike changes what the Operation can still do: an Assault, or Garrison's free Assault, re-reads its targets, so striking a faction's last Active Guerrilla lets the Assault reach its Base. When Government acts as 1st Eligible, finishing the Operation records **Operation + Special Activity** with Air Strike and opens the Event to the 2nd Eligible faction (R 2.3.4).

## Reprisal with Government's Operations

Government may accompany an ordinary (non-Limited) **Garrison**, **Sweep** or **Assault** with **Reprisal** (R 4.1, 4.1.1, 4.2.3; [#555](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/555)). It costs 0 Resources, happens once per Operation, and replaces Transport and Air Strike for that Operation: after any one of them, none is offered again. Train and Limited Operations list Reprisal disabled with their rule (R 4.1.1, 4.2.3 and R 2.3.5, 4.1, 4.2.3); inside Train, **Go back and choose Garrison, Sweep or Assault** names the way to it while Back is open.

1. Open **Reprisal** inside the open Operation, immediately before, during or after it. (Before the Operation's first payment, Reprisal waits until Government holds the US Alliance cost for its Operation and, once committed, closes **Back to the action choice** and reserves that cost in outgoing transfers until payment; [local policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space). Uncommitted Garrison and Sweep move plans stand.)
2. Click any Government-Controlled Province or City on the map, inside the Operation's spaces or not. Economic Centers are never Controlled, so they never qualify; other spaces say **Not Government-controlled**. Where no Guerrilla is there, **Reprisal in …** commits at once: a Terror marker and Opposition 1 level toward Neutral, nothing relocated ([local policy](local-rule-policies.md#reprisal-without-a-guerrilla-there)). With all 20 markers on the map, it still shifts.
3. Where Guerrillas are there, **Reprisal here · choose the Guerrilla** asks for the relocation, which is then required: click an adjacent space (City, Province or Economic Center; it says **Relocate here**) and choose **Move 1 26July Underground Guerrilla here** (or another faction or face). The Guerrilla keeps its face. Where some Guerrillas like it hold Cash, the rows read **…, no Cash** and **…, 1 Cash** (one row for each Cash count held), and a holder's Cash moves with it (R 4.5.2). Reprisal then commits the marker, the shift and the move; Control updates in both spaces (R 1.7). **Change space** picks another space, and **Back to Operation** leaves Reprisal unused.

A Reprisal changes what the Operation can still do: Garrison's and Sweep's pending Activations and an Assault's targets re-read the board, so a Guerrilla moved away is no longer there to Activate or remove. When Government acts as 1st Eligible, finishing the Operation records **Operation + Special Activity** with Reprisal and opens the Event to the 2nd Eligible faction (R 2.3.4).

## Launder

Any faction—Government, 26July, Directorio or Syndicate—can spend one of its own Cash markers, or one that another faction agrees to spend, for a free Limited Operation in the middle of its Operation (a Limited one included) once that Operation has paid Resources and while it has used no Special Activity (R 2.3.6). An Operation that has cost nothing yet—such as Terror only in economic centers or March only into economic centers—opens no Launder until it pays for a City or Province. Cash that Attack captures in the same Operation can pay for Launder at once.

In every open Operation, the decision panel groups **Special Activity** and **Launder** side by side under **ADD TO OPERATION · AT MOST ONE** as an either/or choice (or under **ADD TO OPERATION** where only one is listed; Operations with two or more panel Special Activities—Government's and Syndicate's three-activity Operations, or Attack when multiple Cash-holder Ambush options exist—open a **Special Activity** submenu to pick which one; [CHOICE.md](../art/atlas/CHOICE.md#operation-panel-sections-e--sectioned-rows-with-eitheror-cards)):

1. Open **Launder** inside the Operation, between two spaces or after the last (or in Attack, right after paying for a space and before rolling or Ambushing). To Launder after paying for a space and before resolving it, choose **Launder · pay N first** (which pays for the space that Train has open, for Garrison, for Sweep's selected spaces, or for March's unpaid planned destinations), or choose **Pay N, then Launder** in the space's popover for Assault, Rally, Terror or Construct.
2. Choose on the map the piece whose Cash pays, or choose **Ask <faction>** for the Cash of another owner. That faction then chooses on the map which of its pieces gives up 1 Cash, or declines. Until it answers, you may choose **Withdraw request**, whose label names what you go on with: **continue Launder**, or your Operation where there is no other Cash to choose or ask for. Each owner is asked once until your Operation goes on or Resources move ([local policy](local-rule-policies.md#asking-another-faction-for-cash-to-launder)). Where only one piece's Cash could pay, it is your own, and nobody is left to ask, this step is skipped.
3. Choose the free Limited Operation: **Train**, **Garrison**, **Sweep** or **Assault** for Government; **Rally**, **March**, **Attack** or **Terror** for 26July and Directorio; or **Rally**, **March** or **Terror** for Syndicate (**Construct** is listed unavailable because it is never free, R 3.3.5). The free Operation costs nothing, takes one space or one destination and no Special Activity (no Ambush either), and may repeat the first Operation's type and spaces. A free Garrison has its own free Assault, and Civic Action in a free Train still costs 4 Resources a step (R 3.2.1).
4. The Cash returns to Available with the free Operation's first effect. Until then **Back to Launder**, then **Back to** the first Operation, leave the Cash where it is ([local policy](local-rule-policies.md#launder-before-its-first-effect)). What was paid stays paid. While the marker is chosen and still on the map, no Cash in its space can be transferred and **Remove own pieces** / **Manage own pieces** waits.
5. Finish the free Operation. The first one goes on where it stopped: what it resolved stays, and what is left—including any planned March moves whose origin or Cash changed—is worked out again from the new board.

Each faction can benefit from Launder once per card. Spending a marker for another faction leaves your own Launder available. Once you Launder, you can’t add a Special Activity to that Operation. The record on the track is the first Operation's alone. While Launder is closed, its card says why.

## Syndicate's Construct

Construct costs 5 Resources per City or Province that Government or Syndicate Controls, chosen on the map, with Resource transfers and **Manage own pieces**. Inside it, **Use Profit** opens [Profit's two sides](#syndicates-profit), **Use Muscle** opens [Muscle](#syndicates-muscle) ([#558](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/558)) and **Use Bribe** opens [Bribe](#syndicates-bribe) ([#559](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/559)); one Construct takes one of them, before, between or after its paid spaces. Construct is unavailable while no such space has a Casino to place or open and no one step that Syndicate may take first gives it one (R 1.4.1, 3.3.5, 4.1; [policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)).

- **1st Eligible:** **Construct · Operation**. Finish records Operation Only, or Operation + Special Activity once Profit, Muscle or Bribe is committed. Finish needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)), and before the first effect **Back to the action choice** returns to the menu.
- **2nd Eligible after the 1st Eligible's Event:** **Construct · Operation**, recorded in the Operation after the Event box either way (R 2.3.4).
- **2nd Eligible after the 1st Eligible's Operation:** **Construct · Limited Operation**. Pay for exactly one space, without Profit, Muscle or Bribe (R 2.3.5); Finish waits for it. **Back to the action choice** is offered until the first paid space or Casino management; a Resource transfer does not close it and stays. It returns to Syndicate's action choice ([local policy](local-rule-policies.md#leaving-limited-construct-on-card-18)).

**Manage own pieces** opens the Syndicate's piece controls. Select an open Casino on the map to compare **Close 1 Casino in place** with **Return 1 Casino to Available**. Closing leaves a closed Casino in that space. Returning frees its slot and increases the Available Forces count. The popover shows changes to Control, open Casinos and the remaining Construct plans. Select a closed Casino to return it, and use the stepper when the selected group holds more than one piece. Tab reaches the group and its controls, and Enter or Space activates each control. **Cancel** or Escape closes the popover without committing. Select **Done** to return to Construct.

An unpaid Limited Construct can refuse a piece action that would leave no affordable legal payment. The popover explains when to pay first. Management stays available after payment, and a paid space remains used even when its Casino changes.

In the action choice Syndicate's Profit and Muscle say to choose Rally, March or Construct first, and Bribe says to choose Rally, March, Terror or Construct first.

## Syndicate's Profit

**Use Profit** is offered inside Syndicate's Rally, March or Construct before the first paid space or move, during the Operation or after it (R 4.1, 4.5.1). It opens Profit mode and pauses the Operation until Profit is committed or left. Profit takes one side or the other (R 4.5.1), and the panel's switch states each side's reach: **Place Cash · N spaces** and **Close · up to +X**. Profit mode opens on Place Cash where it can place Cash, else on Close. Switching sides clears the other side's selection.

- **Place Cash:** the map highlights each space with an open Casino where Profit can place Cash, and tags each other open-Casino space with its reason, such as "Pinar del Río: no Guerrilla or cube". A highlighted space's popover lists one row per Guerrilla or cube group there, naming the faction that would own the Cash. Its button selects that piece. Choosing another piece in the same space replaces the selection. Select one or two spaces, then commit **Profit · Place N Cash**. The owner may then [transfer it](#transferring-cash).
- **Close:** each space with an open Casino or Syndicate Cash has a tray on the map, beside the space. It shows each open Casino, and each Cash next to the Guerrilla that holds it (a star marks an Active one). Each is worth **+3**. A click on a Casino or a Cash adds it to the selection or drops it, and the tray adds up what you chose in that space. Rest the pointer on one to read what it is. Commit **Profit · Close N Casinos (+X)**: the chosen Casinos close and the chosen Cash returns to Available, for +3 Resources each, to at most 49.
- The panel lists the paid spaces under DONE, the selection, each item removable by its row, and under ON COMMIT the outcome: who would hold each Cash and Cash Available, or Syndicate's Resources (with the cap when it applies), open Casinos, Control and standings that would change. The commit applies the whole selection at one moment, and Profit is used for this action. **Leave Profit mode · nothing done** returns to the Operation with Profit still unused.
- The keyboard reaches the same spaces, rows, tags and controls with Tab and Enter.

In **Manage own pieces**, the popover of a Syndicate group holding Cash offers its pieces holding none, if any, and the Guerrilla holding the Cash. Returning that Guerrilla names where its Cash goes (R 4.5.2): every other Guerrilla or cube in the space, of any faction, each naming who would own the Cash, and **Remove the Cash to Available**. It warns when no Syndicate Guerrilla would stay, since a transfer then gives the Cash away. Choose a row to see its preview, then **Remove**: the piece returns and its Cash moves at one moment.

Profit needs an executed space or move of its Operation (R 4.1): after Profit commits, Finish waits for one ([local policy](local-rule-policies.md#profit-before-construct-on-card-20)). Closing a Casino can take Control away from Syndicate, and Construct then refuses that space with the reason.

## Transferring Cash

The faction whose piece holds Cash owns it, and on every card of the deck, until the card settles, it may move any number of a holder's Cash markers to another Guerrilla or cube in the same space, of any faction, each to its own destination (R 4.5.2, [#560](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/560), [#801](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/801), [local policy](local-rule-policies.md#voluntary-cash-transfers)). The receiving piece's faction then owns it and cannot refuse it. It costs nothing, and the decision that was open stays open (working out again any choice the transfer changed).

- **Cash stays with its piece** when an action turns that piece over. Where Terror, Ambush, Garrison, Sweep or Bribe turns only some of a group's Guerrillas and some of them hold Cash, there is a row for each pick. It says what the picked Guerrillas hold, such as **no Cash** or **holding 2 Cash** ([#800](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/800)).
- **At any decision:** the panel lists the Cash of every faction you play below its options, whichever faction decides, except in a space where an action asks about a removed piece's Cash or whose Cash is to pay for a Launder, under a heading that says whose it is. Each line shows a space, the piece that holds the Cash with its markers beside it, and after the arrow each piece that could receive it. When a piece holds several Cash markers, click a Cash beside it (or reach it with Tab and press Enter) to leave that Cash and any after it behind, or click a dimmed Cash to include it again; then click the receiver. The briefing names both pieces, how much moves and who owns the Cash afterwards, and the button commits it, as in **Transfer 1 Cash to Directorio Guerrilla**. Pieces of one kind and face are alike, so transfers with the same result are listed once, and **1 of 2** marks a line that stands for two like pieces. While your own Resource transfer window is open, cancel it or set it aside first.
- **No separate question at Finish:** Finish records the Operation directly without pausing to ask other Cash owners ([#801](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/801)).

An agent's faction sees and makes its own transfers in its session at any open decision, including during your turn.

### Cash of a removed piece

When an action removes a piece that holds Cash, its owner decides first, one Cash at a time: under another Guerrilla or cube that stays in the space, or let go. The acting faction then places what was let go, where its rules allow it ([local policy](local-rule-policies.md#cash-that-an-action-removes)). A choice with only one possible outcome is not asked. Until both have answered, no other Cash moves in that space.

## Syndicate's Muscle

Choose **Use Muscle** inside Syndicate's Rally, March or Construct to move 1 or 2 of Government's cubes, from any spaces, to protect a Casino or an economic center (R 4.5.3; [#558](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/558)). The Operation waits while you choose:

1. Choose the destination on the map: a City with an open Casino takes Police; a Province with an open Casino, or an economic center, takes Troops.
2. Choose 1 or 2 cubes in another space. Where cubes of that kind hold Cash, each distinct mix of bare and Cash-holding cubes is listed with its Cash pick; carried Cash moves with its cube (keeping distinct stacks separate) and **Government keeps ownership of its Cash** (R 4.5.2; [#803](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/803)). Choose a second space to take one cube from each. A selected space is listed in the panel, where **×** removes it, and **Change destination** starts again.
3. Commit Muscle. **ON COMMIT** lists what leaves each space and what arrives, and Control changes with the cubes.

**Leave Muscle mode · nothing done** returns to the Operation with Muscle still unused. Muscle costs nothing and needs none of Syndicate's Guerrillas.

- An Operation takes one of Profit, Muscle and Bribe (R 4.1), and a Limited Operation takes none (R 2.3.5).
- Before the first executed space or move, Muscle commits only while the Operation keeps an executable space or move, and Finish then waits for it ([local policy](local-rule-policies.md#profit-before-construct-on-card-20)).

## Syndicate's Bribe

Choose **Use Bribe** inside Syndicate's Rally, March, Terror or Construct to pay 3 Resources and act on pieces in one space (R 4.5.4; [#559](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/559), [#798](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/798)). Bribe does one of these:

- remove up to 2 of Government's cubes, Troops and Police in any mix;
- remove or turn over up to 2 Guerrillas of any faction, Syndicate's included; one may be removed and the other turned over;
- remove 1 Base of 26July, Directorio or Government, even beside its Guerrillas or cubes.

The Operation waits while you choose:

1. Choose a space on the map, then a piece and what happens to it. The space need not be one the Operation pays for.
2. Choose a second cube or Guerrilla there if you want one. The panel lists each chosen piece, where **×** takes it out, and **Clear selection** starts again.
3. Commit Bribe. **ON COMMIT** lists the cost, each piece and any change of Control. Removed pieces return to Available Forces. If one held Cash, its owner decides first [where that goes](#cash-of-a-removed-piece); then you may place what it lets go with any Guerrilla or cube there.

**Leave Bribe mode · nothing done** returns to the Operation with Bribe still unused.

- One piece is enough, unless a Bribe before the first executed space needs a second to leave the Operation one. Guerrillas of two other factions go together only where one of the two has no other Guerrilla there; Syndicate's own go with anyone's ([local policy](local-rule-policies.md#how-many-pieces-bribe-takes)).
- An Operation takes one of Profit, Muscle and Bribe (R 4.1), and a Limited Operation takes none (R 2.3.5).
- Before the first executed space or move, Bribe commits only while the Operation keeps an executable space or move (for example, flipping an Active Syndicate Guerrilla Underground before ordinary Terror, at 3 Resources when in an economic center or 4 in a City or Province). Finish then waits for that space or move ([local policy](local-rule-policies.md#profit-before-construct-on-card-20)).

## Syndicate's March and Terror

Both follow R 3.3.2 and R 3.3.4 in every role on any card ([#798](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/798)):

- **March** moves Syndicate Guerrillas into adjacent spaces (1 Resource per final City or Province destination, 0 for an economic center, Activation when moving Guerrillas plus cubes exceed 3 in Support or an economic center; 1 final destination when Limited). **Use Profit**, **Use Muscle** and **Use Bribe** accompany ordinary March; **Move before Special Activity** commits planned moves while keeping March open so a Special Activity can act on the new board.
- **Terror** Activates 1 Underground Syndicate Guerrilla in each chosen space: a City or Province costs 1 Resource, gains a Terror marker (up to the 20-marker supply) and shifts 1 level toward Neutral; an economic center costs 0 Resources and gains Sabotage. **Use Bribe** (and not Profit or Muscle, R 4.5.1, 4.5.3) accompanies ordinary Terror, including immediately before Terror to flip an Active Syndicate Guerrilla Underground (R 4.1, 4.5.4).
- With no qualifying Syndicate Guerrilla on the map, the action row is refused and cites R 3.3.2 or R 3.3.4. **Manage own pieces** and Resource transfers stay open during both Operations.

## Syndicate's Rally

Pay 1 Resource per City or Province, at any Support level, and choose each space on the map. In each, place one Guerrilla from Available Forces or, where Syndicate has an open Casino, turn all its Guerrillas there Underground instead (R 3.3.1). Resource transfers and **Manage own pieces** work as in Construct.

- **1st Eligible:** **Rally · Operation**, with **Use Profit**, [**Use Muscle**](#syndicates-muscle) and [**Use Bribe**](#syndicates-bribe) offered before, between or after the paid spaces. Finish records Operation Only, or Operation + Special Activity once one of them is committed.
- **2nd Eligible after the 1st Eligible's Event:** the same, recorded in the Operation after the Event box either way (R 2.3.4).
- **2nd Eligible after the 1st Eligible's Operation:** **Rally · Limited Operation**, beside Limited Construct: exactly one space, without Profit, Muscle or Bribe (R 2.3.5).

Finish needs a paid space ([policy](local-rule-policies.md#an-ordinary-operation-needs-an-executed-space)). Profit, Muscle or Bribe used before the first paid space leaves that space owed ([policy](local-rule-policies.md#profit-before-construct-on-card-20)). **Back to the action choice** is offered until the first paid space, Casino management or committed Profit, Muscle or Bribe; a Resource transfer does not close it and stays.

A Guerrilla that Rally places beside an open Casino can hold Profit's Cash at once.

## Sierra Maestra Manifesto's Event

Whichever faction earns the Event on card 19 can select **Event** and commit it with **Choose Event**. The placement decision then passes through the four factions in the card's order: 26July, Directorio, Syndicate, Government. A faction decides even if it is Ineligible or has already acted on the card. The faction that executes the Event stays Eligible for the next card; the others' Eligibility follows from what they did.

Choose a highlighted space, where the deciding faction already has a piece. The popover names its pieces there, including a closed Casino if that is what qualifies the space. Select a mix to see what comes from Available Forces and how Control and standings would change, then **Place these pieces**. The Event places two non-Casino pieces together in one space at no Resource cost. If the faction can place only one, the popover offers that mix with **Place this piece**. Tab reaches the same spaces, mixes and confirmation, and Enter activates them.

Pin **Decline placement** to see who goes next, then select it to commit. Restarting between decisions restores the pending faction.

During the Event its executor can also pin its own **Remove own pieces** or **Resource transfer**, whoever is placing ([both decide](local-rule-policies.md#who-opens-a-resource-transfer)). If a removal took the executor's only piece in a space, that space no longer qualifies for its placement. Once a removal or a request is done, the same faction resumes its placement.

While the Event is open, the panel lists each placement made so far under DONE, and each decline as a rule note, since it changed nothing. After the last placement the 2nd Eligible faction, if one remains, may Pass or execute an Operation, with a Special Activity if desired, and otherwise the card ends.

## The Twelve's shaded Event

Whichever faction earns the Event on card 20 can pin **Event · shaded** and select **Choose shaded Event**. The map highlights every space tied for the most Guerrillas, counting every faction's Guerrillas, Active and Underground, and labels each with its name and count, such as **Havana · 4**; the label of the space whose popover is open turns dark. The panel names them and the number to remove: half, rounded up. Open a highlighted space. Its popover has one row per faction and face present there. Set how many of each return with **−** and **+**; each stops at what is there and at the required total. Once the selection is complete, ON COMMIT lists what goes to Available Forces and any change of Control or standings, and a rule note says what stays and who keeps Control. **Back** discards the selection. **Remove N Guerrillas** commits it, and the pieces return to their owners' Available Forces. Tab reaches each space, each **−** and **+**, **Back** and **Remove**; Enter activates them.

A refusal, such as **Remove** before the selection is complete, stays on its slip until the next **−** or **+**. A long count or result line breaks onto a second line and moves what follows down. When the popover would not fit between the top of the map and the cards, it is drawn smaller so that all of it, **Remove** included, stays above them. In a 16:9 window that happens with four or more groups, and with three when several of its lines break. When no Guerrilla is on the map, at the selection or after the executor's own removals, no space is highlighted and the Event removes none ([local policy](local-rule-policies.md#the-twelve-with-no-guerrilla-on-the-map)): pin **Remove no Guerrillas** in the panel and confirm it.

While the Event is open, the faction executing it can also pin its own **Remove own pieces** and **Resource transfer** (R 1.4.1, 1.5.1). Removing its own Guerrillas does not count toward the Event's return. If it changes which spaces have the most Guerrillas, the removal's preview says so, and after **Done** the map, the quota and the popover's rows follow the new board. Transfers close when the Event's return is committed.

Guerrillas that hold Cash have a row of their own, which draws what each of them holds. When one returns, its owner decides [where its Cash goes](#cash-of-a-removed-piece); what it lets go returns to Available.

## Fangio's Event

Whichever faction earns the Event on card 21 can execute either text.

- **Event · unshaded:** pick a City on the map (Provinces and Economic Centers are excluded). Its popover previews the shift toward Active Opposition (1 level, or 2 levels if any 26July piece is there, bounded at Active Opposition; a City already at Active Opposition stays choosable with no shift and a rule note explaining why) and any standing changes. Confirming commits the shift.
- **Event · shaded:** pick up to two distinct spaces with any Casino (open or closed) on the map; refused Casino spaces show a reason callout beside the space. Each highlighted space's popover offers opening 1 closed Casino for free (0 Resources) or placing 1 Cash Available with a chosen Guerrilla or cube (owned by that piece's faction, with no Profit income). Editing, replacing or removing selections in the panel changes nothing until **Fangio · ...** (or **Resolve Fangio · no effect** when no Casino space can resolve under R 5.1.3) commits them at once.
- **While either text is open,** its executor can also pin its own **Resource transfer** (R 1.5.1, with the giver deciding every request) and **Remove own pieces** (R 1.4.1). A returned piece that holds Cash names where its Cash goes (R 4.5.2), and any owner may [transfer its Cash](#transferring-cash). If a removal takes a holder already selected for the shaded text, the commit is refused until the executor replaces or removes that selection.

After either Event the 2nd Eligible faction, if one remains, may Pass or execute an Operation, with a Special Activity if desired, and otherwise the card ends.

## Turning the card

When a card has settled, inspect the board, what each faction did and its Eligibility for the next card, then choose **Advance to** the card in preview. The advance is saved at once, and then you see it: the preview lifts off the draw deck and crosses to the played pile, and the card under it turns over where it lies, its back showing as it turns ([the card advance](../art/atlas/MAIN-VIEW.md#the-card-advance)). The count discs are not shown while a card is in the air; they are back as the cards land. A click anywhere, Space or Enter lands the cards at once and does nothing else. No card or pile tag shows while a card is in the air; a pinned one is back as the cards land.

The advance carries the board, Resources, Cash and its holders, and Control unchanged; each faction's Eligibility is the one shown at settlement (R 2.3.7–2.3.8). The 1st Eligible is the leftmost Eligible faction in the new card's order. Restarting resumes the same opening, and a repeated advance is refused.

## Handing a faction to an agent

Claude Code or Codex can play a faction for you. The four cards along the bottom say who plays each faction ([SEATS.md](../art/atlas/SEATS.md)). **Hand over** asks which of the two is to play it, and the game starts that agent when you choose one; Escape or a click on the map puts the question away. **Take back** makes the faction yours again. F1 to F4 do the same for Government, 26July, Directorio and Syndicate: the key takes the faction back, or asks who is to play it, and Enter then starts Claude Code. Over the transfer modal the question has the keyboard while its answer carries the focus mark; a click on the modal's controls, or opening or reopening a Resource transfer, puts it away too. While you write a proclamation, the key only takes back. Each client needs [preparing once](#preparing-an-agent). Until you choose one, the game starts no agent and needs no account and no tmux: to play every faction yourself, to look at a save or to go on with one, prepare nothing.

- **Starting takes some seconds,** and the table stays usable meanwhile. The card says "Agent is starting" until the agent looks at the table, and "Silent" when it has not looked after four minutes. When the client does not get ready, the faction is yours again and the notice says why and what to do about it. When it is ready and its agent does not look at the table, as when your plan's allowance is used up, the faction stays with it and the notice says so.
- **What went wrong** stays on the notice until you put it away, do something else about that faction's agent, or the game hears from the agent. What it says of an agent that still has its faction is over, too, when the match can go no further, and what it says of a running client when that client ends. When it went wrong with several, putting one away shows the next. The game says what it knows, such as a sign-in that no longer holds, and does not guess: a used-up allowance looks like any other silence, so look at your plan's usage. It shows you nothing of the client's own window.
- **An agent that stops** keeps its faction, and its open decision waits. Its card says "Silent" and for how many minutes, and offers **Wake**: the game tells the same session to go on, once it has ended its turn. When its client does not come back to its prompt within a minute and a half, it is told nothing, and you can wake it again later. Once you have pressed **Wake**, the card offers **Start fresh**: that session ends, and a new one of the same client takes its place, with its brief and the decision as it stands. What the old one still sends is refused, and a move of its that the table held is not made. A session that waits for another player is "at the table" however long that takes, and one that has just been asked is "Thinking".
- **An agent whose client ends** leaves its faction and its open decision as they were too. Its card says "Its agent has gone", and offers **Start fresh**. When the fresh client does not get ready, the card says the same again and the notice says why.
- **Take back** is there at any of these moments. The game never makes a move for an agent, and never goes over to another client, or to paid use by itself.
- **One running game at a time** can start agents for a save.
- **One session plays one faction.** A faction whose agent has not come yet, or has gone, waits and never acts. A silent agent's card and panel say for how many minutes it was not heard from, and nothing moves for it meanwhile. As it first looks, a session is given its faction's seat brief: its objective and standing, its forces, its actions under the rules and which of them this build plays, and its rivals' standings. The brief gives no advice and tells nothing that faction may not know.
- **While an agent's faction decides,** the panel says whose decision it is and its options can be read and not chosen; the map, with its popovers, the cards and the standings too. You turn the card yourself, whichever factions you play.
- **An agent's choice waits** for a card or the Kidnap die to come to rest and for a landed die to show its result for 2 seconds (Continue ends that sooner). A popover, a pinned or opened briefing, a pinned card tag, a due or open [edition](#the-newspaper), the transfer modal while it asks you to decide, an open proclamation composer and an open Broadsheet also hold the choice. If you decide first and the match moves on, the agent chooses again.
- **Transfer requests** go to whoever plays the giver. An agent that asked can [withdraw its request](#resource-transfers) while you, as the giver, decide, and so can you while an agent does.
- **Alberto Bayo’s free Rally** has two executing factions, 26July and the one that executes the Event, unless 26July executes it itself. When you play the Event’s faction and an agent plays 26July, your own transfer and removal stay on the panel while 26July chooses its Rally. When an agent plays the Event’s faction, it reads in its view that it has the same two choices, but it is not called for them. While one faction’s transfer or removal is open, the other can only answer a request put to it.
- **Taking a faction back** ends its session, with its client, and cancels its pending choice. Use F1 to F4 when a page covers the seat card.
- **Save · quit** ends every session, and so does the game when it is lost: the clients close by themselves. After a relaunch you play all four factions. The same decisions produce the same game position whoever made them.

### Preparing an agent

Do this once for each client that is to play. The game has a home of its own for it, so nothing here changes how you use the client otherwise, and your own instructions and MCP servers do not reach the agent.

1. Install `tmux` and the client. The game starts one version of each, and the next step names it when yours is another.
2. `scripts/play sign-in claude`, or `codex`, signs it in with your subscription.
3. In your account, see that nothing past the plan can be charged: at claude.ai extra usage is off; at chatgpt.com the balance of credits is zero and automatic reload is off. Then `scripts/play confirm-no-charges claude`, or `codex`, keeps your word for it.
4. `cargo test --locked --test clients -- check claude codex --record` holds the installed clients to the game's launch and keeps a pass. Name one client to check that alone. It uses no sign-in and no allowance, needs `strace`, `socat` and `openssl`, and takes about two minutes. Repeat it when the notice asks for it, as after an update that changes the launch.

- **What the agent sees and does.** With the game's tools it looks at the table, waits, chooses, publishes and reads earlier reports. Its brief, the position and its legal choices come with its first look. Each client keeps a few tools of its own that the game cannot take away, and none of them reads a file or runs a command: Claude Code's ends the conversation, and Codex's list what the game's tool server offers, and read, name and archive the conversations in the agent's own home, which are those of its faction in this match. Claude Code also tells its agent your account's email address. [The shared library](https://github.com/joeloverbeck/unfolded-tabletop/blob/249d46a588aaae098060b6b04814a2cfcbb60361/docs/agents/clients.md) says how that was measured.
- **What it costs.** Its turns use your plan's allowance. Waiting uses none ([ADR 0004](adr/0004-agent-sessions-are-woken-and-do-not-poll.md)).
- **Where it runs.** Its window is in a tmux server of the save's own, and its files are in `sessions` in the game's data directory. The next game to start an agent for that save closes what an earlier one left there.

## The newspaper

When a faction you do not play completes an action, an edition of *El Correo de la Isla* opens over the table and says what changed ([NEWSPAPER.md](../art/atlas/NEWSPAPER.md)): the faction, the action and the spaces, the pieces, Resources, Support and Opposition, Control, markers, standings, eligibility and a die roll. The game writes it from the committed result. One opens partway when you must decide inside another faction's action, such as on a Transfer request or a Rally, and the next one tells only what followed. There is none for a faction you play. A faction that changes hands during its action is told from where it became an agent's, and one you take back is yours from your first decision for it. Until then nothing its agent did is lost: the next edition tells it if you hand the faction over again, or if agents end the action.

- **It opens** once the pieces and the die have come to rest; a hover or the camera does not delay it. While it is open, your controls, the camera and the keys beneath it do nothing, and an agent's next choice waits. F1 to F4 still take factions back. For a faction of yours the question stands on its card once the page is away, as it does under a Broadsheet. A decision you make before it opens is refused with a notice, and nothing is decided.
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
| `Enter`, `Space` | Acknowledge an open Broadsheet, put an edition away, land a moving card, or activate the focused control. A dark line marks the button, row or option that Enter would press. In the transfer modal that is the main button until Tab reaches another control, or the answer to a seat card's question while that has keyboard focus. A focused space, card, pile, marker supply or Available Forces row shows its tag. [Focus mark](../art/atlas/FOCUS-MARK.md) |
| `Left`, `Right` | Browse proclamations in an open Broadsheet, turn an open edition's pages, or orbit the map |
| `Up`, `Down` | Scroll an open Broadsheet or orbit the map |
| `F1`, `F2`, `F3`, `F4` | Hand Government, 26July, Directorio or Syndicate to an agent, or take it back ([above](#handing-a-faction-to-an-agent)) |
| `Escape` | Acknowledge an open Broadsheet, keep the current draft and close the composer, put an edition away, close a card tag, put away the question which agent is to play a faction, unpin a briefing, cancel an open transfer, or close a tag or popover. A space popover closed from the keyboard leaves focus on its space |

The camera answers wherever the pointer is over the map. A scroll, a drag or a click on a panel stays with that panel: it neither moves the camera nor reaches the space beneath. The transfer modal, an open edition and an open Broadsheet take camera input while open.

## Saving and quitting

Every decision is saved as it is made. Reading, previews, camera moves and cancelling have no effect on the match. Reading cards never undoes an effect or rerolls.

**Save · quit**, in the bottom-right corner, closes the game. Hover it, or focus it with Tab, for its tag; click it, or press Enter on it, to quit. Relaunching with the same `--save` resumes that record, including an open Kidnap, a landed die and a pending request. A card that was still moving when you quit is already played: the cards lie at rest and nothing is replayed. README covers recovering a damaged save.

**Notices.** A slip above the seat cards and Save · quit says why a decision or a control was refused, shows an error such as a save changed in another session (reload before continuing), and before the match opens says that the assets are loading and no save has been created, or why launch stopped. A decision that succeeded shows no slip: its result is on the map, the ledgers and the Sequence of Play track. Click the slip to dismiss it; the next notice replaces it, but for [what went wrong with an agent](#handing-a-faction-to-an-agent), which waits its turn. The loading state and a launch error stay until the match opens or you quit ([MAIN-VIEW.md, "Save · quit and the notice slip"](../art/atlas/MAIN-VIEW.md#save--quit-and-the-notice-slip)).
