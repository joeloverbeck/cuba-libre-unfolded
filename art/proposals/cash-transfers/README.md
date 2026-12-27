# Cash transfers

Three alternatives for [#821](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/821), and a merge, D, drawn after the owner's first look at them. While Cash is on the map, the decision panel gives each possible transfer a row of its own, 56 reference px high. With 4 Cash in 4 spaces the commit button already stands below the window.

Every alternative shows the same seven situations, each at its fullest: one holder; four holders in 4 spaces, with a person and with an agent deciding; the fullest space, with 40 transfers; two Police with 1 and 2 Cash beside a holder with nobody there; a March of 3 groups; and the question at Finish.

| Alternative | One holder | 4 holders in 4 spaces | The same, an agent playing | The fullest space | Clicks before the commit |
|---|---|---|---|---|---|
| Now | 1017 | 1825 | 1879 | 3129 | 1 |
| **A · Pieces to click** | 940 | 1000 | 1055 | 1016 | 1 |
| B · Paged list | 940 | 1111, on two pages | 1111, on two pages | 1111, on four pages | 1, and up to 3 page turns |
| C · On the map | 940 | 940 | 940 | 940 | 2 |
| **D · Pieces to click, by owner** | 940 | 1017 | 1020 | 1017 | 1 |

Figures are where the panel ends, in reference px. The window ends at 1280 and the seat cards start at 1123.6. "Now" was measured on the game's own panel at `d10f7a81`, on boards made for these drawings. The others come from the drawings.

## A · Pieces to click

[![A · Pieces to click](a-pieces-to-click.png)](a-pieces-to-click.png)
[![A · Pieces to click, continued](a-pieces-to-click-2.png)](a-pieces-to-click-2.png)

One line for each piece that holds Cash: its space, the piece with its Cash, then every piece that could receive it, each a button. A click pins that transfer, and the panel's button commits it, as today.

- **For:** one click, everything in view, and no pages. There are only 4 Cash markers, so there are never more than four lines. The pieces are those of the planned moves (#816) and of Profit's trays (#825), and each Cash is drawn, so a Police with 1 and a Police with 2 look different.
- **Against:** the receiver is named in words only under the pointer or the keyboard focus, and in the briefing once pinned. A new player has to learn that a star means Active.
- **Room:** by calculation the tallest block is 183 px, for two Economic Centers with two holders each beside every kind of piece. The least room found in the panel is 184 px, with an agent playing.
- **#801's amount:** the Cash beside the piece that gives. A click on one would leave it behind.

## B · Paged list

[![B · Paged list](b-paged-list.png)](b-paged-list.png)
[![B · Paged list, continued](b-paged-list-2.png)](b-paged-list-2.png)

One line for each transfer, in the form of the planned groups: the piece with its Cash, the piece that receives it, then the space and the receiver in words.

- **For:** the plainest to read, since every line has its words. It is the PLANNED list's form, pages included.
- **Against:** 16 transfers already take two pages, and the fullest space four. The lines of one holder differ only in who receives. The lines are 18 px high, half an option row, and the panel ends just above the seat cards whenever there are pages.
- **#801's amount:** the Cash on the pinned line.

## C · On the map

[![C · On the map](c-on-the-map.png)](c-on-the-map.png)
[![C · On the map, continued](c-on-the-map-2.png)](c-on-the-map-2.png)

A tray by each space with Cash, in the form of Profit's trays. A click on the piece that gives opens the pieces that could receive it.

- **For:** the panel does not grow at all, and the choice is made beside the pieces themselves.
- **Against:** a second click, and the eye goes from the map to the panel to commit. The trays stand on the map through every decision while Cash is there, also while a March or a Profit is being chosen on the same map. The question at Finish has its answers in two places. An open tray can cover part of its space.
- **#801's amount:** the Cash on the piece that gives, in the tray.

## D · Pieces to click, by owner

[![D · Pieces to click, by owner](d-by-owner.png)](d-by-owner.png)
[![D · Pieces to click, by owner, continued](d-by-owner-2.png)](d-by-owner-2.png)

The owner preferred A, found B's words a repetition of the pieces and C's trays a clutter on the map, and asked whether the rules let a player transfer Cash from pieces that are not theirs. They do not: only the owner of the Cash may transfer it, to a piece of any faction (R 4.5.2). A's drawings showed one person playing all four factions and did not say so. D is A with that repaired:

- **Whose Cash:** a heading names the faction that decides, and a second one stands over the Cash of the other factions the person plays. A person who plays one faction sees only that faction's Cash.
- **An agent's Cash is not listed.** Today it is, without plates, while that agent's faction decides. Its seat still offers those transfers to the agent.
- **From B, the words once:** the commit says "Transfer 2 Cash to Directorio Guerrilla" in place of "Transfer the Cash". The words under the pointer stay.
- **Receivers by faction:** a wider gap between factions, and a receiver's own Cash stands partly behind it, so it cannot be taken for Cash that is being given.
- **Like pieces:** a line that stands for several says "1 of 2".
- **Against:** the second heading costs 19 px, and a receiver's own Cash is partly covered.
- **Room:** by calculation the tallest block is 178.5 px of the 184 found with an agent deciding, and 227.4 px of the 238 found with a person deciding.
- **#801's amount:** as in A.

Nothing was taken from C. Lighting the space on the map while its line is pointed at was considered, but the map's red rule already means that a click there chooses the space.

## Common to all of them

- Transfers with the same result are offered once ([#824](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/824)). Two Police with 1 Cash each therefore have one line.
- The option rows, the heading, the commit and the agent's strip keep their accepted sizes and places. The transfers stand below the rows, so no row moves when Cash appears.
- In A, B and C an agent's own transfers are shown without plates, since only its seat can choose them.

## Selection

The owner chose **D · Pieces to click, by owner** on 2026-12-27 ([#821](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/821)), as recommended. A, B and C are not built.

## Recommendation: D

D keeps what makes A the strongest: every transfer in view, one click, and lines that follow the 4 Cash markers and not the number of transfers. It adds what A left out, whose Cash each line is. A stays the choice if the second heading is not worth its height.

## Sources and exports

- **Layout:** [`cash-transfers.figcraft`](cash-transfers.figcraft) holds the eight frames, with the `Atlas` colours of `art/atlas/atlas-action-choice.variables.json`. A's, B's and D's are 6144×3456 at the accepted panel's scale (reference ×2.7), exported at scale 0.625. C's are 3840×2160 and 3840×1460, exported at scale 1. Open a PNG at its original size to judge the type.
- **Graphics:** only accepted Atlas exports: the faction emblems, the Available Forces pieces, the Active star, the Cash marker, the refusal pill and the strip's thinking mark. The focus line is a plain outline that stands for the accepted focus mark, and the briefing a plain plate that stands for the accepted tag.
- **Map:** crops of the development seat's captures at `901f49f2`, first used for [#825](../profit-tags/README.md). They show the map alone, and **the pieces on it are not those in the trays**.
- **Words:** the panels' own at `d10f7a81`, except the transfers' headings, D's commit, C's lines and the short reason for a holder with nobody there. The March is #816's drawn example.
- **Tool:** FigCraft CLI 0.20.0, rebuilt on 2026-12-11 from `storytold/figcraft@18a522e059` (reflog and timestamp evidence, not a recorded build).
- **Private material:** no card art is embedded.
