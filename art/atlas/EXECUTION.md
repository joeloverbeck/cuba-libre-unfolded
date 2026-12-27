# Execution panel during Terror

The owner selected **EX-A, Pinned step tag** in #83's round ([selection on #58](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/58)), from the [#83 proposal](../proposals/issue-83/README.md). #84 built it. It replaced the two `WORK-2` bootstraps that held the panel during Terror: the interim button stack (`operation.rs`) and the interim hover preview card (`preview.rs`). Both files and their records are gone. The unselected EX-B and EX-C stay proposals.

## What it shows

- **While an agent's faction decides** the panel is inert (#206): no plates but the human's own steps', and a strip in the commit's and Cancel's place ([SEATS.md](SEATS.md#the-decision-panel-while-an-agent-decides)).
- **The steps:** a fixed list in AC-B's option rows, in three sections:
  - TERROR: Kidnap on its connector, under the section's lines (below);
  - WHILE 26JULY EXECUTES: Resource transfer and Remove own pieces;
  - END THE OPERATION: End Terror and Back to the action choice.

  Terror's two targets are map spaces, so they are no steps (#171): a space is chosen on the map and nowhere else ([foundation 2](../../docs/foundation/02-rules-and-verification.md#engine-authority)). A click on Santiago or Oriente, or Tab and Enter, opens the space popover ([HIGHLIGHTS.md](HIGHLIGHTS.md)), whose one button commits the Terror.
