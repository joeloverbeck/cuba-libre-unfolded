# Launder in Syndicate's March (and across Operations)

Three initial alternatives (A, B, C) and three merges (D, E, F) for [#807](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/807) (*Launder as an insurgent*).

## Measured problem

Syndicate's ordinary March is the only Operation that puts all four on screen at once: a **DONE** list (already-moved groups), a **PLANNED** list (groups still planned), **three Special Activity rows** (`Profit`, `Muscle`, `Bribe`), and **both** `Finish March` and `Move before Special Activity` (plus `Resource transfer` and `Manage own pieces`).

Measured on `main` (`30d25ff1`, after #844, #802 and #806) in the tightest case — 2 groups moved (3 DONE lines), 4 groups planned, all three Special Activities unused, and 4 Cash holders in the two long-named Economic Centers:

- **Today (7 option rows):** `DONE` and `PLANNED` share **5.02 lines** with an agent deciding and **5.31 lines** with a person deciding (`pages::tests::a_march_partly_moved_beside_cash_divides_the_room_between_its_lists`).
- **Adding Launder as an 8th standard row** (`97.2` frame units = `1.98` lines): shared room drops to **3.04 lines** (agent) and **3.33 lines** (person). Two paged lists require at least **4 lines** (1 item + 1 page line each), so the panel overflows the seat-cards band (`1123.6` ref px), reaching **1141 px** (agent) and **1136 px** (person).
- **Government's Garrison and Sweep** (already built in #806) have the same three Special Activities + Launder structure; they fit because they have no separate `Move before Special Activity` row alongside `Finish`, but before moving they are squeezed down to **3 planned groups/page** beside the tallest Cash lines.

## Merges D, E, and F (after owner feedback)

The owner's comments of 2027-01-01 on A, B and C:

- **Consistency across Operations:** there is no rules reason for Syndicate's March to have a different UI for Special Activities than Syndicate's Rally/Construct or Government's Operations — the panel grammar should be consistent across Operations.
- **Against A's lumping:** A's half-width plates save space, but bunching every option together in one flat stack makes distinct things (Operation steps, Special Activities, Launder, and table/piece management) feel like a lump of the same thing.
- **Drop B:** `DONE · 2` reads as static text rather than an interactive tab, and `DONE` and `PLANNED` should both stay visible at a glance (with existing pagination when huge).
- **For C's mental gate:** going through a `Special Activity` button makes the big strategic distinction (Operation Only vs Operation + Special Activity, which opens the Event to the 2nd Eligible) explicit in the UI.

All three merges below **keep both `DONE` and `PLANNED` visible at once**, **visually separate the three kinds of action** (Operation steps, Special Activity / Launder, and Table actions), and **apply consistently across Syndicate's and Government's Operations** (column 4 on each sheet shows Government's Sweep in the same layout).

| Merge | Sheet (`3840×2160`) | 1 · Ordinary March | 2 · March partly moved (person) | 3 · March partly moved (agent) | 4 · Gov Sweep before move (person) | Clicks to SA / Launder |
|---|---|---:|---:|---:|---:|---|
| Standard 8th row | — | 940 | **1136 (overflow)** | **1141 (overflow)** | 1114 (3/page in #806) | 1 / 1 |
| **D · Sectioned rows with SA gate** | [d-sectioned-sa-gate.png](d-sectioned-sa-gate.png) | 940 | 1112 (5.8 lines) | 1117 (5.5 lines) | 1107 (5/page) | 2 (gate) / 1 |
| **E · Either/or SA & Launder cards** | [e-either-or-cards.png](e-either-or-cards.png) | 940 | **1113 (6.7 lines, 2+2/page)** | **1118 (6.4 lines, 2+2/page)** | **1090 (6/page)** | 2 (gate) / 1 |
| **F · Sectioned 3-up SA strip** | [f-sectioned-sa-strip.png](f-sectioned-sa-strip.png) | 940 | 1116 (5.6 lines) | 1121 (5.3 lines) | 1111 (5/page) | 1 / 1 |

*(Heights in reference px; seat cards begin at `1123.6`, window foot at `1280`. C's submenu detail is in [c-special-activity-menu.png](c-special-activity-menu.png).)*

### D · Sectioned rows with Special Activity gate

[![D · Sectioned rows with Special Activity gate](d-sectioned-sa-gate.png)](d-sectioned-sa-gate.png)

Pure single-column full-width rows divided into three clear groups: Operation steps (`Finish`, `Move before Special Activity`), a labelled `SPECIAL ACTIVITY OR LAUNDER · AT MOST ONE` section (`Add Special Activity` gate row + `Launder` row), and a rule-separated bottom section (`Resource transfer`, `Manage/Remove own pieces`, `Back`).

- **For:** Strict single-column scan, zero new button shapes, explicit mental gate for Special Activities, and clean separation of all three roles. Restores Sweep to 5 groups/page.
- **Against:** Uses full row heights for both `Add Special Activity` and `Launder`, so in the tightest Syndicate March case it matches today's 5 lines (`1` item/page in `DONE`, `2` in `PLANNED`), leaving less list room than E.

### E · Sectioned rows with either/or Special Activity & Launder cards

[![E · Either/or SA and Launder cards](e-either-or-cards.png)](e-either-or-cards.png)

Three explicitly labelled sections across every Operation: Operation steps above; `ADD TO OPERATION · AT MOST ONE` in the middle as a two-card side-by-side pair (`Special Activity` on the left listing `Profit · Muscle · Bribe` or `Transport · Air Strike · Reprisal`, `Launder` on the right with `1 Cash · free Limited Op` / `Pay 8 first` / refusal status); and `TABLE ACTIONS` below (`Resource transfer`, `Manage/Remove own pieces`, `Back`).

- **For:** Visually dramatizes *Cuba Libre*'s exact either/or rule (R 2.3.6 / 4.1: at most one of Special Activity or Launder), preserves the deliberate mental gate before choosing a Special Activity, gives **every** faction's Operations the exact same three-section anatomy, and yields the **most list room** (`6.4–6.7` lines: 2+2 items per page in the tightest March and 6 groups/page in Sweep).
- **Against:** Introduces a taller (`40` ref px) two-up card block for the middle section rather than strictly single-column rows.

### F · Sectioned rows with 3-up Special Activity strip

[![F · Sectioned 3-up SA strip](f-sectioned-sa-strip.png)](f-sectioned-sa-strip.png)

Addresses A's "lump" problem without adding a submenu click: Operation steps at top; a labelled `SPECIAL ACTIVITY · OPENS EVENT TO 2ND ELIGIBLE` section with three compact cards (`Profit`, `Muscle`, `Bribe`, or `Transport`, `Air Strike`, `Reprisal`), each showing its short hint or live refusal pill; a full-width `Launder` row separate beneath them; and a rule-separated bottom section for table actions.

- **For:** Keeps 1-click direct access and visible status pills for every Special Activity while separating Special Activities, Launder, Operation steps, and Table actions cleanly.
- **Against:** Does not create the explicit "commit to using a Special Activity" mental gate, gives less list room than E (`5.3–5.6` lines), and 3-across cards (`147` ref px each) are narrower than E's 2-across cards (`223` ref px each).

### Selection

The owner chose **E · Sectioned rows with either/or Special Activity & Launder cards** on 2027-01-01 for #807 (applied consistently across Operations): it offers the same information as D with clearer visual grouping of what belongs together, keeps the explicit Special Activity mental gate, and avoids F's tight packing. A–D and F are not built.

### Recommendation: E · Sectioned rows with either/or Special Activity & Launder cards

**E** captures every point of the owner's feedback at once: three clearly separated action groups (no undifferentiated lump), `DONE` and `PLANNED` always visible simultaneously (no tabs), the explicit `Special Activity` mental gate (highlighting the Sequence-of-Play consequence), side-by-side pairing **only** where the rules themselves present an either/or choice (`Special Activity` vs `Launder`), consistent anatomy across Syndicate and Government (and adaptable to 26July and Directorio too), and the most vertical breathing room (`6.4–6.7` lines).

- **Choose D** if strict single-column full-width rows throughout the panel matter more than the extra ~1 line of list room and the visual either/or pairing.
- **Choose F** if 1-click direct access to Profit/Muscle/Bribe (with clean section separation) matters more than the Special Activity mental gate.

## Initial three (A, B, C)

Kept for the design record:

- **A · Two-up interrupts** ([a-two-up-interrupts.png](a-two-up-interrupts.png)) — 2×2 half-width block for Profit/Muscle/Bribe/Launder. Rejected because stacking all options tightly made distinct action kinds feel lumped together.
- **B · Tabbed DONE / PLANNED** ([b-tabbed-lists.png](b-tabbed-lists.png)) — tabs in the list heading. Rejected because `DONE · N` reads as text rather than a control and both lists should stay visible at a glance.
- **C · Special Activity row** ([c-special-activity-row.png](c-special-activity-row.png), [c-special-activity-menu.png](c-special-activity-menu.png)) — single full-width row opening a submenu. Evolved into **D** and **E** by adding clear section separation across the panel.

## Sources and exports

- **Layout:** [`syndicate-march-launder.figcraft`](syndicate-march-launder.figcraft) holds all seven `6144×3456` frames (A, B, C, C menu, D, E, F) at the accepted panel's scale (reference ×2.7), with the `Atlas` colour variables of `art/atlas/atlas-action-choice.variables.json`. Each PNG is exported at scale `0.625` (`3840×2160`).
- **Graphics:** only accepted Atlas exports (`art/atlas/atlas-victory-icon-{syndicate,government}.png`, `atlas-result-done.png`, `atlas-available-*.png`, `atlas-active-star.png`, `atlas-top-cash.png`, `atlas-seat-round-thinking.png`).
- **Tool:** FigCraft CLI 0.21.0, built from `storytold/figcraft@97a4ddda3` (installed in `~/.cargo/.crates2.json`).
- **Private material:** no capture or card art is embedded.
