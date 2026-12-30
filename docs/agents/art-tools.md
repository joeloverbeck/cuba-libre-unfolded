# Art editor setup

Start Claude Code or Codex from this repository's root. `.mcp.json` registers four stdio servers for Claude Code; `.codex/config.toml` provides the repository-scoped Codex configuration. Their names end in `cuba-libre` so Netrunner connections remain distinct. Codex documents project settings for trusted projects in its [MCP configuration guide](https://learn.chatgpt.com/docs/extend/mcp?surface=cli). The installed CLI's management commands did not discover the project entries during founding, even with a command-line trust override. The owner therefore approved registering the same names in the owner's user Codex configuration with absolute paths: the three founding servers (VectorCraft, EffectCraft and PhotoCraft) and, on 2026-11-15, FigCraft. `codex mcp list --json` confirms all four enabled. Restart/reconnect the client to load them in a new session.

FigCraft authors **layouts** and VectorCraft authors **graphics**; [the art foundation](../foundation/04-art-and-assets.md) owns that division and the layout authority. Hover tags and tooltips are layouts too: author their geometry in FigCraft and implement the runtime against it, as [the top display](../../art/atlas/TOP.md) does.

## FigCraft pitfalls

- **Opening without the tree:** when you only export or run commands, open the document with `run_command` `file.open` `{path}`, which returns a short summary (name, pages, layers, images). The `open_file` tool returns the whole current page's layer tree and every style; in #53 that was hundreds of lines per layout. Pass the path as `document` to later `run_command` calls.

- **Reading geometry headlessly:** `figcraft-cli run --in <design> <script.json>` runs `node.get` and `node.find` steps and prints one JSON line per step; page-space bounds are `node.get` `{id, fields: ["absoluteBounds"]}`. Every file it reads, the script included, must sit under an `--automation-read-root`. A layout record's rectangles come from `absoluteBounds`, never from summed `x`/`y`, which differ under rotation; the execution record's `layout-record` command does this ([EXECUTION.md](../../art/atlas/EXECUTION.md), Layout record). With FigCraft CLI 0.18.1, `figcraft-cli commands` documents that `node.find` matches names as case-insensitive substrings, so keep exact names yourself. Three behaviours were observed in #366's probes on 2026-12-01, run on `art/atlas/atlas-execution.figcraft`:
  - `node.get` with id 999999 returned `null` and the script went on;
  - `node.find` with root 999999 failed with "no such node", and the script was rolled back with exit 1;
  - a script file outside every `--automation-read-root` was refused with "automation path rejected".

- **Saving to a new path renames the document.** In #591, `save_file` with a path renamed `atlas-newspaper.figcraft`'s document from "Newspaper · #200" to the file's stem, `.mcp-probe-591-newspaper`. Run `file.rename` with the original name, then save again to the same path. Then compare `unzip -p <file> document.json` with the committed copy: expect only your edits and the metadata the current build writes (`fonts`, `overrides`). The archive's separate `thumbnail.png` changes too.

