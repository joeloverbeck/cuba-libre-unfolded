//! #61: 26July's 1st Eligible decision on card 17, Pass, going back before the first
//! effect, the executing faction and the Eligibility record.
//!
//! Expected values come from the Living Rules (March 2019) and the accepted prepared
//! position (deacd635), not from the engine:
//! - R 2.3.2: card 17's order is 26July, Directorio, Government, Syndicate; the
//!   leftmost Eligible is 1st Eligible, the next 2nd Eligible.
//! - R 2.3.3: a Passing 1st Eligible faction gains +1 Resource (26July 0 → 1), stays
//!   Eligible, and the next leftmost Eligible (Directorio) replaces it as 1st Eligible.
//! - R 2.3.4: a 1st Eligible faction may Pass, execute an Operation with or without a
//!   Special Activity, or execute the Event. After an Operation, the 2nd Eligible may
//!   execute a Limited Operation, or the Event after an Operation with Special Activity.
//! - R 2.3.7: Eligibility is adjusted only after the card, so nobody is Ineligible here.
//! - R 1.5.1: Resources transfer only to or from an executing faction.
//! - 26July's Operations are Rally, March, Attack and Terror (R 3.3.1–3.3.4); Infiltrate
//!   accompanies Rally or March, Ambush Attack, Kidnap Terror (R 4.3.1–4.3.3).
//!
//! Local policy, not publisher rulings (#58): going back to the action choice before
//! the first effect; transfers open once Terror is chosen; a pending Transfer request
//! is withdrawn by going back or by ending the Operation.
use cuba_libre_unfolded::{
    ActionChoice, EventOutcome, EventProgress, Faction, Game, RallyAction, Refusal, SequenceBox,
};

use crate::inspection_only::INSPECTION_ONLY;

const INITIAL: [u8; 4] = [6, 0, 5, 15];

/// The refused option that the tests share (`tests/support/inspection_only.rs`) is offered to
/// 26July at the opening, and completing it requires choosing its Operation first. When a change
/// makes it playable, this fails: change the constant, and run the native tests that use it.
#[test]
fn the_inspection_only_option_is_offered_and_refused_at_the_opening() {
    let mut game = Game::opening();
    let view = game.observe();
    let choices: Vec<_> = view
        .choices
        .iter()
        .filter(|c| c.action() == INSPECTION_ONLY)
        .collect();
    assert!(!choices.is_empty(), "{INSPECTION_ONLY} is not offered");
    for choice in &choices {
        assert!(
            !choice.supported,
            "{} is playable: change `tests/support/inspection_only.rs`",
            choice.action()
        );
    }
    let refusal = game
        .submit(Faction::M26, 0, &format!("0:{INSPECTION_ONLY}"))
        .unwrap_err();
    assert!(refusal.contains("Choose March"), "{refusal}");
    assert_eq!(game, Game::opening());
}

fn choose(game: &mut Game, action: &str) {
    let view = game.observe();
    let id = format!("{}:{action}", view.revision);
    let owner = view
        .choices
        .iter()
        .find(|c| c.id == id)
        .map_or(view.owner, |c| c.owner);
    game.submit(owner, view.revision, &id)
        .unwrap_or_else(|e| panic!("{id}: {e}"));
}

fn offered(game: &Game, action: &str) -> bool {
    let view = game.observe();
    view.choices
        .iter()
        .any(|c| c.id == format!("{}:{action}", view.revision) && c.supported)
}

/// Every submission is refused and changes neither the state nor the randomness.
fn refused(game: &mut Game, owner: Faction, actions: &[&str]) {
    let before = game.clone();
    let revision = game.observe().revision;
    for action in actions {
        let id = format!("{revision}:{action}");
        assert!(game.submit(owner, revision, &id).is_err(), "accepted {id}");
        assert_eq!(*game, before, "{id} changed the game");
    }
}

