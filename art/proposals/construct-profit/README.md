# Construct with Profit on card 20

Syndicate is 2nd Eligible on *The Twelve* after 26July's shaded Event, so it may Construct with or without a Special Activity (R 2.3.4, 3.3.5). Profit either puts Cash under a Guerrilla or cube in one or two spaces with an open Casino, or closes Casinos and removes Syndicate Cash for +3 Resources each (R 4.5.1). It happens at one moment, before, during or after the Operation (R 4.1). On 2026-11-30 the owner selected **B+ · Profit mode**, a merge of B with parts of A and C. This record and the spec that follows it carry the selection.

## Selected: B+ · Profit mode

[![B+ Profit mode](b-plus.png)](b-plus.png)

- **The mode:** "Use Profit" switches the map into Profit mode, as removal mode does.
  - The map marks where Profit can act and names, beside the space, why a space cannot.
  - The panel holds the mode switch, the selections, the outcome and one commit, matching Profit's single moment.
- **The space popover:** lists each Guerrilla or cube group that can hold the Cash and which faction would own it (from A).
- **The switch:** states each side's reach ("Place Cash · 1 space", "Close · up to +9"), and the panel says that Profit takes one side or the other (from C).
- **Close mode:** each open Casino and each Syndicate Cash on the map takes a +3 tag that adds or drops it ([inset](b-plus.png)).
- **Reuse:** the same holder rows serve the forced transfer when a Cash holder is removed (R 4.5.2).

Construct itself keeps the established space popover ([shared frame](s-construct.png)): place a closed Casino or open one, Pay 5, and what changes. A closed Casino counts for neither Control nor Syndicate's open Casinos (R 1.4.4, 1.7).

## The alternatives shown

| Frame | Profit is chosen |
|---|---|
| [A · In the popover](a-popover.png) | in each space's popover, with the mode switch in the panel |
| [B · Profit mode](b-mode.png) | on the map in a mode; the panel commits |
| [C · Profit sheet](c-sheet.png) | on one sheet over the map with both sides together |

- **A:** keeps a space's actions together, but a two-space Profit spans two popovers and must block Construct payments in between.
- **B:** keeps choosing on the map, as the [Operation ruling](../../../docs/foundation/02-rules-and-verification.md#engine-authority) does, and commits once.
- **C:** shows everything at once, but turns spaces into a list of controls and hides the board.

## Position and files

- **Position:** the played Havana tie after card 20's Event, from #303's committed capture. Syndicate has 16 Resources and open Casinos in Havana, Pinar del Río and La Habana, and one Underground Guerrilla in Havana. The frames assume Las Villas already paid (16 → 11).
- **Base image:** `base-card20.png` is that capture cropped above the card tray in PhotoCraft CLI 0.23.1 (`storytold/photocraft@8d7c1f833f`), so it carries no card face.
- **Layout:** `construct-profit.figcraft`, page 1, frames "S Construct in Las Villas", "A Profit in the popover", "B Profit mode", "C Profit sheet" and "B+ Profit mode merged". The frames are 1920 × 780 units, half the 4K pixels; the PNGs are 2× exports.
- **Editor:** FigCraft CLI 0.18.1, installed on 2026-11-27 from a clean checkout of `storytold/figcraft@a66bb68f7e` (reflog and timestamp evidence, not a recorded build).
