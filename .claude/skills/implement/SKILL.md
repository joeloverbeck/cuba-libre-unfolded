---
name: implement
description: "Implement a piece of work based on a spec or set of tickets."
disable-model-invocation: true
---

Implement the work described by the user in the spec or tickets.

When the ticket or spec stands outside this session and the session already holds other work, the ticket's own triage included, say so before you read anything, and ask whether to start over after `/clear` (#755).

If the user passes a ticket reference, fetch it from the [issue tracker](../../../docs/agents/issue-tracker.md) and state its title before starting. If the reference is ambiguous, ask.

Read each of these whole when it applies:

- **[NATIVE.md](NATIVE.md):** a native ticket, from activation on; and any ticket whose [classification](#candidate-verification) reads other than "not native-changing".
- **[PLAYTEST.md](PLAYTEST.md):** a candidate for the owner to play, as soon as it has the playtest row's checks in the [native delivery guide](../../../docs/agents/native-tests.md#tickets-and-deliveries), and before you ask them. Its last section is for when they answer.
- **[DECISION-ONLY.md](DECISION-ONLY.md):** a ticket that produces no commits or pull request (`EVID-4`), such as a measurement or audit.
- **[ANTIGRAVITY.md](ANTIGRAVITY.md):** an Antigravity session, before you ask about reviewers.

## Activation

Before asking for activation on a ticket that adds or carries state across a reopen, inspect the transition and saved position at the fixed point. Trace how the proposed state would enter exact replay, and read `FORMAT` in [`src/save.rs`](../../../src/save.rs). If the candidate will change the save shape, include the format decision in the first activation batch. Name the format the candidate would refuse under [ADR 0003](../../../docs/adr/0003-a-save-opens-by-exact-replay.md) and explain how the existing save and its `.previous` file would be preserved. Quote the owner's decision in the activation comment. If the need emerges during implementation, raise it when the consequences are known.

Before the work starts, and for every ticket, ask in one batch, with your recommendations: which model and effort the reviewers run on, and each activation term the ticket leaves open (the appetite, a `WORK-3` continuation — see [Checking WORK-3](../../../docs/agents/issue-tracker.md#checking-work-3), who merges and who closes the issue, since [merging never closes one](../../../docs/agents/issue-tracker.md#closing-issues)).

Before the activation comment, read `docs/foundation/03-engineering-and-reuse.md`, run `.claude/skills/implement/scripts/inspect-siblings --private-dir local/handoffs/issue-<N> --rust '<PATTERN>'` (drop `--rust` for non-Rust work; `--rust` searches `*.rs` trees across workspace and single-crate layouts, and `--private-dir` keeps each private sibling's log isolated per issue), record each sibling's inspected revision, location and disposition as foundation 3 requires, and read each other document `CLAUDE.md` pairs with the ticket's area; the comment names each document read. Where the ticket's brief already holds that sibling record, link to it: the privacy hook asks the owner about each new line that names a private sibling (#747).

Work starts once the appetite and any `WORK-3` continuation are answered (`OPS-1`, `WORK-3`). The activation comment quotes the owner's answers; a merge or closure the owner did not answer reads "not given", and stays the owner's. [#656's activation](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/656#issuecomment-7808616929) shows the sections in order: recorded owner terms, selected outcome and increment (`WORK-1`), reuse survey, documents read and execution. When the ticket's activation already quotes those answers, post a resumption comment that names its safe return point as met. The comment ends any owner-ordered pause ([parallel-work.md](../../../docs/agents/parallel-work.md#briefs-and-ledgers), "Ledgers"). Ask only what that activation leaves open.

At activation or resumption, refresh the opening of the existing handoff with the current decision, revision, safe return point and any pending choices. Keep earlier decisions and their evidence under their original dates.

**Reviewer selection.** Recommend reviewer models from the remaining usage that [implement-spec](../implement-spec/SKILL.md) says to bring: the Codex meter and Claude's weekly usage, which `scripts/usage` prints. Astra always uses its separate batch confirmation.

**Follow-up review pass and cover.** Offer the owner a separate, optional choice in the activation batch for one follow-up review of in-scope fixes by the same named reviewers at their original models and efforts. Its options are no pass, the pass alone, the pass with **cover**, or, recommended, the pass with cover and a **reserve**.

- **Cover:** after the pass, an in-scope fix limited to comments or documents, made for a finding of those reviewers, goes to the reviewer who raised it at the same model and effort, without another question ([the owner's choice of 2026-12-01](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/366#issuecomment-7313883109)).
- **Reserve:** one more pass by the same reviewers at the same models and efforts, without another question, on in-scope fixes that change more than comments or documents, made for a finding of the follow-up pass or of a covered confirmation. Cover applies after it too (#555, #560, #656).

List each reviewer's job, model and effort for that pass and quote the owner's explicit selection in the activation comment. Before starting the follow-up batch, check that the names, settings and scope match the selection and that the pass is still unused. A pass beyond those selected or a change to those terms requires a fresh choice. The reviewers' confirmation of fixes under code-review's "Fixes" is this pass or the reserve, or under cover a covered confirmation, which is not an additional pass. Without an unused selected pass, an unused reserve or cover that applies, ask before it. When the pass finds inaccuracies only in the handoff, correct them without a further pass and record each correction in the handoff. A change to a committed line that neither cover nor an unused reserve includes needs a fresh choice.

Record the delivery destination in the activation comment. For grouped delivery, read the integration branch from the parent issue's activation or resumption record and confirm its current tip before creating the ticket worktree. For an authorized standalone delivery, name `main`. If its parent spec plans a grouped delivery, name in the batch the sibling tickets that assume it, and record on the parent which of them still have a grouped delivery to verify after this standalone one. For work authorized only for local handoff, record that handoff and who decides the delivery destination.

Before a worktree's first heavy command, choose its [Cargo target](../../../docs/agents/parallel-work.md#builds) and prepare the warm target if one is available. A ticket without native work needs this too: unless it changes Markdown alone, its [native classification](#candidate-verification) builds the native tests (#724: over 8 minutes from an empty target).

## Implementation

Call the Skill tool with "tdd" where possible, at pre-agreed seams. For a behavior-preserving refactor, including one a reviewer asks for, such as replacing local logic with a shared function, run new assertions for preserved behavior against the fixed-point code before replacing code, including test support (#571). Where [native-tests.md, "Before Vulkan"](../../../docs/agents/native-tests.md#before-vulkan) calls for the played-route comparison, run it and record its result in the handoff. When replacing a card-number or derived lookup, search `src/` for the raw discriminants (`current_card`, card numbers, faction variants) as well as the removed symbol so inline copies in `src/tabletop/` and `src/game.rs` are caught before commit.

Write the **inventory** before implementing a promise over an entire input space or all callers, including *every*, *never*, and *wherever*. Start the rows from each case the ticket names, quoted, then add the branches the code adds (#535).

A case that the change covers beyond the ticket's words gets a row, a test and a caller search of its own (#738).

For inputs, list each dimension and its cases, such as item kinds crossed with added, changed, deleted, moved and binary file states, and for path walks, symlinks (file and directory: valid, broken, and cross-worktree/outside-root) and relative vs. absolute targets. For a cut, cap or limit, give each side of the boundary a row, and the value that ends exactly on it (#670). Where a requirement names pass and fail outcomes for a case, row and test both sides (#685).

For deduplication, search for the underlying operation or authority API as well as the named helpers, including inline closures, wrapper methods and feature-gated paths. Record whether each match migrates or retains distinct behavior. Compare the old implementations before replacement and inventory differing return values, effects, embedded assertions and failure paths, with evidence for each behavior to preserve (#678).

For callers, list each distinct route, including inspection-only offers. When new state is set inside a shared function, list every caller of that function, including callers outside the ticket's card or phase, and what limits or clears the state for each (#656).

Name the specific test, assertion, or documented limit beside each individual row in the handoff. For game routes, name the evidence for each applicable stage (offer, commit, and reopen) and identify played and prepared positions (#369, #488). For a structural invariant over a finite menu or action set, fail on unclassified entries (closed-world) and assert every expected key was visited (#649). After each change to code that keeps the promise, rerun the affected cases on the ticket's recorded real input before requesting review. In-memory fixtures can supplement those runs.

When the work meets a rule that the ticket does not settle, or the build turns out stricter than the rules, work through [rules-doubts.md](../../../docs/agents/rules-doubts.md) before you ask the owner, recommend, or record a [local policy](../../../docs/local-rule-policies.md).

When an Operation pauses for a player decision, extend its worked-position test through each pause. Use the rules and starting position to identify which effects have happened and which are still owed. When Finish would be premature, submit it and verify that the player observation still shows the pending decision and its outstanding effects. Check which pieces the player can use before and after the effect. For a saved decision, reopen it in the same build and check those expectations again. [Santiago Attack's saved target choices](../../../tests/integration/persistence.rs) (`santiago_attack_resolves_the_committed_face_or_ambush_and_hands_off`) are a worked example.

When a choice names a piece by ordinal, include how the preview adds or removes pieces before assigning ordinals. Test the last surviving recipient and the first preview-only recipient where both exist.

Before exact review of a workflow change, follow the [workflow walkthrough](../../../docs/agents/issue-tracker.md#workflow-change-walkthroughs).

Run typechecking and single test files regularly. As soon as a shared signature changes, typecheck all targets that use it with the affected features enabled. For a signature or test helper shared with the tabletop, check both default features (`scripts/heavy cargo check --locked --all-targets`) and `--features tabletop` (`scripts/heavy cargo check --locked --all-targets --features tabletop`), and gate tabletop-only test helpers with `#[cfg(all(test, feature = "tabletop"))]`.

When implementation adds a Cargo dependency or a general mechanism beyond activation's search (such as text measurement, layout, input, persistence, wrapping a shared `unfolded-*` crate, or tooling that reads another repository's files, such as Cargo manifests or pins), run `.claude/skills/implement/scripts/inspect-siblings --private-dir local/handoffs/issue-<N> '<PATTERN>'` (adding `--rust` only when searching `*.rs` files; omit it for Cargo manifests or scripts) for it before committing and record each sibling's `origin/main` revision, public source location (keeping each private sibling's details in its log under `local/handoffs/`), and disposition in the handoff and PR. **Older trees:** when the workspace layout or a package name changes, check the scripts as [Builds](../../../docs/agents/parallel-work.md#builds), "Older trees", says.

## Candidate verification

Put the [current issue reference](../../../docs/agents/issue-tracker.md#closing-issues) in the commit that starts candidate verification. Before committing a candidate or review-fix delta that edits Rust code (`src/`, `tests/`, or `tools/src/`), run `scripts/heavy cargo clippy --locked --all-targets -- -D warnings` (plus `--features tabletop`, `--features occupancy-review`, or `-p cuba-dev` matching the touched targets, as `scripts/check` does) so lint failures are caught before freezing commits or delta patches.

**What the change made untrue.** Before that commit, list each choice id, observation field and on-screen sentence whose behaviour, meaning or words the change alters or removes. When it adds a second way to do something, also list the words that state the first (**Lifted limits** in [`CODING_STANDARDS.md`](../../../CODING_STANDARDS.md)). Then search for each, not for the ticket's topic:

- **In the documents:** `scripts/find-words "$term" docs art GLOSSARY.md`, which also finds words that a line break splits; a field by its own name in backticks. Read every hit, and the documentation at each field's definition, and correct what is no longer true.
- **In the native tests:** `scripts/find-words "$words" tests/native tests/native.rs`, with a run of each sentence's words that holds no variable, and `git grep -nF -e '["name"]' -e '"name":' -- tests/native tests/native.rs` for each field. Read every hit, correct what is no longer true, and add each regression that asserts one to the wider focused selectors. A test can assert a field's kind alone, as `["removal"].is_string()` does (#737).

Also reread each list the change adds a case to: such a list can name none of the altered words (#560).

**What the change claims.** When the change edits Markdown, run `scripts/markdown-lines` first: splitting a line that the commit hook would refuse can change this list (#769). Before that commit, list the sentences and function names it adds that hold "every", "only", "no" or a like word, with `base` as the branch the work starts from, `origin/main` or an integration branch:

```bash
scripts/heavy cargo run --locked --quiet -p cuba-dev -- \
  added-claims "<main checkout>/local/handoffs/issue-<N>/claims.md" "$base"
```

After each `Settled by:` in that file, name the search or the line of code that settles the sentence, or narrow the sentence until you can. A run settles a sentence about what a test, walk or helper reads or catches: have it count what it read, and compare that with a count made another way (#755: 887 states read of 1,843 promised, and the test passed). Elsewhere, name the test.

The step is done when the command, run again on the text you commit, exits 0. Do the step once more on the final pull request text, before you publish it, with that file as a last argument. The list then also holds what later commits added. An answer stays while its sentence does, so check again each answer that a later commit touched. If that changes a committed sentence, the new commit is reviewed as code-review's "Fixes" says. The list leaves out sentences without such a word, such as a bare count: reread those that the change adds, and its message, yourself. The standard is **Accurate claims** in [`CODING_STANDARDS.md`](../../../CODING_STANDARDS.md).

**Deferred issues the change wakes.** Before that commit, print the condition of every deferred issue and read each one, since most name a situation and not a file:

```bash
gh issue list --state closed --label wontfix --limit 500 --json number,comments --jq '
  .[] | "#\(.number) " + (.comments[].body | split("\n")[]
    | select(test("^\\W*(when to reopen|return condition)"; "i")) | .[0:500])'
```

When the change meets one, record it in the handoff. Once the change has merged, reopen that issue with a comment that names the pull request, and replace its `wontfix` label with `needs-triage` (#749).

For a display defect with a recorded reproduction, replay it on the candidate and inspect the affected control in the resulting capture before starting `scripts/check`.

Run [`scripts/detached scripts/check`](../../../docs/agents/parallel-work.md#detached-local-checks) on the clean candidate. Set `check_run` to the printed evidence directory and use its waiter as the gate before launching focused native runs or package builds. A failed or interrupted check leaves those jobs unstarted.

For a ticket without native work, set `base` to the work's base (`git merge-base HEAD origin/main`, or the integration branch the ticket started from), and use the same gate for the classification alone:

```bash
scripts/detached --wait "$check_run" &&
  scripts/detached scripts/native --changed-since "$base" --list
```

When the change is to Markdown alone, get the same verdict without building the native tests (on #771's change, from an empty target: 19 seconds, where the command above took almost six minutes):

```bash
test -z "$(git diff --name-only --no-renames "$base" -- ':(exclude)*.md')" &&
  scripts/detached cargo run --locked --quiet -p cuba-dev -- \
    native-changes "$base" /dev/null /dev/null /dev/null /dev/null
```

If another file changed, this stops at its first line and prints nothing. Use the command above.

Once the check has passed, request review while the classification runs, with its verdict marked pending in the handoff. Record the verdict there before delivery. If it reads other than "not native-changing", deliver as [NATIVE.md](NATIVE.md#delivery) says.

Require recorded exit 0 with the matching clean candidate and the required selectors. If a repair changes the candidate, rerun those required checks on the replacement commit before requesting follow-up review.

## Review and fixes

Before exact review, record the candidate revision, selectors, elapsed time and result in the ticket handoff. Give reviewers the revision and handoff together. Mark a [qualifying small follow-up](../implement-spec/SKILL.md#small-follow-up) in the handoff for single-reviewer treatment.

**Departures.** List each difference from the ticket's words once, the owner's answers during the work included: in the draft of the pull request body, `local/handoffs/issue-<N>/pr-body.md`. Write that list before exact review, give reviewers the draft with the handoff, and have the handoff link to it (#755). Work without a pull request keeps the list in the handoff.

When a finding names one member of a family, such as one path alias, encoding or boundary value, fix the family with a closed rule and test its representative members (#571).

Keep one current status at the top of the existing handoff. Replace it in place when requesting review, starting a follow-up pass, or closing out. Record the current candidate or delivery revision, the current safe return point, the revision the checks ran on, the native fingerprint when applicable, and the follow-up pass status. At closeout, reread the opening and confirm its return point matches the delivered state. Keep earlier review and run records under their own revisions.

## Delivery

After review clears, use the [native delivery guide](../../../docs/agents/native-tests.md#tickets-and-deliveries) to classify the handoff. Read native-changing from the verdict that `scripts/native --changed-since`, or the command for [Markdown alone](#candidate-verification), prints, run from the work's base on the reviewed head, unless the guide's **New exclusions** applies; the activation comment records no classification. For a child going to a spec's integration branch, record its focused results in the ticket handoff. For a standalone delivery, [check the live base](../../../docs/agents/issue-tracker.md#final-base-check), merge it in if needed, and ensure `scripts/check` has passed on the reviewed delivery head (rerun through `scripts/heavy` or `scripts/detached` if a merge or fix changed the head).

A commit made after review, a merge that changes reviewed files or a fix for a failed suite is reviewed as code-review's "Fixes" describes.

Write the pull request body as the [pr skill](../pr/SKILL.md) says. Read that file whole: its Evidence section, after the menu of visuals, says what the body shows for a workflow change.

If publication authority covers a draft, [start hosted CI alongside final native verification](../../../docs/agents/issue-tracker.md#draft-pr-during-final-verification).
