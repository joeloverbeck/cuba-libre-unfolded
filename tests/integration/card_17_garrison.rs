//! #551, Living Rules §§1.4.1–3, 1.5.1, 1.7, 2.3.4–5, 3.1, 3.2.2, 3.2.4, 6.3.1.
//! Government's Garrison Operation (cube movement, all-EC Guerrilla Activation, and
//! optional free Assault in one EC) on Alberto Bayo (card 17).
use super::persistence::act;
use cuba_libre_unfolded::{
    CardActionKind, Faction, Kind, Observation, Operation, State, save::Session,
};

fn piece_count(
    view: &Observation,
    space_id: &str,
    faction: Faction,
    kind: Kind,
    state: State,
) -> u8 {
    view.spaces
        .iter()
        .find(|space| space.id == space_id)
        .unwrap()
        .pieces
        .iter()
        .filter(|piece| piece.faction == faction && piece.kind == kind && piece.state == state)
        .map(|piece| piece.count)
        .sum()
}

fn control(view: &Observation, space_id: &str) -> Option<Faction> {
    view.spaces
        .iter()
        .find(|space| space.id == space_id)
        .unwrap()
        .control()
}

#[test]
fn limited_garrison_multi_origin_moves_activates_assaults_and_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("limited-garrison-multi-origin.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();

    // 26July Operation Only: March 1 Underground Guerrilla from Oriente into
    // Oriente-Sierra EC (0 Resources; arrives Underground).
    act(&mut play, "march");
    act(&mut play, "march:origin:oriente");
    act(&mut play, "march:destination:ec-oriente-sierra");
    act(&mut play, "march:group:1:0");
    act(&mut play, "march:finish");

    // Directorio Passes (+1 Resource: 5 -> 6).
    act(&mut play, "directorio:pass");

    let menu = play.observe();
    assert_eq!(menu.owner, Faction::Government);
    assert!(menu.choices.iter().any(|c| {
        c.action() == "government:garrison"
            && c.supported
            && c.label == "Garrison · Limited Operation"
    }));

    // Open Limited Garrison and plan cubes from Havana (1 Troop) and Santiago (1 Police)
    // into the same single destination EC (ec-oriente-sierra).
    act(&mut play, "government:garrison");
    act(&mut play, "garrison:origin:havana");
    // Only Cities and ECs (excluding Havana itself) are legal destinations.
    let dest_menu = play.observe();
    assert!(
        !dest_menu
            .choices
            .iter()
            .any(|c| c.action() == "garrison:destination:havana")
    );
    assert!(
        !dest_menu
            .choices
            .iter()
            .any(|c| c.action() == "garrison:destination:las-villas")
    );
    act(&mut play, "garrison:destination:ec-oriente-sierra");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:plan-move");

    // Reopen while movement plan is pending (before payment).
    let planned_one = play.observe();
    assert_eq!(planned_one.resources[Faction::Government as usize], 6);
    assert!(
        planned_one
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.supported)
    );
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), planned_one);

    // Second origin: Santiago de Cuba. Limited Garrison enforces the single destination EC,
    // and Havana (still holding 5T+4P, already planned to that destination) shows an accurate
    // map reason instead of claiming no cubes remain.
    let havana_reason = planned_one
        .space_reasons
        .iter()
        .find(|r| r.space == "havana")
        .map(|r| r.reason.as_str());
    assert_eq!(havana_reason, Some("Move to destination planned"));
    act(&mut play, "garrison:origin:santiago");
    let second_dest = play.observe();
    let offered_dests: Vec<&str> = second_dest
        .choices
        .iter()
        .filter_map(|c| c.action().strip_prefix("garrison:destination:"))
        .collect();
    assert_eq!(offered_dests, vec!["ec-oriente-sierra"]);
    act(&mut play, "garrison:destination:ec-oriente-sierra");
    act(&mut play, "garrison:quantity:police:add");
    act(&mut play, "garrison:plan-move");

    // Commit moves: pays 2 Resources once (Firm US Alliance: 6 -> 4), moves cubes
    // simultaneously, updates Santiago Control (2T vs 2 M26U -> Uncontrolled), closes Back,
    // and enters EC Activation for ec-oriente-sierra.
    act(&mut play, "garrison:commit-moves");
    let after_move = play.observe();
    assert_eq!(after_move.resources[Faction::Government as usize], 4);
    assert!(
        !after_move
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice")
    );
    assert_eq!(
        piece_count(
            &after_move,
            "havana",
            Faction::Government,
            Kind::Troops,
            State::Ordinary
        ),
        5
    );
    assert_eq!(
        piece_count(
            &after_move,
            "santiago",
            Faction::Government,
            Kind::Police,
            State::Ordinary
        ),
        0
    );
    assert_eq!(control(&after_move, "santiago"), None);
    assert_eq!(
        piece_count(
            &after_move,
            "ec-oriente-sierra",
            Faction::Government,
            Kind::Troops,
            State::Ordinary
        ),
        1
    );
    assert_eq!(
        piece_count(
            &after_move,
            "ec-oriente-sierra",
            Faction::Government,
            Kind::Police,
            State::Ordinary
        ),
        1
    );

    // Reopen at Activation boundary.
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), after_move);

    // Activate 1 M26 Underground Guerrilla in ec-oriente-sierra.
    act(&mut play, "garrison:activate:ec-oriente-sierra:m26=1");
    let after_activate = play.observe();
    assert_eq!(
        piece_count(
            &after_activate,
            "ec-oriente-sierra",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground
        ),
        0
    );
    assert_eq!(
        piece_count(
            &after_activate,
            "ec-oriente-sierra",
            Faction::M26,
            Kind::Guerrilla,
            State::Active
        ),
        1
    );

    // Reopen at Optional Assault boundary.
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), after_activate);

    // Optional free Assault in the destination EC (0 added Resources).
    let assault_choices: Vec<&str> = after_activate
        .choices
        .iter()
        .filter(|c| c.action().starts_with("garrison:assault:") && c.supported)
        .map(|c| c.action())
        .collect();
    assert_eq!(
        assault_choices,
        vec!["garrison:assault:ec-oriente-sierra:m26=1"]
    );
    act(&mut play, "garrison:assault:ec-oriente-sierra:m26=1");
    let after_assault = play.observe();
    assert_eq!(after_assault.resources[Faction::Government as usize], 4);
    assert_eq!(
        piece_count(
            &after_assault,
            "ec-oriente-sierra",
            Faction::M26,
            Kind::Guerrilla,
            State::Active
        ),
        0
    );

    // Finish Garrison -> records LimitedOperation(Garrison) and settles card 17.
    act(&mut play, "garrison:finish");
    let settled = play.observe();
    assert!(settled.eligibility.next_card.is_some());
    assert_eq!(
        settled
            .eligibility
            .card_actions
            .last()
            .map(|a| (a.faction, a.kind)),
        Some((
            Faction::Government,
            CardActionKind::LimitedOperation(Operation::Garrison)
        ))
    );
}