- **A saved selected layout needs its palette refreshed.** A save can change the `.figcraft` file's hash, which `art/atlas/palette-sources.sha256` records; in #591 one did. Re-export that layout's `Atlas` variables and rewrite the hashes ([art/atlas/README.md, "Interface palette"](../../art/atlas/README.md#interface-palette)) before committing. The palette test fails on a `.figcraft` whose recorded hash no longer matches.

- **Re-exports drift between builds.** In #591, a FigCraft 0.20.0 PNG export of the newspaper's Terror frame differed from its 0.18.1 export in 42,756 pixels, including areas the edit had not touched. Compare a re-export with the committed file before replacing it. If you keep the old export, record that in the design's spec.

## VectorCraft pitfalls

- **Masters:**
  - Any non-template art that overlaps an artboard is exported with it, and (0,0) is the first artboard's top-left corner.
  - Keep a master clear of every artboard, or put it on a template layer, which exports skip.
  - Turn `template` off before selecting or copying from that layer.
- **Scaled copies:** run `object.scale` through `command_run` with `strokes: true, corners: true`. Otherwise stroke widths and corner radii keep their size, since both preferences default to off. The `transform` tool cannot pass these options.
- **Mirroring:** the `transform` tool's `reflect: "vertical"` mirrors left to right; `"horizontal"` flips top to bottom.
- **Reading bounds:** use `doc_inspect` with `ids` and `depth: 0`. `document.node` returns every path point unless given `summary: true`.

## Installed tools and recovery

On the founding machine all three CLI programs are already installed in `~/.cargo/bin`, which is on PATH: VectorCraft 0.24.1, EffectCraft 0.24.1, and PhotoCraft 0.23.1. Each answered a live MCP inspection on 2026-11-14, initially through the existing Netrunner-scoped servers. That proves startup, not Cuba Libre asset creation or visual acceptance. FigCraft 0.18.1 was rebuilt from `storytold/figcraft@559c952d` on 2026-11-16; the binary postdates that commit and the checkout was clean. That day, launched with the exact command and arguments from `.mcp.json` from this checkout root, it completed initialization and tool discovery (19 tools), refused an export and a save to the checkout root outside `art/`, saved a native document and a PNG export under `art/`, and a fresh process reopened the document with its frame intact. The same refusal/save/reopen probe passed against the user-level Codex command, run from an unrelated directory. The probe-owned files were removed afterwards.

On 2026-11-22 the installed VectorCraft 0.24.1 and FigCraft 0.18.1 were rebuilt from local checkouts of `storytold/vectorcraft@88f5ece1` and `storytold/figcraft@5c2a3784`: `~/.cargo/.crates2.json` installs both from those checkouts, and each checkout's reflog reached that commit minutes before its binary's modification time. On 2026-11-27 both were rebuilt again, from `storytold/vectorcraft@97da102592` and `storytold/figcraft@a66bb68f`: the same evidence holds (VectorCraft's reflog at 09:25:57 and binary at 09:36:37, FigCraft's at 09:48:31 and 09:50:16, +01:00), and on 2026-11-30 neither checkout had moved since or was dirty. This is reflog and timestamp evidence, not a recorded build.

On 2026-12-11 FigCraft was rebuilt as 0.20.0 from the local checkout at `storytold/figcraft@18a522e059` (reflog at 08:02:17, binary at 08:05:01, +01:00). On 2026-12-13 that checkout was clean and had not moved; its state at build time is not recorded. This is reflog and timestamp evidence, not a recorded build.

On 2026-12-28 EffectCraft was rebuilt as 0.27.1 with the install command below, from a clean checkout of `storytold/effectcraft@b2af70654a`. The registrations pass `--headless`, which EffectCraft 0.24.1 and 0.26.0 refuse as an unknown option, so with either of those builds the server does not start. Rebuild it from a current checkout.

An asset's provenance line names that source. For VectorCraft: "VectorCraft CLI 0.24.1, the build installed on 2026-11-27 from a clean checkout of `storytold/vectorcraft@97da102592` (reflog and timestamp evidence, not a recorded build)". Check first that the checkout and binary have not moved since.

If a binary is absent or the selected authoring task needs a newer command, inspect the editor checkout and its own instructions, then use its documented install command from that checkout:

```sh
cargo install --path apps/vectorcraft-cli --locked
cargo install --path apps/effectcraft-cli --locked
cargo install --path apps/photocraft-cli --locked
cargo install --path apps/figcraft-cli --locked
```

Run each command only in its corresponding repository, initially `../vectorcraft`, `../effectcraft`, `../photocraft`, or `../figcraft`. Their verified origin repositories are `https://github.com/storytold/vectorcraft`, `https://github.com/storytold/effectcraft`, `https://github.com/storytold/photocraft`, and `https://github.com/storytold/figcraft`; verify access and the selected revision before installing. Record the tool revision used when creating an accepted asset; a matching version string alone is not a source revision.

When the owner selects a visual study, record the choice and the verified source-to-export procedure in its Atlas design note. Name the editor revisions and the evidence for them. Record which comparison files the owner authorized for publication before linking them from the PR. Keep a local comparison identifiable as local when its publication status is open.

## File boundaries

The committed configurations are portable when launched from the checkout root: read root `.`, write root `art`. They explicitly use headless mode where the CLI supports it. EffectCraft needs the flag too: its plain `mcp` can drive an open EffectCraft window when the ArtCraft Launcher lets agents use it. They do not attach to or modify a running desktop document. Supply absolute paths in individual save/import commands as required by the editors.

The portable project configurations do not grant access to Pictures. For a bounded authoring task, copy needed references into ignored `local/` with their hashes, or add an explicit read-only root in local client settings. The owner's user-level Codex registrations already add `~/Pictures/Cuba Libre Resources` as a read root and retain `art/` as the only write root. A symlink is not an access grant. Never overwrite the source collection. A clean clone without Pictures can still start an empty editor and review the foundations.

**From a worktree.** The servers start from the main checkout, so their write root is the main checkout's `art/`, even for an agent working in `local/worktrees/<branch>`. Author and save under the main checkout's `art/` at the relative path you intend to commit. To change a FigCraft design that is already committed, keep the main checkout's copy intact. Open the worktree's copy, save it to a git-ignored `art/.mcp-probe-<ticket>-<name>.figcraft` in the main checkout, then restore its name, save again and compare as "FigCraft pitfalls" says. Then move the files to their intended paths in your worktree, and confirm `git -C <main checkout> status --porcelain -- <that path>` is empty. The worktree is inside the read root, so reopen the moved sources from there to prove they open and render with no absolute path back to the main checkout. Each server is one shared session for every agent on the machine, so one ticket holds them at a time; close or save your documents before handing over.

**Private artwork stays out of Git.** Nothing redacts a capture. When one that shows the card area or the open card tag has to go into Git or be published elsewhere, reopen #51, deferred until then: its [closing comment](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/51#issuecomment-8040034962) records a design for blanking the cards as they load. Until that is built, blank them by hand, as follows.

Seat captures show the supplied card faces in two places: the card tray at the bottom left, where a face lies on top of each of the two piles ([MAIN-VIEW.md](../../art/atlas/MAIN-VIEW.md#the-card-piles)), and the open card tag, whose face fills its left side ([CARD-TAG.md](../../art/atlas/CARD-TAG.md)). Before committing anything derived from a capture, whether a frame, a crop or an image embedded in a FigCraft or VectorCraft source, blank both piles' top cards and the tag's face as `art/proposals/issue-67/tray-*.png` do, then inspect every slot zoomed in. #64 and #65 committed card faces through this route. A capture taken while a card is played ([the card advance](../../art/atlas/MAIN-VIEW.md#the-card-advance)) also shows the private card back, on the draw deck and on the card in the air, and a face on that card wherever it is: blank the whole card tray in such a frame.

## Ordering pictures from Gemini

Every picture commissioned from Gemini, such as a concept or the angled views of a piece to be modelled, is ordered through `scripts/next-picture` ([foundation 4](../foundation/04-art-and-assets.md#authoring-boundary)). You write one request for each chat. The owner runs the command, attaches the pictures, sends the prompt and downloads what comes back.

A request is a folder in `~/.local/share/cuba-libre-unfolded-pictures`, outside Git, as the pictures that come back are. Name it after its issue, such as `863-2a-ruins`:

- `prompt.txt` holds what the owner pastes. Ask for whatever you need to know to be drawn: the owner found on 2026-12-30 that Gemini answers with a picture and no words.
- `images/` holds the pictures to attach, `01-…`, `02-…`, in the order in which the prompt speaks of them. With nothing to attach it is there and empty. Keep the card faces and the card back out of them ([foundation 4](../foundation/04-art-and-assets.md#layout-authority) keeps both private).
- `names.txt` is for a chat that gives several pictures: a name for each, without an ending, one to a line, in the order of the prompt. Without it the one picture gets the folder's name.

`scripts/heavy scripts/next-picture list` shows which requests are waiting. It does not look at the prompt or at `images/`, so look over both yourself. Then give the owner the command:

```sh
scripts/next-picture        # the first request that lacks a picture
scripts/next-picture ruins  # one request, by its name or a part that no other has
```

The picture arrives in the request's folder under its name, with a `receipt.txt` of what was sent for it. A second attempt gets a folder of its own. The program is the shared [`unfolded-drawing-requests`](https://github.com/joeloverbeck/unfolded-tabletop/blob/main/drawing-requests/src/lib.rs), and the head of that file says the rest.

## Verification before relying on an editor

Use MCP initialization, tool discovery, and document inspection for each registered command. Probe a newly registered server from a restarted session through its own MCP tools. A bounded disposable probe should save an empty native document under `art/.mcp-probe*`, verify that saving outside `art/` is refused, and remove only its own probe files. Probe output is not designed art. A later art task must separately render and inspect the actual design, preserve its editable source, and confirm the exported file opens through the intended consumer.

Current setup verification results are recorded in [founding evidence](../research/founding-evidence.md). No graphical asset should be authored by application code to work around a failed editor connection.

## When an editor seems unavailable

Run this preflight before reporting an MCP editor unavailable or switching authoring route. Each step separates one cause; report the first that fails, with its output. Every step only reads, so a running editor and its open documents stay as they are.

1. **Missing tooling.** `command -v vectorcraft-cli effectcraft-cli photocraft-cli figcraft-cli` prints each registered command. For Blender, take its executable and add-on location from the session's MCP configuration. Both clients run the `mcp-for-blender` package: Claude Code through this repository's `.mcp.json` entry `blender`, and Codex through `[mcp_servers.blender]` in the user-level Codex configuration, which also names the add-on directory. On this machine Blender is the portable `~/.local/opt/blender-5.3.0-linux-x64/blender`, with the add-on in its `portable/scripts/addons`. Reinstall an absent Craft tool as "Installed tools and recovery" describes. Report an absent Blender: installing an editor is its own selected work.
2. **Stopped application.** The four Craft servers are stdio processes the client starts; a stopped one returns after reconnecting the MCP server or restarting the session. Blender's MCP server only relays to a running Blender: `pgrep -x blender`. If it is not running, start the configured Blender normally (not with `-b`); its add-on starts the listener once the startup file loads.
3. **Inactive listener.** `ss -ltn 'sport = :9876'` shows the add-on's loopback listener. With Blender running but no listener, start the server from the add-on's sidebar panel.
4. **Handshake failure.** The listener answers a read with `"status": "success"`: `(printf '{"type":"get_scene_info","params":{}}'; sleep 5) | nc 127.0.0.1 9876`. Keep the input open, as here: the add-on drops a connection whose input ends before it replies. For a Craft server, a handshake failure is an MCP initialization error in the session; quote it.

If you started Blender for the check, quit it afterwards.

## Blender from Claude Code

`.mcp.json` registers the Blender MCP as `blender`, pinned to `mcp-for-blender` 2.3.1 as in baseball-highlights-unfolded. Its server only relays to a running Blender, and a session connects to it only at startup:
1. Start the portable Blender normally, not with `-b`.
2. Confirm the listener (preflight steps 2–3).
3. Start or resume the Claude Code session.

Its code-execution tool runs Python inside that Blender, which suits building and inspecting a model interactively.

For a batch render, or when no Blender is running, drive the portable Blender headless instead:

```sh
~/.local/opt/blender-5.3.0-linux-x64/blender -b --factory-startup --python <script> -- <args>
```

EEVEE renders headless on the founding machine.

**Memory.** Run one Blender job at a time, under the shared lock and in its own scope:

```sh
flock <main checkout>/local/blender.lock systemd-run --user --scope --collect -q \
  -p MemoryHigh=4G -p MemoryMax=5G -p MemorySwapMax=0 -- <blender command>
```

In #66, two concurrent jobs, a 6144×3456 composite and a crop, took 6 GB and froze the owner's terminal. Never use Blender just to crop a PNG; crop with PhotoCraft. If a render cannot fit in 4 GB, stop and report it. A Blender the MCP drives counts as that one job: start it through the same `flock` and scope, and run no headless job beside it.

**Rust-only boundary.** The script operates Blender through its own Python API, as the Blender MCP's code execution does and as the Atlas map was built. It is editor operation, not a project tool or test oracle. So:
- Keep the script, or the code sent through the MCP, out of Git, saved with its log under `local/verification/<issue>/` so the evidence can be re-run.
- Commit the `.blend` source and its exports, with a prose record of the construction (as `art/atlas/TERROR.md` does).
- Committed checks of a shipped asset are Rust tests.

**Gameplay-scale previews:** start from [`art/stage/preview-stage.blend`](../../art/stage/README.md) instead of rebuilding the app's camera, light and pieces.

**Exporting a loop of L frames to glTF:**
- Render frames 0 to L−1.
- Key frames 0 through L, with frame L equal to frame 0.
- Export with `frame_end = L` so the wrap key is included.
- Use `export_animation_mode='SCENE'` with `export_anim_scene_split_object=False` for one clip.

`tests/integration/terror_token.rs` checks the shipped bell's seam, duration and entity names; give each new loop a test of the same properties.

## Animated mesh checks

Run these on every animated alternative before the owner sees it, and again on the production asset:

- **Seam:** frame L renders pixel-identical to frame 0.
- **Interpenetration:** on every frame 0–L, the world-space BVH overlap (`mathutils.bvhtree`) of each moving part against every part it can reach is empty. Exclude by name only parts that are joined on purpose, such as an axle in its bearing.
- **Negative control:** break the motion's constraint once (for example, remove a limit) and confirm the checks flag it.

Report the three results with the alternatives.
