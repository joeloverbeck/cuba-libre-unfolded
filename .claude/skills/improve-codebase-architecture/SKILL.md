---
name: improve-codebase-architecture
description: Scan a codebase for deepening opportunities, present a visual HTML report, then investigate or discuss the selected candidate.
disable-model-invocation: true
---

# Improve Codebase Architecture

Surface architectural friction and propose **deepening opportunities**: refactors that turn shallow modules into deep ones. The aim is testability and AI-navigability.

This command is _informed_ by the project's domain model and built on a shared design vocabulary:

- Call the Skill tool with "codebase-design" for the architecture vocabulary (**module**, **interface**, **depth**, **seam**, **adapter**, **leverage**, **locality**) and its principles (the deletion test, "the interface is the test surface", "one adapter = hypothetical seam, two = real"). Use these terms exactly in every suggestion, and don't drift into "component," "service," "API," or "boundary."
- The domain language in `GLOSSARY.md` gives names to good seams; ADRs in `docs/adr/` record decisions this command should not re-litigate.

## Process

### 1. Explore

**Scope before you scan: YAGNI.** Deepening a module pays off by making future changes to it easier, so put extra weight on the parts of the codebase that have recently changed. Decide *where* to look before you look:

- If the user named a direction (a module, a subsystem, a pain point), take it, and skip the inference below.
- Otherwise, walk back a good stretch of the commit history (`git log --oneline`) to find the codebase's hot spots, the files and areas that keep coming up, and let those paths pull your attention first. If the changes are scattered with no clear hot spot, widen the net.

Read the project's domain glossary (`GLOSSARY.md`) and any ADRs in the area you're touching first.

Before ranking duplicated arithmetic, search by its inputs and operations as well as its function names. Trace matches to their consumers, including previews and player-facing explanations.