#[test]
fn the_task_opens_on_the_first_eligible_decision_with_every_26july_option_listed() {
    let game = Game::opening();
    let view = game.observe();
    assert_eq!(view.revision, 0);
    assert_eq!(view.owner, Faction::M26);
    assert_eq!(view.action, ActionChoice::Open);
    assert_eq!(view.executing, None);
    assert!(!view.finished);
    assert_eq!(view.resources, INITIAL);
    assert_eq!(
        view.spaces,
        crate::terror_chosen(Game::opening()).observe().spaces
    );
    assert!(!view.operation.contains("Full Terror"));
    let listed: Vec<_> = view
        .choices
        .iter()
        .map(|c| (c.id.as_str(), c.supported, c.accompanies.as_deref()))
        .collect();
    assert_eq!(
        listed,
        [
            ("0:pass", true, None),
            ("0:event:unshaded", true, None),
            ("0:event:shaded", true, None),
            ("0:rally", true, None),
            ("0:rally:infiltrate", false, Some("0:rally")),
            ("0:march", true, None),
            ("0:march:infiltrate", false, Some("0:march")),
            ("0:attack", true, None),
            ("0:attack:ambush", false, Some("0:attack")),
            ("0:terror", true, None),
            ("0:terror:kidnap", false, Some("0:terror")),
        ]
    );
    assert!(view.choices.iter().all(|c| c.owner == Faction::M26));
    // Card 17's two texts, from the admitted card face.
    let choice = |id: &str| view.choices.iter().find(|c| c.id == id).unwrap();
    let label = |id: &str| {
        let c = choice(id);
        format!("{} {}", c.label, c.explanation)
    };
    assert!(label("0:event:unshaded").contains("free Rallies in each space it has a Base"));
    assert!(label("0:event:shaded").contains("All 26July Guerrillas Active"));
    // Infiltrate is a live choice inside its Operation, not an opening commitment.
    assert!(!label("0:rally").contains("not in this task"));
    let with_rally = choice("0:rally:infiltrate");
    assert!(with_rally.explanation.contains("Choose Rally"));
    assert_eq!(with_rally.refusal, Some(Refusal::EarlierStep));
    assert_eq!(
        with_rally.remedies,
        ["Choose Rally and fund its first space"]
    );
    let with_march = choice("0:march:infiltrate");
    assert!(with_march.explanation.contains("Choose March"));
    assert_eq!(with_march.refusal, Some(Refusal::EarlierStep));
    assert_eq!(with_march.remedies, ["Choose March"]);
    // Kidnap is part of this task, chosen during Terror rather than refused as absent.
    assert!(!label("0:terror:kidnap").contains("not in this task"));
    let kidnap = choice("0:terror:kidnap");
    assert_eq!(kidnap.label, "Kidnap · with Terror · offered once chosen");
    assert_eq!(kidnap.remedies, ["Choose Terror"]);
    assert!(
        view.choices
            .iter()
            .filter(|c| !matches!(
                c.id.as_str(),
                "0:terror:kidnap" | "0:attack:ambush" | "0:rally:infiltrate" | "0:march:infiltrate"
            ))
            .all(|c| c.remedies.is_empty())
    );
    let terror = choice("0:terror");
    assert_eq!(terror.label, "Terror · Operation");
    // R 3.3.4, in GLOSSARY.md's term for the marker ("Terror marker", not "Terror").
    assert!(label("0:terror").contains("gets a Terror marker"));
}

#[test]
fn unsupported_options_and_execution_choices_are_refused_without_effect() {
    let mut game = Game::opening();
    refused(
        &mut game,
        Faction::M26,
        &[
            "rally:infiltrate",
            "march:infiltrate",
            "attack:ambush",
            "terror:kidnap",
            // Execution choices exist only once Terror is chosen.
            "transfer",
            "give:0:0",
            "ask:3:1",
            "authorize:0",
            "remove",
            "terror:finish",
            "kidnap",
            "terror:santiago:opposition",
            "back-to-choice",
        ],
    );
    refused(&mut game, Faction::Directorio, &["pass", "terror"]);
    assert!(game.submit(Faction::M26, 1, "1:pass").is_err());
    assert_eq!(game, Game::opening());
    // The refusal names the reason rather than only rejecting the identity:
    // `the_inspection_only_option_is_offered_and_refused_at_the_opening`.
}

