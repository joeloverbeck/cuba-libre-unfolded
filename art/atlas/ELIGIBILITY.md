# Eligibility indicator

The owner selected **EL-A, Sequence track** in #68 ([selection on #58](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/58#issuecomment-6940684089)), from the [#64 proposal](../proposals/issue-64/README.md). #70 built it. The unselected EL-B and EL-C stay proposals.

For the Alberto Bayo Event work the owner selected [refined C, the card action record](card-action-record/README.md) (PR #499), implemented in #502 across all reachable cards. The active Sequence of Play panel uses refined C below; the older EL-A track plates and layout record remain admitted for provenance until retired.

## What refined C shows

The panel lies over the sea west of the island at `(101.25, 300)` on the owner's 3840×2160 display (`392` px wide, growing downward from `430` px with completed actions, inside `area:sequence-of-play` in [MAIN-VIEW.md](MAIN-VIEW.md)). It reads only the observation's Eligibility and committed action fields: the presentation derives nothing.

- **Header:** the ruled `CARD <n> · SEQUENCE OF PLAY` strip (`atlas-eligibility-header.png`).
- **Upper roster (`Roster plate`):** titled `CARD ORDER · STARTING ELIGIBILITY` while the card is open. Lists all four factions in printed card order (R 2.3.2), each with its number, emblem, name, starting Eligibility mark (`atlas-eligibility-eligible.png` / `atlas-eligibility-ineligible.png`), and live role ribbon (`1st` / `2nd`) on the active Eligible factions (bold names; ribbons clear as factions complete actions).
- **Card-end settlement:** when Eligibility adjusts (R 2.3.7), the upper heading becomes `CARD <preview> · STARTING ELIGIBILITY`, the roster adopts the upcoming card's printed order, role ribbons clear, and each row spells out `Eligible` or `Ineligible` beside its mark.
- **Lower chronological record (`CARD <n> · ACTION RECORD`):** starts with empty row space (`No completed actions yet.`) before the first completed action, and appends one row per completed faction action in chronological order (including each Pass, single-row compound actions such as `Terror with Kidnap`, and two-line Event rows naming the card and chosen side where applicable). Kidnap rolls, Resource transfers and free Rally grants stay with their parent action; pending choices stay in the execution panel. The completed card's record stays visible until the host advances, and the next card starts empty.
- **Pointer and keyboard inspection:** every completed action row is a hover target and a `Tab` stop (`eligibility:action:0`, `eligibility:action:1`, …). Pointer hover or keyboard focus highlights the row with `card-action-record/inspected-row.png` (admitted by `card-action-record.sha256`, 696×74 at 2×) and opens the detail tag beside the panel with `atlas-status-leader.png`, showing the action heading, full Sequence of Play category, rule citation and what it allowed the following faction to do. Current decision briefings remain in the decision panel.
- **Palette:** `card-action-record/card-action-record.figcraft` exports `atlas-card-action-record.variables.json` (`palette-sources.sha256`), adding `frame-rule` (`#899793`) alongside `paper`, `ink`, and `ink-secondary` in `src/tabletop/palette.rs`.

## Prior EL-A files (provenance)

- **Layout source:** `atlas-eligibility.figcraft`, copied from the #64 proposal's EL-A frames (FigCraft CLI 0.18.1). It keeps the `Atlas` colour variables and the `Indicator/*` and `Hover tag/*` text styles, and has three frames:
  - **16:9 frame (6144×3456, reference ×2.7):** the track after End Terror with Kidnap, with the Operation + Special Activity box's tag. Its export is `atlas-eligibility-layout.png`.
  - **States:** the opening (unchanged all through Terror), after Pass with the Pass tag, and after Operation Only with its tag. Its export is `atlas-eligibility-states.png`, at half size.
  - **Production plates:** the two panel heights and the occupied box, with their text and graphics made transparent so the auto layout keeps its sizes.
- **Changes from the proposal:** the proposal's other alternatives and its action-choice page are removed. Its hidden layers are deleted, and every part is named as the runtime names it. The after-Pass Directorio ribbon, which showed the 1st ribbon under a "tag-2nd" name, is renamed to its role.
- **Graphics:** the six VectorCraft graphics are the proposal's exports from `../proposals/issue-64/briefing-eligibility-graphics.vectorcraft`, byte for byte (drawn at reference size, exported at 3×). `tests/integration/eligibility.rs` checks this.
- **Layout record:** `atlas-eligibility.layout.json` records each part's FigCraft bounds in the 16:9 frame, for all four states and the tag. The native regression `native_eligibility_indicator_matches_layout_in_every_state` compares the running app with it at 3840×2160, within 2 px. The record was read from the saved document by an editor-side script kept with the #70 evidence.
- **Manifest:** `eligibility.sha256` admits the nine runtime files at launch. A missing or changed file refuses launch. For saves, see [launch admission](README.md#launch-admission).

| Export | Source | PNG | Reference size |
|---|---|---:|---|
| `atlas-eligibility-panel-open.png` | FigCraft plate (the opening's panel) | 696×1141 | 232×380 |
| `atlas-eligibility-panel.png` | FigCraft plate (once an action is recorded) | 696×1152 | 232×384 |
| `atlas-eligibility-box-occupied.png` | FigCraft plate (occupied box) | 630×90 | 210×30 |
| `atlas-eligibility-header.png` | VectorCraft `track-header` | 600×90 | 212×30 |
| `atlas-eligibility-tag-1st.png`, `-tag-2nd.png` | VectorCraft `tag-1st`, `tag-2nd` | 156×66 | 36×15 |
| `atlas-eligibility-eligible.png`, `-ineligible.png` | VectorCraft `mark-eligible`, `mark-ineligible` | 54×54 | 14×14 |
| `atlas-eligibility-vacant.png` | VectorCraft `slot-vacant` | 120×120 | 20×20 |

Accepted components are reused: the faction emblems, the top-display tag plate (`atlas-top-tag.png`, stretched to content), the status leader, the briefing rule and Lato. `atlas-eligibility-ineligible.png` is admitted so that an Ineligible flag in the observation would show; nobody is Ineligible on card 17.

## Limits

- **Italic:** the "acted" note, the Ineligible note and the tag's last line are italic in the layout. The runtime draws them in Lato Regular. Lato Italic is admitted since #358, but spec #353 left this tag unchanged.
- **Tag text:** the layout's tag text is example content. The runtime's wording follows the observation. It adds "Government is now 2nd Eligible" to the Pass tag, and labels the zero-space reading as local policy in the Operation Only tag. Inline emblems follow #60's first-mention rule, so the body can wrap one line longer than the layout.
- **Other aspects:** foundation 4 requires only the 16:9 frame. At 3:2 (1920×1280), the camera frames Cuba wider. The track then covers Pinar del Río's pieces, and its boxes take their hover. #70 records this as an open limit with a capture; it does not invent a 3:2 layout.
- **Keyboard:** the boxes are reached by pointer through the seat (point and activate). Tab does not reach them, as it does not reach the top display's hover targets.
- **Display:** legibility is judged at the owner's display, as [the seat reference](../../docs/agents/seat.md#the-owners-display) describes.
