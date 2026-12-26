---
name: code-review
description: "Review code or source-document changes since a fixed point (commit, branch, tag, or merge-base) against repository standards and the originating spec. Runs both reviews in parallel sub-agents and reports them side by side. Use when the user wants to review a branch, a PR, work-in-progress changes, or asks to \"review since X\"."
---

Two-axis review of the diff between `HEAD` and a fixed point the user supplies:

- **Standards**: do the changes conform to this repo's applicable documented standards?
- **Spec**: do the changes faithfully deliver the originating issue / spec?

Both axes run as **parallel sub-agents** so they don't pollute each other's context, then this skill aggregates their findings. Start every sub-agent with a fresh context window.

The issue tracker should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

## What a claim rests on

Both prompts carry these two rules, in these words:

- **Checked.** Beside each thing reported clean, name the command run or the text read. List what was not run or read as not checked.
- **Unreachable.** "No position reaches this" needs a search or a worked derivation over the legal decisions. Without one, write "not found".

## Process

### 1. Pin the fixed point

Whatever the user said is the fixed point (a commit SHA, branch name, tag, `main`, `HEAD~5`, etc.). If they didn't specify one, ask for it.

Capture the diff command once: `git diff <fixed-point>...HEAD` (three-dot, so the comparison is against the merge-base). Also note the list of commits via `git log <fixed-point>..HEAD --oneline`. When the diff exceeds ~8 KB, include `git diff --name-only <fixed-point>...HEAD` so reviewers can run per-file `git diff <fixed-point>...HEAD -- <file>`, or save the patch once under `local/handoffs/` for both reviewers to read untruncated.

Before going further, confirm the fixed point resolves (`git rev-parse <fixed-point>`) and the diff is non-empty. A bad ref or empty diff should fail here, not inside two parallel sub-agents.

### 2. Identify the spec source

Look for the originating spec, in this order:

1. Issue references in the commit messages (`#123`, `Closes #45`, GitLab `!67`, etc.), fetched via the workflow in the tracker doc.
2. A path the user passed as an argument.
3. A spec file under `docs/`, `specs/`, or `.scratch/` matching the branch name or feature.
4. If nothing is found, ask the user where the spec is. If they say there isn't one, the **Spec** sub-agent will skip and report "no spec available".

### 3. Identify the standards sources

Search the repo for every file that documents how code should be written. When `CODING_STANDARDS.md` or `CONTRIBUTING.md` exists, it must be on the list.

In this repository the list starts from:

- `CODING_STANDARDS.md`: the judgement rules, accurate claims above all.
- `CLAUDE.md`, project section: "Documenting a change", Rust before bash, and what stays out of Git.
- `GLOSSARY.md` with `docs/agents/domain.md`: glossary terms in code and documents, each concept's `_Avoid_` terms included.
- The foundations (`docs/foundation/`) and ADRs (`docs/adr/`) the change touches, and the constitution rules the spec cites (`rule ID…` prints them).
- The agent document that owns the changed area, under `docs/agents/`.

The Standards axis also checks that a committed document states what is decided, and that what still awaits the owner is on the issue or pull request (`GOV-2`), where an answer makes no committed line untrue.

For source-only documents/research, collect the applicable documentation, source-authority and evidence standards instead. Skip the code-smell baseline and do not demand executable tests or scaffolding. The Standards review checks citations, source identities/precedence and evidence limits against those standards. The Spec review checks source reconciliation, independently checks relevant calculations, and compares general rules and exceptions with worked examples. Verify that conclusions, acceptance status and claimed downstream readiness match the cited evidence and recorded authority. For mixed changes, apply these checks to the documents and code checks to the executable changes.

**Whole paragraphs.** Where the diff edits, moves or splits a paragraph of a document, or adds one that continues it, both reviews check all of that paragraph, its unchanged claims included. Name the paragraph in both prompts: #745 added one below a sentence that had been false since 2026-12-10, and both reviewers found it because their prompts named it. #742 moved a sentence that was already false. Its prompts asked whether the new sentences were true and the old steps unchanged, and neither first report said that an old sentence was false.