#[test]
fn pass_gains_one_resource_keeps_26july_eligible_and_makes_directorio_first_eligible() {
    let mut game = Game::opening();
    let opening = game.clone();
    choose(&mut game, "pass");
    let view = game.observe();
    assert_eq!(view.resources, [6, 1, 5, 15]);
    assert_eq!(view.revision, 1);
    assert_eq!(view.action, ActionChoice::Pass);
    assert!(view.finished);
    assert_eq!(view.owner, Faction::Directorio);
    assert_eq!(view.executing, None);
    assert_eq!(
        view.choices
            .iter()
            .map(|c| (c.id.as_str(), c.supported))
            .collect::<Vec<_>>(),
        [
            ("1:directorio:pass", true),
            ("1:event:unshaded", true),
            ("1:event:shaded", true),
            ("1:directorio:rally", true),
            ("1:directorio:march", true),
            ("1:directorio:attack", true),
            ("1:directorio:terror", true),
            ("1:directorio:subvert", false),
            ("1:directorio:ambush", false),
            ("1:directorio:assassinate", false),
        ]
    );
    assert_eq!(
        view.next.as_ref().unwrap().options,
        [
            "Pass",
            "Operation (with or without a Special Activity)",
            "Event"
        ]
    );
    // Nothing else changes: no piece, Terror, card, deck or randomness.
    assert_eq!(view.spaces, opening.observe().spaces);
    assert_eq!(view.available, opening.observe().available);
    assert_eq!((view.current_card, view.draw_count), (17, 34));
    assert_eq!(game.random_state(), opening.random_state());
    assert_eq!(view.eligible, [true; 4]);
    assert_eq!(view.passed, [false, true, false, false]);
    let e = &view.eligibility;
    assert_eq!(
        e.order,
        [
            Faction::M26,
            Faction::Directorio,
            Faction::Government,
            Faction::Syndicate
        ]
    );
    assert_eq!(e.eligible, [true; 4]);
    assert_eq!(
        (e.first, e.second),
        (Faction::Directorio, Some(Faction::Government))
    );
    assert_eq!(e.m26_box, Some(SequenceBox::Pass));
    // The task has ended: nothing further, including transfers, is accepted.
    for owner in Faction::ALL {
        refused(
            &mut game,
            owner,
            &[
                "pass",
                "terror",
                "transfer",
                "terror:finish",
                "back-to-choice",
            ],
        );
    }
}

