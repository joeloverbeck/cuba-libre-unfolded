//! #552: Government's Sweep Operation (R 3.1, 3.2.3, 2.3.5, 1.4.1–3, 1.7, 6.3.1) on card 17.
use super::SEED;
use cuba_libre_unfolded::{
    CardActionKind, Choice, Faction, Kind, Observation, Operation, State, SweepPhaseView,
    save::Session,
};
use std::path::Path;
use tempfile::TempDir;
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

fn open() -> (TempDir, std::path::PathBuf, Session) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sweep.json");
    let session = Session::create_seeded(&path, SEED).unwrap();
    (dir, path, session)
}

fn reopen(path: &Path) -> Session {
    Session::open(path, None).unwrap()
}

fn act(session: &mut Session, action: &str) {
    let view = session.observe();
    let choice = view
        .choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| {
            let names: Vec<_> = view.choices.iter().map(Choice::action).collect();
            panic!(
                "missing choice `{action}` at rev {}; offered: {names:?}",
                view.revision
            )
        });
    assert!(
        choice.supported,
        "choice `{action}` is unsupported: {}",
        choice.explanation
    );
    session
        .submit(choice.owner, view.revision, &choice.id)
        .unwrap_or_else(|e| panic!("submitting `{action}` failed: {e}"));
}

fn offered<'a>(view: &'a Observation, action: &str) -> &'a Choice {
    view.choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| panic!("missing offered choice `{action}`"))
}

fn piece_count(
    view: &Observation,
    space_id: &str,
    faction: Faction,
    kind: Kind,
    state: State,
) -> u8 {
    view.spaces
        .iter()
        .find(|s| s.id == space_id)
        .unwrap()
        .pieces
        .iter()
        .filter(|g| g.faction == faction && g.kind == kind && g.state == state)
        .map(|g| g.count)
        .sum()
}

fn control_of(view: &Observation, space_id: &str) -> Option<Faction> {
    view.spaces
        .iter()
        .find(|s| s.id == space_id)
        .unwrap()
        .control()
}