- **The first section's lines** sit where the two target rows were, at the section label's left edge, as the selected result lists **D · Ruled headings** draw them ([CHOICE.md](CHOICE.md#result-lists-d--ruled-headings), spec #353, #361):
  - the instruction, the map line "Choose a space on the map; its popover pays and resolves.", in a step note's quiet type (Lato Regular 36.45 frame units), top 1058.4, one line 44 high;
  - then, once something is done, the DONE list 21.6 below it: the small-capital heading, then each item in the record's type (Lato Regular 36.45, line height 49) after the tick, beside 26July's solid rule, exactly as the decision panel draws its DONE list. Its items are the rules authority's words, each a step in the form of Construct's paid space:
    - each resolved Terror, in the order resolved, with what it paid and what R 3.3.4 did there, such as "Terror in Oriente · paid 1 Resource · 1 Guerrilla Activated · Terror marker placed · now Active Opposition";
    - then the rolled Kidnap with its die and what Government paid, such as "Kidnap in Santiago de Cuba · rolled 4 · Government paid 4 Resources".
    - The list groups the Operation's spaces before its Special Activity. It does not say when Kidnap rolled: the match does not record whether that was before or after a Terror.
  - Kidnap's row, and with it the later sections and rows, follow the column's last line 43.2 below it (the result lists' gap above the rows, as in the decision panel). The frame's state, Oriente resolved and Kidnap rolled, is their authored place; with nothing done they move up, and with three items they move down.

  The lines and the list wait, dimmed with the steps, while removal mode or a transfer holds the panel, as the target rows did. The owed Terror stays visible: End Terror keeps its NOT YET · SANTIAGO OWED pill, and Santiago's popover names the Terror owed.

  A step offered and possible now has the paper plate and a bold label. The others keep a quiet label. Each row's state sits at its right:
  - as a note, such as "opens the transfer" or "records Operation Only";
  - or as a pill in one of four styles: OWED (red outline, also the open step), NOT YET (dashed red: an in-task remedy exists), DONE (ink), and the rule-outlined pill for a step not offered, such as AFTER ROLL OR CANCEL, or NO LONGER OFFERED on Back once Terror has an effect and no request waits.
- **The step tag:** hovering a step (after the shared 400 ms dwell) or focusing it opens its preview on the accepted 26July tag plate, 8 px left of the panel and top-aligned (AC-B's briefing-tag placement). A click pins it, and the pushpin shows that it is pinned. The tag shows the rules authority's own preview of that choice:
  - **ON COMMIT** first: the preview's one list, worded by the rules authority (`Preview::on_commit`, the same list the space popovers draw), one effect per item, drawn as every briefing tag draws its list ([CHOICE.md](CHOICE.md#result-lists-d--ruled-headings), the frame "Briefing · Profit Close, ON COMMIT (#358)"). Its computed changes come first, such as "26July Resources 1 → 0" or "Oriente: 1 26July Guerrilla Underground → Active", then the box recorded ("Records Operation Only (R 2.3.4)"), then the step's own items: End Terror's "26July becomes Ineligible for card 18", worded as the ended panel's DONE item, and a pending request's withdrawal, or the roll's proceeds ("26July takes 1–6 Resources from Government by the die, at least 1") and Santiago's reserved Resource and Guerrilla.
  - The rule notes follow the list under their labels, their words in grey Lato Italic at the value's size (the 0577 review; CHOICE.md, "Result lists"): TARGET (and, before Kidnap opens, which commits nothing, POSSIBLE PROCEEDS), NEXT, THEN UNAVAILABLE, OWED, NO EVENT, EVENT FOR …, OWES SANTIAGO'S TERROR and PENDING REQUEST. Notes that cite a rule's procedure form the rules line. Card 17's Event briefings use the same preview.
  - For a step that cannot be taken now, the tag shows its reason (NOT YET, UNAVAILABLE or DONE) and its in-task remedies as HF-A remedy chips.
- **The commit:** the full-width primary action at the panel's foot commits only the pinned step, for example "End Terror · records Operation Only". It never commits a Terror: that is the space popover's button. For a step that cannot be taken now, it is disabled and gives the reason and remedies. Hovering another row never changes it.
- **Open steps:** a decision can open a step that then holds the panel. Its row is outlined, and the steps that wait are dimmed to 40 %.
  - **Kidnap opened:** the stakes stay pinned. Cancel (HF-A's outlined secondary) sits above Roll at the foot.
  - **Removal mode:** Done is at the foot. The tag does not open by itself, because the pieces it removes are on the map's east, which the tag covers. The row's tag explains the mode.
  - **The transfer:** TM-B's modal decides. After Wait, the pending request holds the Resource transfer step, and the commit opens it in the giver's colour (TM-B's primary plate). End Terror, while it is not refused, and Back, before the first effect, each withdraw the request when committed. After Terror's first effect Back's row carries **Withdraw request · continue Terror** instead, on the paper plate with the note "withdraws the request", until the request closes; no row is added (#757).
- **The die-presented frame** (#74) is unchanged: the tray takes the panel while the die is shown, and Continue Terror returns to the steps, where the roll is now a DONE item.
- **After the Operation,** while another faction still has a decision, the panel shows that faction's options using [AC-B](CHOICE.md), whatever was recorded. No [ended panel](#ended-panels) stands at an open card (#790).
- **After a card ends** (Alberto Bayo's Event on card 17, Syndicate's action on card 18 or 20, Directorio's Rally on card 19, Directorio's Pass or Rally on card 21), the [ended panel](#ended-panels) states what the action did and the card's Eligibility.
- **The clash rule** (#58, extended to step tags in #83's selection): a space or piece popover wins over an open step tag. The tag reopens from its row, and reopening it closes the popover. Escape and a click on the map outside the tag close it, as they do for AC-B's tag. Pinning a step takes the tag's place from the BRIEFING ribbon's tag; the ribbon reopens its own.
- **Keyboard:** Tab and Shift+Tab move through the steps that can be pinned, Kidnap's Cancel, the commit, then the ribbon and its tabs, and then the map's spaces ([the playing guide](../../docs/playing.md)). Enter or Space activates the focused control, which has the [focus mark](FOCUS-MARK.md), as a click would.

## Seat names

| Control or part | Seat name |
|---|---|
| A step row (activating it pins or unpins its tag) | `step:kidnap`, `step:transfer`, `step:remove`, `step:end-terror`, `step:back-to-choice`, and `step:withdraw-request` in its row while a request waits after the first effect |
| The commit, enabled | the choice it commits, `<revision>:<action>` |
| The commit, disabled | `execution-commit` (activating it shows the reason) |
| The commit opening a pending request | `execution-commit` (TM-B's pending tab already carries the choice `<revision>:reopen`) |
| Kidnap's Cancel | the choice `<revision>:kidnap:cancel` |
| Drawn parts (`table.choice_parts`) | `execution-heading`, `execution-subtitle`, `section:<targets\|during\|end>`, the map line `terror-map-line`, and the DONE list: `results-label:done`, `results-rule:done`, each resolved space's `terror-record:<space>`, `kidnap-record` and their `results-mark:<item>` ([seat reference](../../docs/agents/seat.md#what-the-table-reports) names them), `step:<action>-label`, `-note`, `-pill`, `-pill-label`, `step:kidnap-connector`, `execution-commit-label`, `execution-cancel`, the ended panel's DONE items and rule notes (below), and the tag's `briefing-*` parts with `briefing-chips:<LABEL>` and `briefing-chip:<remedy>` |

`table.briefing` reports the shown tag: its `option` (the step), `pinned`, `entries` with their `chips`, and `rules`. `table.choice.pinned` reports the pinned step.

## Ended panels

Once the action is recorded, the panel keeps its heading and subtitle and lists, where the steps start (1013.6), what the action committed as a DONE list of **D · Ruled headings** ([CHOICE.md](CHOICE.md#result-lists-d--ruled-headings), spec #353, #365): the small-capital heading, a tick before each item, the solid rule in the colour of the faction whose action ended, the items in the record's type (Lato Regular 36.45, line height 49). Rule notes follow 21.6 below the list in grey Lato Italic (33.75, line height 45), one paragraph each. They are running text, as the ended panel's values were before D: each faction name draws as its emblem, on the text's baseline. The frames write the names out. The seat strip and the card's advance keep their places at the foot while the lines fit. When the last line would come within 16 reference px of the strip or the advance, the panel grows as the decision panel does ([CHOICE.md](CHOICE.md)): its paper extends downward, and the strip or the advance stands 16 reference px below the last line (the owner's choice for #813, 2026-12-27). Directorio's Terror in all 13 spaces, with Assassinate and its Cash, still fits.

Every item is the rules authority's, in the order it happened:
- each paid space or step: the Terror resolved (`terror-record:<space>`) and a rolled Kidnap (`kidnap-record`), as during Terror; Construct's paid spaces and Profit's items (`construct-record:<space>`, `profit-record[:n]`), as the decision panel listed them; Directorio's paid Rally spaces and the free Rally's spaces (`rally-record:<space>`), the free Rally's naming whose Guerrillas they are, since the list is the Event's executor's ("Sierra Maestra · placed 3 Underground 26July Guerrillas"), and a free Rally space where nothing moved left out of DONE for a rule note (`ended-note:rally-none:<space>`); the shaded Event's activations (`shaded-activation:<n>`);
- after a Government Operation that settles a turned card, its steps, as its open panel listed them (Train's `train-done:<space>`, `train-base-done` and `train-civic-done`; Garrison's and Sweep's `garrison-paid` or `sweep-paid` with their moves, Activations and Garrison's free Assault; Assault's `assault-record:<space>`), with its Transport or Air Strike (`transport-done`, `air-strike-done`) once, after the last step that committed before it (R 4.1, #656);
- after a March or Directorio's Terror, what it did, as its open panel listed it (#813): March's payment (`march-paid`, "Paid 1 Resource total") and each group with the faces it arrived with (`march-move:<n>`, "Havana → La Habana · 2 Underground"), the groups that its Finish moved included; each Terror (`directorio-terror-done:<space>`, "Havana · paid 1 · 1 Activated · marker · Passive Support", or in an economic center "Las Villas–Camagüey EC · paid 0 · 1 Activated · Sabotage marker"), worded to take one drawn line (Camagüey Province at Passive Opposition takes two once no marker is left), so that the open panel stays inside the window with Terror in all 13 spaces (the owner's choice, 2026-12-27); and, among those or a Rally's spaces, 26July's Infiltrate (`infiltrate-done`, "Infiltrate in Santiago de Cuba · replaced 1 Police cube with 1 Guerrilla" or "… · removed 1 Troop", #791), Directorio's Subvert (`subvert-done`, "Subvert in Camagüey Province · gained 1 Resource · now Neutral") or Assassinate (`assassinate-done`, "Assassinate in Camagüey Province · removed 1 Government Troop", then `assassinate-cash-done` for Cash it commandeered) where it came (R 4.1);
- the Resources the recording moved (`resources-record:<faction>`), such as "26July Resources 0 → 1", and the standing they changed (`standing-record:<faction>`), such as Syndicate's Pass "Syndicate 3 → 3 (margin -15 → -14)", as its ON COMMIT list said;
- the box recorded (`box-record`), such as "Recorded Operation Only (R 2.3.4)", which the subtitle no longer states;
- Eligibility for the next card: the card's four adjustments (`eligibility-record:<faction>`, "Directorio · Ineligible for card 20 · executed Rally"), the subtitle citing R 2.3.7;
- and the shaded Event's restriction (`restriction-record`).

The rule notes (`ended-note:<slug>`) hold status lines and rule sentences: the Resources left, the free Rally's cost and penalty, what the 1st Eligible did, that the card settled on Passes alone, and, on a settled card 17 whose play stops at card 18's opening, that it stops there. On card 19 the Manifesto's record (`manifesto-record:<faction>`), 26July's earlier Event, is a rule note, as in the decision panel (#359's Exception 1); on card 21 Government's earlier Fangio Event (`fangio-record`, `fangio-record:<n>`, `fangio-standing:*`) is likewise a rule note on both Pass and Rally ended panels. Syndicate's ended panel lists only its own Pass income, not Government's earlier Pass.

## Files

- **Layout source:** `atlas-execution.figcraft`, a sibling of `atlas-action-choice.figcraft`. It began as a copy of the #83 proposal source, without EX-B and EX-C, so it keeps the `Atlas` variables and the `Choice/*`, `Briefing/*`, `Tag/*` and `Execution/*` text styles. Page "Execution panel (EX-A)" holds:
  - **16:9 frame (6144×3456, reference ×2.7):** revision 14 of #75's run as #171 revised it: Oriente's Terror resolved and Kidnap rolled 4, both under DONE (#361), Santiago's Terror owed, and End Terror pinned and refused, with its tag and the disabled commit. Its parts are named as the runtime names them. Export: `atlas-execution-layout.png`. The panel and its tag are the design; the frame's surroundings are a capture of the retired framed view, with its desk, title, terrain key and session panel ([MAIN-VIEW.md](MAIN-VIEW.md)), kept as context that the layout record does not check. Re-cropping the frame to the panel would move every recorded part.
  - **States:** the eight states of the proposal, without the target rows since #171, and with each state's map line and, since #361, its DONE list. State 1's blocked-target tag is gone: a blocked target's reason and remedies are in its space popover. The step tags of states 2, 3 and 7 draw the preview's ON COMMIT list first, as the runtime does, with CHOICE.md's briefing list geometry; their rule notes follow it. Export: `atlas-execution-states.png`, at 0.4×.
  - **Ended panels** (added in #84, redrawn in #365): Terror ended after Oriente's Terror (Operation Only) and passed, each with its DONE list and rule notes as [Ended panels](#ended-panels) describes, and parts named as the runtime names them. The build reaches neither state since #790, and draws its other ended panels to these frames. Export: `atlas-execution-ended.png`, at half size.
  - **Production plates:** the three new pills at reference size.
- **Layout record:** `atlas-execution.layout.json` records each part's FigCraft `absoluteBounds` in the 16:9 frame, including the DONE list's heading, rule, ticks and items. It includes the Kidnap-opened panel from the states frame, with its one DONE item and Kidnap's row 43.2 below it, and the two ended panels (`ended`, `passed`), each translated to the 16:9 panel.
  - **Checking `ended` and `passed`** (#366): from the checkout root, `cargo run --locked --bin cuba-tools -- layout-record check` derives their rectangles from the saved `atlas-execution.figcraft` and compares them with the record. It exits 1 and names each stale rectangle or missing node with its section. `layout-record derive` prints the derived sections, for refreshing the record by hand after recorded parts move. Both commands look up only the names the record already lists: a part added to the frames needs its name in the record first, and a renamed part shows as missing. Both read the design and the record and write neither.
  - **How it derives them:** both commands drive FigCraft's own inspection, `figcraft-cli run` with `node.find` and `node.get`, so a rotated layer, or one inside a rotated frame, has the bounds FigCraft draws; #366 compared that case with a direct inspection. Both require `figcraft-cli` 0.18.1 or newer ([art-tools.md](../../docs/agents/art-tools.md#installed-tools-and-recovery)), and `check` (plus CLI failure errors) prints the detected version (#405); any CLI, JSON or geometry change still fails directly. Each part is translated from its panel frame (nodes 4093 and 4147) to the panel node 2268 of the 16:9 frame, node 2266, and rounded to hundredths. The record's `frame` must equal that frame's size. The check covers these two sections only; the other sections and records are still authored by hand.
  - **In `scripts/check`:** it runs `check` wherever `figcraft-cli` is installed, so a moved part, a stale record, or a breaking FigCraft CLI/geometry change fails the check and reports the detected `figcraft-cli` version; without FigCraft, as in CI, it prints that the check did not run.
- **Manifest:** `execution.sha256` admits the new pills at launch. A missing or changed file refuses launch.

| Export | Source | PNG | Reference size |
|---|---|---:|---|
| `atlas-execution-pill-owed.png` | FigCraft plate, `action/primary` 1 px outline | 320×60 | 106.4×20 |
| `atlas-execution-pill-not-yet.png` | FigCraft plate, dashed 3/2.5 | 320×60 | 106.4×20 |
| `atlas-execution-pill-done.png` | FigCraft plate, `ink` fill | 320×60 | 106.4×20 |

Accepted plates are reused, not redrawn:
- AC-B's row, active row, rule-outlined pill (`atlas-choice-pill.png`), commit and connector rule;
- HF-A's Cancel and remedy chip;
- TM-B's giver-coloured primary;
- the 26July tag plate, the pushpin, the ribbon, the emblems, the panel frame and Lato.

The runtime nine-slices the pills, chips and Cancel. A pill's rounded ends scale with its height and its middle tiles between them, so the dashes keep their length.

## Changes from the proposal

- **Removal mode's tag** opens on hover or pin rather than by itself, so the pieces it would cover stay clickable. The proposal's state 6 shows it pinned.
- **Kidnap while a request is pending** shows the "AFTER THE TRANSFER" pill instead of a dimmed plate, because Kidnap is not offered then.
- **The ended panels** are new: the proposal covered execution only, and #84 removes every layout invented in code.
- **Previews** name a space in full ("Santiago de Cuba: …") and show margins with a hyphen-minus, as the rules authority writes them.
- **Terror's targets** (#171) left the step list for the map, which foundation 2 makes the one place to choose a space. The first section keeps Kidnap and gains the map line and the record lines, which carry what the DONE · PAID pills said. The layout source and its record were revised with FigCraft CLI 0.18.1. The map line's words are the agent's, under the proposal #166's activation accepted; the owner judges them in the native review.

## Limits

- **Italic:** the rules line and every labelled rule note are drawn in Lato Italic, as every briefing tag's since #358 and the 0577 review (CHOICE.md).
- **Dimming** is runtime opacity (40 %), as the layout sets it on the waiting rows.
- **Pill words** are short wordings of observed facts, such as "SANTIAGO OWED". The rules authority's full reason is in the tag.
- **Display:** legibility is judged at the owner's display, as [the seat reference](../../docs/agents/seat.md#the-owners-display) describes.

## Result lists (#361)

Spec #353 selected D · Ruled headings for result information throughout the interface. #361 redrew the first section of the 16:9 frame and of the states' Kidnap opened, removal mode, End Terror after Kidnap and End Terror refused panels: the record lines became the DONE list, built as the decision panel's (the `atlas-result-done.png` tick, 26July's rule bound to `faction/26july`), and the panels' auto layout moved the rows to follow it. Tool: FigCraft CLI 0.18.1, the build installed on 2026-11-27 from a clean checkout of `storytold/figcraft@a66bb68f` (reflog and timestamp evidence, not a recorded build). The source was saved under the main checkout's `art/` and moved here, then reopened from this worktree; the re-exported `atlas-execution-layout.png`, `atlas-execution-states.png` and `atlas-execution.variables.json` were `cmp`-identical to the files here. The variables export was unchanged, and `palette-sources.sha256` records the new source.

The #361 review fixes, with the same FigCraft build, put the DONE items in their step form (each Terror with what it did, Kidnap with what Government paid), moved the Kidnap-opened panel's row to follow its two-line item, and redrew the step tags of states 2, 3 and 7 as the runtime draws them: the ON COMMIT list (the clock `atlas-result-on-commit.png`, 26July's dash `atlas-result-on-commit-dash-26july.png` tiled at 0.1), then the rule notes. The source was saved under the main checkout's `art/`, moved here and reopened; the re-exports were `cmp`-identical and the variables export unchanged.

#365 redrew the two ended panels with the same FigCraft build: their entries became the DONE list (the tick, 26July's rule bound to `faction/26july`, the items in the record's type) and the rule notes in Lato Italic bound to the quiet colour, each part placed where the runtime puts it. The box recorded left the subtitle. The source was saved under the main checkout's `art/` and moved here, then reopened from this worktree; the re-exported `atlas-execution-ended.png` and `atlas-execution.variables.json` were `cmp`-identical to the files here. The variables export was unchanged, and `palette-sources.sha256` records the new source.

The 0577 review, with the same FigCraft build, set the step tags' labelled values in grey Lato Italic (the 16:9 frame's NOT YET and OWED; states 2, 3, 5, 6, 7 and 8), as the runtime now draws a labelled rule note, and End Terror's box item in state 7 reads "Records Operation + Special Activity (R 2.3.4)", the glossary's name. The source was saved under the main checkout's `art/`, moved here and reopened; the re-exported `atlas-execution-layout.png` and `atlas-execution-states.png` were `cmp`-identical. No variable changed.

The final review of spec #353 edited the states frame with FigCraft CLI 0.18.1, the build installed on 2026-11-27 from a clean checkout of `storytold/figcraft@a66bb68f` (reflog and timestamp evidence, not a recorded build): End Terror's ON COMMIT item reads "26July becomes Ineligible for card 18" (W4), and its rules line, Kidnap's note, the End Terror status and the commit label name the box "Operation + Special Activity" (H7). The source was saved under the main checkout's `art/`, moved here and reopened from here; `atlas-execution-states.png` re-exported `cmp`-equal, `atlas-execution-layout.png` was unchanged and the `Atlas` variable export byte-identical.
