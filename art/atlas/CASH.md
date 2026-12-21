# Cash wad

The owner selected **D · Floating brick** on 2026-11-30 ([selection record](../proposals/cash-wad/README.md)). A piece holding Cash carries a wad of bills that hovers clear of it and bobs, in the Cash token's colours ([TOP.md](TOP.md)). One wad stands over each holder; a holder with several Cash shows a stack, one brick per Cash.

## Files

- **Source:** `atlas-cash-wad.blend` is the editable source, scene `Cash_Wad`. Collection `Cash_Wad` holds what ships: the root empty **Cash wad**, its animated child **Cash wad float**, and the float's four children **Cash brick 1** to **Cash brick 4**, which share the mesh **Cash brick** and its material **Cash bills**. Collection `Preview` holds a Guerrilla-sized holder, a camera and a sun for authoring previews; it is not exported.
- **Textures:** `atlas-cash-wad-textures.vectorcraft` is the editable atlas, one 512 × 512 px artboard; `atlas-cash-wad-textures.png` is its export, which the `.blend` reads by a relative path and the GLB embeds. Its cells, in pixels from the top left: the bill face (8, 8, 480 × 204), with a rim, a light and a dark border, two oval portraits and four corner numerals; the long side (8, 224, 480 × 108) and the end (8, 344, 204 × 108), each with four paper-edge lines; the band (232, 344, 96 × 160), tan with a darker stripe along each edge. The ground between cells is the rim colour, which the bevels sample.
- **Runtime export:** `atlas-cash-wad.glb` ships:
  - one scene, whose one root node is **Cash wad**;
  - one animation, `Cash_Wad`, with two linear channels on **Cash wad float** (translation and rotation), 121 keys from 0 to exactly 4.8 s, the last key equal to the first;
  - one mesh, one material and the embedded PNG atlas; no cameras, lights or extras;
  - node names that never equal a space id, so region binding cannot claim them.
- **Admission:** `cash.sha256` lists the GLB, so a missing or changed wad refuses at launch like the Terror bell. It does not change what a save records.

## Construction

Blender 5.3.0 built the wad through its Python API, driven through the Blender MCP as an external editor. VectorCraft CLI 0.24.1, the build installed on 2026-11-27 from a clean checkout of `storytold/vectorcraft@97da102592` (reflog and timestamp evidence, not a recorded build; on 2026-11-30 the checkout had not moved and was clean), authored the texture atlas. No generator script is part of the repository.