#[test]
fn first_eligible_ordinary_garrison_multi_destination_control_change_finish_and_syndicate_handoff()
{
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("first-eligible-garrison.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();

    // 26July and Directorio Pass -> Government is 1st Eligible.
    act(&mut play, "pass");
    act(&mut play, "directorio:pass");

    let menu = play.observe();
    assert_eq!(menu.owner, Faction::Government);
    assert!(menu.choices.iter().any(|c| {
        c.action() == "government:garrison" && c.supported && c.label == "Garrison · Operation"
    }));

    act(&mut play, "government:garrison");
    let open_back = play
        .observe()
        .choices
        .into_iter()
        .find(|c| c.action() == "back-to-choice")
        .unwrap();
    assert!(
        open_back
            .explanation
            .contains("Train, Garrison, Sweep or Assault"),
        "Ordinary Garrison Back must not call ordinary options Limited: {}",
        open_back.explanation
    );
    // Move 1 Troop + 1 Police from Havana -> Las Villas–Camagüey EC, all 3 Troops from Las Villas
    // -> Camagüey City, and 1 Troop from Santiago -> Las Villas–Camagüey EC (interleaved duplicate
    // destination to verify deduplicated report headlines).
    act(&mut play, "garrison:origin:havana");
    act(&mut play, "garrison:destination:ec-las-villas-camaguey");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:quantity:police:add");
    act(&mut play, "garrison:plan-move");

    act(&mut play, "garrison:origin:las-villas");
    act(&mut play, "garrison:destination:camaguey-city");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:plan-move");

    act(&mut play, "garrison:origin:santiago");
    act(&mut play, "garrison:destination:ec-las-villas-camaguey");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:plan-move");

    // Commit pays 2 once total (Firm US Alliance: 6 -> 4) and moves all groups simultaneously.
    act(&mut play, "garrison:commit-moves");
    let after_move = play.observe();
    assert!(
        after_move
            .garrison
            .as_ref()
            .unwrap()
            .limited_destination
            .is_none(),
        "Ordinary Garrison must not populate limited_destination"
    );
    assert_eq!(after_move.resources[Faction::Government as usize], 4);
    assert_eq!(
        piece_count(
            &after_move,
            "ec-las-villas-camaguey",
            Faction::Government,
            Kind::Troops,
            State::Ordinary
        ),
        2
    );
    assert_eq!(
        piece_count(
            &after_move,
            "ec-las-villas-camaguey",
            Faction::Government,
            Kind::Police,
            State::Ordinary
        ),
        1
    );
    assert_eq!(
        piece_count(
            &after_move,
            "camaguey-city",
            Faction::Government,
            Kind::Troops,
            State::Ordinary
        ),
        4
    );
    // Las Villas started with 3 Troops and 0 enemy pieces; moving all 3 Troops drops Government Control.
    assert_eq!(
        piece_count(
            &after_move,
            "las-villas",
            Faction::Government,
            Kind::Troops,
            State::Ordinary
        ),
        0
    );
    assert_eq!(control(&after_move, "las-villas"), None);
    assert_eq!(
        control(&after_move, "camaguey-city"),
        Some(Faction::Government)
    );

    // No EC has Guerrillas, so OptionalAssault opens immediately with inspection-only
    // `garrison:assault:<ec>:none` (supported: false, effect: false) on all 3 ECs and Finish Garrison.
    let none_choices: Vec<&str> = after_move
        .choices
        .iter()
        .filter(|c| c.action().starts_with("garrison:assault:") && !c.supported)
        .map(|c| c.action())
        .collect();
    assert_eq!(none_choices.len(), 3, "{none_choices:?}");
    assert!(
        after_move
            .choices
            .iter()
            .any(|c| c.action() == "garrison:finish" && c.supported)
    );

    // Reopen before Finish and verify exact restoration.
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), after_move);

    // Finish without Assault -> records OperationOnly(Garrison) and hands 2nd Eligible to Syndicate.
    act(&mut play, "garrison:finish");
    let handoff = play.observe();
    assert_eq!(handoff.owner, Faction::Syndicate);
    assert_eq!(handoff.eligibility.second, Some(Faction::Syndicate));
    assert_eq!(
        handoff
            .eligibility
            .card_actions
            .last()
            .map(|a| (a.faction, a.kind)),
        Some((
            Faction::Government,
            CardActionKind::OperationOnly(Operation::Garrison)
        ))
    );
    drop(play);
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), handoff);

    // Verify interleaved destinations deduplicated cleanly in the committed Edition headline.
    let reports = reopened.reports_since(2);
    assert_eq!(reports.len(), 1);
    assert_eq!(
        reports[0].headline,
        "Government executes Garrison in Las Villas–Camagüey EC and Camagüey City"
    );
}

