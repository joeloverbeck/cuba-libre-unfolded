# DONE, Changes and the results behind a request

Three alternatives for [#924](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/924), the first ticket of [#862](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/862). Two things had no accepted design: the switch between **DONE** and **Changes** in the action panel, and the way from a Resource request to the results so far and back.

| Alternative | The switch | How Changes is laid out | From a request to the results so far | A Pass |
|---|---|---|---|---|
| A · Tabs | Two paper tabs on the list's top edge | By subject: Resources, victory, spaces, Control, supply, next card | Tabs on the request's window lift it off the table, and **REQUEST** or **Back to the request** returns | One tab |
| B · Folding headings | Two headings, one of them open | A ledger: a row for each faction, then each space, then the supply | None is needed: the request stands in the panel under the results | One heading |
| C · Turned like pages | A red control beside the heading | A running account: each step and what it moved, then the sums | The panel stays bright beside the window, and **See the map** puts the window aside | No control |

The switch, the layout of Changes and the request can be chosen apart.

Each alternative has four sheets. The first two show panels: a finished Terror held with **Continue** (1), a finished Pass (2), a Garrison of 27 groups on two pages beside the player's own Cash moves (3), a settled card with **Advance** (4), and an open Assault that asks about a removed piece's Cash (5). The other two show the whole table with a Resource request (6). Open a picture at its original size: one of its pixels is one pixel of the owner's display.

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

## Common to all of them

- **The button keeps its place.** **Continue** stands where the panel's button always stands, so a short result leaves paper above it. Above it, one line says who is next and who plays them.
- **Everything else is accepted:** the DONE lines ([pieces first](../drawn-results/README.md)), the page line ([long plans](../long-plans/README.md)), the Cash moves ([by owner](../cash-transfers/README.md)), the option rows, the rule notes, the request's window and its pending tab.
- **A finished result opens on its first page,** since nothing more will be added to it. An open action's list opens on its newest page, as today.
- **A transfer is one result of two lines:** what was asked and given, then both balances.
- **Said once:** one grey line under Changes explains the margin.
- **Every panel ends at 940 reference px.** The seat cards begin at 1123.

## Recommendation: A, with C's request

The tabs are the clearest switch, and A's Changes is the easiest to scan for someone who has forgotten the rules. For the request, C is stronger: the results so far stand bright beside the window at once, and one click frees the map. The two fit together, since the panel's tabs work the same whether or not a request is open.

## Selection

Not chosen yet.

## Sources and exports

- **Layout:** [`changes-and-requests.figcraft`](changes-and-requests.figcraft) holds the twelve frames, with the `Atlas` colours of `art/atlas/atlas-action-choice.variables.json`. Each is 6144×3456 at the accepted panel's scale (reference ×2.7), exported at scale 0.625.
- **Graphics:** only accepted Atlas exports.
- **Table:** the development seat's 3840×2160 captures at `5288e86b`, with the request open and set aside. Drawn over them are the panel, the words, chair and button of the three seat cards that agents hold, and each alternative's own controls. In A and C the request's window is the captured one.
- **Facts:** each position was played through the game's rules at `5288e86b`, and the figures are those of its Action report and of the standings after each decision.
  - **1:** the prepared position, 26July's Terror in Oriente and Santiago de Cuba, for which Syndicate gives 2 of 3 Resources.
  - **2:** Government's Pass on card 18, after the shaded Event on card 17.
  - **3:** a Garrison with Air Strike on card 22, from a start that spreads Government's cubes over six spaces so that the list is long enough to turn pages.
  - **4:** after 1, Directorio's Limited Terror in Havana, for which Syndicate gives 2.
  - **5:** Government's Assault on card 39 in a shuffled game.
  - **6:** the prepared position, 26July's Kidnap and its Terror in Oriente, then its request for 3.
- **Tool:** FigCraft CLI 0.21.0, installed on 2026-12-28 from a clean checkout of `storytold/figcraft@97a4ddda3` (reflog and timestamp evidence, not a recorded build).
- **Private material:** no card art is embedded. Both piles' top cards are blank in the captures.
