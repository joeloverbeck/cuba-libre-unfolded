# Logic prototype

Answer one explicit question about a state model with a small Rust example that the owner can drive.

## Process

1. State the question, the relevant states and actions, and the observation that would support or reject the proposed model. The program prints the question when it starts.
2. Keep the transitions in a small, pure Rust module that could move into the crate later. Where the model builds on rules the game already has, call the library (`cuba_libre_unfolded`) for them.
3. Write the program as `examples/prototype-<name>.rs`, which Cargo finds without a manifest entry. Print the state and read numbered choices from the terminal. Build it with `scripts/heavy cargo build --locked --example prototype-<name>`, and hand over the path of the built program, `debug/examples/prototype-<name>` in the branch's [Cargo target](../../../docs/agents/parallel-work.md#builds). Under `scripts/heavy cargo run`, the program would hold the shared build lock while the owner uses it. When clicks and visible feedback matter to the question, build it into the native application, as [UI.md](UI.md) says under "Running variants".
4. Keep state in memory, with a visible reset action.
5. After each action, show the current state and what the action changed, in the words of [`GLOSSARY.md`](../../../GLOSSARY.md).
6. Provide free actions and a few guided cases covering the difficult transitions, including invalid actions and interruption where relevant. Say what each case tests and what remains unproven. Before you hand it over, pipe each case's choices into the program and read what it prints.
7. Ask the owner to try it. Record what they observed and decided on the implementation issue. A successful launch does not establish that the model feels right.
8. Preserve the question, evidence and prototype according to the [skill](SKILL.md)'s capture rule. Integrate only the accepted decision within its authorized scope.

Keep the prototype small: only the controls and feedback needed to answer the question.
