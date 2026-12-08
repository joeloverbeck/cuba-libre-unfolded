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
use crate::{
    ActionChoice, Choice, EventProgress, Faction, Game, Observation, TransferChoice, targets,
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
        let presented = explore::parallel(nodes, |_, node| {
            let view = node.game.observe();
            if view.action != ActionChoice::Terror || view.finished {
                return vec![];
            }
            let offered = view.choices.iter().filter(|c| c.owner == Faction::M26);
            offered
                .map(|choice| {
                    surface(&view, choice).ok_or_else(|| {
                        format!(
                            "{start}: {} ({}, supported {}, remedies {:?}, mode {:?}): {}",
                            choice.action(),
                            choice.label,
                            choice.supported,
                            choice.remedies,
                            execution::mode(&view),
                            choice.explanation
                        )
                    })
                })
                .collect()
        });
        for presented in presented.into_iter().flatten() {
            match presented {
                Ok(place) => drop(seen.insert(place)),
                Err(unpresented) => drop(missing.insert(unpresented)),
            }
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
/// explored card 17 state (`explore::all_explored()`) without launching Vulkan (#500
/// retrospective):
/// - subtitle + subtitle note never collide with the first panel line or option row;
/// - every selectable option in a briefing-tag choice panel resolves to `Some(briefing)`;
/// - pending card 17 Events never emit Construct panel lines or Construct briefing rules;
/// - every emitted `space_reasons` entry fits strictly on one row of the space tag.
#[test]
fn choice_panel_briefing_and_space_reason_invariants_hold_across_explored_states() {
    let mut violations = std::collections::BTreeSet::new();
    let mut checked_panels = 0usize;
    let mut checked_subtitle_notes = 0usize;
    let mut checked_briefings = 0usize;
    let mut checked_event_panels = 0usize;
    let mut checked_space_reasons = 0usize;

    for explore::Explored { start, nodes } in explore::all_explored() {
        let found = explore::parallel(nodes, |_, node| {
            let view = node.game.observe();
            let mut local_violations = Vec::new();
            let mut panels = 0usize;
            let mut notes = 0usize;
            let mut briefings = 0usize;
            let mut event_panels = 0usize;
            let mut reasons = 0usize;

            for sr in &view.space_reasons {
                reasons += 1;
                if let Err(error) = status::check_reason_fits_single_row(&sr.reason) {
                    local_violations.push(format!(
                        "{start} (card {}, owner {:?}, op {:?}, space {}): {error}",
                        view.current_card, view.owner, view.operation, sr.space
                    ));
                }
            }

            if !execution::decision_panel(&view) {
                return (
                    local_violations,
                    panels,
                    notes,
                    briefings,
                    event_panels,
                    reasons,
                );
            }
            panels += 1;

            let executor = view.executing.unwrap_or(view.owner);
            let directorio = view.eligibility.directorio_handoff();
            let note = choice::subtitle_note(&view);
            if note.is_some() {
                notes += 1;
            }
            let panel_text = choice::panel_lines(&view);
            let rows: Vec<_> = choice::panel_rows(&view).collect();
            let first_below = panel_text
                .lines
                .iter()
                .map(|line| line.top)
                .chain(rows.iter().map(|(_, top)| *top))
                .reduce(f32::min);

            if let Some(below_top) = first_below {
                for agent in [false, true] {
                    let subtitle = choice::panel_subtitle(&view, executor, directorio, agent);
                    let total_lines = subtitle.lines().count()
                        + note.as_ref().map_or(0, |text| text.lines().count());
                    let subtitle_bottom =
                        choice::fig::SUBTITLE[1] + choice::fig::SUBTITLE_LINE * total_lines as f32;
                    if subtitle_bottom > below_top + 0.01 {
                        local_violations.push(format!(
                            "{start} (card {}, owner {:?}, agent={agent}): subtitle bottom {subtitle_bottom:.1} overlaps first element at {below_top:.1} (subtitle={subtitle:?}, note={note:?})",
                            view.current_card, view.owner
                        ));
                    }
                }
            }

            let pending_card_17_event =
                view.current_card == 17 && view.event.as_ref().is_some_and(EventProgress::pending);
            if pending_card_17_event {
                event_panels += 1;
                for line in &panel_text.lines {
                    if matches!(
                        line.name.as_str(),
                        "construct-map-line" | "construct-launder-line" | "profit-map-line"
                    ) {
                        local_violations.push(format!(
                            "{start} (owner {:?}, event {:?}): pending card 17 Event emitted Construct line `{}` ({:?})",
                            view.owner, view.event, line.name, line.words
                        ));
                    }
                }
            }

            if choice::uses_briefing_tag(&view) {
                for (option, _) in &rows {
                    briefings += 1;
                    match briefing::content(&view, option.action()) {
                        None => local_violations.push(format!(
                            "{start} (card {}, owner {:?}, action {:?}): missing briefing for panel option `{}`",
                            view.current_card, view.owner, view.action, option.action()
                        )),
                        Some(content) if pending_card_17_event => {
                            if content.rule.contains("3.3.5") {
                                local_violations.push(format!(
                                    "{start} (owner {:?}, event {:?}): pending card 17 Event option `{}` got Construct briefing rule `{}`",
                                    view.owner, view.event, option.action(), content.rule
                                ));
                            }
                        }
                        Some(_) => {}
                    }
                }
            }

            (
                local_violations,
                panels,
                notes,
                briefings,
                event_panels,
                reasons,
            )
        });

        for (local_violations, panels, notes, briefings, event_panels, reasons) in found {
            violations.extend(local_violations);
            checked_panels += panels;
            checked_subtitle_notes += notes;
            checked_briefings += briefings;
            checked_event_panels += event_panels;
            checked_space_reasons += reasons;
        }
    }

    assert!(
        violations.is_empty(),
        "tabletop choice/briefing/space-reason invariant violations:\n{}",
        violations.into_iter().collect::<Vec<_>>().join("\n")
    );
    assert!(checked_panels > 0, "no decision panels explored");
    assert!(checked_subtitle_notes > 0, "no subtitle notes explored");
    assert!(checked_briefings > 0, "no choice briefings explored");
    assert!(
        checked_event_panels > 0,
        "no pending card 17 Event panels explored"
    );
    assert!(checked_space_reasons > 0, "no space reasons explored");
}
