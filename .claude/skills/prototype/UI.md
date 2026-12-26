# UI prototype

Compare distinct answers to one visual or interaction question. A **design study**, made in the art editors, is enough when looking at it answers the question. Interaction, and anything else that only the running game can show, needs **running variants**.

## Process

1. Name the decision and the representative content. Use realistic density, long labels, errors and empty states where they affect that decision.
2. Produce three structurally different variants, at most five. Change information hierarchy, grouping or interaction structure; color changes alone do not establish alternatives. Show each one in its place in the selected design, in the same game state.
3. Build them as design studies or running variants, below.
4. Look at every variant yourself, and correct what you find, before the owner sees it.
5. Ask the owner to compare them. Expect a mix, such as one variant's header with another's list. Record observations, limitations and the selected direction on the implementation issue.
6. Preserve the prototype and the accepted decision according to the [skill](SKILL.md)'s capture rule. Implement only the authorized result.

Add only what the comparison requires.

## Design studies

Read [foundation 4](../../../docs/foundation/04-art-and-assets.md) and [art-tools.md](../../../docs/agents/art-tools.md) first. Author layouts in FigCraft, graphics in VectorCraft and motion in EffectCraft. Judge a 3D token or piece in Blender, on the [preview stage](../../../art/stage/README.md). Keep the editable sources, one exported picture or clip for each variant and a README in `art/proposals/<name>/`, as [`result-lists`](../../../art/proposals/result-lists/README.md) does. A design study does not prove how an interaction behaves.

## Running variants

Build them into the native application, with a launch argument in [`src/bin/cuba-libre.rs`](../../../src/bin/cuba-libre.rs) that names the variant. Give it no Cargo feature of its own. Take 2D layouts and graphics from the art editors, as for a design study. Make the shown variant's name visible, and keep the owner's saves and settings out of it. Check each variant through the [development seat](../../../docs/agents/seat.md) and look at its captures. Commit, and give the owner one command to run from the checkout for each variant: `cargo run --locked --features tabletop --bin cuba-libre --` with that launch argument, `--cards` and a scratch `--save`, and with `CARGO_TARGET_DIR` set to the target that you built into.
