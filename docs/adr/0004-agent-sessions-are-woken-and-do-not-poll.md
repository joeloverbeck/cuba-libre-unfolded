---
status: accepted
---

# Agent sessions are woken and do not poll

An agent session that plays a faction waits inside one call, which ends when its faction has something to decide; no model runs meanwhile. The decision, why it was taken and what it gives up are the shared library's record, [unfolded-tabletop ADR 0001](https://github.com/joeloverbeck/unfolded-tabletop/blob/cb5c74a184339c39dc555608c92468a1193026b7/docs/adr/0001-agent-sessions-are-woken.md), which covers both games. The owner accepted it with spec [#197](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/197). Here the game starts every session itself, and each waits inside a call of its `wait` or `choose` tool ([unfolded-tabletop ADR 0003](https://github.com/joeloverbeck/unfolded-tabletop/blob/249d46a588aaae098060b6b04814a2cfcbb60361/docs/adr/0003-games-launch-their-agent-clients.md)); its wording is in the [instructions of the launch](../../src/agent_clients/instructions.txt). The human could also start a session, which waited inside a command of its own, until the owner accepted the game's own start in [unfolded-tabletop#307](https://github.com/joeloverbeck/unfolded-tabletop/issues/307).
