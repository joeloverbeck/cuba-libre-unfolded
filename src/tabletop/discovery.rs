//! Foundation 2, "Engine authority": legal-action discovery stays complete for the
//! supported decision, even when presented hierarchically. During the Terror phase
//! every choice the authority offers to 26July, in every state `tests/integration/honest_hints.rs`
//! explores, must have a surface that presents it: a panel step that pins and commits
//! it (or states its refusal), a space's popover for a choice that names a space (a
//! Terror target is chosen on the map only, #171), the panel's record line for a
//! resolved Terror, the commit or Kidnap's Cancel at the panel's foot, the transfer
//! modal, or a piece popover in removal mode.
#[path = "../../tests/support/explore.rs"]
mod explore;
use super::execution::{self, StepId};
use super::{Action, Interface, briefing, choice, popover, status, transfer};
use crate::routes;
use crate::{
    ActionChoice, Attack, Choice, EventProgress, Faction, Game, Observation, Operation,
    TransferChoice, targets,
};

/// Where `choice` is presented in `view`, or `None` when no surface offers it.
fn surface(view: &Observation, choice: &Choice) -> Option<&'static str> {
    let action = choice.action();
    let ui = Interface::default();
    let submits = |commit: &execution::Commit| match &commit.action {
        Action::Commit(..) => commit.name == choice.id,
        Action::Submit(_, _, id) => *id == choice.id,
        _ => false,
    };
    // A step row that pins it; its commit submits it, or states the refusal.
    if let Some(id) = StepId::of(action)
        && execution::steps(view)
            .iter()
            .any(|s| s.id == id && s.interactive)
    {
        let commit = execution::commit(view, Some(action), &ui);
        let presented = if choice.supported {
            commit.enabled && submits(&commit)
        } else {
            !commit.enabled && matches!(commit.action, Action::Unsupported(_))
        };
        if presented {
            return Some("panel step");
        }
    }
    // A choice that names a space is presented by that space's popover, which a click
    // or Enter opens where the space is choosable (#168): the chosen row with the one
    // button, or a refused row with its reason (#171, #180).
    if let Some(space) = choice.space()
        && targets::space_targets(view)
            .is_some_and(|all| all.iter().any(|t| t.space == space && t.state.choosable()))
        && let Some(card) = popover::content(view, space, Some(action))
        && let Some(row) = card
            .rows
            .iter()
            .find(|r| r.choice.as_ref() == Some(&choice.id))
    {
        if choice.supported && row.chosen && row.button.is_some() {
            return Some("space popover");
        }
        if !choice.supported && row.button.is_none() && !row.lines.is_empty() {
            return Some("space popover (refused)");
        }
    }
    // A choice refused for another reason than its cost, with nothing in this task to
    // change it, leaves its space not involved: the map veils it, and a click opens nothing. The
    // authority's reason stays in the observation for the seat; the map does not word
    // it (#171 moved Terror's targets off the panel, whose row gave it).
    if let Some(space) = choice.space()
        && !choice.supported
        && choice.remedies.is_empty()
        && targets::space_targets(view).is_some_and(|all| {
            all.iter()
                .any(|t| t.space == space && t.state == targets::SpaceState::NotInvolved)
        })
        && !(action.starts_with("terror:") && view.resolved.iter().any(|r| r.space == space))
    {
        return Some("map veil");
    }
    // A resolved Terror whose space offers nothing else: the panel's record line.
    if let Some(space) = choice.space()
        && action.starts_with("terror:")
        && !choice.supported
    {
        let record = format!("terror-record:{space}");
        if execution::lines(view)
            .iter()
            .any(|(part, _)| *part == record)
        {
            return Some("panel record");
        }
    }
    if submits(&execution::commit(view, None, &ui)) {
        return Some("panel commit");
    }
    if execution::focusable(view, &ui)
        .iter()
        .any(|(name, _)| *name == choice.id)
    {
        return Some("panel control");
    }
    if transfer::shown(view.transfer.as_ref(), view.owner, &ui) {
        if transfer::focusable(view, &ui, false).contains(&choice.id) {
            return Some("transfer modal control");
        }
        // An amount: its counterpart, direction and typed amount make the modal's
        // primary submit it.
        let typed = |counterpart: usize, direction, n: &str| {
            let mut state = transfer::State::default();
            state.counterpart = Faction::ALL.get(counterpart).copied();
            state.direction = Some(direction);
            state.entry = n.to_owned();
            transfer::content(view, &state).commit.map(|c| c.id)
        };
        let amount = match choice.transfer() {
            Some(TransferChoice::Give { recipient, amount }) => {
                Some((recipient, transfer::Direction::Give, amount))
            }
            Some(TransferChoice::Ask { giver, amount }) => {
                Some((giver, transfer::Direction::Ask, amount))
            }
            _ => None,
        };
        if let Some((other, direction, n)) = amount
            && typed(other.index(), direction, &n.to_string()).as_deref()
                == Some(choice.id.as_str())
        {
            return Some("transfer modal amount");
        }
    }
    if let Some((space, group, n)) = choice.removal()
        && let Some(target) = targets::removal_targets(view).and_then(|r| {
            r.pieces
                .into_iter()
                .find(|p| p.space == space && p.group == group)
        })
    {
        let card = |quantity| popover::piece_content(view, &target, quantity, None);
        let row_offers = |card: Option<popover::Card>| {
            card.is_some_and(|c| c.rows.iter().any(|r| r.choice.as_ref() == Some(&choice.id)))
        };
        if choice.supported && row_offers(card(n)) {
            return Some("piece popover");
        }
        // Refused: the protected tag offers it refused, or the stepper's limit line
        // gives the next quantity's reason.
        if !choice.supported
            && (row_offers(card(1))
                || (n == target.removable + 1
                    && card(target.removable).is_some_and(|c| {
                        c.rows
                            .iter()
                            .any(|r| r.lines.iter().any(|(_, l)| *l == choice.explanation))
                    })))
        {
            return Some("piece popover (refused)");
        }
    }
    None
}

