# UI prototype

Compare distinct answers to one visual or interaction question. Still pictures are enough when looking alone answers it. Motion, the 3D board and interaction need running variants.

## Process

1. Name the decision and the representative content. Use realistic density, long labels, errors and empty states where they affect that decision.
2. Produce three structurally different variants, at most five. Change information hierarchy, grouping or interaction structure; color changes alone do not establish alternatives. Show each one in its place in the selected design, in the same game state.
3. Build them as **still pictures** or **running variants**, below.
4. Look at every variant yourself, and correct what you find, before the owner sees it.
5. Ask the owner to compare them. Expect a mix, such as one variant's header with another's list. Record observations, limitations and the selected direction on the implementation issue.
6. Preserve the prototype and the accepted decision according to the [skill](SKILL.md)'s capture rule. Implement only the authorized result.

Add only what the comparison requires.

## Still pictures

Author them in the editors that [foundation 4](../../../docs/foundation/04-art-and-assets.md) names, layouts in FigCraft and graphics in VectorCraft, after reading [art-tools.md](../../../docs/agents/art-tools.md). Keep the editable sources, one exported picture for each variant and a README in `art/proposals/<name>/`, as [`result-lists`](../../../art/proposals/result-lists/README.md) does. Still pictures do not prove how an interaction behaves.

## Running variants

Build them into the native application, with a launch argument that names the variant, as `--map-review` does on the branch `prototype/268-fixed-piece-scale`. Give one command for each variant, make the shown variant's name visible, and keep the owner's saves and settings out of it. Check each variant through the [development seat](../../../docs/agents/seat.md) and look at its captures.