#[test]
fn second_eligible_ordinary_garrison_after_directorios_event_reopens_and_settles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("second-eligible-after-dr-event.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();

    // 26July Passes -> Directorio executes Shaded Event as 1st Eligible -> Government is
    // 2nd Eligible after Directorio's Event.
    act(&mut play, "pass");
    act(&mut play, "event:shaded");
    act(&mut play, "resolve-shaded");

    let menu = play.observe();
    assert_eq!(menu.owner, Faction::Government);
    assert!(menu.choices.iter().any(|c| {
        c.action() == "government:garrison" && c.supported && c.label == "Garrison · Operation"
    }));

    act(&mut play, "government:garrison");
    // Stale revision and wrong-seat submissions are refused without mutating state.
    let open = play.observe();
    let commit_id = open
        .choices
        .iter()
        .find(|c| c.action() == "garrison:commit-moves")
        .unwrap()
        .id
        .clone();
    assert!(
        play.submit(Faction::M26, open.revision, &commit_id)
            .is_err()
    );
    assert!(
        play.submit(
            Faction::Government,
            open.revision.saturating_sub(1),
            &commit_id
        )
        .is_err()
    );
    assert_eq!(play.observe(), open);

    // Move 1 Troop from Havana to Las Villas–Camagüey EC and commit.
    act(&mut play, "garrison:origin:havana");
    act(&mut play, "garrison:destination:ec-las-villas-camaguey");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:plan-move");
    act(&mut play, "garrison:commit-moves");
    let paid = play.observe();
    // Direct Assault on a City with Active Guerrillas (Santiago has 2 Active M26 after shaded
    // Event) must be refused: Garrison free Assault is strictly Economic Centers only.
    assert!(
        play.submit(
            Faction::Government,
            paid.revision,
            &format!("{}:garrison:assault:santiago:m26=2", paid.revision)
        )
        .is_err()
    );
    assert_eq!(play.observe(), paid);

    // Reopen mid-Garrison after commit and finish -> settles card 17.
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), paid);
    act(&mut play, "garrison:finish");
    let settled = play.observe();
    assert!(settled.eligibility.next_card.is_some());
    assert_eq!(
        settled
            .eligibility
            .card_actions
            .last()
            .map(|a| (a.faction, a.kind)),
        Some((
            Faction::Government,
            CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Garrison,
                special_activity: None,
            }
        ))
    );
}