For native changes, use [Tickets and deliveries](../../../docs/agents/native-tests.md#tickets-and-deliveries) to identify the handoff. Find the focused runs in the ticket handoff. For integration branch review, identify the affected children from the spec and candidate commits, then read their handoffs. Use [Evidence for exact review](../../../docs/agents/native-tests.md#evidence-for-exact-review) to check that the runs cover the candidate's affected routes and required observations, captures and reopens. For a standalone or grouped delivery to `main`, report the full hardware gate as pending until the PR records complete evidence applicable to the reviewed delivery head.

When a handoff makes an inherited paid Operation playable, follow one played route from the menu into the Operation and past its first payment. Check the rendered instruction and result bounds and open each changed **Inspect** control for its rule text. The existing [4K handoff step](../../../docs/agents/seat.md#native-owner-handoff) applies to these states. Use #549's [Limited Terror regression](../../../tests/native.rs) as the example.
For executable changes, the Standards axis also carries the **smell baseline** below: a fixed set of Fowler code smells (_Refactoring_, ch.3) that applies even when a repo documents nothing. Two rules bind it:

- **The repo overrides.** A documented repo standard always wins; where it endorses something the baseline would flag, suppress the smell.
- **Always a judgement call.** Each smell is a labelled heuristic ("possible Feature Envy"), never a hard violation. Like any standard here, skip anything tooling already enforces.

Each smell reads *what it is* → *how to fix*; match it against the diff:

- **Mysterious Name**: a function, variable, or type whose name doesn't reveal what it does or holds. → rename it; if no honest name comes, the design's murky.
- **Duplicated Code**: the same logic shape appears in more than one hunk or file in the change. → extract the shared shape, call it from both.
- **Feature Envy**: a method that reaches into another object's data more than its own. → move the method onto the data it envies.
- **Data Clumps**: the same few fields or params keep travelling together (a type wanting to be born). → bundle them into one type, pass that.
- **Primitive Obsession**: a primitive or string standing in for a domain concept that deserves its own type. → give the concept its own small type.
- **Repeated Switches**: the same `switch`/`if`-cascade on the same type recurs across the change. → replace with polymorphism, or one map both sites share.
- **Shotgun Surgery**: one logical change forces scattered edits across many files in the diff. → gather what changes together into one module.
- **Divergent Change**: one file or module is edited for several unrelated reasons. → split so each module changes for one reason.
- **Speculative Generality**: abstraction, parameters, or hooks added for needs the spec doesn't have. → delete it; inline back until a real need shows.
- **Message Chains**: long `a.b().c().d()` navigation the caller shouldn't depend on. → hide the walk behind one method on the first object.
- **Middle Man**: a class or function that mostly just delegates onward. → cut it, call the real target direct.
- **Refused Bequest**: a subclass or implementer that ignores or overrides most of what it inherits. → drop the inheritance, use composition.

### 4. Spawn both sub-agents in parallel

Issue both sub-agent calls together, and aggregate the reports once both have returned. Send them in a message of their own, once every file their prompts name is written: calls in one message run side by side, so in #557 a refused handoff update left both reviewers reading an unfinished handoff. Before launching sandboxed read-only reviewers (Antigravity or Codex), save the fetched issue or PR with its comments under `local/handoffs/` as pretty-printed JSON (`gh ... --json ... | jq .`) or multi-line Markdown—not one minified JSON line—and pass that file path to both reviewers so each axis can read targeted sections and inspect issue labels, owner attribution, and sibling records without network access. In Antigravity sessions, spawn both reviewers with `TypeName: "self"`, `Model: "inherit"` (per the Antigravity standing choice in `CLAUDE.md`), and explicit read-only instructions so they can run `git diff`, `git log`, and `rule` (`research` has no shell).

**Codex reviewers.** Start each approved reviewer in a persistent user service from the first launch. Write its prompt under `local/handoffs/` and name the saved issue or PR copy above so the review can run read-only. Use an absolute worktree and absolute paths for the prompt, log, report and exit file. Give every invocation a distinct unit name and new output paths.

```bash
.claude/skills/code-review/scripts/launch-review "$unit" "$worktree" "$prompt" "$log" "$receipt" \
  codex exec -m "$model" -c "model_reasoning_effort=$effort" -s read-only -o "$report" -
```

Read the log's `session id:` and retain it with the report. Wait for the exit file and read the report after exit 0. If the service ends without a receipt, check its user journal. To resume an approved follow-up, use the same launcher with `codex exec resume -m "$model" -c "model_reasoning_effort=$effort" -c sandbox_mode=read-only -o "$report" "$session" -` and fresh output paths. The original model and effort both stay explicit.

**Standards sub-agent prompt** should include:

- The full diff command and commit list.
- The list of standards-source files and applicable review checks from step 3. For executable changes, also paste the smell baseline in full; omit it for source-only work.
- When the diff adds a Cargo dependency or a general mechanism (text measurement, layout, input, persistence, or tooling that reads another repository's files, such as Cargo manifests or pins): the check that its issue or PR records foundation 3's inspection for it ("Before every feature"), with each sibling's inspected `origin/main` revision and one of the four dispositions.
- In the first review, when the handoff has a `claims.md` (implement, "What the change claims"): its path, and the check that what stands after each `Settled by:` settles that sentence.
- The brief: "Report, per file/hunk where relevant, (a) every place the diff violates a documented standard: cite the standard (file + the rule); and (b) for executable changes, any baseline smell you spot: name it and quote the hunk. Distinguish hard violations from judgement calls: documented-standard breaches can be hard, but baseline smells are always judgement calls, and a documented repo standard overrides the baseline. Skip anything tooling enforces. Under 400 words."

**Spec sub-agent prompt** should include:

- The diff command and commit list.
- The path or fetched contents of the spec.
- When the spec promises *every* or *never* over an input space: the check that the handoff carries the implement skill's **inventory** of input cases and that it covers the promise. A missing inventory or a missing row is a finding.
- For documents/research, the source-review checks from step 3 and pointers to the controlling sources and acceptance record.
- When the diff draws a selected `art/atlas/` design: the design's export, a settled native capture of the same state, and the check that every element of the export is in the capture within the task's tolerance or listed as a departure.
- The brief: "Report: (a) requirements the spec asked for that are missing or partial; (b) behaviour in the diff that wasn't asked for (scope creep); (c) requirements that look implemented but where the implementation looks wrong. Quote the spec line for each finding. Under 400 words."

If the spec is missing, skip the Spec sub-agent and note this in the final report.

**Single reviewer.** When the caller marks the change a small follow-up, spawn one fresh sub-agent instead of two. Give it both prompts' contents and have it report `## Standards` and `## Spec` as separate sections, in that order, each under its own word limit.

**Large diffs.** When the diff is too large for 400 words to hold every finding, each sub-agent writes its full findings, most severe first, to a file under `local/handoffs/` and returns a summary within the limit. The summary keeps every hard violation (Standards) or every wrong implementation (Spec).

**Fixes.** A commit made after a review, the caller's own fix included, is reviewed as a delta from the last reviewed commit, so that the head merged is a reviewed head (`docs/agents/issue-tracker.md`, "Operations", Merge). Resume the sub-agent that raised the finding where the harness allows; it confirms each fix against the code. A fix that corrects a claim corrects every restatement of it: search the pull request, the issue, the handoff and the changed documents for the claim before asking for confirmation. A delta that changes only documents, comments or pull-request text goes to that reviewer alone; a delta that changes behaviour goes to both axes. When a fix widens what the owner approved, or adds a cost they were not shown, ask before the merge (`AUTH-2`).

**Choosing reviewers.** When you ask the owner which model and effort the reviewers run on, ask in the same question about the follow-up pass that [implement](../implement/SKILL.md) defines (no pass, the pass, the pass with **cover**, or the pass with cover and a **reserve**), unless the caller has settled it already.

### 5. Aggregate

Present the two reports under `## Standards` and `## Spec` headings, verbatim or lightly cleaned. Do **not** merge or rerank findings, because the two axes are deliberately separate (see _Why two axes_).

End with a one-line summary: total findings per axis, and the worst issue _within each axis_ (if any). Don't pick a single winner across axes: that's the reranking the separation exists to prevent.

## Why two axes

A change can pass one axis and fail the other:

- Code that follows every standard but implements the wrong thing → **Standards pass, Spec fail.**
- Code that does exactly what the issue asked but breaks the project's conventions → **Spec pass, Standards fail.**

Reporting them separately stops one axis from masking the other.
