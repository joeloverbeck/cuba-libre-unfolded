# Issue tracker: GitHub

Issues and specs live in `joeloverbeck/cuba-libre-unfolded`. GitHub Issues and PRs own active work; local documents are not a ticket queue.

Use `gh` from this clone. Before creating an issue, verify the target with `gh repo view --json nameWithOwner`. Use `--repo joeloverbeck/cuba-libre-unfolded` when the target could be ambiguous.

To inspect this repository's GitHub source citations in one or more ticket drafts, run `.claude/skills/to-tickets/scripts/check-source-links BODY.md [BODY.md ...]`. It reads full-commit `/blob/` links from local Git, checks the file and any `#L12` or `#L12-L15` range, and prints each unique cited range once per batch. Pass drafts in ticket order. Each numbered draft lists the ranges it cites, including repeats. Compare each excerpt with the claim before publishing.

For GitHub connector discovery, filter by the tool names needed for the current operation before printing schemas. For a ticket, fetch the issue first. Fetch its comments when checking activation or other recorded decisions. When checking whether an issue already covers a change, select its scope section and the latest triage decision first. If either is missing or inconclusive, read the relevant acceptance criteria and discussion before deciding.

If a sandboxed GitHub read or fetch fails at DNS, auth or API connectivity, retry the same lookup through the approved host execution route and reuse host execution for subsequent GitHub reads and fetches in that session. This applies to tracker lookups, sibling fetches for foundation 3, `scripts/check-pr-base`, and the PR reads that precede CI verification.