#[test]
fn eligibility_shows_order_and_roles_at_the_choice_during_terror_and_after_each_ending() {
    let order = [
        Faction::M26,
        Faction::Directorio,
        Faction::Government,
        Faction::Syndicate,
    ];
    let mut game = Game::opening();
    let e = game.observe().eligibility;
    assert_eq!((e.order, e.eligible), (order, [true; 4]));
    assert_eq!(
        (e.first, e.second, e.m26_box),
        (Faction::M26, Some(Faction::Directorio), None)
    );
    choose(&mut game, "terror");
    // The cylinder is placed when the action is completed (R 2.3, record steps).
    let e = game.observe().eligibility;
    assert_eq!(
        (e.first, e.second, e.m26_box),
        (Faction::M26, Some(Faction::Directorio), None)
    );
    let mut only = game.clone();
    // Finish Terror needs a resolved space (#563): Syndicate funds Oriente's.
    for action in [
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente:opposition",
        "terror:finish",
    ] {
        choose(&mut only, action);
    }
    let view = only.observe();
    assert_eq!(
        (view.eligibility.first, view.eligibility.second),
        (Faction::M26, Some(Faction::Directorio))
    );
    assert_eq!(view.eligibility.m26_box, Some(SequenceBox::OperationOnly));
    assert_eq!(
        (view.eligible, view.eligibility.eligible),
        ([true; 4], [true; 4])
    );
    assert_eq!(view.passed, [false; 4]);
    assert_eq!(
        view.next.as_ref().unwrap().options,
        ["Pass", "Limited Operation"]
    );
    // Seed 5 is a diagnostic input whose actual shared roll is 3 (tests/integration/terror.rs).
    let mut special = Game::opening_with_seed(5);
    choose(&mut special, "terror");
    choose(&mut special, "kidnap");
    choose(&mut special, "kidnap:roll");
    choose(&mut special, "terror:santiago:opposition");
    choose(&mut special, "terror:finish");
    let view = special.observe();
    assert_eq!(view.resources, [3, 2, 5, 15]);
    assert_eq!(
        view.eligibility.m26_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(view.eligibility.eligible, [true; 4]);
    assert_eq!(
        view.next.as_ref().unwrap().options,
        ["Pass", "Limited Operation", "Event"]
    );
}

#[test]
fn transfers_are_offered_only_while_26july_executes_terror() {
    let mut game = Game::opening();
    assert!(!offered(&game, "transfer"));
    choose(&mut game, "terror");
    let view = game.observe();
    assert_eq!(view.executing, Some(Faction::M26));
    assert_eq!(view.revision, 1);
    assert!(offered(&game, "transfer"));
    choose(&mut game, "transfer");
    assert_eq!(game.observe().executing, Some(Faction::M26));
    choose(&mut game, "ask:3:0");
    let view = game.observe();
    assert_eq!(view.owner, Faction::Syndicate);
    assert_eq!(view.executing, Some(Faction::M26));
    choose(&mut game, "decline");
    let mut finished = game.clone();
    // Finish Terror needs a resolved space (#563): Syndicate funds Oriente's.
    for action in [
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente:opposition",
        "terror:finish",
    ] {
        choose(&mut finished, action);
    }
    assert_eq!(finished.observe().executing, None);
    assert!(
        !finished
            .observe()
            .choices
            .iter()
            .any(|c| c.id.ends_with(":transfer"))
    );
    refused(&mut finished, Faction::M26, &["transfer"]);
    let mut passed = Game::opening();
    choose(&mut passed, "pass");
    assert_eq!(passed.observe().executing, None);
    refused(&mut passed, Faction::M26, &["transfer"]);
}

#[test]
fn going_back_is_allowed_before_the_first_effect_and_restores_the_choice() {
    let mut game = Game::opening();
    choose(&mut game, "terror");
    assert!(offered(&game, "back-to-choice"));
    // None of these is an effect: a menu opened and left, a declined request, an
    // authorized zero, a Wait, and a removal opened and cancelled. A removal waits for
    // the Resource Terror's first space needs (#563), so 26July borrows 1 from
    // Syndicate and gives it back.
    choose(&mut game, "transfer");
    choose(&mut game, "back");
    choose(&mut game, "transfer");
    choose(&mut game, "ask:0:0");
    choose(&mut game, "decline");
    choose(&mut game, "transfer");
    choose(&mut game, "ask:2:0");
    choose(&mut game, "authorize:0");
    choose(&mut game, "transfer");
    choose(&mut game, "ask:3:0");
    choose(&mut game, "wait");
    assert!(offered(&game, "back-to-choice"), "a Wait is no effect");
    choose(&mut game, "reopen");
    choose(&mut game, "decline");
    for action in [
        "transfer",
        "ask:3:1",
        "authorize:1",
        "remove",
        "done-removal",
    ] {
        choose(&mut game, action);
    }
    for action in ["transfer", "give:3:1"] {
        choose(&mut game, action);
    }
    assert!(offered(&game, "back-to-choice"));
    let revision = game.observe().revision;
    choose(&mut game, "back-to-choice");
    let view = game.observe();
    assert_eq!(view.revision, revision + 1);
    assert_eq!(view.action, ActionChoice::Open);
    assert_eq!(view.executing, None);
    assert_eq!(view.owner, Faction::M26);
    assert_eq!(view.resources, INITIAL);
    let mut expected = Game::opening().observe();
    expected.revision = view.revision;
    expected.choices = view.choices.clone();
    assert_eq!(view, expected);
    assert!(
        view.choices
            .iter()
            .all(|c| c.id.starts_with(&format!("{}:", view.revision)))
    );
    // The choice is open again: Pass is still possible after exploring Terror.
    choose(&mut game, "pass");
    assert_eq!(game.observe().resources, [6, 1, 5, 15]);
}

#[test]
fn going_back_withdraws_a_pending_transfer_request_without_moving_resources() {
    let mut game = Game::opening();
    choose(&mut game, "terror");
    choose(&mut game, "transfer");
    choose(&mut game, "ask:3:2");
    let view = game.observe();
    assert_eq!(view.owner, Faction::Syndicate);
    let back = view
        .choices
        .iter()
        .find(|c| c.id == format!("{}:back-to-choice", view.revision))
        .unwrap();
    // The requester withdraws its own request; the giver keeps its own decision.
    assert_eq!(back.owner, Faction::M26);
    assert!(
        view.choices
            .iter()
            .filter(|c| [
                "authorize:0",
                "authorize:2",
                "authorize:15",
                "decline",
                "wait"
            ]
            .iter()
            .any(|a| c.id == format!("{}:{a}", view.revision)))
            .all(|c| c.owner == Faction::Syndicate)
    );
    refused(&mut game, Faction::Syndicate, &["back-to-choice"]);
    refused(
        &mut game,
        Faction::M26,
        &["authorize:2", "authorize:0", "decline"],
    );
    choose(&mut game, "back-to-choice");
    let view = game.observe();
    assert_eq!(view.action, ActionChoice::Open);
    assert_eq!(view.transfer, None);
    assert_eq!(view.resources, INITIAL);
    assert_eq!(view.owner, Faction::M26);
}

/// Terror's Finish waits for a request to be answered or withdrawn, as every Operation's does.
#[test]
fn a_pending_request_is_withdrawn_before_terror_finishes() {
    let mut game = Game::opening();
    for action in [
        "terror",
        "transfer",
        "ask:0:1",
        "authorize:1",
        "terror:oriente:opposition",
        "transfer",
        "ask:0:1",
    ] {
        choose(&mut game, action);
    }
    refused(&mut game, Faction::M26, &["terror:finish"]);
    choose(&mut game, "withdraw-request");
    choose(&mut game, "terror:finish");
    let view = game.observe();
    assert!(view.finished);
    assert_eq!(view.transfer, None);
    assert_eq!(view.resources, [INITIAL[0] - 1, 0, INITIAL[2], INITIAL[3]]);
    assert_eq!(view.executing, None);
    assert_eq!(view.eligibility.m26_box, Some(SequenceBox::OperationOnly));
}

#[test]
fn going_back_is_refused_after_each_kind_of_effect() {
    let terror = || {
        let mut game = Game::opening_with_seed(5);
        choose(&mut game, "terror");
        game
    };
    let back_refused = |game: &mut Game| {
        assert!(!offered(game, "back-to-choice"));
        refused(game, Faction::M26, &["back-to-choice"]);
    };
    // An authorized transfer, or one returned in full, is no effect (R 1.5.1; owner's
    // decision of 2026-12-10, #531): going back is still offered.
    let mut game = terror();
    choose(&mut game, "transfer");
    choose(&mut game, "ask:0:1");
    choose(&mut game, "authorize:1");
    assert!(offered(&game, "back-to-choice"));
    choose(&mut game, "transfer");
    choose(&mut game, "give:0:1");
    assert_eq!(game.observe().resources, INITIAL);
    assert!(offered(&game, "back-to-choice"));
    // A resolved Terror (its payment needs Resources, so it follows a transfer here)
    // refuses going back.
    choose(&mut game, "transfer");
    choose(&mut game, "ask:2:1");
    choose(&mut game, "authorize:1");
    choose(&mut game, "terror:oriente:opposition");
    back_refused(&mut game);
    // A Kidnap roll.
    let mut game = terror();
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    back_refused(&mut game);
    // A removal (it waits for the Resource Terror's first space needs, #563).
    let mut game = terror();
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        choose(&mut game, action);
    }
    choose(&mut game, "remove");
    choose(&mut game, "remove:sierra-maestra:base:1");
    choose(&mut game, "done-removal");
    back_refused(&mut game);
    // While a request is pending after an effect, the requester cannot go back either.
    choose(&mut game, "transfer");
    choose(&mut game, "ask:3:0");
    assert!(
        !game
            .observe()
            .choices
            .iter()
            .any(|c| c.id.ends_with(":back-to-choice"))
    );
}

