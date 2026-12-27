# Profit's +3 tags

Five alternatives for [#825](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/825). On Profit's Close side, each open Casino and each Syndicate Cash on the map has a +3 tag. A space's tags stand in one line that never wraps, so they run under the panels or cover a neighbour's. In Santiago, 1 Casino and 1 Cash are enough.

Each lettered sheet is 3840×2160, and its map crops are at the owner's real size: open the PNG at its original size to judge the type. The seven crops show the same boards on every sheet: an ordinary board (west and east), Havana with Cash under both faces, Santiago with the most that one space can hold, the crowded middle, and the fullest boards in the east and the west.

| Alternative | Clicks for one item | Santiago with 6 items | What it covers |
|---|---|---|---|
| **A · Strip of pieces** | 1 | 629 × 104 px, two lines | a little coast below La Habana |
| **B · One tag, then the popover** | 2, then 1 for each more in that space | 512 × 50 px, popover 574 × 476 | the same; an open popover covers the spaces beside it |
| **C · Lists in the sea** | 1 | 510 × 313 px | nothing on the drawn boards, but most of the sea round the island |

Today that line in Santiago would be about 3490 px wide, with 2437 px free between the panels.

**Common to all five:**
- The tags of Havana, Camagüey Province and Oriente move to the open sea above them. Below Havana, a tag covers La Habana's name and pieces even on an ordinary board, as it does today.
- A tag stands clear of the panels, the economic centers' boards and the other tags, and moves aside where it must.
- The pieces are drawn as they stand on the map, where each Cash holder is already its own piece: a plain Guerrilla is Underground, and one with a star is Active.
- A chosen item is inked (in E, its pip), keyboard focus has the accepted double line, and a chosen item still gets its row, in words, in the decision panel.

## A · Strip of pieces

[![A · Strip of pieces](a-strip-of-pieces.png)](a-strip-of-pieces.png)

The space's name once, then a button for each item with its piece drawn. With more than three items, the Cash takes a second line.

- **For:** one click for each item, everything in view at once, and much smaller than C, the only other one of the first three that shows every item at once. It matches the pieces on the map and the planned moves of #816.
- **Against:** the words are gone until an item is chosen, so a new player has to learn that the star means Active. "2nd" is the smallest text in a strip: 20 px type, whose figures stand about 14 px (2.6 mm) high.

## B · One tag, then the popover

[![B · One tag, then the popover](b-one-tag-then-popover.png)](b-one-tag-then-popover.png)

One tag for each space, with what it holds and what that is worth. A click opens the space popover that Construct and Place Cash already use, where each item is a row with a box.

- **For:** the calmest map, on any board. The rows have pictures and full words, and the pattern is one that players know from the Place side.
- **Against:** a second click before anything is chosen, even for a lone Casino. Which item was chosen shows only in the popover and the panel. The open popover covers neighbouring spaces.

## C · Lists in the sea

[![C · Lists in the sea](c-lists-in-the-sea.png)](c-lists-in-the-sea.png)

A list off the coast for each space, with a line to it. Each item has its piece and its words.

- **For:** the plainest to read, with the wording chosen in #817 kept whole. No name or piece on the island is covered.
- **Against:** the largest form, and the eye travels from a piece to its list and back. Each list needs a place of its own in the sea, and those places suit the opening camera: closer or turned views crowd them sooner. Oriente's place has no room for a list with 4 Cash without covering the Sugar Cane board or its rope.

## The merges, D and E

On 2026-12-27 the owner found A messy as soon as a space has more than about two items, had no clear choice among the three, and asked for stronger merges. A repeats itself: six items show six "+3"s, three "2nd"s and a divider after every button. Both merges say each of those things once.

[![A, D and E side by side](a-d-e-side-by-side.png)](a-d-e-side-by-side.png)

| Merge | Clicks for one item | Santiago with 6 items | What it takes from each |
|---|---|---|---|
| **D · Tray of pieces** | 1 | 526 × 104 px | A's single click and drawn pieces, B's one compact form for each space, C's words when the pointer or the focus is on a piece |
| **E · Three buttons at most** | 1 | 693 × 54 px, one line | A's strip and single click, B's counts |

### D · Tray of pieces

[![D · Tray of pieces](d-tray-of-pieces.png)](d-tray-of-pieces.png)

The space's name and "+3 each" stand once at the top. Below them are the Casinos and the Cash themselves, each a button, with each Cash beside the Guerrilla that holds it. A chosen piece is inked, and the top then shows what the space gives, such as "+6".

- **For:** six items are six pictures in one row, with no repeated text. Each Guerrilla is drawn once with all its Cash, as on the map, so "2nd" is not needed. Every Casino and every holder's Cash can still be chosen on its own.
- **Against:** two lines high even for a lone Casino (155 × 104 px for Havana, where A's strip is one line). The words show only for the piece under the pointer or the focus, and in the panel once chosen. The buttons are smaller than A's: 66 × 50 px for a Casino and 54 × 50 px for a Cash.

### E · Three buttons at most

[![E · Three buttons at most](e-three-buttons-at-most.png)](e-three-buttons-at-most.png)

One line, with a button for each kind: Casinos, Cash under Underground Guerrillas, Cash under Active ones. A pip stands for each piece. A click takes one more and fills a pip, and a click on a full button empties it.

- **For:** the calmest line, with three buttons at most as drawn.
- **Against:** a button that counts up has to be learned, and going back from 2 to 1 takes two clicks. It also loses a choice that the game offers today: where one Underground Guerrilla holds 2 Cash and another holds 1, the button cannot say whose Cash goes. That needs a fourth button or a fixed order. At 719 px, Camagüey Province's strip is the widest of all the forms.

## Recommendation: D

D answers what is wrong with A and keeps what is right: one click, everything in view, and pieces that match the map. It is narrower than A and E at their fullest, and it loses no choice. E is the pick if the lowest strip matters more than choosing each holder's Cash. B and C stand as drawn: B if a calm map is worth a second click, C if words matter more than room. Before the merges were drawn, the recommendation was A.

**Not shown yet:** only the drawn boards were checked for clearances. The build checks every space with 2 Casinos and 4 Cash, as #825 asks, and moves a form down or aside where two would meet.

## Sources and exports

- **Layout:** [`profit-tags.figcraft`](profit-tags.figcraft) holds the five 3840×2160 frames and the 3840×1130 comparison, with the `Atlas` colours of `art/atlas/atlas-action-choice.variables.json`. Each PNG is its frame at scale 1.
- **Graphics:** only accepted Atlas exports: `atlas-casino-open.png`, `atlas-top-cash.png`, `atlas-available-syndicate-guerrilla.png` and `atlas-active-star.png`. The focus line is drawn as a plain outline that stands for the accepted focus mark, and B's popover as a plain card that stands for the accepted plate.
- **Map:** crops of the development seat's captures at `901f49f2`, opening camera, on boards made for these drawings. They show the map and an edge of the decision panel. No card art is embedded.
- **Tool:** FigCraft CLI 0.20.0, rebuilt on 2026-12-11 from `storytold/figcraft@18a522e059` (reflog and timestamp evidence, not a recorded build).

## Selection

The owner chose **D · Tray of pieces** on 2026-12-27, for #825. [CHOICE.md](../../atlas/CHOICE.md#syndicates-construct-with-profit) describes it as built. Matanzas's tray stands 16 px lower than drawn and Las Villas's 33 px. Camagüey City's stands further right by a tenth of its width (57 px at most) and Santiago's further left by a twentieth (28 px at most). So the widest trays, 568 px, stay apart, and so does Havana's of 638 px with the third Casino that the Sinatra Event allows. The words under the pointer keep #817's form, "Active holder's 2nd Cash +3", without the drawn dot. Economic Centers, which were not drawn, have their trays beside their boards.

[![Santiago with 1 Casino and 1 Cash, before and after](before-and-after.png)](before-and-after.png)

Santiago with 1 Casino and 1 Cash at the opening camera, on `main` at `901f49f2` above and as built below, where the Cash has keyboard focus. Both are crops of the development seat's captures, without card art.
