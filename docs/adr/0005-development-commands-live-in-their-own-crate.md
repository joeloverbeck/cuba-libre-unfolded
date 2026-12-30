---
status: accepted
---

# Development commands live in their own crate

Commands for the work on this repository, such as its checks, belong to `cuba-dev`, a package of its own in `tools/` and a member of the Cargo workspace. `cuba-tools` keeps the commands that players, play setup and the development seat use, and one older check, `layout-record`. The owner chose this layout when activating [#575](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/575#issuecomment-7622808220).

## Why

The first reason was the verdict on whether a change touched the native suite, which counted every module of `cuba-tools` as game code. It went with that suite. What still holds:

A development command inside the game's package is compiled, linked and tested with the game, and reads as a change to the game. In a crate of its own it is neither, and it can take dependencies that the game does not need. The sibling repositories keep their tools apart in the same way.

## Consequences

- `cuba-dev` holds the two checks shared through `unfolded-tabletop`: `shared-pins` and `bevy-version`. `scripts/check` runs both.
- Its second program, `next-picture`, hands the owner requests for Gemini pictures ([art tools](../agents/art-tools.md#ordering-pictures-from-gemini)).
- Cargo commands run from the checkout root build only the game package unless they name `-p cuba-dev` or `--workspace`.
- The commands written to manage the complete native suite, such as `native-changes`, went with it on 2026-12-26 ([foundation 3](../foundation/03-engineering-and-reuse.md#native-tests)).
