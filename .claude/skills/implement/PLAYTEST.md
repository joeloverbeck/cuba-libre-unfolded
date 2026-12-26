# Handing a candidate to the owner for a playtest

Hand it over as soon as it has the playtest row's checks in the [native delivery guide](../../../docs/agents/native-tests.md#tickets-and-deliveries); the complete suite gates the merge. Before asking the owner to play, write the playtest steps and rehearse the packaged launch command as [Native owner handoff](../../../docs/agents/seat.md#native-owner-handoff) says (#552).

Take each step's expected result from the integration test that plays the same position, or from that position played and observed (#563). `cuba-tools replay-save` writes a save at a position the owner should not reach by hand.

An integration test checks the game, not the screen: take text the owner reads from the rehearsal capture. In #555 a report sentence that the test found would not have shown, since an edition opens only for a faction the owner does not play.

## When the owner answers

Before a pull request, closing comment or handoff says that the owner accepted the build or which routes they played, read the decisions in each playtest save with `jq -c .payload.decisions SAVE` and compare them with those the route started from. Write what they show, beside the owner's own words of acceptance. #737's pull request said that both routes were played, and the second route's save held only the Pass it started from. #757's said that the playtest was accepted, and none of its four saves held a new decision.
