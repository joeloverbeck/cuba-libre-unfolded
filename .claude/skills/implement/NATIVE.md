# What a native ticket adds

These steps add to the sections of [SKILL.md](SKILL.md) that the headings name. [Tickets and deliveries](../../../docs/agents/native-tests.md#tickets-and-deliveries) is the native delivery guide.

## Activation

Record the Cargo target and the verified `CUBA_TEST_CARDS` directory in the private activation handoff; README's ["Where files live"](../../../README.md#where-files-live) table names the default directory. Verify it with the app's own admission check, which names any missing or incompatible file: `scripts/heavy cargo run --locked --features tabletop --quiet --bin cuba-tools -- check-native-assets DIR`. A sandboxed `ls` on `~/.local/share/...` can report `No such file or directory` when `$HOME/.local/share` is unmounted. If card admission is pending, record the missing input and continue input-independent checks while resolving it. Use the [native launcher preparation](../../../docs/agents/native-runs.md#detached-native-shards) if the installed set is incomplete.

## Candidate verification

Two more reads belong before the commit that starts candidate verification, since each finding changes the candidate and restarts its check:

- **Every new or changed capture** of the development probes, whole and then cropped where the view is scaled down (#559).
- **The native selection:** `scripts/heavy scripts/native --changed-since "$base" --list`, with `base` set to the ticket's base. It reads uncommitted changes. A fan-out comes from a change that many regressions reach by name, such as a module-level import matching a shared helper: in #559, making two private helpers of one native test visible selected 178 regressions, and helpers of its own 3.

Run the [affected integration selectors before Vulkan](../../../docs/agents/native-tests.md#before-vulkan). When the first native probe runs a regression, use the [single-selector procedure](../../../docs/agents/native-tests.md#evidence-for-exact-review). For a playable extension, use the probe to ground the existing route inventory before committing the first candidate for broader checks.

For a native rules ticket with unchanged launcher, harness and assets, commit the local candidate after the affected integration selectors and any early probe pass. Gather native evidence for review on that commit. For other native tickets, the usual order is to commit after the focused development probes pass. Keep dirty runs available for diagnosis.

After the repository check, run the focused natives with the admitted card directory and renderer settings:

```bash
scripts/detached --wait "$check_run" &&
  scripts/detached --setenv="CUBA_TEST_CARDS=$CUBA_TEST_CARDS" \
    --setenv="WGPU_BACKEND=${WGPU_BACKEND:-vulkan}" scripts/native --changed-since "$base"
```

Keep the `native-changing verdict:` log for exact review. Run the [wider focused selectors](../../../docs/agents/native-tests.md#evidence-for-exact-review) through the [detached launcher](../../../docs/agents/parallel-work.md#detached-local-checks) after the repository check passes. When extending play past the previous build end, include the [worked handoff and seat-state checks](../../../docs/agents/native-selectors.md#card-advances-and-event-decisions). If a repair changes the candidate, rerun `scripts/native --changed-since REV` through `scripts/detached` with the other required checks.

## Review and fixes

For each required native route, point in the handoff from the ticket's acceptance criteria to the [executed assertions and observations](../../../docs/agents/native-tests.md#evidence-for-exact-review), including the committed reopen and successor decision when required.

## Delivery

When the native delivery guide requires a complete run, start it on the reviewed head, or await one already running there. Reuse earlier full evidence only under the native suite reuse conditions. Use focused native checks for review when the delta from a candidate with complete native evidence is a [small follow-up limited to wording](../implement-spec/SKILL.md#small-follow-up) and the cards, renderer and environment match.

For a standalone delivery, launch the complete run as [Detached native shards](../../../docs/agents/native-runs.md#detached-native-shards) says, with `CUBA_TEST_CARDS` set. When a wording fix changes the suite inputs, start the replacement complete run when the native delivery guide says: the closing check compares the merged tree's suite inputs with a complete run's.
