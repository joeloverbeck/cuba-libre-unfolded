# Results drawn with pieces

Three alternatives for [#820](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/820), and a merge, D. The DONE and ON COMMIT lines name their pieces in words today. They also settle [#822](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/822): a long list pushes the panel's button below the window.

Each alternative has two sheets at 3840×2160 with the same situations. The first shows an Assault on three factions, a Rally with Infiltrate and a Base that replaces two Guerrillas holding Cash, that Base's briefing, the Assault in its popover, and the less common lines. The second shows the longest lists.

| Alternative | 5 · Garrison of 30 | 6 · The longest list, with Cash and an agent | 7 · The Finish briefing of 6 | 3 · The Base's briefing |
|---|---|---|---|---|
| Now | 1268 | 1598 | 1198 | 609 |
| A · Pieces in the sentence | 995, on three pages | 1108, on five pages | 738 | 589 |
| B · By space | 977, on one page | 1108, on two pages | 798 | 509 |
| C · Large pieces first | 1090, on three pages | 1109, on six pages | 839 | 611 |
| **D · Pieces first** | 995, on three pages | 1108, on five pages | 738 | 569 |

Figures are where the panel or briefing ends, in reference px. The window ends at 1280 and the seat cards start at 1123.6. "Now" for 5 and 6 was printed by the game at `7dbf8456`. The other figures come from the drawings' own measuring, which gives the game's figures exactly for panels 1, 2, 5 and 6 when it is fed today's words.

## D · Pieces first (A + C), recommended

[![D · Pieces first](d-pieces-first.png)](d-pieces-first.png)
[![D · Pieces first, long lists](d-pieces-first-2.png)](d-pieces-first-2.png)

The pieces with their numbers, then the space in bold and a few words, in one column. It takes the order from C and the size from A.

- **For:** it is the form of a planned group (#816), so PLANNED, DONE and ON COMMIT read the same way, and a move looks the same before and after it is made. The pieces can be scanned down one column. An arrow between two pieces says what became what.
- **Against:** a line is no longer a sentence. An Assault that also closes Casinos takes two lines for one space. A long route with its action's name can take a second line.

## A · Pieces in the sentence

[![A · Pieces in the sentence](a-in-the-sentence.png)](a-in-the-sentence.png)
[![A · Pieces in the sentence, long lists](a-in-the-sentence-2.png)](a-in-the-sentence-2.png)

Today's sentences in today's order, with a piece where its name stood.

- **For:** nothing new to learn, and one line for each effect.
- **Against:** the pieces stand at a different place in every line, so the list has to be read and cannot be scanned. Only the moves share the form of PLANNED.

## B · By space

[![B · By space](b-by-space.png)](b-by-space.png)
[![B · By space, long lists](b-by-space-2.png)](b-by-space-2.png)

One line for each space, with + for placed, − for removed and → for turned or handed over.

- **For:** the shortest lists. 30 moves take 14 lines and need no page.
- **Against:** the signs have to be learnt. The order in which things were done is lost, so what just happened is not the last line. A space that receives from many others becomes a paragraph of names.

## C · Large pieces first

[![C · Large pieces first](c-large-pieces.png)](c-large-pieces.png)
[![C · Large pieces first, long lists](c-large-pieces-2.png)](c-large-pieces-2.png)

Each line starts with a small picture of the change, its pieces one by one.

- **For:** the clearest at a glance, and the closest to the table.
- **Against:** the lines are a third higher, so a long list takes the most pages and more lines wrap. A move looks different from its planned group, which is smaller and has a number.

## Common to all four

- **Whose pieces:** the colour and shape of the piece, as on the board. A star means Active.
- **Words stay** for Resources, standings, Support, Control, Terror and Sabotage markers, Eligibility and the counts of a supply.
- **Pages (A, C and D; B only in 6):** the form of PLANNED's, up to 15 lines, fewer when Cash or an agent's strip needs the room. They open on the newest lines, and the newest page is full. In A, C and D the briefing shows the newest 15, since the panel beside it has them all.
- **Agents read the same text as today.** Only the drawing changes.
- **Merged lines:** pieces that return to Available from one space together share a line. Today each kind has its own.

## Sources and exports

- **Layout:** [`drawn-results.figcraft`](drawn-results.figcraft) holds the eight 6144×3456 frames at the accepted panel's scale (reference ×2.7), with the `Atlas` colours of `art/atlas/atlas-action-choice.variables.json`. Each PNG is its frame exported at scale 0.625. Reopened from this folder and exported again, all eight PNGs were identical.
- **Graphics:** only accepted Atlas exports.
- **Words:** panels 1, 2, 5 and 6 and briefings 3 and 7 hold what the game wrote at `7dbf8456` on boards prepared for these drawings, reworded as each alternative says. The other lines come from 400 shuffled games. The popover leaves out one of its rule notes.
- **Tool:** FigCraft CLI 0.20.0, rebuilt on 2026-12-11 from `storytold/figcraft@18a522e059` (reflog and timestamp evidence, not a recorded build).
- **Private material:** no capture or card art is embedded.

## Selection

The owner chose **D · Pieces first** on 2026-12-28, for #820 and #822: "D, as you recommend, is best here in all respects".