#[test]
fn post_payment_partial_removal_updates_control_while_remaining_cube_activates_and_assaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("garrison-partial-removal.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();

    // 26July Marches 1 Underground Guerrilla from Oriente into Oriente–Sierra Maestra EC.
    for action in [
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
        "directorio:pass",
    ] {
        act(&mut play, action);
    }

    // Government moves 2 Troops from Havana -> Oriente–Sierra Maestra EC, commits (2 cubes there).
    act(&mut play, "government:garrison");
    act(&mut play, "garrison:origin:havana");
    act(&mut play, "garrison:destination:ec-oriente-sierra");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:plan-move");
    act(&mut play, "garrison:commit-moves");
    assert!(
        play.observe()
            .choices
            .iter()
            .any(|c| c.action() == "garrison:activate:ec-oriente-sierra:m26=1" && c.supported)
    );

    // Voluntarily remove 1 of the 2 Troops in Oriente–Sierra Maestra EC AND all 3 Troops from Las
    // Villas: Las Villas drops Government Control, while the surviving Troop still Activates & Assaults.
    act(&mut play, "remove");
    act(&mut play, "remove:ec-oriente-sierra:troops:1");
    act(&mut play, "remove:las-villas:troops:3");
    act(&mut play, "done-removal");
    let reduced = play.observe();
    assert_eq!(control(&reduced, "las-villas"), None);
    assert_eq!(
        piece_count(
            &reduced,
            "ec-oriente-sierra",
            Faction::Government,
            Kind::Troops,
            State::Ordinary
        ),
        1
    );
    assert!(
        reduced
            .choices
            .iter()
            .any(|c| c.action() == "garrison:activate:ec-oriente-sierra:m26=1" && c.supported)
    );

    act(&mut play, "garrison:activate:ec-oriente-sierra:m26=1");
    act(&mut play, "garrison:assault:ec-oriente-sierra:m26=1");
    act(&mut play, "garrison:finish");
    assert!(play.observe().eligibility.next_card.is_some());
}

#[test]
fn second_eligible_ordinary_garrison_after_event_zero_moves_settles_card_17() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("second-eligible-after-event.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();

    // 26July executes Unshaded Event for Directorio (0 spaces -> completes Event at once).
    act(&mut play, "event:unshaded");
    act(&mut play, "rally:beneficiary:directorio");
    act(&mut play, "directorio:pass");

    // Government is 2nd Eligible after Event: ordinary Garrison (0 moves allowed) recorded as
    // OperationWithSpecialActivity { operation: Garrison, special_activity: None } (local policy).
    let menu = play.observe();
    assert_eq!(menu.owner, Faction::Government);
    assert!(menu.choices.iter().any(|c| {
        c.action() == "government:garrison" && c.supported && c.label == "Garrison · Operation"
    }));
    act(&mut play, "government:garrison");
    act(&mut play, "garrison:commit-moves");
    let paid = play.observe();
    assert_eq!(paid.resources[Faction::Government as usize], 4);
    // Ordinary Garrison with 0 moves still evaluates all 3 ECs for OptionalAssault (all `:none` here).
    let none_choices: Vec<&str> = paid
        .choices
        .iter()
        .filter(|c| c.action().starts_with("garrison:assault:") && !c.supported)
        .map(|c| c.action())
        .collect();
    assert_eq!(none_choices.len(), 3, "{none_choices:?}");

    act(&mut play, "garrison:finish");
    let settled = play.observe();
    assert!(settled.eligibility.next_card.is_some());
    assert_eq!(
        settled
            .eligibility
            .card_actions
            .last()
            .map(|a| (a.faction, a.kind)),
        Some((
            Faction::Government,
            CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Garrison,
                special_activity: None,
            }
        ))
    );
}