Sizes are map units, Bevy y-up (Blender's z is up; the glTF export converts).

- **Brick:** a box 0.200 long (x), 0.045 thick (y) and 0.085 deep (z), every edge bevelled 0.004 in two segments. Its flat faces are mapped by their direction: top and bottom to the bill face (the portraits read from the camera's side), the long sides to the side cell, the ends to the end cell. The bevels sample the rim colour.
- **Band:** a box 0.040 wide round the brick's centre, 0.002 proud on the four long faces, joined into the brick's mesh on purpose. Its outer faces take the band cell; its two edges show the darker stripe.
- **Stack:** brick *k* (from 0) sits 0.010 × *k* along x, 0.050 × *k* higher, and turned 6° × *k* about the vertical. The selected turnaround asks for "one brick thickness higher"; with the band 0.002 proud above and below, one bare thickness (0.045) puts each band into the next brick, so the pitch is the banded thickness 0.049 plus 1 mm of clearance.
- **Motion:** only **Cash wad float** moves, so a stack moves as one. Its rest height puts brick 1's underside 0.170 above the root (the holder's top), the band's 0.168. It bobs `0.04 · sin(2π · 2t / 4.8)` on y, two cycles, and sways `6° · sin(2π t / 4.8)` about z (the depth axis), one cycle; the loop starts at mid-bob and level. Every frame 0–120 at 25 fps is keyed, frame 120 with frame 0's values; the export samples each frame (`export_animation_mode='SCENE'`, one clip, `frame_end = 120`).

## Runtime

- **Holders on the map** (the placement proposed under #343's correction 3). The map has one slot per faction, kind and face, so a holder takes no slot of its own. A group with holders is drawn as several groups along the map's x axis from its slot, 0.36 world units apart (a piece, its count roundel and a gap): first the pieces holding no Cash with their count, then each holder as its own group with a count of 1, in the order the rules authority records them. A group whose every piece holds Cash puts its first holder on the slot. This is the storyboard's panel 4 (the holder beside its group), not a new direction. In Havana's crowded played position the holders stay inside the city; a holder of an outer group can reach the city's rim, as the incumbent's outer groups already do ([OCCUPANCY.md](OCCUPANCY.md#played-checkpoint)).
- **The wad:** each holder spawns the scene beneath an entity named `<holder> Cash`, standing on the holder's top and scaled with the pieces (`PIECE_SCALE`), so the turnaround's proportions to the piece hold. It shows bricks 1 to *n* for *n* Cash and hides the rest. Hover and the seat walk up to that entity from what the pointer hits; it carries `SpaceTarget` and the holder's name.
- **What answers the pointer:** a still, undrawn box round everything the shown bricks reach over the loop, for 1 to 4 bricks, besides the bricks themselves. With only the bobbing bricks, a still pointer at a wad's edge lost it and the space's tag closed ([#707](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/707)). The box lets the pointer through, so a click beside the bricks reaches the map; the bricks block it, as pieces do. The box moves with the wad's root as a wad arrives and departs. A change to the model's size, stack or motion needs the boxes measured again: a library test in `src/tabletop/cash.rs` compares them with the shipped GLB.
- **Animation:** as the Terror bell's: a PostUpdate system pauses each wad's glTF player and seeks (clock + phase × 4.8 s) modulo the clip's length. The phase is a fixed hash of the holder's name, so a wad keeps its place in the loop while other holders come and go, and the development seat's manual clock drives it exactly as desktop time does.
- **Arrival:** when a committed decision gives a piece Cash, the new holder splits from its group with the split Guerrilla's timings: it fades in while rising 0.24 above the group's slot (0.18 s), crosses to its own place (0.35 s) and lands (0.2 s). Then the wad fades in from 0.06 (scaled) above its rest and settles over 0.5 s, eased. A holder that was its group's only piece does not split; its wad fades in at once.
- **Departure:** when a committed decision leaves a holder with no Cash, its wad rises 0.06 while it fades out over 0.5 s.
- **Reopening:** a launched or reopened position, and a prepared rule fixture, draws every wad at rest; nothing replays.
- **Hover:** over a holder or its wad, the space's tag adds one row below its others, on the reason row's authored plate ([STATUS.md](STATUS.md)) in its text style: "*Owner* owns *n* Cash · *Kind*", with the holder's number when its group has several, the owner drawn as its emblem.
- **Seat:** `table.wads` reports each wad, `table.status.cash` the tag's row ([seat.md](../../docs/agents/seat.md)).
- **Mipmaps:** the GLB's PNG has none, as Bevy loads it. The atlas is 512 px and its cells hold only broad shapes and four paper-edge lines per side, to limit aliasing on a wad about 22 × 17 px at the default 4K view. Whether it shimmers as it moves has not been judged.

## Verification

- **Animated mesh checks** ([art-tools.md](../../docs/agents/art-tools.md#animated-mesh-checks)), run in Blender 5.3.0 on the exported GLB imported into a scratch scene, against a Guerrilla (radius 0.10, 0.24 tall) and a cube (0.18), each with its top at the root:
  - **Interpenetration:** on every frame 0–120, world-space BVH overlap of each brick against each other brick and both holders: **none**. Brick 1's lowest point over the loop is 0.123 above the holder's top (bob low and full sway together).
  - **Seam:** EEVEE renders frame 120 pixel-identical to frame 0; frame 30 differs.
  - **Negative controls:** the bare pitch 0.045 is flagged between each pair of neighbouring bricks on all 121 frames; with the hover removed (brick centre 0.0225 above the holder) brick 1 is flagged against both holders on 67 frames.
  - The scripts and their log are kept out of Git under `local/verification/issue-345/blender/`.
- **In the app:** `native_prepared_cash_wads_split_stack_loop_and_hover` ([native regressions](../../docs/agents/native-tests.md)), a rule fixture at 3840 × 2160: holders drawn beside their groups with counts 5 + 1 and 1 + 1, one brick per Cash, captures 288 manual-clock steps (one loop) apart identical in the wad's crop and a quarter and a half loop apart different, the tag's Cash row over a wad and over its holder from three set frames of the loop, a pointer left still over a wad for one loop where a complete suite once failed and at the highest and lowest place its brick is drawn, a click beside the bricks that reaches Havana, every piece and count in Havana still pointed at, a new holder's split and its wad's fade-in, and an emptied holder's wad rising away.
- **Not established:** the owner's judgement of the placement, the wad's readability at about 22 px on the owner's display.
- **Rust** (`tests/integration/cash_wad.rs`, reading the GLB independently of Bevy): one clip, only on the float, linear, 0 to 4.8 s with the wrap key equal to the first; mid-bob at the start, the bob's extremes at 0.6, 1.8, 3.0 and 4.2 s, the sway's ±6° at 1.2 and 3.6 s about the depth axis only; the six node names and one root; no space id among the names; the manifest lists the shipped bytes and is admitted.
