---
name: prototype
description: Build a throwaway prototype to answer a design question. Use when the user wants to sanity-check whether a state model or logic feels right, or explore what a UI should look like.
---

# Prototype

A prototype is **throwaway code that answers a question**. The question decides the shape.

## Pick a branch

Identify which question is being answered, using the user's prompt, the surrounding code, or by asking if the user is around:

- **"Does this logic / state model feel right?"** → [LOGIC.md](LOGIC.md). Build a small Rust example that the owner can drive through free actions and guided cases.
- **"What should this look like?"** → [UI.md](UI.md). Compare several radically different designs: studies made in the art editors, or variants of the native application when only the running game can answer.

The two branches produce very different artifacts, so getting this wrong wastes the whole prototype. If the question is genuinely ambiguous and the user isn't reachable, default to whichever branch better matches the surrounding code (the rules engine → logic; a panel, a tag or the board → UI) and state the assumption at the top of the prototype.

## Rules that apply to both

1. **Throwaway from day one, and clearly marked as such.** Build an executable prototype on a `prototype/<name>` branch, and put `prototype` in the name of each file you add for it, so a casual reader can see it is not production code. A design study has its own folder under `art/proposals/` instead.
2. **Trivial to run.** One command starts an executable prototype, and a design study is a picture or clip to open. The languages that [foundation 3](../../../docs/foundation/03-engineering-and-reuse.md) allows hold for temporary code, generated code and examples too.
3. **No persistence by default.** State lives in memory. Persistence is the thing the prototype is _checking_, not something it should depend on. If the question is about saves, use a scratch save with a clear "PROTOTYPE, wipe me" name.
4. **Skip the polish.** No tests, no error handling beyond what makes the prototype _runnable_, no abstractions. The point is to learn something fast.
5. **Surface the state.** After every action (logic) or on every variant switch (UI), print or render the full relevant state so the user can see what changed.
6. **Capture it when done.** Fold any validated decision into the real code, then capture the prototype itself as a **primary source**: an executable prototype is committed to its branch, which stays out of main, and a design study reaches main in a pull request. Leave a context pointer to it on the implementation issue. Capture the answer too (the verdict and the question it settled) in the issue or a commit.
