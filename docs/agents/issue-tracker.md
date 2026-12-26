# Issue tracker: GitHub

Issues and specs live in `joeloverbeck/cuba-libre-unfolded`. GitHub Issues and pull requests own active work, and local documents are not a ticket queue. When a skill says to publish to the tracker, create an issue; when it says to fetch a ticket, read the issue.

## Operations

- **Read:** `gh issue view <number> --json number,title,body,labels,milestone`, with `comments` when a decision may stand there.
- **List:** `gh issue list --state open --json number,title,labels`.
- **Create, comment:** write the text to a file and use `--body-file`. Every session posts from the owner's account, so correct a comment by its number, not with `--edit-last`: `gh api -X PATCH repos/joeloverbeck/cuba-libre-unfolded/issues/comments/<comment-id> -F body=@<file> --silent`.
- **Label:** `gh issue edit <number> --add-label "..."` ([triage-labels.md](triage-labels.md)).
- **Sub-issue:** `gh api -X POST repos/joeloverbeck/cuba-libre-unfolded/issues/<parent>/sub_issues -F sub_issue_id=<id>`.
- **Blocking:** `gh api -X POST repos/joeloverbeck/cuba-libre-unfolded/issues/<blocked>/dependencies/blocked_by -F issue_id=<id>`. Each `<id>` is the internal one, from `gh api repos/joeloverbeck/cuba-libre-unfolded/issues/<number> --jq .id`.

**A defect found outside the ticket.** File it without asking first, and tell the owner in your next report (the owner's decision of 2026-12-26). File it when you have reproduced it in this repository's game or tools and no open issue, nor a closed one labelled `wontfix`, covers it. Use `--label bug --label needs-triage`, one cause to an issue, and give the steps that show it. Filing starts no work. Name a flaw too small for an issue in the pull request. Correct a defect within the ticket when the ticket's own fix reaches it. If that changes what the ticket promises, ask the owner first.

Issues come from defects, the owner's requests and accepted specs. Do not file one for a snag in the work itself, or for a tool that might have helped.

**Pull requests as a request surface: no.**

## Selecting work

Take the next gameplay work from the GitHub milestone that names the current playable milestone, unless the owner selects another priority: `gh issue list --milestone "<title>" --state open --json number,title,labels`.

For `WORK-3`, count the merges since the last one on the primary path that the owner inspected from GitHub, not from a counter kept here:

```sh
gh pr list --state merged --limit 40 --json number,title,mergedAt |
  jq -r 'sort_by(.mergedAt) | reverse | .[] | "\(.number)\t\(.mergedAt)\t\(.title)"'
```

Closed blockers alone do not activate a ticket, and neither does a label: check their accepted outcomes and the ticket's readiness.

## Merging

1. Review the branch with the `code-review` skill against its merge base. Fix each finding or say in the pull request why it stays. Review commits made after it too.
2. Run `scripts/heavy scripts/check` on the reviewed commit, with `origin/main` merged in. When the change touches the README's launch command, `scripts/play` or the private cards that the game requires, also run `scripts/play --card-source <originals>` with `XDG_DATA_HOME` set to a new folder, and see that the table opens.
3. Open the pull request, wait for `Rust checks` to pass on that commit, and merge. GitHub deletes the remote branch.
4. Pull `main` in the main checkout and clean up ([parallel-work.md](parallel-work.md#checkouts)).

## Closing issues

Merging closes no issue: the owner turned that off on 2026-11-16. Refer to an issue as `For #N` or `Part of #N`. After the merge, post the explanation and then close it, only when every acceptance criterion is met and no owner acceptance, such as a requested playtest, is outstanding. Publication authority never stands in for gameplay or visual acceptance. When the owner asks, a ticket whose criteria are met and reviewed on an integration branch closes before that branch merges, and its closing comment says so ([#197](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/197#issuecomment-7182142721)).

## Authority

Specs and tickets cite the applicable constitution rules and foundations, preserve their constraints, and name the bounded outcome, evidence, acceptance boundary and stop conditions. A label or skill invocation does not expand accepted scope.
