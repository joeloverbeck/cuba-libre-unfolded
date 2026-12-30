# Card action record

The owner selected **refined C** for the Sequence of Play on Alberto Bayo. Read the upper roster to see the printed faction order, starting Eligibility and live role ribbons. Read down the lower section to see who took each completed card action. Keeping names out of fixed action badges gives both the faction and its actual action room to be read in full.

## Reading the record

Before the first completed action, the record may show a brief empty-state message. Leave the space for action rows empty until a faction completes its action.

Each row names the faction and action, including a Pass. “Terror with Kidnap” occupies one row. A transfer, the Kidnap roll or a free Rally granted by an Event belongs to its parent action. The [decision panel](../CHOICE.md) shows a decision still in progress. An Event row identifies the card and the chosen side where applicable. When Eligibility is adjusted, the upper heading names the preview card and spells out each faction’s status. The completed card keeps its record until the host advances.

The player can inspect a row by pointer or keyboard to see the full Sequence of Play category and what it allowed the following faction to do. Current choices and their rules remain in the decision briefings. This preserves the rule explanation previously found on the three action boxes. The [existing track](../ELIGIBILITY.md) describes the running build.

- [Mixed actions, 1920 × 1080](mixed-actions.png) compares an Operation Only with an Operation + Special Activity, then shows the shaded Event settling the latter history. After Terror with Kidnap, Directorio and Government Pass in turn, leaving Syndicate the 2nd Eligible choice. The three panels occupy 392 × 430, 392 × 514 and 392 × 573 pixels at the owner's display scale. The record grows down from the same position.
- [Inspecting an action, 3840 × 2160](inspecting-action-4k.png) shows the explanation for Terror with Kidnap at table scale. The island is the existing [placement crop](../../proposals/main-view-cards/context-island.png). The diagrams illustrate R 2.3.3, 2.3.4 and 2.3.7 and the card 17 text on p. 33 of the [pinned playbook](../../../docs/research/rules-baseline-and-candidates.md#controlling-sources-and-custody).

## Reproduce the exports

The [FigCraft layout](card-action-record.figcraft) owns the frame geometry, Atlas colour variables and text styles. It embeds the island crop, faction emblems, role and Eligibility marks, header, leader and the [inspection field](inspected-row.png) authored in [VectorCraft](action-row.vectorcraft). From this directory with Lato and Noto Serif Display installed, export into a scratch directory and compare the results:

```sh
out=$(mktemp -d)
vectorcraft-cli run --in action-row.vectorcraft --scale 2 --export "$out/inspected-row.png"
figcraft-cli export card-action-record.figcraft --node 'Mixed actions · 1:1 panels' -o "$out/mixed-actions.png"
figcraft-cli export card-action-record.figcraft --node 'Inspecting the 26July action · 3840 × 2160' -o "$out/inspecting-action-4k.png"
for image in inspected-row.png mixed-actions.png inspecting-action-4k.png; do
  cmp "$image" "$out/$image" || exit 1
done
```

All three reproduced byte for byte with FigCraft CLI 0.20.0 and VectorCraft CLI 0.25.3. The installed binaries matched the release binaries in the respective editor checkouts. Their reflogs and binary timestamps place FigCraft at `fd7bd3bd2` and VectorCraft at `fb75ca1034` at build time (inferred revision provenance). These are design exports. Native layout, keyboard interaction and readability are verified when the game implements the design.
