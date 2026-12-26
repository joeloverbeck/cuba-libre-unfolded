# Native tests

A native test opens the real table and drives it, mostly as a player would. It needs the private card faces and the graphics card, and it takes seconds where a library test takes milliseconds. So these tests are few, and each guards a fault that somebody saw in the running game.

On 2026-12-26 the owner had the rest removed: [foundation 3, "Native tests"](../foundation/03-engineering-and-reuse.md#native-tests) records the decision.

## Adding one

Add a native test only when both hold:

- The owner or an agent saw the fault in the running game. A new feature, a review's wish for more evidence or a fault that could happen is not enough.
- A library or integration test cannot catch it, because it lies in what is drawn, picked with the pointer or timed by the real window. The rules, the words on a panel, what is offered to whom, and whether a text fits its row are tested without the app: `src/tabletop/discovery.rs` walks the game's positions and checks the fit of their panels.

Open one table, go straight to the fault from a prepared save, assert what was wrong, and name the issue in a comment. Remove the test when the thing it guards goes.

## Running them

```sh
scripts/native              # all of them
scripts/native focus_mark   # those whose name contains this
```

`native_terror_travel_renders_stacked_arrivals_and_returns` needs positions that no play reaches, so it is built only with `--features occupancy-review`, by `scripts/heavy cargo test`, and `scripts/native` leaves it out.

Run the ones that guard what you change, while you work on it. No delivery needs the whole set. `scripts/native` finds the installed cards by itself (`CUBA_TEST_CARDS` names another folder), waits for the graphics card when `poker-unfolded` is using it, and keeps captures under `local/verification/native`.

To see how a change looks, open the table yourself through the [development seat](seat.md) and look at a capture.