#[test]
fn second_eligible_limited_sweep_multi_origin_forest_control_flip_reopen_and_settlement() {
    let (_dir, path, mut session) = open();
    // 26July Operation Only (March into EC) + Directorio Pass -> Government 2nd Eligible LimOp.
    for step in [
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
        "directorio:pass",
    ] {
        act(&mut session, step);
    }

    let menu = session.observe();
    assert_eq!(menu.owner, Government);
    let sweep_opt = offered(&menu, "government:sweep");
    assert!(sweep_opt.supported);
    assert_eq!(sweep_opt.label, "Sweep · Limited Operation");

    act(&mut session, "government:sweep");
    let opened = session.observe();
    assert_eq!(opened.operation, "Government executes Limited Sweep");
    assert_eq!(
        opened.sweep.as_ref().unwrap().phase,
        SweepPhaseView::Planning
    );
    assert!(!offered(&opened, "sweep:commit").supported);
    assert_eq!(
        offered(&opened, "sweep:commit").remedies,
        vec!["Select a Sweep destination"]
    );

    // Select Forest Camagüey Province (Pop 1, DR 1U). Limited cap blocks selecting a 2nd space.
    act(&mut session, "sweep:dest:add:camaguey-province");
    let one_dest = session.observe();
    assert!(
        !one_dest
            .choices
            .iter()
            .any(|c| c.action().starts_with("sweep:dest:add:"))
    );
    assert_eq!(
        one_dest
            .space_reasons
            .iter()
            .find(|r| r.space == "havana")
            .unwrap()
            .reason,
        "Limited Sweep: 1 destination"
    );

    // Move 1 Troop from Camagüey City (leaving its 2 Police behind) AND 1 Troop from Las Villas.
    act(&mut session, "sweep:move:camaguey-province");
    act(&mut session, "sweep:origin:camaguey-city");
    act(&mut session, "sweep:quantity:troops:add");
    act(&mut session, "sweep:plan-move");

    // Reopen mid-planning before payment.
    let reopened_plan = reopen(&path);
    assert_eq!(reopened_plan.observe(), session.observe());

    act(&mut session, "sweep:move:camaguey-province");
    act(&mut session, "sweep:origin:las-villas");
    act(&mut session, "sweep:quantity:troops:add");
    act(&mut session, "sweep:plan-move");
    assert_eq!(session.observe().sweep.as_ref().unwrap().moves.len(), 2);

    // Commit: pays 2 (6 -> 4), moves 1T from Camagüey City + 1T from Las Villas simultaneously,
    // flips Camagüey Province Control from Directorio to Government (2 > 1), keeps Camagüey City
    // (2P > 0) and Las Villas (2T > 0) under Government Control, and enters Forest Activation
    // with capacity floor(2/2) = 1.
    act(&mut session, "sweep:commit");
    let activating = session.observe();
    assert_eq!(activating.resources[Government.index()], 4);
    assert_eq!(
        activating.sweep.as_ref().unwrap().phase,
        SweepPhaseView::Activating
    );
    assert_eq!(
        activating.sweep.as_ref().unwrap().pending_spaces,
        vec!["camaguey-province"]
    );
    assert_eq!(
        piece_count(
            &activating,
            "camaguey-city",
            Government,
            Kind::Troops,
            State::Ordinary
        ),
        0
    );
    assert_eq!(
        piece_count(
            &activating,
            "camaguey-city",
            Government,
            Kind::Police,
            State::Ordinary
        ),
        2
    );
    assert_eq!(
        piece_count(
            &activating,
            "las-villas",
            Government,
            Kind::Troops,
            State::Ordinary
        ),
        2
    );
    assert_eq!(
        piece_count(
            &activating,
            "camaguey-province",
            Government,
            Kind::Troops,
            State::Ordinary
        ),
        2
    );
    assert_eq!(
        control_of(&activating, "camaguey-province"),
        Some(Government)
    );
    assert_eq!(control_of(&activating, "camaguey-city"), Some(Government));
    assert_eq!(control_of(&activating, "las-villas"), Some(Government));
    // Reopen mid-Activation.
    assert_eq!(reopen(&path).observe(), activating);

    // Activate Directorio's 1 Underground Guerrilla in Camagüey Province.
    act(
        &mut session,
        "sweep:activate:camaguey-province:directorio=1",
    );
    let done = session.observe();
    assert_eq!(done.sweep.as_ref().unwrap().phase, SweepPhaseView::Done);
    assert_eq!(
        piece_count(
            &done,
            "camaguey-province",
            Directorio,
            Kind::Guerrilla,
            State::Active
        ),
        1
    );
    assert_eq!(
        piece_count(
            &done,
            "camaguey-province",
            Directorio,
            Kind::Guerrilla,
            State::Underground
        ),
        0
    );

    // Finish Limited Sweep -> records LimitedOperation(Sweep) and settles card 17.
    act(&mut session, "sweep:finish");
    let settled = session.observe();
    assert!(settled.sweep.is_none());
    assert!(settled.eligibility.next_card.is_some());
    assert!(settled.eligibility.card_actions.iter().any(|a| {
        a.faction == Government && a.kind == CardActionKind::LimitedOperation(Operation::Sweep)
    }));
    assert!(offered(&settled, "advance-card").supported);
    assert_eq!(reopen(&path).observe(), settled);
}

