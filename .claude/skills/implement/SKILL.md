---
name: implement
description: "Implement a piece of work based on a spec or set of tickets."
disable-model-invocation: true
---

Implement the work described by the user in the spec or tickets.

If the user passes a ticket reference, fetch it from the issue tracker and state its title before starting. If the reference is ambiguous, ask. Before the work starts, and for every ticket, ask in one batch, with your recommendations: which model and effort the reviewers run on, and each activation term the ticket leaves open (the appetite, a `WORK-3` continuation, who merges and who closes the issue). Before the activation comment, read `docs/foundation/03-engineering-and-reuse.md`, record the siblings' inspected revisions, locations and dispositions as it says, and read each other document `CLAUDE.md` pairs with the ticket's area; the comment names each document read. Work starts once the appetite and any `WORK-3` continuation are answered (`OPS-1`, `WORK-3`). The activation comment quotes the owner's answers; a merge or closure the owner did not answer reads "not given", and stays the owner's.

If ticket inspection points to a save format change, include it in that batch. Name the format the candidate would refuse under [ADR 0003](../../../docs/adr/0003-a-save-opens-by-exact-replay.md) and explain how the existing save and its `.previous` file would be preserved. Quote the owner's decision in the activation comment. If the need emerges during implementation, raise it when the consequences are known.

Offer the owner a separate, optional choice in that batch for one follow-up review of in-scope fixes by the same named reviewers at their original models and efforts. Recommend reviewer models from the remaining usage that [implement-spec](../implement-spec/SKILL.md) says to bring: the Codex meter and Claude's weekly usage, which `scripts/usage` prints. List each reviewer's job, model and effort for that pass and quote the owner's explicit selection in the activation comment. Before starting the follow-up batch, check that the names, settings and scope match the selection and that the pass is still unused. An additional pass or a change to those terms requires a fresh choice. Astra always uses its separate batch confirmation.

Record the delivery destination in the activation comment. For grouped delivery, read the integration branch from the parent issue's activation or resumption record and confirm its current tip before creating the ticket worktree. For an authorized standalone delivery, name `main`. If its parent spec plans a grouped delivery, name in the batch the sibling tickets that assume that delivery, and record on the parent which of them a standalone delivery leaves without one. In #307 every child shipped standalone, so #316 found no integration branch to verify. For work authorized only for local handoff, record that handoff and who decides the delivery destination.

For a native ticket, choose the [worktree's Cargo target](../../../docs/agents/parallel-work.md#builds) before its first heavy command and prepare the warm target if one is available. Record the target and the verified `CUBA_TEST_CARDS` directory in the private activation handoff. If card admission is pending, record the missing input and continue input-independent checks while resolving it. Use the [native launcher preparation](../../../docs/agents/parallel-work.md#detached-native-shards) if the installed set is incomplete.

Call the Skill tool with "tdd" where possible, at pre-agreed seams.

Before exact review of a workflow change, follow the [workflow walkthrough](../../../docs/agents/issue-tracker.md#workflow-change-walkthroughs).

Run typechecking and single test files regularly. As soon as a shared signature changes, typecheck all targets that use it with the affected features enabled. For a signature used by the tabletop, run `scripts/heavy cargo check --locked --all-targets --features tabletop`.

Run the [affected integration selectors before Vulkan](../../../docs/agents/native-tests.md#before-vulkan), then gather focused native evidence when the change reaches native behavior. When extending play past the previous build end, include the [seat-state regression](../../../docs/agents/native-tests.md#card-advances-and-event-decisions) in the focused checks. Once the focused checks pass, commit your work to the current branch. Work is ready for exact review when the ticket handoff names the candidate revision and links the [required executed evidence](../../../docs/agents/native-tests.md#evidence-for-exact-review). The exact review brief carries the revision and handoff together. Mark a [qualifying small follow-up](../implement-spec/SKILL.md#small-follow-up) in the handoff for single-reviewer treatment.

Refresh the existing handoff's opening when requesting review, starting a follow-up pass, and closing out. Record the current candidate or delivery revision, the revision the checks ran on, the native fingerprint when applicable, and the follow-up pass status. Keep earlier review and run records under their own revisions.

After review clears, use the [native delivery guide](../../../docs/agents/native-tests.md#tickets-and-deliveries) to classify the handoff. For a child going to a spec's integration branch, record its focused results in the ticket handoff. For a standalone delivery, [check the live base](../../../docs/agents/issue-tracker.md#final-base-check), merge it in if needed, and run `scripts/heavy scripts/check` and the required complete native suite on the reviewed delivery head. Reuse earlier full evidence only under the native suite reuse conditions. Use focused native checks when the delta from a candidate with complete native evidence is a [small follow-up limited to wording](../implement-spec/SKILL.md#small-follow-up) and the cards, renderer and environment match. A commit made after review, a merge that changes reviewed files or a fix for a failed suite is reviewed as code-review's "Fixes" describes.

If publication authority covers a draft, [start hosted CI alongside final native verification](../../../docs/agents/issue-tracker.md#draft-pr-during-final-verification).