#[test]
fn every_choice_offered_to_26july_during_terror_has_a_surface() {
    let mut missing = std::collections::BTreeSet::new();
    let mut seen = std::collections::BTreeSet::new();
    for explore::Explored { start, nodes } in explore::explored() {
        for (chunk_seen, chunk_missing) in explore::parallel_chunks(
            nodes,
            || {
                (
                    std::collections::BTreeSet::<&'static str>::new(),
                    std::collections::BTreeSet::<String>::new(),
                )
            },
            |(chunk_seen, chunk_missing), _, node| {
                let view = node.game.observe();
                if view.action != ActionChoice::Terror || view.finished {
                    return;
                }
                for choice in view.choices.iter().filter(|c| c.owner == Faction::M26) {
                    match surface(&view, choice) {
                        Some(place) => drop(chunk_seen.insert(place)),
                        None => drop(chunk_missing.insert(format!(
                            "{start}: {} ({}, supported {}, remedies {:?}, mode {:?}): {}",
                            choice.action(),
                            choice.label,
                            choice.supported,
                            choice.remedies,
                            execution::mode(&view),
                            choice.explanation
                        ))),
                    }
                }
            },
        ) {
            seen.extend(chunk_seen);
            missing.extend(chunk_missing);
        }
    }
    assert!(
        missing.is_empty(),
        "no surface presents:\n{}",
        missing.into_iter().collect::<Vec<_>>().join("\n")
    );
    // Each kind of surface was exercised, so none passes vacuously.
    for place in [
        "panel step",
        "space popover",
        "space popover (refused)",
        "panel record",
        "map veil",
        "panel commit",
        "panel control",
        "transfer modal control",
        "transfer modal amount",
        "piece popover",
        "piece popover (refused)",
    ] {
        assert!(seen.contains(place), "{place} never presented a choice");
    }
}

