# Saves

How the app writes, admits and recovers a save. The [README](../../README.md#saves-and-recovery) covers ordinary save use. [ADR 0003](../adr/0003-a-save-opens-by-exact-replay.md) records why the save works this way.

## The record

- **Shared record.** Saves use the shared save record of `unfolded-record-replacement`, which owns the envelope, its checksum, the sidecar lock, replacement, the previous record and recovery. `src/save.rs` adapts it: what a save holds, its identity, its admission, the size limit and the wording of refusals.
- **Payload.** A save holds the seed the match opened with, every decision in order and the position they produce. A decision is recorded as its choice's action without the match revision: `terror:santiago` for the choice `3:terror:santiago`. The save session keeps the decision list beside the position; the rules state carries no history of its own. The match revision equals the number of decisions, menu steps included.
- **Proclamations.** The payload keeps public proclamations in publication order, with card, author and verbatim text. The document itself establishes the faction's spent allowance for that card. The payload also records which documents the human has acknowledged or authored. The first acknowledgement replaces the save. Rereading keeps both records as they were. A human publication commits its document, spent allowance and read marker together. These writes leave the checked decision revision at its current value.
- **Identity.** A save's identity combines the current `FORMAT` in [save.rs](../../src/save.rs) with the accepted rules source (`assets::SOURCE`). This build accepts exactly that identity. [Launch admission](../../art/atlas/README.md#launch-admission) checks every manifest, the card faces and the card back before any save opens. Art changes leave the save identity intact.
- **Cash.** Each space of the position lists the pieces there holding Cash (`cash`): each holder's faction, kind and face and the Cash it holds (R 4.5.2). Holders of one group are told apart by their order. Format 18 added the list (#345); a space with no holder records it empty.
- **Construct with Profit.** Format 18 also records Profit's state in an open Construct on card 20: unused, Profit mode's selection on its side, or the committed selection (#346, #347). Formats 18 to 29 kept Syndicate's completed action on cards 18 and 20 in `syndicate_completion`, which format 30's `sequence` record replaces.
- **The Twelve.** On card 20 the position holds the shaded Event once 26July selects it: open, then its committed return with the space and each faction/face group returned. With no Guerrilla on the map the return has no space (`"space": null`) and no group (R 5.1.3).
- **Paid Rally executing faction.** Format 26 stores the executing faction on `PaidRally` (`faction`), set when the rules accept its opening choice and reconstructed by exact replay (#464).
- **Sequence of Play record.** Format 30 replaces `opening_eligibility`, `card_17_actions`, `government_pass_from`, `directorio_pass_from` and `syndicate_completion` with one `sequence` object (#507). Exact replay reconstructs it from the played decisions.
  - `opening`: four booleans in faction-index order, the Eligibility the current card opened with. Card 17 opens with all four `true`; every card advance stores the preceding card's R 2.3.7 adjustment.
  - `actions`: each completed faction action on the current card, in the order played, with its faction and kind. A kind is `Pass` with the committed `from` and `to` balances, `OperationOnly` or `LimitedOperation` naming the Operation, `OperationWithSpecialActivity` naming the Operation and any accompanying Special Activity, or `Event` with the side of a Dual-use Event (`null` for a single-text Event). Advancing the card empties it.
- **Assault's committed side effect.** Format 31 adds `side_effect_committed` to an open or finished Assault: whether a removal has committed an effect. Before #531 a nonzero Resource transfer in an Assault that is not Limited also set it. It ends a Limited Assault's Back on card 17 (#524), and with a paid space it gives the observation's `effected`. Exact replay reconstructs it.
- **No held authorizations.** Format 32 drops `authorizations` from an open Construct: an authorized amount moves at once, and a transfer commits no Limited Operation (#530). A save of format 31 or earlier, with or without a held authorization pending, is refused as a save another build wrote (below); it is not converted, since replaying its decisions under the new rule would reach a different position. Start a new match under an unused save name.
- **Transfers commit no Operation.** #531 keeps format 32: the payload's shape is unchanged. A transfer no longer sets the Terror's `effect`, a paid Rally's `committed_side_effect`, an Assault's `side_effect_committed` or a Construct's. A format-32 save whose position holds one of those flags set only by a transfer no longer replays to its position, so it is refused as a save another build wrote (below); every other format-32 save opened by exact replay in that build.
- **Attack.** Format 34 records the executing faction while selecting an Attack space and the chosen space once paid. This updates format 33's Santiago-only Attack. The resolved stage carries the committed face (null for Ambush), roll revision, strength and remaining removals. Replay commits each result once. Finishing records the Operation and any Ambush in the Sequence of Play. A format-33 save and its previous file are preserved on refusal.
- **Infiltrate and March.** Format 36 records Infiltrate's open or spent state, its still-open Rally or March, and March's resolved groups and surviving Guerrillas that already moved (#547). Replay restores a pending target or owed Operation space, and remembers each already-paid destination and move before recomputing the next choices. Format-35 saves and their `.previous` files remain byte for byte intact when this build refuses them. Start a new match under an unused name.
- **Subvert.** Format 37 records Directorio's Subvert in its open Rally or March on card 17: `subvert` is `"Selecting"` while the Province is being chosen, `"Used"` once committed, and `null` otherwise (#548). Replay restores a pending choice or a Rally space or March destination still owed. Finishing the Operation records it with Subvert in the Sequence of Play and clears the field. Format-36 saves and their `.previous` files remain byte for byte intact when this build refuses them.
- **Event executor.** Format 29 stores card 17's executing Event faction in `event_executor` (`null` until a faction opens *Alberto Bayo*'s shaded or unshaded Event), reconstructed by exact replay (#503).
- **Rule fixtures.** In test builds only, `Session::prepare_rule_fixture` edits a played position in memory for a rule case the played routes do not set up, such as a space with more than four Guerrilla groups, which play does not reach in this build. Its later decisions are checked but never written, so no save holds a fixture.
  Unit tests in `src/` reach played positions by applying test-only action lists to a seeded opening, as a save's payload replays: `HAVANA_TIE_ACTIONS` (`game::the_twelve`, card 17 to card 20's 1st Eligible) and `game::CAMAGUEY_RALLY_ACTIONS` (to Directorio's paid Rally on card 19, just opened). The two share their first 14 actions, into card 19's Manifesto. `game::the_twelve::fixture` holds the prepared variants. Choosing Directorio as the free Rally's beneficiary on card 17 completes the unshaded Event at once, since Directorio Rallies in no space (a 1st-Eligible executor then hands off to 2nd Eligible; a 2nd/last-Eligible executor ends the card at once); 26July's free Rally stays open.
- **Size limit.** About 4 MiB, far above a full game. A save over it is refused plainly and nothing is written.
- **Replacement.** A write takes a sidecar lock and syncs its staged files before replacing the record and keeping the prior valid record as `.previous`. It does not promise directory fsync, atomic multi-file replacement or power-loss recovery.
- **Timing.** Every decision is saved, with its place in the decision list, before the changed position is published in memory.
- **Randomness.** A new save draws its seed once from the OS's entropy. Because the position holds the consumed random state and the actual results, a restart never rerolls. Kidnap's roll is never applied to a copy: its preview (`Preview.kidnap`) shows only the stakes.
- **A seeded save.** `Session::create_seeded(path, seed)` creates a new save whose match opens with `seed` at 26July's action choice, for tests and verification runs that need a known die roll ([native regressions](native-tests.md)). It refuses a path already in use: one where a file or recovery history exists. The app's launch never calls it, has no seed option and always draws OS entropy.

## Admission and refusal

Opening a save builds the opening position, 26July's action choice, from the seed and submits each recorded decision at the then-current match revision as the owner of the offered choice. The save opens only when every decision is accepted and the result equals the saved position. Admission also checks that proclamations fit the limit and belong to reached cards in card order, with at most one per faction per card, and that each read marker names an existing proclamation. The shared record checks each candidate before it is written and the existing `.previous` before it is rotated.

These are refused, leaving the save and its `.previous` byte for byte as they were:

- **A save another build wrote:** another format or rules source, or decisions that do not replay to the saved position, including a decision the rules do not offer at that point, or an intact record whose payload does not decode in this build's shape, such as a position that lacks a field or has an unknown one. The refusal says that another build wrote the save, that every file was left unchanged, and that a match can be started under an unused save name. A save from another commit is disposable ([foundation 2](../foundation/02-rules-and-verification.md#engine-authority)): it opens when replay still reproduces its position, and nothing is kept to make it open.
- a failed checksum, as a checksum mismatch;
- a record over the size limit;
- a malformed record: bytes that are not JSON, or an envelope with a missing or unknown field;
- a save changed by another session since this one read it, until it reloads;
- a missing main record that has recovery history, which is never taken as a fresh start;
- a failed replacement, which publishes nothing.

A decision whose candidate fails the check before it is written keeps that check's own words: it is a defect in this build, not another build's save. A kept `.previous` that fails it refuses every write in that save with the words for a save another build wrote, although the save itself opened. A write gets the same words, not "changed in another session", when another session has replaced the save with one another build wrote; a replacement that is damaged keeps the words for a malformed save or a failed checksum.

## Recovery

`--recover-from` copies a save's `.previous` into an unused destination, once it passes the same exact-replay admission. The source and its `.previous` stay untouched, and a destination already in use is refused.

From the checkout root, use your [prepared card directory](../../README.md#build-and-launch) and an unused destination:

```sh
cargo run --locked --features tabletop --bin cuba-libre -- \
  --cards "${XDG_DATA_HOME:-$HOME/.local/share}/cuba-libre-unfolded/cards" \
  --save "/path/to/recovered.json" --recover-from "/path/to/task.json"
```

Inspect the recovered state before choosing it as your continuing save.
