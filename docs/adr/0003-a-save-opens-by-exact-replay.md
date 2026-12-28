---
status: accepted
---

# A save opens by exact replay, and a save from another build carries no promise

A save holds the match's seed, every decision in order and the position they produce. A build opens it by replaying those decisions from the opening position through the rules path that play uses, and requires the result to equal the saved position. Until the owner ends it in [foundation 2](../foundation/02-rules-and-verification.md#engine-authority), a save written by a build of another commit is a disposable save: nothing is written or kept to make it open. The owner decided this on 2026-11-23. Specs #58, #117, #127 and #137 had each spent work keeping disposable saves opening, and the result was three stacked ways of admitting a save: inferring reachability from piece counts, peeling one step off and re-applying it, and replaying a stored start position. Arkham Unfolded already admits its saves by exact replay.

## Considered Options

- **Keep opening disposable saves,** as before: every spec designs what its save records and how a disposable save is read, and the rules state keeps fields, variants and encodings that only disposable saves use.
- **A trusted snapshot:** the position alone, checked for shape. It is a smaller change, but it admits positions the rules cannot reach, so the admission check either grows with every rule or is dropped.
- **A replay helper in `unfolded-tabletop`:** the shared save record already supplies the place the check runs and the refusal. What remains is each game calling its own rules in a loop, about eight lines in Arkham, and Netrunner saves a checked snapshot with no decision list, so it would not use the helper.

## Consequences

- **A save's identity is its format and the accepted rules source.** Art is not in it, because launch admits art before any save opens. Art work may change any manifest without affecting saves. The manifests themselves stay split as they are.
- **Nothing reads another format.** The format number changes when the save's shape changes, and adopting this model changes it to 2. The rules state carries no default, alias or variant for a disposable save.
- **Replay starts from one opening position,** the one a new save starts at. (Ended by [#787](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/787): see the amendment below.) A position that only a disposable save could start from is no longer a starting state.
- **The match revision is the number of decisions.** Menu steps are decisions and are kept as they are. Compaction of the decision list goes, and so does the reservation of room for an exit. The size limit sits far above a full game, at about 4 MiB, and a save at the limit is refused plainly.
- **A rules fix may or may not leave a disposable save opening.** It opens when replay still reproduces its position and is refused otherwise. Neither outcome is promised.
- **Same-build guarantees stay:** a decision is saved before it is published, the previous valid record is kept, recovery writes only to an unused path, a stale writer is refused, and a restart never rerolls.
- **Write cost grows with the match.** The shared record runs the check on the candidate before each write, and can run it on the kept previous record too, as well as on load. This is a known risk for the full game, and this decision does not address it. (Revised by [#837](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/837): see the 2026-12-28 amendment below.)
- **Reaching a position on a new build means replaying it** through the development seat, since a disposable save may not open.

## Amendment of 2026-12-26: a save records where it starts

The owner decided that a save may record its own starting position, and that the game will start from the printed standard set-up with a shuffled deck instead of one prepared position. Replay then starts from the recorded position, and the consequence above, "Replay starts from one opening position", ended when [#787](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/787) built this. Everything else stands: the save still opens only by replaying its decisions and requiring an equal result, and nothing reads another format.

This lets tests, the development seat and an owner playtest start from a rare position. A recorded start describes the table as a card opens, never inside an Operation, and it is checked against the rules, such as those on inventory, stacking and Cash, before replay begins ([how](../agents/saves.md#admission-and-refusal)). The trusted snapshot rejected above stays rejected.

## Amendment of 2026-12-28: a live session checks only the new step on writes

Replaying the whole decision list on every candidate write and every `.previous` rotation made late-game choices take about 0.65 s per choice after 1,737 decisions on debug binaries at 3840×2160 ([#837](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/837)). Under #837's owner-accepted brief, exact-replay admission on open and recovery, the save format, and every same-build guarantee stand unchanged, while a live session avoids replaying historical decisions on ordinary writes:

- **Candidate checks.** A decision write requires the same recorded start, admitted decision prefix, proclamations and read markers plus exactly the newly accepted action, applies just that action from the last admitted position through the rules, and requires full position equality before writing. Proclamation, read-state and unchanged writes require the same recorded start, decisions and position and validate proclamations and read markers without replaying decisions.
- **Rotation and unfamiliar disk records.** On a post-candidate disk check (`.previous` before rotation, or a changed main file), the session skips full replay only when the entire decoded payload matches the previous record established by a prior successful replacement in the same session. Failed writes confer no new trust, and unchanged saves preserve `.previous` without rotating. Opening, recovery, an unseen `.previous` on the first mutating write after reopening, a tampered `.previous` and any unfamiliar changed main file still run full exact replay; a changed main file matching the established previous record still fails the baseline check and is refused as stale.
- **Remaining growth with match length.** Full exact replay still runs on open, recovery and the first mutating write after reopening when an unseen `.previous` is present, and action-report reconstruction runs on open and recovery; JSON serialization, envelope encoding and SHA-256 checksumming still scale linearly with the saved decision list on each write.