#[test]
fn first_eligible_ordinary_sweep_multi_destination_leaving_space_police_activation_and_syndicate_handoff()
 {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:sweep");

    // Select both Santiago de Cuba (City: 2T+1P, M26 2U) and Sierra Maestra (Mountain: M26 1B).
    act(&mut session, "sweep:dest:add:santiago");
    act(&mut session, "sweep:dest:add:sierra-maestra");
    // Move 2 Troops OUT of selected Santiago into adjacent selected Sierra Maestra (Playbook p. 18).
    act(&mut session, "sweep:move:sierra-maestra");
    act(&mut session, "sweep:origin:santiago");
    act(&mut session, "sweep:quantity:troops:add");
    act(&mut session, "sweep:quantity:troops:add");
    act(&mut session, "sweep:plan-move");

    // Commit pays 2 * 2 = 4 Resources (6 -> 2).
    act(&mut session, "sweep:commit");
    let act_view = session.observe();
    assert_eq!(act_view.resources[Government.index()], 2);
    // Dual Control flips: Santiago 1P vs 2 M26 -> M26 Control; Sierra Maestra 2T vs 1B -> Govt Control.
    assert_eq!(control_of(&act_view, "santiago"), Some(M26));
    assert_eq!(control_of(&act_view, "sierra-maestra"), Some(Government));
    // Only Santiago has Underground Guerrillas (1 Police -> capacity 1); Sierra Maestra auto-skips.
    assert_eq!(
        act_view.sweep.as_ref().unwrap().pending_spaces,
        vec!["santiago"]
    );
    assert!(offered(&act_view, "sweep:activate:santiago:m26=1").supported);
    assert!(
        !act_view
            .choices
            .iter()
            .any(|c| c.action() == "sweep:activate:santiago:m26=2")
    );
    assert_eq!(reopen(&path).observe(), act_view);

    // Activate 1 of M26's 2 Underground Guerrillas in Santiago using the 1 Police cube there.
    act(&mut session, "sweep:activate:santiago:m26=1");
    let done = session.observe();
    assert_eq!(
        piece_count(&done, "santiago", M26, Kind::Guerrilla, State::Active),
        1
    );
    assert_eq!(
        piece_count(&done, "santiago", M26, Kind::Guerrilla, State::Underground),
        1
    );

    // Finish records OperationOnly(Sweep) and hands 2nd Eligible to Syndicate.
    act(&mut session, "sweep:finish");
    let handoff = session.observe();
    assert_eq!(handoff.owner, Syndicate);
    assert!(handoff.eligibility.card_actions.iter().any(|a| {
        a.faction == Government && a.kind == CardActionKind::OperationOnly(Operation::Sweep)
    }));
    assert_eq!(reopen(&path).observe(), handoff);
}

#[test]
fn second_eligible_ordinary_sweep_after_event_in_place_havana_settles_card_17() {
    let (_dir, path, mut session) = open();
    // 26July shaded Event -> Directorio Pass -> Government 2nd Eligible Sweep.
    act(&mut session, "event:shaded");
    act(&mut session, "resolve-shaded");
    act(&mut session, "directorio:pass");

    act(&mut session, "government:sweep");
    // In-place Sweep in Havana (0 Troops moved; existing 6T + 4P = 10 cubes Activate DR 2U).
    act(&mut session, "sweep:dest:add:havana");
    act(&mut session, "sweep:commit");
    assert_eq!(session.observe().resources[Government.index()], 4);
    act(&mut session, "sweep:activate:havana:directorio=2");
    let after_act = session.observe();
    assert_eq!(
        piece_count(
            &after_act,
            "havana",
            Directorio,
            Kind::Guerrilla,
            State::Active
        ),
        2
    );
    assert_eq!(
        piece_count(
            &after_act,
            "havana",
            Directorio,
            Kind::Guerrilla,
            State::Underground
        ),
        0
    );

    act(&mut session, "sweep:finish");
    let settled = session.observe();
    assert!(settled.eligibility.next_card.is_some());
    assert!(settled.eligibility.card_actions.iter().any(|a| {
        a.faction == Government
            && a.kind
                == CardActionKind::OperationWithSpecialActivity {
                    operation: Operation::Sweep,
                    special_activity: None,
                }
    }));
    assert_eq!(reopen(&path).observe(), settled);
}

