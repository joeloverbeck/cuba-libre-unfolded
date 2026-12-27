# Long March, Garrison and Sweep plans

Five alternatives for [#816](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/816): A, B and C first, then D and E, which merge them after the owner's comments. While a March, Garrison or Sweep is planned, the decision panel gives each planned group a **Remove plan** row of 36 or 56 reference px. With enough groups the commit button stands below the window: a Garrison of 30 groups puts it at 2115 of 1280 px.

Each sheet is the owner's 16:9 display at 3840×2160 (open the PNG at its original size to judge the type). Its panels stand at their real height, so the sheet's foot is the window's foot. The band near the foot is where the seat cards and Save · quit stand, from 1123.6 px: a panel that reaches it covers them.

| Alternative | A plan of 3 | March of 15, the most | Garrison of 30, the most | The same, an agent playing |
|---|---|---|---|---|
| A · Planned list | 940 | 998 | 1067, on two pages | 1122, on two pages |
| B · By destination | 940 | 1044 | 1104 drawn, 1228 worst found | 1112 drawn, 1237 worst found |
| C · Plan slip | 940 | 940 | 940 | 940 |
| **D · Moves as pieces** | 940 | 998 | 1067, on two pages | 1122 by calculation, on two pages |
| E · Arrivals as pieces | 940 | 998 | 1067, on two pages | 1122 by calculation, on two pages |

Figures are where the panel ends, in reference px. They come from the drawings and the accepted panel's sizes, not from the running game. "Worst found" is the tallest of several thousand random plans with all 30 cubes and 4 Cash moving, so it is not a proven limit.

## The merges, D and E

The owner's comments of 2026-12-27 on the first three: A's pages are a good idea in general; B's pieces are far more legible at a glance, and more attractive; C is probably a bad idea, since information always stands above the buttons and C turns a button into "show information".

So both merges keep the plan above the buttons, show pieces, and turn pages. Pages also remove B's two faults, since its small type and its reach over the seat cards both came from fitting 30 groups at once. The merges differ in what a line starts from.

[![D · Moves as pieces](d-moves-as-pieces.png)](d-moves-as-pieces.png)
[![E · Arrivals as pieces](e-arrivals-as-pieces.png)](e-arrivals-as-pieces.png)

- **D · Moves as pieces.** One line for each group: its pieces, then origin → **destination**. Groups bound for one space stand together.
  - For: the pieces form one column at the left, so the plan reads at a glance. Every line is complete by itself, on any page. It is the shortest line of all five, so a March or Sweep never needs a second one.
  - Against: a destination's name repeats on each of its lines, and the cost of each space is not shown. A Garrison between the west and east Economic Centers with Troops, Police and Cash together would take a second line.
- **E · Arrivals as pieces.** Each destination once, then a line for each group arriving, and for a March what the space costs.
  - For: what each space receives and costs is clearest here.
  - Against: a space's groups can be split by a page, which must then repeat its name. The pieces stand mid-line. The long Economic Center names overflow the line in some Marches and Sweeps. DONE lists moves in order, so the two lists could not share a form.

**Recommendation: D.** It takes what the owner liked in A and B, and its lines are the plainest to read and to click. E is the choice if what each space receives and costs matters more than the moves themselves.

**A further step, outside #816:** panel 4 of D also draws DONE's moves as pieces, so a move looks the same before and after it is made. The ticket leaves DONE alone, and its items are plain sentences today, so this would be a ticket of its own.

## The first three, A to C

[![A · Planned list](a-planned-list.png)](a-planned-list.png)
[![B · By destination](b-by-destination.png)](b-by-destination.png)
[![C · Plan slip](c-plan-slip.png)](c-plan-slip.png)

- **A · Planned list.** A third result list beside DONE and ON COMMIT, with one line for each group in the order planned. The dashed rule is ON COMMIT's, since nothing has moved yet.
  - For: the panel stays one design. A planned line keeps its words when it becomes a DONE line. An ordinary plan is short and reads as a sentence.
  - Against: the list holds as many lines as fit above the seat cards, so a Garrison of more than 15 groups turns a page. A few of the longest names with several kinds of piece take a second line.
- **B · By destination.** One line for each destination, as the rules price a March, with each group going there on a small plate that shows its pieces: a star on an Active Guerrilla, a bundle for Cash.
  - For: what arrives in each space reads at once, the whole plan is always in view, and it is closest to the pieces on the board.
  - Against: the smallest type of the three (11.5 reference px, against 13.5 in A and C) and the smallest targets. A long Garrison can cover part of the seat cards. The same moves are then listed in words under DONE.
- **C · Plan slip.** The panel keeps one row, "Planned moves · 30 groups to 6 spaces". Pinning it opens the plan on a slip beside the panel, where briefings open.
  - For: the panel never grows, and the slip has room for every group in words with each destination's cost.
  - Against: checking even a plan of 2 or 3 groups takes a click. The open slip hides the east of the map while the player plans on it, and gives way to a briefing when another option is hovered.

**Common to all five:**
- A click on a group pins it and the button reads "Remove plan", as today. The keyboard reaches each group in the same order.
- The other option rows, the heading, the commit and the agent's strip keep their accepted sizes.
- The Cash in the March of 15 shows the room that #802 and #803 need. This build does not move Cash yet.

**First recommendation, now replaced by D: A.** Nearly every plan has a few groups, and there A is the plainest and matches what DONE says a moment later. Its one compromise, a second page, touches only a Garrison of more than 15 groups. B is the stronger choice if seeing a long Garrison whole matters more than type size.

## Sources and exports

- **Layout:** [`long-plans.figcraft`](long-plans.figcraft) holds the five 6144×3456 frames at the accepted panel's scale (reference ×2.7), with the `Atlas` colours of `art/atlas/atlas-action-choice.variables.json`. Each PNG is its frame exported at scale 0.625.
- **Graphics:** only accepted Atlas exports: the faction emblems, the Available Forces pieces, the active star, the Cash marker, the Resources and DONE marks, and the strip's mark. The remove mark is a Lato "×". C's slip is drawn as a plain plate that stands for the accepted tag plate.
- **Words:** the panel's own at `28a8b86c`, except the plans' new headings, C's row and slip, and "1 Police", which the panel writes "1 Police cube" today.
  Panel 4 of D and E is an invented position, with its words and rows read from the code and not printed by the game.
- **Tool:** FigCraft CLI 0.20.0, rebuilt on 2026-12-11 from `storytold/figcraft@18a522e059` (reflog and timestamp evidence, not a recorded build). That checkout has since moved to `b6e1566aa`.
- **Private material:** no capture or card art is embedded.

## Selection

Not selected yet. The owner leans to A's pages with B's pieces and away from C (2026-12-27). The choice will be recorded on #816.
