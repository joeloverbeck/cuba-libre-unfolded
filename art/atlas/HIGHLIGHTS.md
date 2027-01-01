# Map highlights and the space popover

The owner selected **HF-A, Survey ink** in #58's combined design round ([#68 selection](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/58#issuecomment-6940684089)). The proposal, its rationale and the unselected alternatives remain in [`../proposals/issue-66/`](../proposals/issue-66/README.md). #72 ships the space states and the space popover; #73 adds removal mode's piece markers and piece popover from the same proposal.

## Space states

While a decision offers choices that act on a space, `cuba_libre_unfolded::targets::space_targets` reads every space's state from the rules authority's own choices. Each such choice states the space it acts on and whether it changes anything there (`Choice.site`), so the states need no rule per Operation: 26July's Terror (#72) and Government's Assault (#169) use the same reading.
- **Selectable:** a supported choice there changes something now. The graphic is a 5-unit `action/primary` rule just inside the border, with a hairline ink rule inside it.
- **Blocked with a remedy:** no such choice is supported, but one names an in-task remedy. The graphic is the same red rule, dashed.
- **No effect (#169):** the space's only choices change nothing on the map, as Assault's plan that removes nothing. The space stays choosable (R 3.2.4), and it is shown as quietly as a space no choice acts on: its graphic is the not-involved veil. No graphic of its own was drawn.
- **Unpayable (#180):** a choice there would change something, and only its cost stops it: nothing in this task can pay and no remedy is named. The space stays choosable, to read why, and it is drawn as a no-effect space is, with the not-involved veil: the dashed rule would promise a remedy. No graphic of its own was drawn.
- **Not involved:** no choice acts there, or none could for another reason than its cost. That includes a resolved Terror, a Terror with no Underground Guerrilla, and a space already paid in this Assault (R 3.1). The graphic is a 62% `desk` veil, and a click opens nothing.

During Assault a space is selectable where a plan would remove or close a piece and Government can pay, blocked where one would and Government cannot pay, but the other factions could give it enough (a Resource transfer is the remedy), unpayable where one would but Government cannot pay and cannot be given enough, and no effect where no plan would. Tab reaches the selectable, blocked, no-effect and unpayable spaces, in that order, and passes the not-involved ones ([seat reference](../../docs/agents/seat.md#keys)).

Outside these states (the action choice, either ending, an opened Kidnap, a Resource transfer under way and removal mode), no space is a target and a region click opens no space popover. Removal mode has its own states, below.

| Runtime export | Source artboard | State | Space | Atlas rectangle (x, y, w, h) | Height |
|---|---|---|---|---|---:|
| `atlas-highlight-selectable-pinar-del-rio.png` | `A-sel-pinar-del-rio` | selectable | Pinar del Río | 50, 376, 232, 198 | 0.142 |
| `atlas-highlight-blocked-pinar-del-rio.png` | `A-blk-pinar-del-rio` | blocked | Pinar del Río | 50, 376, 232, 198 | 0.142 |
| `atlas-highlight-veil-pinar-del-rio.png` | `A-dim-pinar-del-rio` | not involved | Pinar del Río | 50, 376, 232, 198 | 0.142 |
| `atlas-highlight-selectable-la-habana.png` | `A-sel-la-habana` | selectable | La Habana | 214, 327, 230, 137 | 0.142 |
| `atlas-highlight-blocked-la-habana.png` | `A-blk-la-habana` | blocked | La Habana | 214, 327, 230, 137 | 0.142 |
| `atlas-highlight-veil-la-habana.png` | `A-dim-la-habana` | not involved | La Habana | 214, 327, 230, 137 | 0.142 |
| `atlas-highlight-selectable-matanzas.png` | `A-sel-matanzas` | selectable | Matanzas | 334, 317, 260, 215 | 0.142 |
| `atlas-highlight-blocked-matanzas.png` | `A-blk-matanzas` | blocked | Matanzas | 334, 317, 260, 215 | 0.142 |
| `atlas-highlight-veil-matanzas.png` | `A-dim-matanzas` | not involved | Matanzas | 334, 317, 260, 215 | 0.142 |
| `atlas-highlight-selectable-las-villas.png` | `A-sel-las-villas` | selectable | Las Villas | 506, 334, 280, 264 | 0.142 |
| `atlas-highlight-blocked-las-villas.png` | `A-blk-las-villas` | blocked | Las Villas | 506, 334, 280, 264 | 0.142 |
| `atlas-highlight-veil-las-villas.png` | `A-dim-las-villas` | not involved | Las Villas | 506, 334, 280, 264 | 0.142 |
| `atlas-highlight-selectable-camaguey-province.png` | `A-sel-camaguey-province` | selectable | Camagüey Province | 714, 423, 304, 289 | 0.142 |
| `atlas-highlight-blocked-camaguey-province.png` | `A-blk-camaguey-province` | blocked | Camagüey Province | 714, 423, 304, 289 | 0.142 |
| `atlas-highlight-veil-camaguey-province.png` | `A-dim-camaguey-province` | not involved | Camagüey Province | 714, 423, 304, 289 | 0.142 |
| `atlas-highlight-selectable-oriente.png` | `A-sel-oriente` | selectable | Oriente | 880, 550, 370, 186 | 0.142 |
| `atlas-highlight-blocked-oriente.png` | `A-blk-oriente` | blocked | Oriente | 880, 550, 370, 186 | 0.142 |
| `atlas-highlight-veil-oriente.png` | `A-dim-oriente` | not involved | Oriente | 880, 550, 370, 186 | 0.142 |
| `atlas-highlight-selectable-sierra-maestra.png` | `A-sel-sierra` | selectable | Sierra Maestra | 914, 648, 416, 194 | 0.142 |
| `atlas-highlight-blocked-sierra-maestra.png` | `A-blk-sierra` | blocked | Sierra Maestra | 914, 648, 416, 194 | 0.142 |
| `atlas-highlight-veil-sierra-maestra.png` | `A-dim-sierra` | not involved | Sierra Maestra | 914, 648, 416, 194 | 0.142 |
| `atlas-highlight-selectable-havana.png` | `A-sel-havana` | selectable | Havana | 220, 150, 230, 230 | 0.242 |
| `atlas-highlight-blocked-havana.png` | `A-blk-havana` | blocked | Havana | 220, 150, 230, 230 | 0.242 |
| `atlas-highlight-veil-havana.png` | `A-dim-havana` | not involved | Havana | 220, 150, 230, 230 | 0.242 |
| `atlas-highlight-selectable-camaguey-city.png` | `A-sel-camaguey-city` | selectable | Camagüey City | 695, 590, 220, 220 | 0.242 |
| `atlas-highlight-blocked-camaguey-city.png` | `A-blk-camaguey-city` | blocked | Camagüey City | 695, 590, 220, 220 | 0.242 |
| `atlas-highlight-veil-camaguey-city.png` | `A-dim-camaguey-city` | not involved | Camagüey City | 695, 590, 220, 220 | 0.242 |
| `atlas-highlight-selectable-santiago.png` | `A-sel-santiago` | selectable | Santiago | 1060, 715, 240, 240 | 0.242 |
| `atlas-highlight-blocked-santiago.png` | `A-blk-santiago` | blocked | Santiago | 1060, 715, 240, 240 | 0.242 |
| `atlas-highlight-veil-santiago.png` | `A-dim-santiago` | not involved | Santiago | 1060, 715, 240, 240 | 0.242 |
| `atlas-highlight-selectable-ec-pinar-la-habana.png` | `A-sel-ec-pinar-la-habana` | selectable | Pinar–La Habana economic center | 194, 355, 96, 96 | 0.282 |
| `atlas-highlight-blocked-ec-pinar-la-habana.png` | `A-blk-ec-pinar-la-habana` | blocked | Pinar–La Habana economic center | 194, 355, 96, 96 | 0.282 |
| `atlas-highlight-veil-ec-pinar-la-habana.png` | `A-dim-ec-pinar-la-habana` | not involved | Pinar–La Habana economic center | 194, 355, 96, 96 | 0.282 |
| `atlas-highlight-selectable-ec-las-villas-camaguey.png` | `A-sel-ec-las-villas-camaguey` | selectable | Las Villas–Camagüey economic center | 702, 487, 96, 96 | 0.282 |
| `atlas-highlight-blocked-ec-las-villas-camaguey.png` | `A-blk-ec-las-villas-camaguey` | blocked | Las Villas–Camagüey economic center | 702, 487, 96, 96 | 0.282 |
| `atlas-highlight-veil-ec-las-villas-camaguey.png` | `A-dim-ec-las-villas-camaguey` | not involved | Las Villas–Camagüey economic center | 702, 487, 96, 96 | 0.282 |
| `atlas-highlight-selectable-ec-oriente-sierra.png` | `A-sel-ec-oriente-sierra` | selectable | Oriente–Sierra economic center | 1122, 652, 96, 96 | 0.282 |
| `atlas-highlight-blocked-ec-oriente-sierra.png` | `A-blk-ec-oriente-sierra` | blocked | Oriente–Sierra economic center | 1122, 652, 96, 96 | 0.282 |
| `atlas-highlight-veil-ec-oriente-sierra.png` | `A-dim-ec-oriente-sierra` | not involved | Oriente–Sierra economic center | 1122, 652, 96, 96 | 0.282 |

- **Source:** [`../proposals/issue-66/map-highlights.vectorcraft`](../proposals/issue-66/map-highlights.vectorcraft), the HF-A artboards named above, exported as PNG at 4 px per map unit.
  - The proposal (VectorCraft CLI 0.24.1) made the Santiago and Oriente rules and `A-dim-sierra`. Each of those exports is the proposal's `graphics/map-{artboard}.png`, byte for byte.
  - #73 added `A-dim-santiago` and `A-dim-oriente` the way the proposal made the other veils: a copy of the region's atlas profile (objects 47 and 43 on the "Masters" layer), filled `desk` (#EEE9DC) at 62% with no stroke, moved clear of the other artboards. Re-exporting `A-dim-sierra` the same way reproduced the committed `map-A-dim-sierra.png` byte for byte.
  - #167 added the other 32 artboards with VectorCraft 0.24.1 built from `storytold/vectorcraft@88f5ece1`, each from its space's profile on the "Masters" layer, the way the proposal's Santiago and Oriente graphics are built (re-running the steps on Oriente reproduced their outlines exactly):
    - **Rule** (`A sel {space}: red rule`): Offset Path −5 with round joins, no fill, a 5-unit `action/primary` (#A03531) stroke with round joins. **Ink rule** (`A sel {space}: ink rule`): Offset Path −5.5 of the rule, round joins, a 1.5-unit `ink` (#203238) stroke.
    - **Dashed rule** (`A blk {space}: dashed rule`): a copy of the rule with a 4-unit #A03531 stroke, round caps and joins, dashes 12/8.
    - **Veil** (`A dim {space}: desk veil`): a copy of the profile, as #73's.
    - Each space's copies are moved by (1500 × its column, 5000) for the rule, 6200 for the dashed rule and 7400 for the veil, clear of every other artboard and of the masters. Its artboards are its profile's bounds plus 20 units on each side, moved by the same offsets, so its three graphics share one rectangle.
  - The current build renders stroke edges a little differently from the proposal's: re-exporting `A-sel-santiago` changes 3,660 pixels, all along the rules' anti-aliased edges. The proposal's ten exports therefore stay as committed rather than re-exported. The veils reproduce exactly.
  - The proposal's grouped veils (`A-dim-provinces`, `A-dim-cities`, `A-dim-ecs`) remain in the source and in `graphics/` as part of the proposal; #167 removed their runtime exports.
- **Presentation manifest:** [`highlights.json`](highlights.json) gives each export's state, its one space, its atlas rectangle and its height. A graphic shows while its space is in its state. Each space's height is the height its veil had before #167: 0.142 on a Province, 0.242 on a City and 0.282 on an economic center. The runtime places it as a flat unlit plane on the region tops: `map_at(x, y, height)` with the atlas source's own conversion, 0.002 above the region top and 0.002 below the region labels, as the proposal's Blender pass placed it. It is sorted behind the labels, so region names and population badges stay over every highlight; pieces, count labels, tags and Terror bells draw over it, and it never intercepts picks.
- **Admission:** [`highlights.sha256`](highlights.sha256) binds the 39 rules, dashed rules and veils, the two piece markers, the four popover marks and the manifest. A missing or changed file refuses at launch. For saves, see [launch admission](README.md#launch-admission).
- **Tests:** `tests/integration/highlights.rs` checks the 39 hashes, the byte identity of the seven pre-#167 graphics with their admitted bytes and proposal exports, each export's size against its rectangle, one graphic per space and state at its space's height, and that a missing or changed graphic refuses launch; `tests/integration/map_targets.rs` checks the states against the rules.

Santiago and Oriente become not involved when a target has nothing left in this task (a resolved Terror with no Kidnap left, or a removal that leaves no Underground Guerrilla). #72 shipped no veil for them; #73 exported `A-dim-santiago` and `A-dim-oriente`, so they now dim like every other space. Until #167 three veils covered groups of spaces (the five western Provinces, Havana with Camagüey City, and the three economic centers) and showed only while every space of the group was not involved; now each space dims on its own.

## Removal mode (#73)

"Remove own pieces" opens removal mode. `cuba_libre_unfolded::targets::removal_targets` reads each of the executing faction's groups from the authority's removal choices. Government uses the same markers and piece popover for its Troop and Police stacks during Assault.
- **Removable:** at least one of the group may be removed now. Marker: `atlas-piece-removable.png`, four registration corners that press inward twice and rest. The owner selected B on 2026-11-28.
- **Protected:** none may, because Terror still needs the last Underground Guerrilla there: it is owed there, or has resolved no space yet (local policy). Marker: `atlas-piece-protected.png`, the double ink ring and lock tab, artboard `A-piece-protected`.
- **Dimmed:** a space holding none of the executing faction's pieces shows its `not involved` veil.

No space rule shows in removal mode. A flat unlit plane places each mark below its piece and quantity disc, 0.003 world units above the region surface. It ignores picking. The protected ring keeps its original footprint. Removable marks use a 72-unit square before piece scale, widened to 86 for Bases and Casinos. Transparent padding is part of each frame.

The selected vector source is `registration-corners.vectorcraft`. Open `registration-corners.ecproj` beside its footage `registration-corners.png` for the approved motion. The runtime texture is its 48 transparent frames in row order, eight columns by six, 192 px per cell. All removable groups share a three-second loop at 16 frames per second, beginning when removal opens; the artwork remains visible at rest.

### Registration corners selection and export

The owner chose B, Registration corners, from the animated Survey dial, Registration corners and Radio call studies. Publication covered the selected production sources and runtime sheet in [#278](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/278). The comparison page and clips under `art/proposals/removable-pieces/` are local studies with no recorded publication approval.

The source files identify VectorCraft and EffectCraft 0.24.1. CLI installation paths, checkout reflogs and installed binary timestamps point to `storytold/vectorcraft@97da102592` and `storytold/effectcraft@a0e83083`. Those revisions are inferred. [Provenance evidence](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/278#issuecomment-7236168095).

From the checkout root, render frames 0 through 47 with the following command, substituting the frame number and output path. Keep the 128×128 VectorCraft footage beside the project. Place each complete 192×192 RGBA frame in the output sheet at pixel coordinates `(192 × (frame % 8), 192 × floor(frame / 8))`. The 1536×1152 sheet is `atlas-piece-removable.png`. The scale keys are 104% at frame 0, 86% at 7, 101% at 12, 95% at 17 and 104% at 24. The corners hold through frame 47. All 48 cell pixel buffers matched the shipped sheet in the manual reproduction check recorded on PR #278.

```sh
effectcraft-cli render-frame --project art/atlas/registration-corners.ecproj --comp register --frame 7 --transparent --out /tmp/frame-7.png
```

## The piece popover (#73)

In removal mode, clicking one of the executing faction's removable pieces opens its popover (#58 story 49). Clicking it again, Cancel, a region or any decision closes it. A protected piece shows A-P6's tag on hover (story 48), and a click on it opens nothing. Until #58's final review a hover also opened a removable piece's popover, unpinned. Removal mode stays open after each removal until the panel's Done.

The frames are A-P5 (a stack, with the quantity stepper), A-P7 (one piece) and A-P6 (the protected tag) on the same FigCraft page. `src/tabletop/popover.rs` implements their values in reference pixels:
- **Card and header:** as the space popover. A-P6 is 300 wide with an `ink` top rule; it informs and nothing on it acts.
- **Body:** padding 8/14/10/14, gap 6, after one `rule` divider.
  - **Stepper (stacks only):** "Remove" `Popover/Bold 13`, gap 8, then an 80 × 26 frame (`paper`, 1 px `ink` stroke, radius 2) of − (24), the value (30, boxed by a 1 px `rule` stroke) and + (24), glyphs Bold 14 in `ink`, or `rule` where the bound stops them; then "of N" Regular 13.
  - **Preview:** gap 4. What the removal does is an ON COMMIT list: what returns, any change of Control, each standing and where a holder's Cash goes, as the rules authority words them; then the rule notes: a limit's reason, Control or standings that stay, what the Operation still offers and the rule's notes ([result lists](#result-lists-d--ruled-headings-362)).
  - **Actions:** gap 8. Remove fills the row (`action/primary`, padding 7/12, radius 2, Bold 14 `paper`); Cancel is outlined (1 px `ink-secondary`, padding 7/12, radius 2, Regular 14 `ink`).
- **Footer:** "Removal stays open for more pieces until Done.", or A-P6's "Shown on hover; a click opens nothing."
- **Anchor:** the same dot and leader, on the piece rather than the region's end.

Every number is the authority's preview of the removal choice for the stepper's quantity; the stepper only chooses among the choices the authority lists, and Remove submits that choice through the checked interface.

**A group holding Cash (#348).** When Syndicate's group holds Cash (R 4.5.2), the body is the space popover's rows, without A-P5/A-P7's single preview: the stepper, if any, under its divider; then, when enough pieces hold none, the return of those ("· holding no Cash"), with its reason when it is refused; then the holder's return, a row with the not-yet ring carrying the authority's reason and, when no Syndicate Guerrilla stays, its warning; then Profit mode's holder rows, one per Guerrilla or cube left in the space and each naming who would own the Cash ("Government owns it"), and "Remove the Cash to Available" ("nobody owns it"). No row is chosen when it opens, so nothing commits. Choosing a row shows its preview, Remove included, and puts Remove on that row; Cancel follows the rows. The wad then leaves the returned piece and fades in above the receiving piece as [CASH.md](CASH.md) describes.

The development-seat reference lists the removal mode and piece popover [components](../../docs/agents/seat.md#components), the [choices](../../docs/agents/seat.md#choices) they submit and [what the table reports](../../docs/agents/seat.md#what-the-table-reports).

## The space popover

Clicking a selectable or blocked space opens its popover (#58: "clicking a selectable or blocked space opens one popover"), and so does clicking a no-effect (#169) or unpayable (#180) space; hovering a space shows only its status tag. Clicking the space again, or a not-involved space, closes it. Any decision closes it. Until #58's final review a hover also opened the popover, unpinned. The popover lists every action the authority offers in that space:
- **Selectable** rows first. The chosen row (the first by default) is shaded `desk` and shows its preview above the only button that acts; choosing another row only changes the preview.
- **Not yet** rows: the reason and the remedies as chips.
- **Unavailable** rows: the reason, and that nothing in this task can change it.
- **Done** rows: a resolved Terror there, and the Kidnap with its result as a DONE list, headed "Kidnap · Cash Ransom" where it took Cash instead of rolling (#805).

**During Assault (#169)** the rows are the space's plans, in the authority's order: each plan that removes or closes at least one piece, headed "Target" and the factions it targets, which are only factions with a piece Assault can affect there, with the split when the capacity is short; then the one plan that removes nothing, headed "Removes nothing". Each row's kind is "Assault". The subtitle gives the terrain, "Government executing Assault" and Government's Resources.
- **The chosen row's preview** is the authority's: the capacity arithmetic (R 3.2.4), the payment, whom the plan can affect and why a faction Assault cannot affect keeps its pieces, what it removes or closes in bold, any change of Control or standing in bold, and, when Government could then pay for no other space, a quiet note that says so.
- **The button** reads "Pay N · Assault in <space>", where N is the cost per space at the current US Alliance (R 6.3.1). For the plan that removes nothing it reads "Pay N · Assault removes nothing".
- **Without the cost**, every row gives the authority's reason. Where the authority names the remedy, the row is "not yet" with the chip "Request a Resource transfer"; where it names none, the row is "unavailable" and says that nothing in this task can change it.
- A no-effect space's popover holds the one plan that removes nothing, chosen where Government can pay. An unpayable space's lists its plans, all unavailable. A paid space has no popover.

**During Terror (#796)** there is one row for each way that the faction may shift the space (R 3.3.4). 26July has two at Neutral or Opposition, headed "Terror · toward Active Opposition" and "Terror · toward Neutral"; elsewhere, and for Directorio, there is one. The button reads "Terror in <space> · pay 1 Resource", or "Free · Terror in <space>" in an economic center. Each Kidnap target adds its own row, "Kidnap · from Government" or "Kidnap · from Syndicate". A City with an open Casino can show both. Where some of the faction's Underground Guerrillas there hold Cash, each way has a row for one Guerrilla without Cash and one for each different holding, with what it holds beside the head, "no Cash" or "holding 2 Cash", in the place of "Operation" (#800). The Activation rows of Garrison and Sweep, the flip rows of Bribe and the Base exchanges of *Alberto Bayo*'s free Rally say it in the same place.

**During the Manifesto (#241)** the rows are the legal piece mixes, in the authority's order. The subtitle names the deciding faction's pieces that qualify the space. The chosen row shows the pieces to be placed, their Available counts, and what happens to Control and standings. The same commit control labels the addition of one piece or two.

**During March planning** quantity rows adjust bare Guerrillas and, when any Guerrilla of that face in the origin holds Cash (#802), each Cash amount separately, headed `<Face> −1 · <n> selected` / `<Face> +1 · <n> selected` with `"no Cash"` or `"holding <n> Cash"` beside the head (or appended to the head beside `"not yet"` when a row waits on deselecting another Guerrilla of that face) and **Select one fewer** / **Select one more** buttons. The group row names the origin, destination, selected Guerrillas and any carried Cash, and its button reads **Plan move**.

**During Garrison and Sweep quantity planning (#803)** the destination's space popover hosts the per-bucket cube quantity rows (`+1 Troop` / `-1 Troop`, and `+1 Police` / `-1 Police` for Garrison) and the **Plan move** row, keeping the decision panel compact (`Cancel move selection`, the `PLANNED` list, and any Special Activity, transfer, removal, Back or Cash-transfer rows). When cubes of that kind in the origin hold Cash, bare cubes and each Cash amount get their own add/remove rows with `"no Cash"` or `"holding <n> Cash"` beside the head, matching March's popover pattern.

**During Transport and Muscle cube picks (#803)** when cubes of the moving kind in the origin hold Cash, the destination (Transport) or origin (Muscle) popover lists one row per distinct Cash-carrying combination beside the bare pick, with `Pick::words` beside the head (`"no Cash"`, `"holding 2 Cash"`, `"holding 2 and 1 Cash"`, `"holding 2 Cash, 1 no Cash"`, or `"holding 2 and 1 Cash, 1 no Cash"`) and concise commit buttons: **Transport 1 Troop (+C Cash)** / **Transport N Troops (+C Cash)** (or **(no Cash)**) for Transport, and **Choose · Move 1 \<cube\> (+C Cash)** / **Choose · Move N \<cubes\> (+C Cash)** (or **(no Cash)**) for Muscle. A Muscle row already in the selection carries kind `"selected"` and cap-blocked rows carry `"not yet"`, both keeping their `· <pick>` suffix on the head so Syndicate sees which holder combination each row names.

**During Assault, Garrison's free Assault and Air Strike holder picks (#804)** when Government removes fewer than all Active Guerrillas of a faction that has Cash holders, sibling rows in the space popover list each distinct bare/holder pick via `head_and_pick`, putting `Pick::words` beside the head in place of `"Assault"`, `"Garrison"` or `"Air Strike"`; Air Strike's commit button drops the `· <pick>` suffix so it stays on one line inside the 340 px popover. When a chosen removal takes one or more Cash holders and another surviving Guerrilla or cube exists in the space, the decision panel switches its heading emblem and title to `<Owner> · Cash` (or `Government · Seizure` once let-go Cash awaits a Government cube), a single-line subtitle (`<Action> · <space>[ · <m>/<n>]`) without a trailing `subtitle_note`, and an instruction-only column above the transfer/let-go or Seizure rows while the threatened pieces and their 3D Cash wads stay visible on the board until the final answer commits. Once committed, `DONE` and `ON COMMIT` draw the removed pieces together with each Cash transfer, Seizure or return to Available as `PieceLine`s.

**Attack, Ambush, Infiltrate, Assassinate, Bribe and The Twelve (#805)** ask about Cash in the same panel. Once the owner has let Cash go, its title names the faction that takes it and how: `<Faction> · <Captured Goods, Commandeer or Contraband>`. Infiltrate's and Bribe's rows put `Pick::words` beside the head as the picks above do.

The [selected paid Rally design](paid-rally/README.md) groups Directorio’s choices by procedure and shows the selected quantity and payment preview in the space popover.

The [selected design for The Twelve’s shaded Event](the-twelve/README.md) gives its executor one quantity control per faction and face in a tied space, previews the complete mix and commits it only through Remove.

The layout is [`atlas-popover.figcraft`](atlas-popover.figcraft), page "Popover masters (1920x1280 reference units)", frames A-P1, A-P3 and A-P4 (FigCraft CLI 0.18.1). `src/tabletop/popover.rs` implements its values in reference pixels:
- **Card:** 340 wide, `paper` fill, 1 px `ink` stroke, radius 2, drop shadow `ink` at 20% (0, 3, blur 10), 10 bottom padding; a 3 px `action/primary` top rule.
- **Header:** padding 9/14/8/14, gap 2. Title `Popover/Bold 15` in `ink`; subtitle Regular 11 in `ink-secondary`.
- **Rows:** separated by 1 px `rule` dividers. Padding 8/14/8/14 and gap 5; the chosen row 8/14/10/14 and gap 6.
  - **Head:** a 10 px state mark, gap 8, action in `Popover/Bold 13`, kind Regular 11.
  - **Preview:** indented 18, gap 4: what the button commits as an ON COMMIT list, then the rule notes ([result lists](#result-lists-d--ruled-headings-362)). A blocked row's reason is a rule note too.
  - **Remedies:** "In this task:" Regular 11, then chips with padding 3/7, a 1 px `action/primary` stroke, radius 2 and Regular 12 labels.
  - **Button:** `action/primary`, radius 2, padding 7/12, label `Popover/Bold 14` in `paper`.
- **Footer:** padding 6/14/0/14, Regular 11 in `ink-secondary`.
- **Anchor:** the accepted status anchor dot and leader (`atlas-status-anchor.png`, `atlas-status-leader.png`), 8 and 39 reference pixels as in the 16:9 frame. The shared `LabelAnchor` keeps the dot on the region's end. The card sits to the right of the region where it fits before the Operation panel, else to its left, and inside the map vertically.

**Row marks.** The four 10 px state marks are the layout's own nodes, exported from FigCraft at 8x (`atlas-popover-mark-{selectable,not-yet,unavailable,done}.png`, nodes 4901, 4984, 4998 and 4950), so the "not yet" ring is dashed as designed. #72 drew it solid until #73 exported them.

**Emblems.** Since #73 the popover's running text, row heads, chips and footer name factions by #60's inline emblems (story 60); a row's DONE and ON COMMIT items follow #60's first mention instead, as every result list does ([CHOICE.md](CHOICE.md#result-lists-d--ruled-headings)); titles, which introduce their subject, keep the names, and on the red Remove or commit button 26July keeps its name (#60's rule, accepted in #68). The seat still reads every name.

### Result lists (D · Ruled headings, #362)

The owner selected **D · Ruled headings** on 2026-12-01 ([#352](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/352), [CHOICE.md](CHOICE.md#result-lists-d--ruled-headings)) for result information throughout the interface (spec #353). A popover row's lines carry their kind (`src/tabletop/results.rs`); nothing reads it from the words. The results are the rules authority's ON COMMIT list (`Preview::on_commit`), one effect per item: a Resource balance, a piece placed, flipped or returned, the Available Forces a placement takes, a Terror marker, a support shift, a change of Control, a standing, where a returned holder's Cash goes, then what the commit does besides them, such as the box recorded; the rolled Kidnap's DONE item is `Kidnap::done`, the panel's (#361). The frame **A-P8 La Habana Construct, ON COMMIT (#362)** on the masters page draws La Habana's popover on card 20 after The Twelve's return, in reference pixels:

- **Order:** the results, DONE before ON COMMIT, then the rule notes, each in the order the authority gives them, except that ON COMMIT's lines with pieces come first ([CHOICE.md](CHOICE.md#pieces-in-results-d--pieces-first)).
- **Heading:** 2 above its list, "ON COMMIT" or "DONE" in Lato Bold 10 small capitals, letter spacing 0.8, in `ink-secondary`.
- **Rule:** 2 wide at the list's left, down its items, in the row owner's faction colour: solid for DONE, and for ON COMMIT the faction's authored dash (`atlas-result-on-commit-dash-<faction>.png`) repeated every 7 reference pixels.
- **Items:** 2 apart, in `Popover/Regular 12.5` ink, their words 26 from the list's left. Each item's first line carries its mark, 13 square, 8 from the list's left and 1 below the item's top: the tick (`atlas-result-done.png`) or the clock face (`atlas-result-on-commit.png`), the marks CHOICE.md admits.
- **Rule notes:** Lato Italic 11 in `ink-secondary`, each its own line: a Kidnap's requirement and stakes (opening it rolls nothing), what stays as shown, what a commit leaves unavailable, a Control explanation, a refusal's reason.
- **The Casino popover** (layout C, [CASINOS.md](CASINOS.md)) draws the same lists in its own sizes; **The Twelve's** (design A, [the-twelve/README.md](the-twelve/README.md)) draws its result as an ON COMMIT list where design A wrote IF YOU REMOVE. The paid Rally popover keeps its selected grid.

The frame is a copy of A-P1, with La Habana's subtitle and its one row: the ON COMMIT heading, the rule (a rectangle filled with `atlas-result-on-commit-dash-syndicate.png` tiled at 1/27, one 7-unit period per 189-pixel tile), the four items with the production clock (`atlas-result-on-commit.png`), the two rule notes in Lato Italic, the commit and the footer, its parts named as the runtime names them. Its export is `atlas-popover-construct.png`, at 2×. The frame writes faction names out where the runtime draws #60's emblems. FigCraft CLI 0.18.1, the build installed on 2026-11-27 from a clean checkout of `storytold/figcraft@a66bb68f` (reflog and timestamp evidence, not a recorded build); that part changed no other frame, and the `Atlas` variable export was reproduced byte-identical. A-P9, below, was added later by #362's remainder. A-P1, A-P3 and A-P5 to A-P7 predate the kinds: their preview lines keep the earlier tones, so for a popover line's style A-P8 governs.

The layout record's `construct` section holds the frame's parts, those of the card's chrome relative to the card and those of the row relative to the chosen row, since the header's wrapped subtitle moves the row: images on four edges, the rule and header on left, top and right, the heading and first item on left and top, and the parts below the first item on their left (and right, for marks and the commit), since Bevy's Lato line heights and inline emblems move them.

**Line breaks (#362).** Every popover line is broken where its next unit would not fit its text column and drawn as broken (`lettering::Column`, `TextLayout::no_wrap`): the card's 310 (340 less the stroke and the 14 insets; the protected tag's 270), less the chosen row's 18 indent for its preview, less 26 for an item's words, and, for a row head, less its mark, its kind and their gaps. Bevy breaks none of them, so no line starts after an inline emblem mid-phrase.

**The forced holder return (A-P9).** The frame "A-P9 Havana holder's return, ON COMMIT (#362)" is Havana's holder-return popover with Government's Troops chosen: the lead row with its rule note, the chosen row's ON COMMIT list (the Guerrilla's return, where its Cash goes) and five rule notes above **Remove 1 Guerrilla**, the three other destinations and Cancel. Its export is `atlas-popover-holder-return.png`, at 2×. The layout record's `holder_return` section holds it as `construct` does; the frame writes faction names out, so its Directorio row wraps where the runtime's does not. FigCraft CLI 0.18.1, the build installed on 2026-11-27 from a clean checkout of `storytold/figcraft@a66bb68f` (reflog and timestamp evidence, not a recorded build); it added A-P9 to `atlas-popover.figcraft` and changed no other frame.

## Production source and plates (#58 review)

- **Source:** [`atlas-popover.figcraft`](atlas-popover.figcraft) is the #66 proposal's source with HF-B and HF-C removed: the HF-A 16:9 frame, the HF-A states sheet and the popover masters A-P1 to A-P9 (FigCraft CLI 0.18.1; #362 added A-P8 and A-P9). It keeps the `Atlas` colour variables and the `Popover/*` text styles. A-P1's parts are named as the runtime names them (`popover-rule`, `popover-header`, `popover-divider`, `popover-row-chosen`, `popover-commit`, `popover-row`, `popover-footer`). The file still carries the proposal's unreferenced embedded images (the unselected HF-B and HF-C captures, which show no card face); FigCraft has no command that drops them.
- **Plates:** the frame "Production plates" on the masters page draws the popover's chrome at reference size in the `Atlas` variables, exported at 3x as `atlas-popover-{card,primary,cancel,chip,row-chosen,rule-primary,rule-ink,divider,stepper,stepper-value}.png`. `atlas-popover-card-slip.png` is the notice slip's card ([MAIN-VIEW.md](MAIN-VIEW.md#save--quit-and-the-notice-slip)): the card plate copied to a 36-unit box and sliced 30 in, so Bevy keeps its corners at reference size on a one-line slip; its corners are the card plate's pixel for pixel. The card plate carries the drop shadow, so its export reaches 15, 12, 15 and 18 reference pixels past the card's box (left, top, right, bottom). The runtime draws each plate behind its node, nine-sliced with its corners at reference size (the rules, the divider and the chosen row are stretched); it draws no fill, stroke or shadow of its own.
- **Layout record:** [`atlas-popover.layout.json`](atlas-popover.layout.json) records A-P1's parts relative to the card and each plate's size, outset and slice. It was read from the saved document and the exports by an editor-side script kept with the review evidence (`local/verification/review-fix-2/scripts/popover-record.py`). The entry for `atlas-popover-card-slip` (#166) is the exception: it was written by hand from the node, size and export FigCraft reported, a manual record and not the script's output; the popover integration test holds its export size, hash and outset, and the unit test `the_plates_are_the_layout_record_s` holds its slice.
- **Admission:** [`popover.sha256`](popover.sha256) admits the eleven plates at launch. A missing or changed plate refuses launch. For saves, see [launch admission](README.md#launch-admission).
- **Placement margin:** the card keeps 8 reference pixels inside the part of the window that the [main view](MAIN-VIEW.md#what-it-shows) leaves clear for it ("Tags and popovers"). That is the runtime's own placement rule (#72, #142), not a FigCraft value: the 16:9 frame places its one card by hand.

