# Selected Atlas handoff

Selected art for [#9](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/9), consumed by the native tactical slice in [#12](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/12), within [#8](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/8). The [owner's selection](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/9#issuecomment-6887299489) binds A at proposal `6bbd803e36bdd1052b2df1aa6d3f9427dceffe7d`, with solid regions/pieces and a representative piece plus numeric quantity for each distinct group. The one visual-selection round is consumed. This is an asset handoff; native interaction and owner play acceptance are not established here.

The source scenario remains `deacd635db5f71f4d3f092bd9cc99a9d96bb7aab`. The original [studies and source comparison](../proposals/issue-9/README.md) retain geography, arithmetic and card custody evidence. Runtime code must derive state from the rules model, never sample example values from those studies. Foundations [1](../../docs/foundation/01-mission-and-scope.md), [2](../../docs/foundation/02-rules-and-verification.md), [3](../../docs/foundation/03-engineering-and-reuse.md) and [4](../../docs/foundation/04-art-and-assets.md) continue to bind this handoff. Consulted AUTH-1–3, PURP-1–6, WORK-1–6, EVID-1–10, SEM-1–2, REP-1–3, BOUND-1–5, INT-1–4, AGENT-1–5, OPS-1–7, GOV-1–3, PUB-1 and ADOPT-2. GitHub owns acceptance and work status.

In a design's map study, the map crop behind the frames is context. The frames drawn on it, such as a popover and its callouts, belong to the layout whose positions [foundation 4, "Layout authority"](../../docs/foundation/04-art-and-assets.md#layout-authority) binds.

## Runtime files and editable custody

- `atlas-ui.png` is the retired 1920×1280 main-view chrome, authored in VectorCraft, that framed the map in an opening with its title and legend outside it. #142 replaced it with the [main view](MAIN-VIEW.md), where the map fills the window; nothing draws this file, but `runtime.sha256` still admits it. Its SVG is a portable outlined-vector export; `atlas-ui.vectorcraft` retains editable text and shapes.
- `atlas-reader.png` / `.svg` / `.vectorcraft` are the retired card reader's shell. #139 replaced the reader with the [card tag](CARD-TAG.md); nothing draws this file, but `runtime.sha256` still admits it. No imported card face or image link is embedded.
- `atlas-components.vectorcraft` / `.svg` retain the selected blank contribution, transfer, removal, roll, space, recovery and completion panels and action backgrounds. `atlas-panel`, `atlas-button`, `atlas-button-primary` are cropped PNG/SVG component exports. Compose and size these authored components for each current decision; do not create replacement decorations in code.
- `atlas-active-star` is the authored mark for the top of an Active Guerrilla, from state-study object 121. [Casinos](CASINOS.md) records the selected Casino face exports and management popover.
- Thirteen `atlas-label-*.png` files contain the selected static geography labels, terrain/population or EC economy. [labels.json](labels.json) records their source object IDs and current placement bounds. `atlas-labels.vectorcraft` contains their editable text after the owner-directed refinement. PNGs use twice the original coordinate resolution; positions and physical sizes use the recorded bounds, not PNG pixel dimensions.
- `atlas-map.glb` contains exactly thirteen named solid region meshes, PBR materials and source-ID extras, with no images, external buffers, cameras or lights. `atlas-map.blend` is the editable mesh source; `atlas-map-preview.png` is an inspected **Blender authoring preview**, not a game screenshot. Pieces and dynamic quantities are deliberately absent from this static map asset.
- `Lato-Regular.ttf` and `Lato-Bold.ttf` are unchanged installed Lato font files for dynamic text. [FONT-NOTICE.txt](FONT-NOTICE.txt) preserves their OFL notice. `NotoSerifDisplay-Bold.ttf`, the newspaper's headline face, is recorded in [NEWSPAPER.md](NEWSPAPER.md#files). Lato Black, the Broadsheet issuer face, is recorded in [PROCLAMATIONS.md](PROCLAMATIONS.md). The static title is outlined in the SVG and does not require a second runtime typeface.

The native renderer may load the PNGs and standard glTF2 GLB directly; SVG rendering is not a new runtime requirement. Neither the full study PNGs nor state-sheet example text is a runtime input. All asset identity is bound by this Git commit; local import identities below additionally bind private card inputs.

## Solid map coordinates and reproduction

Blender5.2.3LTS mechanically extrudes the thirteen VectorCraft source paths (objects38–48,50,52). The current source is `atlas-map.vectorcraft`, refined after the owner requested more usable province area and then closer resemblance to the actual board. It contains only the map profiles and geography labels; `atlas-map-profiles.svg` exports only its thirteen outlines. City/EC cubic curves are sampled at24 equal steps per segment (96 perimeter vertices per ellipse). The conversion is Blender `(X,Y,Z)=((x−700)/100,(600−y)/100,height)`, and the exported glTF/Bevy coordinates are **`(X,Y,Z)=((x−700)/100,height,(y−600)/100)`**. All mesh origins remain zero; vertices already carry board placement. Use scene0 without a further axis rotation or per-region recentering. Root scaling/translation is permitted for whole-board placement and must apply equally to labels and pieces. Do not apply the temporary native depth expansion: use the current authored profiles directly.

Province tops are at0.14 units, cities at0.24, ECs at0.28; bottoms at0. The one-segment bevel width is half the selected stroke width in map units (province0.015, city/EC0.01); its material comes from that same authored stroke. Top and side colors come from the selected fill, with sRGB converted to linear PBR values. No displacement, relief terrain, borrowed board textures or automatic rearrangement was introduced. Label planes use their recorded bounds divided by100, centered over the corresponding source rectangle at that region's top+0.002; image alpha keeps their unprinted area transparent. Use the Bevy coordinate conversion above when placing them. Runtime Support/Control/markers and grouped pieces must not be baked into those planes.

Node names and `space_id` extras are `pinar-del-rio`, `la-habana`, `matanzas`, `las-villas`, `camaguey-province`, `oriente`, `sierra-maestra`, `havana`, `camaguey-city`, `santiago`, `ec-pinar-la-habana`, `ec-las-villas-camaguey`, `ec-oriente-sierra`. Names join exactly to `labels.json`; map them explicitly to the rules model's own IDs. Renderable material primitives can be separate children of a named glTF node. Attach picking/space identity at that node and resolve child hits to its owner; do not mistake border and fill for two spaces. City/EC geometry overlaps its source-contact provinces in plan and sits higher, so nearest-surface picking must select the raised space.

To reopen, open `art/atlas/atlas-map.blend` in Blender and select scene **Cuba_Atlas_Regions**. Collection **Atlas_Regions** owns runtime mesh sources; **Authoring_preview_only** owns the preview camera/light. The original default Scene/Cube/Camera/Light were preserved. Select only the thirteen Atlas_Regions objects, then File → Export → glTF2.0, format GLB, Selected Objects, **Active Scene**, Apply Modifiers and Custom Properties enabled; export to `atlas-map.glb`. Do not export the default scene or authoring lights/camera. No executable Python text block or independent asset-generation pipeline is required. Changing an outline starts in `atlas-map.vectorcraft`; edit the corresponding mesh against that exact source and recheck contacts before export.

### Owner-directed space refinement

The owner's native inspection first requested provinces with room for separated counted groups. The first enlargement made the island too straight and blocky; the owner then requested closer board resemblance and suggested importing its image into Blender as a guide. The current VectorCraft profiles restore Pinar's western hook, La Habana's bay, Matanzas's southern inlet, the central bend, and the eastern coastal bulges. Coasts and internal boundaries are simplified from direct inspection of the supplied board; they are not precise coast tracing. La Habana's southern shore is slightly expanded to retain usable interior space. Havana, Camagüey City and Santiago remain enlarged circular spaces with diameters1.9,1.8 and2.0 respectively. The selected colors, elevations, thirteen identities and topology remain. `atlas-map-flat.png` shows the authored outlines and static labels; `atlas-map-preview.png` shows the solid Blender export without runtime pieces. Neither is a native screenshot.

`labels.json` now points to the refined label-only native source. Each `bounds` rectangle was translated with its source text; label pixels and physical dimensions are unchanged. Each optional `pieces: [x,y]` supplies the center of the counted-group row in the same source coordinates. A native adapter should use that row instead of a fixed offset from the label, preserving the shared count-label and camera behavior. Havana/Santiago reserve190/200-unit circular areas for four distinct groups. Dynamic Support/Control/markers must remain distinct from the static geography text. Native inspection of the prior revision exposed Sierra's Base behind raised Santiago. In the source-shaped revision Sierra's label center is[1040,750], its group row is[1005,800], and Santiago lies farther east at[1180,835]. These actual native projections require reinspection with the revised geometry.

The requested Blender guide was imported as an external image reference and then as a temporary textured plane beneath the model. A wireframe comparison against that actual board was rendered and inspected. The inspected1600×1217 board reference has SHA-256 `444573ca6cab0cf906e107c60927639f153a1ee31b51d95d226a5b7c58bcf059`. Its approximate authoring alignment is `x=70+0.8×reference_x`, `y=350+0.85×(reference_y−340)`; enlarged cities and the small La Habana shore adjustment are deliberate departures. The reference-bearing working scene and comparison remain outside Git; the final `.blend` has no external image datablocks, reference plane or packed board texture. The GLB has no images. Only original VectorCraft profiles and their extruded solids ship.

Current refinement checks: thirteen manifold meshes with positive signed volumes; GLB contains exactly13mesh nodes in scene0. Independent pairwise outline comparison found exactly the expected15contacts, with no Camagüey Province/Sierra Maestra contact. The smallest gap between those two outlines is0.8258367map units. The native consumer still must inspect its framing, group placement, counts and picking. This is the user-directed refinement inside #8/#9/#12, not another whole-layout selection or owner acceptance. Rules consulted remain those named above, including PURP-2/3/5, WORK-1/2/6, EVID-3/4/6/8, REP-1/2, INT-1/4, AGENT-5 and OPS-1–7.

## Main-view composition and dynamic content

[Atlas map occupancy](OCCUPANCY.md) records the rule envelopes and the native comparison positions.

The [main view layout](MAIN-VIEW.md) owns where every area sits: the 3D map fills the window and the areas below lie over it. Its [Areas](MAIN-VIEW.md#areas) table holds each area's rectangle and anchor. Coordinates are reference pixels, measured from the window edge or centre each area is anchored to; one reference pixel is the smaller of the window's width over 1920 and its height over 1280, and nothing is letterboxed. Keep native input targets and seat targets aligned with that same transform. A smaller window must preserve readable type by inspecting details in the panels and tags instead of shrinking all decision text indefinitely.

| Surface | Anchored to | Runtime responsibility |
|---|---|---|
| Map | the whole window; Home fits all thirteen spaces into the layout's island box | Render the navigable 3D map beneath the UI camera. Orbit, zoom, pan and Home work wherever no area lies. |
| Outside influence | top left | Aid and the US Alliance track ([TOP.md](TOP.md)). |
| Standings | top, centred | Current margins under the four emblems; contributions in the hover tag. Always visible. |
| Resources and Cash | top right | The Resources ledger and the Cash supply ([TOP.md](TOP.md)). |
| Available Forces | top right | Each faction's Available Forces by kind, left of the Resources ledger ([AVAILABLE.md](AVAILABLE.md)). |
| Marker supply | top, between outside influence and the standings | The Terror and Sabotage markers not on the map, of 20 ([TOP.md](TOP.md#the-marker-supply)). |
| Sequence of Play | top left | The eligibility track ([ELIGIBILITY.md](ELIGIBILITY.md)). |
| Decision | top right | Current actor, operation, Resources, choices, cost, target, legal/refused explanation and actual roll/owed Terror. |
| Primary action | in the decision panel | Dynamic Finish/resolve label and enabled state; no example outcome remains baked. |
| Card piles | bottom left | The played pile and the draw deck as solid cards, each with its top card's face, its count and its caption, and the Propaganda pips ([MAIN-VIEW.md](MAIN-VIEW.md#the-card-piles)). Each top card opens its [card tag](CARD-TAG.md), and each pile its [pile tag](PILE-TAGS.md). Never stretch or crop a face. |
| Seats | bottom, between the pips and Save · quit | Who plays each faction, handing over and taking back ([SEATS.md](SEATS.md)). |
| Editions | bottom left, beside the pips | The pile of the current card's editions; the page opens over the whole view ([NEWSPAPER.md](NEWSPAPER.md)). |
| Save · quit and notice slip | bottom right | Save · quit, which closes the game, and above it and the seat cards the slip that shows a refusal, an error or the loading state ([MAIN-VIEW.md](MAIN-VIEW.md#save--quit-and-the-notice-slip)). The session panel is retired (#174). |

Each area takes the pointer over its own rectangle, so a press or a scroll there never reaches the map.

The two background sheets contain constant faction names and victory thresholds, but no current numeric standings. Their constant statements do not replace the accepted rule source. UI fields and all quantities must update together with model observations after transfer, Terror, removal and resume. The generic selected panel/action exports cover transfer authorization/decline, own-removal confirmation/cancel, roll and owed-Terror feedback, per-space inspection, Finish, recovery and refusal without carrying any fixed outcome. The initial handoff required no motion. The later owner-directed [water proposals](water/README.md) use VectorCraft and EffectCraft sources and exported frames; selection and native consumption remain separately reviewable.

## Counted solid pieces and shared camera

Use `unfolded_tabletop::token::spawn_body` for permitted simple solid meshes, and `token::add_face` for the authored state marks. Cubes distinguish Government Troops/Police by blue/pale-blue material; upright cylinders distinguish Guerrillas; low broad discs distinguish Bases/Casinos. The selected palette is Troops `#316f9c`, Police `#8fb9d2`, 26July `#b43c36`, Directorio `#e4bd46`, Syndicate `#417557`. Use rough nonmetallic surfaces. A useful initial local size is cube side0.18, Guerrilla radius0.10/height0.24, Base/Casino radius0.15/height0.075 in map units. These are reversible framing parameters under the owner's simple-3D delegation, not new visual-selection decisions.

Each nonzero `(space, faction, kind, state)` group gets **one root piece** and one count, including count1: a text node the adapter spawns and owns, kept over the piece by `unfolded_tabletop::label_anchor` (shared #35). Distinguish Troops/Police, Underground/Active Guerrillas and open/closed Casinos; non-Casino Bases retain faction. Do not compress across spaces or silently discard states. Zero removes the representative and count; model totals, not number of rendered meshes, drive observations and removal choices. The shared tracker updates position but never text: the Cuba adapter writes the count from current state. If a separate numeric backdrop is needed, reuse an authored component export; do not draw a replacement UI shape.

When a committed decision flips a Guerrilla or Casino, the moving solid rises from its original slot, crosses to the other state’s slot and half-turns before landing. A split fades in above the remaining group. A singleton leaves at full opacity. An incoming solid turns above any resident piece, whose roundel increases on landing. The star and Casino gold are attached to the corresponding sides of the moving solid. The rules position is saved before the presentation starts, so loading that position shows the settled groups.

The shared tracker requires a unique `Camera3d` not marked `OtherView`, and root `Transform`; offsets are scaled but not rotated, orphan counts are removed, unprojectable counts are hidden. Keep the UI camera separate. Use `camera::Orbit`, `FrameInput`, `Capture`, `wheel_steps` for Arkham/Netrunner's right-drag orbit, wheel zoom, camera-relative WASD and Home. Cuba owns home framing, bounds, UI/modal/text-entry capture and deliberate focus. Do not bake Blender's authoring camera into runtime navigation.

Fresh sibling inspection: Arkham `8301466b5bbc20b99411901cfcd6db2b29865431` (`src/tabletop_counters.rs`, `src/tabletop_camera.rs`, `src/tabletop_pieces.rs`); Netrunner `7d041353c9718b7ee3fd9d855b9d5f75cc2c8804` (`src/tabletop.rs`, `src/tabletop/turns.rs`); mudsong `b6c05ac561bf52f4dabb7d77fa313889a768b628` (`crates/app/src/pointing.rs`, `stage.rs`); shared `070701dfa6708338260c32228d108579bf19a760` (`src/token.rs`, `count_label.rs`, `camera.rs`). All needed camera/count/body mechanics already exist; no third extraction or copied sibling policy is introduced. The [prerequisite merge record](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/8#issuecomment-6887488788) subsequently confirms this shared revision as the final merged pin containing both approved prerequisites; Arkham and mudsong consumer merges/pulls are separately recorded there.

## Private card admission

The launcher checks and installs these private original faces and the original shared card back from the configured source. The app admits them from the directory supplied to `--cards`. [Build and launch](../../README.md#build-and-launch)

| File | SHA-256 |
|---|---|
| `card-17.png` | `141f592b5dee5a8c7a6d26651410b0ee1171a7dcf2c2b5331a63b48407cec9ab` |
| `card-18.png` | `50df7058e660bb4dc620096823945eeb095fe4123e0aead68fec6244ab097c4e` |
| `card-19.png` | `10bf73402f7fbb79d14aad0b928bc8ea20949ea5bd888799a869a6f4e270bc3b` |
| `card-20.png` | `84ecf6fadc70e7dea17c7033c3e99c9945a6caf4b8f3b9d933cfd82f212e3e3b` |
| `card-21.png` (*Fangio*) | `a9c773165bc8eec1872c94411c21adfe42976f6b39c8ca2fdef6c27bd110a61f` |
| `cuba-libre-card-back.png` | `c905d7a7313480b254e49dc70c56c41fe77e3039b037b238485e148cc82dbaa9` |

The faces remain outside Git. Each pile's top card shows one face at 300 px on the owner's display, and the card tag shows one at reading size. Both follow the saved cards' current and preview roles, preserve the faces' proportions, and round their corners so the black printed outside them never shows. The app checks every required face before gameplay.

The card back is the supplied collection's `images/card-backs/cuba-libre-card-back.png`, unchanged (1475×2110, 8,214,679 bytes), under the owner's exception in [foundation 4](../../docs/foundation/04-art-and-assets.md). It has the faces' custody: outside Git and outside any asset release. The app checks it at launch after the faces and refuses without it, naming the file, before any save is created or replaced. It is a presentation input, as the manifests are. It shows only while a card is played ([MAIN-VIEW.md, "The card advance"](MAIN-VIEW.md#the-card-advance)).

## Interface palette

The `Atlas` colour variables of the selected FigCraft layouts own the interface palette ([foundation 4](../../docs/foundation/04-art-and-assets.md), "Layout authority"). `palette-sources.sha256` lists the selected layouts' `.figcraft` files. Each layout keeps its own copy of the collection, so each has an export:

- **Exports:** `atlas-<layout>.variables.json` is FigCraft's `variable.export` of the layout's `Atlas` collection, in the local variables JSON format that `variable.import` reads. No one edits it by hand. FigCraft CLI 0.18.1 (`storytold/figcraft@44d61a5a`) wrote #53's exports; a later layout's specification names the FigCraft build that wrote its own.
- **Source hashes:** `palette-sources.sha256` records each `.figcraft` file's SHA-256 at the time of its export. It is a test record, not a launch manifest.
- **Check:** the `palette` module of the tabletop declares each runtime colour together with the variable it stands for. Its unit tests fail when a colour differs from that variable in any layout that defines it, when no layout defines the variable, or when a `.figcraft` file no longer has its recorded hash. `scripts/check` refuses a colour literal anywhere else in `src/` unless its line says `// own colour: <reason>`.

Older VectorCraft-authored components keep their own colours until a layout decision reopens them (foundation 4), so they are not declared there. The victory tag's text colours are an example (`victory.rs`). Piece colours are a separate palette, listed under "Counted solid pieces and shared camera"; two of them equal faction variables, but they do not stand for them.

Some declared variables carry colours that VectorCraft art also paints: `map` is the sea the map camera clears the window to ([MAIN-VIEW.md](MAIN-VIEW.md)), which the authored [water frames](water/README.md) also paint, and `faction/government` and `faction/syndicate` are also the Government and Syndicate colours of the retired `atlas-ui` and `atlas-reader` (their 26July and Directorio colours differ from the variables). Changing one of these in FigCraft therefore also reopens those VectorCraft sources.

**Refreshing after a layout changes.** For each changed `.figcraft`, open it with FigCraft's `file.open` ([art-tools.md, "FigCraft pitfalls"](../../docs/agents/art-tools.md#figcraft-pitfalls)). Then run `variable.export` with `{"collections": ["Atlas"], "format": "json", "path": "<main checkout>/art/atlas/atlas-<layout>.variables.json"}` and move the file into your worktree ([art-tools.md, "File boundaries"](../../docs/agents/art-tools.md#file-boundaries)). Rewrite the hashes from the checkout root:

```sh
sources=$(awk '{print $2}' art/atlas/palette-sources.sha256)
sha256sum $sources > art/atlas/palette-sources.sha256
```

The hashes only prove which source an export was taken from, so always re-export before rewriting them. A newly selected layout gets a line in `palette-sources.sha256` and an entry in the `palette` tests' export list; the tests check that the two agree. A colour the runtime newly takes from a variable joins the module's declarations.

## Launch admission

Before it creates or replaces a save, the app checks every manifest that `src/assets.rs` lists in `MANIFESTS`, decodes the PNGs, registers the fonts and admits the real scene and render path. A missing or altered asset refuses at launch.

`runtime.sha256` and one manifest per selected design are each named in `MANIFESTS`. Art is in no save's identity ([ADR 0003](../../docs/adr/0003-a-save-opens-by-exact-replay.md), [docs/agents/saves.md](../../docs/agents/saves.md)): adding or changing a manifest does not change what a save records or which saves open, and does not weaken source, checksum or replay admission.

## Evidence limits and native check

VectorCraft0.24.1 exported and reopened the selected native/UI/reader files without missing links or import warnings; the reopened UI/reader images were visually inspected. The editor checkout inspected earlier was `9ddbf25bef7711c3404549d95b730f7dec3210e7`, not verified build provenance for the installed binary. Static exports and geometry inspection do not establish the native consumer.

The initial handoff's Blender inspection found all13 source solids manifold, with positive signed volume and nonzero thickness; its projected footprints had exactly15contacts and a0.303498-unit Camagüey Province/Sierra Maestra gap. That export and the intermediate enlarged export reopened as13meshes with no images or required compression extensions. The latest source-shaped revision's current geometry checks are recorded above. A Blender-loaded PNG pixel check confirmed alpha0 inside the unchanged UI opening and alpha1 in the preserved heading/background. These are mechanical/export and authoring-view checks, not movement-rule, native-camera or owner evidence.

#12 must load these exact files through its actual renderer, observe and activate choices through the shared development seat, settle/capture and inspect images before asking for the one remaining owner review. Check all thirteen spaces, the coastal gap, representative groups and numeric labels at home and moved camera positions; changing Underground to Active must split/update the right group and preserve totals. Check overlap/picking of raised city/EC pieces, all four standings during panels/card reader, changed contributions after removal/transfer, correct card edges and readable dynamic text. Verify pause/restart and refusal through the real rules/save path. The single native owner review remains capped at30minutes. No compile, launch, native usability, owner acceptance, full-game fidelity or default-branch publication is claimed by this asset handoff.
