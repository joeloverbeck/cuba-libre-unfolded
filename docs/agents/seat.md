# Development seat

The shared development seat drives the same Bevy scene, UI and input path as a window, without opening one. It uses a fixed manual clock and disables Winit and pipelined rendering, so it cannot establish physical mouse comfort.

It is distinct from a faction player's connection (foundation 5). It has no authority to invent legal game choices: it offers only what the rules authority lists.

## Launch and connect

From the checkout root, use `jq`, the private card directory from the [README](../../README.md#build-and-launch), and an isolated verification save. Package the three binaries in the [managed build scope](parallel-work.md#builds) first, then run them directly, outside that scope. The detached seat keeps serving after the launcher exits.

```sh
mkdir -p local/verification &&
run=$(mktemp -d local/verification/seat.XXXXXX) &&
socket="$run/seat.sock" &&
printf 'Launch logs in %s\n' "$run" &&
scripts/heavy scripts/package-review-binaries "$run/bin" >"$run/build.log" 2>&1 &&
"$run/bin/cuba-libre" \
  --cards "${XDG_DATA_HOME:-$HOME/.local/share}/cuba-libre-unfolded/cards" --save "$run/task.json" \
  --agent-seat --socket "$socket" \
  >"$run/launch.jsonl" 2>"$run/launch.stderr" &&
  jq -ce 'select(.status == "ready") | {status, revision: .observation.revision}' "$run/launch.jsonl"
```

Once the launcher reports `ready`, connect to the seat.

```sh
"$run/bin/cuba-tools" seat --brief "$socket" '{"op":"observe"}'
"$run/bin/cuba-tools" seat --brief "$socket" '{"op":"point","revision":0,"component":"standing:0"}' '{"op":"settle"}'
"$run/bin/cuba-tools" seat --brief "$socket" "{\"op\":\"capture\",\"path\":\"$PWD/$run/standing.png\"}"
"$run/bin/cuba-tools" seat --brief "$socket" '{"op":"activate","revision":0,"component":"option:terror"}' '{"op":"settle"}'
"$run/bin/cuba-tools" seat --brief "$socket" '{"op":"activate","revision":0,"choice":"0:terror"}' '{"op":"settle"}'
"$run/bin/cuba-tools" seat --brief "$socket" '{"op":"activate","revision":1,"component":"step:end-terror"}' '{"op":"settle"}'
"$run/bin/cuba-tools" seat --brief "$socket" '{"op":"activate","revision":1,"choice":"1:end-terror"}' '{"op":"settle"}'
"$run/bin/cuba-tools" seat --brief "$socket" '{"op":"quit"}'
```

- **Launch.** The launch command returns with status 0 when it admits the seat. The seat keeps serving in the background. The full `ready` response is in `launch.jsonl`.
- **Logs.** The run directory keeps `build.log`, `launch.stderr`, and `seat.sock.log` for diagnosing a failed build or launch.
- **Connections.** Each `cuba-tools seat` invocation is its own connection, and closing it does not end the session.
- **Session end.** The session ends at `quit`, at the table's own exit, or after 30 minutes without a request; then the socket is removed.
- **Second launch.** A launch on a socket where a seat still answers is refused and leaves that seat untouched: send it `quit` or choose another path.
- **Memory.** A seat launched directly is in no managed scope. The native suite runs four apps at once in that scope ([parallel-work.md](parallel-work.md#builds), "Native suite").
- **Size.** Add `--seat-size 1920x1080` or `--seat-size 2520x1080` to exercise wider surfaces through the same renderer. The default is 1920×1280, and sizes run from 640×480 to 4096×2160. `--seat-size 3840x2160` is [the owner's display](#the-owners-display).

## Native owner handoff

Before exact review of changed table text, capture the affected surfaces at 3840×2160 and inspect them at 1:1. Exercise one reachable space per distinct new or changed Operation reason. Pay first to exercise an already-paid reason. For a fixed tag row, use the [native hover test](../../tests/native/space_reason.rs) to check the drawn bounds with the actual text and emblems. Include affected refusals and editions when their text changes. Put the passing run and captures in the ticket handoff.

Build the executables from the reviewed checkout into the review package with `scripts/heavy scripts/package-review-binaries "$package"` (requires `jq`). Include them all in the package manifest. Have the replay script launch the packaged game and call `"$package/cuba-tools" seat`. Keep the input and recovery saves with their recorded hashes, and run each branch on a fresh copy. When a focused run on the reviewed head produces the owner's checkpoint, package and rehearse it before starting the serial native shards.

For a comparison package, make `review.sh --help` list every variant and position, their defaults, and which positions use a playable save or a read-only fixture. Put the recommended comparison commands and what to inspect in the package's `REVIEW.md`. Keep names stable when replacing a package to repair it. Before handoff, run help and the listed commands from a fresh terminal outside the checkout without touching the owner's saves.

For map selection, pair a sparse ordinary **Home** view with close views of the tightest legal land arrangement and the fullest Economic Center. Use the same checkpoint or named fixture and physical piece scale across variants. Use each variant's ordinary Home framing and match the close-view camera poses. Record framing differences caused by the map scale. Record the smallest piece's projected dimensions, its quantity text size in pixels, the tightest fit and any pose-dependent overlap. Ask the owner to judge readability at their normal viewing distance before promoting the layout. Use the [packaged resize and zoom rehearsal](native-tests.md#packaged-resize-and-zoom) when window sizing or zoomed text behavior changes.

Begin the faction-player invitation with the runnable launcher commands. Give the actual package path so each command works from a fresh terminal. If the package provides `player.sh`, show the two alternatives (`player.sh codex` and `player.sh claude`) with their full paths. For a checkout install, use the commands from `cuba-tools player-folders`. Tell the owner to run one launcher per seat, then use **Hand over** and **Copy its line** and paste the line at that player's prompt. Label the proposed provider lineup as a suggestion unless the owner selected a particular lineup for the run.

Follow the owner’s launch instructions in order at their display size. Capture the first decision frame before hover, focus, pin or click. Compare what each instruction promises with the frame visible at that step, including the choices and their spacing. If a briefing requires input, name that input in the instructions. Inspect the result after committing. Run the packaged replay from outside the build checkout using its packaged executables.

Capture every briefing, tag and popover the steps open, and read each as a player would: a word alone on a line, a citation split across lines, and a preview that names pieces without saying which stay and why are findings, as illegible text is. #175 called every text legible; the owner then found a stranded word in a briefing it had not captured, and a preview that read as if it affected Guerrillas it could not.

When the goal names an effect, give the visible choices that produce it. For example, click **Havana** on the map; in its popover the row targeting Syndicate previews the effect on its open Casino. Click **Pay 2 · Assault in Havana** to commit. The Casino stays in Havana, flips closed and reduces the Open Casinos count by one.

## The owner's display

[Foundation 4](../foundation/04-art-and-assets.md) records the owner's display, which is 3840×2160. One pixel is 0.18 mm, and GNOME runs it at 125% scaling.

- **`xrandr` reports 6144×3456, which is not the display.**
  - The game enables only Bevy's `x11` backend, so on the owner's Wayland desktop it runs through Xwayland.
  - With GNOME's `xwayland-native-scaling`, Xwayland gives X11 clients a screen twice the 3072×1728 logical desktop, and `Xft.dpi: 192`. The game therefore sees a scale factor of 2 and draws an image up to 6144×3456, which GNOME shrinks by 0.625 to the panel.
  - `xrandr` prints that virtual screen as `6144x3456 … 700mm x 390mm`.
- **Measure the display itself from the panel's own records.** `~/.config/monitors.xml` gives its mode and GNOME scale, and `/sys/class/drm/card*-*/modes` and `edid` give its native modes and millimetre size. `xrandr` and `xdpyinfo` describe the Xwayland screen.
- **The game draws up to about 2.6 times the pixels the panel shows.** Whether a native Wayland window should replace this is [arkham-unfolded#190](https://github.com/joeloverbeck/arkham-unfolded/issues/190)'s question. That issue also carries the owner's report of a motion blur while panning in Arkham.
- **A 3840×2160 capture is the owner's display at real size.** Every interface size follows the window, not the desktop's scale factor ([ADR 0002](../adr/0002-sizes-follow-the-window-not-the-desktop-scale.md)). The seat, at scale factor 1, therefore draws what the panel shows when the game fills it.
- **Judging legibility:**
  - Inspect a native 3840×2160 capture at 1:1, and report the smallest text's height in pixels and in millimetres. `table.counts` and the drawn-text fields give type sizes and bounds.
  - Judge a FigCraft export at ×0.625 of its 6144×3456 frame. At 100%, a full-size export shows everything at least 1.6 times larger than the game does.
  - The owner's playtest on the display remains the final legibility judgement.

## Requests and replies

- Use the actual observed revision and the exact component and choice names.
- `cuba-tools seat` uses the shared JSON-line transport. It exits nonzero for refused, missed or skipped replies, for malformed or missing ones, and has a 180-second response deadline.
- A refusal stops the later mutations on its connection (they are `skipped`): reconnect and observe before deciding again.
- `{"op":"advance","steps":216}` steps the table's clock 216 steps of 1/60 s with no input, settled or not. After a test changes the table in process, such as a resize, `advance` before `settle`: `settle` on a settled table returns before it sees the change.
- Key requests look like `{"op":"key","revision":0,"key":"Home"}`. See [Keys](#keys).
- `point` rests the pointer on a named component or choice, at a revision.
- `scroll` turns the wheel over it by `y` lines (and optional `x`), e.g. `{"op":"scroll","revision":0,"component":"space:havana","y":-2}`.
- `drag` presses `button` (`left`, `right` or `middle`) on it, moves the pointer by `x` and `y` logical pixels, and releases, e.g. `{"op":"drag","revision":0,"component":"space:havana","button":"right","x":120,"y":30}`.
- `capture` writes a screenshot to `path`. Two captures of one position can differ in the water's frame and the Terror bells' motion, because the table's clock steps until loading settles: `table.water_frame` and `table.terror[].seek` say which were drawn. Compare captures that agree on both, and open each before trusting its name: a save may hold later decisions than its name says.

### Brief replies

Every full reply carries the whole rules observation and the whole table: many kilobytes. `cuba-tools seat --brief SOCKET [REQUEST ...]` prints each reply as one short JSON line instead:

```json
{"status":"observed","revision":4,"settled":true,"choices":[{"id":"4:end-terror","label":"End Terror","supported":true},{"id":"4:terror:santiago","label":"Terror · Santiago de Cuba","supported":false,"explanation":"R 3.3.4. Terror already resolved here: each space at most once per Operation (R 3.1)."}]}
```

- It keeps the reply's `status`, `revision`, `settled` and `error`, when present.
- It keeps each rules choice's `id`, `label` and `supported`, and the `explanation` of an unsupported one.
- It drops everything else: the rest of the observation, the table, and component names. Observe without `--brief` when you need those.
- A reply without an observation keeps only its envelope fields. A line that is no JSON reply with a `status` prints as it came.
- Exit status, stderr and request handling are the same with and without the flag.

## Keys

| Key | Effect |
|---|---|
| Camera keys | Orbit, zoom, pan and Home framing, as [the play guide's "Camera and keys"](../playing.md#camera-and-keys) lists them. |
| `Tab` | Moves keyboard focus through the action choice's options (`option:pass` … `option:terror:kidnap`) and its commit, or `seat-strip:take-back` in the commit's place while an agent's faction decides (#206). During Terror it also moves through `briefing-ribbon`, `briefing-tab:kidnap`, `briefing-tab:terror` and the execution panel's steps. While map targeting is active (`table.map_targets` is not null), it then moves through the spaces as `space:<space>`: the selectable ones, then the blocked ones, then the no-effect ones (#169), then the unpayable ones (#180), each group in `observation.spaces` order (#168). A focused space opens its tag after the hover dwell. While a space's popover is open, its choosable rows `popover:row:<action>` and its button `popover:commit` follow that space. Then the marker supply `marker-supply` (#173), the Available Forces rows `available:government`, `available:26july`, `available:directorio` and `available:syndicate` (#160), `proclamation:write` when available, `card:current`, `card:preview`, `pile:played` and `pile:deck`, whose tags focus opens after the hover dwell, `editions` while the pile of editions lies there (#208), the seat controls `seat:<faction>:…` and `seat-line:copy` (#206), and last `quit`, Save · quit, whose tag focus opens too (#174). |
| `Escape` | Closes an open card tag, alone; otherwise the sheet with a seat's line, alone; otherwise unpins or closes the briefing; cancels an open transfer (Wait in a giver's decision); closes an open space popover, piece popover or briefing tag. Closing a space popover while keyboard focus is on its space, rows or button puts focus on its `space:<space>`; one the pointer opened leaves focus where it was. A focused or hovered card's tag stays closed until focus or the pointer moves on. |
| `Backspace`, `0`–`9` | Edit the transfer amount. |
| `ArrowLeft`, `ArrowRight` | Browse open Broadsheets, turn an open edition's pages, or orbit the map. |
| `ArrowUp`, `ArrowDown` | Scroll an open Broadsheet or orbit the map. |
| `F1`, `F2`, `F3`, `F4` | Hand Government, 26July, Directorio or Syndicate over to an agent, or take it back ([Hosting a faction's session](#hosting-a-factions-session)). Taken at any time, also while a die or a card is in the air. |
| `Enter`, `Space` | Activate the focused control, which the request must name in `"focused"`, e.g. `{"op":"key","revision":0,"key":"Enter","focused":"option:pass"}`. On a focused space they open or close its popover as a click does, e.g. `{"op":"key","revision":1,"key":"Enter","focused":"space:santiago"}`; on a popover row they choose it; on `popover:commit` they commit. |

- A landed Kidnap die closes with Enter naming its Continue: `{"op":"key","revision":4,"key":"Enter","focused":"kidnap-die:continue"}`.
- While the die is in the air, Enter or Space naming `kidnap-die` skips the tumble; the seat refuses other input as busy (#87).
- While a played card is in the air (`table.pending` names `card advance`), the keyboard is on `card-advance`: Enter or Space naming it lands the cards at once, e.g. `{"op":"key","revision":12,"key":"Space","focused":"card-advance"}`. An `activate` naming any shown component lands them too, as the owner's click anywhere does: on `area:cards`, a card, a pile, a space of the map or a decision's control. Either does nothing else: no choice is committed, no space picked, no option pinned and no tag opened or closed. An `activate` naming a choice, and any other input, is refused as busy (#145).

### Proclamation composer

Activate `proclamation:write` (**Draft dispatch**, accessible name **Write a proclamation**) or press `KeyP` [when the writer is available](../playing.md#writing-a-proclamation). Tab can focus it and Enter naming `proclamation:write` opens it. Select `proclamation:author:<faction>` using `government`, `26july`, `directorio` or `syndicate`. The writing field is `proclamation:field`. It accepts letter keys named by case, digits, punctuation, `Space`, `Enter` for a line break, arrows, `Home`, `End`, `Backspace` and `Delete`. Name the field in `focused` for Space and Enter.

Tab cycles the authors, field, `proclamation:compose:return` and `proclamation:publish`. Press Enter naming the focused control to activate it. Escape returns to the choice, preserving the draft for the open card. `table.proclamation_composer` gives the selected author, card and opened revision, current draft and count, spent allowance, focus, refusal and the rendered bounds of named parts. It is null when the sheet is closed.

## Components

Name these in a request's `"component"`. Families use `<…>` for the varying part.

| Component | Where | What it does |
|---|---|---|
| `standing:0`–`standing:3` | Victory standings | Hover target for a faction's standing tag. |
| `margin:0`–`margin:3` | Victory margins | Hover target for a faction's margin tag. |
| `aid`, `us-alliance`, `resources`, `cash` | Top display | Each opens its tag. |
| `marker-supply` | The marker supply in the top band: the marker, the number and "of 20", inside `area:marker-supply`, whose corners stay bare | Hover or focus opens its tag after the shared dwell (#173); a click changes nothing. The same name is a Tab stop. |
| `available:government`, `available:26july`, `available:directorio`, `available:syndicate` | Available Forces ledger, a faction's row | Hover or focus opens the faction's tag after the shared dwell (#160); a click changes nothing. The same names are Tab stops. |
| `space:<space>`, e.g. `space:havana` | Map | Opens the popover for a selectable, blocked, no-effect or unpayable space in a map decision. A space under an overlaid area is covered. The reply is `missed` and names what covers it. These spaces are also Tab stops ([Keys](#keys)). |
| `area:<area>`: `area:outside-influence`, `area:standings`, `area:resources`, `area:available-forces`, `area:marker-supply`, `area:sequence-of-play`, `area:decision`, `area:save-quit`, `area:cards`, `area:propaganda`, `area:seats`, and `area:editions` while the pile of editions is there | An overlaid area's own rectangle, beneath its controls | Does nothing: it takes the pointer, so a scroll, a drag or a press there neither moves the camera nor reaches the map. The seat rests on a bare part of the rectangle. |
| `card:current`, `card:preview` | Card piles: the face-up card on the played pile and on the draw deck | Hover target for the card's tag; activating pins or unpins it. Enter or Space naming the focused card does the same. Nothing in the match changes. |
| `seat:<faction>:hand-over`, `seat:<faction>:copy`, `seat:<faction>:take-back`, with `government`, `26july`, `directorio` or `syndicate` | A faction's seat card ([SEATS.md](../../art/atlas/SEATS.md)) | Hands the faction to an agent, copies its line and opens its sheet, or takes it back. The controls for the current seat state are Tab stops during ordinary play and accept clicks while a die or card is in the air and over the transfer scrim. During a Broadsheet, the seat card accepts **Take back**. Return to the table to use **Hand over** and **Copy its line** with the pointer. |
| `seat-line:copy` | Copy again, on the sheet with a seat's line | Copies it again. The sheet's own rectangle is `seat-line`, which takes the pointer and does nothing. |
| `seat-strip:take-back` | The strip at the decision panel's foot while an agent's faction decides | Takes the deciding faction back. Absent where the build ends. During a Broadsheet, use the seat card's **Take back**. |
| `edition` | The whole window while an edition is open ([NEWSPAPER.md](../../art/atlas/NEWSPAPER.md)) | Activating it, Escape, or Enter or Space naming it, puts the edition away and decides nothing. Nothing beneath it can be activated or pointed at: the reply names `edition`. |
| `edition-tab:<n>` | A reopened edition's tab | Turns to the card's edition *n*; Tab turns to the next. |
| `editions` | The pile of the current card's editions beside the Propaganda pips | Opens the latest again; a Tab stop. While an edition is open it puts it away. |
| `quit` | Save · quit, the plate in the bottom-right corner (#174) | Hover or focus shows its hovered plate and opens its tag after the shared dwell. Activating it, or Enter naming it, closes the game: every decision is already saved, so the same `--save` resumes the match. The reply to that request is `exited`, and the session ends. |
| `notice-slip` | The notice slip above the seat cards and Save · quit, while it is shown (#174) | Activating it dismisses the slip. `table.notice` keeps the words. |
| `pile:played`, `pile:deck` | Card piles: each pile's count disc, its visible side and its caption. The seat rests on the disc first. While a card is in the air no disc is shown, and it rests on the middle of the pile's side and caption. | Hover target for the pile's tag, which focus opens too. Activating it changes nothing; the tag has no pin. |
| `option:<option>`, `option:pass` … `option:terror:kidnap` | Action choice | Pins the option. |
| `option:directorio:pass`, `option:directorio:limited-operation`, `option:event:unshaded`, `option:event:shaded` | Directorio's handoff after Kidnap | Opens or pins an option's briefing. |
| `option:rally:beneficiary:<faction>`, `option:rally:sierra-maestra:place:<n>` | Unshaded Event | Opens or pins a beneficiary or Rally procedure. Commit the pinned option by its offered choice ID. |
| `option:government:<option>`, e.g. `option:government:assault` | Card 18 opening | Opens or pins an option's briefing. |
| `option:end-assault`, `option:transfer`, `option:remove`, `option:done-removal` | Government's Assault | Pins the ending or the corresponding transfer or removal step and opens its briefing. Commit using the offered choice ID. The panel lists no space (#169): Assault's spaces are picked on the map. |
| `choice-commit` | Action choice | Commits the pinned option. |
| `briefing-ribbon` | Terror | Reopens the briefings. |
| `briefing-tab:kidnap`, `briefing-tab:terror` | Briefing tag | Switches the briefing. |
| `eligibility:pass`, `eligibility:operation-only`, `eligibility:operation-special-activity` | Eligibility indicator | Hover targets for each box's tag. |
| `step:kidnap`, `step:transfer`, `step:remove`, `step:end-terror`, `step:back-to-choice` | Execution panel (EX-A) during Terror | Pins the step's tag. The commit is then the pinned step's choice. Terror's targets are no steps (#171): `space:santiago` or `space:oriente` opens the space's popover, and `popover:commit` commits its chosen row. |
| `execution-commit` | Execution panel | The commit while it is disabled. |
| `kidnap-die` | Kidnap die tray | Skips the tumble while the die is in the air. |
| `kidnap-die:continue` | Landed die | Continues past the result. |
| `transfer:tab:<faction>`, e.g. `transfer:tab:syndicate` | Transfer modal | Selects the counterpart. |
| `transfer:direction:give`, `transfer:direction:ask` | Transfer modal | Sets the direction. |
| `transfer:quick:1`, `transfer:quick:2`, `transfer:quick:max` | Transfer modal | Sets the amount. |
| `transfer:slider` | Transfer modal | Sets the amount. |
| `transfer:field` | Transfer modal | Focuses the amount field for the digit keys. |
| `transfer:primary` | Transfer modal | The primary button while no amount can commit; its activation shows why. |
| `pending-open` | Top band | Shows a waiting transfer decision again (choice `<revision>:reopen`). |
| `popover:row:<action>` | Space popover | The row for `<action>`. |
| `popover:row:recruit`, `popover:quantity:<n>` | Paid Rally popover | Focuses recruitment and selects an offered quantity for the preview. These controls leave the match revision unchanged. |
| `popover:row:exchange`, `popover:exchange:<n>` | Paid Rally popover | Previews an offered Base exchange. When several mixes are offered, `<n>` is the number of Underground Guerrillas to return. |
| `popover:row:recover` | Paid Rally popover | Previews turning all Directorio Guerrillas there Underground. |
| `popover:commit` | Space or piece popover | Commits. In The Twelve's popover it is **Remove N Guerrillas**, enabled only when the quantities make a complete offered mix. |
| `popover:casino-close`, `popover:casino-return` | Casino popover during Construct | Commit closing the selected quantity in place or returning it to Available. A closed group offers return. |
| `popover:quantity:minus`, `popover:quantity:plus` | Piece popover | Steps the quantity. |
| `popover:group:<faction>-<face>:minus`, `popover:group:<faction>-<face>:plus` | The Twelve's popover (design A) | Steps how many of one faction/face group to return, for example `popover:group:directorio-underground:plus`. Each stops at the group's count and at the quota. The match revision stays unchanged. |
| `popover:back` | The Twelve's popover | Discards the selected quantities and closes the popover. |
| `popover:cancel` | Piece popover | Cancels. |
| `own-piece:<space>:<group>` | Removal mode | Opens an executing faction's piece popover. This is the focused name in Construct's management. Pointer activation uses `piece:<space> <faction> <Kind> <State>`, for example `piece:pinar-del-rio Syndicate Casino Open`. Use `M26` for 26July and `Directorio` for Directorio. |

[`art/atlas/EXECUTION.md`](../../art/atlas/EXECUTION.md) lists every name in the execution panel.

The proclamation reader exposes `proclamations` or `KeyR` to open the public record, and `proclamation:previous` and `proclamation:next` when another document is available in that direction. Use `proclamation:return`, Escape, or Enter or Space naming `proclamation:return` in `focused` to acknowledge and close the page. Later arrivals stay unread. While reading, `seat:<faction>:take-back` reclaims that seat and cancels its held choice. `table.proclamations` reports the publication-ordered `documents` with their author, card, exact text and read state, the `unread` count, and the one-based `open` document number. An open page adds `a proclamation` to the faction seats' `holding` list. If an acknowledgement fails to save, `save_error` reports the failure and the page stays open and unread.

## Choices

Each choice id starts with the revision it was offered at. Submit supported ids from the observation's `choices` (or a `--brief` reply). To preview an option, use its component.

| Choice | Meaning |
|---|---|
| `<revision>:m26:event` | Pin `option:m26:event` for the Sierra Maestra Manifesto. Commit using the offered choice to start the Event. |
| `<revision>:manifesto:decline` | Pin `option:manifesto:decline` for the decision owner's decline and next handoff. Commit using the offered choice. |
| `<revision>:manifesto:place:<space>:<mix>` | Open `space:<space>`, select `popover:row:manifesto:place:<space>:<mix>`, then activate `popover:commit`. Read the offered ID for the chosen faction and mix, for example `<revision>:manifesto:place:santiago:guerrilla-base`. `preview.placement_available_forces` reports each piece group and its Available count before and after the move. The preview also gives changes in `control` and `standings`. |
| `<revision>:directorio:rally` | Pin `option:directorio:rally` and confirm Rally without a Special Activity after the Manifesto. |
| `<revision>:directorio:operation` | Inspect Directorio's options for other Operations and accompanying Special Activities. |
| `<revision>:paid-rally:<space>:place:<n>` | Pay 1 Resource and use the space, placing the offered number of Directorio Guerrillas Underground. Open `space:<space>`, choose `popover:quantity:<n>` when several quantities are offered, then activate `popover:commit`. A held Directorio player submits the same revision-bound choice. |
| `<revision>:paid-rally:<space>:base:<n>` | Pay 1 Resource, return `<n>` Underground and `2 − <n>` Active Directorio Guerrillas, and place a Directorio Base from Available Forces. |
| `<revision>:paid-rally:<space>:flip:<n>` | Pay 1 Resource and use the space. All `<n>` Active Directorio Guerrillas there turn Underground. Zero applies when no Guerrillas change face. |
| `<revision>:paid-rally:finish` | Pin `option:paid-rally:finish` and confirm **Finish Rally**. The result adjusts Eligibility for card 20 and offers the human **Advance to The Twelve**. The faction client reports `decision.stands: card`. |
| `<revision>:pass`, `<revision>:terror` | 26July's supported action choices on card 17. On card 20 these are inspection choices. |
| `<revision>:event:shaded` | Listed for inspection at 26July's card 17 opening decision. Directorio can choose Alberto Bayo's shaded text after Kidnap. Pin its option to preview the flips. On card 20, 26July pins `option:event:shaded` and commits it to open The Twelve's shaded Event; the explanation names the spaces tied for the most Guerrillas and the number to remove. |
| `<revision>:the-twelve:remove:<space>:<mix>` | While The Twelve's shaded Event is open, returns one legal mix from a space tied for the most Guerrillas. `<mix>` names each group returned as `<faction>-<face>-<n>`, joined by commas in faction order, Underground before Active: `<revision>:the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1`. Every mix of exactly the quota is offered, and `observation.the_twelve.targets` gives each tied space's count, quota and groups. At the table, open `space:<space>`, set the quantities with `popover:group:<faction>-<face>:plus` or `:minus`, then activate `popover:commit`. Its `preview` gives the returns, `control`, `standings` and the next decision. With no Guerrilla on the map the Event offers instead `<revision>:the-twelve:remove-none`, a panel row: pin `option:the-twelve:remove-none` and confirm it. It returns nothing, names no space (R 5.1.3) and leaves `observation.the_twelve.removal.space` null. |
| `<revision>:resolve-shaded` | Resolves the shaded Event after Directorio has chosen that text. |
| `<revision>:event:unshaded` | Listed for inspection at 26July's opening decision and at Directorio's handoff after Kidnap. |
| `<revision>:directorio:pass`, `<revision>:directorio:limited-operation` | Directorio's other legal options after Kidnap. Read their briefings for what they do and the build limits. |
| `<revision>:rally:beneficiary:26july`, `<revision>:rally:beneficiary:directorio` | Directorio chooses the beneficiary of Alberto Bayo’s unshaded Rally. |
| `<revision>:rally:sierra-maestra:place:0`, `<revision>:rally:sierra-maestra:place:1`, `<revision>:rally:sierra-maestra:place:2`, `<revision>:rally:sierra-maestra:place:3`, `<revision>:rally:sierra-maestra:place:4` | 26July chooses how many Guerrillas to place Underground in Sierra Maestra when its Base qualifies. The offered quantities range from 0 to the ceiling the board and Available Forces allow. |
| `<revision>:advance-card` | The human saves the transition from a completed card 17, 18 or 19 to the preview card. On card 20, inspect both Event texts and 26July's other choices through their `option:` components or through the held faction view. |
| `<revision>:government:pass` | Pin `option:government:pass` to preview the income, then commit using the offered choice. On card 20, after Syndicate's Pass, it is Government's 2nd Eligible Pass, offered for inspection only. |
| `<revision>:government:event` | Government's Pact of Caracas briefing. |
| `<revision>:government:train`, `<revision>:government:garrison`, `<revision>:government:sweep` | Government's opening Operation briefings. |
| `<revision>:government:assault` | Opens Operation Only Assault. |
| `<revision>:assault:<space>:<plan>` | Pays for the space and resolves the plan at once (#169). Every unpaid space's plans are offered together while Assault is open. A plan names the factions it targets, only those with a piece Assault can affect there, with a short capacity's split: `assault:havana:syndicate` closes Havana's Casino. `assault:<space>:none` is the one plan that removes nothing; it pays the same cost and changes nothing else. Each choice's `site` states its `space` and whether it has an `effect` there. Commit it from the space's popover: pick `space:<space>`, choose its row, then `popover:commit`. |
| `<revision>:end-assault` | Finishes Assault and records Operation Only. |
| `<revision>:syndicate:construct` | Opens Construct as Operation Only after Government Passes on card 18, and as Syndicate's 2nd Eligible Operation without a Special Activity on card 20, after 26July's Event, recorded in the Operation + Special Activity box (local policy; R 2.3.4 names no box). |
| `<revision>:syndicate:construct-profit` | Card 20, 2nd Eligible after 26July's Event: opens Construct with Profit (R 2.3.4, 4.1). It replaces the inspection-only `syndicate:profit` there. |
| `<revision>:profit` | **Use Profit** during Construct with Profit, before, between or after paid spaces: opens Profit mode, which pauses Construct, on the Place side where it can place Cash, else on the Close side. Refused once Profit is used, while a transfer is open, or when neither side can commit: no open-Casino space has a Guerrilla or cube with Cash Available and no open Casino or Syndicate Cash is on the map, or, before any paid space, no space could be paid after Place Cash or after any selection of the Close side ([local policy](../local-rule-policies.md#profit-before-construct-on-card-20)). |
| `<revision>:profit:side:place`, `<revision>:profit:side:close` | In Profit mode, the switch: **Place Cash · N spaces** or **Close · up to +X** (X after the cap of 49). Switching clears the other side's selection (R 4.5.1). The current side is offered unsupported, and a side that cannot commit is refused as **Use Profit** says. |
| `<revision>:profit:place:<space>:<faction>:<group>[:<n>]` | On the Place side, selects the piece to hold that space's Cash: `<faction>` is `government`, `26july`, `directorio` or `syndicate`, `<group>` is `troops`, `police`, `underground` or `active`, and `:<n>` names the group's `n`th piece already holding Cash. Pick `space:<space>`, select the row and commit with `popover:commit`. A second piece in the same space replaces the first; a third space is refused. |
| `<revision>:profit:unselect:<space>` | On the Place side, removes that space from the selection. |
| `<revision>:profit:close:<space>:<item>` | On the Close side, toggles one +3 item: `<item>` is `casino:<n>` (the space's `n`th open Casino) or `cash:<face>:<holder>:<n>` (the `n`th Cash of the space's `holder`th Syndicate Guerrilla of that face holding Cash). Each is the map tag `profit-tag:profit:close:<space>:<item>`, which submits it with one click or Enter. A selected item is also a panel row, labelled with `×`. |
| `<revision>:profit:commit` | **Profit · Place N Cash**, or **Profit · Close N Casinos (+X)** (with "Remove N Cash" for Cash): applies the whole selection at one moment (R 4.5.1). Its preview's notes name each Cash, its holder and owner, or each Casino closed and Cash removed and the gain, with the cap of 49 when it applies, and Cash Available before and after when it changes; its `resources`, `control` and `standings` give the rest. Refused with nothing selected, and on the Close side that refusal is [local policy](../local-rule-policies.md#an-empty-profit-close). Before any paid space it is refused when no space could be paid after it (local policy). Afterwards `end-construct` is refused until Construct has paid for a space (R 4.1). |
| `<revision>:profit:leave` | **Leave Profit mode · nothing done**: back to Construct, Profit unused. |
| `<revision>:syndicate:limited-operation` | Opens Syndicate’s Limited Construct as 2nd Eligible after Operation Only. |
| `<revision>:construct:<space>:open`, `<revision>:construct:<space>:place` | Pays for a Construct plan. Pick `space:<space>`, select the row and commit with `popover:commit`. |
| `<revision>:end-construct` | Finishes Construct and adjusts Eligibility. Operation Only on card 18 and card 20's Construct may finish with zero payments (local policy), on card 20 only while no Profit is committed. Limited Construct requires one paid space. On card 20 it ends the card: *Fangio* stays in preview and no `advance-card` is offered, so `observation.choices` is empty and every faction client reports `decision.stands: build-ends`. |
| `<revision>:government:transport`, `<revision>:government:air-strike`, `<revision>:government:reprisal` | Government's Special Activity briefings, including the Operations each may accompany. |
| `<revision>:syndicate:pass` | Pin `option:syndicate:pass` after either Government action to preview the Resource gain and the four factions’ Eligibility for card 19. Commit using the offered choice. On card 20, after 26July's Event, it is Syndicate's 2nd Eligible Pass: +1 Resource up to 49, and Government becomes 2nd Eligible. |
| `<revision>:government:operation`, `<revision>:government:operation-special` | On card 20 after Syndicate's Pass: Government's 2nd Eligible Operation without or with a Special Activity, offered for inspection only. The build stops at Government's decision. |
| `<revision>:syndicate:event` | Inspect Pact of Caracas after Government Passes. |
| `<revision>:syndicate:rally`, `<revision>:syndicate:march`, `<revision>:syndicate:terror` | Inspect Syndicate's other Operations, as 1st Eligible on card 18 or 2nd Eligible on card 20. |
| `<revision>:syndicate:profit`, `<revision>:syndicate:muscle`, `<revision>:syndicate:bribe` | Inspect Syndicate's Special Activities and which Operations they may accompany. On card 20, `syndicate:construct-profit` takes Profit's place. |
| `<revision>:rally`, `<revision>:march`, `<revision>:attack`, `<revision>:rally:infiltrate`, `<revision>:march:infiltrate`, `<revision>:attack:ambush`, `<revision>:terror:kidnap` | Listed so 26July's option set is complete; unsupported, with the reason in `explanation`. |
| `<revision>:end-terror`, `<revision>:terror:<space>`, `<revision>:kidnap` | Execution steps during Terror. |
| `<revision>:transfer` | Opens a Resource transfer during Terror, Directorio's Event choices, either Rally, Government's Assault, Syndicate's Construct, the Manifesto or The Twelve's shaded Event. |
| `<revision>:remove` | Opens voluntary removal during Terror, Directorio's Event choices, either Rally, Government's Assault, the Manifesto or The Twelve's shaded Event. During Construct, it opens **Manage own pieces**. |
| `<revision>:back-to-choice` | Goes back to the action choice from Terror, Limited Construct or paid Rally until the first effect. During a pending Limited Construct or paid Rally request, the human requester can use the offered withdrawal when the pending tab is showing. Unavailable in removal mode or while Kidnap is open. |
| `<revision>:paid-rally:withdraw` | Withdraws Directorio's pending request after a Rally effect has committed and returns to Rally. The requester owns the choice. Use **Withdraw request · continue Rally** when the pending tab is showing. |
| `<revision>:kidnap:roll`, `<revision>:kidnap:cancel` | Kidnap's Roll and Cancel. |
| `<revision>:remove:<space>:<group>:<n>` | In removal mode, removes `n` pieces of a stack. |
| `<revision>:remove:<space>:<group>:<n>:holder:<k>` | In Construct's piece management, when the group holds Cash (#348): returns the group's `k`th piece holding Cash with `n − 1` pieces holding none. It is offered refused, with the reason and, when no Syndicate Guerrilla would stay, the warning; the plain `remove:<space>:<group>:<n>` then returns pieces holding no Cash only. |
| `<revision>:remove:<space>:<group>:<n>:holder:<k>:cash:<destination>` | The same return with its Cash's destination (R 4.5.2): `available`, or `<faction>:<group>[:<j>]` as in `profit:place`, a Guerrilla or cube left in the space. At the table open the group's popover from its body on the slot (pointer `piece:<space> Syndicate Guerrilla <State>`, or `piece:<space> Syndicate Guerrilla <State> holder 1` when every piece of the group holds Cash; keyboard `own-piece:<space>:<group>`), select `popover:row:<the id without its revision>`, then `popover:commit`. Its `preview.notes` say where the Cash goes and who owns it. |
| `<revision>:cash-transfer` | While Construct's action list or its piece management is shown and any Cash is held: a voluntary Cash transfer, always refused ([local policy](../local-rule-policies.md#voluntary-cash-transfers)). |
| `<revision>:close-casino:<space>:open-casino:<n>` | In Construct's piece management, closes `n` open Casinos in place. Use `open-casino` or `closed-casino` for the groups in a return choice. |
| `<revision>:done-removal` | Leaves removal mode; removed pieces stay in Available. |
| `<revision>:give:<faction>:<amount>` | The executing faction gives its own Resources immediately. |
| `<revision>:ask:<faction>:<amount>` | The executing faction asks another faction for Resources. The giver decides how much moves. |
| `<revision>:back` | Closes an open transfer without moving anything. |
| `<revision>:authorize:<amount>`, `<revision>:decline`, `<revision>:wait` | The asked faction's decision. Wait sets the request aside. |
| `<revision>:reopen` | Shows a waiting decision again. |

Faction indices in choices are Government 0, 26July 1, Directorio 2 and Syndicate 3.

The observation reports `event_executor` for the faction carrying out Alberto Bayo,
`executing` for the current play window and `owner` for the current decision. During 26July's
free Rally, those are Directorio, 26July and 26July until a Resource request passes the
decision to its giver.

During the Manifesto, `transfer` and `remove` belong to 26July even during another faction’s placement turn. Pin `option:transfer` or `option:remove` to reach its confirmation. The placement choices return to the pending faction when the side decision closes.

While The Twelve's shaded Event is open, 26July has the same `transfer` and `remove` beside the `the-twelve:remove:` mixes. A removal's `preview.notes` says that it is not the Event's return, and names the Event's new targets when it changes them. When removal mode or the transfer closes, `observation.the_twelve.targets` and the mixes are derived again from the board, and a mix that is no longer offered is refused. A request moves the decision to its giver; the mixes return to 26July after the giver authorizes or declines.

`observation.finished` records the end of 26July's first action on card 17. Inspect `observation.eligibility.next_card` for the completed Event's card-end adjustment.

At the completed Event, activate the offered choice `<revision>:advance-card` through the primary button. The next observation shows `current_card: 18`, `preview_card: 19`, the updated public history and Government as the owner.

After Government Passes, `recorded_resources` gives its before and after balances, `eligibility.government_box` records `Pass`, and `next` identifies Syndicate as 1st Eligible. `eligibility.second` is null because no Eligible faction follows Syndicate. Its `option:syndicate:…` components open the briefings.

After Syndicate finishes, `eligibility.syndicate_box` records its action and `eligibility.next_card` gives each faction's adjusted Eligibility.

### Example: a Resource transfer

From a fresh save:

1. Activate component `option:terror` to pin it, then choice `0:terror`, then choice `1:transfer`.
2. In the modal, activate components `transfer:tab:syndicate` and `transfer:direction:ask`.
3. Type the amount with key requests (`Backspace`, then digits such as `{"op":"key","revision":2,"key":"1"}`), or use `transfer:quick:1`, `transfer:quick:2`, `transfer:quick:max` or `transfer:slider`.
4. Activate the primary button, whose choice is `2:ask:3:1`.
5. Syndicate decides at revision 3. Type its amount and activate `3:authorize:1` (Government/26July/Directorio/Syndicate Resources = 6/1/5/14), or `3:decline`, or `3:wait`.
6. After Wait, the request is saved set aside at revision 4. The top band's pending tab (component `pending-open`, choice `4:reopen`) shows the decision again.

## Hosting a faction's session

The table the seat drives hosts agent sessions' faction seats (#203, [foundation 5](../foundation/05-players-and-proclamations.md)). The seat cards' controls (`seat:<faction>:…`, [above](#components)) and F1 to F4 hand a faction over and take it back; [the play guide](../playing.md#handing-a-faction-to-an-agent) says what that does.

- **Socket.** Launch with `--player-socket PATH`, beside `--socket`: without it the table listens on the default path, which the owner's game uses too: `$CUBA_LIBRE_PLAYER_SOCKET` if it is set, else `cuba-libre-players.sock` in `$XDG_RUNTIME_DIR` or the temporary directory (`faction_seats::default_socket`). `cuba-player` finds the same default. The path holds at most 107 bytes. It opens at the first hand-over; a path where another game answers refuses the hand-over, with the reason in `table.notice`.
- **Client.** `cuba-player --socket PATH` joins as a faction, observes, waits, publishes, chooses and leaves. See `cuba-player --help` and the [player instructions](../player-instructions.md#proclaim).
- **Seat brief.** A session's `joined` answer carries its faction's `brief` beside the view (#204): who it is, its victory condition, margin and what contributes, its pieces and Available Forces, its Operations and Special Activities under the rules with where this build plays each, transfers and removing its own pieces, its rivals' conditions and standings, and the rules edition. Its numbers are the rules authority's at that moment. A join refused because the session already holds that seat by its identity carries it again; no other answer does.
- **The view's cards.** `current_card` and `preview_card` carry `texts`: what each text of the Event does, in the rules authority's own words, with its rules and which factions may execute it in this build. An Event option that the authority previews nothing for has its text's statement as its preview's note, in the view only.
- **Frames.** A windowless table runs only inside the seat's requests, so a session is answered when one comes. While a session has work that only frames do, `pending` names `faction seats`, and `settle` runs it. `cuba-tools seat-wait SOCKET [--timeout SECONDS]` settles the table again and again (the shared loop of `unfolded-seat-client`) until it needs this seat: no agent's faction is awaited, or something opened here holds an agent's choice. Its requests keep the session from its 30-minute end; a faction session's do not.
- **What holds an agent's choice.** A card or the Kidnap die in motion, a landed die for its first 2 seconds (or until Continue), a popover, the transfer modal while it asks a faction the human plays, a pinned or opened briefing, a pinned card tag, an edition that is due or open, an open proclamation composer, or an open Broadsheet. Pinning a decision step's row also holds the choice. `table.faction_seats.holding` lists the current holds.
- **The human's input.** While a handed-over faction decides, no control that would submit for it is shown: no choice, `popover:commit`, commit or transfer modal. `advance-card` stays the human's, and so does 26July's withdrawal while the human plays it and another giver answers: pin `step:end-terror` or `step:back-to-choice`, and its commit takes the strip's place. Pinning, hovering, popovers and the camera work as always.
- **A real session.** `cuba-tools player-folders` writes the folders a session runs in and installs its client, in `$XDG_DATA_HOME` or `~/.local/share` ([the play guide](../playing.md#opening-a-session)); `seat:<faction>:copy` gives the line to paste. A session runs its installed client, so run `player-folders` again after a change. Sessions cost quota: a ticket names the ones it starts.
- **Clipboard.** The windowless table keeps the copied line itself, in `table.faction_seats.copied`; it never writes the desktop's clipboard.
- **Save.** Who plays which faction is in no save. After a relaunch every faction is the human's.

### Reporting a real session's call limits

Report one seat and session at a time. Use the ticket's accepted limits for that run and count from its session and approval records. As soon as a bounded event is exercised, run `cuba-tools session-costs FILE` and put its four rows in the ticket's evidence. Keep the event times and trace references in the private handoff so another agent can reproduce each count.

The JSON below uses the 25 November 2026 session with Claude Code 2.1.332, Opus 5.5 high and the owner’s auto mode. Its two table-close calls exceeded the original one-call limit. [#205 measurements](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/205#issuecomment-7176804956) · [#197 event limits](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/197)

```json
{
  "idle":           {"observed": 0, "limit": 0},
  "wait_per_event": {"observed": 1, "limit": 1},
  "approval":       {"observed": 0, "limit": 0},
  "close":          {"observed": 2, "limit": 1}
}
```

Count model calls during the ticket's required quiet interval, the most waiting calls for any one event covered by the ticket, approval-model calls for game commands, and model calls after the table closes. Count distinct provider responses, including a response that only reads the close result or writes notes. For a ceiling expressed per command, report the highest count for a single command. Use `null` for an observation without evidence, including an idle interval that ended early. Exit 0 means every row passed, 1 means a ceiling failed or the input was invalid, and 3 means observations are missing with no known failure. Surface a failed row before another live run that depends on it. Keep it with the limits under which the run took place when recording a later owner ruling.

## What the table reports

The full reply's `table` describes what is drawn. Drawn parts are reported by name; they are not activated.

| Field | Reports |
|---|---|
| `table.briefing`, `table.choice`, `table.choice_parts` | The briefing; the action choice's pinned option, focus, ribbon and tab, and in `table.choice.focused_space` the space that has keyboard focus, or null; its drawn parts. During Terror the parts include the line that directs the player to the map, `terror-map-line`, and one `terror-record:<space>` for each resolved space, in the order resolved (#171). During Assault the parts include the line that directs the player to the map, `assault-map-line`, and one `assault-record:<space>` for each paid space, in the order paid from top to bottom (#169). `observation.assault_paid` holds the same record: each paid space's `space`, what it `paid`, how many pieces `returned`, and what was removed or closed. During Construct, `construct-map-line` and `construct-record:<space>` give the next step and the paid result. `observation.construct_paid` records the `space`, `paid` and `plan` (`Open` or `Place`). After the Manifesto, `manifesto-record:<faction>` gives the drawn outcome and bounds for each faction above Directorio’s options. |
| `observation.manifesto` | Card 19’s committed `declines` and `placements`. Each placement gives the faction, space ID and exact pieces added. Each list follows the printed order. `observation.event_executor` identifies 26July even while `observation.owner` names another faction. The faction-client state carries the same Manifesto and executor, and its decision names the owner. |
| `table.eligibility` | The drawn `track`, the shown `tag` and the drawn `parts`. |
| `table.die` | The presented Kidnap roll. |
| `table.piece_flips` | Moving Guerrillas and Casinos. Each row has the committed `flip`, the solid’s world `center` and `up` direction, its `opacity` and the authored `face_mark` currently facing up (`Active`, `Open` or null). `table.pending` includes `piece flip` until the solids land. The rules observation already shows the committed result. Use `advance` to sample a moving solid, then `capture` to retain that frame. |
| `table.map_targets`, `table.highlights` | Map states and visible highlights. `map_targets` is null while no choice acts on a space. Otherwise it lists all 13 spaces, each with its `state` and the ids of the `choices` behind it: `selectable` (a supported choice there changes something), `blocked` (none is supported, and one names an in-task remedy), `no-effect` (its only choices change nothing on the map, as Assault's plan that removes nothing; the space stays choosable, #169), `unpayable` (a choice there would change something, and only its cost stops it: nothing in this task can pay and no remedy is named; the space stays choosable, #180) or `not-involved` (no choice acts there, or none could for another reason: a space already paid in this Assault, a resolved Terror, or a Terror with no Underground Guerrilla; its `choices` still lists them, and it is not choosable). A no-effect or unpayable space shows its veil, as a not-involved one does. The states are read from each choice's `site`: its `space`, whether it has an `effect` there, and whether it is `unpayable`. |
| `table.popover` | The open popover's `kind`, `space`, optional `piece` group ID and drawn `parts`, each with its `part` name, `bounds` and `text`: the part's own text, or null for a part that has none of its own, such as one whose words are drawn by nodes inside it. The Twelve's `twelve-count`, and its `twelve-leaves` and `twelve-stays` once the selection is complete, draw their text unwrapped, so a newline in it separates their drawn lines. Each `card.rows` entry gives its `choice` id, `head`, `mark` (`selectable`, `not-yet`, `unavailable` or `done`), `chosen`, preview or refusal `lines`, `remedies` and any `button`. A space popover has one commit on the chosen row. An open Casino shows shared consequences with separate Close and Return rows and their own commits. A closed Casino shows the Return action. A Casino row's `lines` are whole sentences, which the card draws broken where each drawn line is full. The Casino `stepper` reaches every quantity in the stack, including quantities whose rows explain a refusal. Protected Casino groups open for inspection. A Syndicate group holding Cash in removal mode has `kind` `holder-return` (its pieces holding none, then each holder's return and its Cash's destinations). The Twelve's popover has `kind` `the-twelve`, and its `card.twelve` gives the space's `guerrillas`, `quota` and `tied_with` (the other tied spaces, by name), one `groups` entry per faction and face present (`faction`, `state`, `here`, `chosen`, the stepper stem `control`, and the `minus` and `plus` keys when that step is allowed), `selected`, and the complete mix's `leaves` and `stays` lines; its one row's `choice` is the offered mix, or null while the selection is incomplete. |
| `table.twelve_callouts` | While The Twelve's shaded Event awaits its space, one entry per tied target, sorted by `space`: its `text` ("Havana   ·   4"), whether it is `selected` (its popover is open), whether it is `visible` (inside the viewport; it does not say whether the popover covers it), and its drawn `bounds`. Empty otherwise, and in removal mode. |
| `observation.profit`, `table.profit_callouts`, `table.profit_tags` | During Construct with Profit (#346, #347): `mode` (Profit mode is open), `committed`, the `side` (`place` or `close`) selected or committed, the Place side's `placements` (`space`, `faction`, `kind`, `state`, `holder`) and the Close side's `closings` (`space`, `target`: `casino` or `cash` with its `state` and `holder`, and `n`), `reach` (the spaces where Profit can place Cash), `refused` (each other open-Casino space and its `reason`), `close_up_to` (the most the Close side can add now, after the cap of 49), in Profit mode the Place side's `holders` (each row's `action`, `placement` and whether it is `selected`) or the Close side's `tags` (each `action`, `item` and whether it is `selected`), the selection's `outcome` as the panel states it, and once committed its `record` lines. On the Place side, `table.profit_callouts` lists each drawn reason callout beside its space, sorted by `space`: its `text` ("Pinar del Río: no Guerrilla or cube"), `visible` and `bounds`. On the Close side, `table.profit_tags` lists each drawn +3 tag, sorted by `name` (`profit-tag:<action>`): its `space`, `text` ("Havana · Casino +3", "Havana · Cash +3", or for a space's 2nd or later Syndicate holder of one face "Havana · 2nd Underground holder's Cash +3"), `selected`, `visible` and `bounds`. `table.pending` includes `map callout placement` until a new callout or tag row stands where its measured width puts it. `observation.special_activity` is `"Profit"` once committed. |
| `table.removal`, `table.markers` | Removal-mode `pieces` with each group's `state`, `mark` and `choices`, the `dimmed` spaces, and the drawn piece markers. |
| `table.transfer.state` | The transfer modal: shown, pending, counterpart, direction, entry, limit, refusal, commit. |
| `observation.construct_box` | While Construct is open, the Sequence of Play box its Finish records: `OperationOnly` on card 18 after Government's Pass, `LimitedOperation` for card 18's Limited Construct, `OperationWithSpecialActivity` on card 20 (the Operation + Special Activity box, [local policy](../local-rule-policies.md#the-operation--special-activity-box-on-card-20)). Absent otherwise. |
| `observation.construct_funding`, `table.transfer.parts` | During unfunded Limited Construct, the observation lists the ordered conditional replies (`giver`, `asked`, `amount`) and current `shortfall`. The modal's `construct-funding` text shows the condition and totals. Its `primary-label` gives the primary button's drawn label and bounds, including disabled prompts. Text parts have a `lines` count from the rendered glyphs. When the request is set aside or the giver is an agent, `pending-construct-funding` gives the amount held and the additional authorization that moves it. `pending-construct-giver` shows who decides and the amount requested. |
| `table.inline_text` | Inline emblem geometry. |
| `table.status` | The open space tag: its `space`, `terrain` (`City`, `Province · Forest`, `Province · Grassland`, `Province · Mountain` or `Economic center`), `control`, `opinion` and `contribution` (null for an Economic center), its `reason`, the open decision's line, and that line's row in `reason_bounds` (both null outside a decision that offers spaces, #170), its `cash`, the hovered holder's line such as `Government owns 2 Cash · Troop` (the tag draws the faction as its emblem), and that row's `cash_bounds` (both null unless the pointer is over a piece holding Cash or its wad, #345), and its `bounds`, `region_bounds`, `occupied_bounds`, `viewport` and `leader`. `table.status_text` lists the tag's drawn texts with their laid-out `bounds`, the line marked `"reason": true`: a line that wrapped would be twice as tall. `observation.space_reasons` holds the rules authority's reasons the line draws, one `{space, reason}` per space that has one, in the map's order, and is empty while no choice acts on a space. |
| `table.wads` | Each Cash wad (#345, [CASH.md](../../art/atlas/CASH.md)): its `key`, the holder's body name (`<space> <Faction> <Kind> <State> holder <n>`, the `n`th holder of that group); `space`, `owner`, `kind`, `state`, `holder` and `cash` as `HeldCash` tells them; `bricks` shown; its root's world position `root` and resting position `rest` (on the holder's top); `opacity`; `motion` (`resting`, `arriving` or `departing`); the loop's `seek` time (null until its scene plays); and its meshes' projected `bounds` in logical pixels. Pointer names are `piece:<key>` for the holder and `piece:<key> Cash` for its wad. A wad whose scene has not spawned, a wad in motion, a holder splitting from its group and a change not yet taken up hold the table unsettled; the loop does not. |
| `table.counts` | Each piece and Terror count: its `name` (as its control is named), `text`, projected `font_size`, text `bounds` and plate `roundel_bounds` in logical pixels. |
| `table.offshore` | The three brass chart insets, keyed by Economic Center ID. Each has a fixed `center_world` (X, Y, Z) and projected `center_px` in logical pixels. |
| `table.map_geometry` | With the optional `occupancy-review` feature, the actual piece and label mesh bounds in world and screen coordinates and the logical roundel rectangles. The ordinary geometry can be measured through the same route. |
| `table.available_forces` | The Available Forces ledger ([AVAILABLE.md](../../art/atlas/AVAILABLE.md)): `rows`, one per faction in order (`Government`, `M26`, `Directorio`, `Syndicate`), each with its `cells` in column order, each cell a `kind` (`Troops`, `Police`, `Guerrilla`, `Base` or `Casino`) and its `count`; and the drawn `parts` by their names in [the layout record](../../art/atlas/atlas-available-forces.layout.json) (`plate`, `caption`, `<faction>-emblem`, `<faction>-<kind>` and `<faction>-<kind>-count`, the faction as `government`, `26july`, `directorio` or `syndicate`), each with its logical `bounds`, a count's `text`, and whether a piece is `dimmed` because none of its kind is left. The counts are `observation.available` summed by faction and kind, for the committed position. |
| `table.force_travel` | The forces in flight, each with its `group` (faction, kind, state and quantity), `from` and `to` (a map space id and an Available Forces count part), its projected `start`, `position` and `end` in logical pixels, material `opacity`, `marked_face` when the solid carries a face image, and the moving `roundel`'s text when a stack has one. The committed totals are in `observation`. Arrivals join the map's drawn counts at landing. A manual `advance` can sample the trip and `capture` freezes that frame. `settle` waits for `forces travelling` and the resulting map counts. |
| `table.force_travel_started` | Whether any force trip began in this process, including ones that finished before the latest observation. A reopened save starts with this set to false. |
| `table.marker_supply` | The marker supply in the top band ([TOP.md](../../art/atlas/TOP.md#the-marker-supply)): `shown`, its `available` number, its `of` words (`"of 20"`) and whether it is `empty`; and the drawn `parts` by their names in [the main view's layout record](../../art/atlas/atlas-main-view.layout.json) (`marker-supply`, the marker, `marker-supply-count` and `marker-supply-of`), each with its logical `bounds`, a text's `text`, and whether the marker is `dimmed` because none is available. The number is `observation.marker_supply.available`, for the committed position; `observation.marker_supply` also gives the `terror_on_map` and `sabotage_on_map` markers (R 3.3.4), the second always 0 in this build. The parts are also among `table.main_view.parts`. |
| `table.marker_travel` | The Terror marker representatives in flight, each with the map `space`, `direction` (`placement` or `return`), `quantity`, projected logical point `at` and sampled fade multiplier `alpha` from 0 to 1. Each bound flight material multiplies its authored alpha by that value. The sample is available while the glTF materials are still loading. `table.pending` names `Terror marker travel` during the flight. Use `{"op":"settle","steps":N}` for an intermediate capture. `observation` contains the committed counts immediately. [TERROR.md](../../art/atlas/TERROR.md#travel) describes when the drawn counts change. |
| `table.top`, `table.top_text` | The open top-display tag, or null: its `item` (the component that opened it, e.g. `resources` or `available:26july`), `title`, `rows` as label and value pairs, `notes` (the rule text, each note's drawn lines joined by newlines) and plate `bounds`; and each drawn line's `text` and `bounds`. An Available Forces tag is titled "Available <faction> Forces" and has a row per kind, e.g. `["Bases","3 of 4 · 1 on the map"]`: Available, the inventory (`INVENTORY`, the p. 20 chart) and the inventory less Available, which is on the map in any state ([AVAILABLE.md](../../art/atlas/AVAILABLE.md#the-tag)). The marker supply's tag (`item` `marker-supply`) is titled "Marker supply", with the rows `["Terror on the map","0"]`, `["Sabotage on the map","0"]` and `["Available","20 of 20"]` in the prepared scenario, from `observation.marker_supply`, and two notes ([TOP.md](../../art/atlas/TOP.md#its-tag)). `table.hover` names the same component while the tag is open. |
| `table.notice`, `table.error` | The latest notice's words, of every kind: the sentence of a decision that succeeded, a refusal, or a save error such as "Save changed in another session; reload before continuing". `table.error` is a launch error, which ends admission. Neither carries the loading state. |
| `table.slip` | The notice slip as drawn (#174; [MAIN-VIEW.md](../../art/atlas/MAIN-VIEW.md#save--quit-and-the-notice-slip)): `shown`, and while it is shown its `kind` (`refusal`, `error` or `loading`), its `text` and its `bounds`, [left, top, right, bottom] in logical window pixels. A success never shows it. |
| `table.focus_mark` | The drawn focus marks ([FOCUS-MARK.md](../../art/atlas/FOCUS-MARK.md)): each one's `control` (the component or choice it is on), its `form` (`full`, or `light` on the modal's amount field) and its `bounds`, [left, top, right, bottom]. `full` is on what Enter would press; in the modal that can be the primary while `table.transfer.state.focus` is null. |
| `table.faction_seats` | Agent sessions at the table (#203). `factions`, one per faction in order (`Government`, `M26`, `Directorio`, `Syndicate`): its `state` (`human`; `awaiting`, handed over and joined by nobody; `at-table`, held with nothing asked of it; `thinking`; `silent` with its `minutes`, from the first minute without a word; or `build-ends`, the deciding faction with nothing this build plays), whether its session `waits`, and whether it `holds_choice` for the table to settle. `awaits` is the handed-over faction whose decision the table waits for, or null. `holding` lists what holds an agent's choice now, and is null before the first hand-over, as `socket` is. `copied` is the seat's line that was copied last, or null. |
| `table.seat_cards` | The drawn seat cards, line sheet and strip ([SEATS.md](../../art/atlas/SEATS.md)) against [their layout record](../../art/atlas/atlas-seats.layout.json): `parts`, each drawn part by its node name with its words and its rectangle in logical window pixels, and `line`, the open sheet's `faction`, `text` and `note`, or null. `seat:<faction>-state` is what a card says of its seat, and `seat-strip-title` is drawn only while an agent's faction decides. |
| `table.newspaper` | The newspaper ([NEWSPAPER.md](../../art/atlas/NEWSPAPER.md)) against [its layout record](../../art/atlas/atlas-newspaper.layout.json). `due`: an edition has still to open, which `pending` names as `an edition to open` and `settle` waits for. `pile`: how many of the card's editions were put away. `open`, or null: the `number`, whether it was `reopened`, its `page` of `pages`, and the `report` it prints, as the view's `results` give one. `parts`: each drawn part by its node name with its `text` (its no-break spaces and lines as plain spaces), its `lines`, its `font_size` and `bounds` in logical window pixels, in `ink`, its words' own rectangle and, in `image`, the export an image part draws. Blocks are named `edition-block-<i>-…`, the report's articles and then its notes. |
| `table.save_quit` | Save · quit's plate: `hovered`, whether it shows its hovered export (pointer or keyboard focus). Its rectangle is the `save-quit` part in `table.main_view`. |
| `table.main_view` | The main view against [its layout record](../../art/atlas/atlas-main-view.layout.json): each overlaid area's rectangle in `areas`, the Home `island` box, the projected Home `framing` envelope, the `clear` rectangle where space and piece popovers open, each space's bounds on screen in `spaces`, and the drawn `parts` by their names in the record. Rectangles are [left, top, right, bottom] in logical window pixels. `table.map_viewport` is the whole window. |
| `table.card` | The card tag: `shown` (the open tag's `card`, `pinned`, `number`, `title`, `mark`, `order`, `event`, `status`, `lasting`, `rules` and plate `bounds`, or null), its drawn `parts` by their names in [the layout record](../../art/atlas/atlas-card-tag.layout.json), and each card's target `bounds` in `cards`, which is its pile's top card. The facts come from `observation.cards`, whose `words` are the tag's text. |
| `table.pile_tag` | The pile tag ([PILE-TAGS.md](../../art/atlas/PILE-TAGS.md)): `shown` (the open tag's `pile`, `title`, `ledger` as label and value pairs, the played cards' `columns` of rows, the `propaganda` card numbers set in bold, the `note`, and the plate's `bounds`, or null), and its drawn `parts` by their names in [the layout record](../../art/atlas/atlas-pile-tags.layout.json), a played card's row as `column-<c>-row-<r>`. The words come from `observation.played_pile` (every card played, most recent first, with its `title`, whether it is `propaganda` and the `current` card) and `observation.deck` (`face_down`, `propaganda_left` and `next_propaganda`, its `earliest` and `latest` place counted from the deck's top with the preview as 1, or null when none is left), each with its `words`. Neither carries the order of the face-down cards. |
| `table.piles` | The card tray ([MAIN-VIEW.md](../../art/atlas/MAIN-VIEW.md#the-card-piles)): its `tray` rectangle; in `piles`, for `pile:played` then `pile:deck`, the `card` on top by its target's name, the `cards` it holds, the `layers` its side is drawn in, the `top` card's number, and where the tray's own camera puts the top card's `face` and the pile's `foot`; `faces`, how many face-up cards are drawn; each count disc's `bounds` in `discs`, which is empty while a card is in the air; and `pips`, whether each Propaganda pip is filled. The numbers come from `observation.piles` (`played` with the current card, `deck` with the preview, `propaganda_played` of `propaganda_cards`). The labels, counts, captions and pips are among `table.main_view.parts`. Neither holds the order of the cards under the preview. `table.pending` names `card piles` until the tray shows the match. |
| `table.piles.advance` | The card in the air while a played card is shown moving ([MAIN-VIEW.md](../../art/atlas/MAIN-VIEW.md#the-card-advance)), else null: its `card` number; its `step`, `crossing` (the played card on its way to the played pile) or `turning` (the deck's top card turning over); `elapsed`, the seconds since the advance was applied, on the seat's clock; `showing`, the side the tray's camera sees (`face`, `back` or `edge`); and its `bounds`. [MAIN-VIEW.md](../../art/atlas/MAIN-VIEW.md#the-card-advance) gives each step's length. Meanwhile `table.piles.piles` and the pips are the cards as drawn, not yet the model's: a pile's `top` is `"back"` where a card lies face down, the deck's `cards` are the model's while the played card crosses and one fewer while its top card turns, since the turning card is in the air; the played pile's `cards` and the pips become the model's when the played card lands. The count discs and their numbers are not shown until then. `table.pending` names `card advance` until the cards are at rest; `settle` waits for it, and `{"op":"settle","steps":N}` stops N steps into it for a capture. |

Drawn-part names:

- **Transfer modal** (`table.transfer.parts`): `account:26july`, `account:counterpart`, `header`, `direction-toggle`, `flow-band`, `number-field`, `track`, `limits`, `limit:<icon>` and `button:<action>`.
- **Eligibility indicator** (`table.eligibility.parts`): `eligibility-row:<faction>:<part>`, where the part is `number`, `emblem`, `name`, `acted`, `1st` or `2nd`, `eligible` or `ineligible`. Also `eligibility-box:ineligible` with its `:label` and `:note`, `eligibility-label:eligible` and `eligibility-label:recorded`.
- **Card-end Eligibility** (`table.eligibility.track.adjusted`): the track's rows show Eligibility for the preview card. `observation.eligibility.next_card` gives the four reasons. On the shaded branch `observation.eligibility.event_restriction` reports Alberto Bayo's separate restriction until card 18 ends. The result text is among the `table.choice_parts` with names beginning `ended-value:`.
