# Spec #<SPEC> — brief for every subagent

Template. The orchestrator copies it to `local/handoffs/spec-<SPEC>/brief.md` in the main checkout, fills in every `<…>`, deletes the sections the spec does not need, and gives each subagent that path with its own task. Beside it the orchestrator saves the files "Read first" names: the spec body, each ticket, the activation record, and corrections, exploration notes and the published inspection where there are any. The spec's durable state stays in issue comments.

Main checkout: `<absolute path>` (stays on `main`; edit tracked files and switch branches only in your worktree).

## Read first

1. `CLAUDE.md` in the main checkout, and the rules its "Mandatory reading" routes name for what you are about to do. Constitution revision <revision>.
2. The spec: `local/handoffs/spec-<SPEC>/spec-body.md` (issue #<SPEC>). Your ticket: `ticket-<N>.md` beside it. The owner's decisions at activation: `activation.md`. Corrections to the spec's premises, if it exists: `corrections.md`.
3. `docs/agents/parallel-work.md`: binding for every build, test run and worktree.
4. The foundations, ADRs and agent documents this spec touches: <list>.
5. `local/handoffs/spec-<SPEC>/exploration.md`, if it exists: the explorer's notes on the siblings and a code map. `inspection.md` beside it is the inspection as published. Verify a pointer before relying on it, since merged tickets move code.
6. `done-<N>.md` of each ticket merged before yours.
7. Implementers: step 4 of `.claude/skills/implement-spec/SKILL.md` is your working method, from confirming your base to merging the integration tip before you report.

## Branches and worktrees

- Integration branch: <from the parent activation or resumption record>. Worktree: <local checkout for that branch>. Tickets reach it only by a merge.
- Implementer for ticket N: verify the recorded integration branch's current tip, then from the main checkout run `git worktree add -b ticket/<N>-<slug> local/worktrees/ticket/<N>-<slug> <integration branch>`.
- Commit on your own branch with `For #<N>` in the message, ending with `<attribution line>`. Pushing, pull requests and closing issues are the orchestrator's.
- Build target: <each worktree's own, or the spec's one target as parallel-work.md, "One target for tickets in turn", describes, with the exact `CARGO_TARGET_DIR=…` prefix; for a ticket handed a warm target, its exact branch name>.
- Keep the worktree and target available for the merger's handoff. After that handoff, the cleanup scope in the activation record controls removal under [parallel-work.md, "Disk"](../../../docs/agents/parallel-work.md#builds).

## Private inputs and evidence

- For changes to reports, choice families or faction-view fields, name the applicable [integration selectors](../../../docs/agents/native-tests.md#before-vulkan) in the ticket brief and run them before Vulkan. For new or moved persistent table controls, run the [main-view regression](../../../docs/agents/native-selectors.md#persistent-table-controls) before integration. For changed table text, include the [pre-review captures](../../../docs/agents/seat.md#native-owner-handoff) in the handoff.
- For play beyond the previous build end, separate decision and choice owners, or a changed Event result, name the applicable [native checks](../../../docs/agents/native-selectors.md#card-advances-and-event-decisions) in the ticket brief and run them before integration.
- The ticket that first draws a selected `art/atlas/` design makes the authored layout comparison of [Evidence for exact review](../../../docs/agents/native-tests.md#evidence-for-exact-review) on a settled 3840 × 2160 capture before integration, listing each element of the export the capture lacks or moves.

- Native inputs: <exact read-only `CUBA_TEST_CARDS` directory verified against the [admitted hashes](../../../art/atlas/README.md#private-card-admission), or pending admission>. Use the verified directory with `scripts/heavy scripts/native <filter>` and the [full-suite procedure](../../../docs/agents/native-runs.md#native-runs). While admission is pending, run the input-independent checks.
- Execution contexts: <where a GitHub read, the systemd user bus and the chosen Vulkan renderer were verified, as applicable>. Use the host execution route directly for command families the orchestrator already verified as host-only in this session (such as `.git` writes, `gh`, `scripts/heavy`, `scripts/detached`, and private card access under `~/.local/share/cuba-libre-unfolded/cards`), without re-probing them in the sandbox; keep the relative `cd local/worktrees/<branch>` prefix from `docs/agents/parallel-work.md` ("Checkouts").
- The owner's saves in `~/.local/share/cuba-libre-unfolded/saves/` are read-only: copy one into your run directory and use the copy.
- Evidence goes in a fresh run directory under `local/verification/issue-<N>/<run>/` in the main checkout, except native captures, which `scripts/native` places itself. Existing evidence stays as it is.
- A private sibling (foundation 3 names them) stays private in this public repository: commits, issue comments and done notes give only its revision and disposition (foundation 3, "Before every feature"). `exploration.md` records its inspected source pointers and stays local; `inspection.md` is the published inspection.
- Card faces, the card back and unredacted captures stay out of Git.

## Limits

- Your ticket's acceptance criteria bound the work. <What this spec leaves unchanged: rules, layout, art, siblings, the shared pin.>
- Stop and report with evidence and a recommendation when: <the spec's own stop conditions>; or the ticket and the code disagree in a way that changes what the ticket promises.
- When the work meets a rule that the ticket does not settle, when the build turns out stricter than the rules, or before recording a local policy, work through `docs/agents/rules-doubts.md`, steps 1 to 3. Report what is still a doubt to the orchestrator, who asks the owner.
- Before adding a dependency or a general mechanism (text measurement, layout, input, persistence, or tooling that reads another repository's files, such as Cargo manifests or pins), inspect the siblings for it as foundation 3, "Before every feature", says. A sibling implementation is a stop.
- `OPS-4`'s stops apply (`rule OPS-4`). Note your start time.
- Zero paid calls. You launch no subagents.

## Craft editors and siblings

<Delete unless a ticket draws or changes a sibling. Editors: how this spec's tickets take them in turn, and `docs/agents/art-tools.md`, "File boundaries". Siblings: `docs/agents/extraction.md`.>

## Reporting

- Update each changed behaviour, seat id, layout detail, or rule policy in its single home (`CLAUDE.md`, "Documenting a change") before reporting done. Audit `docs/playing.md`, `docs/agents/saves.md`, `docs/agents/seat.md`, `docs/local-rule-policies.md`, and touched `art/atlas/` docs for claims contradicted by your diff.
- Write your evidence record to `local/handoffs/spec-<SPEC>/done-<N>.md`: what was built, each check with its result and the revision it ran on, evidence paths, consulted rule ids, and what is left for the owner or the next ticket. Before posting, verify every test name cited in `done-<N>.md` with `git grep` and run `scripts/check-glossary local/handoffs/spec-<SPEC>/done-<N>.md`. Post that file as one comment on your own ticket with `gh issue comment <N> --body-file <file>`.
- Send the final message once: when the ticket is done, at an `OPS-4` stop, or at a stop above. While a build, test or native run you started is going, wait for its completion notification. In #526 an implementer reported twice while its native suite ran, and its work resumed only on a further message.
- Final message to the orchestrator, under 250 words: branch and head SHA from `git rev-parse`, each check and its result, which acceptance criteria are met and which are not, discrepancies you resolved between the ticket and the code, and open questions. Report failures as failures.