#[test]
fn second_eligible_limited_garrison_after_op_with_sa_zero_moves_offers_no_assault() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("limited-after-kidnap.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();

    // 26July Terror + Kidnap (Op + SA), Directorio Passes -> Government sees Event + Limited Ops.
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
    ] {
        act(&mut play, action);
    }
    let menu = play.observe();
    assert_eq!(menu.owner, Faction::Government);
    assert!(
        menu.choices
            .iter()
            .any(|c| c.action() == "event:unshaded" && c.supported)
    );
    assert!(menu.choices.iter().any(|c| {
        c.action() == "government:garrison"
            && c.supported
            && c.label == "Garrison · Limited Operation"
    }));

    // Government opens Limited Garrison and commits 0 cube moves -> local policy offers no Assault.
    act(&mut play, "government:garrison");
    let gov_before = play.observe().resources[Faction::Government as usize];
    act(&mut play, "garrison:commit-moves");
    let after_zero = play.observe();
    assert_eq!(
        after_zero.resources[Faction::Government as usize],
        gov_before - 2
    );
    assert!(
        after_zero
            .choices
            .iter()
            .all(|c| !c.action().starts_with("garrison:assault:")),
        "0-move Limited Garrison must offer no Assault choices: {:?}",
        after_zero
            .choices
            .iter()
            .map(|c| c.action())
            .collect::<Vec<_>>()
    );
    act(&mut play, "garrison:finish");
    let settled = play.observe();
    assert!(settled.eligibility.next_card.is_some());
    assert_eq!(
        settled
            .eligibility
            .card_actions
            .last()
            .map(|a| (a.faction, a.kind)),
        Some((
            Faction::Government,
            CardActionKind::LimitedOperation(Operation::Garrison)
        ))
    );
}

