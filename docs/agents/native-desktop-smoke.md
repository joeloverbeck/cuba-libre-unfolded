# Native desktop launch smoke

Disclosed reference from [native-tests.md](native-tests.md) for launcher, card-admission, save-selection, and packaged resize/zoom verification.

## Desktop launch smoke

Use a fresh checkout of the exact candidate in the ordinary Ubuntu desktop session. Record the revision, selected save path, observed window and result, and log paths. Keep the private inputs and the source path out of Git and the PR.

For a newly required face, run the clean and prior-installation smoke in private X11 on the reviewed delivery SHA. Supply an isolated preceding `XDG_DATA_HOME` containing the installed cards, remembered source and a `task.json` that the candidate can replay with Pass or Advance offered. A save prepared by the candidate can seed this copy. The helper checks acquisition, camera movement, one checked choice and restart, and both face refusals. Inspect its captured windows.

```sh
scripts/heavy scripts/smoke-play "$CUBA_PRIVATE_CARD_SOURCE" \
  "$CUBA_LAUNCH_EVIDENCE" "$CUBA_PREVIOUS_PROFILE" card-21.png
```

Omit the last two arguments for the clean-install and restart checks alone. Use the manual steps for a save-selection change that needs an incompatible seed save.

### Clean data

Set `CUBA_PRIVATE_CARD_SOURCE` to the absolute path of the private originals and `CUBA_LAUNCH_EVIDENCE` to an unused directory under the main checkout's `local/verification/`. Isolate the per-user data so the command has to provision its cards and create a save.

```sh
mkdir -p -- "$CUBA_LAUNCH_EVIDENCE"
XDG_DATA_HOME="$CUBA_LAUNCH_EVIDENCE/data" \
  scripts/heavy scripts/play --card-source "$CUBA_PRIVATE_CARD_SOURCE" \
  >"$CUBA_LAUNCH_EVIDENCE/first-launch.log" 2>&1
XDG_DATA_HOME="$CUBA_LAUNCH_EVIDENCE/data" \
  scripts/heavy scripts/play \
  >"$CUBA_LAUNCH_EVIDENCE/restart.log" 2>&1
```

For each launch, verify that the **Cuba Libre Unfolded — tactical candidate** window displays the prepared table and close it without playing a move. Verify that the first launch creates `data/cuba-libre-unfolded/saves/task.json` and the second resumes it.

### Existing installation

For launcher changes or changes to the required private cards, also run the plain README command against an isolated copy of the preceding installation. Copy its installed cards, remembered source, default save and any adjacent `.previous` under `cuba-libre-unfolded/` and set `XDG_DATA_HOME` to that directory's parent. For a newly required card, verify that the launcher installs it with the admitted hash. For changes to save selection, use an incompatible default save for this case and verify that the launcher selects a separate save.

Verify that the table accepts camera movement and a player choice, and that relaunching with the README command resumes that choice. Record the revision before and after the choice and capture the restarted window showing its result. Use `cmp` against untouched reference copies to verify any refused save and its `.previous` are preserved byte for byte.

### Window and input

On X11, find visible candidates with `xdotool search --onlyvisible --name '^Cuba Libre Unfolded'`. Read `_NET_WM_NAME` and `_NET_WM_PID` with `xprop -id WINDOW` and require the exact UTF-8 title. Check the process's NUL-separated `/proc/PID/cmdline` for the isolated `--save` argument before capturing or closing the window. Use the window's close control or send `WM_DELETE_WINDOW` to that window when automating.

For agent-operated input, close the desktop window and open the selected save through the [development seat](seat.md#launch-and-connect). Observe the revision. Point at `space:las-villas` and settle the hover before right-dragging there. Compare the settled camera before and after the drag. Use the seat to pin and commit an offered choice, such as **Pass** on the prepared opening. Verify that the choice advances the revision, then close the seat before relaunching the desktop.

### Packaged resize and zoom

Before handing over a package that changes window sizing or text that scales during play, run the exact packaged binary on a playable checkpoint with visible quantities. Exercise both the owner's 3840×2160 reference and the observed 6010×3318 Xwayland window at 2×. Use private X11 on the NVIDIA renderer with `xvfb-run`, `xdotool`, `xprop`, `xrdb`, `xauth`, `dbus-run-session`, `nvidia-smi`, `jq`, `ffmpeg` and `rg` available.

```sh
scripts/heavy scripts/rehearse-review \
  "$package/cuba-libre" "$package/atlas" "$CUBA_TEST_CARDS" "$checkpoint" \
  "$evidence/zoom-3840" 3840x2160
```

Repeat with `"$evidence/zoom-6010" 6010x3318`. Use fresh evidence directories and a same-build save. Add `-- GAME_OPTIONS...` after the size when the packaged preview needs display options. The rehearsal checks the physical size reported by X11 and Bevy, samples only the game's GPU memory over twelve zoom and Home cycles, uses **Save · quit** and compares the disposable save with the input. Inspect `home.png`, `zoom.png` and `returned-home.png` for actual rendering and return. Retain them with `window.log`, `window-after-zoom.log`, `app.log`, `gpu.tsv`, `inputs.sha256` and the exact invocation and package manifest.

The default 128 MiB growth allowance is between the observed steady repaired build and the earlier 512 MiB growth on the RTX 2080 Ti in #268. The first zoom cycle provides the baseline. Set `CUBA_REVIEW_VRAM_GROWTH_MIB` to a measured allowance when the driver or workload warrants it. For another renderer, record the corresponding process-level measurements via its tooling during the same desktop exercise.
