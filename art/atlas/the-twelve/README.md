# The Twelve’s shaded Event

The owner selected **A · Quantities by group** for 26July’s shaded Event on *The Twelve* (card 20), in [#298](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/298). Choose a space tied for the most Guerrillas on the map. Its popover names the space, its count, the tie and the quota, then gives one quantity control per faction and face present. **If you remove** previews what returns, what stays and who controls the space. **Back** discards the selection. Only **Remove N Guerrillas** commits, and only once the quantities make a complete legal mix. The [editable FigCraft layout](the-twelve.figcraft) owns the popover design.

| Figure | What to look for |
|---|---|
| [Havana detail](havana.png) | Havana’s 4 Guerrillas tie with Camagüey Province. Half rounded up is 2. One Directorio and one Syndicate Underground Guerrilla are selected: one of each goes to Available, one of each stays, and Government keeps Control. |
| [4K map study](map.png) | The two tied spaces carry their counts on the map, and the popover sits beside Havana. |

The 1920 × 1080 map frame stands for the owner’s 3840 × 2160 display at 2×. Its background is the paid Rally design’s map crop, context for the frames drawn on it. The two Guerrilla images are artboards 5 and 7 (zero-based) of the [Available Forces VectorCraft master](../atlas-available-forces.vectorcraft). Rules derive from R 1.4.1, 5.1 and 5.2 and the third-printing playbook p. 33 in the [pinned baseline](../../../docs/research/rules-baseline-and-candidates.md).

## Implementation

`src/tabletop/popover/the_twelve.rs` implements frame “Havana A” in its 1920 × 1080 units, scaled to the window as the paid Rally popover is. Each further group adds one 67-unit row and moves everything below it down by the same amount; a space with a single group, such as Camagüey Province's four Directorio Guerrillas in the played tie, is one row shorter. A card that would not fit the map's clear area, with its rows and wrapped lines, is scaled down evenly until it does (in a 16:9 window: four or more groups, or three whose broken lines add more than 52 units), so its layout is unchanged and **Remove** stays in view.

The count with its tie, what returns and what stays are broken at a space before the frame's 440-unit width (50, 46 and 48 characters, under what the 4K captures held), and each added line moves everything below it down by one line. A broken sentence keeps at least two words on its last line, so Havana's two-Syndicate result does not leave "Control." alone (#303). The budgets break some lines that would fit. On 2026-11-30 the owner chose these budgets over a copy of the measured line breaking a sibling already implements ([#298 ruling](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/298#issuecomment-7272971890)), and recorded the extraction as #335.

The fills and text use the nearest `Atlas` palette variables (`ink`, `ink-secondary`, `paper`, `desk`, `rule`, `action/primary`); the layout’s literal colours differ from them by a few levels. The title uses Noto Serif Display Bold and the rest Lato. Bevy draws that face two units higher in a box than FigCraft does, so the title's box sits at y = 60 instead of the frame's 58, and its glyphs fall where the export draws them (#303). The paper carries the frame's one-unit ink outer rule. The quota sum, the steppers' marks, the value and the two buttons' words keep the export's insets: the sum ends 18.5 units inside its field, and the others are centred in boxes narrowed so they fall a few units left of centre, where the export sets them.

While 26July chooses the space, each tied target carries Map A's callout, "<space>   ·   <count>", above its Atlas label: 37 units high, a one-unit ink rule, Lato Bold 18 starting 10 units in and 6 down, and the export's Havana box ending 20.5 units after its words (the export sizes each box by hand). The space whose popover is open has the selected style, ink with paper words; the others are paper with ink words. The export sizes each box by hand: Camagüey Province's callout is 460 pixels at 4K, 12 narrower than the export's 472, beyond the two-pixel tolerance, while its words and insets match. The callouts follow the table's camera.

Map A places the popover below the selected space with both callouts in view. At the table's default 4K view no full-size placement keeps both callouts in view, so the table opens it at its usual place beside its space, where Havana's popover covers Camagüey Province's callout and ring. The owner kept that placement on 2026-11-30 ([#298 ruling](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/298#issuecomment-7273312033)).

## Reproduce the figures

[`design.jsonl`](design.jsonl) holds the FigCraft commands of the selected frames, as #298 records them. From a scratch directory, with `repo` set to the checkout:

```sh
cp "$repo/art/atlas/the-twelve/design.jsonl" .
git -C "$repo" archive 2c840a46468044b30c22de864033f0b85b210b72 art/atlas/atlas-available-forces.vectorcraft art/atlas/paid-rally/rally.figcraft | tar xf -
unzip -p art/atlas/paid-rally/rally.figcraft images/9067206c0e715ee12f34e0f2a5fcc06d607e7961293e53a88563c841dd5bf51d > map-reference.png
vectorcraft-cli convert art/atlas/atlas-available-forces.vectorcraft directorio.png --artboard 5 --scale 1
vectorcraft-cli convert art/atlas/atlas-available-forces.vectorcraft syndicate.png --artboard 7 --scale 1
figcraft-cli run design.jsonl --out the-twelve.figcraft
figcraft-cli export the-twelve.figcraft --node 'Havana A' --scale 1.5 -o havana.png
figcraft-cli export the-twelve.figcraft --node 'Map A' --scale 2 -o map.png
```

The exports’ SHA-256 are `8a9ac8c7330ed2e4205dc48e96b62e799ba4f320687060d41d6b3dbc4820f235` (`havana.png`) and `28592a1ffd21b6c15edbed43775d376ec665c9a86bd1d4f4310fd20340ff0ac7` (`map.png`), as #298 verified. The committed files were produced this way on 2026-11-30.

The authoring CLIs were FigCraft 0.18.1 and VectorCraft 0.24.1, the builds installed on 2026-11-27 from clean checkouts of `storytold/figcraft@a66bb68f` and `storytold/vectorcraft@97da102592` (inferred provenance). Cargo's install registry installs both from those checkouts, each checkout's reflog reached its commit minutes before its binary's modification time, and neither checkout has moved or is dirty since. This is reflog and timestamp evidence, not a recorded build. On 2026-11-30 the same binaries reran the procedure above: both exports matched the hashes above, and `the-twelve.figcraft` matched the committed file byte for byte.
