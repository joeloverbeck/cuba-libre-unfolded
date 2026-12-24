---
name: implement-spec
description: "Deliver the code or source-document outcome selected by /to-spec and /to-tickets."
disable-model-invocation: true
---

You have been provided a spec. This spec should have tickets associated with it, describing how to implement the spec.

The issue tracker should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

Grouped delivery uses a single **integration branch** for the spec, with every ticket resolved the way the issue tracker closes work.

The tickets are not a list of steps. They are a **task graph** with blocking relationships between them. This means there is always a **frontier** of tickets which are ready to be grabbed.

Start every subagent with a fresh context window.

Communication to and from subagents should be sparse. Communicate primarily through **context pointers**: to the spec, tickets, research notes, and previous commits. Don't duplicate information already available via pointers.

At activation, present one **role table** for the owner’s model and effort choices: an implementer for each ticket, the merger, both reviewers, the review-fix implementer, the explorer, and an extraction ticket’s reviewers and sibling merger. By [the owner’s standing choice of 2026-11-23](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/137#issuecomment-7101635096), a repair runs on its implementer’s settings and a re-review or resumed reviewer on its reviewer’s: say so when you launch one. Ask again only for a role the table lacks. In Antigravity sessions, map the role table to `Model` tiers (`flash_lite`, `flash`, `pro`, `inherit`) per the user’s subagent tier rules.

A launch on Fable, or at `xhigh` or `max`, prompts the owner and holds the whole session until they answer: launch it last, in its own message, once every other ready agent and merge is under way, and send a push notification first (`PushNotification`). Run ready implementers in the background where possible. Start their merger when its dependencies are ready. While an agent runs, do independent work and let its completion notification resume the dependent step. A notice that an agent is waiting on its own background work needs no action and no message to the owner.

Ask the activation's other questions in the same round as the role table. For related native tickets, agree on the delivery route at parent activation. Use steps 3–5 and [Resuming](#resuming) for grouped work. Record any authorized standalone ticket in the parent and use [implement's standalone route to main](../implement/SKILL.md) for its activation, execution and resumption. The [delivery guide](../../../docs/agents/native-tests.md#tickets-and-deliveries) defines the hardware gate for each route. Record the allowance, publication, sibling merges, and the scope of authorized cleanup for clean merged worktrees, branches and targets. Check disk headroom (`df -h`) and clean merged worktrees or targets left over from earlier work when proposing the cleanup scope. For a spec with extractions, ask whether an extraction may merge when a native window is the only path left unexercised.

Bring the owner's remaining usage with them: the Codex meter and Claude's weekly usage, beside what the remaining tickets need. `scripts/usage` prints both with the time of each reading; run it again before each batch of agents, or skip it in Antigravity sessions when no Claude or Codex worker is launched. A decision that blocks every ready ticket goes to the owner through `AskUserQuestion`; one that blocks nothing goes in a message. `AskUserQuestion` holds the session, and its wait counts toward the allowance ([Ledgers](../../../docs/agents/parallel-work.md#briefs-and-ledgers)): first start every agent, review and check the answer does not decide, and state the allowance left in the question. A recommendation to accept an exception to a binding rule follows `CODING_STANDARDS.md`, "Exceptions". A question or recommendation about the game's rules follows [rules-doubts.md](../../../docs/agents/rules-doubts.md), including one a subagent hands you.

## Steps

1. Read the spec and tickets to understand the task graph and accepted deliverable: executable code, source-only documents/research, or mixed work. Carry forward its evidence, owner-acceptance and publication boundaries; ticket dependencies do not supply missing authority.

2. Use an **exploration subagent** to conduct any exploration required by the tickets - relevant codebase files or external documentation. It is optional unless the spec names a sibling extraction or states what a sibling repository holds: then it runs before the first implementers, checks each such statement against the sibling’s current `main`, and you correct the spec’s premises from its notes before briefing anyone. A correction that changes what the spec promises goes to the owner first. Ensure the exploration subagent can save files - it should save its markdown notes under `local/handoffs/` (README, "Where files live"), where all future subagents can read them. It writes the sibling inspection as a separate file beside them, where a private sibling's entry gives only its inspected revision and disposition (foundation 3), and that file is what you post. This lets **implementer subagents** focus on implementation rather than exploration.

3. Create the integration branch, or continue on the existing one when resuming (see "Resuming" below). Record its name and starting revision in the parent issue's activation or resumption record before assigning a child. If the issue tracker closes work through PRs, or the user asks for one, open a draft PR after the first merge in step 5 (a branch with no commits ahead of main can't open one), referencing the spec and tickets with `For #N`. Link the draft PR to the current handoff on the spec issue. Keep changing ticket status, pauses and remaining decisions in that handoff; the draft PR needs only its scope and the link.

4. Record the delivery branch in each ticket's activation before assigning it. Confirm the current tip of the integration branch from the parent record before creating the ticket worktree. Use a fresh **implementer subagent** for each ticket, each in its own worktree under `local/worktrees/` on its own branch. Agents running at once share the machine's memory, disk and art editors: brief every subagent to follow `docs/agents/parallel-work.md`. Fill in [BRIEF.md](BRIEF.md) once for the spec and point every subagent at it. Prepare each ticket's warm Cargo target when available. For a native ticket, record the target and verified private-card directory in the private brief before the first heavy command. If card admission is pending, record it and continue input-independent checks. Each implementer subagent:
   - confirms its worktree is based on the integration branch before starting, and resets onto it if not;
   - for executable changes, uses test-driven development within the accepted scope. Before implementing a quantity choice, derive its full legal range from the governing rule and a worked position. Record the effect of each boundary (including zero when legal) and a refusal just outside the range. For an Operation that stays open across decisions, establish how the player can finish after giving away the last Resource, removing a needed piece or reaching the save limit, wherever those states are reachable. Test the exit from a saved position through the pending choice and Finish. Reopen the result and verify the recovery record contains the exact pre-Finish save.
   - for a new player-visible consequence, work out the expected effect independently in one legal position. Check the development seat’s explanation, the native preview before confirmation and the state after committing. Assert the facts that distinguish the outcomes, such as which piece stays on the board and how the count changes.
   - for real player sessions with model-call ceilings, [report each ceiling](../../../docs/agents/seat.md#reporting-a-real-sessions-call-limits) at its first measured event, before a dependent run;
   - for source-only documents/research, reconciles the controlling sources and revisions, independently checks calculations where applicable, and checks that general rules, exceptions and worked examples agree. Cite the evidence and label interpretations or unresolved conflicts. Skip TDD and executable scaffolding for this branch. In mixed tickets, apply each verification path to the relevant changes;
   - for a ticket that removes or renames a concept or term, finishes by searching every tracked file for the old one, whatever documents the spec lists, and records the search terms and each remaining hit in its done note;
   - merges the integration branch tip into its own branch, then runs `scripts/heavy scripts/check` on its head and reports done only when it exits 0

   A ticket that changes a sibling repository runs as [docs/agents/extraction.md](../../../docs/agents/extraction.md) describes: its implementer stops at open pull requests.

5. Once an **implementer subagent** completes, merge its work to the integration branch with a **merger subagent**, which then clears disk as `docs/agents/parallel-work.md`, "Disk", says.

   Apply the [internal ticket checks](../../../docs/agents/native-tests.md#tickets-and-deliveries) before each handoff. Run the changed regressions alone with `scripts/native --changed-since` from the ticket's base ([Evidence for exact review](../../../docs/agents/native-tests.md#evidence-for-exact-review)), not from a list built by hand. Keep the revision and focused results in the ticket.

   A ticket needs no merger when its checks already cover the tree the merge will produce. Before merging, confirm both: its branch contains the integration tip (`git merge-base --is-ancestor <integration branch> <ticket head>` succeeds), and `git diff <revision the ticket's checks ran on> <ticket head>` prints nothing. Then merge it yourself with `--no-ff`, push and apply the "Disk" checks and recorded cleanup scope. Otherwise the merger subagent merges and checks it.

6. If this changes the **frontier** of available tickets, repeat the ticket setup in step 4 for the new tickets and start their implementers.

7. Before exact review of a workflow change, follow the [workflow walkthrough](../../../docs/agents/issue-tracker.md#workflow-change-walkthroughs). Name the integration revision in the exact review brief and link the affected ticket handoffs with their [required executed native evidence](../../../docs/agents/native-tests.md#evidence-for-exact-review). Standards and spec review cover the integrated changes. Review each later merge and commit as a delta from the last reviewed revision. A ticket may start on a merge whose review is still running.

   When a running repair rewrites code a merged delta calls, a review of that delta would go stale (in #353, per-merge reviews of the preview lists did): hold it until the repair merges or is abandoned, then review both in one pass against the last reviewed revision before more work builds on the repair. A ticket may start on a held merge as on one under review. Send a finding in a running ticket's files or acceptance criteria, or in a running repair's files, to its implementer, so two agents never edit the same code. Fix the other findings in a single fresh **implementer subagent**. Review each repair against the previously reviewed revision before anything builds on it. If a ticket includes the final owner package, leave that part pending during review.

   Check the [live production base](../../../docs/agents/issue-tracker.md#final-base-check) before final checks and again before building an owner package. On the reviewed integration head to main, run the [delivery checks](../../../docs/agents/native-tests.md#tickets-and-deliveries), including the full hardware suite for a native-changing delivery. Before that suite, run the delivery's changed regressions alone with `scripts/native --changed-since` from the integration branch's merge-base with `main`, the same command implementers and mergers use. Its native-changing verdict classifies the delivery.

   In #353 a hand-built list missed a library regression, and the first complete suite then failed on it. Use the [native handoff guidance](../../../docs/agents/seat.md#native-owner-handoff) to schedule any owner package and its rehearsal before the complete shards when a focused run supplies the checkpoint. For an authorized draft, [start hosted CI alongside final native verification](../../../docs/agents/issue-tracker.md#draft-pr-during-final-verification). Finish the required checks and any rehearsal on that same revision before handoff. If rehearsal requires a source change, review the delta and recheck and repackage the revised candidate before handoff.

   The integration branch is the next branch for the last warm target ([Warm targets](../../../docs/agents/parallel-work.md#builds)): move the target to that branch's path before the first delivery check. The complete suite may run on the last ticket's head before its merge when that head contains the integration tip and the cards, renderer and environment stay the same. The record then shows that the merge's tree equals the suite revision's (`git diff --quiet`) and that `scripts/native --inputs` prints the same fingerprint on the delivery head.

8. Report the artifact revision, checks and remaining evidence limits. Source review does not establish execution in a consumer or native usability. If a draft PR exists, replace its draft summary with the final reviewed revision, verified results, evidence limits and outstanding owner decisions before marking it ready for review; otherwise report the integration branch. Resolve tickets only when their recorded acceptance conditions are met, closing them after the merge as `docs/agents/issue-tracker.md`, "Closing issues", describes. Carry existing authorization through without duplicate confirmation, while preserving any outstanding owner acceptance or publication boundary.

9. Apply the recorded cleanup scope to remaining worktrees, merged local branches and the last warm target. Verify retained evidence before pruning superseded native captures (`docs/agents/native-runs.md`, "Keeping native evidence").

## Resuming

A grouped spec already under way has an activation comment, an integration branch and, after a pause, a state record and a resumption note in the spec. Read them and continue from the state record's next step, on the existing integration branch and its worktree. Record the resumption time on the spec, for the ledger (`docs/agents/parallel-work.md`, "Ledgers"). The role table and the owner's rulings stand; ask only for what they lack. Before a pause, update the same issue handoff linked from the draft PR with the pause start and current state: what is done and closed, what remains in order, the branch, worktree and warm target, and what awaits the owner.

## Small follow-up

A **small follow-up** corrects one local behaviour of delivered work, within that work's accepted scope, and all of these hold:

- it touches a few files, with no new dependency, persisted-data or save-format change, shared or sibling change, CI, settings, skill or instruction change;
- reverting its commit undoes it completely;
- no other agent is working on the same files;
- authority, acceptance boundary and publication set stay those of the work it corrects.

For one, skip the subagents of steps 2, 4–6 and 9. Implement it yourself on one branch with focused runs; after the review clears, merge `main` in, then run `scripts/check` and any native check the change reaches on the head to be merged. Call the Skill tool with "code-review", marking the change a small follow-up so one reviewer runs. Fix its findings yourself and have the fixes reviewed as its "Fixes" paragraph describes. Merge it yourself once checks pass and the reviewer leaves no unresolved finding, within the existing publication authority.

For a wording defect found in playtest, reproduce the defect before fixing it. Run the affected native selectors on the head to be merged. Record the focused runs at that revision and any complete native suite at its own revision and suite-input fingerprint.

Escalate to the full steps as soon as a condition fails, the reviewer finds something outside the correction, or the change outgrows its first plan.
