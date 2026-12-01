# Casinos

The owner chose **C · Separate actions** and **A · Stacked coins** on 2026-11-26 for [spec #215](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/215). The same solid green Casino disc serves both map states. Only the open face carries gold. Closed Casinos and the Available Forces ledger use plain green. This follows the two faces in R 1.4.4. The written state and quantity remain visible in the piece popover.

## Layout

[The editable action layouts](atlas-casino-actions.figcraft) contain the C frame and the two alternatives from the owner's selection round. [The gold review](atlas-casino-gold-review.figcraft) shows C with the selected VectorCraft graphic and the existing mesh at Home-camera scale. The [layout bounds](atlas-casino-actions.layout.json) come from C's anchor (node 57), piece card (58), Close and Return buttons (68 and 72), at 1.6875 display pixels per reference pixel. The 3840×2160 native comparison uses a 2-pixel tolerance for the button rectangles and the anchor's height relative to the card. The card follows the selected group's map position and stays inside the map. The Atlas focus mark follows each reachable action.

C first showed the shared Control and open count above the two individual outcomes and buttons; since spec #353 each action lists its whole result ([Result lists](#result-lists-362)). A stepper above the preview adds room when the selected group has more than one piece. Additional local consequences or refusal reasons extend the appropriate part of the card. A closed group has a single return control. The renderer uses the existing Atlas card, rules, stepper, commit and outline plates.

Both FigCraft documents retain the inspected [redacted table reference](../proposals/issue-200/ctx-card18-government.jpg) with SHA-256 `53f83e3c6628036023350d9ed7500eb5012df4327f6994b48733d4a980bc2eae`. The review's four stage images crop Pinar del Río and its Casino. Both sources are byte-for-byte copies of the selected local originals, including the redacted context. Their SHA-256 values are `c092edf926caf6e7479024c10498abb6b8faeb9bac39741f9ab6e13f89e3051f` (action layouts) and `d0d27c5ef57052e0c8c86e2f880a981a7336b928e655809c5311e7a0b629593a` (gold review).

FigCraft CLI 0.18.1 reopened and exported both selected frames during review repair. Its binary SHA-256 is `41b5b2a651103b0ecde2aa37805bab80c0180d2b7259c5c46197386216d7f958`. The [editor records](../../docs/agents/art-tools.md#installed-tools-and-recovery) associate this installed build with `storytold/figcraft@5c2a378494df9e8c6dec9da117e9b63d49633fda` by checkout, reflog and binary timestamp. The original authoring version is unrecorded.

### Result lists (#362)

Layout C draws its results as D · Ruled headings ([HIGHLIGHTS.md](HIGHLIGHTS.md#result-lists-d--ruled-headings-362)), in the frame "C · Separate actions, D lists (#362)" beside C in [the action layouts](atlas-casino-actions.figcraft), exported as `atlas-casino-actions-lists.png` at 2×:

- **What the card lists:** each action's own ON COMMIT list (`Preview.on_commit`), whole and in the authority's order, above its button: the Casino closed in place, or returned to Available, then the change of Control and the standing. A change both commits make is listed under both, since one commit's list is never split or merged with another's (the final review's S2); until that review the frame and runtime stood the shared items once above the actions. What stays as it is is a rule note: Control kept, the open Casinos unchanged, a closed piece that stays, and the Construct options after Done.
- **Sizes, in the frame's reference units:** a list's heading ("ON COMMIT", Lato Bold 10 small capitals, letter spacing 0.8, `ink-secondary`) on its own 14-unit line; each item in Lato 13 ink, 26 in from the inset, on the captions' 17-unit pitch, broken where its next unit would not fit the 300-unit column; its clock mark, 13 square, 8 in and 1.5 below the item's top; the rule, 2 wide at the inset, Syndicate's authored dash every 7 units. Rule notes are Lato Italic 13 in `ink-secondary`, broken in the 326-unit column.
- **Places:** the shared block starts at 66 (with the stepper's 34 below it when there is one) and holds only rule notes, empty for Pinar del Río's open Casino; each divider stands 14 below the block above it; an action's block starts 10 (Close) or 11 (Return) below its divider and its button 7 or 6 below the block; Cancel stands 12 below the last button and the card ends 31 below Cancel.

The [layout bounds](atlas-casino-actions.layout.json) record the card and buttons in 4K pixels and, under `lists`, the frame's headings, rules, marks, first items and notes in reference units; `native_casino_management_compares_pinar_and_keeps_the_payment` compares them within 2 pixels, text on its left and top. FigCraft CLI 0.18.1, the build installed on 2026-11-27 from a clean checkout of `storytold/figcraft@a66bb68f` (reflog and timestamp evidence, not a recorded build); C and the two alternatives are unchanged.

The final review of spec #353 redrew the D frame to the runtime with the same build: each action's whole list (three items under Close, three under Return), the return item broken "returns / to Available" as the runtime breaks it, the footer "0 Resources · no Profit" at (170, Cancel's top) in Lato 11 `ink-secondary`, and the runtime's open-Casino icon (`atlas-casino-open.png`) in place of the frame's earlier graphic. The card is 396 tall. The file was saved under the main checkout's `art/`, moved here, reopened from here, and its export re-exported `cmp`-equal; so the SHA-256 given above for the action layouts is that of the selected original, not of this file.

## Graphics and admission

[The editable VectorCraft original](atlas-casino-faces.vectorcraft), SHA-256 `15247882e5782141f73f7ac88e66e8528430a5587a3a41180fba3af8e20cf8d3`, stores all three marks, the three open-piece icons and the plain piece. The runtime consumes the selected design's exports byte for byte.

VectorCraft CLI 0.24.1 reproduced all three runtime PNGs byte for byte during review repair. Its binary SHA-256 is `436394af2a820f9b6b38f774c28363ba3fff1e22132578643b9e92ab16698ba3`. The [editor records](../../docs/agents/art-tools.md#installed-tools-and-recovery) associate this installed build with `storytold/vectorcraft@88f5ece15be88c335994e730c73832daabaa685c` by checkout, reflog and binary timestamp. The original authoring version is unrecorded.

| Runtime file | Original artboard | PNG | Launch manifest |
|---|---|---|---|
| `atlas-casino-gold.png` | A - Stacked coins | 256×256 | `runtime.sha256` |
| `atlas-casino-open.png` | A - Open Casino | 300×183 | `runtime.sha256` |
| `atlas-casino-plain.png` | Closed or in supply | 300×183 | `available-forces.sha256` |

The mark uses a transparent plane 0.21 wide atop the existing 0.30 diameter disc. The popover places either icon in C's 36×22 reference-pixel rectangle. The Available Forces ledger places the plain icon in [its established cell](AVAILABLE.md).
