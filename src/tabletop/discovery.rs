//! Foundation 2, "Engine authority": legal-action discovery stays complete for the
//! supported decision, even when presented hierarchically. In every Operation and Event, every
//! supported choice of a faction that the human plays must have a surface that presents it
//! (#757): the decision panel, a space's popover for a choice that names a space (it is chosen
//! on the map only, #171), a Profit tag, the transfer modal, or a piece popover in removal mode.
//! During Terror each refused choice must have one too, which says why.
#[path = "../../tests/support/explore.rs"]
mod explore;
use super::execution;
use super::{Action, Interface, briefing, choice, popover, status, transfer};
use crate::routes;
use crate::waiting_requests::{self, Asking};
use crate::{
    ActiveOperation, Choice, EventProgress, Faction, Game, Observation, Operation, Start, Transfer,
    TransferChoice, targets,
};

/// Where `choice` is presented in `view` beside the decision panel, or `None` when no such
/// surface offers it.
fn surface(view: &Observation, choice: &Choice) -> Option<&'static str> {
    let action = choice.action();
    let ui = Interface::default();
    // A choice that names a space is presented by that space's popover, which a click
    // or Enter opens where the space is choosable (#168): the chosen row with the one
    // button, or a refused row with its reason (#171, #180). The Twelve's popover selects a
    // removal by its groups' quantities.
    let quantities = popover::twelve_selected(view, choice);
    if let Some(space) = choice.space()
        && targets::space_targets(view)
            .is_some_and(|all| all.iter().any(|t| t.space == space && t.state.choosable()))
        && let Some(card) =
            popover::content(view, space, Some(quantities.as_deref().unwrap_or(action)))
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
    {
        return Some("map veil");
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
    // A piece returned to Available Forces, or a Casino that Syndicate closes in place.
    if let Some((space, group, n)) = choice.removal().or_else(|| choice.casino_closure())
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
                            .any(|r| r.lines.iter().any(|(_, l)| l.text == choice.explanation))
                    })))
        {
            return Some("piece popover (refused)");
        }
    }
    None
}

