# Sabotage ruins

A Sabotaged economic center shows a smoking ruin of what it produced, on its gold disc. The owner chose **A · Smoking ruins** in [#863](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/863), from three concepts drawn by Gemini (the others were a burning tank and a fallen power pole), and asked for the marker on the disc "as it cancels the number". The owner accepted the three models as they are on 2026-12-30.

| Economic center | Product | Ruin | File |
|---|---|---|---|
| `ec-pinar-la-habana` | Cigars | tobacco barn, its roof burnt open | `atlas-sabotage-barn.glb` |
| `ec-las-villas-camaguey` | Factory | brick factory round a burst boiler | `atlas-sabotage-factory.glb` |
| `ec-oriente-sierra` | Sugar Cane | roofless cane mill, its rollers and gears bare | `atlas-sabotage-mill.glb` |

## Files

- **Source:** `atlas-sabotage-ruins.blend` is the editable source of all three. Each ruin has a root empty (**Sabotage barn**, **Sabotage factory**, **Sabotage mill**) with 34 children: one still building, 13 smoke puffs, 7 flames with 7 cores, and 6 glows.
- **Runtime exports:** each GLB holds one ruin:
  - one animation, `Sabotage_Ruins`, with 66 linear channels of position, turn and size, 91 keys from 0 to exactly 3.6 s, the last key equal to the first;
  - the smoke, flames and glows share six meshes, and every surface is a plain material. There are no images, cameras or lights;
  - meshes for everything that moves whose names begin with Smoke, Flame or Glow, by which the table knows smoke and fire;
  - 12,548 (barn), 14,988 (factory) and 13,880 (mill) triangles as drawn.
- **Size:** each stands with its base at height 0 in a circle of radius 0.262, for the disc's radius of 0.28 in `atlas-terrain-map.glb`. The table widens the map by `map::scale()` and scales the ruin by the same number.
- **Admission:** `sabotage.sha256` lists the three GLBs, so a missing or changed ruin refuses at launch like the [Terror bell](TERROR.md). It does not change what a save records.
- **Preview:** `atlas-sabotage-ruins-preview.gif` is one loop of the three, rendered in Blender. It is not a runtime input.

## Construction

Gemini drew one picture of all three ruins and then a sheet of views for each, commissioned with [`next-picture`](../../docs/agents/art-tools.md#ordering-pictures-from-gemini). The pictures are references and stay out of Git. Blender 5.3.0 built the models through its Python API from small solids, measured in the sheets' pixels. No generator script is part of the repository.

Where a sheet's views disagree:

- **Factory:** the wall with the door stands across the boiler's end, as in the picture that the owner chose. The sheet's flat views put it along the boiler.
- **Mill:** both gears are on one shaft and there are two canes, as in the chosen picture.
- **Guesses:** the barn's left wall, and parts of the factory's outer and back walls, which no view shows.

The smoke leans right and away from the Home camera, so that the building and the fire stay in view. The mill's gears and the factory's wheel stay still: the place is out of work.

## Verification

- **Against the drawings:** each model was rendered from its sheet's angles and compared, then viewed from four other directions.
- **Loop:** `sabotage_ruins` in the integration tests checks the shipped files: one clip whose last key repeats its first, moving parts whose meshes are named as smoke or fire, names that no map space has, and a building that stays inside the disc's rim. Of the [animated mesh checks](../../docs/agents/art-tools.md#animated-mesh-checks), **seam**: on the shipped files, frame 90 renders pixel-identical to frame 0, and frame 30 differs.
- **Same as accepted:** the exports were loaded back into Blender, and their renders of frame 40 matched the accepted film's in all but at most 72 pixels.
- **Interpenetration:** not empty, because fire and smoke may touch what burns. Over frames 0–90 of the shipped files, world-space BVH overlap of each moving part with its building finds:
  - barn: every smoke puff, on 22 to 42 of the 91 frames, and no flame or glow;
  - factory: five of the seven flames, four of them on every frame, and no smoke or glow;
  - mill: three flames, all six glows, and six smoke puffs on 6 to 28 frames.

  The owner accepted the film of these same models. Smoke, flames and glows also overlap each other, which was not counted.
- **Negative control:** not run. It breaks the limit that keeps a moving part clear of its neighbours, and these ruins have no such limit.

## Runtime

The owner decided where the marker stands and that it cancels the number. The [agent brief](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/863#issuecomment-8224054104) and the implementing agent chose the rest of this section.

- **Standing:** while a space's `sabotage` is true, its ruin rests on the disc, beneath an entity named `<space> Sabotage`. The printed value goes from the disc for as long, because pieces of the number would show through the mill. The space's [hover tag](STATUS.md) gives the value.
- **Animation:** as the Terror bell's, from the shared clock, each center at its own place in the loop.
- **Pointer:** the building takes the pointer. Hovering it opens its center's tag, and a click on it is a click on the disc. Smoke, flames and glows let the pointer through to what lies behind them.
- **Travel:** a committed placement and a return go between the marker supply and the disc [as a bell's do](TERROR.md#travel), burning on the way. A ruin fades by coverage and not by blending, which would show the far walls through the near ones. The number leaves the disc when the ruin lands, and comes back when it departs. Nothing in this build's play returns a Sabotage marker, so only the renderer fixture `native_marker_travel_renders_arrivals_and_returns` shows a return.
- **Seat:** `table.sabotage` gives each resting ruin's place in the loop, and `table.marker_travel` names a flight's marker.