#[test]
fn free_rally_offers_zero_through_four_and_zero_finishes_the_space() {
    // Living Rules 3.3.1: up to 2 × (1 Base + 1 population), with 12 available.
    let [_, mut game] = crate::explore::event_starts();
    choose(&mut game, "rally:beneficiary:26july");
    let before = game.observe();
    let prefix = "rally:sierra-maestra:place:";
    let amounts: Vec<_> = before
        .choices
        .iter()
        .filter(|c| c.supported)
        .filter_map(|c| c.action().strip_prefix(prefix))
        .collect();
    assert_eq!(amounts, ["0", "1", "2", "3", "4"]);
    refused(&mut game, Faction::M26, &["rally:sierra-maestra:place:5"]);

    choose(&mut game, "rally:sierra-maestra:place:0");
    let after = game.observe();
    assert_eq!(after.spaces, before.spaces);
    assert_eq!(after.available, before.available);
    assert_eq!(after.resources, before.resources);
    let Some(EventProgress::Complete(EventOutcome::Unshaded(rally))) = after.event else {
        panic!("the only qualifying space should be complete");
    };
    assert_eq!(rally.resolutions.len(), 1);
    assert_eq!(rally.resolutions[0].space, "sierra-maestra");
    assert_eq!(rally.resolutions[0].action, RallyAction::Place(0));
}
