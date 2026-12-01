# Results as lists: done and on commit

On 2026-12-01 the owner photographed the closing playtest of the Syndicate Construct with Profit work (#343, PR #350). In the decision panel and the briefing tags, the results of an action are lost among other text:

- **Construct:** the paid-space records look like the instruction above them and almost touch the first option row.
- **Profit mode:** the records sit between the instruction and two rule notes, all in the same ink.
- **Profit · Close:** the result preview is a single run-on paragraph of "·"-joined effects.

The owner asked for a marker that separates results from instructions and notes throughout the app, with different marks for what an action has done and what a commit will do. This round offers three treatments, A, B and C, and D, a merge of them that the owner asked for after seeing the three. Each frame shows the same three places at 3840×2160 (open the PNG at its original size to judge the type):

1. Construct after paying Santiago de Cuba and Pinar del Río.
2. Profit mode on its Place Cash side with Havana selected.
3. The briefing of **Profit · Close 3 Casinos (+9)**.

| Treatment | Frame | Done | On commit |
|---|---|---|---|
| A · Pips | [a-pips.png](a-pips.png) | filled disc | ring |
| B · Ledger | [b-ledger.png](b-ledger.png) | filled square in a tinted block ruled in the acting faction's colour | open square in a dashed, untinted box |
| C · Headed | [c-headed.png](c-headed.png) | tick under a DONE heading | clock face under an ON COMMIT heading |
| D · Ruled headings | [d-ruled-headings.png](d-ruled-headings.png) | tick under DONE, beside a solid rule in the acting faction's colour | clock face under ON COMMIT, beside a dashed rule in that colour |

[![A · Pips](a-pips.png)](a-pips.png)
[![B · Ledger](b-ledger.png)](b-ledger.png)
[![C · Headed](c-headed.png)](c-headed.png)
[![D · Ruled headings](d-ruled-headings.png)](d-ruled-headings.png)

- **A · Pips.** The quietest: it adds no height, and its discs echo the pieces and markers on the board. Done and on commit differ only by fill: the disc is about 12 px across at 3840×2160 and the ring about 10 px, so in a long list each mark has to be read.
- **B · Ledger.** The strongest grouping: a solid tinted block reads as settled and a dashed box as not yet, before any word is read. The rule ties a record to the faction that acted. The tinted block suggests a ledger page; the dashed box looks more like a form than anything on the table. Each block adds about 14 px of padding, and the boxes sit close to the option rows, which are boxes too. A tag or popover without an acting faction would need a neutral rule colour.
- **C · Headed.** Words name each list and the marks repeat them. It adds no new style: it uses the briefings' small-capital labels (PURPOSE, COST, RESULT), with RESULT renamed ON COMMIT, so it keeps the Atlas desk's existing tone and adds nothing period-specific. Each heading costs a label line, about 25 px. The clock replaced an arrow drawn first, because the arrow inside every change ("4 → 3") made it ambiguous.
- **D · Ruled headings (merge).** Each part comes from the alternative where it worked best:
  - From C, the headings: the eye finds the results by a word and knows their kind before the first item.
  - From B, the grouping, reduced to a bare rule. Each list becomes one shape at the edge of vision, tied to the faction that acted. Without B's tint and box, a result no longer looks like an option row.
  - From C, the tick and clock. They show where each item starts when a line wraps, and they separate done from later more clearly than A's fill alone.
  - Left out: A's ring and B's open square, which can read as a radio button and a checkbox, both controls.
  - Atmosphere: the faction-coloured rule reads like an annotation in a faction's ink; otherwise it keeps C's existing tone.
  - Costs: a label line per list, about 25 px. The ON COMMIT rule repeats an authored dash (`rule-on-commit-dash.png`) along its length, drawn here in Syndicate's colour, so the application needs one per faction or a tint. In a briefing, that rule runs beside the plate's own faction bar.

**Common to all four:**
- The instruction keeps the grey line above the results.
- The results come next, one effect per line: the briefing's "At once: … · …" paragraph becomes a list.
- Rule notes follow in grey italic, the style of the briefings' rules line.
- The last line before the option rows, a result or a rule note after the results, sits 43.2 layout units above the first row instead of 10.8. That is 16 reference px instead of 4, or 27 px instead of about 7 at 3840×2160.
- List items start with a capital and drop the runtime's "At once:", and the minus is typographic ("−24"; the runtime prints "-24"). Otherwise the sample texts are the runtime's wording for this state.

Layout units are the frames' units, reference ×2.7 as in AC-B. The pixel figures are layout units × 0.625, the scale of every export here; none was measured on the native application.

## Sources and exports

- **Markers.** [`result-markers.vectorcraft`](result-markers.vectorcraft) holds the six markers, one 40×40 artboard each, in ink `#203238`. Its artboards export, in order: `marker-pips-done.svg`, `marker-pips-will.svg`, `marker-ledger-done.svg`, `marker-ledger-will.svg`, `marker-headed-done.svg` and `marker-headed-will.svg`. VectorCraft prefixes each export with the document name; the files were renamed after export. A seventh artboard, 5.4×18.9, holds one period of D's ON COMMIT rule: a 10.8-unit dash in Syndicate's `#417557` and an 8.1-unit gap. It exports `rule-on-commit-dash.svg`, and `rule-on-commit-dash.png` at scale 10.
- **Layout.** [`result-lists.figcraft`](result-lists.figcraft) imports those SVGs as six components and holds the four 6144×3456 frames, at the AC-B reference ×2.7 scale of `art/atlas/atlas-action-choice.figcraft`. Each PNG is its frame exported at scale 0.625. Every panel and tag is text in FigCraft, with styles copied from that layout's Assault panel and briefing tag. The emblem, tag plate and pin are the accepted `atlas-victory-icon-syndicate.png`, `atlas-victory-tag-syndicate.png` and `atlas-briefing-pin.png`. D's dashed rules are rectangles tiling `rule-on-commit-dash.png` at scale 0.1. The page also holds the marker components below the frames. The file also embeds three images that no layer uses, `atlas-victory-tag-26july.png`, `atlas-victory-icon-government.png` and `atlas-victory-icon-directorio.png`. They came with the copied AC-B panels; FigCraft 0.18.1's command list, filtered for "unused", offers no command that removes them.
- **Tools.** FigCraft CLI 0.18.1 and VectorCraft CLI 0.24.1, installed on 2026-11-27 from clean checkouts of `storytold/figcraft@a66bb68f` and `storytold/vectorcraft@97da102592` (reflog and timestamp evidence, not a recorded build; neither checkout had moved or was dirty on 2026-12-01).
- **Reopening.** Both sources were reopened from this folder after the move and exported again under the write root. `cmp` found all twelve exports identical to the files here: the four frame PNGs, the seven SVGs and the dash PNG.
- **Private material.** No capture or card art is embedded.

## Selection

On 2026-12-01 the owner selected **D · Ruled headings** ("D is perfect") in the session that drew it, before merging [#352](https://github.com/joeloverbeck/cuba-libre-unfolded/pull/352). A, B and C stay here as unselected alternates.

The owner decided the production scope: D's result lists, marks and style apply to result information throughout the entire interface, wherever warranted, not only to the three places drawn here.

The exports here are proposal files, and the application uses none of them. Foundation 4, "Layout authority", governs how production obtains the values.
