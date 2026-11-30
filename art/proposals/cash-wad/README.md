# Cash on the map

When a piece holds Cash, a wad of bills hovers clear of it and bobs, rather than lying under it as on the physical board. The owner gave that direction and asked for a wad like the Cash token's, in 3D. On 2026-11-30 the owner selected **D · Floating brick**, a merge of A and B. This record and the spec that follows it carry the selection.

## Selected: D · Floating brick

[![D turnaround](turnaround.png)](turnaround.png)

[The turnaround](turnaround.png) is the modelling reference. It shows front, back, left and right, with the top (the bill face) and a two-Cash stack as extra views, all orthographic at 1,000 px per map unit beside a Guerrilla for scale.

- **Brick:** 0.200 × 0.045 × 0.085 map units (x × y × z, Bevy y-up), edges bevelled 0.004.
- **Band:** a tan paper band 0.040 wide wraps the long axis at the centre, 0.002 proud.
- **Faces:** the top and bottom carry the bill face: a border, two oval portraits, four corner numerals. The long sides and the ends show paper-edge lines.
- **Colours:** the [Cash token's](../../atlas/TOP.md): bill `#6aa56a`, side `#3d7347`, edge lines `#8cbf88`, rim `#2c5a3a`, band `#ecdcae` with `#b39b5c`.
- **Motion:** one glTF loop of 4.8 s with the last key equal to the first, authored like the [Terror bell](../../atlas/TERROR.md).
  - Bob ±0.04 on y, two cycles; sway ±6° about z, one cycle.
  - At mid-bob the underside is 0.170 above the holder's top.
  - The brick rests level; the sway supplies its lean, so it reads from any orbit angle.
  - Stacked bricks move as one.
- **Arrival:** a piece holding Cash is its own group with its own count. The holder splits from its group as a split Guerrilla does today, then the wad fades in from 0.06 higher ([storyboard](receiving.png)). Departure rises 0.06 while fading out.
- **Checks:** the [animated mesh checks](../../../docs/agents/art-tools.md#animated-mesh-checks) apply before the owner sees the model.

[D at gameplay size](concept-d.png) shows the close-up and the Havana crop at the size the owner's 4K display draws it.

## The alternatives shown

[![Concepts A, B and C](concepts.png)](concepts.png)

- **A · Banded brick:** the token in 3D, level above the piece.
- **B · Tilted face:** the brick tipped toward the home camera so its bill face shows more. From any other orbit angle it would show its edge.
- **C · Rolled wad:** a roll of bills with the band. The owner rejected it because it "looks like green cigars".
- **D:** A's brick and stacking with B's full bill face and a sway instead of a fixed tilt.

The close-ups are drawn at 700 px per map unit. The crops are the [paid Rally 4K study](../../atlas/paid-rally/map.png) with each wad at the app's scale, over Directorio's Guerrilla and Government's Troops in Havana. There a piece is about 25 px wide.

## Files and provenance

- `cash-wad-concepts.vectorcraft`: artboards A, B, C and D; `closeup-*.png` are its artboard exports, `sprite-*.png` the wads alone.
- `cash-wad-turnaround.vectorcraft`: the six views; `turn-*.png` are its artboard exports.
- `cash-wad-board.figcraft`: the frames "Cash wad concepts" (`concepts.png`), "Receiving Cash" (`receiving.png`), "D floating brick" (`concept-d.png`) and "D turnaround" (`turnaround.png`). Each embeds its images.
- **Editors:**
  - VectorCraft CLI 0.24.1, the build installed on 2026-11-27 from a clean checkout of `storytold/vectorcraft@97da102592`.
  - FigCraft CLI 0.18.1, installed on 2026-11-27 from `storytold/figcraft@a66bb68f7e`.
  - Both are reflog and timestamp evidence, not a recorded build; on 2026-11-30 neither checkout had moved or was dirty.
