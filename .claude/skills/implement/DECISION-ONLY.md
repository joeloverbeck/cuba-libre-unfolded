# Decision-only (`EVID-4`) tickets

A ticket that produces no commits or pull request, such as a bounded measurement or audit whose deliverable is a comment on the issue ([#607](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/607)).

- **Keep:** the activation batch (`WORK-1`, `WORK-3`, the appetite, that closure stays with the owner, and cleanup of the disposable worktree and branch while the warm target and the evidence in `local/verification/issue-<N>/` stay), foundation 3's `inspect-siblings` check, and `EVID-2` metadata in the issue comment.
- **Skip:** the save-format check, the `/code-review` pass (unless the owner asks for one), the `scripts/check` delivery gate, the pull request and the merge.
- **End:** discard disposable instrumentation and leave the issue open, without filing the tickets that its answer leads to, until the owner picks a branch.