For authorized issue comments on this repository, start with `gh` through the approved host execution route while the connector lacks issue-comment permission ([#418](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/418#issuecomment-7392582860)). For other authorized writes, use host `gh` when the connector lacks the needed write capability or sandboxed GitHub connectivity has failed. After a connector permission refusal and a successful host `gh` write, use host `gh` for the batch's remaining authorized writes to that repository. Read the affected issue or PR to confirm the batch's intended effects before reporting it complete. If the outcome of an earlier write is unclear, look up its intended effect on the issue or PR. For a create without a returned number, search the repository by the intended title or head branch. Retry only when readback confirms the effect is absent. Leave the write pending if the readback remains inconclusive.

When attaching sub-issues in a batch, read all pages successfully and validate the list before adding a missing child. This Bash example takes a parent issue number and a child’s numeric internal ID. It runs in a new `bash`, because Claude Code's Bash tool ignores `set -e` in its own shell (#555 retro).

```bash
parent_number="$parent_number" child_id="$child_id" bash -euo pipefail <<'EOF'
children="repos/joeloverbeck/cuba-libre-unfolded/issues/$parent_number/sub_issues"
pages=$(gh api --paginate --slurp "$children?per_page=100")
present=$(jq -er --argjson child "$child_id" '
  if type == "array" and length > 0 and
     all(.[]; type == "array" and all(.[]; type == "object" and (.id | type == "number")))
  then if any(.[][]; .id == $child) then "present" else "absent" end
  else error("invalid sub-issue list") end
' <<< "$pages")
if [[ $present == absent ]]; then
  gh api -X POST "$children" -F sub_issue_id="$child_id" --silent
fi
EOF
```

To verify a comment or pull-request body written with `--body-file`, compare the decoded JSON `.body` directly against the file (avoid piping `gh ... --jq .body` into `diff`, which appends a trailing newline and reports a false diff):

```bash
# Comment (using the numeric issuecomment- suffix from its URL):
gh api "repos/joeloverbeck/cuba-libre-unfolded/issues/comments/$comment_id" |
  jq -e --rawfile expected "$body_file" '.body == $expected'

# Pull request body:
gh pr view "$pr" --json body |
  jq -e --rawfile expected "$body_file" '.body == $expected'
```

When `gh` runs unchained outside a sandbox—or in a PTY where `gh ... --json` stdout will be captured and later parsed with `jq`—write the raw JSON response to a file without `--jq` and run `jq` locally ([#607](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/607), [#611](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/611)); redirecting stdout to a file also suppresses PTY spinner bytes:

```bash
gh api "repos/joeloverbeck/cuba-libre-unfolded/issues/comments/$comment_id" > "$tmp_json"
jq -e --rawfile expected "$body_file" '.body == $expected' "$tmp_json"
```

## Operations

- Create: `gh issue create --title "..." --body-file <file>`.
- File a defect found outside the ticket without asking first, and tell the owner in your next report (the owner's decision of 2026-12-26; [#769](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/769) and [#775](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/775) had each waited for an answer):
  - **When:** you have reproduced it in this repository's game or tools, and neither an open issue nor a closed one labelled `wontfix` covers it. A defect that comes back after its issue was closed as fixed gets a new issue that links the old one.
  - **How:** create the issue in this repository, also for a cause in shared code, with `--label bug --label needs-triage`. One issue holds one cause: the steps that show the defect, its cause where you know it, and which cases you opened and which you only read in the code. Filing starts no work: the issue waits for triage.
  - **Instead of an issue:** name a flaw too small for an issue in the pull request. Correct a defect within the ticket when the ticket's own fix reaches it. If that changes what the ticket promises, ask the owner first, as [#769](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/769#issuecomment-8094810727) did.
- Read: `gh issue view <number> --json number,title,body,labels,milestone` (add `comments` only when checking recorded decisions; on multi-comment issues or PTY/host-executed runs, use the file-redirection pattern above to avoid ~10 KB inline truncation). Prefer `--json` over human-formatted `--comments` output.
- List: `gh issue list --state open --json number,title,body,labels`.
- Comment: `gh issue comment <number> --body-file <file>`. To correct one already posted, name it by the number after `issuecomment-` in its URL: `gh api -X PATCH repos/joeloverbeck/cuba-libre-unfolded/issues/comments/<comment-id> -F body=@<file> --silent`. Every session posts from the same account, so `--edit-last` can reach a comment that is not yours.
- Label: `gh issue edit <number> --add-label "..."` or `--remove-label "..."`.
- Sub-issue: `gh api -X POST repos/joeloverbeck/cuba-libre-unfolded/issues/<parent>/sub_issues -F sub_issue_id=<id>`.
- Blocking: `gh api -X POST repos/joeloverbeck/cuba-libre-unfolded/issues/<blocked>/dependencies/blocked_by -F issue_id=<id>`, where `<id>` belongs to the blocker.

  Each `<id>` is an issue's internal id, from `gh api repos/joeloverbeck/cuba-libre-unfolded/issues/<number> --jq .id`, not its number. On 2026-12-09 each response described the parent or the blocked issue, not the issue added. Read the links back with `gh api repos/joeloverbeck/cuba-libre-unfolded/issues/<number>/sub_issues --jq '[.[].number]'` and the same path ending `dependencies/blocked_by`.
- Close: post the explanation first, then `gh issue close <number>`.
- Merge: first run the `code-review` skill against the PR's merge-base. Open it before asking the owner about reviewers, since the same question settles the follow-up pass, its cover and its reserve. Fix each finding, or record in the PR why it stays (a linked ticket or a stated reason). The review must cover the head you merge: review commits pushed after it with `code-review` from the last reviewed commit. Correct a pushed branch with a new commit, so that the reviewed commit stays on it; when an earlier commit message is wrong, the new commit's message says so, or the pull request does if nothing else needs changing.

  After a push, use the pull request's checkout and an execution context where `gh pr view <n>` can read GitHub. Start `scripts/wait-ci <n>` in the background in that context. It follows a returned head SHA or pending check through propagation and requires the checkout's exact head to pass `Rust checks`.
  Hosted `Rust checks` with its cache took 582 s (`tests 329 s`; `scripts/wait-ci` wall 628 s) on PR #619 ([#606](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/606), one cached `ubuntu-24.04` run on 2026-12-15; down from 855 s on PR #617, and the older "about three minutes" comment in `scripts/wait-ci` stays stale so doc-only diffs do not alter native suite inputs), and `scripts/wait-ci` writes nothing to stdout while polling until the check finishes, so an empty task log is normal; set any background notification timeout above 15 minutes rather than polling early.
  The five-minute notice means the check is still absent. Keep the existing watcher running on the same head and use its eventual exit to decide whether CI cleared.

  GitHub deletes the PR's head branch automatically; delete only the local branch.

Write multiline bodies to a file and use `--body-file`. When a skill says to publish to the tracker, create an issue; when it says to fetch a ticket, read the issue.

Prefer native sub-issues and blocking dependencies when supported by the installed CLI and repository. Otherwise use `Part of #<parent>` and `Blocked by: #<number>` lines with a parent task list. Closed blockers alone do not authorize activation; verify their accepted outcomes and the dependent issue's readiness.

GitHub issues and PRs share a number space. Resolve a bare number before acting, using `gh pr view` and then `gh issue view` if it is not a PR.

## Selecting work

Take the next gameplay work from the GitHub milestone that names the current playable milestone, unless the owner selects another priority. Foundation 1 chooses gameplay increments against that milestone, and its GitHub milestone holds the issues it needs: `gh api repos/joeloverbeck/cuba-libre-unfolded/milestones --jq '.[] | {title, description}'`, then `gh issue list --milestone "<title>" --state open --json number,title,labels`. On 2026-12-09 that listing showed seven of ten issues just assigned; `gh issue view <number> --json milestone` reads one issue's milestone directly.

## Checking WORK-3

Count completed non-primary work items since the last owner-inspected primary-path merge (not an unplaytested defect fix) from GitHub rather than a local counter (`GOV-2`). `gh pr list --state merged` returns PRs in PR-number order rather than merge time, so sort by `mergedAt` descending before numbering: run `gh pr list --state merged --limit 40 --json number,title,mergedAt` (raising `--limit` or adding `--search "sort:updated-desc"` if older PRs merged outside the last 40 PR numbers) and pipe into `jq -r 'sort_by(.mergedAt) | reverse | .[] | "\(.number)\t\(.mergedAt)\t\(.title)"' | nl -ba` so out-of-order merges are not undercounted by eye. Inspect the last primary spec's closing comment (start with `gh issue view <N> --json state,comments --jq '{state, last: .comments[-1].body}'`, reading earlier comments only if a later note followed closure) only when the reset is not clear from the titles.

When a recent merged non-primary issue's activation comment already establishes the last owner-playtested reset, count only merged PRs strictly newer than that reset PR's `mergedAt` rather than re-auditing older titles.

## Workflow change walkthroughs

Before freezing a workflow change for exact review, work through each affected path from its normal entry point. Record the commands, their order, where the reviewer finds the retained result under `local/verification/` (such as `local/verification/issue-<N>/`), and what invalidates it in the ticket handoff, then carry that walkthrough into the PR body. Exercise an interrupted or failing path when the change concerns recovery. When the path is a build or test command, run that command itself: a local `scripts/check` on a change outside the [check inputs](parallel-work.md#reusing-local-scriptscheck-passes-check-inputs) reuses a matching recorded pass for the covered phases and builds nothing (#671).

For native runner or launcher changes, start with `scripts/check-native-fixtures`. It exercises fingerprint changes, selector accounting, worker selection, cancellation and false-pass rejection without Cargo, private cards or Vulkan. CI runs the same command through `scripts/check`. Use the real detached launcher for evidence about managed scopes, admission and hardware.

## Final base check

Run `scripts/check-pr-base` from the checkout being verified. It reads the live `origin/main` revision, fetches that exact commit when needed, and checks whether the checkout's HEAD contains it. If it reports a missing base, merge the reported revision, review the resulting delta, and run the final checks on the updated head. Resolve a Git error before relying on the result. When preparing a handoff for sandboxed read-only reviewers, save its output under `local/verification/` (such as `local/verification/issue-<N>/`) so reviewers can verify the base check without network access.

Before merging a change to the README launch command, its implementation, or the required private card set, record the exact candidate revision and the result of the [desktop launch smoke](native-desktop-smoke.md#desktop-launch-smoke) in the PR. This smoke is required alongside the public Rust checks.

### Draft PR during final verification

Use the [native delivery guide](native-tests.md#tickets-and-deliveries) to distinguish internal ticket evidence from the checks on a delivery to main.

With publication authority covering a draft, once exact review, the live base check and the [local repository check](parallel-work.md#detached-local-checks) pass, push the reviewed head to the draft PR. Start the detached CI watcher alongside required native verification. State the pending checks in the draft. Once all required evidence passes on the delivery SHA, update the PR body and mark it ready. If the head changes, review and verify the replacement head before marking it ready.

From the PR checkout, start the watcher with the PR's number. It prints its service, evidence directory and wait command, as [`scripts/detached`](parallel-work.md#detached-local-checks) does for every run. Keep the checkout fixed while the watcher runs. The user service needs an active user systemd manager and GitHub API access through `gh`. The watcher uses the checkout's head and saves its result outside the terminal.

```bash
scripts/detached --ci 320
```

The service sends no completion notice. To be notified when it ends, run the launch output's `Wait` line as [Detached local checks](parallel-work.md#detached-local-checks) describes; it exits with the watcher's status.

After reconnecting to the repository, find the run by PR number and read `start` to identify the revision and launch time.

```bash
pr=320
main=$(dirname -- "$(git rev-parse --path-format=absolute --git-common-dir)")
find "$main/local/verification" -maxdepth 1 -type d -name "ci-$pr.*"
```

With `run` set to that directory, read `run.log` for the result and GitHub link. If it has no result, check `systemctl --user is-active "cuba-${run##*/}.service"` and inspect its user journal if it ended. Before marking the PR ready, use `gh pr view "$pr" --json headRefOid,statusCheckRollup` to match the full launch revision to the current head and the passing Rust check URL to the one in the log.

## Closing issues

For a standalone native delivery, verify the pulled primary `main` before closing its issue. Set `merged` to the verified PR merge SHA, `reviewed` to its exact reviewed head, and `reviewed_inputs` to the full `suite inputs: …` line from the passing native receipt. Run this from the primary checkout after `git pull --ff-only origin main`. It runs in a new `bash`: in Claude Code's Bash tool, a `( set -e … )` block prints the success line after a failed guard (#555 retro).

```bash
merged="$merged" reviewed="$reviewed" reviewed_inputs="$reviewed_inputs" bash -euo pipefail <<'EOF'
  [[ $(git branch --show-current) == main ]]
  status=$(git status --porcelain)
  [[ -z $status ]]
  [[ $(git rev-parse --verify HEAD) == "$merged" ]]
  [[ $(git rev-parse --verify origin/main) == "$merged" ]]
  pulled_tree=$(git rev-parse --verify 'HEAD^{tree}')
  reviewed_tree=$(git rev-parse --verify "${reviewed}^{tree}")
  [[ $pulled_tree == "$reviewed_tree" ]]
  inputs=$(scripts/native --inputs)
  [[ $inputs == "$reviewed_inputs" ]]
  printf 'Pulled main matches the reviewed tree and native inputs.\n'
EOF
```

For a standalone delivery classified not native-changing, run the same block without `reviewed_inputs`, its two `inputs` lines and the final line's "and native inputs": the pulled tree matching the reviewed tree is the check (#666).

If it fails, check the pulled revision, reviewed tree and recorded input line before closing. Use the existing delivery verification rules if the accepted evidence no longer applies.

With `git config core.hooksPath .githooks` enabled, the commit-message hook checks the issue reference on `issue-<number>` branches before the candidate can be committed. Start a message line with `For #N` or `Part of #N`, using the branch's number. After the number, the hook accepts one optional period, then a space, a tab or the line's end, as in `For #N. Responds to review.`; it refuses `For #N,`. Git merge commits can keep Git's generated message. On every branch, the hook refuses a message whose second line is not blank.

Reference issues from commits and PRs with `For #N` or `Part of #N`. Merging never closes an issue: the owner turned off **Auto-close issues with merged linked pull requests** (Settings → General → Issues) on 2026-11-16, and the API does not expose that setting. After the merge, close an issue as **Close** above describes, and only when every one of its acceptance criteria is met and no owner acceptance is still outstanding, such as a requested playtest. Then prune its native captures ([native-runs.md](native-runs.md#native-runs), "Keeping native evidence").

**What the owner played.** Before a closing comment says that the owner accepted a build or which routes they played, check their saves as [PLAYTEST.md](../../.claude/skills/implement/PLAYTEST.md#when-the-owner-answers), "When the owner answers", describes.

Publication authority never stands in for gameplay or visual acceptance; an issue awaiting it stays open. When the owner asks, a ticket whose criteria are met and reviewed on an integration branch closes before that branch's pull request merges, and its closing comment says that `main` gets the code with that pull request ([#197](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/197#issuecomment-7182142721), 2026-11-26).

## Authority

Specs and tickets must cite the applicable constitution rules and foundations, preserve their constraints, and identify the bounded outcome, evidence, acceptance boundary, and stop conditions. Read the root instruction file's applicable mandatory references before work selection, readiness changes, or publication. A label or skill invocation does not expand accepted scope.

**PRs as a request surface: no.**
