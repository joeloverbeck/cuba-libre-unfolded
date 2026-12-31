# Enemy pieces to remove

Three alternatives for [#846](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/846), two merges, D and E, drawn after the owner's first look, and a trial, F. Attack, Ambush and Assassinate give each enemy piece that differs a row of its own, 36 reference px apart, and since [#804](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/804) a piece with Cash has its own row too. In the fullest space the panel then runs past the seat cards.

Every alternative shows the same eight situations:

1. an ordinary space: one owner, two kinds, no Cash;
2. the fullest space with 4 pieces holding Cash there, a person deciding;
3. the same, an agent deciding;
4. 1 piece holding Cash there and 3 elsewhere, a person deciding;
5. the same, an agent deciding;
6. Attack's second piece, after a Government Troop: one piece pinned, and the keyboard focus on a Base that may not be taken yet;
7. Assassinate, which may take a piece with Cash: two Police with 1 and with 2, one of them pinned, and the focus on another holder;
8. little room: the tallest Cash lines, an earlier space under DONE, an agent deciding.

| Alternative | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | Clicks before the commit |
|---|---|---|---|---|---|---|---|---|---|
| Now | 940 | 1235 | 1289 | 1109 | 1181 | 1095 | 1077 | 1175 | 1 |
| A · One line for each owner | 940 | 940 | 940 | 940 | 940 | 940 | 940 | 1023 | 1 |
| B · Pages of rows | 940 | 1102 | 1120 | 1109 | 1120 | 1088 | 1077 | 1096 | 1, and up to 1 page turn |
| C · A column for each owner | 940 | 940 | 955 | 940 | 955 | 940 | 940 | 1039 | 1 |
| D · One line for each owner, with locks | 940 | 940 | 971 | 940 | 971 | 940 | 940 | 1039 | 1 |
| **E · What can be removed, and what cannot** | 940 | 979 | 1034 | 979 | 1034 | 940 | 940 | 1091 | 1 |

Figures are where the panel ends, in reference px. The seat cards start at 1123.6 and the window ends at 1280. "Now" is the game's own panel at `b4e1f8f0`, on boards made for these drawings. The others come from the drawings.

The drawings' generator was also run over 12 ways to spread the 4 Cash markers, for Directorio's first and second piece, with and without an earlier space, for a person and an agent. The lowest A ends is 1041 and the lowest C ends is 1057, both for a second piece in situation 8, which adds one line to DONE. By calculation B would end there at 1115. For D and E it was run over nine spreads: the lowest D ends is 1075 and the lowest E ends is 1103, both with three holders there, one elsewhere and an agent deciding.

## A · One line for each owner

[![A · One line for each owner](a-line-for-each-owner.png)](a-line-for-each-owner.png)
[![A · One line for each owner, continued](a-line-for-each-owner-2.png)](a-line-for-each-owner-2.png)

The owner's emblem and name, then each piece that differs as a button, with its Cash beside it. A piece that may not be taken has no plate. It stands after the others, with the reason once for all that share it.

- **For:** the smallest, and everything is in view. It is the form the owner chose for the Cash transfers ([D · Pieces to click, by owner](../cash-transfers/README.md)), so both lists in the panel read alike.
- **Against:** the kind and face are drawn and not written. The words come under the pointer or the focus, and on the commit. A new player has to learn that a star means Active. The buttons are the smallest of the three.
- **Room:** never more than three lines, one for each other faction, with one exception. A Government line with three different holders would be too wide and would continue on a second line, 32 px more. It still ends at 940. That case is calculated and not drawn.

## B · Pages of rows

[![B · Pages of rows](b-pages-of-rows.png)](b-pages-of-rows.png)
[![B · Pages of rows, continued](b-pages-of-rows-2.png)](b-pages-of-rows-2.png)

Today's rows, with the piece drawn beside its name and the reason on its pill. A long list turns pages, as DONE and PLANNED do.

- **For:** the plainest to read, the largest buttons, and the nearest to today.
- **Against:** the words repeat what the piece shows. The fullest space takes two pages, so some pieces are out of sight. How many rows a page holds changes with the Cash lines below: 4 in situation 8, all 11 in situation 7. The panel often ends just above the seat cards, so anything added later costs rows.

## C · A column for each owner

[![C · A column for each owner](c-column-for-each-owner.png)](c-column-for-each-owner.png)
[![C · A column for each owner, continued](c-column-for-each-owner-2.png)](c-column-for-each-owner-2.png)

A table with a column for each owner and a button for each kind and face, named in words. A Cash marker at the right of a name is a second button: the piece of that kind that holds it.

- **For:** every piece has its name, everything is in view, and the reason stands under the name it belongs to. It is nearly as small as A.
- **Against:** the type under the names is small. A piece with Cash is only a marker beside its kind, so "Police" and "the Police with 2" are two buttons on one name, which has to be learned. The words repeat what the piece shows.
- **Origin:** the ticket suggested one row for each kind with a button for each holder. That does not fit in the fullest space even with shorter rows, so the kinds stand in columns.

## D · One line for each owner, with locks

[![D · One line for each owner, with locks](d-lines-with-locks.png)](d-lines-with-locks.png)
[![D · One line for each owner, with locks, continued](d-lines-with-locks-2.png)](d-lines-with-locks-2.png)

A merge, drawn after the owner's first look. The owner found A's "Cash blocks it" unclear about what it blocks and wanted a more immediate sign of it. They found B's rows borrowed from the choice of an Operation, and too tall. They found C's columns at odds with everything else in the panel, which reads in rows, and could not tell at a glance which piece a Cash marker belonged to.

D is A with every piece that must stay on a shaded tile with a lock, its Cash joined to it. What the locks mean stands once below the lines.

- **For:** all of an owner's pieces are on one line. The lock is the one that marks a protected piece on the map. It is the smaller of the two merges.
- **Against:** every lock looks the same, so the reader has to match it to the right line of the key. After a first piece is taken nearly every tile has a lock, and the few buttons are harder to find.

## E · What can be removed, and what cannot

[![E · What can be removed, and what cannot](e-can-and-cannot.png)](e-can-and-cannot.png)
[![E · What can be removed, and what cannot, continued](e-can-and-cannot-2.png)](e-can-and-cannot-2.png)

The second merge. Above stand the pieces that can be removed now, a line for each owner. Below, on a shaded band, stand those that cannot, a line for each reason: "Holding Cash", "Government first", "Other pieces first".

- **For:** where a piece stands says whether it can be taken, before anything is read. Each reason is said once, as the name of its line, so there is no key. Every line reads the same way, a name and then its pieces. After a first piece is taken the upper group shrinks to the one owner that is left.
- **Against:** an owner's pieces can stand in two places, and below the band's heading only their colour says whose they are. It is the taller merge, by up to 62 px in these drawings.

## F, a trial for the room at the right

[![E beside F, a trial](f-trial.png)](f-trial.png)
[![E beside F, a trial, continued](f-trial-2.png)](f-trial-2.png)

The owner found E better than D, because in D the pieces that can and cannot be removed share a row. They asked whether the room at the right of E's upper lines is a fault, and suspected that Cash would fill it. It does: the widest line there can be, a Government with three different holders and a Base, reaches about four fifths of the way across. A line of only two pieces leaves most of it empty.

F uses that room for "Remove nothing here", which answers the same question as the pieces. It is **not recommended**:

- The room beside the pieces stays empty all the same, since the button has to stand above the widest line.
- It saves only 23 px, and E already fits.
- A lone button in the corner reads like one that closes the panel. While an agent decides it has no plate, and its words float there.
- The other modes, Bribe, Muscle, Profit and Kidnap among them, keep their way out as an option of its own, so these three lists would be the exception.

Four other uses were weighed and not drawn. The locked pieces at the right would bring back D's fault. Two owners on one line would bring back C's, and the lines would jump when Cash appears. Names in words would repeat the pieces. A count beside each piece could be read as how many the click removes.

## Once Attack takes Cash

[![D and E, once an Attack can take a piece with its Cash](d-and-e-once-cash-is-taken.png)](d-and-e-once-cash-is-taken.png)

That Cash blocks a removal is no rule of the game. This build does not play it yet, and the next ticket, [#805](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/805), ends it. Then "Holding Cash" and its lock go, and those pieces become buttons beside the others. What stays locked is what the rules protect. The sheet shows how both merges would look. #805 still decides how its own choices are offered.

## Common to all of them

- What may be taken does not change. Attack still refuses pieces with Cash, and Assassinate still takes them.
- Pieces alike in owner, kind, face and Cash share one button, as Attack's share one row today.
- A piece that may not be taken can still be pointed at and focused, and then gives its reason.
- "Remove nothing here", the other rows, the Cash transfers, the commit and the agent's strip keep their accepted form.
- While an agent decides nothing in the list has a plate, as today, since only its seat can choose.

A tray on the map was left out: the owner found trays there a clutter ([#821](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/821)).

## Selection

The owner chose **E · What can be removed, and what cannot** on 2026-12-31, for #846: "Proceed with E as drawn." A to D and F are not built.

## Recommendation: E

E answers the first question a player has, what can I take, by where the pieces stand, and it needs no key. It keeps A's pieces to click, B's reason beside what it is about, and C's sorting under a heading, turned into rows. Its extra height fits. D is the choice if an owner's pieces should never be split.

## Sources and exports

- **Layout:** [`enemy-pieces.figcraft`](enemy-pieces.figcraft) holds the eleven frames of A to E, and [`f-trial.figcraft`](f-trial.figcraft) the two of F, 6144×3456 each, at the accepted panel's scale (reference ×2.7), with the `Atlas` colours of `art/atlas/atlas-action-choice.variables.json`. The PNGs are exported at scale 0.625. Open one at its original size to judge the type.
- **Graphics:** only accepted Atlas exports. The lock is cut from `atlas-piece-protected.png`, and a build would export it from its VectorCraft source. The focus line is a plain outline that stands for the accepted focus mark, and the dark words a plain plate that stands for the accepted tag.
- **Words:** the panel's own at `b4e1f8f0`, except the short reasons and the names in the lists.
- **Tool:** FigCraft CLI 0.21.0, built on 2026-12-28 from `storytold/figcraft@97a4ddda3` (reflog and timestamp evidence, not a recorded build).
- **Private material:** no card art is embedded.
