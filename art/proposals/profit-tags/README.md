# Profit's +3 tags

Three alternatives for [#825](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/825). On Profit's Close side, each open Casino and each Syndicate Cash on the map has a +3 tag. A space's tags stand in one line that never wraps, so they run under the panels or cover a neighbour's. In Santiago, 1 Casino and 1 Cash are enough.

Each sheet is 3840×2160, and its map crops are at the owner's real size: open the PNG at its original size to judge the type. The seven crops show the same boards on every sheet: an ordinary board (west and east), Havana with Cash under both faces, Santiago with the most that one space can hold, the crowded middle, and the fullest boards in the east and the west.

| Alternative | Clicks for one item | Santiago with 6 items | What it covers |
|---|---|---|---|
| **A · Strip of pieces** | 1 | 629 × 104 px, two lines | a little coast below La Habana |
| **B · One tag, then the popover** | 2, then 1 for each more in that space | 512 × 50 px, popover 574 × 476 | the same; an open popover covers the spaces beside it |
| **C · Lists in the sea** | 1 | 510 × 313 px | nothing on the drawn boards, but most of the sea round the island |

Today that line in Santiago would be about 3490 px wide, with 2437 px free between the panels.

**Common to all three:**
- The tags of Havana, Camagüey Province and Oriente move to the open sea above them. Below Havana, a tag covers La Habana's name and pieces even on an ordinary board, as it does today.
- A tag stands clear of the panels, the economic centers' boards and the other tags, and moves aside where it must.
- The pieces are drawn as they stand on the map, where each Cash holder is already its own piece: a plain Guerrilla is Underground, and one with a star is Active. "2nd" keeps the panel's count.
- A chosen item is inked, keyboard focus has the accepted double line, and a chosen item still gets its row, in words, in the decision panel.

## A · Strip of pieces

[![A · Strip of pieces](a-strip-of-pieces.png)](a-strip-of-pieces.png)

The space's name once, then a button for each item with its piece drawn. With more than three items, the Cash takes a second line.

- **For:** one click for each item, everything in view at once, and by far the smallest form that shows every item. It matches the pieces on the map and the planned moves of #816.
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

## Recommendation: A

A keeps what the tags do well today, one click on the map, and it is the only one that shows every item in a small space. The piece is quicker to find than its words, which is what the owner preferred in #816. B is the choice if a calm map matters more than the extra click, and C if words matter more than room. A's buttons could also take C's lines to the spaces, if the link between a strip and its space should be plainer.

**Not shown yet:** only the drawn boards were checked for clearances. The build checks every space with 2 Casinos and 4 Cash, as #825 asks, and moves a strip down or aside where two would meet.

## Sources and exports

- **Layout:** [`profit-tags.figcraft`](profit-tags.figcraft) holds the three 3840×2160 frames, with the `Atlas` colours of `art/atlas/atlas-action-choice.variables.json`. Each PNG is its frame at scale 1.
- **Graphics:** only accepted Atlas exports: `atlas-casino-open.png`, `atlas-top-cash.png`, `atlas-available-syndicate-guerrilla.png` and `atlas-active-star.png`. The focus line is drawn as a plain outline that stands for the accepted focus mark, and B's popover as a plain card that stands for the accepted plate.
- **Map:** crops of the development seat's captures at `901f49f2`, opening camera, on boards made for these drawings. They show the map and an edge of the decision panel. No card art is embedded.
- **Tool:** FigCraft CLI 0.20.0, rebuilt on 2026-12-11 from `storytold/figcraft@18a522e059` (reflog and timestamp evidence, not a recorded build).