#[test]
fn planning_above_balance_offers_transfer_remedy_and_zero_destinations_refuses_commit() {
    let (_dir, _path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:sweep");

    // 0 destinations: commit disabled with "Select a Sweep destination" (not transfer).
    let empty = session.observe();
    let commit0 = offered(&empty, "sweep:commit");
    assert!(!commit0.supported);
    assert_eq!(commit0.remedies, vec!["Select a Sweep destination"]);

    // Select 4 destinations (cost 8 > Government's 6 Resources): allowed to plan above balance,
    // and commit is disabled WITH transfer remedy because Syndicate can fund the 2 shortfall.
    for dest in ["havana", "la-habana", "santiago", "sierra-maestra"] {
        act(&mut session, &format!("sweep:dest:add:{dest}"));
    }
    let over = session.observe();
    let commit4 = offered(&over, "sweep:commit");
    assert!(!commit4.supported);
    assert!(
        commit4
            .remedies
            .iter()
            .any(|r| r == "Request a Resource transfer")
    );

    // Request 2 from Syndicate; Syndicate authorizes 2 -> Government holds 8 and commits all 4.
    act(&mut session, "transfer");
    act(&mut session, "ask:3:2");
    act(&mut session, "authorize:2");
    assert_eq!(session.observe().resources[Government.index()], 8);
    assert!(offered(&session.observe(), "sweep:commit").supported);
    act(&mut session, "sweep:commit");
    assert_eq!(session.observe().resources[Government.index()], 0);
}

#[test]
fn zero_effect_destination_is_quiet_and_playable() {
    let (_dir, _path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:sweep");

    let view = session.observe();
    let oriente = offered(&view, "sweep:dest:add:oriente");
    assert!(oriente.supported);
    assert_eq!(oriente.site.as_ref().map(|s| s.effect), Some(false));

    act(&mut session, "sweep:dest:add:oriente");
    act(&mut session, "sweep:commit");
    let done = session.observe();
    assert_eq!(done.resources[Government.index()], 4);
    assert_eq!(done.sweep.as_ref().unwrap().phase, SweepPhaseView::Done);
    act(&mut session, "sweep:finish");
    assert_eq!(session.observe().owner, Syndicate);
}

#[test]
fn back_transfers_prepayment_removal_reserve_and_postpayment_recalculation() {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:sweep");

    // Pending transfer request can be withdrawn via Back before any effect.
    act(&mut session, "transfer");
    act(&mut session, "ask:3:2");
    assert!(session.observe().transfer.is_some());
    act(&mut session, "back-to-choice");
    assert!(session.observe().sweep.is_none());
    assert!(session.observe().transfer.is_none());

    // Re-open Sweep; a completed transfer stands and does NOT close Back (#530/#531).
    act(&mut session, "government:sweep");
    act(&mut session, "transfer");
    act(&mut session, "give:3:5"); // Government 6 -> 1
    assert_eq!(session.observe().resources[Government.index()], 1);
    assert!(offered(&session.observe(), "back-to-choice").supported);
    // Below coin_cost (2): prepayment removal waits with transfer remedy.
    let short_view = session.observe();
    let rem_short = offered(&short_view, "remove");
    assert!(!rem_short.supported);
    assert!(
        rem_short
            .remedies
            .iter()
            .any(|r| r == "Request a Resource transfer")
    );

    // Receive 2 from Syndicate -> Government holds 3; plan a destination + move, then remove a piece.
    act(&mut session, "transfer");
    act(&mut session, "ask:3:2");
    act(&mut session, "authorize:2"); // Government 1 -> 3
    act(&mut session, "sweep:dest:add:camaguey-province");
    act(&mut session, "sweep:move:camaguey-province");
    act(&mut session, "sweep:origin:las-villas");
    act(&mut session, "sweep:quantity:troops:add");
    act(&mut session, "sweep:quantity:troops:add");
    act(&mut session, "sweep:plan-move");

    act(&mut session, "remove");
    act(&mut session, "remove:havana:troops:1");
    act(&mut session, "done-removal");
    let after_rem = session.observe();
    // Prepayment removal clears uncommitted plans, closes Back, and reserves 2 in outgoing transfers.
    assert!(after_rem.sweep.as_ref().unwrap().destinations.is_empty());
    assert!(after_rem.sweep.as_ref().unwrap().moves.is_empty());
    assert!(
        !after_rem
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice")
    );

    act(&mut session, "transfer");
    let rev = session.observe().revision;
    assert!(
        session
            .submit(Government, rev, &format!("{rev}:give:3:2"))
            .is_err()
    );
    act(&mut session, "give:3:1"); // Government 3 -> 2 (exact reserve left)
    assert_eq!(session.observe().resources[Government.index()], 2);

    // Move 2 Troops into Forest Camagüey Province and commit -> pending Activation (floor(2/2) = 1).
    act(&mut session, "sweep:dest:add:camaguey-province");
    act(&mut session, "sweep:move:camaguey-province");
    act(&mut session, "sweep:origin:las-villas");
    act(&mut session, "sweep:quantity:troops:add");
    act(&mut session, "sweep:quantity:troops:add");
    act(&mut session, "sweep:plan-move");
    act(&mut session, "sweep:commit");
    assert_eq!(
        session.observe().sweep.as_ref().unwrap().phase,
        SweepPhaseView::Activating
    );
    assert_eq!(
        control_of(&session.observe(), "camaguey-province"),
        Some(Government)
    );

    // Post-payment voluntary removal drops Camagüey Province from 2T to 1T: Forest floor(1/2) = 0,
    // Control drops to None (1T vs 1U tie), and Camagüey Province auto-clears from pending Activation!
    act(&mut session, "remove");
    act(&mut session, "remove:camaguey-province:troops:1");
    act(&mut session, "done-removal");
    let recalc = session.observe();
    assert_eq!(control_of(&recalc, "camaguey-province"), None);
    assert_eq!(recalc.sweep.as_ref().unwrap().phase, SweepPhaseView::Done);
    assert_eq!(reopen(&path).observe(), recalc);
    act(&mut session, "sweep:finish");
}

#[test]
fn sweep_stays_inspection_only_on_card_18_and_government_sa_stay_inspection_only() {
    let (_dir, _path, mut session) = open();
    // On card 17 (Government 1st Eligible), Sweep is playable while Government SAs stay
    // inspection-only.
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    let card17 = session.observe();
    assert_eq!(card17.current_card, 17);
    assert_eq!(card17.owner, Government);
    assert!(offered(&card17, "government:sweep").supported);
    for sa in [
        "government:transport",
        "government:air-strike",
        "government:reprisal",
    ] {
        assert!(!offered(&card17, sa).supported);
    }

    // Reach card 18 (Pact of Caracas) with Government 1st Eligible (card 21 Fangio is
    // checked by `fangio_advance::construct_without_profit_advances_to_fangio_and_reopens_without_repeat`).
    let (_dir2, _path2, mut session2) = open();
    for step in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
    ] {
        act(&mut session2, step);
    }
    let card18 = session2.observe();
    assert_eq!(card18.current_card, 18);
    assert_eq!(card18.owner, Government);
    assert!(!offered(&card18, "government:sweep").supported);
    for sa in [
        "government:transport",
        "government:air-strike",
        "government:reprisal",
    ] {
        assert!(!offered(&card18, sa).supported);
    }
}

#[test]
fn format_40_save_is_refused_preserving_save_and_previous() {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    let prev = previous_path(&path);
    assert!(prev.exists());

    // Rewrite save as a validly sealed Format "40" record (ADR 0003).
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["identity"]["format"] = serde_json::json!("40");
    let sealed = super::persistence::reseal(&record);
    std::fs::write(&path, &sealed).unwrap();
    let prev_before = std::fs::read(&prev).unwrap();

    let err = match Session::open(&path, None) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("Format 40 save must be refused"),
    };
    assert!(
        err.contains("in format 40; this build reads format 41"),
        "unexpected refusal wording: {err}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), sealed);
    assert_eq!(std::fs::read(&prev).unwrap(), prev_before);
}

#[test]
fn wrong_seat_and_stale_revision_refusals_change_nothing() {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:sweep");
    let before = session.observe();
    let rev = before.revision;
    let bytes_before = std::fs::read(&path).unwrap();

    // Wrong seat (Directorio submitting Government's Sweep destination).
    assert!(
        session
            .submit(Directorio, rev, &format!("{rev}:sweep:dest:add:havana"))
            .is_err()
    );
    // Stale revision.
    assert!(
        session
            .submit(
                Government,
                rev - 1,
                &format!("{}:sweep:dest:add:havana", rev - 1)
            )
            .is_err()
    );
    assert_eq!(session.observe(), before);
    assert_eq!(std::fs::read(&path).unwrap(), bytes_before);
}