#[test]
fn every_choice_during_terror_has_a_surface() {
    use std::collections::BTreeSet;
    let mut missing = BTreeSet::new();
    let mut seen = BTreeSet::new();
    // Whose Terror it is and each kind of surface, and what no surface presents.
    type Found = (BTreeSet<&'static str>, BTreeSet<String>);
    let read = |(seen, missing): &mut Found, game: &Game| {
        let view = game.observe();
        let Some(terror) = &view.terror else {
            return;
        };
        // `every_supported_choice_of_the_humans_factions_has_a_surface` reads what stands where
        // while a request waits.
        if matches!(view.transfer, Some(Transfer::Authorizing { .. })) {
            return;
        }
        let ui = Interface::default();
        for choice in (view.choices.iter()).filter(|c| c.owner == terror.faction) {
            // A refused row pins too, and its commit then says why.
            let row = || {
                let rows = choice::rows_and_pieces(&view, &ui);
                (rows.iter().any(|row| row.id == choice.id)).then_some("refused row")
            };
            let place = if choice.supported {
                presented(&view, &ui, choice)
            } else {
                row().or_else(|| surface(&view, choice))
            };
            match place {
                Some(place) => seen.extend([terror.faction.name(), place]),
                None => drop(missing.insert(format!(
                    "{} ({}, supported {}, remedies {:?}): {}",
                    choice.action(),
                    choice.label,
                    choice.supported,
                    choice.remedies,
                    choice.explanation
                ))),
            }
        }
    };
    for (chunk_seen, chunk_missing) in read_every_state(read) {
        seen.extend(chunk_seen);
        missing.extend(chunk_missing);
    }
    assert!(
        missing.is_empty(),
        "no surface presents:\n{}",
        missing.into_iter().collect::<Vec<_>>().join("\n")
    );
    // Each kind of surface was exercised, so none passes vacuously.
    for met in [
        "26July",
        "Directorio",
        "pinned panel row",
        "refused row",
        "space popover",
        "space popover (refused)",
        "map veil",
        "transfer modal control",
        "transfer modal amount",
        "piece popover",
        "piece popover (refused)",
    ] {
        assert!(seen.contains(met), "{met} was never met");
    }
}

/// Checks tabletop choice-panel, briefing, and space-tag invariants across every
/// state reached by `explore::all_explored()` (explored card 17 states and reached
/// card 18 openings) and every position of `explore::shuffled()` (random games of any
/// cards), without launching Vulkan (#500 retrospective):
/// - explicit subtitle and subtitle-note line counts (`lines().count()`) never
///   overlap the first panel line, result list, pending withdrawal or option row, with the
///   human playing every faction and with an agent deciding (#560);
/// - every option of the panel has a row, or for enemy pieces and Cash transfers a place in their
///   lines (`choice::options_without_a_row`), with the human
///   playing every faction, as in every check here that does not name another seating
///   (#560);
/// - every option row and enemy piece in `choice::rows_and_pieces` and every Cash transfer below
///   them (supported and unsupported) of a briefing-tag choice panel resolves to `Some(briefing)`;
/// - pending card 17 Events never emit Construct panel lines or Construct briefing
///   rules (`3.3.5`);
/// - every emitted `space_reasons` entry fits strictly on one row of the space tag,
///   including one step past each choice `explore::pruned_openers` returns (#548's
///   retrospective);
/// - a decision panel with no option rows and no Cash transfers never labels its
///   unpinned commit "Click an option …" (#545 retrospective);
/// - every option row, offered or refused, fits on one line without
///   overlapping its status pill, and so does the commit button that pinning it shows
///   (`choice::check_panel_row_and_commit_fit`, #550 retrospective, #755);
/// - sibling choices in the same space (or both panel choices) never share an identical
///   `(label, explanation)` pair (#550 retrospective), and two Cash transfers never share a
///   label (#824);
/// - every choosable space popover's subtitle and committing buttons fit inside the
///   popover card (`popover::check_card_fit`, #551 retro);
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
        popovers_checked: usize,
        operation_menu_actions: std::collections::BTreeSet<&'static str>,
        special_activities_named: std::collections::BTreeSet<&'static str>,
    }

    let mut violations = std::collections::BTreeSet::new();
    let mut totals = Batch::default();

    let check_surface_isolation = |start: &str,
                                   step: &str,
                                   view: &Observation,
                                   batch: &mut Batch,
                                   ok_popovers: &mut std::collections::HashSet<(
        String,
        Vec<String>,
    )>| {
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
            // A transfer's row names both pieces and the Cash, so no two read alike without
            // the briefing (#824).
            let said = if crate::game::cash_transfer::is_transfer(c.action()) {
                ""
            } else {
                c.explanation.as_str()
            };
            if !seen_choices.insert((surface, c.label.as_str(), said)) {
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
    };

    let explored = explore::all_explored().map(|explored| {
        (
            explored.start,
            explored.nodes.iter().map(|n| &n.game).collect(),
        )
    });
    let shuffled: Vec<&Game> = explore::shuffled().iter().collect();
    for (start, games) in explored.chain([("shuffled game", shuffled)]) {
        let found = explore::parallel_chunks(
            &games,
            || {
                (
                    Batch::default(),
                    std::collections::HashSet::<String>::new(),
                    std::collections::HashSet::<(String, Vec<String>)>::new(),
                )
            },
            |(batch, ok_reasons, ok_popovers), _, game| {
                let view = game.observe();

                // This state's reasons, then those one step past each pruned opener, such
                // as opening Subvert or Infiltrate, which the graph does not follow (#548's
                // retrospective).
                let mut reasons: Vec<_> = view
                    .space_reasons
                    .iter()
                    .map(|sr| ("here", sr.clone()))
                    .collect();
                for choice in explore::pruned_openers(&view) {
                    let mut after = Game::clone(game);
                    after
                        .submit(choice.owner, view.revision, &choice.id)
                        .unwrap_or_else(|e| panic!("{start}: pruned {}: {e}", choice.id));
                    let action = choice.action();
                    let after_view = after.observe();
                    check_surface_isolation(start, action, &after_view, batch, ok_popovers);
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

                check_surface_isolation(start, "here", &view, batch, ok_popovers);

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
                let note = choice::subtitle_note(&view);
                if note.is_some() {
                    batch.subtitle_notes += 1;
                }
                let panel_text = choice::panel_lines(&view);
                // The option rows, the enemy pieces above them (#846), and the Cash transfers below
                // them (#821, #801).
                let block = choice::transfers(&view, &Interface::default());
                let rows: Vec<&Choice> = choice::rows_and_pieces(&view, &Interface::default())
                    .into_iter()
                    .chain(block.iter().flat_map(|block| block.all_choices()))
                    .collect();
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
                        let subtitle = choice::panel_subtitle(&view, executor, agent);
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
                            && !registry.iter().any(|a| a.menu == Some(action))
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

                for option in &rows {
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
                            }
                        }
                }
            },
        );

        for (batch, _, _) in found {
            violations.extend(batch.violations);
            totals.panels += batch.panels;
            totals.subtitle_notes += batch.subtitle_notes;
            totals.briefings += batch.briefings;
            totals.event_panels += batch.event_panels;
            totals.space_reasons += batch.space_reasons;
            totals.popovers_checked += batch.popovers_checked;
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
    assert!(totals.popovers_checked > 0, "no space popovers explored");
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
            replay(routes::HAVANA_TIE.seed, routes::HAVANA_TIE.before("event")),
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
        (
            "card 22 Directorio 2nd Eligible after Syndicate's Pass",
            22,
            Faction::Directorio,
            replay(
                routes::CARDS_17_TO_22.seed,
                routes::CARDS_17_TO_22.decisions,
            ),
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
}

/// Only unbuilt Events have the inspection button (#799, #807).
fn unbuilt(row: &Choice) -> bool {
    row.action().starts_with("event") && row.explanation.contains("This build does not play")
}

/// The pill and the button that `CHOICE.md` ("Refused rows") gives the refused row of a
/// choice that this build plays; `None` for a choice it does not list. It reads what the rules
/// publish in words, and never the reason they publish beside them.
fn words_of_a_played_refusal(view: &Observation, row: &Choice) -> Option<(&'static str, String)> {
    let remedy = || row.remedies.first().cloned().unwrap_or_default();
    let transfer = remedy() == "Request a Resource transfer";
    let unavailable = |name: &str| ("UNAVAILABLE", format!("{name} is unavailable"));
    let of_limited = row.explanation.contains("A Limited Operation takes no");
    Some(match row.action() {
        // Nothing is paid for in a Launder's free Operation, and a space that is paid for before
        // it comes first (#806, #807).
        "paid-rally:finish" | "end-assault" | "train:finish" | "end-construct"
        | "attack:finish"
            if remedy().ends_with(" first") && !remedy().starts_with("Pay") =>
        {
            ("NOT YET", remedy())
        }
        "syndicate:limited-operation" if row.refusal == Some(crate::Refusal::Rules) => {
            unavailable("Construct")
        }
        "launder" if row.explanation.contains("has paid nothing for Garrison") => {
            ("PAY FIRST", "Pay for Garrison first".into())
        }
        "launder" if row.explanation.contains("has paid nothing") => {
            ("PAY FIRST", "Pay for one space first".into())
        }
        "launder" => unavailable("Launder"),
        "paid-rally:finish" | "end-assault" | "train:finish" | "end-construct"
        | "attack:finish" => ("PAY FIRST", "Pay for one space first".into()),
        _ if transfer => ("NEED FUNDS", remedy()),
        "terror:finish" if remedy().is_empty() => unavailable("Finish Terror"),
        "terror:finish" => ("NOT YET", remedy()),
        "march:finish" if row.explanation.starts_with("Choose a moving group") => {
            ("NOT YET", "Plan a March group".into())
        }
        "march:finish" | "march:resolve-plan" if remedy() == "Remove a planned move" => {
            ("NOT YET", remedy())
        }
        "government:transport"
        | "government:air-strike"
        | "government:reprisal"
        | "syndicate:profit"
        | "syndicate:muscle"
        | "syndicate:bribe" => ("NOT YET", "Choose an Operation first".into()),
        "directorio:subvert" => ("NOT YET", "Choose Rally or March".into()),
        "attack" | "directorio:attack" | "attack:ambush" | "directorio:ambush"
            if row.refusal == Some(crate::Refusal::NoSpace) =>
        {
            ("UNAVAILABLE", "No space for Attack".into())
        }
        "syndicate:march" | "syndicate:terror"
            if row.refusal == Some(crate::Refusal::NoGuerrilla) =>
        {
            ("UNAVAILABLE", "No Guerrilla on the map".into())
        }
        "terror" | "directorio:terror" | "syndicate:terror" | "terror:kidnap"
            if row.refusal == Some(crate::Refusal::NoSpace) =>
        {
            ("UNAVAILABLE", "No space for Terror".into())
        }
        "attack:ambush" | "directorio:ambush"
            if of_limited
                || view
                    .launder
                    .as_ref()
                    .is_some_and(|l| l.phase == crate::LaunderPhase::Done)
                || row.explanation.contains(" Underground ") && remedy().is_empty() =>
        {
            unavailable("Ambush")
        }
        "attack:ambush" if view.attack.is_some() => ("NOT YET", "Ambush in another space".into()),
        "directorio:ambush" => ("WITH ATTACK", "Choose Attack and pay for a space".into()),
        "attack:place" => ("NOT YET", "Return a Guerrilla from the map".into()),
        // R 3.3.3 keeps a Casino and a Base until what stands before them is gone.
        kept if kept.starts_with("attack:remove:") => match remedy() {
            first if !first.is_empty() => ("NOT YET", first),
            // R 3.1: a second piece is another faction's only once the first one's has none left.
            _ if row.explanation.contains(" has another piece there. ") => {
                let first = row.explanation.split(" has another").next().unwrap();
                ("UNAVAILABLE", format!("{first}'s pieces come first"))
            }
            _ if kept.ends_with("casino") => ("UNAVAILABLE", "The Casino is safe".into()),
            _ => ("UNAVAILABLE", "The Base comes last".into()),
        },
        "directorio:assassinate" if remedy() == "Choose Terror" => ("NOT YET", remedy()),
        "directorio:assassinate" => unavailable("Assassinate"),
        "air-strike" | "reprisal" if row.explanation.contains("does not accompany Train") => {
            let back = "Go back and choose Garrison, Sweep or Assault";
            // A Limited Train or a paid one has no way back to name.
            match remedy() {
                named if named == back => ("UNAVAILABLE", named),
                _ if row.action() == "reprisal" => unavailable("Reprisal"),
                _ => unavailable("Air Strike"),
            }
        }
        "transport" if of_limited => unavailable("Transport"),
        "air-strike" => unavailable("Air Strike"),
        "reprisal" => unavailable("Reprisal"),
        "subvert" if of_limited => unavailable("Subvert"),
        "infiltrate" if of_limited => unavailable("Infiltrate"),
        "muscle" => unavailable("Muscle"),
        "bribe" => unavailable("Bribe"),
        "profit" => ("UNAVAILABLE", "Profit is unavailable now".into()),
        "train:followup:civic-action" => unavailable("Conduct Civic Action"),
        "train:civic:step" => unavailable("Civic Action step"),
        "train:followup:base" => unavailable("Replace 2 cubes for Base"),
        side if side.starts_with("profit:side:") => {
            let current = view.profit.as_ref()?.side?;
            if side == current.action() {
                ("CHOSEN", "Profit is on this side".into())
            } else if side == crate::ProfitSide::Place.action() {
                unavailable("Place Cash")
            } else {
                unavailable("Close")
            }
        }
        // The exact words that stood before #755.
        "rally:infiltrate" => ("DURING RALLY", "Choose Rally first".into()),
        "march:infiltrate" if row.refusal == Some(crate::Refusal::NoGuerrilla) => {
            ("UNAVAILABLE", "No Guerrilla on the map".into())
        }
        "march:infiltrate" => ("DURING MARCH", "Choose March first".into()),
        "attack:ambush" => ("DURING ATTACK", "Select an Attack space first".into()),
        "terror:kidnap" if row.explanation.contains("No qualifying Kidnap space") => {
            unavailable("Kidnap")
        }
        "terror:kidnap" => (
            "OFFERED ONCE TERROR IS CHOSEN",
            "Kidnap is offered once Terror is chosen".into(),
        ),
        "sweep:commit" if view.sweep.as_ref()?.destinations.is_empty() => {
            ("SELECT", "Select a space first".into())
        }
        "muscle:commit" => (
            "CHOOSE FIRST",
            match view.muscle.as_ref()?.from.is_empty() {
                true => "Choose cubes on the map first".into(),
                false => "Choose other cubes first".into(),
            },
        ),
        "bribe:commit" => ("CHOOSE FIRST", "Choose a second piece first".into()),
        "profit:commit" => (
            "CHOOSE FIRST",
            match view.profit.as_ref()?.side? {
                crate::ProfitSide::Close => "Choose a +3 tag on the map first".into(),
                crate::ProfitSide::Place => "Choose a holder on the map first".into(),
            },
        ),
        "fangio:shaded:commit" => {
            let fangio = view.fangio_shaded.as_ref()?;
            match (fangio.obsolete.is_empty(), fangio.max_effects) {
                (false, _) => (
                    "UPDATE FIRST",
                    "Replace or remove obsolete selection".into(),
                ),
                (true, 1) => ("CHOOSE FIRST", "Choose a Casino space first".into()),
                (true, _) => ("CHOOSE FIRST", "Choose 2 Casino spaces first".into()),
            }
        }
        _ => return None,
    })
}

/// The refused rows met so far: the card, the choice, whether this build plays it, and its
/// words as drawn, each with what is wrong with it, if anything.
type RefusedRows = std::collections::BTreeMap<(u8, String, bool, String), Option<String>>;

/// Adds the refused rows and enemy pieces of `view`'s decision panel to `rows`. A piece has no pill.
fn read_refused_rows(rows: &mut RefusedRows, view: &Observation) {
    if !execution::decision_panel(view) {
        return;
    }
    let mut ui = Interface::default();
    for row in choice::rows_and_pieces(view, &Interface::default()) {
        let stated = (row.supported, row.refusal);
        assert!(
            row.supported == row.refusal.is_none(),
            "{}: {stated:?}",
            row.id
        );
        if row.supported {
            continue;
        }
        ui.choice.pinned = Some(row.action().to_owned());
        let piece = row.enemy.is_some();
        let pill = (choice::row_presentation(view, row).1).filter(|_| !piece);
        let button = choice::commit_label(view, &ui);
        let played = !unbuilt(row);
        let drawn = format!("{pill:?} {button:?}");
        let right = if played {
            words_of_a_played_refusal(view, row)
                .is_some_and(|(right, words)| (piece || pill == Some(right)) && button == words)
        } else {
            pill == Some("INSPECT") && button == "Not built yet"
        };
        let key = (view.current_card, row.action().to_owned(), played, drawn);
        let wrong = (!right).then(|| format!("{} {:?}", row.explanation, row.remedies));
        let known = rows.entry(key).or_default();
        if known.is_none() {
            *known = wrong;
        }
    }
}

/// Reads every state of `explore::all_explored()`; after card 17, where that graph stops,
/// the states along the named routes and up to two offered choices off them; and every card
/// of a shuffled deck while each faction Passes (#789). Returns what each reader found.
fn read_every_state<T: Default + Send>(read: impl Fn(&mut T, &Game) + Sync) -> Vec<T> {
    let mut found: Vec<T> = explore::all_explored()
        .flat_map(|explored| {
            explore::parallel_chunks(&explored.nodes, T::default, |found, _, node| {
                read(found, &node.game);
            })
        })
        .collect();
    let mut later = T::default();
    // The fewest steps off a route at which each state was met: one met nearer a later point
    // of a route is followed again from there.
    let mut met = std::collections::HashMap::new();
    for route in routes::ROUTES {
        let mut game = Game::opening_with_seed(route.seed);
        for action in route.decisions {
            game.apply(action).unwrap();
            if game.observe().current_card == 17 {
                continue;
            }
            let mut reached = vec![game.clone()];
            for steps_off in 0..=2 {
                reached.retain(|game| {
                    let fewest = met.entry(explore::key(game)).or_insert(usize::MAX);
                    let nearer = steps_off < *fewest;
                    *fewest = steps_off.min(*fewest);
                    nearer
                });
                let mut next = vec![];
                for game in &reached {
                    read(&mut later, game);
                    if steps_off == 2 {
                        continue;
                    }
                    let view = game.observe();
                    for choice in view.choices.iter().filter(|c| c.supported) {
                        let mut after = game.clone();
                        after
                            .submit(choice.owner, view.revision, &choice.id)
                            .unwrap_or_else(|e| panic!("{}: {e}", choice.id));
                        next.push(after);
                    }
                }
                reached = next;
            }
        }
    }
    for seed in 0..2 {
        let mut game = Start::standard(seed).game().unwrap();
        while !game.ended() {
            read(&mut later, &game);
            let view = game.observe();
            let choice = view.choices.iter().find(|choice| choice.supported).unwrap();
            let choice = view
                .choices
                .iter()
                .find(|choice| Faction::from_pass_action(choice.action()).is_some())
                .unwrap_or(choice);
            game.submit(choice.owner, view.revision, &choice.id)
                .unwrap();
        }
        read(&mut later, &game);
    }
    found.push(later);
    found
}

/// Before Rally has paid for a space, with every Guerrilla of Syndicate's in Las Villas and no
/// Casino: Activating one of them leaves Rally no space to pay for, and removing another beside it
/// gives it one (local policy, #559). None of the explored states has such a Bribe.
fn a_bribe_that_owes_a_second_piece() -> Observation {
    let mut start = Start::standard(1);
    // Ambassador Smith prints Syndicate first.
    start.current_card = 40;
    start.draw_deck.retain(|card| *card != 40);
    for space in &mut start.spaces {
        space.pieces.retain(|g| g.faction != Faction::Syndicate);
        if space.id == "las-villas" {
            space.pieces.push(crate::Group {
                faction: Faction::Syndicate,
                kind: crate::Kind::Guerrilla,
                state: crate::State::Underground,
                count: 6,
            });
        }
    }
    let mut game = start.game().unwrap();
    for action in [
        "syndicate:rally",
        "bribe",
        "bribe:flip:las-villas:syndicate-underground",
    ] {
        explore::choose(&mut game, action);
    }
    game.observe()
}

/// #755: a refused row of the decision panel says why in the words its refusal has: INSPECT
/// and "Not built yet" exactly where this build does not play the choice,
/// NEED FUNDS exactly where the rules name a Resource transfer first, PAY FIRST on the
/// Finish of a Rally, Construct, Assault or Train that has paid for nothing, and every other
/// row as `words_of_a_played_refusal` lists it. Read in the states of `read_every_state` and of
/// `a_bribe_that_owes_a_second_piece`. On
/// other cards than 17 each row and button also keeps to one line, as
/// `choice_panel_briefing_and_space_reason_invariants_hold_across_explored_states` checks in
/// the explored states.
#[test]
fn a_refused_row_says_why_in_every_explored_decision_panel() {
    let mut rows = RefusedRows::new();
    for found in read_every_state(|rows: &mut RefusedRows, game| {
        let view = game.observe();
        read_refused_rows(rows, &view);
        if view.current_card != 17 {
            let unfit = choice::check_panel_row_and_commit_fit(&view);
            assert!(unfit.is_empty(), "card {}: {unfit:?}", view.current_card);
        }
    }) {
        for (key, wrong) in found {
            let known = rows.entry(key).or_default();
            if known.is_none() {
                *known = wrong;
            }
        }
    }
    let owing = a_bribe_that_owes_a_second_piece();
    read_refused_rows(&mut rows, &owing);
    assert_eq!(choice::check_panel_row_and_commit_fit(&owing), [""; 0]);

    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|((card, action, played, drawn), wrong)| {
            let wrong = wrong.as_ref()?;
            let played = if *played { "played" } else { "not played" };
            Some(format!(
                "card {card} `{action}` ({played}) reads {drawn}: {wrong}"
            ))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} refused rows read wrongly:\n{}",
        wrong.len(),
        wrong.join("\n")
    );

    // The refused rows, of those `words_of_a_played_refusal` lists, that the walk must meet, by
    // their buttons.
    let reads = |card: u8, action: &str, words: &str| {
        rows.keys().any(|(c, a, played, drawn)| {
            *c == card && a == action && *played && drawn.ends_with(&format!("{words:?}"))
        })
    };
    for (card, met) in [
        (
            17,
            &[
                ("air-strike", "Request a Resource transfer"),
                ("air-strike", "Air Strike is unavailable"),
                (
                    "air-strike",
                    "Go back and choose Garrison, Sweep or Assault",
                ),
                ("attack:ambush", "Select an Attack space first"),
                ("attack:finish", "Pay for one space first"),
                ("attack:remove:syndicate:open-casino", "The Casino is safe"),
                ("bribe", "Bribe is unavailable"),
                ("directorio:ambush", "Choose Attack and pay for a space"),
                ("directorio:assassinate", "Assassinate is unavailable"),
                ("directorio:subvert", "Choose Rally or March"),
                ("terror:finish", "Resolve Terror in one space"),
                ("end-assault", "Pay for one space first"),
                ("end-construct", "Pay for one space first"),
                ("garrison:commit-moves", "Request a Resource transfer"),
                ("government:air-strike", "Choose an Operation first"),
                ("government:reprisal", "Choose an Operation first"),
                ("government:transport", "Choose an Operation first"),
                ("infiltrate", "Request a Resource transfer"),
                ("march:finish", "Request a Resource transfer"),
                ("march:finish", "Plan a March group"),
                ("march:infiltrate", "Choose March first"),
                ("muscle", "Muscle is unavailable"),
                ("muscle:commit", "Choose cubes on the map first"),
                ("paid-rally:finish", "Pay for one space first"),
                ("profit", "Profit is unavailable now"),
                ("profit:commit", "Choose a holder on the map first"),
                ("profit:side:place", "Profit is on this side"),
                ("rally:infiltrate", "Choose Rally first"),
                ("remove", "Request a Resource transfer"),
                ("reprisal", "Request a Resource transfer"),
                ("reprisal", "Go back and choose Garrison, Sweep or Assault"),
                ("reprisal", "Reprisal is unavailable"),
                ("subvert", "Subvert is unavailable"),
                ("sweep:commit", "Request a Resource transfer"),
                ("sweep:commit", "Select a space first"),
                ("syndicate:bribe", "Choose an Operation first"),
                ("syndicate:muscle", "Choose an Operation first"),
                ("syndicate:profit", "Choose an Operation first"),
                ("terror:kidnap", "Kidnap is offered once Terror is chosen"),
                ("train:finish", "Pay for one space first"),
                (
                    "train:followup:civic-action",
                    "Conduct Civic Action is unavailable",
                ),
                ("transport", "Request a Resource transfer"),
                ("transport", "Transport is unavailable"),
            ][..],
        ),
        (
            18,
            &[
                ("end-assault", "Pay for one space first"),
                ("end-construct", "Pay for one space first"),
                ("remove", "Request a Resource transfer"),
            ],
        ),
        (
            19,
            &[
                ("paid-rally:finish", "Pay for one space first"),
                ("remove", "Request a Resource transfer"),
                ("terror:kidnap", "No space for Terror"),
            ],
        ),
        (
            20,
            &[
                ("end-construct", "Pay for one space first"),
                ("profit:commit", "Choose a holder on the map first"),
                ("profit:side:place", "Profit is on this side"),
            ],
        ),
        (
            21,
            &[
                ("fangio:shaded:commit", "Choose 2 Casino spaces first"),
                ("paid-rally:finish", "Pay for one space first"),
            ],
        ),
        (
            22,
            &[
                ("end-construct", "Pay for one space first"),
                ("paid-rally:finish", "Pay for one space first"),
                ("remove", "Request a Resource transfer"),
            ],
        ),
        (40, &[("bribe:commit", "Choose a second piece first")]),
    ] {
        for (action, words) in met {
            assert!(
                reads(card, action, words),
                "card {card}: no refused `{action}` reads {words:?}"
            );
        }
    }
}

/// #821: in random games in which Syndicate places Cash three times in four that it can, the
/// decision panel ends above the seat cards wherever it lists Cash transfers, with the human
/// playing every faction and with an agent deciding.
#[test]
fn the_panel_ends_above_the_seat_cards_while_cash_builds_up() {
    // The last five reach 4 holders, which few games do.
    let seeds: Vec<u64> = (0..64).chain([157, 320, 332, 373, 376]).collect();
    let played = explore::parallel(&seeds, |_, &seed| {
        let mut game = Start::standard(1000 + seed).game().unwrap();
        let mut picks = explore::Picks(seed);
        let (mut panels, mut wrong) = ([0; 5], vec![]);
        for _ in 0..400 {
            let view = game.observe();
            let holders: usize = view.spaces.iter().map(|space| space.cash.len()).sum();
            if execution::decision_panel(&view) {
                for ui in [Interface::default(), agent_plays(view.owner)] {
                    if choice::transfers(&view, &ui).is_none() {
                        continue;
                    }
                    panels[holders] += 1;
                    if let Some(extents) = choice::over_the_seat_cards(&view, &ui) {
                        wrong.push(format!(
                            "seed {seed}, revision {}, {:?}, {holders} holders: {extents}",
                            view.revision, view.operation
                        ));
                    }
                }
            }
            let offered = |start: &str| {
                let choices = view.choices.iter().filter(|choice| choice.supported);
                let starts = choices.filter(|choice| choice.action().starts_with(start));
                let found: Vec<&str> = starts.map(Choice::action).collect();
                (!found.is_empty()).then_some(found)
            };
            let wanted = [
                "profit:place",
                "profit",
                "syndicate:construct",
                "syndicate:rally",
            ];
            let places = wanted.iter().find_map(|start| offered(start));
            let action = match places {
                Some(places) if picks.below(4) > 0 => places[picks.below(places.len())].to_owned(),
                _ => match explore::pick_any(&view, &mut picks) {
                    Some(action) => action,
                    None => break,
                },
            };
            explore::choose(&mut game, &action);
        }
        (panels, wrong)
    });
    let mut listed = [0; 5];
    let mut wrong = vec![];
    for (panels, found) in played {
        listed
            .iter_mut()
            .zip(panels)
            .for_each(|(all, one)| *all += one);
        wrong.extend(found);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(listed[4] > 0, "no game has 4 holders: {listed:?}");
}

/// The refused rows that this build plays, each with its pill and with whether a Resource
/// transfer would pay for it, and a state's revision and card.
type Payable = std::collections::BTreeMap<(String, Option<&'static str>, bool), (u64, u8)>;

/// Adds the refused rows of `game`'s decision panel. Whether a transfer would pay is found
/// by paying: the deciding faction gets the most that each giver may be asked for, and the
/// same choice is then offered or not.
fn read_what_a_transfer_pays(rows: &mut Payable, game: &Game) {
    let view = game.observe();
    if !execution::decision_panel(&view) {
        return;
    }
    let refused: Vec<&Choice> = choice::rows_and_pieces(&view, &Interface::default())
        .into_iter()
        .filter(|row| row.enemy.is_none())
        .filter(|row| !row.supported)
        .filter(|row| !unbuilt(row))
        .collect();
    if refused.is_empty() {
        return;
    }
    let mut asking = game.clone();
    let after = asking.apply("transfer").is_ok().then(|| {
        let mut most = [0; 4];
        for choice in &asking.observe().choices {
            if let Some(crate::TransferChoice::Ask { giver, amount }) = choice.transfer() {
                most[giver.index()] = amount.max(most[giver.index()]);
            }
        }
        let mut funded = game.clone();
        for (held, given) in funded.resources.iter_mut().zip(most) {
            *held -= given;
        }
        let given: u16 = most.into_iter().map(u16::from).sum();
        let own = &mut funded.resources[view.owner.index()];
        *own = u8::try_from((u16::from(*own) + given).min(49)).unwrap();
        funded.observe()
    });
    for row in refused {
        let pays = after.as_ref().is_some_and(|after| {
            after
                .choices
                .iter()
                .any(|c| c.supported && c.action() == row.action())
        });
        let pill = choice::row_presentation(&view, row).1;
        rows.entry((row.action().to_owned(), pill, pays))
            .or_insert((view.revision, view.current_card));
    }
}

/// #755: NEED FUNDS stands on a refused row exactly where a Resource transfer would pay for
/// the choice. Read in the states of `read_every_state`.
#[test]
fn need_funds_stands_exactly_where_a_transfer_would_pay() {
    let mut rows = Payable::new();
    read_every_state(read_what_a_transfer_pays)
        .into_iter()
        .for_each(|found| rows.extend(found));
    let wrong: Vec<_> = rows
        .iter()
        .filter(|((_, pill, pays), _)| (*pill == Some("NEED FUNDS")) != *pays)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    for action in [
        "air-strike",
        "garrison:commit-moves",
        "infiltrate",
        "march:finish",
        "remove",
        "reprisal",
        "sweep:commit",
        "transport",
    ] {
        let paid = (action.to_owned(), Some("NEED FUNDS"), true);
        assert!(
            rows.contains_key(&paid),
            "{action} never waits for a transfer"
        );
    }
}

/// Returns the pieces in `space` that `matching` picks to Available Forces, for a prepared
/// position.
fn return_pieces(game: &mut Game, space: &str, matching: impl Fn(&crate::Group) -> bool) {
    let held = &mut game
        .spaces
        .iter_mut()
        .find(|s| s.id == space)
        .unwrap()
        .pieces;
    let (returned, kept) = std::mem::take(held).into_iter().partition(matching);
    *held = kept;
    let returned: Vec<crate::Group> = returned;
    for group in returned {
        let pile = game
            .available
            .iter_mut()
            .find(|pile| (pile.faction, pile.kind) == (group.faction, group.kind))
            .unwrap();
        pile.count += group.count;
    }
}

/// Moves one `faction` Guerrilla from Available Forces to `space`, for a prepared position.
fn place_guerrilla(game: &mut Game, space: &str, faction: Faction, state: crate::State) {
    let pile = game
        .available
        .iter_mut()
        .find(|pile| (pile.faction, pile.kind) == (faction, crate::Kind::Guerrilla))
        .unwrap();
    pile.count -= 1;
    let held = &mut game
        .spaces
        .iter_mut()
        .find(|s| s.id == space)
        .unwrap()
        .pieces;
    held.push(crate::Group {
        faction,
        kind: crate::Kind::Guerrilla,
        state,
        count: 1,
    });
}

/// #755: refused rows that `a_refused_row_says_why_in_every_explored_decision_panel` does not
/// meet with these words, and some it does, beside them. Most positions are played and then
/// given the Resources or pieces that refuse the row; the rest are played alone.
#[test]
fn a_refused_row_says_why_where_no_walk_goes() {
    use crate::{Kind, State};
    const TRANSFER: (&str, &str) = ("NEED FUNDS", "Request a Resource transfer");
    let played = |actions: &[&str]| {
        let mut game = Game::opening_with_seed(5);
        for action in actions {
            game.apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        game
    };
    // `faction` has `own` Resources, and each other faction `others`.
    let funds = |game: &mut Game, faction: Faction, own: u8, others: u8| {
        game.resources = [others; 4];
        game.resources[faction.index()] = own;
    };
    let reads = |game: &Game, at: &str, rows: &[(&str, (&str, &str))]| {
        let view = game.observe();
        assert_eq!(
            choice::check_panel_row_and_commit_fit(&view),
            [""; 0],
            "{at}"
        );
        for &(action, words) in rows {
            let row = choice::rows_and_pieces(&view, &Interface::default())
                .into_iter()
                .find(|row| row.action() == action)
                .unwrap_or_else(|| panic!("{at}: no row for {action}"));
            assert!(!row.supported, "{at}: {action} is offered");
            let mut ui = Interface::default();
            ui.choice.pinned = Some(action.to_owned());
            let pill = choice::row_presentation(&view, row).1.unwrap_or_default();
            let button = choice::commit_label(&view, &ui);
            assert_eq!((pill, button.as_str()), words, "{at}: {action}");
        }
    };

    // 26July opens Kidnap without Resources, since the roll would pay for its Terror. Cash that then
    // comes to the payer makes it a ransom, which brings none (R 4.3.3).
    let mut blocked = Game::opening();
    blocked.resources[Faction::M26.index()] = 0;
    let city = blocked
        .spaces
        .iter_mut()
        .find(|s| s.id == "santiago")
        .unwrap();
    city.cash.push(crate::CashHolder {
        faction: Faction::M26,
        kind: Kind::Guerrilla,
        state: State::Underground,
        cash: 1,
    });
    for action in [
        "terror",
        "kidnap",
        "cash-transfer:santiago:26july:underground:1:to:government:police",
    ] {
        blocked.apply(action).unwrap();
    }
    reads(
        &blocked,
        "a ransom without Resources",
        &[(
            "kidnap:ransom",
            ("NEED FUNDS", "Request a Resource transfer"),
        )],
    );
    let mut rows = RefusedRows::new();
    read_refused_rows(&mut rows, &blocked.observe());
    assert!(rows.values().all(Option::is_none), "{rows:?}");

    // Without a Guerrilla: 26July at the opening, and Directorio.
    let no_guerrilla = ("UNAVAILABLE", "No Guerrilla on the map");
    let no_terror = ("UNAVAILABLE", "No space for Terror");
    let without_guerrillas = |actions: &[&str], faction: Faction| {
        let mut game = played(actions);
        let spaces: Vec<String> = game.spaces.iter().map(|space| space.id.clone()).collect();
        for space in &spaces {
            return_pieces(&mut game, space, |p| {
                (p.faction, p.kind) == (faction, Kind::Guerrilla)
            });
        }
        game
    };
    reads(
        &without_guerrillas(&[], Faction::M26),
        "26July has no Guerrilla on the map",
        &[
            ("march", no_guerrilla),
            ("march:infiltrate", no_guerrilla),
            ("terror", no_terror),
        ],
    );
    reads(
        &without_guerrillas(&["pass"], Faction::Directorio),
        "Directorio has no Guerrilla on the map",
        &[
            ("directorio:march", no_guerrilla),
            ("directorio:terror", no_terror),
        ],
    );
    // Syndicate at the opening has 0 Guerrillas on the map: March and Terror say NoGuerrilla.
    reads(
        &played(&["pass", "directorio:pass", "government:pass"]),
        "Syndicate has no Guerrilla on the map",
        &[
            ("syndicate:march", no_guerrilla),
            ("syndicate:terror", no_guerrilla),
        ],
    );
    // Syndicate with only an Active Guerrilla: Limited Terror says NoSpace, ordinary Terror opens
    // and removal waits for Bribe to flip it Underground while Finish stays unavailable.
    let mut syn_active = played(&["pass", "directorio:pass", "government:pass"]);
    place_guerrilla(
        &mut syn_active,
        "ec-pinar-la-habana",
        Faction::Syndicate,
        State::Active,
    );
    syn_active.apply("syndicate:terror").unwrap();
    reads(
        &syn_active,
        "Syndicate ordinary Terror with only an Active Guerrilla",
        &[
            ("remove", ("NOT YET", "Bribe a Guerrilla Underground first")),
            (
                "terror:finish",
                ("UNAVAILABLE", "Finish Terror is unavailable"),
            ),
        ],
    );
    let mut syn_limited_active = played(&[
        "rally",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
        "directorio:pass",
        "government:pass",
    ]);
    place_guerrilla(
        &mut syn_limited_active,
        "ec-pinar-la-habana",
        Faction::Syndicate,
        State::Active,
    );
    reads(
        &syn_limited_active,
        "Syndicate Limited Terror with only an Active Guerrilla",
        &[("syndicate:terror", no_terror)],
    );

    // No space to Rally in (#818): every City and Province at Active Support. Subvert can still
    // give Directorio one while it Controls Camagüey Province.
    let no_space = ("UNAVAILABLE", "No space to Rally in");
    let supported = |mut game: Game| {
        let rallied = game.spaces.iter_mut();
        rallied
            .filter(|space| space.terrain != crate::Terrain::EconomicCenter)
            .for_each(|space| space.support = 2);
        game
    };
    reads(
        &supported(played(&[])),
        "26July has no space to Rally in",
        &[("rally", no_space), ("rally:infiltrate", no_space)],
    );
    reads(
        &supported(without_guerrillas(&["pass"], Faction::Directorio)),
        "Directorio has no space to Rally in",
        &[("directorio:rally", no_space)],
    );
    reads(
        &supported(played(&["pass", "directorio:rally"])),
        "Subvert can give Directorio a space",
        &[("remove", ("NOT YET", "Subvert a Province first"))],
    );

    // No space for Construct (#834): not a piece on the map.
    let mut empty = played(&["pass", "directorio:pass", "government:pass"]);
    let spaces: Vec<String> = empty.spaces.iter().map(|space| space.id.clone()).collect();
    for space in &spaces {
        return_pieces(&mut empty, space, |_| true);
    }
    reads(
        &empty,
        "nobody Controls a space for Construct",
        &[(
            "syndicate:construct",
            ("UNAVAILABLE", "No space for Construct"),
        )],
    );

    // March: a plan that costs too much, by who could pay for it.
    let march = &["pass", "directorio:march"];
    let one = &[
        "march:origin:camaguey-province",
        "march:destination:oriente",
        "march:group:1:0",
    ];
    let two = &[
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:2:0",
    ];
    let remove_move = ("NOT YET", "Remove a planned move");
    let no_march = ("UNAVAILABLE", "Finish March is unavailable");
    let mut game = played(&[&march[..], one, two].concat());
    funds(&mut game, Faction::Directorio, 0, 1);
    reads(
        &game,
        "a March of 2 that three givers can pay for",
        &[("march:finish", TRANSFER), ("march:resolve-plan", TRANSFER)],
    );
    funds(&mut game, Faction::Directorio, 0, 0);
    game.resources[Faction::Syndicate.index()] = 1;
    reads(
        &game,
        "a March of 2 with 1 Resource to be had",
        &[
            ("march:finish", remove_move),
            ("march:resolve-plan", remove_move),
        ],
    );
    game.apply("march:undo:0").unwrap();
    reads(
        &game,
        "the March of 1 that is left",
        &[("march:finish", TRANSFER), ("march:resolve-plan", TRANSFER)],
    );
    let mut game = played(&[&march[..], one].concat());
    funds(&mut game, Faction::Directorio, 0, 0);
    reads(
        &game,
        "a March of 1 that a free move could replace",
        &[
            ("march:finish", remove_move),
            ("march:resolve-plan", remove_move),
        ],
    );
    for action in [
        "march:undo:0",
        "march:origin:camaguey-province",
        "march:destination:ec-las-villas-camaguey",
        "march:group:1:0",
        "march:finish",
    ] {
        game.apply(action).unwrap();
    }
    let mut game = played(&[&march[..], one, &["march:resolve-plan"], two].concat());
    funds(&mut game, Faction::Directorio, 0, 0);
    reads(
        &game,
        "a second March of 1, after a first has moved",
        &[
            ("march:finish", remove_move),
            (
                "march:resolve-plan",
                ("UNAVAILABLE", "Move groups before Subvert is unavailable"),
            ),
        ],
    );
    game.apply("march:undo:0").unwrap();
    game.apply("march:finish").unwrap();

    // Directorio's Guerrillas stand in Havana alone, whose only neighbor is a Province.
    let mut game = played(march);
    return_pieces(&mut game, "camaguey-province", |p| {
        p.faction == Faction::Directorio
    });
    funds(&mut game, Faction::Directorio, 0, 1);
    reads(
        &game,
        "no March planned, and none affordable without a transfer",
        &[
            ("march:finish", ("NOT YET", "Plan a March group")),
            ("remove", TRANSFER),
        ],
    );
    funds(&mut game, Faction::Directorio, 0, 0);
    let no_remove = ("UNAVAILABLE", "Remove own pieces is unavailable");
    reads(
        &game,
        "no March planned, and none affordable",
        &[("march:finish", no_march), ("remove", no_remove)],
    );
    for action in two {
        game.apply(action).unwrap();
    }
    reads(
        &game,
        "the only March there is, and nobody to pay for it",
        &[("march:finish", no_march)],
    );

    // Directorio's Ambush, whose Attack nobody can pay for.
    let mut game = played(&["pass"]);
    funds(&mut game, Faction::Directorio, 0, 0);
    reads(
        &game,
        "nobody can pay for an Attack",
        &[(
            "directorio:ambush",
            ("UNAVAILABLE", "Ambush is unavailable"),
        )],
    );

    // Directorio's Terror and Assassinate: a Guerrilla of 26July's gives it a target in
    // Camagüey Province, where no Police stand.
    let mut game = played(&["pass"]);
    let assassinate = "directorio:assassinate";
    let refused = ("UNAVAILABLE", "Assassinate is unavailable");
    reads(
        &game,
        "no Terror could take Assassinate",
        &[(assassinate, refused)],
    );
    place_guerrilla(&mut game, "camaguey-province", Faction::M26, State::Active);
    reads(
        &game,
        "Terror as an Operation would offer Assassinate",
        &[(assassinate, ("NOT YET", "Choose Terror"))],
    );
    game.apply("directorio:terror").unwrap();
    game.clone().apply(assassinate).unwrap();
    funds(&mut game, Faction::Directorio, 0, 1);
    reads(
        &game,
        "Assassinate's Terror waits for a Resource",
        &[
            (assassinate, TRANSFER),
            ("terror:finish", ("NOT YET", "Resolve Terror in one space")),
        ],
    );
    funds(&mut game, Faction::Directorio, 0, 0);
    reads(
        &game,
        "nobody can pay for Directorio's Terror",
        &[
            (assassinate, refused),
            (
                "terror:finish",
                ("UNAVAILABLE", "Finish Terror is unavailable"),
            ),
            ("remove", no_remove),
        ],
    );

    // Government's Train: its follow-ups after a paid space.
    let mut game = played(&[
        "pass",
        "directorio:pass",
        "government:train",
        "train:select:santiago",
        "train:place:troops:add",
        "train:place:troops:add",
        "train:place:police:add",
        "train:place:police:add",
        "train:place:confirm",
    ]);
    let civic = "train:followup:civic-action";
    funds(&mut game, Faction::Government, 3, 1);
    reads(
        &game,
        "Civic Action waits for 1 Resource",
        &[(civic, TRANSFER)],
    );
    let mut nobody = game.clone();
    funds(&mut nobody, Faction::Government, 3, 0);
    reads(
        &nobody,
        "nobody can pay for Civic Action",
        &[(
            civic,
            ("UNAVAILABLE", "Conduct Civic Action is unavailable"),
        )],
    );
    funds(&mut game, Faction::Government, 4, 2);
    game.apply(civic).unwrap();
    game.apply("train:civic:space:santiago").unwrap();
    reads(
        &game,
        "another Civic Action step waits for a transfer",
        &[("train:civic:step", TRANSFER)],
    );
    funds(&mut game, Faction::Government, 0, 0);
    reads(
        &game,
        "nobody can pay for another Civic Action step",
        &[(
            "train:civic:step",
            ("UNAVAILABLE", "Civic Action step is unavailable"),
        )],
    );
    let mut game = played(&[
        "pass",
        "directorio:pass",
        "government:train",
        "train:select:camaguey-city",
        "train:place:confirm",
    ]);
    let bases =
        |group: &crate::Group| (group.faction, group.kind) == (Faction::Government, Kind::Base);
    let left = game.available.iter_mut().find(|g| bases(g)).unwrap();
    let mut base = left.clone();
    left.count = 0;
    base.count = 2;
    let havana = game.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    havana.pieces.push(base);
    reads(
        &game,
        "no Government Base is Available",
        &[(
            "train:followup:base",
            ("UNAVAILABLE", "Replace 2 cubes for Base is unavailable"),
        )],
    );

    // Garrison and Sweep, which nobody can pay for.
    let short = ("UNAVAILABLE", "Not enough Resources");
    for (operation, commit, words) in [
        ("government:garrison", "garrison:commit-moves", short),
        (
            "government:sweep",
            "sweep:commit",
            ("SELECT", "Select a space first"),
        ),
    ] {
        let mut game = played(&["pass", "directorio:pass", operation]);
        funds(&mut game, Faction::Government, 0, 0);
        reads(&game, operation, &[(commit, words), ("remove", short)]);
    }
    let mut game = played(&[
        "pass",
        "directorio:pass",
        "government:sweep",
        "sweep:dest:add:havana",
        "sweep:dest:add:santiago",
    ]);
    funds(&mut game, Faction::Government, 2, 0);
    reads(
        &game,
        "a Sweep of two spaces with Resources for one",
        &[("sweep:commit", ("NOT YET", "Remove a Sweep destination"))],
    );

    // Syndicate's Construct before its first payment: each Special Activity waits for it.
    let mut game = played(&[
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:construct",
    ]);
    funds(&mut game, Faction::Syndicate, 0, 5);
    reads(
        &game,
        "Construct waits for its cost",
        &[("muscle", TRANSFER), ("bribe", TRANSFER)],
    );
    // Profit waits for it only where closing brings in less: here one open Casino, for 3.
    let open_casino = |p: &crate::Group| (p.kind, p.state) == (Kind::Casino, State::Open);
    let open: Vec<String> = game
        .spaces
        .iter()
        .filter(|space| space.pieces.iter().any(open_casino))
        .map(|space| space.id.clone())
        .collect();
    for space in &open {
        return_pieces(&mut game, space, open_casino);
    }
    let pile = game.available.iter_mut().find(|p| p.kind == Kind::Casino);
    let pile = pile.unwrap();
    pile.count -= 1;
    let mut casino = pile.clone();
    (casino.state, casino.count) = (State::Open, 1);
    let havana = game.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    havana.pieces.push(casino);
    reads(
        &game,
        "Profit cannot raise the cost of Construct",
        &[("profit", TRANSFER)],
    );
    funds(&mut game, Faction::Syndicate, 0, 0);
    reads(
        &game,
        "nobody can pay for Construct",
        &[
            ("profit", ("UNAVAILABLE", "Profit is unavailable now")),
            ("muscle", ("UNAVAILABLE", "Muscle is unavailable")),
            ("bribe", ("UNAVAILABLE", "Bribe is unavailable")),
        ],
    );

    // In Profit mode no transfer can be asked for, so the cost of Construct refuses the Place
    // side outright.
    let mut game = played(&[
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:construct",
    ]);
    funds(&mut game, Faction::Syndicate, 4, 5);
    game.apply("profit").unwrap();
    assert!(game.clone().apply("transfer").is_err());
    reads(
        &game,
        "Profit before a payment that only closing Casinos can bring in",
        &[
            (
                "profit:side:place",
                ("UNAVAILABLE", "Place Cash is unavailable"),
            ),
            ("profit:side:close", ("CHOSEN", "Profit is on this side")),
            (
                "profit:commit",
                ("CHOOSE FIRST", "Choose a +3 tag on the map first"),
            ),
        ],
    );

    // Muscle before Construct's first payment. Syndicate Controls La Habana, and nobody any
    // other space: one Troop breaks that Control, and a second takes it (R 3.3.5).
    let mut game = played(&[
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:construct",
    ]);
    let spaces: Vec<String> = game.spaces.iter().map(|space| space.id.clone()).collect();
    for space in spaces.iter().filter(|id| *id != "la-habana") {
        return_pieces(&mut game, space, |p| {
            space != "las-villas" || p.kind != Kind::Troops
        });
    }
    let las_villas = game.spaces.iter().find(|s| s.id == "las-villas").unwrap();
    let troops: u8 = las_villas.pieces.iter().map(|p| p.count).sum();
    for _ in 0..troops {
        place_guerrilla(&mut game, "las-villas", Faction::M26, State::Active);
    }
    for action in ["muscle", "muscle:to:la-habana", "muscle:take:las-villas:1"] {
        game.apply(action).unwrap();
    }
    reads(
        &game,
        "a relocation that leaves Construct no space to pay for",
        &[(
            "muscle:commit",
            ("CHOOSE FIRST", "Choose other cubes first"),
        )],
    );

    // Cash under a Guerrilla with no other Guerrilla or cube beside it (R 4.5.2).
    let game = played(&[
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "paid-rally:la-habana:place:1",
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:place:la-habana:syndicate:underground",
        "profit:commit",
    ]);
    let alone = "cash-transfer:la-habana:syndicate:underground:1";
    let view = game.observe();
    let mut ui = Interface::default();
    let block = choice::transfers(&view, &ui).expect("two Guerrillas hold Cash");
    let refused = block.choices().into_iter().filter(|c| !c.supported);
    assert_eq!(refused.map(Choice::action).collect::<Vec<_>>(), [alone]);
    ui.choice.pinned = Some(alone.to_owned());
    assert_eq!(
        choice::commit_label(&view, &ui),
        "Cash transfer is unavailable"
    );

    // Card 18: Government's Assault without the Resources for its space.
    let route = routes::CARD_18_ASSAULT;
    let mut game = Game::opening_with_seed(route.seed);
    for action in route.before("assault:havana:syndicate") {
        game.apply(action).unwrap();
    }
    funds(&mut game, Faction::Government, 0, 5);
    let pay_first = ("PAY FIRST", "Pay for one space first");
    reads(
        &game,
        "card 18's Assault waits for its cost",
        &[("remove", TRANSFER), ("end-assault", pay_first)],
    );
    funds(&mut game, Faction::Government, 0, 0);
    reads(
        &game,
        "nobody can pay for card 18's Assault",
        &[("remove", no_remove), ("end-assault", pay_first)],
    );

    // Card 20: Profit on its Close side, with no Guerrilla or cube to hold Cash.
    let route = routes::CARDS_17_TO_22;
    let mut game = Game::opening_with_seed(route.seed);
    for action in route.before("syndicate:construct") {
        game.apply(action).unwrap();
    }
    game.apply("syndicate:construct").unwrap();
    let casinos: Vec<String> = game
        .spaces
        .iter()
        .filter(|space| space.pieces.iter().any(open_casino))
        .map(|space| space.id.clone())
        .collect();
    for space in &casinos {
        return_pieces(&mut game, space, |p| {
            matches!(p.kind, Kind::Guerrilla | Kind::Troops | Kind::Police)
        });
    }
    game.apply("profit").unwrap();
    reads(
        &game,
        "card 20's Profit with no holder for Cash",
        &[
            (
                "profit:side:place",
                ("UNAVAILABLE", "Place Cash is unavailable"),
            ),
            ("profit:side:close", ("CHOSEN", "Profit is on this side")),
        ],
    );

    // Card 21: shaded Fangio with one Casino space, and with a selection that a removal has
    // made obsolete.
    let mut game = Game::opening_with_seed(route.seed);
    let to_card_21 = route.before("fangio:shift:havana");
    let (unshaded, to_card_21) = to_card_21.split_last().unwrap();
    assert_eq!(*unshaded, "event:unshaded");
    for action in to_card_21 {
        game.apply(action).unwrap();
    }
    game.apply("event:shaded").unwrap();
    let mut one = game.clone();
    let casinos: Vec<String> = one
        .spaces
        .iter()
        .filter(|space| space.pieces.iter().any(|p| p.kind == Kind::Casino))
        .map(|space| space.id.clone())
        .collect();
    for space in &casinos[1..] {
        return_pieces(&mut one, space, |p| p.kind == Kind::Casino);
    }
    let commit = "fangio:shaded:commit";
    reads(
        &one,
        "one Casino space for shaded Fangio",
        &[(commit, ("CHOOSE FIRST", "Choose a Casino space first"))],
    );
    // Government's one Troop in Havana is to hold the Cash, and then is returned.
    let havana = game.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    let troops = havana.pieces.iter_mut().find(|p| p.kind == Kind::Troops);
    let troops = troops.unwrap();
    let returned = std::mem::replace(&mut troops.count, 1) - 1;
    let pile = game.available.iter_mut().find(|p| p.kind == Kind::Troops);
    pile.unwrap().count += returned;
    for start in [
        "fangio:shaded:cash:havana:government:troops",
        "remove",
        "remove:havana:troops:1",
        "done-removal",
    ] {
        let view = game.observe();
        let offered = view
            .choices
            .iter()
            .find(|c| c.supported && c.action().starts_with(start));
        let choice = offered.unwrap_or_else(|| panic!("no {start}"));
        game.apply(choice.action()).unwrap();
    }
    reads(
        &game,
        "an obsolete selection of shaded Fangio",
        &[(
            commit,
            ("UPDATE FIRST", "Replace or remove obsolete selection"),
        )],
    );

    // Directorio's paid Rally there, with a Base exchange pending, no space paid and nothing
    // to pay one (#757): a removal waits for the Resource, as without the exchange.
    let mut broke = Game::opening_with_seed(routes::KIDNAP_ROLLS_1);
    for action in routes::BROKE_WITH_AN_EXCHANGE_PENDING {
        broke.apply(action).unwrap();
    }
    reads(
        &broke,
        "a Base exchange pending with 0 Resources",
        &[("remove", TRANSFER)],
    );
    broke.apply("paid-rally:exchange:cancel").unwrap();
    reads(
        &broke,
        "the same Rally without the exchange",
        &[("remove", TRANSFER)],
    );
}

/// Where the human whose seats are `ui`'s finds `choice`, which they may confirm, in `view`:
/// a control of the decision panel that commits it, at once or once pinned, or a
/// surface that [`surface`] reads.
fn presented(view: &Observation, ui: &Interface, choice: &Choice) -> Option<&'static str> {
    if !transfer::shown(view.transfer.as_ref(), view.owner, ui) {
        let controls = choice::panel_focusable(view, ui);
        let named = |name: &str| controls.iter().any(|(control, _)| control == name);
        if named(&choice.id) {
            return Some("panel control");
        }
        let action = choice.action();
        if named(&format!("option:{action}")) {
            let mut pinned = Interface {
                seats: ui.seats,
                ..Interface::default()
            };
            choice::activate(&mut pinned, &Action::Pin(action.to_owned()));
            let controls = choice::panel_focusable(view, &pinned);
            if controls.iter().any(|(control, _)| *control == choice.id) {
                return Some("pinned panel row");
            }
        }
        // Layout E gates 2+ Special Activities behind `option:special-activity` (#807).
        if named("option:special-activity") {
            let mut in_menu = Interface {
                seats: ui.seats,
                ..Interface::default()
            };
            choice::activate(&mut in_menu, &Action::ActivityMenu(true));
            let menu_controls = choice::panel_focusable(view, &in_menu);
            if menu_controls
                .iter()
                .any(|(control, _)| control == &format!("option:{action}"))
            {
                choice::activate(&mut in_menu, &Action::Pin(action.to_owned()));
                let after_pin = choice::panel_focusable(view, &in_menu);
                if after_pin.iter().any(|(control, _)| *control == choice.id) {
                    return Some("pinned panel row");
                }
            }
        }
        let tags = super::profit_tags::focusable(view);
        if (tags.iter())
            .any(|(_, does)| matches!(does, Action::Submit(_, _, id) if *id == choice.id))
        {
            return Some("Profit tag");
        }
    }
    surface(view, choice)
}

/// The human at the table with an agent as `faction`, which has not answered.
fn agent_plays(faction: Faction) -> Interface {
    let mut ui = Interface::default();
    ui.seats[faction.index()] = crate::faction_seats::SeatState::Thinking;
    ui
}

/// What is open while a Transfer request waits, as [`waiting_cases`] names it.
fn waits_during(game: &Game, view: &Observation) -> String {
    if let Some(operation) = view.active_operation() {
        let back = game.operation_may_go_back();
        let when = if back { "before" } else { "after" };
        return format!("{operation:?} {when} an effect");
    }
    let asker = view.transfer.as_ref().map(Transfer::opener);
    match (view.current_card, &view.event) {
        (17, Some(EventProgress::ExecuteShaded)) => "Alberto Bayo, shaded",
        (17, Some(EventProgress::ChooseRallyBeneficiary)) => "Alberto Bayo, who Rallies",
        (17, Some(EventProgress::Rally(rally))) if asker != Some(rally.beneficiary) => {
            "the free Rally's other executor"
        }
        (17, Some(EventProgress::Rally(_))) if view.also_executing.is_some() => {
            "the free Rally beside another executor"
        }
        (17, Some(EventProgress::Rally(_))) => "the free Rally alone",
        (19, _) if view.manifesto.is_some() => "the Manifesto",
        (20, _) if view.the_twelve.is_some() => "The Twelve, shaded",
        (21, _) if view.fangio.is_some() => "Fangio, unshaded",
        (21, _) if view.fangio_shaded.is_some() => "Fangio, shaded",
        _ => "something this test does not name",
    }
    .to_owned()
}

/// Every case in which a Transfer request can wait: each Operation before and after an effect
/// closes its Back, and each case of an Event that this build plays.
fn waiting_cases() -> std::collections::BTreeSet<String> {
    // Exhaustive, so that a new Operation asks for its place in the list below.
    let place = |operation: ActiveOperation| match operation {
        ActiveOperation::Terror => 0,
        ActiveOperation::Attack => 1,
        ActiveOperation::March => 2,
        ActiveOperation::PaidRally => 3,
        ActiveOperation::GovernmentTrain => 4,
        ActiveOperation::GovernmentGarrison => 5,
        ActiveOperation::GovernmentSweep => 6,
        ActiveOperation::GovernmentAssault => 7,
        ActiveOperation::SyndicateConstruct => 8,
    };
    let operations = [
        ActiveOperation::Terror,
        ActiveOperation::Attack,
        ActiveOperation::March,
        ActiveOperation::PaidRally,
        ActiveOperation::GovernmentTrain,
        ActiveOperation::GovernmentGarrison,
        ActiveOperation::GovernmentSweep,
        ActiveOperation::GovernmentAssault,
        ActiveOperation::SyndicateConstruct,
    ];
    assert!(operations.iter().enumerate().all(|(i, &op)| place(op) == i));
    let events = [
        "Alberto Bayo, shaded",
        "Alberto Bayo, who Rallies",
        "the free Rally alone",
        "the free Rally beside another executor",
        "the free Rally's other executor",
        "the Manifesto",
        "The Twelve, shaded",
        "Fangio, unshaded",
        "Fangio, shaded",
    ];
    operations
        .iter()
        .flat_map(|op| ["before", "after"].map(|when| format!("{op:?} {when} an effect")))
        .chain(events.map(str::to_owned))
        .collect()
}

/// The named positions from which a faction asks for Resources.
fn asking_positions() -> impl Iterator<Item = Asking> {
    waiting_requests::BEFORE_AN_EFFECT
        .into_iter()
        .chain(waiting_requests::AFTER_AN_EFFECT)
        .chain(waiting_requests::during_an_event())
}

/// `asking`'s position with its request waiting.
fn asked(asking: &Asking) -> Game {
    let mut game = Game::opening_with_seed(asking.seed);
    let route = asking.decisions().map(str::to_owned);
    for action in route.chain(asking.request(1)) {
        let view = game.observe();
        let offered = view.choices.iter().find(|c| c.action() == action);
        let choice = offered.unwrap_or_else(|| panic!("{}: no {action}", asking.what));
        game.submit(choice.owner, view.revision, &choice.id)
            .unwrap_or_else(|e| panic!("{}: {action}: {e}", asking.what));
    }
    game
}

/// What [`every_supported_choice_of_the_humans_factions_has_a_surface`] reads.
#[derive(Default)]
struct Presented {
    /// Each supported choice that nothing presents: what is open, who plays the giver, the
    /// choice, and the first revision it was met at.
    missing: std::collections::BTreeMap<(String, &'static str, String), u64>,
    waiting: std::collections::BTreeSet<String>,
    surfaces: std::collections::BTreeSet<&'static str>,
}

impl Presented {
    fn read(&mut self, game: &Game) {
        let view = game.observe();
        let mut seatings = vec![];
        let mut giver = None;
        if let Some(Transfer::Authorizing {
            giver: asked,
            waited,
            ..
        }) = view.transfer
        {
            self.waiting.insert(waits_during(game, &view));
            giver = Some(asked);
            seatings.push(("an agent plays the giver", agent_plays(asked)));
            // The human who plays the giver has set the request aside.
            if waited {
                seatings.push(("the human plays all", Interface::default()));
            }
        } else {
            seatings.push(("the human plays all", Interface::default()));
        }
        for (seating, ui) in seatings {
            for choice in view.choices.iter().filter(|c| ui.can_confirm(c)) {
                // The giver's answers stand in its modal, which is not shown here, and the
                // choice that opens it again on the pending tab. This test reads neither.
                if Some(choice.owner) == giver {
                    continue;
                }
                if let Some(place) = presented(&view, &ui, choice) {
                    self.surfaces.insert(place);
                    continue;
                }
                let open = match (giver, view.active_operation()) {
                    (Some(_), _) => waits_during(game, &view),
                    (None, operation) => format!("card {} {operation:?}", view.current_card),
                };
                let key = (open, seating, choice.action().to_owned());
                self.missing.entry(key).or_insert(view.revision);
            }
        }
    }
}

/// #757: in every state of `read_every_state` and with each named request waiting, answered
/// by nobody or set aside, the table presents every supported choice of each faction that the
/// human plays, but for the giver's own. While a request waits an agent plays its giver, or the
/// human who does has set it aside. It fails when a case of [`waiting_cases`] was not met.
#[test]
fn every_supported_choice_of_the_humans_factions_has_a_surface() {
    let mut all = Presented::default();
    for asking in asking_positions() {
        let mut game = asked(&asking);
        all.read(&game);
        game.apply("wait").unwrap();
        all.read(&game);
    }
    for found in read_every_state(Presented::read) {
        all.waiting.extend(found.waiting);
        all.surfaces.extend(found.surfaces);
        for (key, revision) in found.missing {
            all.missing.entry(key).or_insert(revision);
        }
    }
    assert!(
        all.missing.is_empty(),
        "nothing presents:\n{:#?}",
        all.missing
    );
    assert_eq!(all.waiting, waiting_cases());
    // Each kind of surface was exercised, so none passes vacuously.
    for place in [
        "panel control",
        "pinned panel row",
        "space popover",
        "transfer modal control",
        "transfer modal amount",
        "piece popover",
        "Profit tag",
    ] {
        assert!(all.surfaces.contains(place), "{place} presented nothing");
    }
}

/// #757: the table draws the withdrawal that the rules offer the asker once, in every
/// Operation and Event, while the giver's modal is not shown: an agent plays the giver, or the
/// human set the request aside. The decision panel's first row commits it, on one line, clear
/// of the words above it and with the panel inside the window.
#[test]
fn the_table_draws_each_withdrawal_once() {
    for asking in asking_positions() {
        let what = asking.what;
        let mut game = asked(&asking);
        let shown = game.observe();
        game.apply("wait").unwrap();
        let aside = game.observe();
        for (view, ui) in [
            (&shown, agent_plays(asking.giver)),
            (&aside, agent_plays(asking.giver)),
            (&aside, Interface::default()),
        ] {
            let withdraws = |c: &&Choice| crate::game::actions::withdraws_request(c.action());
            let offered: Vec<_> = view.choices.iter().filter(withdraws).collect();
            let [withdrawal] = offered.as_slice() else {
                panic!("{what}: the rules offer {offered:?}")
            };
            assert_eq!(withdrawal.owner, asking.asker, "{what}");
            assert!(withdrawal.supported, "{what}");
            let action = withdrawal.action();
            let label = match action {
                "back-to-choice" => {
                    format!("{} withdraws · back to action choice", asking.asker.name())
                }
                _ => format!("Withdraw request · continue {}", asking.continues),
            };
            assert_eq!(withdrawal.label, label, "{what}");
            let controls = choice::panel_focusable(view, &ui);
            let named: Vec<_> = controls
                .iter()
                .map(|(name, _)| name.as_str())
                .filter(|name| *name == withdrawal.id || *name == format!("option:{action}"))
                .collect();
            assert_eq!(named, [withdrawal.id.as_str()], "{what}");
            if let Some([hint, room]) = choice::strip_hint_width(view, &ui) {
                assert!(hint <= room, "{what}: {hint} > {room}");
            }
            let [label, row] = choice::withdrawal_label_width(view, &ui).unwrap();
            assert!(label <= row, "{what}: {label} > {row}");
            let agent = !ui.plays(view.owner);
            let executor = view.executing.unwrap();
            let subtitle = choice::panel_subtitle(view, executor, agent);
            let note = choice::subtitle_note(view).unwrap_or_default();
            let lines = subtitle.lines().count() + note.lines().count();
            let words = choice::fig::SUBTITLE[1] + choice::fig::SUBTITLE_LINE * lines as f32;
            let first = choice::first_row_top(view, &ui).unwrap();
            assert!(words <= first + 0.01, "{what}: {subtitle:?} {note:?}");
            let extents = choice::panel_extents(view, &ui);
            assert!(extents.last_row.unwrap() < extents.beneath, "{what}");
            assert!(
                extents.bottom <= super::results::WINDOW_HEIGHT,
                "{what}: {extents:?}"
            );
        }
        // Under the human giver's own modal the panel draws none.
        let controls = choice::panel_focusable(&shown, &Interface::default());
        let drawn = controls.iter().any(|(name, _)| {
            name.ends_with(":back-to-choice") || name.ends_with(":withdraw-request")
        });
        assert!(!drawn, "{what}");
    }
}

/// #808: while a faction chooses whose Cash pays for its Launder, and while another is asked for
/// it, the table presents every choice of each faction that the human plays, whoever plays the
/// other side. The asker's withdrawal is drawn once, on the first row, and every row fits.
#[test]
fn the_table_presents_both_sides_of_a_cash_request() {
    let owners = [Faction::Government, Faction::Directorio, Faction::Syndicate];
    let mut start = Start {
        current_card: 17,
        draw_deck: vec![1],
        ..Start::standard(1)
    };
    start.resources = [10; 4];
    let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    for faction in owners {
        let (kind, state) = match faction {
            Faction::Government => (crate::Kind::Troops, crate::State::Ordinary),
            _ => (crate::Kind::Guerrilla, crate::State::Underground),
        };
        let piece = (faction, kind, state);
        if !havana.pieces.iter().any(|p| p.piece() == piece) {
            havana.pieces.push(crate::Group {
                faction,
                kind,
                state,
                count: 1,
            });
        }
        havana.cash.push(crate::CashHolder {
            faction,
            kind,
            state,
            cash: 1,
        });
    }
    let mut game = start.game().unwrap();
    for action in ["rally", "paid-rally:sierra-maestra:place:1", "launder"] {
        explore::choose(&mut game, action);
    }
    let mut surfaces = std::collections::BTreeSet::new();
    let mut read = |game: &Game, asked: Option<Faction>| {
        let view = game.observe();
        assert_eq!(view.launder.as_ref().unwrap().asked, asked);
        assert_eq!(choice::check_panel_row_and_commit_fit(&view), [""; 0]);
        let mut seatings = vec![Interface::default(), agent_plays(Faction::M26)];
        seatings.extend(owners.map(agent_plays));
        for ui in seatings {
            for offered in view.choices.iter().filter(|c| ui.can_confirm(c)) {
                let place = presented(&view, &ui, offered);
                surfaces.insert(place.unwrap_or_else(|| panic!("{asked:?}: {}", offered.id)));
            }
            let controls = choice::panel_focusable(&view, &ui);
            let withdraws = |name: &String| name.ends_with("withdraw-request");
            let drawn = controls.iter().filter(|(name, _)| withdraws(name)).count();
            let withdrawn = asked.is_some() && ui.plays(Faction::M26);
            assert_eq!(drawn, usize::from(withdrawn), "{asked:?}");
            if withdrawn {
                let [label, row] = choice::withdrawal_label_width(&view, &ui).unwrap();
                assert!(label <= row, "{label} > {row}");
            }
            let extents = choice::panel_extents(&view, &ui);
            assert!(extents.last_row.unwrap() < extents.beneath, "{asked:?}");
            assert!(
                extents.bottom <= super::results::WINDOW_HEIGHT,
                "{extents:?}"
            );
        }
        let title = choice::panel_title(&view);
        match asked {
            Some(asked) => assert_eq!(title, format!("{} · Cash", asked.name())),
            None => assert_eq!(title, "26July · Launder"),
        }
    };
    read(&game, None);
    for asked in owners {
        explore::choose(&mut game, &format!("launder:ask:{}", asked.slug()));
        read(&game, Some(asked));
        if asked != Faction::Syndicate {
            explore::choose(&mut game, "launder:decline");
            read(&game, None);
        }
    }
    // The last owner declines, so nobody is left to ask and the Rally goes on.
    explore::choose(&mut game, "launder:decline");
    let view = game.observe();
    assert_eq!(
        view.operation_decision(),
        Some(crate::OperationDecision::Operation(
            ActiveOperation::PaidRally
        ))
    );
    let launder = view.choices.iter().find(|c| c.action() == "launder");
    assert_eq!(
        launder.unwrap().refusal,
        Some(crate::Refusal::EarlierStep),
        "{launder:?}"
    );
    assert_eq!(choice::check_panel_row_and_commit_fit(&view), [""; 0]);
    for place in ["panel control", "pinned panel row", "space popover"] {
        assert!(surfaces.contains(place), "{surfaces:?}");
    }
}

/// The game after `route` from `seed`'s opening, and then after its executing faction asks
/// `giver` for 1 Resource.
fn before_and_asking(seed: u64, route: &[&str], giver: Faction) -> [Game; 2] {
    let mut game = Game::opening_with_seed(seed);
    for action in route {
        game.apply(action)
            .unwrap_or_else(|e| panic!("{route:?}: {action}: {e}"));
    }
    let before = game.clone();
    for action in ["transfer".into(), format!("ask:{}:1", giver.index())] {
        game.apply(&action)
            .unwrap_or_else(|e| panic!("{route:?}: {action}: {e}"));
    }
    [before, game]
}

/// Directorio's Attack with Ambush on card 17, after which Government has a Limited Operation.
const AMBUSH: [&str; 7] = [
    "pass",
    "directorio:attack",
    "attack:havana",
    "attack:ambush",
    "attack:remove:government:troops",
    "attack:remove:government:police",
    "attack:finish",
];

/// Government's Assault with Transport on card 17, after which Syndicate has a Limited
/// Operation.
const TRANSPORT: [&str; 8] = [
    "pass",
    "directorio:pass",
    "government:assault",
    "assault:santiago:none",
    "transport",
    "transport:origin:havana",
    "transport:move:oriente:3",
    "end-assault",
];

/// #769: while a request waits on card 17, a role and a balance on the subtitle's first line
/// are those of the faction that executes, and not of the one it asked. The six Operations are
/// 26July's March and five Limited Operations after an Operation with a Special Activity, whose
/// panels have no note of that action to take the line's place. The roles follow R 2.3.2: a
/// faction that Passed is neither 1st nor 2nd Eligible (R 2.3.3).
#[test]
fn a_waiting_request_leaves_the_executing_faction_s_role_and_balance() {
    use Faction::{Directorio, Government, M26, Syndicate};
    const REMOVES_TROOPS: &[&str] = &["remove", "remove:las-villas:troops:1", "done-removal"];
    let first = |role, faction: Faction, balance| {
        format!(
            "{role} on card 17 · {} has {balance} Resources",
            faction.name()
        )
    };
    type Decisions = &'static [&'static str];
    let march = |after: Decisions, balance| {
        let line = first("1st Eligible", M26, balance);
        (M26, &[][..], "march", after, line)
    };
    let limited = |operation, after: Decisions| {
        let line = first("2nd Eligible", Government, 6);
        (Government, &AMBUSH[..], operation, after, line)
    };
    let construct = |after: Decisions, balance| {
        let line = first("2nd Eligible", Syndicate, balance);
        let operation = "syndicate:limited-operation";
        (Syndicate, &TRANSPORT[..], operation, after, line)
    };
    // Who executes, the decisions before its Operation, the Operation, those after it, and the
    // first line then.
    let cases = [
        march(&[], 0),
        march(&["infiltrate", "infiltrate:santiago:replace"], 0),
        march(&["transfer", "ask:3:2", "authorize:2"], 2),
        limited("government:train", &[]),
        limited("government:train", REMOVES_TROOPS),
        limited("government:garrison", &[]),
        limited("government:garrison", REMOVES_TROOPS),
        limited("government:sweep", &[]),
        limited("government:sweep", REMOVES_TROOPS),
        limited("government:assault", &[]),
        limited("government:assault", REMOVES_TROOPS),
        construct(&[], 15),
        construct(&["construct:havana:place"], 10),
    ];
    for (executor, lead, operation, after, line) in cases {
        let route = [lead, &[operation], after].concat();
        let subtitle = |game: &Game, agent| {
            let view = game.observe();
            assert_eq!(view.executing, Some(executor), "{route:?}");
            choice::panel_subtitle(&view, executor, agent)
        };
        for giver in [M26, Directorio, Government, Syndicate] {
            if giver == executor {
                continue;
            }
            let [before, mut game] = before_and_asking(5, &route, giver);
            let waiting = format!("{line}\n{} decides the Resource transfer", giver.name());
            for agent in [false, true] {
                let own = subtitle(&before, agent);
                assert_eq!(own.lines().next(), Some(line.as_str()), "{route:?}");
                assert_eq!(subtitle(&game, agent), waiting, "{route:?}");
            }
            game.apply("wait").unwrap();
            assert_eq!(subtitle(&game, false), waiting, "{route:?}, set aside");
            game.apply("decline").unwrap();
            assert_eq!(
                subtitle(&game, false),
                subtitle(&before, false),
                "{route:?}"
            );
        }
    }
}

/// #769: while a request waits in Attack, the instruction says who decides, in the place of
/// the stage's own words, which nobody can follow while it waits. The stage's words stand before
/// the request and again once it is declined.
#[test]
fn a_waiting_request_takes_the_place_of_every_attack_instruction() {
    use Faction::{Directorio, Government, M26, Syndicate};
    // Each route's decisions up to a stage, and that stage's instruction.
    type Stage = (&'static [&'static str], &'static str);
    let choose = "Choose an Attack space on the map. Pay 1 Resource per space.";
    let routes: [(u64, Faction, &[Faction], &[Stage]); 4] = [
        // Seed 5's first roll is a 3, over 26July's 2 Guerrillas in Santiago.
        (
            5,
            M26,
            &[Directorio, Government, Syndicate],
            &[
                (&["attack"], choose),
                (
                    &["transfer", "ask:3:1", "authorize:1", "attack:santiago"],
                    "Santiago de Cuba is paid. Roll for Attack or choose Ambush.",
                ),
                (&["attack:roll"], "Finish Attack to record it."),
            ],
        ),
        (
            5,
            M26,
            &[Directorio, Government, Syndicate],
            &[
                (
                    &[
                        "attack",
                        "transfer",
                        "ask:3:1",
                        "authorize:1",
                        "attack:santiago",
                        "attack:ambush",
                    ],
                    "Choose up to 2 enemy pieces to remove in Santiago de Cuba, or none.",
                ),
                (
                    &["attack:remove:government:police"],
                    "Remove 1 more Government piece in Santiago de Cuba, or no more there.",
                ),
                (
                    &["attack:remove:government:troops"],
                    "Finish Attack to record it.",
                ),
            ],
        ),
        // 26July's Pass gives it the 1 Resource that Directorio asks of it.
        (
            5,
            Directorio,
            &[M26, Government, Syndicate],
            &[
                (&["pass", "directorio:attack"], choose),
                (
                    &["attack:havana"],
                    "Havana is paid. Roll for Attack or choose Ambush.",
                ),
                (
                    &["attack:ambush"],
                    "Choose up to 2 enemy pieces to remove in Havana, or none.",
                ),
                (
                    &["attack:remove:government:troops"],
                    "Remove 1 more Government piece in Havana, or no more there.",
                ),
                (
                    &["attack:remove:government:police"],
                    "Finish Attack to record it.",
                ),
            ],
        ),
        // A Limited Attack, which takes no Ambush. Seed 19's first roll is a 1.
        (
            19,
            Directorio,
            &[Government, Syndicate],
            &[
                (
                    &[
                        "rally",
                        "transfer",
                        "ask:3:1",
                        "authorize:1",
                        "paid-rally:camaguey-province:place:1",
                        "paid-rally:finish",
                        "directorio:attack",
                        "attack:camaguey-province",
                    ],
                    "Camagüey Province is paid. Roll for Attack.",
                ),
                (
                    &["attack:roll"],
                    "Choose up to 2 enemy pieces to remove in Camagüey Province, or none.",
                ),
            ],
        ),
    ];
    for (seed, executor, givers, stages) in routes {
        let mut route = vec![];
        for (decisions, instruction) in stages {
            route.extend_from_slice(decisions);
            for &giver in givers {
                let [before, mut game] = before_and_asking(seed, &route, giver);
                let own = choice::panel_lines(&before.observe());
                let [line] = own.lines.as_slice() else {
                    panic!("{route:?}: {own:?}")
                };
                assert_eq!(line.words.replace('\n', " "), *instruction, "{route:?}");
                let mut waiting = line.clone();
                waiting.words = format!("{} decides the Resource transfer", giver.name());
                let asked = game.observe();
                game.apply("wait").unwrap();
                for view in [asked, game.observe()] {
                    assert_eq!(view.executing, Some(executor), "{route:?}");
                    let text = choice::panel_lines(&view);
                    assert_eq!(text.lines, [waiting.clone()], "{route:?}");
                    assert_eq!(text.lists.len(), own.lists.len(), "{route:?}");
                }
                game.apply("decline").unwrap();
                assert_eq!(choice::panel_lines(&game.observe()), own, "{route:?}");
            }
        }
    }
}

/// A piece holding Cash is one to remove like any other, and the instruction says so where it is
/// the only one (R 3.3.3, 4.5.2). Seed 5 rolls a 3.
#[test]
fn an_attack_left_with_a_cash_holder_may_remove_it() {
    use crate::{CashHolder, Group, Kind, State};
    let mut start = crate::Start::prepared(5);
    start.resources[1] = 1;
    let santiago = start.spaces.iter_mut().find(|s| s.id == "santiago");
    let santiago = santiago.unwrap();
    let group = |faction, kind, state, count| Group {
        faction,
        kind,
        state,
        count,
    };
    santiago.pieces = vec![
        group(Faction::Government, Kind::Police, State::Ordinary, 1),
        group(Faction::M26, Kind::Guerrilla, State::Underground, 5),
    ];
    santiago.cash = vec![CashHolder {
        faction: Faction::Government,
        kind: Kind::Police,
        state: State::Ordinary,
        cash: 1,
    }];
    let mut game = start.game().unwrap();
    for action in ["attack", "attack:santiago", "attack:roll"] {
        game.apply(action).unwrap();
    }
    let text = choice::panel_lines(&game.observe());
    let [line] = text.lines.as_slice() else {
        panic!("{text:?}")
    };
    assert_eq!(
        line.words.replace('\n', " "),
        "Choose up to 2 enemy pieces to remove in Santiago de Cuba, or none."
    );
}

/// Attack's instruction names whose piece may follow the first, in a space where taking the last
/// Police uncovers Government's Base and 26July has only 1 piece. While the faction chooses pieces
/// of its own to remove or whom to ask for Resources, no removal is offered and nothing is
/// instructed (#850). DONE tells a success that took nothing from a failed roll.
#[test]
fn an_attack_s_instruction_follows_what_it_may_take() {
    use crate::{Group, Kind, State};
    let group = |faction, kind, state, count| Group {
        faction,
        kind,
        state,
        count,
    };
    let habana = |own| {
        let mut start = Start::standard(1);
        // Rolls a 3.
        start.random = Start::prepared(5).random;
        start.current_card = 26;
        start.draw_deck.retain(|card| *card != 26);
        let space = start.spaces.iter_mut().find(|s| s.id == "la-habana");
        space.unwrap().pieces = vec![
            group(Faction::Directorio, Kind::Guerrilla, State::Active, own),
            group(Faction::Government, Kind::Police, State::Ordinary, 1),
            group(Faction::Government, Kind::Base, State::Ordinary, 1),
            group(Faction::M26, Kind::Guerrilla, State::Active, 1),
        ];
        let mut game = start.game().unwrap();
        for action in ["directorio:attack", "attack:la-habana", "attack:roll"] {
            explore::choose(&mut game, action);
        }
        game
    };
    let after = |game: &Game, action: &str| {
        let mut game = game.clone();
        explore::choose(&mut game, action);
        game
    };
    let told = |game: &Game| {
        let lines = choice::panel_lines(&game.observe()).lines;
        let words = lines.iter().map(|line| line.words.replace('\n', " "));
        words.collect::<Vec<_>>()
    };
    let game = habana(3);
    let first = "Choose up to 2 enemy pieces to remove in La Habana, or none.";
    assert_eq!(told(&game), [first]);
    for side in ["remove", "transfer"] {
        assert_eq!(told(&after(&game, side)), [""; 0], "{side}");
    }
    assert_eq!(
        told(&after(&game, "attack:remove:government:police")),
        ["Remove 1 more Government piece in La Habana, or no more there."]
    );
    assert_eq!(
        told(&after(&game, "attack:remove:26july:active")),
        ["Remove 1 more enemy piece in La Habana, or no more there."]
    );

    let done = |game: &Game| {
        let items = choice::committed_done(&game.observe());
        items
            .into_iter()
            .map(|(_, item)| item.text)
            .collect::<Vec<_>>()
    };
    let stopped = after(&game, "attack:remove-no-more");
    assert_eq!(done(&stopped), ["La Habana · paid 1 · rolled 3"]);
    assert_eq!(done(&habana(2)), ["La Habana · paid 1 · rolled 3, failed"]);
}

/// #775: Government's Assault and Syndicate's Construct on card 17, Limited or not, draw no
/// heading of the action menu, whether or not a request waits and whichever faction it asks.
/// The Cash transfers that stay on the panel meanwhile stand in the same places for each.
#[test]
fn assault_and_construct_draw_no_heading_while_a_request_waits() {
    use Faction::{Directorio, Government, M26, Syndicate};
    let assault = ["pass", "directorio:pass", "government:assault"];
    let construct = [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:construct",
    ];
    let limited_assault = [&AMBUSH[..], &["government:assault"]].concat();
    let limited_construct = [&TRANSPORT[..], &["syndicate:limited-operation"]].concat();
    let pays = &["assault:santiago:none"][..];
    let builds = &["construct:havana:place"][..];
    let places_cash = &[
        "construct:havana:place",
        "profit",
        "profit:place:havana:government:police",
        "profit:commit",
    ][..];
    // Who executes, the decisions that choose its Operation and those after it, and how many
    // Cash transfers the panel has once a request waits.
    let cases = [
        (Government, &assault[..], &[][..], 0),
        (Government, &assault, pays, 0),
        (Government, &limited_assault, &[], 0),
        (Government, &limited_assault, pays, 0),
        (Syndicate, &construct, &[], 0),
        (Syndicate, &construct, builds, 0),
        (Syndicate, &construct, places_cash, 2),
        (Syndicate, &limited_construct, &[], 0),
        (Syndicate, &limited_construct, builds, 0),
    ];
    let mut wrong = vec![];
    for (executor, chosen, after, cash) in cases {
        let route = [chosen, after].concat();
        let mut placed = vec![];
        for giver in [Directorio, Government, Syndicate, M26] {
            if giver == executor {
                continue;
            }
            let [before, mut asked] = before_and_asking(5, &route, giver);
            // The human sets the request aside, so its window hides no row.
            asked.apply("wait").unwrap();
            for (game, waits) in [(&before, false), (&asked, true)] {
                let view = game.observe();
                assert_eq!(view.executing, Some(executor), "{route:?}");
                assert_eq!(view.transfer.is_some(), waits, "{route:?}");
                let headings = choice::sections(&view);
                if !headings.is_empty() {
                    wrong.push(format!("{route:?}, {giver:?} asked {waits}: {headings:?}"));
                }
            }
            let view = asked.observe();
            let ui = Interface::default();
            assert_eq!(choice::panel_rows(&view, &ui).count(), 0, "{route:?}");
            let transfers = choice::transfers(&view, &ui).map(|block| {
                let choices = block.choices().into_iter().map(Choice::action);
                let named: Vec<String> = choices.map(str::to_owned).collect();
                (named, block.top(), block.bottom())
            });
            let listed = transfers.as_ref().map_or(0, |(named, ..)| named.len());
            assert_eq!(listed, cash, "{route:?}: {transfers:?}");
            placed.push(transfers);
        }
        if placed.iter().any(|transfers| *transfers != placed[0]) {
            wrong.push(format!("{route:?}: {placed:#?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What [`every_heading_in_the_panel_has_its_own_rows_under_it`] reads.
#[derive(Default)]
struct Headed {
    /// Each heading with no row between it and the next, or below the last: what is open,
    /// who plays the deciding faction, the heading, and the first revision it was met at.
    empty: std::collections::BTreeMap<(String, &'static str, &'static str), u64>,
    /// Each row below Pass that stands under a heading not its own, with what is open and the
    /// first revision it was met at.
    misplaced: std::collections::BTreeMap<(String, String), u64>,
    /// The Operations met while a request to 26July waits.
    asking_26july: std::collections::BTreeSet<String>,
    /// How many states draw headings.
    drawn: usize,
}

impl Headed {
    fn read(&mut self, game: &Game) {
        let view = game.observe();
        if !execution::decision_panel(&view) {
            return;
        }
        let waits = matches!(view.transfer, Some(Transfer::Authorizing { .. }));
        if waits && view.owner == Faction::M26 {
            self.asking_26july
                .insert(format!("{:?}", view.active_operation()));
        }
        let headings = choice::sections(&view);
        self.drawn += usize::from(!headings.is_empty());
        for (seating, ui) in [
            ("the human plays it", Interface::default()),
            ("an agent plays it", agent_plays(view.owner)),
        ] {
            // The withdrawal of a waiting request is no row of the action menu, and
            // `panel_rows` leaves it out.
            let listed: Vec<_> = choice::panel_rows(&view, &ui).collect();
            let rows: Vec<f32> = listed.iter().map(|&(_, top)| top).collect();
            for (row, top) in listed.into_iter().skip(1) {
                let above = headings.iter().rfind(|heading| heading.1 < top);
                let own = match row.event_text() {
                    Some(_) => "section:event",
                    None => "section:operations",
                };
                if above.is_some_and(|heading| heading.0 != own) {
                    let open = format!("card {} {:?}", view.current_card, view.active_operation());
                    self.misplaced
                        .entry((open, row.action().to_owned()))
                        .or_insert(view.revision);
                }
            }
            for (i, (name, top, _)) in headings.iter().enumerate() {
                let next = headings.get(i + 1).map_or(f32::INFINITY, |next| next.1);
                if !rows.iter().any(|row| (*top..next).contains(row)) {
                    let open = format!("card {} {:?}", view.current_card, view.active_operation());
                    self.empty
                        .entry((open, seating, name))
                        .or_insert(view.revision);
                }
            }
        }
    }
}

/// #775: in every state of `read_every_state`, each heading that the decision panel draws has
/// a row under it, and each Event and Operation row stands under its own.
#[test]
fn every_heading_in_the_panel_has_its_own_rows_under_it() {
    let mut all = Headed::default();
    for found in read_every_state(Headed::read) {
        all.drawn += found.drawn;
        all.asking_26july.extend(found.asking_26july);
        for (key, revision) in found.empty {
            all.empty.entry(key).or_insert(revision);
        }
        for (key, revision) in found.misplaced {
            all.misplaced.entry(key).or_insert(revision);
        }
    }
    assert!(all.empty.is_empty(), "{:#?}", all.empty);
    assert!(all.misplaced.is_empty(), "{:#?}", all.misplaced);
    assert!(all.drawn > 0, "no state draws headings");
    for operation in ["GovernmentAssault", "SyndicateConstruct"] {
        assert!(
            all.asking_26july.contains(&format!("Some({operation})")),
            "26July is never asked during {operation}: {:?}",
            all.asking_26july
        );
    }
}

/// What each space gained or lost: the pieces of each faction, kind and face, and the Cash that
/// they hold (`true`). Cash Available has the one key of [`available`].
type Change = std::collections::BTreeMap<(String, String, bool), i32>;

fn available() -> (String, String, bool) {
    (
        "Available".into(),
        format!("{:?}", crate::Token::Cash),
        true,
    )
}

/// What changed on the map, and in Cash Available, between two observations.
fn board_change(before: &Observation, after: &Observation) -> Change {
    let mut change = Change::new();
    for (view, sign) in [(before, -1), (after, 1)] {
        *change.entry(available()).or_default() += sign * i32::from(view.cash_available);
        for space in &view.spaces {
            let mut add = |faction, kind, state, held, n: u8| {
                let key = (space.name.clone(), token(faction, kind, state), held);
                *change.entry(key).or_default() += sign * i32::from(n);
            };
            for g in &space.pieces {
                add(g.faction, g.kind, g.state, false, g.count);
            }
            for h in &space.cash {
                add(h.faction, h.kind, h.state, true, h.cash);
            }
        }
    }
    change.retain(|_, n| *n != 0);
    change
}

/// The Cash that each space's pieces of one faction and kind gained in all, whichever face they
/// show: a Guerrilla that turns Active keeps its Cash.
fn cash_gained(change: &Change) -> Change {
    let mut gained = Change::new();
    for ((space, token, held), n) in change.iter().filter(|((.., held), _)| *held) {
        let piece = token.rsplit_once(", ").map_or(&**token, |(piece, _)| piece);
        let key = (space.clone(), piece.to_owned(), *held);
        *gained.entry(key).or_default() += n;
    }
    gained.retain(|_, n| *n > 0);
    gained
}

fn token(faction: Faction, kind: crate::Kind, state: crate::State) -> String {
    format!("{:?}", crate::Token::Piece(faction, kind, state))
}

/// The space that the pieces of `line` leave. Its number of pieces may stand beside its name:
/// "Havana (6 → 5)".
fn origin_of(line: &crate::PieceLine) -> Option<String> {
    let name = line.from.as_deref()?.split(" (").next();
    name.map(str::to_owned)
}

/// What `lines` draw as gained or lost in each space.
fn drawn_change<'a>(lines: impl Iterator<Item = &'a crate::PieceLine>) -> Change {
    let mut change = Change::new();
    for line in lines {
        let says = |words: &[&str]| line.words.iter().any(|w| words.contains(&&**w));
        let leaves = says(&["to Available", "returned", "removed"]);
        let origin = origin_of(line);
        // Pair each piece with any immediately following Cash token (e.g., [UG, Cash, AC, Cash],
        // [Holder, Cash] -> [Receiver], [Guerrilla, Cash] from origin); leading standalone Cash
        // (no piece on the line) is handled separately.
        let mut pairs: Vec<(&crate::Shown, i32)> = vec![];
        let mut standalone_cash: i32 = 0;
        let mut total_cash: i32 = 0;
        for shown in &line.pieces {
            if shown.token == crate::Token::Cash {
                let c = i32::from(shown.count.unwrap());
                total_cash += c;
                if let Some((_, attached)) = pairs.last_mut() {
                    *attached += c;
                } else {
                    standalone_cash += c;
                }
            } else {
                pairs.push((shown, 0));
            }
        }
        let count: i32 = pairs
            .iter()
            .filter_map(|(shown, _)| shown.count)
            .map(i32::from)
            .sum();
        if pairs.is_empty() && line.became.is_empty() && leaves {
            *change.entry(available()).or_default() += standalone_cash;
        }
        let mut add = |space: &str, token: crate::Token, held, n: i32| {
            let key = (space.to_owned(), format!("{token:?}"), held);
            *change.entry(key).or_default() += n;
        };
        for (shown, piece_cash) in pairs {
            let n = shown.count.map_or(0, i32::from);
            // Cash leaves the piece beside it, or moves with it.
            if piece_cash > 0 {
                add(
                    origin.as_ref().unwrap_or(&line.space),
                    shown.token,
                    true,
                    -piece_cash,
                );
            }
            match &origin {
                Some(origin) => {
                    add(origin, shown.token, false, -n);
                    add(&line.space, shown.token, false, n);
                    add(&line.space, shown.token, true, piece_cash);
                }
                None if leaves || !line.became.is_empty() => {
                    add(&line.space, shown.token, false, -n)
                }
                None => add(&line.space, shown.token, false, n),
            }
            if let crate::Token::Piece(faction, kind, _) = shown.token
                && says(&["Activated"])
                && line.became.is_empty()
            {
                let hidden = crate::Token::Piece(faction, kind, crate::State::Underground);
                add(&line.space, hidden, false, -n);
            }
        }
        for shown in &line.became {
            let gained = if total_cash > 0 {
                total_cash
            } else {
                shown.count.map_or(count, i32::from)
            };
            add(&line.space, shown.token, total_cash > 0, gained);
        }
    }
    change.retain(|_, n| *n != 0);
    change
}

/// The pieces of `change`, with the faces at the `origins` of a move put together: a group is
/// drawn with the faces it arrives with (#816).
fn pieces_of(change: &Change, origins: &[String]) -> Change {
    let mut pieces = Change::new();
    for ((space, token, held), n) in change.iter().filter(|((.., held), _)| !held) {
        let token = if origins.contains(space) {
            token.replace("Active", "Underground")
        } else {
            token.clone()
        };
        *pieces.entry((space.clone(), token, *held)).or_default() += n;
    }
    pieces.retain(|_, n| *n != 0);
    pieces
}

/// What the lines of `items` draw as changed, and whether `change` is just that: each piece, and
/// all the Cash that came under a piece or back to Available.
fn draws(items: &[crate::ResultItem], change: &Change) -> (Change, bool) {
    let lines = || items.iter().filter_map(|item| item.piece_lines()).flatten();
    let origins: Vec<String> = lines().filter_map(origin_of).collect();
    let told = drawn_change(lines());
    // Under a piece like the one that leaves with it, Cash seems to stay. At move origins,
    // pieces and their carried Cash are drawn with arrival faces (#816), so merge faces there.
    let held_of = |source: &Change| -> Change {
        let mut out = Change::new();
        for ((space, token, _), n) in source.iter().filter(|((.., held), _)| *held) {
            let normalized = if origins.contains(space) {
                token.replace("Active", "Underground")
            } else {
                token.clone()
            };
            *out.entry((space.clone(), normalized, true)).or_default() += n;
        }
        out.retain(|_, n| *n != 0);
        out
    };
    let told_held = held_of(&told);
    let change_held = held_of(change);
    let pieces_told = pieces_of(&told, &origins);
    let kept = |source: &Change| -> Change {
        source
            .iter()
            .filter(|((space, piece, _), _)| {
                let key = (space.clone(), piece.clone(), false);
                told_held.contains_key(&(space.clone(), piece.clone(), true))
                    && pieces_told.get(&key).is_none_or(|n| *n > 0)
            })
            .map(|(key, n)| (key.clone(), *n))
            .collect()
    };
    let drawn = cash_gained(&told);
    let right = pieces_told == pieces_of(change, &origins)
        && kept(&told_held) == kept(&change_held)
        && (cash_gained(change).iter())
            .all(|(key, n)| drawn.get(key).is_some_and(|drawn| drawn >= n));
    (told, right)
}

/// #820: whatever a commit places, moves, turns or removes, its ON COMMIT lines and the DONE lines
/// that follow draw exactly those pieces, with their faction, kind, face and number in each space,
/// and the Cash that comes under a piece or back to Available. The board says what is right, in
/// shuffled games, most of which start on a card whose Event changes pieces, and never the item's
/// words. Every line is also laid out in the panel, a briefing and each popover
/// ([`pieces::misdrawn`]).
///
/// One result is not drawn, by the list on #820: what Profit closes, on commit, whose items count
/// the open Casinos and name no space.
#[test]
fn drawn_results_are_what_changed_on_the_board() {
    use std::collections::BTreeSet;
    const CARDS: [Option<u8>; 7] = [None, None, Some(17), Some(19), Some(20), Some(21), None];
    // Extra seeds beyond `0..320`, found by a run to 1400, whose games reach a Kidnap and *The
    // Twelve* with Cash, which none of the others does (#808).
    let seeds: Vec<u64> = (0..320).chain([421, 1341]).collect();
    let played = explore::parallel(&seeds, |_, &seed| {
        let n = seed as usize;
        let mut start = Start::standard(5280 + seed);
        let card = CARDS[n % CARDS.len()];
        let at = card.and_then(|card| start.draw_deck.iter().position(|c| *c == card));
        if let Some(at) = at {
            std::mem::swap(&mut start.draw_deck[at], &mut start.current_card);
        }
        if n % 4 == 1 {
            deal_cash(&mut start, n / 4);
        }
        let mut game = start.game().unwrap();
        let mut picks = explore::Picks(seed);
        let mut wrong: Vec<String> = vec![];
        let mut drawn = BTreeSet::new();
        // The DONE list that the panel showed last, and the action it belonged to.
        let mut last = (None, vec![]);
        // What Attack changed since it paid for its last space, which the items after the DONE list
        // of then tell: one for the space, and one for each Cash that it took there.
        let mut attacked = (vec![], Change::new());
        // What an action changed up to its question about Cash, which hides the DONE list.
        let mut asked = Change::new();
        for _ in 0..500 {
            let view = game.observe();
            let Some(action) = explore::pick_any(&view, &mut picks) else {
                break;
            };
            let id = format!("{}:{action}", view.revision);
            let commit = view.choices.iter().find(|c| c.id == id).unwrap();
            let shown = done_results(&view);
            let of =
                |view: &Observation| Some((view.current_card, view.eligibility.card_actions.len()));
            if !shown.is_empty() || last.0 != of(&view) {
                last = (of(&view), shown);
            }
            explore::choose(&mut game, &action);
            let after = game.observe();
            // A mode may have hidden the list, so what is new is what the last one had not.
            let attacks = action.starts_with("attack:") && action != "attack:finish";
            if attacks
                && (commit.space().is_some()
                    || action.starts_with("attack:roll")
                    || action.starts_with("attack:ambush"))
            {
                attacked = (last.1.clone(), Change::new());
            }
            let mut old = if attacks { &attacked.0 } else { &last.1 }.clone();
            let mut done = done_results(&after);
            done.retain(|item| match old.iter().position(|was| was == item) {
                Some(at) => {
                    old.remove(at);
                    false
                }
                None => true,
            });
            // Profit's item says later whether its Cash still lies where Profit put it.
            done.retain(|item| action == "profit:commit" || !item.text.starts_with("Profit · "));
            let change = board_change(&view, &after);
            if attacks {
                // The Guerrillas that a roll or an Ambush turns keep their Cash, which no line tells.
                let turns = ["attack:roll", "attack:ambush"].map(|step| action.starts_with(step));
                let told = |key: &&(String, String, bool)| !(key.2 && turns.contains(&true));
                for (key, n) in change.iter().filter(|(key, _)| told(key)) {
                    *attacked.1.entry(key.clone()).or_default() += n;
                }
                attacked.1.retain(|_, n| *n != 0);
            }
            // A Cash transfer is no part of what is done: only its commit lists it.
            let transfers = action.starts_with("cash-transfer:");
            if !transfers {
                for (key, n) in &change {
                    *asked.entry(key.clone()).or_default() += n;
                }
                asked.retain(|_, n| *n != 0);
            }
            let whole = if attacks { &attacked.1 } else { &asked };
            for (list, items, change) in [
                ("ON COMMIT", commit.on_commit(), &change),
                ("DONE", &done[..], whole),
            ] {
                let lines = || items.iter().filter_map(|item| item.piece_lines()).flatten();
                let elsewhere = transfers && list == "DONE";
                let undrawn = action == "profit:commit" && lines().next().is_none();
                if items.is_empty() || elsewhere || undrawn {
                    continue;
                }
                let (told, right) = draws(items, change);
                if !right {
                    wrong.push(format!(
                        "{list} of {action}: drew {told:?}, not {change:?}: {items:#?}"
                    ));
                }
                if lines().next().is_some() {
                    let kind = match (&view.terror, &view.march, action.split(':').next().unwrap())
                    {
                        _ if action.starts_with("directorio:assassinate:") => "assassinate",
                        (Some(terror), _, "terror") => match terror.faction {
                            Faction::M26 => "26July's Terror",
                            Faction::Directorio => "Directorio's Terror",
                            _ => "Syndicate's Terror",
                        },
                        (_, Some(march), "march") => match march.faction() {
                            Faction::M26 => "26July's March",
                            Faction::Directorio => "Directorio's March",
                            _ => "Syndicate's March",
                        },
                        (_, _, kind) => kind,
                    };
                    drawn.insert(format!("{list} {kind}"));
                    if told.iter().any(|((.., held), n)| *held && *n > 0) {
                        drawn.insert(format!("{list} {kind} with Cash"));
                    }
                }
            }
            wrong.extend(choice::misdrawn(commit.on_commit(), &done));
            if after.cash_question.is_none() {
                asked.clear();
            }
        }
        (wrong, drawn)
    });
    let (wrong, drawn): (Vec<_>, Vec<_>) = played.into_iter().unzip();
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(
        wrong.is_empty(),
        "{} faults, first {}",
        wrong.len(),
        wrong[0]
    );
    let mut every = BTreeSet::new();
    for list in ["ON COMMIT", "DONE"] {
        every.extend(DRAWN.map(|kind| format!("{list} {kind}")));
    }
    // A closed or returned piece stands in no DONE list. The free Rally has its own test.
    every.extend(["close-casino", "remove", "rally"].map(|kind| format!("ON COMMIT {kind}")));
    // What places, moves or returns Cash. No DONE list has a transfer or a returned piece;
    // Assassinate and Sweep (and worked Kidnap ransom, paid Rally Base exchange, and insurgent
    // Launder fixtures) also have their own worked test below.
    for kind in [
        "fangio",
        "kidnap",
        "profit",
        "reprisal",
        "garrison",
        // Operations that move no Cash of their own (except paid Rally Base exchange), and remove
        // a Launder's Cash marker on their first effect (#806, #807).
        "train",
        "paid-rally",
        "26July's Terror",
        "Directorio's Terror",
        "Syndicate's Terror",
        "transport",
        "muscle",
        "assault",
        "air-strike",
        "attack",
        "bribe",
        "infiltrate",
        "the-twelve",
        "26July's March",
        "Directorio's March",
        "Syndicate's March",
    ] {
        every.extend(["ON COMMIT", "DONE"].map(|list| format!("{list} {kind} with Cash")));
    }
    every.extend(["cash-transfer", "remove"].map(|kind| format!("ON COMMIT {kind} with Cash")));
    let drawn: BTreeSet<String> = drawn.into_iter().flatten().collect();
    let missing: Vec<&String> = every.difference(&drawn).collect();
    assert!(missing.is_empty(), "never drawn: {missing:?}");
}

/// Puts one Cash under each of 4 cubes or Guerrillas in different spaces, others for each `n`.
fn deal_cash(start: &mut Start, n: usize) {
    let holds = |g: &&crate::Group| !matches!(g.kind, crate::Kind::Base | crate::Kind::Casino);
    let spaces = start.spaces.len();
    let mut left = 4;
    for i in 0..spaces {
        let space = &mut start.spaces[(n + 5 * i) % spaces];
        let holders: Vec<&crate::Group> = space.pieces.iter().filter(holds).collect();
        if left == 0 || holders.is_empty() {
            continue;
        }
        let holder = holders[n % holders.len()];
        space.cash = vec![crate::CashHolder {
            faction: holder.faction,
            kind: holder.kind,
            state: holder.state,
            cash: 1,
        }];
        left -= 1;
    }
}

/// The Operations, Special Activities and Events that these games reach and whose commits change
/// pieces or Cash, as their choices' ids begin. Each faction's March and Terror and Assassinate
/// are named apart.
const DRAWN: [&str; 26] = [
    "kidnap",
    "26July's March",
    "Directorio's March",
    "Syndicate's March",
    "26July's Terror",
    "Directorio's Terror",
    "Syndicate's Terror",
    "air-strike",
    "assassinate",
    "assault",
    "attack",
    "bribe",
    "construct",
    "fangio",
    "garrison",
    "infiltrate",
    "manifesto",
    "muscle",
    "paid-rally",
    "profit",
    "reprisal",
    "resolve-shaded",
    "sweep",
    "the-twelve",
    "train",
    "transport",
];

/// The same for commits that shuffled games reach too seldom: the free Rally of card 17's
/// unshaded Event, an Assassinate whose target holds Cash, a paid Rally Base exchange whose
/// returned Guerrilla holds Cash, Syndicate's March with Cash, a mixed-face March that
/// Activates Cash-holding Guerrillas, worked Garrison, Sweep, Transport and Muscle moves
/// carrying Cash (#803), and Assault, Garrison's free Assault and Air Strike resolving Cash
/// disposal and Seizure (#804).
#[test]
fn a_free_rally_and_an_assassinated_cash_holder_are_drawn_as_they_changed() {
    let mut rally = crate::terror_chosen(Game::opening_with_seed(5));
    for action in [
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
        "event:unshaded",
        "rally:beneficiary:26july",
    ] {
        explore::choose(&mut rally, action);
    }
    let mut assassinate = Game::opening();
    crate::game::prepare_cash_and_casinos(&mut assassinate);
    for action in [
        "event:shaded",
        "resolve-shaded",
        "directorio:terror",
        "terror:camaguey-province",
        "directorio:assassinate",
        "directorio:assassinate:space:camaguey-province",
    ] {
        explore::choose(&mut assassinate, action);
    }
    // The questions about Cash hide the DONE list, which had the Terror.
    let terror_done = done_results(&assassinate.observe());
    for action in [
        "directorio:assassinate:target:government:troops",
        "directorio:assassinate:cash:remove",
    ] {
        explore::choose(&mut assassinate, action);
    }
    let mut paid_rally_cash = Game::opening();
    paid_rally_cash
        .spaces
        .iter_mut()
        .find(|s| s.id == "havana")
        .unwrap()
        .cash
        .push(crate::CashHolder {
            faction: Faction::Directorio,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Underground,
            cash: 1,
        });
    paid_rally_cash
        .spaces
        .iter_mut()
        .find(|s| s.id == "havana")
        .unwrap()
        .support = 0;
    for action in [
        "pass",
        "directorio:rally",
        "paid-rally:havana:base:2:holders:underground:1",
        "paid-rally:exchange:cash:1:available",
    ] {
        explore::choose(&mut paid_rally_cash, action);
    }
    let mut syndicate_march_start = Start {
        current_card: 17,
        draw_deck: vec![1],
        ..Start::standard(1)
    };
    syndicate_march_start.resources[Faction::Syndicate.index()] = 10;
    let pinar = syndicate_march_start
        .spaces
        .iter_mut()
        .find(|s| s.id == "pinar-del-rio")
        .unwrap();
    pinar.pieces.push(crate::Group {
        faction: Faction::Syndicate,
        kind: crate::Kind::Guerrilla,
        state: crate::State::Underground,
        count: 1,
    });
    pinar.cash.push(crate::CashHolder {
        faction: Faction::Syndicate,
        kind: crate::Kind::Guerrilla,
        state: crate::State::Underground,
        cash: 2,
    });
    let mut syndicate_march = syndicate_march_start.game().unwrap();
    for action in [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:march",
        "march:origin:pinar-del-rio",
        "march:destination:ec-pinar-la-habana",
        "march:group:1:0:cash:2:0",
    ] {
        explore::choose(&mut syndicate_march, action);
    }
    let mut activated_march_start = Start {
        current_card: 17,
        draw_deck: vec![1],
        ..Start::standard(1)
    };
    activated_march_start.resources[Faction::M26.index()] = 10;
    activated_march_start
        .spaces
        .iter_mut()
        .find(|s| s.id == "santiago")
        .unwrap()
        .support = 1;
    let sierra = activated_march_start
        .spaces
        .iter_mut()
        .find(|s| s.id == "sierra-maestra")
        .unwrap();
    sierra.pieces.push(crate::Group {
        faction: Faction::M26,
        kind: crate::Kind::Guerrilla,
        state: crate::State::Active,
        count: 1,
    });
    sierra.cash.push(crate::CashHolder {
        faction: Faction::M26,
        kind: crate::Kind::Guerrilla,
        state: crate::State::Underground,
        cash: 2,
    });
    sierra.cash.push(crate::CashHolder {
        faction: Faction::M26,
        kind: crate::Kind::Guerrilla,
        state: crate::State::Active,
        cash: 1,
    });
    let mut activated_march = activated_march_start.game().unwrap();
    for action in [
        "march",
        "march:origin:sierra-maestra",
        "march:destination:santiago",
        "march:group:2:1:cash:2:1",
    ] {
        explore::choose(&mut activated_march, action);
    }
    // #803: Garrison, Sweep, Transport and Muscle carrying Cash draw PieceLines matching the board.
    let mut garrison_cash = Game::opening();
    garrison_cash
        .spaces
        .iter_mut()
        .find(|s| s.id == "havana")
        .unwrap()
        .cash
        .extend([
            crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: crate::State::Ordinary,
                cash: 2,
            },
            crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Police,
                state: crate::State::Ordinary,
                cash: 1,
            },
        ]);
    for action in [
        "pass",
        "directorio:pass",
        "government:garrison",
        "garrison:origin:havana",
        "garrison:destination:ec-oriente-sierra",
        "garrison:quantity:troops:cash:2:add",
        "garrison:quantity:police:cash:1:add",
        "garrison:plan-move",
    ] {
        explore::choose(&mut garrison_cash, action);
    }
    let mut sweep_cash = Game::opening();
    sweep_cash
        .spaces
        .iter_mut()
        .find(|s| s.id == "havana")
        .unwrap()
        .cash
        .push(crate::CashHolder {
            faction: Faction::Government,
            kind: crate::Kind::Troops,
            state: crate::State::Ordinary,
            cash: 2,
        });
    for action in [
        "pass",
        "directorio:pass",
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:move:la-habana",
        "sweep:origin:havana",
        "sweep:quantity:troops:cash:2:add",
        "sweep:plan-move",
    ] {
        explore::choose(&mut sweep_cash, action);
    }
    let mut transport_cash = Game::opening();
    transport_cash
        .spaces
        .iter_mut()
        .find(|s| s.id == "havana")
        .unwrap()
        .cash
        .push(crate::CashHolder {
            faction: Faction::Government,
            kind: crate::Kind::Troops,
            state: crate::State::Ordinary,
            cash: 2,
        });
    for action in [
        "pass",
        "directorio:pass",
        "government:assault",
        "transport",
        "transport:origin:havana",
    ] {
        explore::choose(&mut transport_cash, action);
    }
    let mut muscle_cash = Game::opening();
    muscle_cash
        .spaces
        .iter_mut()
        .find(|s| s.id == "camaguey-city")
        .unwrap()
        .cash
        .push(crate::CashHolder {
            faction: Faction::Government,
            kind: crate::Kind::Police,
            state: crate::State::Ordinary,
            cash: 2,
        });
    for action in [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:rally",
        "muscle",
        "muscle:to:havana",
        "muscle:take:camaguey-city:1:cash:2",
    ] {
        explore::choose(&mut muscle_cash, action);
    }
    let mut assault_cash = Game::opening();
    for action in ["pass", "directorio:pass", "government:assault"] {
        explore::choose(&mut assault_cash, action);
    }
    {
        let oriente = assault_cash
            .spaces
            .iter_mut()
            .find(|s| s.id == "oriente")
            .unwrap();
        oriente.pieces.push(crate::Group {
            faction: Faction::Government,
            kind: crate::Kind::Troops,
            state: crate::State::Ordinary,
            count: 1,
        });
        oriente.pieces.push(crate::Group {
            faction: Faction::Government,
            kind: crate::Kind::Police,
            state: crate::State::Ordinary,
            count: 1,
        });
        oriente.pieces.push(crate::Group {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Active,
            count: 1,
        });
        oriente.cash.push(crate::CashHolder {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Active,
            cash: 1,
        });
        for (faction, kind, state) in [
            (
                Faction::Government,
                crate::Kind::Troops,
                crate::State::Ordinary,
            ),
            (
                Faction::Government,
                crate::Kind::Police,
                crate::State::Ordinary,
            ),
            (
                Faction::M26,
                crate::Kind::Guerrilla,
                crate::State::Underground,
            ),
        ] {
            assault_cash
                .available
                .iter_mut()
                .find(|g| g.faction == faction && g.kind == kind && g.state == state)
                .unwrap()
                .count -= 1;
        }
    }
    explore::choose(&mut assault_cash, "assault:oriente:26july");
    explore::choose(&mut assault_cash, "assault:cash:remove");

    let mut garrison_assault_cash = Game::opening();
    {
        let ec = garrison_assault_cash
            .spaces
            .iter_mut()
            .find(|s| s.id == "ec-oriente-sierra")
            .unwrap();
        ec.pieces.push(crate::Group {
            faction: Faction::Government,
            kind: crate::Kind::Troops,
            state: crate::State::Ordinary,
            count: 1,
        });
        ec.pieces.push(crate::Group {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Active,
            count: 1,
        });
        ec.cash.push(crate::CashHolder {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Active,
            cash: 1,
        });
        for (faction, kind, state) in [
            (
                Faction::Government,
                crate::Kind::Troops,
                crate::State::Ordinary,
            ),
            (
                Faction::M26,
                crate::Kind::Guerrilla,
                crate::State::Underground,
            ),
        ] {
            garrison_assault_cash
                .available
                .iter_mut()
                .find(|g| g.faction == faction && g.kind == kind && g.state == state)
                .unwrap()
                .count -= 1;
        }
    }
    for action in [
        "pass",
        "directorio:pass",
        "government:garrison",
        "garrison:commit-moves",
    ] {
        explore::choose(&mut garrison_assault_cash, action);
    }

    let mut air_strike_cash = Game::opening();
    {
        let oriente = air_strike_cash
            .spaces
            .iter_mut()
            .find(|s| s.id == "oriente")
            .unwrap();
        oriente.pieces.push(crate::Group {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Active,
            count: 1,
        });
        oriente.cash.push(crate::CashHolder {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Active,
            cash: 1,
        });
        air_strike_cash
            .available
            .iter_mut()
            .find(|g| {
                g.faction == Faction::M26
                    && g.kind == crate::Kind::Guerrilla
                    && g.state == crate::State::Underground
            })
            .unwrap()
            .count -= 1;
    }
    for action in [
        "pass",
        "directorio:pass",
        "government:assault",
        "air-strike",
        "air-strike:strike:oriente:26july:guerrilla",
    ] {
        explore::choose(&mut air_strike_cash, action);
    }

    let mut kidnap_cash = Game::opening();
    kidnap_cash.resources[Faction::M26.index()] = 5;
    kidnap_cash
        .spaces
        .iter_mut()
        .find(|s| s.id == "santiago")
        .unwrap()
        .cash
        .push(crate::CashHolder {
            faction: Faction::Government,
            kind: crate::Kind::Troops,
            state: crate::State::Ordinary,
            cash: 1,
        });
    for action in ["terror", "kidnap"] {
        explore::choose(&mut kidnap_cash, action);
    }

    // #807: Syndicate Rally → Launder → free Limited March spends 1 Cash and moves with remaining
    // Cash; 26July Terror → Launder → free Limited Terror in the same space keeps the earlier
    // Terror's recorded level and draws only the Launder and the free Terror.
    let mut syndicate_launder_march_start = Start {
        current_card: 17,
        draw_deck: vec![1],
        ..Start::standard(1)
    };
    syndicate_launder_march_start.resources[Faction::Syndicate.index()] = 10;
    let pinar = syndicate_launder_march_start
        .spaces
        .iter_mut()
        .find(|s| s.id == "pinar-del-rio")
        .unwrap();
    pinar.pieces.push(crate::Group {
        faction: Faction::Syndicate,
        kind: crate::Kind::Guerrilla,
        state: crate::State::Underground,
        count: 1,
    });
    pinar.cash.push(crate::CashHolder {
        faction: Faction::Syndicate,
        kind: crate::Kind::Guerrilla,
        state: crate::State::Underground,
        cash: 2,
    });
    let mut syndicate_launder_march = syndicate_launder_march_start.game().unwrap();
    for action in [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "launder",
        "syndicate:march",
        "march:origin:pinar-del-rio",
        "march:destination:ec-pinar-la-habana",
        "march:group:1:0:cash:1:0",
    ] {
        explore::choose(&mut syndicate_launder_march, action);
    }

    // #807: Free Limited Rally, Directorio's free Terror, and Syndicate's free Terror removing a
    // Launder Cash marker on first effect, so every insurgent Operation that can remove Cash via
    // Launder has its ON COMMIT and DONE piece lines compared against the board.
    let mut m26_launder_rally = Game::opening();
    m26_launder_rally.resources[Faction::M26.index()] = 5;
    {
        let sierra = m26_launder_rally
            .spaces
            .iter_mut()
            .find(|s| s.id == "sierra-maestra")
            .unwrap();
        sierra.pieces.push(crate::Group {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Underground,
            count: 1,
        });
        sierra.cash.push(crate::CashHolder {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Underground,
            cash: 1,
        });
        m26_launder_rally
            .available
            .iter_mut()
            .find(|g| {
                g.faction == Faction::M26
                    && g.kind == crate::Kind::Guerrilla
                    && g.state == crate::State::Underground
            })
            .unwrap()
            .count -= 1;
    }
    for action in [
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "launder",
        "rally",
    ] {
        explore::choose(&mut m26_launder_rally, action);
    }

    let mut directorio_launder_terror = Game::opening();
    directorio_launder_terror.resources[Faction::Directorio.index()] = 5;
    {
        let las_villas = directorio_launder_terror
            .spaces
            .iter_mut()
            .find(|s| s.id == "las-villas")
            .unwrap();
        las_villas.pieces.push(crate::Group {
            faction: Faction::Directorio,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Underground,
            count: 2,
        });
        las_villas.cash.push(crate::CashHolder {
            faction: Faction::Directorio,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Underground,
            cash: 1,
        });
        directorio_launder_terror
            .available
            .iter_mut()
            .find(|g| {
                g.faction == Faction::Directorio
                    && g.kind == crate::Kind::Guerrilla
                    && g.state == crate::State::Underground
            })
            .unwrap()
            .count -= 2;
    }
    for action in [
        "pass",
        "directorio:terror",
        "terror:las-villas",
        "launder",
        "directorio:terror",
    ] {
        explore::choose(&mut directorio_launder_terror, action);
    }

    let mut syndicate_launder_terror_start = Start {
        current_card: 17,
        draw_deck: vec![1],
        ..Start::standard(1)
    };
    syndicate_launder_terror_start.resources[Faction::Syndicate.index()] = 10;
    let matanzas = syndicate_launder_terror_start
        .spaces
        .iter_mut()
        .find(|s| s.id == "matanzas")
        .unwrap();
    matanzas.pieces.push(crate::Group {
        faction: Faction::Syndicate,
        kind: crate::Kind::Guerrilla,
        state: crate::State::Underground,
        count: 2,
    });
    matanzas.cash.push(crate::CashHolder {
        faction: Faction::Syndicate,
        kind: crate::Kind::Guerrilla,
        state: crate::State::Underground,
        cash: 1,
    });
    let mut syndicate_launder_terror = syndicate_launder_terror_start.game().unwrap();
    for action in [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:terror",
        "terror:matanzas",
        "launder",
        "syndicate:terror",
    ] {
        explore::choose(&mut syndicate_launder_terror, action);
    }

    let mut m26_launder_terror = Game::opening();
    m26_launder_terror.resources[Faction::M26.index()] = 5;
    {
        let sierra = m26_launder_terror
            .spaces
            .iter_mut()
            .find(|s| s.id == "sierra-maestra")
            .unwrap();
        sierra.pieces.push(crate::Group {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Underground,
            count: 2,
        });
        sierra.cash.push(crate::CashHolder {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: crate::State::Underground,
            cash: 1,
        });
        m26_launder_terror
            .available
            .iter_mut()
            .find(|g| {
                g.faction == Faction::M26
                    && g.kind == crate::Kind::Guerrilla
                    && g.state == crate::State::Underground
            })
            .unwrap()
            .count -= 2;
    }
    for action in [
        "terror",
        "terror:sierra-maestra:opposition",
        "launder",
        "terror",
    ] {
        explore::choose(&mut m26_launder_terror, action);
    }

    for (mut game, action) in [
        (rally, "rally:sierra-maestra:place:4"),
        (assassinate, "directorio:assassinate:cash:remove"),
        (paid_rally_cash, "paid-rally:exchange:commit"),
        (syndicate_march, "march:finish"),
        (activated_march, "march:resolve-plan"),
        (garrison_cash, "garrison:commit-moves"),
        (sweep_cash, "sweep:commit"),
        (transport_cash, "transport:move:sierra-maestra:2:cash:2"),
        (muscle_cash, "muscle:commit"),
        (assault_cash, "assault:seize:government:police"),
        (
            garrison_assault_cash,
            "garrison:assault:ec-oriente-sierra:m26=1",
        ),
        (air_strike_cash, "air-strike:cash:remove"),
        (
            kidnap_cash,
            "kidnap:ransom:government:troops:1:to:26july:underground",
        ),
        (syndicate_launder_march, "march:finish"),
        (m26_launder_terror, "terror:sierra-maestra:neutral"),
        (m26_launder_rally, "paid-rally:sierra-maestra:place:1"),
        (directorio_launder_terror, "terror:las-villas"),
        (syndicate_launder_terror, "terror:matanzas"),
    ] {
        let before = game.observe();
        let id = format!("{}:{action}", before.revision);
        let commit = before.choices.iter().find(|c| c.id == id).unwrap();
        let old = done_results(&before);
        explore::choose(&mut game, action);
        let after = game.observe();
        let mut done = done_results(&after);
        done.retain(|item| !old.contains(item) && !terror_done.contains(item));
        let change = board_change(&before, &after);
        assert!(!change.is_empty(), "{action}");
        for items in [commit.on_commit(), &done] {
            let (told, right) = draws(items, &change);
            assert!(right, "{action} drew {told:?}, not {change:?}: {items:#?}");
        }
        assert_eq!(
            choice::misdrawn(commit.on_commit(), &done),
            Vec::<String>::new()
        );
    }
}

/// The items that the panel lists under DONE, on whichever page.
fn done_results(view: &Observation) -> Vec<crate::ResultItem> {
    let column = if let Some(ended) = execution::ending(view) {
        ended.column
    } else {
        choice::panel_lines(view)
    };
    let done = column
        .lists
        .into_iter()
        .filter(|list| list.commit.is_none());
    done.flat_map(|list| list.results).collect()
}
/// The choices of a group of which only some hold Cash stay on one line of the commit button. Directorio's and Syndicate's Guerrillas have the
/// longest names.
#[test]
fn attack_targets_with_and_without_cash_fit_on_one_line() {
    use crate::{CashHolder, Group, Kind, State};
    let mut start = Start::standard(1);
    start.random = Start::prepared(5).random;
    // Operation Fisherman prints 26July first.
    start.current_card = 14;
    start.draw_deck.retain(|card| *card != 14);
    let space = start.spaces.iter_mut().find(|s| s.id == "las-villas");
    let space = space.unwrap();
    let group = |faction, state, count| Group {
        faction,
        kind: Kind::Guerrilla,
        state,
        count,
    };
    space.pieces = vec![group(Faction::M26, State::Active, 6)];
    for faction in [Faction::Directorio, Faction::Syndicate] {
        for state in [State::Underground, State::Active] {
            space.pieces.push(group(faction, state, 2));
            space.cash.push(CashHolder {
                faction,
                kind: Kind::Guerrilla,
                state,
                cash: 1,
            });
        }
    }
    let mut game = start.game().unwrap();
    for action in ["attack", "attack:las-villas", "attack:roll"] {
        explore::choose(&mut game, action);
    }
    let view = game.observe();
    let holders = |c: &&crate::Choice| c.action().contains(":holder:");
    assert_eq!(view.choices.iter().filter(holders).count(), 4);
    assert_eq!(choice::check_panel_row_and_commit_fit(&view), [""; 0]);
}
/// Assassinate names the piece to take on one line of the commit button, and then who gets its Cash
/// on one line of the row and of the button, in four arrangements of the four Cash markers in one
/// space (#849). No two choices of one of its lists read the same there.
#[test]
fn assassinate_choices_with_and_without_cash_fit_on_one_line() {
    use crate::{CashHolder, Group, Kind, State};
    use Faction::{Directorio, Government, M26, Syndicate};
    use State::{Active, Ordinary, Underground};
    let mut start = Start::standard(1);
    start.random = Start::prepared(5).random;
    // Rodríguez Loeches prints Directorio first.
    start.current_card = 26;
    start.draw_deck.retain(|card| *card != 26);
    let at = start.spaces.iter().position(|s| s.id == "las-villas");
    let at = at.unwrap();
    let guerrillas = Kind::Guerrilla;
    start.spaces[at].pieces = [
        (Directorio, guerrillas, Underground, 4),
        (Directorio, guerrillas, Active, 1),
        (M26, guerrillas, Underground, 2),
        (M26, guerrillas, Active, 2),
        (Syndicate, guerrillas, Underground, 4),
        (Syndicate, guerrillas, Active, 2),
        (Government, Kind::Troops, Ordinary, 2),
        (Government, Kind::Police, Ordinary, 2),
    ]
    .map(|(faction, kind, state, count)| Group {
        faction,
        kind,
        state,
        count,
    })
    .to_vec();
    let mut wrong = vec![];
    let mut check = |game: &Game| {
        let view = game.observe();
        wrong.extend(choice::check_panel_row_and_commit_fit(&view));
        let own = |c: &&crate::Choice| c.action().starts_with("directorio:assassinate:");
        let mut labels: Vec<_> = view.choices.iter().filter(own).map(|c| &c.label).collect();
        labels.sort();
        let twice = labels.windows(2).filter(|pair| pair[0] == pair[1]);
        wrong.extend(twice.map(|pair| format!("two choices read {:?}", pair[0])));
    };
    let mut assassinated = 0;
    for held in [
        // Every face of enemy Guerrilla, with and without Cash.
        [
            (M26, guerrillas, Underground),
            (M26, guerrillas, Active),
            (Syndicate, guerrillas, Underground),
            (Syndicate, guerrillas, Active),
        ],
        // Directorio's and Government's pieces as the ones that hold Cash already.
        [
            (Directorio, guerrillas, Underground),
            (Directorio, guerrillas, Active),
            (Government, Kind::Troops, Ordinary),
            (Government, Kind::Police, Ordinary),
        ],
        // The highest numbers that a holder can have, on each side.
        [(Syndicate, guerrillas, Underground); 4],
        [
            (Directorio, guerrillas, Underground),
            (Directorio, guerrillas, Underground),
            (Directorio, guerrillas, Underground),
            (Syndicate, guerrillas, Underground),
        ],
    ] {
        start.spaces[at].cash = held
            .map(|(faction, kind, state)| CashHolder {
                faction,
                kind,
                state,
                cash: 1,
            })
            .to_vec();
        let mut game = start.clone().game().unwrap();
        for action in [
            "directorio:terror",
            "terror:las-villas",
            "directorio:assassinate",
            "directorio:assassinate:space:las-villas",
        ] {
            explore::choose(&mut game, action);
        }
        check(&game);
        for target in game.observe().choices {
            if !target
                .action()
                .starts_with("directorio:assassinate:target:")
            {
                continue;
            }
            let mut game = game.clone();
            explore::choose(&mut game, target.action());
            check(&game);
            if game.observe().cash_question.is_none() {
                continue;
            }
            assassinated += 1;
            explore::choose(&mut game, "directorio:assassinate:cash:remove");
            check(&game);
        }
    }
    // The four holders that are alike are one choice.
    assert_eq!(assassinated, 4 + 2 + 1 + 1);
    assert_eq!(wrong, [""; 0]);
}

/// Each way to take a ransom names the piece that loses the Cash and the Guerrilla that takes it on
/// one line of its row, and the latter on one line of the commit button, also where both faces and
/// amounts tell them apart (R 4.3.3, 4.5.2).
#[test]
fn ransom_choices_fit_on_one_line() {
    use crate::{CashHolder, Group, Kind, State};
    use Faction::{M26, Syndicate};
    use State::{Active, Open, Underground};
    let mut start = Start::standard(1);
    // Operation Fisherman prints 26July first.
    start.current_card = 14;
    start.draw_deck.retain(|card| *card != 14);
    let space = start.spaces.iter_mut().find(|s| s.id == "las-villas");
    let space = space.unwrap();
    space.pieces = [
        (M26, Kind::Guerrilla, Underground, 2),
        (M26, Kind::Guerrilla, Active, 1),
        (Syndicate, Kind::Guerrilla, Underground, 2),
        (Syndicate, Kind::Casino, Open, 1),
    ]
    .map(|(faction, kind, state, count)| Group {
        faction,
        kind,
        state,
        count,
    })
    .to_vec();
    space.cash = [(M26, 1), (Syndicate, 2), (Syndicate, 1)]
        .map(|(faction, cash)| CashHolder {
            faction,
            kind: Kind::Guerrilla,
            state: Underground,
            cash,
        })
        .to_vec();
    let mut game = start.game().unwrap();
    for action in ["terror", "kidnap:las-villas:syndicate"] {
        explore::choose(&mut game, action);
    }
    let view = game.observe();
    let ransoms = |c: &&crate::Choice| c.action().starts_with("kidnap:ransom:");
    let labels: Vec<_> = view.choices.iter().filter(ransoms).collect();
    let mut labels: Vec<_> = labels.iter().map(|c| &*c.label).collect();
    labels.sort_unstable();
    let from = ["(1 Cash)", "(2 Cash)"].map(|held| {
        ["Active", "Underground", "Underground (1 Cash)"]
            .map(|to| format!("Underground {held} → 26July {to}"))
    });
    assert_eq!(labels, from.concat());
    assert_eq!(choice::check_panel_row_and_commit_fit(&view), [""; 0]);
}