#[test]
fn back_transfers_prepayment_removal_reserve_and_postpayment_recalculation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("garrison-safeguards.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();

    // 26July Marches 1 Underground Guerrilla into Oriente-Sierra EC, Directorio Passes.
    for action in [
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
        "directorio:pass",
    ] {
        act(&mut play, action);
    }

    // 1. Transfer before payment does not commit Garrison (#530/#531), and Back withdraws a
    //    pending transfer request while keeping earlier completed transfers intact.
    act(&mut play, "government:garrison");
    act(&mut play, "transfer");
    act(&mut play, "give:3:1");
    let after_give = play.observe();
    assert_eq!(after_give.resources[Faction::Government as usize], 5);
    assert!(!after_give.effected);
    assert!(
        after_give
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.supported)
    );
    // Start a pending transfer request, then use Back to withdraw it.
    act(&mut play, "transfer");
    act(&mut play, "ask:3:1");
    assert!(play.observe().transfer.is_some());
    act(&mut play, "back-to-choice");
    let backed = play.observe();
    assert!(backed.garrison.is_none());
    assert!(backed.transfer.is_none());
    assert_eq!(backed.resources[Faction::Government as usize], 5);

    // 2. Re-open Garrison, give away down to 1 Resource (below Firm cost 2):
    //    - `garrison:commit-moves` is blocked with Transfer remedy
    //    - prepayment voluntary removal (`remove`) is refused while balance < 2
    act(&mut play, "government:garrison");
    act(&mut play, "transfer");
    act(&mut play, "give:3:4");
    let short = play.observe();
    assert_eq!(short.resources[Faction::Government as usize], 1);
    let commit = short
        .choices
        .iter()
        .find(|c| c.action() == "garrison:commit-moves")
        .unwrap();
    assert!(!commit.supported);
    assert!(
        commit
            .remedies
            .iter()
            .any(|r| r == "Request a Resource transfer")
    );
    assert!(
        !short
            .choices
            .iter()
            .any(|c| c.action() == "remove" && c.supported)
    );

    // Request 3 Resources back (1 -> 4), stage a planned move, then perform a prepayment
    // voluntary removal: it closes Back, clears uncommitted planned moves, and reserves 2
    // Resources in outgoing transfers (`Bound::GarrisonPayment`).
    act(&mut play, "transfer");
    act(&mut play, "ask:3:3");
    act(&mut play, "authorize:3");
    act(&mut play, "garrison:origin:havana");
    act(&mut play, "garrison:destination:ec-oriente-sierra");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:plan-move");
    assert_eq!(play.observe().garrison.as_ref().unwrap().moves.len(), 1);

    act(&mut play, "remove");
    act(&mut play, "remove:las-villas:troops:1");
    act(&mut play, "done-removal");
    let after_pre_rem = play.observe();
    assert!(after_pre_rem.effected);
    assert!(
        !after_pre_rem
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice")
    );
    assert!(
        after_pre_rem.garrison.as_ref().unwrap().moves.is_empty(),
        "prepayment voluntary removal must clear uncommitted planned moves"
    );
    act(&mut play, "transfer");
    let transfer_view = play.observe();
    let terms = transfer_view
        .transfer_terms
        .iter()
        .find(|t| t.giver == Faction::Government && t.recipient == Faction::Syndicate)
        .unwrap();
    assert_eq!(terms.reserved, 2);
    assert_eq!(terms.limit, 2);
    assert_eq!(
        terms.bound,
        cuba_libre_unfolded::Bound::GarrisonPayment { limited: true }
    );
    act(&mut play, "back");

    // 3. Re-plan 1 Troop from Havana -> Oriente-Sierra EC, commit moves (enters Activating),
    //    then voluntarily remove that last cube from Oriente-Sierra EC: pending EC Activation
    //    drops automatically because 0 cubes remain there!
    act(&mut play, "garrison:origin:havana");
    act(&mut play, "garrison:destination:ec-oriente-sierra");
    act(&mut play, "garrison:quantity:troops:add");
    act(&mut play, "garrison:plan-move");
    act(&mut play, "garrison:commit-moves");
    let activating = play.observe();
    assert_eq!(
        activating.garrison.as_ref().unwrap().pending_ecs,
        vec!["ec-oriente-sierra"]
    );
    act(&mut play, "remove");
    act(&mut play, "remove:ec-oriente-sierra:troops:1");
    act(&mut play, "done-removal");
    let after_post_rem = play.observe();
    assert!(
        after_post_rem
            .garrison
            .as_ref()
            .unwrap()
            .pending_ecs
            .is_empty(),
        "removing the last cube from a pending EC must drop its pending Activation"
    );
    assert_eq!(
        after_post_rem.garrison.as_ref().unwrap().phase,
        cuba_libre_unfolded::GarrisonPhaseView::OptionalAssault
    );
    assert!(
        after_post_rem
            .choices
            .iter()
            .any(|c| c.action() == "garrison:assault:ec-oriente-sierra:none" && !c.supported)
    );
    act(&mut play, "garrison:finish");
    assert!(play.observe().eligibility.next_card.is_some());
}

#[test]
fn card_18_garrison_stays_inspection_only_and_format_39_refused_intact() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("format-39-check.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    // Advance to card 18 (Pact of Caracas) where Government is 1st Eligible.
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
    ] {
        act(&mut play, action);
    }
    let card_18 = play.observe();
    assert_eq!(card_18.current_card, 18);
    assert_eq!(card_18.owner, Faction::Government);
    let garrison_18 = card_18
        .choices
        .iter()
        .find(|c| c.action() == "government:garrison")
        .unwrap();
    assert!(!garrison_18.supported);
    drop(play);

    // Format 39 refusal (valid checksum, predates `garrison` field) leaves save and
    // .previous byte-for-byte intact (ADR 0003).
    let prev_path = {
        let mut p = path.as_os_str().to_os_string();
        p.push(".previous");
        std::path::PathBuf::from(p)
    };
    let mut format_39: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    format_39["identity"]["format"] = "39".into();
    format_39["payload"]["position"]
        .as_object_mut()
        .unwrap()
        .remove("garrison");
    let sealed = super::persistence::reseal(&format_39);
    std::fs::write(&path, &sealed).unwrap();
    let before_save = std::fs::read(&path).unwrap();
    let before_prev = std::fs::read(&prev_path).unwrap();
    let err = Session::open(&path, None)
        .err()
        .expect("Format 39 must be refused")
        .to_string();
    for words in [
        "Another build wrote this save",
        "Every file was left unchanged",
        "Start a match under an unused save name",
    ] {
        assert!(err.contains(words), "{err}");
    }
    assert_eq!(std::fs::read(&path).unwrap(), before_save);
    assert_eq!(std::fs::read(&prev_path).unwrap(), before_prev);
}