/// Checks tabletop choice-panel, briefing, and space-tag invariants across every
/// state reached by `explore::all_explored()` (explored card 17 states and reached
/// card 18 openings) without launching Vulkan (#500 retrospective):
/// - explicit subtitle and subtitle-note line counts (`lines().count()`) never
///   overlap the first panel line, result list, pending withdrawal or option row, with the
///   human playing every faction and with an agent deciding (#560);
/// - every option of the panel has a row (`choice::options_without_a_row`), with the human
///   playing every faction, as in every check here that does not name another seating
///   (#560);
/// - every option row in `choice::panel_rows` (supported and unsupported) of a
///   briefing-tag choice panel resolves to `Some(briefing)`;
/// - pending card 17 Events never emit Construct panel lines or Construct briefing
///   rules (`3.3.5`);
/// - every emitted `space_reasons` entry fits strictly on one row of the space tag,
///   including one step past each choice `explore::pruned_openers` returns (#548's
///   retrospective);
/// - a decision panel with no option rows (`choice::panel_rows`) never labels its
///   unpinned commit "Click an option …" (#545 retrospective);
/// - every non-multiline option row and supported commit button fits on one line
///   without overlapping its status pill (`choice::check_panel_row_and_commit_fit`,
///   #550 retrospective);
/// - sibling choices in the same space (or both panel choices) never share an identical
///   `(label, explanation)` pair (#550 retrospective);
/// - active Operations keep their space popovers, transfer activity header, and briefings
///   isolated from sibling Operations and 26July's rolled Kidnap history (#550 retro);
/// - every choosable space popover's subtitle and committing buttons fit inside the
///   popover card (`popover::check_card_fit`, #551 retro);
/// - every explored choice explanation and briefing stays in neutral third-person voice
///   without advisory or second-person phrasing (`briefing::advice_word`, #551 retro);
/// - `back-to-choice` explanations match whether the active Operation heading is Limited
///   or Full (#551 retro);
/// - every named Operation and Limited Operation menu choice uses `<Name> · Operation` or
///   `<Name> · Limited Operation` across `Choice.label`, `row_presentation`, and briefing
///   title (`choice::check_operation_menu_labels`, #649);
/// - Special Activity instruction parity (CODING_STANDARDS.md, #703), closed-world over
///   `special_activities::SPECIAL_ACTIVITIES`. It fails when an open Operation offers a
///   listed Special Activity that its instruction does not name; when a Government or
///   Syndicate `· Special Activity` menu row is not listed; when an opener matches an entry
///   by its action or its label (the name, alone or after "Use ") but not by both, such as
///   one left at `open: None` or a misspelled name; and when no explored state offers an
///   entry that has an `open`. `explore` stops at card 18's opening, so it reads menu rows
///   on card 17 and at that opening, and instructions on card 17 only.
#[test]
fn choice_panel_briefing_and_space_reason_invariants_hold_across_explored_states() {
    #[derive(Default)]
    struct Batch {
        violations: Vec<String>,
        panels: usize,
        subtitle_notes: usize,
        briefings: usize,
        event_panels: usize,
        space_reasons: usize,
        operation_surfaces: usize,
        popovers_checked: usize,
        back_choices_checked: usize,
        operation_menu_actions: std::collections::BTreeSet<&'static str>,
        special_activities_named: std::collections::BTreeSet<&'static str>,
    }

    let mut violations = std::collections::BTreeSet::new();
    let mut totals = Batch::default();

    let check_surface_isolation =
        |start: &str,
         step: &str,
         view: &Observation,
         batch: &mut Batch,
         ok_popovers: &mut std::collections::HashSet<(String, Vec<String>)>,
         ok_voice: &mut std::collections::HashSet<String>| {
            // Every explored choice explanation stays in neutral third-person voice (#551 retro).
            for c in &view.choices {
                if !ok_voice.contains(&c.explanation) {
                    if let Some(word) = briefing::advice_word(&c.explanation) {
                        batch.violations.push(format!(
                        "{start} ({step}, card {}, owner {:?}, choice `{}`): non-neutral wording {word:?} in {:?}",
                        view.current_card,
                        view.owner,
                        c.action(),
                        c.explanation
                    ));
                    } else {
                        ok_voice.insert(c.explanation.clone());
                    }
                }
            }

            // Check popover subtitle and commit-button fit on every choosable space target,
            // both default-pinned and with each space choice pinned (#551 retro).
            if let Some(space_targets) = targets::space_targets(view) {
                for target in space_targets.iter().filter(|t| t.state.choosable()) {
                    let mut pinned_actions: Vec<Option<&str>> = vec![None];
                    for c in &view.choices {
                        if c.space() == Some(target.space.as_str()) {
                            pinned_actions.push(Some(c.action()));
                        }
                    }
                    for pin in pinned_actions {
                        if let Some(card) = popover::content(view, &target.space, pin) {
                            batch.popovers_checked += 1;
                            let buttons: Vec<String> =
                                card.rows.iter().filter_map(|r| r.button.clone()).collect();
                            let key = (card.subtitle.clone(), buttons);
                            if !ok_popovers.contains(&key) {
                                let errors = popover::check_card_fit(&card);
                                if errors.is_empty() {
                                    ok_popovers.insert(key);
                                } else {
                                    for error in errors {
                                        batch.violations.push(format!(
                                        "{start} ({step}, card {}, owner {:?}, space {}, pin {pin:?}): {error}",
                                        view.current_card, view.owner, target.space
                                    ));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Sibling choices offered on the same surface (same space popover, same
            // piece-removal popover, or the panel) must not collapse to identical
            // `(label, explanation)` text (#550 retrospective).
            let mut seen_choices = std::collections::HashSet::new();
            for c in &view.choices {
                let surface = if let Some((space, group, _)) = c.removal() {
                    (Some(space), Some(group))
                } else if let Some((space, group, _)) = c.casino_closure() {
                    (Some(space), Some(group))
                } else {
                    (c.space(), None)
                };
                if !seen_choices.insert((surface, c.label.as_str(), c.explanation.as_str())) {
                    batch.violations.push(format!(
                        "{start} ({step}, card {}, owner {:?}, op {:?}): duplicate sibling choice text for `{}` ({:?})",
                        view.current_card,
                        view.owner,
                        view.operation,
                        c.action(),
                        c.label
                    ));
                }
            }

            // Active Operations keep their space popovers, transfer activity header,
            // and briefings isolated from sibling Operations and 26July's rolled Kidnap
            // history (#550 retrospective).
            let Some(active) = view.active_operation() else {
                return;
            };
            batch.operation_surfaces += 1;
            let expected_activity = match active {
                crate::ActiveOperation::Terror26July | crate::ActiveOperation::DirectorioTerror => {
                    "Terror"
                }
                crate::ActiveOperation::Attack => "Attack",
                crate::ActiveOperation::March => "March",
                crate::ActiveOperation::PaidRally => "Rally",
                crate::ActiveOperation::GovernmentTrain => "Train",
                crate::ActiveOperation::GovernmentGarrison => "Garrison",
                crate::ActiveOperation::GovernmentSweep => "Sweep",
                crate::ActiveOperation::GovernmentAssault => "Assault",
                crate::ActiveOperation::SyndicateConstruct => "Construct",
            };
            let got_activity = transfer::activity(view);
            if got_activity != expected_activity {
                batch.violations.push(format!(
                    "{start} ({step}, card {}, active {active:?}): transfer::activity returned {got_activity:?}, expected {expected_activity:?}",
                    view.current_card
                ));
            }

            // `back-to-choice` explanation matches whether the active Operation heading is
            // Limited or Full (#551 retro).
            if let Some(back) = view
                .choices
                .iter()
                .find(|c| c.action() == "back-to-choice" && c.supported)
            {
                let heading = choice::panel_title(view, false);
                if heading.contains(expected_activity) {
                    batch.back_choices_checked += 1;
                    let heading_limited = heading.contains("Limited ");
                    let explanation_limited = back.explanation.contains("Limited ");
                    let lists_opening_options = back.explanation.contains("'s decision (");
                    if (!heading_limited && explanation_limited)
                        || (heading_limited && lists_opening_options && !explanation_limited)
                    {
                        batch.violations.push(format!(
                        "{start} ({step}, card {}, active {active:?}): back-to-choice mismatch between heading {heading:?} and explanation {:?}",
                        view.current_card, back.explanation
                    ));
                    }
                }
            }
            if let Some(space_targets) = targets::space_targets(view) {
                for target in space_targets.iter().filter(|t| t.state.choosable()) {
                    if let Some(card) = popover::content(view, &target.space, None) {
                        for row in &card.rows {
                            if active != crate::ActiveOperation::Terror26July
                                && row.head.starts_with("Kidnap · rolled")
                            {
                                batch.violations.push(format!(
                                    "{start} ({step}, active {active:?}, space {}): stale rolled Kidnap row leaked into popover",
                                    target.space
                                ));
                            }
                            if active == crate::ActiveOperation::GovernmentTrain
                                && (row.head.contains("Assault")
                                    || row.button.as_deref().is_some_and(|b| b.contains("Assault")))
                            {
                                batch.violations.push(format!(
                                    "{start} ({step}, GovernmentTrain, space {}): Assault text leaked into popover ({:?}, {:?})",
                                    target.space, row.head, row.button
                                ));
                            }
                            if active == crate::ActiveOperation::GovernmentGarrison
                                && (row.head.contains("Train")
                                    || row.button.as_deref().is_some_and(|b| b.contains("Train")))
                            {
                                batch.violations.push(format!(
                                    "{start} ({step}, GovernmentGarrison, space {}): Train text leaked into popover ({:?}, {:?})",
                                    target.space, row.head, row.button
                                ));
                            }
                            if active == crate::ActiveOperation::GovernmentSweep
                                && (row.head.contains("Train")
                                    || row.head.contains("Garrison")
                                    || row.button.as_deref().is_some_and(|b| {
                                        b.contains("Train") || b.contains("Garrison")
                                    }))
                            {
                                batch.violations.push(format!(
                                    "{start} ({step}, GovernmentSweep, space {}): sibling op text leaked into popover ({:?}, {:?})",
                                    target.space, row.head, row.button
                                ));
                            }
                            if active == crate::ActiveOperation::GovernmentAssault
                                && (row.head.contains("Train")
                                    || row.button.as_deref().is_some_and(|b| b.contains("Train")))
                            {
                                batch.violations.push(format!(
                                    "{start} ({step}, GovernmentAssault, space {}): Train text leaked into popover ({:?}, {:?})",
                                    target.space, row.head, row.button
                                ));
                            }
                        }
                    }
                }
            }
            if execution::decision_panel(view) && choice::uses_briefing_tag(view) {
                for (option, _) in choice::panel_rows(view, &Interface::default()) {
                    if let Some(content) = briefing::content(view, option.action()) {
                        for part in [content.title.as_str(), content.rules.as_str()]
                            .into_iter()
                            .chain(
                                content
                                    .entries
                                    .iter()
                                    .flat_map(|e| [e.label.as_str(), e.text.as_str()]),
                            )
                        {
                            if !ok_voice.contains(part) {
                                if let Some(word) = briefing::advice_word(part) {
                                    batch.violations.push(format!(
                                    "{start} ({step}, card {}, active {active:?}, option `{}`): non-neutral wording {word:?} in briefing {part:?}",
                                    view.current_card,
                                    option.action()
                                ));
                                } else {
                                    ok_voice.insert(part.to_owned());
                                }
                            }
                        }
                        let mentions = |word: &str| {
                            content.title.contains(word)
                                || content.rules.contains(word)
                                || content
                                    .entries
                                    .iter()
                                    .any(|e| e.label.contains(word) || e.text.contains(word))
                        };
                        if active == crate::ActiveOperation::GovernmentTrain
                            && option.action() != "back-to-choice"
                            && mentions("Assault")
                        {
                            batch.violations.push(format!(
                                "{start} ({step}, GovernmentTrain, option `{}`): Assault text leaked into briefing ({:?})",
                                option.action(),
                                content.title
                            ));
                        }
                        if active == crate::ActiveOperation::GovernmentGarrison
                            && option.action() != "back-to-choice"
                            && mentions("Train")
                        {
                            batch.violations.push(format!(
                                "{start} ({step}, GovernmentGarrison, option `{}`): Train text leaked into briefing ({:?})",
                                option.action(),
                                content.title
                            ));
                        }
                        if active == crate::ActiveOperation::GovernmentSweep
                            && option.action() != "back-to-choice"
                            && (mentions("Train") || mentions("Garrison"))
                        {
                            batch.violations.push(format!(
                                "{start} ({step}, GovernmentSweep, option `{}`): sibling op text leaked into briefing ({:?})",
                                option.action(),
                                content.title
                            ));
                        }
                        if active == crate::ActiveOperation::GovernmentAssault
                            && option.action() != "back-to-choice"
                            && mentions("Train")
                        {
                            batch.violations.push(format!(
                                "{start} ({step}, GovernmentAssault, option `{}`): Train text leaked into briefing ({:?})",
                                option.action(),
                                content.title
                            ));
                        }
                    }
                }
            }
        };

    for explore::Explored { start, nodes } in explore::all_explored() {
        let found = explore::parallel_chunks(
            nodes,
            || {
                (
                    Batch::default(),
                    std::collections::HashSet::<String>::new(),
                    std::collections::HashSet::<(String, Vec<String>)>::new(),
                    std::collections::HashSet::<String>::new(),
                )
            },
            |(batch, ok_reasons, ok_popovers, ok_voice), _, node| {
                let view = node.game.observe();

                // This state's reasons, then those one step past each pruned opener, such
                // as opening Subvert or Infiltrate, which the graph does not follow (#548's
                // retrospective).
                let mut reasons: Vec<_> = view
                    .space_reasons
                    .iter()
                    .map(|sr| ("here", sr.clone()))
                    .collect();
                for choice in explore::pruned_openers(&view) {
                    let mut after = node.game.clone();
                    after
                        .submit(choice.owner, view.revision, &choice.id)
                        .unwrap_or_else(|e| panic!("{start}: pruned {}: {e}", choice.id));
                    let action = choice.action();
                    let after_view = after.observe();
                    check_surface_isolation(
                        start,
                        action,
                        &after_view,
                        batch,
                        ok_popovers,
                        ok_voice,
                    );
                    if execution::decision_panel(&after_view) {
                        for error in choice::check_panel_row_and_commit_fit(&after_view) {
                            batch.violations.push(format!(
                                "{start} (card {}, owner {:?}, op {:?}, after {action}): {error}",
                                after_view.current_card, after_view.owner, after_view.operation
                            ));
                        }
                    }
                    reasons.extend(after_view.space_reasons.into_iter().map(|sr| (action, sr)));
                }
                for (after, sr) in reasons {
                    batch.space_reasons += 1;
                    if !ok_reasons.contains(&sr.reason) {
                        match status::check_reason_fits_single_row(&sr.reason) {
                            Ok(()) => drop(ok_reasons.insert(sr.reason)),
                            Err(error) => batch.violations.push(format!(
                                "{start} (card {}, owner {:?}, op {:?}, after {after}, space {}): {error}",
                                view.current_card, view.owner, view.operation, sr.space
                            )),
                        }
                    }
                }

                check_surface_isolation(start, "here", &view, batch, ok_popovers, ok_voice);

                if !execution::decision_panel(&view) {
                    return;
                }
                batch.panels += 1;

                for error in choice::check_panel_row_and_commit_fit(&view) {
                    batch.violations.push(format!(
                        "{start} (card {}, owner {:?}, op {:?}): {error}",
                        view.current_card, view.owner, view.operation
                    ));
                }

                let (seen_ops, op_label_errors) = choice::check_operation_menu_labels(&view);
                batch.operation_menu_actions.extend(seen_ops);
                for error in op_label_errors {
                    batch.violations.push(format!(
                        "{start} (card {}, owner {:?}, op {:?}): {error}",
                        view.current_card, view.owner, view.operation
                    ));
                }

                let executor = view.executing.unwrap_or(view.owner);
                let directorio = view.eligibility.directorio_handoff();
                let note = choice::subtitle_note(&view);
                if note.is_some() {
                    batch.subtitle_notes += 1;
                }
                let panel_text = choice::panel_lines(&view);
                let rows: Vec<_> = choice::panel_rows(&view, &Interface::default()).collect();
                let dropped = choice::options_without_a_row(&view);
                if !dropped.is_empty() {
                    batch.violations.push(format!(
                        "{start} (card {}, owner {:?}, op {:?}): the panel has no row for {dropped:?}",
                        view.current_card, view.owner, view.operation
                    ));
                }
                let first_text = panel_text
                    .lines
                    .iter()
                    .map(|line| line.top)
                    .chain(panel_text.lists.iter().map(|list| list.top))
                    .reduce(f32::min);

                // With an agent deciding, a Resource transfer's window is not open over the
                // panel, so its rows show, as they do once the human sets a request aside.
                for agent in [false, true] {
                    let mut ui = Interface::default();
                    if agent {
                        ui.seats[view.owner.index()] = crate::faction_seats::SeatState::Thinking;
                    }
                    let first_below = first_text
                        .into_iter()
                        .chain(choice::first_row_top(&view, &ui))
                        .reduce(f32::min);
                    if let Some(below_top) = first_below {
                        let subtitle = choice::panel_subtitle(&view, executor, directorio, agent);
                        let total_lines = subtitle.lines().count()
                            + note.as_ref().map_or(0, |text| text.lines().count());
                        let subtitle_bottom = choice::fig::SUBTITLE[1]
                            + choice::fig::SUBTITLE_LINE * total_lines as f32;
                        if subtitle_bottom > below_top + 0.01 {
                            batch.violations.push(format!(
                                "{start} (card {}, owner {:?}, agent={agent}): subtitle bottom {subtitle_bottom:.1} overlaps first element at {below_top:.1} (subtitle={subtitle:?}, note={note:?})",
                                view.current_card, view.owner
                            ));
                        }
                    }
                }

                // Special Activity instruction parity (this test's rustdoc). While one Special
                // Activity is open, no opener is offered (R 4.1).
                let registry = &crate::game::special_activities::SPECIAL_ACTIVITIES;
                let instruction = panel_text
                    .lines
                    .iter()
                    .find(|line| line.name.ends_with("-map-line"))
                    .map(|line| line.words.replace('\n', " "));
                for c in &view.choices {
                    let action = c.action();
                    if action.starts_with("government:") || action.starts_with("syndicate:") {
                        if c.label.ends_with("· Special Activity")
                            && !registry.iter().any(|a| a.menu == action)
                        {
                            batch.violations.push(format!(
                                "{start} (card {}): Special Activity row {action:?} is missing from special_activities::SPECIAL_ACTIVITIES",
                                view.current_card
                            ));
                        }
                        continue;
                    }
                    let Some(activity) = registry
                        .iter()
                        .find(|a| a.open == Some(action) || a.labels(c))
                    else {
                        continue;
                    };
                    if activity.open != Some(action) || !activity.labels(c) {
                        batch.violations.push(format!(
                            "{start} (card {}): {action:?}, labelled {:?}, does not match the SPECIAL_ACTIVITIES entry {} with `open` {:?}",
                            view.current_card, c.label, activity.name, activity.open
                        ));
                    } else if c.supported {
                        batch.special_activities_named.insert(activity.name);
                        if !instruction
                            .as_ref()
                            .is_some_and(|words| words.contains(activity.name))
                        {
                            batch.violations.push(format!(
                                "{start} (card {}, op {:?}): {} is offered but the instruction {instruction:?} does not name it",
                                view.current_card, view.operation, activity.name
                            ));
                        }
                    }
                }

                // A panel with no option rows offers nothing to click, so its commit must not
                // invite a click (#545's retrospective: a stopping card 18 read "Click an
                // option to inspect it" over an empty panel).
                let label = choice::commit_label(&view, &Interface::default());
                if rows.is_empty() && label.starts_with("Click an option") {
                    batch.violations.push(format!(
                        "{start} (card {}, owner {:?}, op {:?}): commit reads {label:?} with no option rows",
                        view.current_card, view.owner, view.operation
                    ));
                }

                let pending_card_17_event = view.current_card == 17
                    && view.event.as_ref().is_some_and(EventProgress::pending);
                if pending_card_17_event {
                    batch.event_panels += 1;
                    for line in &panel_text.lines {
                        if matches!(
                            line.name.as_str(),
                            "construct-map-line"
                                | "construct-launder-line"
                                | "profit-map-line"
                                | "muscle-map-line"
                                | "bribe-map-line"
                        ) {
                            batch.violations.push(format!(
                                "{start} (owner {:?}, event {:?}): pending card 17 Event emitted Construct line `{}` ({:?})",
                                view.owner, view.event, line.name, line.words
                            ));
                        }
                    }
                }

                if choice::uses_briefing_tag(&view) {
                    for (option, _) in &rows {
                        batch.briefings += 1;
                        match briefing::content(&view, option.action()) {
                            None => batch.violations.push(format!(
                                "{start} (card {}, owner {:?}, action {:?}): missing briefing for panel option `{}`",
                                view.current_card, view.owner, view.action, option.action()
                            )),
                            Some(content) => {
                                if pending_card_17_event && content.rule.contains("3.3.5") {
                                    batch.violations.push(format!(
                                        "{start} (owner {:?}, event {:?}): pending card 17 Event option `{}` got Construct briefing rule `{}`",
                                        view.owner, view.event, option.action(), content.rule
                                    ));
                                }
                                for part in [content.title.as_str(), content.rules.as_str()]
                                    .into_iter()
                                    .chain(
                                        content
                                            .entries
                                            .iter()
                                            .flat_map(|e| [e.label.as_str(), e.text.as_str()]),
                                    )
                                {
                                    if !ok_voice.contains(part) {
                                        if let Some(word) = briefing::advice_word(part) {
                                            batch.violations.push(format!(
                                                "{start} (card {}, owner {:?}, option `{}`): non-neutral wording {word:?} in briefing {part:?}",
                                                view.current_card,
                                                view.owner,
                                                option.action()
                                            ));
                                        } else {
                                            ok_voice.insert(part.to_owned());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
        );

        for (batch, _, _, _) in found {
            violations.extend(batch.violations);
            totals.panels += batch.panels;
            totals.subtitle_notes += batch.subtitle_notes;
            totals.briefings += batch.briefings;
            totals.event_panels += batch.event_panels;
            totals.space_reasons += batch.space_reasons;
            totals.operation_surfaces += batch.operation_surfaces;
            totals.popovers_checked += batch.popovers_checked;
            totals.back_choices_checked += batch.back_choices_checked;
            totals
                .operation_menu_actions
                .extend(batch.operation_menu_actions);
            totals
                .special_activities_named
                .extend(batch.special_activities_named);
        }
    }

    assert!(
        violations.is_empty(),
        "tabletop choice/briefing/space-reason invariant violations:\n{}",
        violations.into_iter().collect::<Vec<_>>().join("\n")
    );
    assert!(totals.panels > 0, "no decision panels explored");
    assert!(totals.subtitle_notes > 0, "no subtitle notes explored");
    assert!(totals.briefings > 0, "no choice briefings explored");
    assert!(
        totals.event_panels > 0,
        "no pending card 17 Event panels explored"
    );
    assert!(totals.space_reasons > 0, "no space reasons explored");
    assert!(
        totals.operation_surfaces > 0,
        "no active Operation surfaces explored"
    );
    assert!(totals.popovers_checked > 0, "no space popovers explored");
    assert!(
        totals.back_choices_checked > 0,
        "no active back-to-choice options explored"
    );
    let missing_ops: Vec<_> = choice::NAMED_OPERATION_SPECS
        .iter()
        .map(|&(id, _, _)| id)
        .filter(|id| !totals.operation_menu_actions.contains(id))
        .collect();
    assert!(
        missing_ops.is_empty(),
        "named Operation action IDs never visited in explored states: {missing_ops:?}"
    );
    let unvisited: Vec<_> = crate::game::special_activities::SPECIAL_ACTIVITIES
        .iter()
        .filter(|a| a.open.is_some() && !totals.special_activities_named.contains(a.name))
        .map(|a| a.name)
        .collect();
    assert!(
        unvisited.is_empty(),
        "playable Special Activities never offered inside an explored Operation: {unvisited:?}"
    );
}

/// Verifies that every named Operation and Limited Operation menu across cards 18–22
/// satisfies the `<Name> · Operation` / `<Name> · Limited Operation` invariant across
/// `Choice.label`, `row_presentation`, and `Briefing.title`, while preserving the
/// out-of-scope Special Activity and generic placeholder rows (#649).
#[test]
fn operation_menu_labels_are_unified_across_cards_18_to_22() {
    fn replay(seed: u64, actions: &[&str]) -> Observation {
        let mut game = Game::opening_with_seed(seed);
        for action in actions {
            let view = game.observe();
            let id = format!("{}:{action}", view.revision);
            let owner = view
                .choices
                .iter()
                .find(|c| c.id == id)
                .map_or(view.owner, |c| c.owner);
            game.submit(owner, view.revision, &id)
                .unwrap_or_else(|e| panic!("replay `{action}` failed: {e}"));
        }
        game.observe()
    }

    let mut card_20_government_second = routes::CARDS_17_TO_22
        .before("syndicate:construct")
        .to_vec();
    card_20_government_second.push("syndicate:pass");

    let mut card_22_syndicate_first = routes::CARDS_17_TO_22.before("rally").to_vec();
    card_22_syndicate_first.push("pass");

    let card_22_syndicate_second =
        &routes::CARDS_17_TO_22.decisions[..routes::CARDS_17_TO_22.decisions.len() - 1];

    let card_22_directorio_second = routes::CARDS_17_TO_22.decisions;

    let menus: &[(&str, u8, Faction, Observation)] = &[
        (
            "card 18 Government 1st Eligible",
            18,
            Faction::Government,
            replay(
                routes::CARD_18_ASSAULT.seed,
                routes::CARD_18_ASSAULT.before("government:assault"),
            ),
        ),
        (
            "card 18 Syndicate 1st Eligible after Gov Pass",
            18,
            Faction::Syndicate,
            replay(
                routes::HAVANA_TIE.seed,
                routes::HAVANA_TIE.before("syndicate:pass"),
            ),
        ),
        (
            "card 18 Syndicate 2nd Eligible after Gov Assault",
            18,
            Faction::Syndicate,
            replay(
                routes::CARD_18_ASSAULT.seed,
                routes::CARD_18_ASSAULT.before("syndicate:pass"),
            ),
        ),
        (
            "card 19 26July 1st Eligible",
            19,
            Faction::M26,
            replay(
                routes::HAVANA_TIE.seed,
                routes::HAVANA_TIE.before("m26:event"),
            ),
        ),
        (
            "card 19 Directorio 2nd Eligible after Manifesto",
            19,
            Faction::Directorio,
            replay(
                routes::HAVANA_TIE.seed,
                routes::HAVANA_TIE.before("directorio:rally"),
            ),
        ),
        (
            "card 20 26July 1st Eligible",
            20,
            Faction::M26,
            replay(routes::HAVANA_TIE.seed, routes::HAVANA_TIE.decisions),
        ),
        (
            "card 20 Syndicate 2nd Eligible after Shaded Event",
            20,
            Faction::Syndicate,
            replay(
                routes::CARDS_17_TO_22.seed,
                routes::CARDS_17_TO_22.before("syndicate:construct"),
            ),
        ),
        (
            "card 21 Government 1st Eligible",
            21,
            Faction::Government,
            replay(
                routes::CARDS_17_TO_22.seed,
                routes::CARDS_17_TO_22.before("event:unshaded"),
            ),
        ),
        (
            "card 21 Directorio 2nd Eligible after Event",
            21,
            Faction::Directorio,
            replay(
                routes::CARDS_17_TO_22.seed,
                routes::CARDS_17_TO_22.before("directorio:pass"),
            ),
        ),
        (
            "card 22 26July 1st Eligible",
            22,
            Faction::M26,
            replay(
                routes::CARDS_17_TO_22.seed,
                routes::CARDS_17_TO_22.before("rally"),
            ),
        ),
        (
            "card 22 Syndicate 1st Eligible after 26July Pass",
            22,
            Faction::Syndicate,
            replay(routes::CARDS_17_TO_22.seed, &card_22_syndicate_first),
        ),
        (
            "card 22 Syndicate 2nd Eligible after 26July Rally",
            22,
            Faction::Syndicate,
            replay(routes::CARDS_17_TO_22.seed, card_22_syndicate_second),
        ),
    ];

    let mut violations = vec![];
    for (name, card, owner, view) in menus {
        assert_eq!(view.current_card, *card, "{name}: wrong card");
        assert_eq!(view.owner, *owner, "{name}: wrong owner");
        let (seen, errors) = choice::check_operation_menu_labels(view);
        assert!(
            !seen.is_empty(),
            "{name}: expected at least one named Operation"
        );
        for error in errors {
            violations.push(format!("{name}: {error}"));
        }
        for error in choice::check_panel_row_and_commit_fit(view) {
            violations.push(format!("{name} (fit): {error}"));
        }
    }

    assert!(
        violations.is_empty(),
        "card 18-22 operation menu label violations:\n{}",
        violations.join("\n")
    );

    // Out-of-scope Special Activity and generic placeholder rows remain unchanged
    // (including card 20 Government and card 22 Directorio placeholder menus).
    let card_20_syndicate = &menus[6].3;
    let profit = card_20_syndicate
        .choices
        .iter()
        .find(|c| c.action() == "syndicate:construct-profit")
        .expect("card 20 Syndicate offers Construct with Profit");
    assert_eq!(profit.label, "Construct · with Profit");

    let card_19_directorio = &menus[4].3;
    let generic_op = card_19_directorio
        .choices
        .iter()
        .find(|c| c.action() == "directorio:operation")
        .expect("card 19 Directorio offers generic Operation placeholder");
    assert_eq!(generic_op.label, "Operation with optional Special Activity");

    let card_20_gov = replay(routes::CARDS_17_TO_22.seed, &card_20_government_second);
    assert_eq!(card_20_gov.current_card, 20);
    assert_eq!(card_20_gov.owner, Faction::Government);
    let (gov_seen, gov_errors) = choice::check_operation_menu_labels(&card_20_gov);
    assert!(gov_seen.is_empty(), "card 20 Gov has only placeholders");
    assert!(gov_errors.is_empty(), "card 20 Gov errors: {gov_errors:?}");
    assert_eq!(
        card_20_gov
            .choices
            .iter()
            .find(|c| c.action() == "government:operation")
            .unwrap()
            .label,
        "Operation · without a Special Activity"
    );
    assert_eq!(
        card_20_gov
            .choices
            .iter()
            .find(|c| c.action() == "government:operation-special")
            .unwrap()
            .label,
        "Operation · with a Special Activity"
    );

    let card_22_dr = replay(routes::CARDS_17_TO_22.seed, card_22_directorio_second);
    assert_eq!(card_22_dr.current_card, 22);
    assert_eq!(card_22_dr.owner, Faction::Directorio);
    let (dr_seen, dr_errors) = choice::check_operation_menu_labels(&card_22_dr);
    assert!(
        dr_seen.is_empty(),
        "card 22 Directorio uses generic Limited Operation placeholder"
    );
    assert!(
        dr_errors.is_empty(),
        "card 22 Directorio errors: {dr_errors:?}"
    );
    assert_eq!(
        card_22_dr
            .choices
            .iter()
            .find(|c| c.action() == "directorio:limited-operation")
            .unwrap()
            .label,
        "Limited Operation"
    );
}