When a candidate claims that player guidance is misleading, read the originating requirement and the complete entry the player receives. Compare it with the choices the rules offer that player in one reachable position. For a table display, use an existing played route with [`cuba-tools replay-save`](../../../docs/agents/seat.md#native-owner-handoff), then [open that save in the development seat](../../../docs/agents/seat.md#launch-and-connect) and compare the drawn entry with the offered choices. Base the recommendation on the discrepancy you observe. If you cannot reach the position, report the claim as unverified.

When a candidate says what a player can do, check it on the table as well as in the rules, in one position for each Operation it names. Read a `settle` reply without `--brief`: the rules offer the entries of `.observation.choices` that are `supported` and have the player's faction as `owner`, and the table draws `.table.controls`. A choice can be drawn under another name, such as `option:…`, or behind a `space:…` ([Components](../../../docs/agents/seat.md#components)), so look for the control that leads to it before you call it missing. In #757 the rules let the asker withdraw a request during Garrison and four other Operations where the table drew no control, and the report had read only the rules.

While one faction waits for another to answer, the answering faction's window hides the waiting faction's controls. To see them, launch with your own `--player-socket` and activate `seat:<faction>:hand-over` for the answering faction. No session needs to join ([Hosting a faction's session](../../../docs/agents/seat.md#hosting-a-factions-session)).

Before using a duplication scan to estimate prevalence, pick a known duplicated pair in production code. Verify that the scan includes both sites and detects the pair. Inspect the files and regions its filters excluded. If coverage is uncertain, report the verified examples and withhold the estimate.

Then spawn a sub-agent with a fresh context window to walk the codebase. Don't follow rigid heuristics; explore organically and note where you experience friction:

- Where does understanding one concept require bouncing between many small modules?
- Where are modules **shallow**, with an interface nearly as complex as the implementation?
- Where have pure functions been extracted just for testability, but the real bugs hide in how they're called (no **locality**)?
- Where do tightly-coupled modules leak across their seams?
- Which parts of the codebase are untested, or hard to test through their current interface?

Apply the [deletion test](../codebase-design/SKILL.md#principles) to the module under discussion. In the report, name the module you are imagining removing and answer “Which rule would which callers have to implement again?”

### 2. Present candidates as an HTML report

**Play the doubts before you rank.** A doubt is a fault you read in code and have not played. Play each one that could stop a match, such as a faction left with no choice. Report a confirmed one as a fault of its own, before the candidates: its fix may need no refactor. Where your route does not show it, name the route and report the doubt as unverified. The report behind #757 left such a doubt in its closing list, and one route then showed a dead end.

Write a self-contained HTML file to the OS temp directory so nothing lands in the repo. Resolve the temp dir from `$TMPDIR`, falling back to `/tmp` (or `%TEMP%` on Windows), and write to `<tmpdir>/architecture-review-<timestamp>.html` so each run gets a fresh file. Open it for the user (`xdg-open <path>` on Linux, `open <path>` on macOS, `start <path>` on Windows) and tell them the absolute path. On Linux inside a terminal sandbox without desktop access, `xdg-open` can exit `0` without opening a window, so run `xdg-open` on the host when sandboxed.

The report uses **Tailwind via CDN** for layout and styling, and **Mermaid via CDN** for diagrams where a graph/flow/sequence reliably communicates the structure. Mix Mermaid with hand-crafted CSS/SVG visuals: use Mermaid when relationships are graph-shaped (call graphs, dependencies, sequences), and hand-built divs/SVG when you want something more editorial (mass diagrams, cross-sections, collapse animations). Each candidate gets a **before/after visualisation**. Be visual.

For each candidate, render a card with:

- **Files**: which files/modules are involved
- **Problem**: why the current architecture is causing friction
- **Solution**: plain English description of what would change
- **Benefits**: explained in terms of locality and leverage, and how tests would improve
- **Before / After diagram**: side-by-side, custom-drawn, illustrating the shallowness and the deepening
- **Recommendation strength**: one of `Strong`, `Worth exploring`, `Speculative`, rendered as a badge

End the report with a **Top recommendation** section: which candidate you'd tackle first and why.

**Use GLOSSARY.md vocabulary for the domain, and the `/codebase-design` vocabulary for the architecture.** If `GLOSSARY.md` defines "Order," talk about "the Order intake module," not "the FooBarHandler," and not "the Order service."

**ADR conflicts**: if a candidate contradicts an existing ADR, only surface it when the friction is real enough to warrant revisiting the ADR. Mark it clearly in the card (e.g. a warning callout: _"contradicts ADR-0007, but worth reopening because…"_). Don't list every theoretical refactor an ADR forbids.

See [HTML-REPORT.md](HTML-REPORT.md) for the full HTML scaffold, diagram patterns, and styling guidance.

Do NOT propose interfaces yet. After the file is written, ask the user: "Which of these would you like to explore?"

### 3. Follow up on a candidate

**Delegated investigation.** For “explore this and file a ticket if warranted,” trace the current callers, identify the shared behaviour and what each caller must preserve, and run the smallest relevant checks. Search the tracker for existing work. Link an issue that already covers the change, file a focused ticket if the evidence warrants new work, or explain why the candidate falls short. When filing or editing a ticket, follow [issue-tracker.md](../../../docs/agents/issue-tracker.md) and [triage-labels.md](../../../docs/agents/triage-labels.md), and validate the draft with `.claude/skills/to-tickets/scripts/check-source-links <draft-file>` and `scripts/check-glossary <draft-file>`.

If the issue includes a replay command, run the final command block with the setup stated in the draft and a fresh output path. Confirm it reaches the named position before publishing. Ask the user only if a remaining design decision needs their judgment.

**Design discussion.** When the user picks a candidate to work through together, trace its constraints and dependencies. Discuss where the seam belongs, what the module should own and which tests should survive. Start with the decisions that affect later choices.

Side effects happen inline as decisions crystallize; call the Skill tool with "domain-modeling" to keep the domain model current as you go:

- **Naming a deepened module after a concept not in `GLOSSARY.md`?** Add the term to `GLOSSARY.md`. Create the file lazily if it doesn't exist.
- **Sharpening a fuzzy term during the conversation?** Update `GLOSSARY.md` right there.
- **User rejects the candidate with a load-bearing reason?** Offer an ADR, framed as: _"Want me to record this as an ADR so future architecture reviews don't re-suggest it?"_ Only offer when the reason would actually be needed by a future explorer to avoid re-suggesting the same thing; skip ephemeral reasons ("not worth it right now") and self-evident ones.
- **Want to explore alternative interfaces for the deepened module?** Call the Skill tool with "codebase-design" and use its design-it-twice parallel sub-agent pattern.
