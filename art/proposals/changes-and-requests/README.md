# DONE, Changes and the results behind a request

Three alternatives and two merges for [#924](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/924), the first ticket of [#862](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/862). Two things had no accepted design: the switch between **DONE** and **Changes** in the action panel, and the way from a Resource request to the results so far and back.

| Alternative | The switch | How Changes is laid out | From a request to the results so far | A Pass |
|---|---|---|---|---|
| A · Tabs | Two paper tabs on the list's top edge | By subject: Resources, victory, spaces, Control, Available Forces, marker supply, next card | Tabs on the request's window lift it off the table, and **REQUEST** or **Back to the request** returns | One tab |
| B · Folding headings | Two headings, one of them open | A ledger: a row for each faction, then each space, then pieces and markers | None is needed: the request stands in the panel under the results | One heading |
| C · Turned like pages | A red control beside the heading | A running account: each step and what it moved, then the sums | The panel stays bright beside the window, and **See the map** puts the window aside | No control |

The switch, the layout of Changes and the request can be chosen apart.

Each alternative has four sheets. The first two show panels: a finished Terror held with **Continue** (1), a finished Pass (2), a Garrison of 27 cubes on two pages beside the player's own Cash transfers (3), a settled card with **Advance** (4), and an open Assault that asks about a removed piece's Cash (5). The other two show the whole table with a Resource request (6). Open a picture at its original size: one of its pixels is one pixel of the owner's display.

The owner then asked for stronger merges, and **D** and **E** were drawn. [They stand below](#the-merges), after A, B and C.

## A · Tabs

[![A, results](a-tabs-1.png)](a-tabs-1.png)
[![A, long list and settled card](a-tabs-2.png)](a-tabs-2.png)
[![A, a request](a-tabs-3.png)](a-tabs-3.png)
[![A, the results behind it](a-tabs-4.png)](a-tabs-4.png)

- **For:** both names are always in view and in one place, and a tab says by its shape that it can be clicked. Changes reads as the rest of the panel does, label first and values after. A chain such as 0 → 2 → 1 → 0 keeps a payment in view that the final balance hides.
- **Against:** the tabs take 23 reference px more than today's heading. Changes says what moved but not which step moved it. During a request the results and the amount are never in view together.

## B · Folding headings

[![B, results](b-folding-headings-1.png)](b-folding-headings-1.png)
[![B, long list and settled card](b-folding-headings-2.png)](b-folding-headings-2.png)
[![B, a request with DONE](b-folding-headings-3.png)](b-folding-headings-3.png)
[![B, a request with Changes](b-folding-headings-4.png)](b-folding-headings-4.png)

- **For:** the folded heading says what it holds before it is opened. The ledger puts each faction's figures on one row. The request hides neither the map nor the results, and there is nothing to put aside or find again.
- **Against:** the heading of Changes stands lower or higher as DONE is longer or shorter. Some cells of the ledger stay empty, and its columns are a form that no other list of the panel has. The accepted request window would be given up for a smaller form, and a long list above the request would have to turn pages early.

## C · Turned like pages

[![C, results](c-turned-like-pages-1.png)](c-turned-like-pages-1.png)
[![C, long list and settled card](c-turned-like-pages-2.png)](c-turned-like-pages-2.png)
[![C, a request beside the results](c-turned-like-pages-3.png)](c-turned-like-pages-3.png)
[![C, the window put aside](c-turned-like-pages-4.png)](c-turned-like-pages-4.png)

- **For:** it is the smallest change, in the form of the page controls that the lists already have. Changes says which step moved each figure. During a request the results are beside the amount without a click, and the accepted window stays as it is but for one control.
- **Against:** the control is easy to miss, and on a long list a second pair of page controls stands below it. The account is the longest of the three, and it repeats a total in every step that moves it. The tab that brings the window back is the one that **Wait** uses, so the two look alike afterwards.

## What the owner said of them

On 2027-01-02, of A, B and C:

- **Liked:** A's two tabs, which part what was done from what it changed, and its subject labels (RESOURCES, VICTORY and so on). The lines between kinds of change in B and C. C's names for what caused a change ("Air Strike", "Syndicate gave 2", "Havana"). C's **See the map**, as long as the way back is obvious.
- **Wanted:** a quiet separator where two factions share a row, and distinct colours for the two ends of Support and Opposition.
- **Disliked:** B's headings and its cramped columns, and its request inside the panel, since a request is a state of its own and deserves its window. C's switch, which took a moment to find. "27 groups moved", which reads as 27 pieces. A's tabs on the request's window, which look misaligned with its heading. The shadow over most of the screen: the window should have a shadow of its own.

## The merges

Both keep A's tabs and subject labels, B's and C's lines between kinds of change, and the request's own window without the dimmed table. They share every DONE list.

| Merge | What leads in Changes | The way back to the request |
|---|---|---|
| D · What changed, and why | The subject, with the cause in grey at the right | The window folds to its green heading over open sea, with **Back to the request** on it |
| E · Step by step | The step, with its subjects under it and the sums last | The window goes, and the panel's main button becomes **Back to the request** |

The two ways back can be swapped.

### D · What changed, and why

[![D, results](d-what-and-why-1.png)](d-what-and-why-1.png)
[![D, long list and settled card](d-what-and-why-2.png)](d-what-and-why-2.png)
[![D, a request](d-what-and-why-3.png)](d-what-and-why-3.png)
[![D, the window folded to its heading](d-what-and-why-4.png)](d-what-and-why-4.png)

- **For:** it answers what changed in one look, and the cause is beside each figure that needs one. It stays short: a Terror in six spaces takes about 12 lines. It adds to DONE, which already goes step by step. The folded window is plainly the same object, in its faction's colour, with its button in the same corner.
- **Against:** the cause is a few words and not a full account. A reader who wants the figures after each step has only the values on the way (0 → 2 → 1 → 0). The folded heading stays over the sea above the map.

### E · Step by step

[![E, Changes](e-step-by-step-1.png)](e-step-by-step-1.png)
[![E, the window gone](e-step-by-step-2.png)](e-step-by-step-2.png)

- **For:** every figure stands under what caused it, and the balance and the total can be followed step by step. The whole table is free while the window is away, and the main button is hard to miss.
- **Against:** it repeats the order of DONE, and the same subjects return under every step. A Terror in six spaces would take about 36 lines, which is three pages. With the window gone, nothing in the middle of the table says that a request is open.

### Common to D and E

- **Support and Opposition** are drawn on the scale of the map's tags, from red (Active Opposition) to blue (Active Support). The full cell is where the space stands now, and the outlined one is where it stood.
- **Two factions in one row** have a thin upright line between them.
- **A cause** stands in E's step headings. In D it stands beside each change of Resources, victory or Eligibility, and the other rows name one only where something beside the Operation caused them, such as Air Strike.
- **An action whose DONE tells everything,** such as the Pass drawn here, keeps the plain heading DONE, since one tab alone would promise another.
- **Nothing is dimmed.** The window has a shadow of its own, as [its accepted design](../../atlas/TRANSFER.md) drew it and the game never did. The rest of the table can be read, and no move can be made there while the window is open or folded. The seat cards work as always, and so do the panel's tabs and pages. The player composes their own request in the same window, so it would lose the dimming there too.
- **Looking is not Wait.** It answers nothing and keeps the amount, and Wait keeps its own tab in the top band.
- **New in the request:** **See the map**, the window's shadow, the undimmed table, and in D the folded heading with its words. The window is otherwise the game's own.

## What the build takes from D

The owner chose the drawings. The agent settled these points after the choice, for the tickets that build it:

- **When the tabs appear:** as soon as Changes can tell more than DONE. Syndicate's Pass has them when its Resources move its margin, and the Pass drawn here does not. Before an action has done anything there are none.
- **Values on the way:** a figure that goes and comes back shows each value, be it Resources or a count of pieces. Where such a row is long, its cause takes a second line.
- **What a final count would hide,** such as Muscle's counts at each origin and the destination or what each Casino change did, stands under SPACES: the space's name, the piece drawn, then its count or its face before and after.
- **A shift across Neutral,** such as unshaded Fangio can make, is too long for its row and takes a second line.
- **Cash transfers during a hold:** a click pins one and the panel's button then names and commits it, as in [its accepted form](../cash-transfers/README.md). After that the button is **Continue** again.
- **Without the dimming,** whose layer also stops clicks on the table today, the build itself must keep moves from the map. Tags can be read with the window open or folded. The camera rests while the window is open, as today, and works while it is folded.

## Common to all of them

- **The button keeps its place.** **Continue** stands where the panel's button always stands, so a short result leaves paper above it. Above it, one line says who is next and who plays them.
- **Everything else is accepted:** the DONE lines ([pieces first](../drawn-results/README.md)), the page line ([long plans](../long-plans/README.md)), the Cash transfers ([by owner](../cash-transfers/README.md)), the option rows, the rule notes, the request's window and its pending tab.
- **A finished result opens on its first page,** since nothing more will be added to it. An open action's list opens on its newest page, as today.
- **A Resource transfer is one result of two lines:** what was asked and given, then both balances.
- **Said once:** one grey line under Changes explains the margin.
- **Every panel ends at 940 reference px.** The seat cards begin at 1123.

## Recommendation: D

DONE already tells the steps in order, so Changes serves best by telling what it all came to, and D says why without telling the steps again. Its request keeps one object in view from the first look to the answer. E is the choice if following each step's figures matters more than a short list.

## Selection

The owner chose **D · What changed, and why** on 2027-01-02 ([#924](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/924)), as recommended: "D is very good and clear. I don't have any problem with it. [...] Let's go with D." Of E they said that it "presents the same information in a more confusing way". A, B, C and E are not built.

The review then corrected some words in the drawings. The line on the margin had said that a faction "wins above 0", which is not the rule. Pieces returned to Available Forces no longer stand under SUPPLY, the window again says "Transfer request", and B's folded line for the Assault names victory. D's and E's opinion scale is a little narrower, so that a shift from Neutral fits beside the longest name, Camagüey Province.

## Sources and exports

- **Layout:** [`changes-and-requests.figcraft`](changes-and-requests.figcraft) holds the eighteen frames, with the `Atlas` colours of `art/atlas/atlas-action-choice.variables.json`. Each is 6144×3456 at the accepted panel's scale (reference ×2.7), exported at scale 0.625.
- **Graphics:** accepted Atlas exports, except the scale of Support and Opposition in D and E. It is drawn in FigCraft as a stand-in for the scale of the map's tags (`atlas-opinion-*.png`), smaller and with an outline for where the space stood. The build needs it from VectorCraft.
- **Table:** the development seat's 3840×2160 captures at `5288e86b`, with the request open and set aside. Drawn over them are the panel, the words, chair and button of the three seat cards that agents hold, and each alternative's own controls. In A, C and D the request's window is the captured one.
- **Facts:** each position was played through the game's rules at `5288e86b`, and the figures are those of its Action report and of the standings after each decision.
  - **1:** the prepared position, 26July's Terror in Oriente and Santiago de Cuba, for which Syndicate gives 2 of 3 Resources.
  - **2:** Government's Pass on card 18, after the shaded Event on card 17.
  - **3:** a Garrison of 27 cubes with Air Strike on card 22, from a start that spreads Government's cubes over six spaces so that the list is long enough to turn pages.
  - **4:** after 1, Directorio's Limited Terror in Havana, for which Syndicate gives 2.
  - **5:** Government's Assault on card 39 in a shuffled game.
  - **6:** the prepared position, 26July's Kidnap and its Terror in Oriente, then its request for 3.
- **Tool:** FigCraft CLI 0.21.0, installed on 2026-12-28 from a clean checkout of `storytold/figcraft@97a4ddda3` (reflog and timestamp evidence, not a recorded build).
- **Private material:** no card art is embedded. Both piles' top cards are blank in the captures.
