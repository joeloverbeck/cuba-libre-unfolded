# Action choice and briefings

The owner selected **AC-B, Briefing tag** in #68 ([selection on #58](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/58#issuecomment-6940684089)), from the [#64 proposal](../proposals/issue-64/README.md). #69 built it. The unselected AC-A and AC-C stay proposals.

## What it shows

- **The panel at the action choice:** the 26July emblem and "Choose 26July's action", then every option in the game's order. Pass and Terror are playable rows on a paper plate. The others carry a "NOT IN THIS TASK" pill, and Kidnap carries "OFFERED ONCE TERROR IS CHOSEN".
- **The briefing tag:** it opens on the accepted 26July tag plate, 8 px left of the panel and top-aligned with it. Hover (after the shared 400 ms dwell) or keyboard focus shows an option's briefing. A click pins it, and the pushpin shows that it is pinned. The active row is outlined, with the red marker.
- **The title and its rule reference (#355):** the reference keeps its right-aligned place on the title's first line. The title's column ends 8 reference px (21.6 frame units, as the layout's title box ends before the reference) before the reference's drawn width, measured in Lato at its size as values are (#356). A title wider than that column wraps to further lines, keeping two words on its last line where they fit together, and the tag grows by a title line for each; on card 20, "Construct · without a Special Activity" draws as "Construct · without a" over "Special Activity" beside "Card 20 · R 2.3.4". The rule holds for every briefing tag, the execution panel's included.
- **The commit:** the full-width action at the panel's foot. It commits only the pinned option ("Pass · +1 Resource", "Choose Terror"). For an option not in this task it is disabled and gives the reason. Hovering a row never changes it, so moving the pointer to the button cannot change what it commits.
- **During Terror:** the BRIEFING ribbon hangs from the panel's top edge. Clicking it opens the tag with Kidnap and Terror tabs, and clicking it again closes the tag. A space popover on the map wins over the tag while it is open (the owner's clash rule). The tag reopens from the ribbon.
- **While an agent's faction decides** the panel is inert (#206): the same rows without plates, and a strip in the commit's place ([SEATS.md](SEATS.md#the-decision-panel-while-an-agent-decides)).
- **Keyboard:** Tab and Shift+Tab move focus through the options and the commit, or the ribbon and its tabs. Enter or Space activates the focused control as a click would, and Escape unpins the briefing or closes the ribbon's tag.

## Briefing content

The owner narrowed 26July's opening action briefings for #69. Each describes its option in general:
- what is done in eligible spaces, and why a faction takes it;
- its cost against current Resources;
- what Directorio may do next;
- the rule reference.

26July's opening briefings name no province and compute no space's result. The map popover previews those (#72). Pass keeps its exact numbers from the rules authority's preview, because it involves no space. Briefings state facts and never recommend a move. The content lives in `src/tabletop/briefing.rs`.

After Terror with Kidnap, #118 uses the same header, option rows, tag and button for Directorio's handoff. The header uses Directorio's emblem and the tag uses the selected Directorio plate from [VICTORY.md](VICTORY.md). The handoff fills the Pass row, two Event rows and the first Operation row. Both Event tags show the card text, why Kidnap opened the Event and the recorded Terror and Kidnap result. The shaded tag lists the pending activations by space. After Directorio chooses shaded, the panel subtitle shows those activations above the Resolve row, including the case where no Underground 26July Guerrillas remain.

Alberto Bayo’s unshaded text reuses the option rows for Directorio’s beneficiary choice and the beneficiary’s Rally procedures. During the Event, consecutive choices use the spacing of rows within a section. The header emblem and briefing plate follow the faction making the decision. The same briefing tag shows the Base spaces or the Rally procedure’s placement arithmetic and cost.

The Sierra Maestra Manifesto uses the same compact rows, pin and commit. During the Event the header shows the card title and the deciding faction’s emblem. The subtitle names the placement faction and identifies the current decision during a removal or Resource transfer. The completed Event uses Directorio’s emblem and the 2nd Eligible heading. Under 26July’s retained Eligibility, each faction’s committed mix and space or decline stands in printed decision order as a rule note from the map line’s place ([Records of an ended action](#result-lists-d--ruled-headings)). The Pass and Operation inspection rows follow the last note.

The Twelve uses the opening panel’s Pass, Event and Operation rows under **26July · The Twelve**. The rows carry the ordinary-width **INSPECT** pill, with **CONDITIONAL** for Special Activities. Labels end before the pill. Hover or focus a row to read its briefing, and click to pin it. A held 26July seat leaves the same rows open for inspection and shows the briefing hint above the seat strip.

## Government's Assault

On card 18 the same panel, header, rows, tag and commit serve Government. While Government executes Assault (#169) the panel lists no place: a space is chosen on the map and nowhere else ([foundation 2, "Engine authority"](../../docs/foundation/02-rules-and-verification.md#engine-authority); [HIGHLIGHTS.md](HIGHLIGHTS.md)). It holds, from the top:

- **The heading:** Government's emblem and "Government · Assault".
- **The cost lines,** in the subtitle's type: Government's Resources with the US Alliance, and the cost per space (R 6.3.1).
- **The map line,** in the same quiet type: "Choose a space on the map; its popover pays and resolves." It is the line the execution panel carries during Terror ([EXECUTION.md](EXECUTION.md)).
- **DONE** (D · Ruled headings since #360): each space already paid, in the order paid, one item each in the rules authority's summary: the space, what it paid and what was removed or closed, such as "Santiago de Cuba · paid 2 Resources · returned 2 26July Guerrillas" or "Matanzas · paid 2 Resources · removed nothing". It is drawn as Construct's DONE list ([Result lists](#result-lists-d--ruled-headings)), beside Government's solid rule.
- **The rows:** Finish Assault, Resource transfer and Remove own pieces, at the pitch of rows within a section, 43.2 units (16 reference pixels) below the last line above them: the map line with nothing paid, else the last item. With all 13 spaces paid they still end above the commit.
- **The commit,** which commits the pinned row as before.

During a Resource transfer and in removal mode the panel shows those steps instead, and the map line and the list wait. The briefing tag opens for the three rows only; a space's plans are previewed in its popover.

## Syndicate's Construct with Profit

On card 20 the owner selected **B+ · Profit mode** ([design](../proposals/construct-profit/README.md), frame "B+ Profit mode merged"). #346 builds its Place Cash side and #347 its Close side in this panel, the established space popover and map tags:

- **The menu:** **Construct · with Profit** sits under **Construct · without a Special Activity** with the Special Activity connector. Once chosen, the subtitle reads "2nd Eligible · Operation with a Special Activity (R 2.3.4)", and **Use Profit** heads the rows until Profit is used.
- **Profit mode:** the map line reads "Profit mode · choose on the map · Place Cash" or "… · Close for Resources". Under it the paid Construct spaces are listed under DONE and the selection's outcome under ON COMMIT, then the rule notes ([Result lists](#result-lists-d--ruled-headings)). The rows are the switch as two rows, **Place Cash · N spaces** and **Close · up to +X** (the side in use carries a CHOSEN pill), each selected item ("Havana · under Syndicate's Guerrilla ×", "La Habana · close the Casino · +3 ×", which removes it), **Profit · Place N Cash** or **Profit · Close N Casinos (+X)**, and **Leave Profit mode · nothing done**; the commit at the foot commits the pinned row. Construct's rows wait.
- **The map, Place Cash:** Highlights mark each space where Profit can place Cash ([HIGHLIGHTS.md](HIGHLIGHTS.md)). Each other space with an open Casino carries a callout below its region, "Pinar del Río: no Guerrilla or cube", in The Twelve's callout style at 14/18 of its size (`src/tabletop/callouts.rs`).
- **The map, Close:** each space with an open Casino or Syndicate Cash carries, where the reasons stand, one ruled tag per item, naming its space, "Havana · Casino +3" or "Havana · Cash +3", and a space's 2nd or later Syndicate holder of one face "Havana · 2nd Underground holder's Cash +3" (a tag below Havana stands over La Habana's label), at the same size; a selected tag is inked (paper words on ink). A click or Enter toggles it (`src/tabletop/profit_tags.rs`).
- **The popover:** "Profit · who holds the Cash" over one row per Guerrilla or cube group there, each naming the faction that would own the Cash ("Government owns it"). The chosen row's button selects that piece; the footer says to commit in the panel.
- **After the commit:** DONE adds one item for each Cash placed, Casino closed or Cash removed, "Profit · Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it" or "Profit · La Habana: 1 open Casino closed", and the card's result repeats each on its own line.

The frame's mode band, its two-segment switch (drawn here as two rows), the "SELECTED · 1 OR 2 SPACES" caption, its "No second space qualifies…" note and the close-mode inset's separate box are not drawn. The frame's "Leave Profit mode · nothing placed" reads "Leave Profit mode · nothing done", since the Close side places nothing.

## Result lists (D · Ruled headings)

The owner selected **D · Ruled headings** on 2026-12-01 ([#352](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/352), [proposal](../proposals/result-lists/README.md)) for result information throughout the interface (spec #353). Each line the decision panel draws, and each entry of a briefing tag, is written with its kind: an instruction, a done result, an on-commit result or a rule note (`src/tabletop/results.rs`). The items are the rules authority's: one paid Construct space is one DONE item, and an outcome or a preview has one item per effect. Construct draws its lists on card 18 and card 20 (frame "AC-B panel · Construct, DONE (#357)"), and Profit mode and its commit briefings on card 20 (frames "AC-B panel · Profit mode, ON COMMIT (#358)" and "Briefing · Profit Close, ON COMMIT (#358)"):

- **The instruction** stays the map line, in the subtitle's quiet type ("Choose another space or finish Construct.").
- **DONE:** 21.6 layout units below it, the heading in the section labels' small capitals. Its items start 39.4 below the heading's top, one per paid space in the order paid and then one per item the committed Profit did, in the rules authority's words ("Santiago de Cuba · paid 5 Resources · placed 1 closed Casino"), in ink at the record's 13.5 reference pixels and 49-unit pitch. A tick (`atlas-result-done.png`, 40 units square) stands 27 units in from the rows' left and 4.5 below the item's top; the words start 77.8 in, 1142.6 wide. A longer item breaks where its next unit would not fit (`lettering`, #356), and only its first line carries the tick.
- **The rule:** a solid rule 5.4 units wide at the rows' left, beside the items, in the executing faction's colour (the `faction/*` variable; Syndicate's in the frame).
- **ON COMMIT:** 21.6 units below the DONE list (or the instruction), the heading "ON COMMIT", then what the commit would do, one effect per item, each starting with a capital and margins printed with an ASCII "-" ("Syndicate holds 1 Cash in Havana", "Cash Available 4 → 3"; "Syndicate Resources 11 → 14", "Open Casinos 3 → 2", "La Habana: Syndicate Control → none", "Syndicate margin -19 → -16"). A clock face (`atlas-result-on-commit.png`, 40 units square) stands 21.6 units in and 4.5 below the item's top; the words start 72.4 in, 1148 wide. With nothing selected there is no ON COMMIT list.
- **The dashed rule:** ON COMMIT's rule, 5.4 units wide at the rows' left, repeats one period of the executing faction's authored dash (`atlas-result-on-commit-dash-<faction>.png`: a 10.8-unit dash and an 8.1-unit gap) down the items, at the window's scale.
- **Rule notes** follow the lists 21.6 units below, in grey Lato Italic at 12.5 reference pixels on a 45-unit line, across the rows' width: in Profit mode, "Selected: none yet. …" while nothing is selected, then "Profit takes one side or the other, not both (R 4.5.1). Construct resumes when Profit is done." A note breaks where its line is full, measured in the italic face, and keeps two words on its last line where they fit.
- **The rows** start 43.2 units (16 reference pixels) below the last line above them, in Construct whether or not a space is paid and in Profit mode.
- **The briefing of Profit's commit** (Profit · Place N Cash, Profit · Close N Casinos (+X)): ON COMMIT stands where RESULT stood, in the briefing label's small capitals, and lists each effect, then "Profit is then used for this action (R 4.1, 4.5.1)". The dashed rule stands at the tag's text column's left, beside the plate's faction bar; each clock face is 21.6 in and 7 below its item's top, the words 72.4 in and 1061.6 wide in the value's type (15 reference pixels on a 54-unit line). A faction named in an item draws as the briefing's first mention does (#60): name and emblem, then the emblem alone. A commit before Construct's first payment adds "Construct must then pay for a space before Finish (R 4.1)." as the tag's rules line. A tag whose last entry is a list and that has no rules line ends 75.6 units below its last item, the label gap and the bottom padding, as the frame draws it (#358 review).

The decision panel's other actions use the same lists (#360):

- **Assault and paid Rally:** the map line, then DONE with each paid space ("Camagüey Province · paid 1 Resource · placed 1 Underground Guerrilla"), in the executing faction's colour.
- **Card 17's shaded Event, pending:** under the subtitle, ON COMMIT lists what resolving it flips, one space per item ("Santiago de Cuba: 1 26July Guerrilla Underground → Active", as the space popovers word a flip), from the map line's place; with none left, the rule note "No Underground 26July Guerrillas remain." stands there.
- **The Twelve:** its map line is the instruction, broken by its measured column. With no Guerrilla on the map the line is a rule note, since nothing changes, and its closing "(local policy, #301; R 5.1.3)." stays whole on one line.
- **Records of an ended action** (#359's Exception 1): while the next faction decides, The Twelve's return and the Manifesto's four outcomes record 26July's Event, not the deciding faction's action. They are rule notes from the map line's place, their words kept, one paragraph each with no gap between them. Under the subtitle, a previous faction's recorded action is a rule note in the subtitle's size on the next line (`choice-subtitle-note`): "Government Passed · +3 Resources (5 → 8)" or "Government recorded Operation Only (R 2.3.4)" on card 18, "Syndicate Passed · +1 (16 → 17) (R 2.3.3)" on card 20, where the subtitle keeps "Government has N Resources".
- **Instructions** are broken where the next unit would not fit in the rows' width, as the items and notes are, so Bevy decides no break in the panel.

Their briefings list the commit the same way. Each commit has one ON COMMIT list, the rules authority's (`Preview::on_commit`), which the panel, the briefing and the seats read.
- **Which commits:** 26July's Pass on card 17, Government's Pass and Syndicate's Pass on card 18, Syndicate's Pass on card 20, Finish Assault, Finish Construct, Finish Rally and card 17's shaded Event.
- **Items:** a Resource change ("Syndicate Resources 16 → 17"), a standing it moves ("Syndicate 3 → 3 (margin -14 → -13)"), the flips, the box recorded ("Records Operation Only (R 2.3.4)", the box named as `GLOSSARY.md` names it), Eligibility ("26July stays Eligible for card 18", "Government becomes Ineligible for card 19"), and when the commit completes the card, each faction's Eligibility for the next card ("Directorio · Ineligible for card 20 · executed Rally").
- **No box for Directorio:** the match keeps none, so Finish Rally and the shaded Event list no box.
- **No list:** Directorio's Pass on card 17 and Government's Pass on card 20 are offered for inspection only, with no preview, so their briefings keep the explanation under OPTION.

Finish Assault and Finish Construct first repeat the action's DONE items. The authority's rule notes (`Choice.rule_notes`) are the tag's rules line. DONE in a tag draws as ON COMMIT does, with the tick and a solid rule. A tag's entries come in the order of their kinds: an instruction (Profit mode's SELECTION rows, whose sentences change only the selection), then DONE, then ON COMMIT, then the labelled rule notes (PURPOSE, COST, OPTION, STATUS, NEXT and the like). D's briefing frame draws no labelled entry above its list, and the step tags of `EXECUTION.md` draw theirs after it, so a labelled rule note follows the lists: its label in the tag's small capitals, its words in grey Lato Italic at the value's size and line, broken where the italic line is full (the 0577 review's item 8).

Rule notes, the panel's and every briefing's rules line, are drawn in Lato Italic (`Lato-Italic.ttf`, admitted by #358 from the same `fonts-lato` package as the other Lato faces).

## Files

- **Layout source:** `atlas-action-choice.figcraft`, copied from the #64 proposal's AC-B frames. It keeps the `Atlas` colour variables and the `Choice/*`, `Briefing/*` and `Tag/*` text styles, and has these frames:
  - **16:9 frame (6144×3456, reference ×2.7):** the action choice with Terror pinned. Its parts are named as the runtime names them. Its export is `atlas-action-choice-layout.png`.
  - **States:** Pass hovered, Rally pinned, and during Terror with the ribbon and tabs. Its export is `atlas-action-choice-states.png`, at half size.
  - **Production plates:** the exported plates, with their text removed.
  - **Kidnap die presented (16:9, added at #74's merge):** tray C composed into the AC-B panel while the die is shown. Its export is `atlas-action-choice-die.png`; `KIDNAP.md` describes it and `atlas-kidnap-tray.layout.json` records it.
  - **AC-B panel · Assault (#169):** two panels at the reference ×2.7. The left one shows Santiago and then Matanzas paid, with the map line, the two record lines and the three rows; the right one shows Assault opened with nothing paid. Their parts are named as the runtime names them. Its export is `atlas-action-choice-assault.png`, at half size. The frame was added with FigCraft CLI 0.18.1 (`storytold/figcraft@5c2a3784`); the other frames are unchanged.
  - **AC-B panel · Construct, DONE (#357):** D's first panel from `art/proposals/result-lists/result-lists.figcraft`, copied with FigCraft at card 20's two paid spaces and named as the runtime names its parts. The proposal's tick instances are replaced by the production `atlas-result-done.png`, and its list frame's left stroke by the rectangle `results-rule:done`, bound to `faction/syndicate`. Its export is `atlas-action-choice-construct.png`, at half size. FigCraft CLI 0.18.1, the build installed on 2026-11-27 from a clean checkout of `storytold/figcraft@a66bb68f` (reflog and timestamp evidence, not a recorded build); the other frames are unchanged.
  - **AC-B panel · Profit mode, ON COMMIT (#358):** a copy of the Construct DONE frame, at card 20's Profit mode on the Place Cash side with Havana's Syndicate Guerrilla selected, D's second panel: the ON COMMIT heading and list (production `atlas-result-on-commit.png` marks; the rectangle `results-rule:on-commit` filled with `atlas-result-on-commit-dash-syndicate.png` tiled at 0.1), the rule note `profit-sides` in Lato Italic, and the five Profit rows copied from the proposal and named as the runtime names them. Its export is `atlas-action-choice-profit.png`, at half size. The runtime breaks the note one word earlier than the frame ("… when Profit / is done.") to keep two words on its last line.
  - **Briefing · Profit Close, ON COMMIT (#358):** D's third panel, the briefing of Profit · Close 3 Casinos (+9), with the proposal's clock instances replaced by `atlas-result-on-commit.png`, the margin's minus as an ASCII "-", and its parts named as the runtime names them. Its export is `atlas-action-choice-profit-briefing.png`, at half size. The frame writes the faction names out; the runtime draws them as the briefing's first mention does (#60).
  - Both #358 frames: FigCraft CLI 0.18.1, the build installed on 2026-11-27 from a clean checkout of `storytold/figcraft@a66bb68f` (reflog and timestamp evidence, not a recorded build); the other frames are unchanged, and the `Atlas` variable export was reproduced byte-identical.
  - **#360 frames**, each a copy of the Assault or Construct DONE panel at the reference ×2.7, with parts named as the runtime names them and exported at half size:
    - **AC-B panel · Assault, DONE (#360):** Santiago de Cuba then Matanzas paid, the map line, DONE beside the rule `results-rule:done` bound to `faction/government`, and the rows 43.2 below; beside it the panel with nothing paid, the rows 43.2 below the map line. Export `atlas-action-choice-assault-done.png`. It replaces the #169 frame as the layout record's source; that frame stays as the record column it was.
    - **AC-B panel · paid Rally, DONE (#360):** Camagüey Province then Camagüey City paid, the rule bound to `faction/directorio`, Directorio's emblem from `atlas-victory-icon-directorio.png`. Export `atlas-action-choice-rally.png`.
    - **AC-B panel · Manifesto records as rule notes (#360):** Directorio's decision after the Manifesto, the four outcomes as grey Lato Italic notes from the map line's place. Export `atlas-action-choice-manifesto.png`.
    - **AC-B panel · The Twelve's record and Syndicate's Pass as rule notes (#360):** Government's decision on card 20, `choice-subtitle-note` under the subtitle and `twelve-record` at the map line's place. Export `atlas-action-choice-twelve.png`.
    - All four: FigCraft CLI 0.18.1, the build installed on 2026-11-27 from a clean checkout of `storytold/figcraft@a66bb68f` (reflog and timestamp evidence, not a recorded build). The file was saved under the main checkout's `art/` and moved here, reopened from here, and every export re-exported `cmp`-equal; the `Atlas` variable export was byte-identical.
- **Changes from the proposal:**
  - **Pin:** the tag frames no longer clip their content, so the pushpin is drawn whole above the tag's top edge.
  - **Example text:** the Terror and Kidnap briefings follow the owner's refinement. The Terror tag has no RESULT entry, and the example text names no province.
- **Graphics source:** `atlas-briefing.vectorcraft`, with the `pin` and `reminder-ribbon` artboards from the proposal's `briefing-eligibility-graphics.vectorcraft`. They are drawn at the reference size and exported at 3×.
- **Result marks:** `atlas-results.vectorcraft`, whose `result-done` artboard (40×40 layout units) holds D's tick, copied from the proposal's `result-markers.vectorcraft` (`result-headed-done`) in ink `#203238`, and exported at 2×. #358 added the `result-on-commit` artboard (40×40), D's clock face copied from `result-headed-will` in the same ink and exported at 2×, and four `result-on-commit-dash-<faction>` artboards (5.4×18.9), each one period of D's dash (`rule-on-commit-dash`) filled with its faction's `Atlas` colour (`faction/government` #316F9C, `faction/26july` #A72E2B, `faction/directorio` #9F770F, `faction/syndicate` #417557), exported at 10×; the Syndicate export is byte-identical to the proposal's `rule-on-commit-dash.png`. VectorCraft CLI 0.24.1, the build installed on 2026-11-27 from a clean checkout of `storytold/vectorcraft@97da102592` (reflog and timestamp evidence, not a recorded build).
- **Layout record:** `atlas-action-choice.layout.json` records each part's FigCraft `absoluteBounds` in the 16:9 frame. The native regression `native_action_choice_matches_layout_and_briefs_every_option` compares the running app with it at 3840×2160 within 2 px.
  - Its `assault` section records the Assault DONE frame's two panels (#360), translated to the 16:9 panel's place, and an item's line height. Its `rally`, `manifesto` and `twelve` sections record the other #360 frames' panels the same way; `native_paid_rally_recruits_in_both_orders_and_finishes_card_19`, the Manifesto result checks and `native_syndicate_constructs_or_passes_on_card_20_and_the_seats_follow` compare them within 2 px. `native_assault_is_chosen_on_the_map_by_space_picks_alone` compares both states with it within 2 px, and a unit test holds the runtime's constants to it.
  - Its `construct` section records the Construct DONE frame's panel, translated the same way, and an item's line height; `native_construct_lists_paid_spaces_under_done` compares the running app with it at 3840×2160 within 2 px, and a unit test holds the list constants to it.
  - Its `profit` section records the Profit-mode frame's panel and its `profit_briefing` section the briefing frame's tag, translated to the 16:9 tag's place (3400.8, 756); `native_profit_mode_and_its_briefings_list_the_outcome_on_commit` compares both within 2 px, and unit tests hold the constants to them.
- **Manifest:** `choice.sha256` admits the exports at launch. A missing or changed file refuses launch.

| Export | Source | PNG | Reference size |
|---|---|---:|---|
| `atlas-choice-row.png` | FigCraft plate (Pass row) | 1356×96 | 452×32 |
| `atlas-choice-row-active.png` | FigCraft plate (Terror row, active) | 1356×96 | 452×32 |
| `atlas-choice-pill.png`, `atlas-choice-pill-wide.png` | FigCraft status pills | 320×60, 587×60 | 106.4×20, 195.6×20 |
| `atlas-choice-commit.png`, `atlas-choice-commit-disabled.png` | FigCraft primary action | 1356×156 | 452×52 |
| `atlas-briefing-tab-{kidnap,terror}[-active].png` | FigCraft tabs | 190×78, 172×78 | 63.1×26, 57.2×26 |
| `atlas-briefing-rule.png` | FigCraft separator (also the Special Activity connector) | 1260×3 | 420×1 |
| `atlas-briefing-pin.png` | VectorCraft `pin` | 72×72 | 30×30 in the tag |
| `atlas-briefing-ribbon.png` | VectorCraft `reminder-ribbon` | 108×336 | 36×112 |
| `atlas-result-done.png` | VectorCraft `result-done` | 80×80 | 14.8×14.8 |
| `atlas-result-on-commit.png` | VectorCraft `result-on-commit` | 80×80 | 14.8×14.8 |
| `atlas-result-on-commit-dash-{government,26july,directorio,syndicate}.png` | VectorCraft `result-on-commit-dash-<faction>` | 54×189 | 2×7, repeated |

Accepted components are reused: the 26July tag plate (`atlas-victory-tag-26july.png`, stretched to content), the emblems, the panel frame and Lato.

## Limits

- **Focus mark:** keyboard focus on an option shows its outline and briefing, as hover does, and the [focus mark](FOCUS-MARK.md) (#179) is on the focused option, commit, ribbon or tab.
- **Execution panel:** during Terror the panel is the selected EX-A design (#84, `EXECUTION.md`), which reuses AC-B's rows, pills, tag, pin and commit. The die-presented frame holds the panel while the Kidnap die is shown.
- **Display:** legibility is judged at the owner's display, as [the seat reference](../../docs/agents/seat.md#the-owners-display) describes.
