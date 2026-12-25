---
name: implement
description: "Implement a piece of work based on a spec or set of tickets."
disable-model-invocation: true
---

Implement the work described by the user in the spec or tickets.

If the user passes a ticket reference, fetch it from the [issue tracker](../../../docs/agents/issue-tracker.md) and state its title before starting. If the reference is ambiguous, ask.

## Activation

Before asking for activation on a ticket that adds or carries state across a reopen, inspect the transition and saved position at the fixed point. Trace how the proposed state would enter exact replay, and read `FORMAT` in [`src/save.rs`](../../../src/save.rs). If the candidate will change the save shape, include the format decision in the first activation batch. Name the format the candidate would refuse under [ADR 0003](../../../docs/adr/0003-a-save-opens-by-exact-replay.md) and explain how the existing save and its `.previous` file would be preserved. Quote the owner's decision in the activation comment. If the need emerges during implementation, raise it when the consequences are known.

Before the work starts, and for every ticket, ask in one batch, with your recommendations: which model and effort the reviewers run on, and each activation term the ticket leaves open (the appetite, a `WORK-3` continuation — see [Checking WORK-3](../../../docs/agents/issue-tracker.md#checking-work-3), who merges and who closes the issue, since [merging never closes one](../../../docs/agents/issue-tracker.md#closing-issues)).

Before the activation comment, read `docs/foundation/03-engineering-and-reuse.md`, run `.claude/skills/implement/scripts/inspect-siblings --private-dir local/handoffs/issue-<N> --rust '<PATTERN>'` (drop `--rust` for non-Rust work; `--rust` searches `*.rs` trees across workspace and single-crate layouts, and `--private-dir` keeps each private sibling's log isolated per issue), record each sibling's inspected revision, location and disposition as foundation 3 requires, and read each other document `CLAUDE.md` pairs with the ticket's area; the comment names each document read. Where the ticket's brief already holds that sibling record, link to it: the privacy hook asks the owner about each new line that names a private sibling, and #747's activation comment waited 21 minutes for the answer.

Work starts once the appetite and any `WORK-3` continuation are answered (`OPS-1`, `WORK-3`). The activation comment quotes the owner's answers; a merge or closure the owner did not answer reads "not given", and stays the owner's. [#656's activation](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/656#issuecomment-7808616929) shows the sections in order: recorded owner terms, selected outcome and increment (`WORK-1`), reuse survey, documents read and execution. When the ticket's activation already quotes those answers, post a resumption comment that names its safe return point as met. The comment ends any owner-ordered pause ([parallel-work.md](../../../docs/agents/parallel-work.md#briefs-and-ledgers), "Ledgers"). Ask only what that activation leaves open.

At activation or resumption, refresh the opening of the existing handoff with the current decision, revision, safe return point and any pending choices. Keep earlier decisions and their evidence under their original dates.

**Reviewer selection.** Recommend reviewer models from the remaining usage that [implement-spec](../implement-spec/SKILL.md) says to bring: the Codex meter and Claude's weekly usage, which `scripts/usage` prints. In Antigravity sessions, skip `scripts/usage` and name `invoke_subagent` `Model` tiers in place of model and effort pairs; `/code-review` reviewers and their follow-up confirmation passes on findings they raised follow the Antigravity standing choice in `CLAUDE.md` (read-only `self` subagents at `Model: "inherit"`), so only other roles or changes to that standing choice need pre-batch tier confirmation. Astra always uses its separate batch confirmation.

**Follow-up review pass and cover.** In Antigravity sessions, skip this activation-batch choice for the standing `/code-review` reviewers above (covered by `CLAUDE.md`'s standing choice). Otherwise, offer the owner a separate, optional choice in the activation batch for one follow-up review of in-scope fixes by the same named reviewers at their original models and efforts. Its options are no pass, the pass alone, the pass with **cover**, or, recommended, the pass with cover and a **reserve**.

- **Cover:** after the pass, an in-scope fix limited to comments or documents, made for a finding of those reviewers, goes to the reviewer who raised it at the same model and effort, without another question ([the owner's choice of 2026-12-01](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/366#issuecomment-7313883109)).
- **Reserve:** one more pass by the same reviewers at the same models and efforts, without another question, on in-scope fixes that change more than comments or documents, made for a finding of the follow-up pass or of a covered confirmation. Cover applies after it too. #555, #656 and #560 each stopped to ask for this pass.

List each reviewer's job, model and effort for that pass and quote the owner's explicit selection in the activation comment. Before starting the follow-up batch, check that the names, settings and scope match the selection and that the pass is still unused. A pass beyond those selected or a change to those terms requires a fresh choice. The reviewers' confirmation of fixes under code-review's "Fixes" is this pass or the reserve, or under cover a covered confirmation, which is not an additional pass. Without an unused selected pass, an unused reserve or cover that applies, ask before it. When the pass finds inaccuracies only in the handoff, correct them without a further pass and record each correction in the handoff. A change to a committed line that neither cover nor an unused reserve includes needs a fresh choice.

Record the delivery destination in the activation comment. For grouped delivery, read the integration branch from the parent issue's activation or resumption record and confirm its current tip before creating the ticket worktree. For an authorized standalone delivery, name `main`. If its parent spec plans a grouped delivery, name in the batch the sibling tickets that assume it, and record on the parent which of them still have a grouped delivery to verify after this standalone one. For work authorized only for local handoff, record that handoff and who decides the delivery destination.

**Decision-only (`EVID-4`) tickets.** When a ticket produces no commits or PR (for example a bounded measurement or audit whose deliverable is a comment on the issue, [#607](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/607)), keep the activation batch (`WORK-1`, `WORK-3`, appetite, confirming closure stays with the owner, and cleanup of the disposable worktree and branch while retaining the warm target and `local/verification/issue-<N>/` evidence), the Foundation 3 `inspect-siblings` check, and `EVID-2` metadata in the issue comment. Skip the save-format check, `/code-review` pass (unless the owner asks for one), `scripts/check` delivery gate, PR, and merge; discard disposable instrumentation and leave the issue open without filing follow-up tickets until the owner picks a branch.

Before a worktree's first heavy command, choose its [Cargo target](../../../docs/agents/parallel-work.md#builds) and prepare the warm target if one is available. A ticket without native work needs this too, because its [native classification](#candidate-verification) builds the native tests: from an empty target, beside another repository's build, that compiled for over 8 minutes in #724.

For a native ticket, record the target and the verified `CUBA_TEST_CARDS` directory in the private activation handoff; README's ["Where files live"](../../../README.md#where-files-live) table names the default directory. Verify it with the app's own admission check, which names any missing or incompatible file: `scripts/heavy cargo run --locked --features tabletop --quiet --bin cuba-tools -- check-native-assets DIR`. Use `check-native-assets` rather than a sandboxed `ls` on `~/.local/share/...`, which can report `No such file or directory` when `$HOME/.local/share` is unmounted. If card admission is pending, record the missing input and continue input-independent checks while resolving it. Use the [native launcher preparation](../../../docs/agents/native-runs.md#detached-native-shards) if the installed set is incomplete.

## Implementation

Call the Skill tool with "tdd" where possible, at pre-agreed seams. For a behavior-preserving refactor, including one a reviewer asks for, such as replacing local logic with a shared function, run new assertions for preserved behavior against the fixed-point code before replacing code, including test support. In #571 (PR #574), a review fix that swapped a local walk for `surface-diff`'s lost the first differing element of a grown array; the next review pass found it. Where [native-tests.md, "Before Vulkan"](../../../docs/agents/native-tests.md#before-vulkan) calls for the played-route comparison, run it and record its result in the handoff. When replacing a card-number or derived lookup, search `src/` for the raw discriminants (`current_card`, card numbers, faction variants) as well as the removed symbol so inline copies in `src/tabletop/` and `src/game.rs` are caught before commit.

Write the **inventory** before implementing a promise over an entire input space or all callers, including *every*, *never*, and *wherever*. Start the rows from each case the ticket names, quoted, then add the branches the code adds: #535's inventory, taken from the code, missed the ticket's "fully assigned exchange (check payment before committing)" until review.

A case that the change covers beyond the ticket's words gets a row, a test and a caller search of its own: #738 also let an unfiltered native run take the turn that its brief gave to shards, and marked it "the same code path". Such a run built while it held the turn, and `scripts/check` started one on the machine's real lock.

For inputs, list each dimension and its cases, such as item kinds crossed with added, changed, deleted, moved and binary file states, and for path walks, symlinks (file and directory: valid, broken, and cross-worktree/outside-root) and relative vs. absolute targets. For a cut, cap or limit, give each side of the boundary a row: #670 tested a cut that split a UTF-8 character but not one ending on a whole character, and both reviewers found that whole one dropped. Where a requirement names pass and fail outcomes for a case, row and test both sides (#685).

For deduplication, search for the underlying operation or authority API as well as the named helpers, including inline closures, wrapper methods and feature-gated paths. Record whether each match migrates or retains distinct behavior. Compare the old implementations before replacement and inventory differing return values, effects, embedded assertions and failure paths, with evidence for each behavior to preserve. In #678 the named Session helper search missed six equivalent paths, and a fallback explaining an absent choice was lost until review.

For callers, list each distinct route, including inspection-only offers. When new state is set inside a shared function, list every caller of that function, including callers outside the ticket's card or phase, and what limits or clears the state for each (#656: card 18's Assault reached `record_with_special_activity` and wrote card 17's finished-Operation record on card 18).

Name the specific test, assertion, or documented limit beside each individual row in the handoff. For game routes, name the evidence for each applicable stage (offer, commit, and reopen) and identify played and prepared positions. #369's reviewers otherwise found omitted rows one pass at a time, and #488's review exposed inspection-only rows and a cap fixture that stopped at the offer. For a structural invariant over a finite menu or action set, fail on unclassified entries (closed-world) and assert every expected key was visited (#649). After each change to code that keeps the promise, rerun the affected cases on the ticket's recorded real input before requesting review. In-memory fixtures can supplement those runs.

When the work meets a rule that the ticket does not settle, or the build turns out stricter than the rules, work through [rules-doubts.md](../../../docs/agents/rules-doubts.md) before you ask the owner, recommend, or record a [local policy](../../../docs/local-rule-policies.md).

When an Operation pauses for a player decision, extend its worked-position test through each pause. Use the rules and starting position to identify which effects have happened and which are still owed. When Finish would be premature, submit it and verify that the player observation still shows the pending decision and its outstanding effects. Check which pieces the player can use before and after the effect. For a saved decision, reopen it in the same build and check those expectations again. [Santiago Attack's saved target choices](../../../tests/integration/persistence.rs) (`santiago_attack_resolves_the_committed_face_or_ambush_and_hands_off`) are a worked example.

When a choice names a piece by ordinal, include how the preview adds or removes pieces before assigning ordinals. Test the last surviving recipient and the first preview-only recipient where both exist.

Before exact review of a workflow change, follow the [workflow walkthrough](../../../docs/agents/issue-tracker.md#workflow-change-walkthroughs).

Run typechecking and single test files regularly. As soon as a shared signature changes, typecheck all targets that use it with the affected features enabled. For a signature or test helper shared with the tabletop, check both default features (`scripts/heavy cargo check --locked --all-targets`) and `--features tabletop` (`scripts/heavy cargo check --locked --all-targets --features tabletop`), and gate tabletop-only test helpers with `#[cfg(all(test, feature = "tabletop"))]`.

When implementation adds a Cargo dependency or a general mechanism beyond activation's search (such as text measurement, layout, input, persistence, wrapping a shared `unfolded-*` crate, or tooling that reads another repository's files, such as Cargo manifests or pins), run `.claude/skills/implement/scripts/inspect-siblings --private-dir local/handoffs/issue-<N> '<PATTERN>'` (adding `--rust` only when searching `*.rs` files; omit it for Cargo manifests or scripts) for it before committing and record each sibling's `origin/main` revision, public source location (keeping each private sibling's details in its log under `local/handoffs/`), and disposition in the handoff and PR. **Older trees:** when the workspace layout or a package name changes, check the scripts as [Builds](../../../docs/agents/parallel-work.md#builds), "Older trees", says.

## Candidate verification

Put the [current issue reference](../../../docs/agents/issue-tracker.md#closing-issues) in the commit that starts candidate verification. Before committing a candidate or review-fix delta that edits Rust code (`src/`, `tests/`, or `tools/src/`), run `scripts/heavy cargo clippy --locked --all-targets -- -D warnings` (plus `--features tabletop`, `--features occupancy-review`, or `-p cuba-dev` matching the touched targets, as `scripts/check` does) so lint failures are caught before freezing commits or delta patches.

**What the change made untrue.** Before that commit, list each choice id, observation field and on-screen sentence whose behaviour, meaning or words the change alters. Then search for each, not for the ticket's topic:

- **In the documents:** `git grep -nF -e "$term" -- docs art GLOSSARY.md`, a field by its own name in backticks. Read every hit, and the documentation at each field's definition, and correct what is no longer true.
- **In the native tests:** `git grep -nF -e "$words" -- tests/native tests/native.rs`, once with a run of each sentence's words that holds no variable, and once with each field in both its forms, `-e '["name"]' -e '"name":'`. Read every hit, and add each regression that asserts one to the wider focused selectors. A test can assert a field's kind alone: #737 searched for a field's old value, `"Selecting"`, and missed `["removal"].is_string()`, which then failed in the complete suite.

#560 searched for "Cash" and "transfer", and review then found passages of `seat.md` and `CHOICE.md` it had made untrue, and a wrong hint whose words an unselected native regression asserts. Searched afterwards on that base, the altered ids, fields and sentence reach six of seven such passages. The seventh, a list of what stays the human's, names none of them, so also reread each list the change adds a case to.

**What the change claims.** Before that commit, reread each comment, test name and document sentence it adds, and its message. For each count, and each "every", "all", "none", "only" or "no test does this", run the search or read the code that settles it, and narrow the sentence to what that shows. The standard is **Accurate claims** in [`CODING_STANDARDS.md`](../../../CODING_STANDARDS.md). All five hard Standards findings on #754, and all five on #753, were such sentences, and the fix of one on #754 brought in another, which cost a further commit, check and confirmation. This step is on trial: for the next three tickets, record in the handoff how many review findings were inaccurate sentences, and drop the step if they do not fall.

**Deferred issues the change wakes.** Before that commit, print the condition of every deferred issue and read each one, since most name a situation and not a file:

```bash
gh issue list --state closed --label wontfix --limit 500 --json number,comments --jq '
  .[] | "#\(.number) " + (.comments[].body | split("\n")[]
    | select(test("^\\W*(when to reopen|return condition)"; "i")) | .[0:500])'
```

When the change meets one, record it in the handoff. Once the change has merged, reopen that issue with a comment that names the pull request, and replace its `wontfix` label with `needs-triage`. #749 edited the file that #728's condition names, and only the retro noticed.

For a native ticket, two more reads belong before that commit, since each finding changes the candidate and restarts its check:

- **Every new or changed capture** of the development probes, whole and then cropped where the view is scaled down. #559 stopped two checks for display defects on screens it had captured before the first one started.
- **The native selection:** `scripts/heavy scripts/native --changed-since "$base" --list`, with `base` set to the ticket's base. It reads uncommitted changes. A fan-out comes from a change that many regressions reach by name, such as a module-level import matching a shared helper. #559 made two private helpers of one native test visible and selected 178 regressions; with helpers of its own, 3.

Run the [affected integration selectors before Vulkan](../../../docs/agents/native-tests.md#before-vulkan). When the first native probe runs a regression, use the [single-selector procedure](../../../docs/agents/native-tests.md#evidence-for-exact-review). For a playable extension, use the probe to ground the existing route inventory before committing the first candidate for broader checks.

For a native rules ticket with unchanged launcher, harness and assets, commit the local candidate after the affected integration selectors and any early probe pass. Gather native evidence for review on that commit. For other native tickets, the usual order is to commit after the focused development probes pass. Keep dirty runs available for diagnosis.

For a display defect with a recorded reproduction, replay it on the candidate and inspect the affected control in the resulting capture before starting `scripts/check`.

Run [`scripts/detached scripts/check`](../../../docs/agents/parallel-work.md#detached-local-checks) on the clean candidate. Set `check_run` to the printed evidence directory and use its waiter as the gate before launching focused native runs or package builds. A failed or interrupted check leaves those jobs unstarted. For a native ticket, set `base` to the ticket's base and use the admitted card directory and renderer settings:

```bash
scripts/detached --wait "$check_run" &&
  scripts/detached --setenv="CUBA_TEST_CARDS=$CUBA_TEST_CARDS" \
    --setenv="WGPU_BACKEND=${WGPU_BACKEND:-vulkan}" scripts/native --changed-since "$base"
```

Keep the `native-changing verdict:` log for exact review. Run the [wider focused selectors](../../../docs/agents/native-tests.md#evidence-for-exact-review) through the [detached launcher](../../../docs/agents/parallel-work.md#detached-local-checks) after the repository check passes.

For a ticket without native work, set `base` to the work's base (`git merge-base HEAD origin/main`, or the integration branch the ticket started from), and use the same gate for the classification alone:

```bash
scripts/detached --wait "$check_run" &&
  scripts/detached scripts/native --changed-since "$base" --list
```

Once the check has passed, request review while the classification runs, with its verdict marked pending in the handoff. Record the verdict there before delivery. If it reads other than "not native-changing", treat the delivery as the [native delivery guide](../../../docs/agents/native-tests.md#tickets-and-deliveries) says for that verdict.

Require recorded exit 0 with the matching clean candidate and the required selectors. When extending play past the previous build end, include the [worked handoff and seat-state checks](../../../docs/agents/native-selectors.md#card-advances-and-event-decisions). If a repair changes the candidate, rerun those required checks on the replacement commit (including `scripts/native --changed-since REV` through `scripts/detached` for a native ticket) before requesting follow-up review.

## Review and fixes

Before exact review, record the candidate revision, selectors, elapsed time and result in the ticket handoff. For each required native route, point from the ticket's acceptance criteria to the [executed assertions and observations](../../../docs/agents/native-tests.md#evidence-for-exact-review), including the committed reopen and successor decision when required. Give reviewers the revision and handoff together. Mark a [qualifying small follow-up](../implement-spec/SKILL.md#small-follow-up) in the handoff for single-reviewer treatment.

When a finding names one member of a family, such as one path alias, encoding or boundary value, fix the family with a closed rule and test its representative members. In #571 (PR #574), three review passes found a single link that escaped the refusal (and untested path aliases), then a chain of links, then the chain's limit, until an `OPS-4` stop; the closed rule (a list that is a link is refused) passed its first review.

Keep one current status at the top of the existing handoff. Replace it in place when requesting review, starting a follow-up pass, or closing out. Record the current candidate or delivery revision, the current safe return point, the revision the checks ran on, the native fingerprint when applicable, and the follow-up pass status. At closeout, reread the opening and confirm its return point matches the delivered state. Keep earlier review and run records under their own revisions.

## Delivery

Hand a candidate to the owner for a playtest as soon as it has the playtest row's checks in the [native delivery guide](../../../docs/agents/native-tests.md#tickets-and-deliveries); the complete suite gates the merge. Before asking the owner to play a candidate, write the playtest steps and rehearse the packaged launch command as [Native owner handoff](../../../docs/agents/seat.md#native-owner-handoff) says (#552 retrospective).

Take each step's expected result from the integration test that plays the same position, or from that position played and observed; `cuba-tools replay-save` writes a save at a position the owner should not reach by hand. In #563, a step promised that a Santiago Assault right after the opening Passes removes 26July pieces; there its Guerrillas are Underground, and `card_17_assault` asserts that Assault removes nothing. An integration test checks the game, not the screen: take text the owner reads from the rehearsal capture. #555's draft promised a report sentence its test found, but an edition opens only for a faction the owner does not play.

After review clears, use the [native delivery guide](../../../docs/agents/native-tests.md#tickets-and-deliveries) to classify the handoff. Read native-changing from the verdict that `scripts/native --changed-since` prints, run from the work's base on the reviewed head, unless the guide's **New exclusions** applies; the activation comment records no classification. For a child going to a spec's integration branch, record its focused results in the ticket handoff. For a standalone delivery, [check the live base](../../../docs/agents/issue-tracker.md#final-base-check), merge it in if needed, and ensure `scripts/check` has passed on the reviewed delivery head (rerun through `scripts/heavy` or `scripts/detached` if a merge or fix changed the head).

When the native guide requires a complete run, start it on the reviewed head, or await one already running there. Reuse earlier full evidence only under the native suite reuse conditions. Use focused native checks for review when the delta from a candidate with complete native evidence is a [small follow-up limited to wording](../implement-spec/SKILL.md#small-follow-up) and the cards, renderer and environment match. A commit made after review, a merge that changes reviewed files or a fix for a failed suite is reviewed as code-review's "Fixes" describes.

For a standalone delivery, when a wording fix changes the suite inputs, start the replacement complete run when the [native delivery guide](../../../docs/agents/native-tests.md#tickets-and-deliveries) says: the closing check compares the merged tree's suite inputs with a complete run's.

If the complete standalone run is due after review, follow [Launch the standalone native suite](#launch-the-standalone-native-suite).

Write the pull request body as the [pr skill](../pr/SKILL.md) says. Read that file whole: its Evidence section, after the menu of visuals, says what the body shows for a workflow change.

If publication authority covers a draft, [start hosted CI alongside final native verification](../../../docs/agents/issue-tracker.md#draft-pr-during-final-verification).

### Launch the standalone native suite

With `CUBA_TEST_CARDS` set, run this four-worker command on the RTX 2080 Ti.

```bash
scripts/native-shards --test-threads=4 --check-live-base
```

Use `--test-threads=2` or `--test-threads=1` when the [shard guide](../../../docs/agents/native-runs.md#detached-native-shards) calls for fewer workers. As soon as the printed evidence directory's `run.log` has its header, confirm `check live base: true`. If the header reads `false`, [cancel the run](../../../docs/agents/native-runs.md#detached-native-shards) and relaunch with `--check-live-base`.
