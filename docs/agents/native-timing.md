# Native timing and run comparison

Disclosed reference from [native-tests.md](native-tests.md) for paired focused timings, comparing complete runs (`native-compare`, `native-table-diff`), and measuring the parallel tail.

## Paired focused timings

Run `scripts/native-pair SELECTOR...` from the clean candidate with its own warmable Cargo target. Set `CUBA_TIMING_BASE_CHECKOUT` to a clean checkout of the fixed point, `CUBA_TIMING_BASE_TARGET` and `CUBA_TIMING_CANDIDATE_TARGET` to their separate target directories, and `CUBA_TEST_CARDS` to the verified private card directory. It is written for the owner's NVIDIA Vulkan host: it sets `WGPU_BACKEND=vulkan` and records `nvidia-smi`. It warms each side, then runs the selectors with one app worker on the base and then the candidate, and refuses a dirty or moved checkout. Each side's directory under the printed `native-pair.*` evidence keeps `warm.log`, `launch.log`, `run.log`, `cards.sha256` and `composition.tsv`.

`scripts/native-composition EVIDENCE_DIR...` prints that table for any native evidence: one row per test root with its launches and seat requests by operation. Use it to see what a slow regression spends its time on before deciding what to shorten.

For each side the script then prints the revision, load at launch, observed adapters and each selector's duration from the harness logs, and fails if a side recorded none. Quote those figures. Use the two launch records and runner logs together. Check that both runs are warm and account for every selected name. Compare the observed adapter, driver, filesystem and launch load. If a runner summary reports the adapter as `unreported`, read the app's `*-launch.stdout` records in that side's evidence directory. Use selector durations for the paired cost. Report Cargo time, lock wait and runner wall time from their own records. The card digests and raw logs stay in private evidence.

Bevy's retained `*-quit-runtime.log` files wrap their ISO timestamps in ANSI colour escape codes (`\x1b[2m…`), so strip escapes first (`sed -E 's/\x1b\[[0-9;]*m//g'`) before matching line-start timestamps or passing them to `date` or `awk` ([#607](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/607)).

For ad-hoc paired launch benchmarks on built `cuba-libre` binaries outside `scripts/native-pair`, build and measure the exact committed base and candidate SHAs (not a pre-commit working tree), and record `revision`, `df -T` for the evidence and temporary filesystems (`evidence_fs`, `tmp_fs`), `/proc/loadavg`, GPU state, and busiest processes in each run's environment header ([#621](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/621)).

## Comparing complete runs

`scripts/native-compare [--group FILE] [--table] RUN_DIR...` reads each run's timing summaries and launch record. For each run it prints the revision, fingerprint, workers, renderer settings, adapter, evidence filesystem, launch load, lock wait, Cargo time, and runner time per summary and in total, then the passing selectors. Then come the conditions that differ between runs, and each later run's per-selector change against the first. Launch load is shown but never listed as differing.

`mixed` means a run's own summaries disagree, for example when only some shards record `(working tree modified)`. Quote its rows instead of recomputing them, and disclose every `differs:` line. A run whose launcher wrote no labelled record of a condition shows `unrecorded` for it, as do runs from before #316's retrospective. For launches and seat requests by operation, use [`scripts/native-composition`](#paired-focused-timings) on unpacked evidence directories (on a `scripts/native-shards` run, pass `--keep-captures` or unpack `shard-N/evidence.tar.zst` first, since `native-composition` scans unpacked `*-request.json` and `*-launch.stdout` files).

On the owner's desktop, two serial runs at one fingerprint differed by 81.7 s of runner time (#316). The second run's last two shards ran with a documentation-only change in the tree. Measured against the first, the selectors changed by 7.5% on average and up to 54% for one case. In that evidence, one complete-suite pair could not resolve a suite difference below about a minute and a half. Run each side twice, or use [paired focused timings](#paired-focused-timings) for a setup claim.

Group selectors for a timing claim by what the diff changed: their own test functions and the helpers they call. An audit's disposition is not that group. In #316, nine selectors that #311 had kept still had shared Tab and Event-handoff helpers rewritten. Pass the group to `--group`.

Capture hashes cannot show that a change leaves the native suite's output unchanged: two captures of one position can differ ([seat.md](seat.md), `capture`). In #567, over 1,000 of 1,306 capture hashes differed between a baseline run and a candidate run whose recorded popovers matched. Compare two evidence kinds instead, each for its own claim:

- **Recorded table:** run `scripts/heavy cargo run --locked --quiet -p cuba-dev -- native-table-diff RUN_A RUN_B --field NAME --list FILE`, with each run's evidence directory (a `scripts/native-shards` directory is accepted whole, whether unpacked or compacted into `shard-N/evidence.tar.zst`, and unpacked and compacted runs compare directly; [Detached native shards](parallel-work.md#detached-native-shards) says where it is written) and the affected `table` field ([#571](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/571), [#637](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/637)). This shows only that the table recorded the same values. A brief's criterion reads "no seat table change in the native suite".
  - **Memory:** the command requires `--field` and refuses a call without one before reading either run, since comparing whole tables of two complete sharded runs peaked at 8.3 GiB where `--field popover` took 70 MiB ([#578](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/578)).
  - A test's key is its evidence directory's name without the random suffix, followed by the path of any subdirectory that holds its replies. For each key it compares the field's values across the settled replies, in order, with consecutive repeats collapsed. It ignores request numbers, which shift when a step settles in more requests, and the shard a test ran in. Directories sharing one key, such as a looping test's, compare in any order, and the summary names them. Test directories with no seat replies, such as capture-only tests, are counted and not compared.
  - It prints the first difference of up to 40 differing keys, with all of them in FILE, and exits 0 when nothing differs. Keep FILE under `local/verification/`. Quote its summary lines and exit status, and say which field it compared.
  - On #567's baseline and candidate runs, `--field popover` compared 199 keys, 6 of them shared by two or four directories, and found none differing.
- **Pixels:** crop the affected element by its recorded `bounds` in each capture and compare the regions. In #567, 104 of the 128 popovers open at a capture matched exactly. Of the other 24, 19 differed by at most 4/255 in at most 15 pixels, and 5 by 25/255 in six pixels on the region's edge column.

Count recorded popovers or rows by a structured field (`jq` on `table.popover.card.title` or a row's `kind` in `card.rows`), not by a phrase. In #567, "Cash holder ·" matched a paid Rally summary rather than a Protected tag, and a button label matched payment rows as well as the exchange commit.

## Measuring the parallel tail

When a full unsharded profile will inform a timing decision, save the selected catalogue with `scripts/heavy scripts/native --list` from the same checkout. When the runner prints its `timings:` directory, set `timing_dir` to that path in a second shell in the runner's checkout. Start the observer before the first app result and stop it after the app harness finishes.

```sh
trace=$(mktemp "$timing_dir/app-completions.XXXXXX.tsv")
printf 'App completion trace: %s\n' "$trace"
tail -n 0 -F -s 0.2 "$timing_dir/app.log" |
  while IFS= read -r row; do
    read -r completed _ < /proc/uptime
    printf '%s\t%s\n' "$completed" "$row"
  done > "$trace"
```

Use the trace to identify the last app tests and the observed gap between their completions. The timestamps measure observation time. A late attachment omits earlier rows, so compare the trace with `app.log` before using it. Reconcile the selected names with `app.log` and `library.log`, then match their outcomes and durations against `summary.txt`. Use the harness logs because renderer diagnostics can split console result lines. A tail gap describes that run. Measuring a suite-wide saving requires comparable before and after wall times.
