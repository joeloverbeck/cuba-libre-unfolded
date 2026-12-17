//! #554: Government's Air Strike Special Activity (R 4.1, 4.1.1, 4.2.2, 1.4.5, 1.7,
//! 2.3.4–2.3.5, 6.3.1) on card 17, played through the checked `Session` boundary.
//!
//! Each expected board is worked from the prepared *Alberto Bayo* opening: Sierra Maestra
//! holds 26July's Base alone; Pinar del Río and La Habana each hold 1 open Syndicate Casino
//! alone; Oriente holds 1 Underground 26July Guerrilla; Camagüey Province 1 Underground
//! Directorio Guerrilla; Las Villas 3 Troops; Santiago 2 Troops, 1 Police and 2 Underground
//! 26July Guerrillas.
use super::SEED;
use cuba_libre_unfolded::{
    AirStrikePhaseView, AirStrikeTarget, CardActionKind, Choice, Faction, Kind, Observation,
    Operation, SpecialActivity, State, SweepPhaseView, save::Session,
};
use std::path::Path;
use tempfile::TempDir;
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

fn open() -> (TempDir, std::path::PathBuf, Session) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("air-strike.json");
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

fn strikes(view: &Observation) -> Vec<&str> {
    let mut found: Vec<&str> = view
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("air-strike:strike:"))
        .map(Choice::action)
        .collect();
    found.sort_unstable();
    found
}

fn reason<'a>(view: &'a Observation, space: &str) -> &'a str {
    view.space_reasons
        .iter()
        .find(|r| r.space == space)
        .map_or("", |r| r.reason.as_str())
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

fn available(view: &Observation, faction: Faction, kind: Kind) -> u8 {
    view.available
        .iter()
        .filter(|g| g.faction == faction && g.kind == kind)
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

fn recorded(view: &Observation) -> CardActionKind {
    view.eligibility
        .card_actions
        .iter()
        .find(|a| a.faction == Government)
        .unwrap()
        .kind
}

fn with_air_strike(operation: Operation) -> CardActionKind {
    CardActionKind::OperationWithSpecialActivity {
        operation,
        special_activity: Some(SpecialActivity::AirStrike),
    }
}

fn reported(session: &Session, line: &str) -> bool {
    session.reports().iter().any(|r| {
        r.faction == Government
            && r.articles
                .iter()
                .any(|a| a.title == "Air Strike" && a.lines.iter().any(|l| l == line))
    })
}

/// 1st Eligible after two Passes: Sweep Camagüey Province with 3 Troops from Las Villas.
/// Forest Activation (floor(3/2) = 1) exposes Directorio's Guerrilla, and Air Strike there
/// removes it. Before the Activation nothing in Camagüey Province is a target.
#[test]
fn sweep_exposes_a_guerrilla_and_air_strike_removes_it() {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");

    // The menu row points into the three Operations Air Strike accompanies.
    let menu = session.observe();
    let row = offered(&menu, "government:air-strike");
    assert!(!row.supported);
    assert_eq!(row.remedies, vec!["Choose Garrison, Sweep or Assault"]);

    act(&mut session, "government:sweep");
    act(&mut session, "air-strike");
    let selecting = session.observe();
    assert_eq!(
        selecting.air_strike.as_ref().unwrap().phase,
        AirStrikePhaseView::Selecting
    );
    assert_eq!(
        strikes(&selecting),
        vec![
            "air-strike:strike:la-habana:syndicate:casino",
            "air-strike:strike:pinar-del-rio:syndicate:casino",
            "air-strike:strike:sierra-maestra:26july:base",
        ]
    );
    assert_eq!(reason(&selecting, "camaguey-province"), "No exposed piece");
    assert_eq!(reason(&selecting, "havana"), "City: no Air Strike");
    // Same-build save and resume while Air Strike is open.
    assert_eq!(reopen(&path).observe(), selecting);
    act(&mut session, "air-strike:cancel");
    assert!(offered(&session.observe(), "back-to-choice").supported);

    act(&mut session, "sweep:dest:add:camaguey-province");
    act(&mut session, "sweep:move:camaguey-province");
    act(&mut session, "sweep:origin:las-villas");
    for _ in 0..3 {
        act(&mut session, "sweep:quantity:troops:add");
    }
    act(&mut session, "sweep:plan-move");
    act(&mut session, "sweep:commit");
    act(
        &mut session,
        "sweep:activate:camaguey-province:directorio=1",
    );
    let done = session.observe();
    assert_eq!(done.sweep.as_ref().unwrap().phase, SweepPhaseView::Done);

    act(&mut session, "air-strike");
    let exposed = session.observe();
    assert!(
        strikes(&exposed).contains(&"air-strike:strike:camaguey-province:directorio:guerrilla")
    );
    let row = offered(
        &exposed,
        "air-strike:strike:camaguey-province:directorio:guerrilla",
    );
    assert_eq!(row.label, "Remove Directorio Active Guerrilla");
    assert!(
        row.preview.is_some(),
        "the popover shows what the strike commits"
    );
    let directorio_available = available(&exposed, Directorio, Kind::Guerrilla);
    act(
        &mut session,
        "air-strike:strike:camaguey-province:directorio:guerrilla",
    );
    let struck = session.observe();
    let outcome = struck.air_strike.as_ref().unwrap().outcome.clone().unwrap();
    assert_eq!(outcome.space, "camaguey-province");
    assert_eq!(outcome.faction, Directorio);
    assert_eq!(outcome.target, AirStrikeTarget::Guerrilla);
    for state in [State::Active, State::Underground] {
        assert_eq!(
            piece_count(
                &struck,
                "camaguey-province",
                Directorio,
                Kind::Guerrilla,
                state
            ),
            0
        );
    }
    assert_eq!(
        available(&struck, Directorio, Kind::Guerrilla),
        directorio_available + 1
    );
    assert_eq!(control_of(&struck, "camaguey-province"), Some(Government));
    // One Special Activity per Operation (R 4.1).
    assert!(!struck.choices.iter().any(|c| c.action() == "air-strike"));
    assert!(!struck.choices.iter().any(|c| c.action() == "transport"));
    assert_eq!(reopen(&path).observe(), struck);

    act(&mut session, "sweep:finish");
    let handed = session.observe();
    assert_eq!(handed.owner, Syndicate);
    assert!(handed.air_strike.is_none());
    assert_eq!(recorded(&handed), with_air_strike(Operation::Sweep));
    assert!(offered(&handed, "event:unshaded").supported);
    assert!(reported(
        &session,
        "Government's Air Strike removed 1 Active Directorio Guerrilla in Camagüey Province."
    ));
    assert_eq!(reopen(&path).observe(), handed);
}

/// Garrison with an early Air Strike outside the Operation's spaces (R 4.1.1): closing
/// Pinar del Río's only Casino ends Syndicate Control there (R 1.4.5, 1.7). The Garrison
/// is then committed and its cost reserved; the save resumes with Back closed.
#[test]
fn garrison_with_an_early_air_strike_closes_a_casino_and_finishes() {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:garrison");
    assert_eq!(
        control_of(&session.observe(), "pinar-del-rio"),
        Some(Syndicate)
    );
    act(&mut session, "air-strike");
    act(
        &mut session,
        "air-strike:strike:pinar-del-rio:syndicate:casino",
    );
    let struck = session.observe();
    assert_eq!(
        piece_count(
            &struck,
            "pinar-del-rio",
            Syndicate,
            Kind::Casino,
            State::Open
        ),
        0
    );
    assert_eq!(
        piece_count(
            &struck,
            "pinar-del-rio",
            Syndicate,
            Kind::Casino,
            State::Closed
        ),
        1
    );
    assert_eq!(control_of(&struck, "pinar-del-rio"), None);
    assert!(
        !struck
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice"),
        "an early Air Strike commits the Garrison"
    );
    // Same-build save and resume after an early Air Strike with the Garrison still owed.
    assert_eq!(reopen(&path).observe(), struck);

    // The outgoing transfer reserves the Garrison's cost until it pays.
    let balance = struck.resources[Government.index()];
    act(&mut session, "transfer");
    let most = session
        .observe()
        .choices
        .iter()
        .filter_map(|c| c.action().strip_prefix("give:1:"))
        .filter_map(|n| n.parse::<u8>().ok())
        .max()
        .unwrap();
    assert_eq!(most, balance - 2);
    act(&mut session, "back");

    act(&mut session, "garrison:commit-moves");
    act(&mut session, "garrison:finish");
    let handed = session.observe();
    assert_eq!(handed.owner, Syndicate);
    assert_eq!(recorded(&handed), with_air_strike(Operation::Garrison));
    assert!(reported(
        &session,
        "Government's Air Strike closed 1 Syndicate Casino in Pinar del Río."
    ));
    assert_eq!(reopen(&path).observe(), handed);
}

/// 2nd Eligible after 26July's shaded Event (all its Guerrillas Active) and Directorio's
/// Pass: Assault Santiago, then Air Strike Oriente's now-Active 26July Guerrilla. Finish
/// records the Operation + Special Activity and settles card 17 (R 2.3.4).
#[test]
fn assault_after_the_shaded_event_air_strikes_oriente_and_settles_the_card() {
    let (_dir, path, mut session) = open();
    for action in ["event:shaded", "resolve-shaded", "directorio:pass"] {
        act(&mut session, action);
    }
    act(&mut session, "government:assault");
    act(&mut session, "assault:santiago:26july");
    act(&mut session, "air-strike");
    let selecting = session.observe();
    assert!(strikes(&selecting).contains(&"air-strike:strike:oriente:26july:guerrilla"));
    let m26_available = available(&selecting, M26, Kind::Guerrilla);
    act(&mut session, "air-strike:strike:oriente:26july:guerrilla");
    let struck = session.observe();
    assert_eq!(
        piece_count(&struck, "oriente", M26, Kind::Guerrilla, State::Active),
        0
    );
    assert_eq!(available(&struck, M26, Kind::Guerrilla), m26_available + 1);
    act(&mut session, "end-assault");
    let settled = session.observe();
    assert_eq!(recorded(&settled), with_air_strike(Operation::Assault));
    assert!(settled.eligibility.next_card.is_some());
    assert!(offered(&settled, "advance-card").supported);
    assert!(reported(
        &session,
        "Government's Air Strike removed 1 Active 26July Guerrilla in Oriente."
    ));
    assert_eq!(reopen(&path).observe(), settled);
}

/// After the unshaded Event's free Rally places Underground 26July Guerrillas beside the
/// Sierra Maestra Base, the Base is no target (Oerjan Ariander, 13 Jul 2017): "Having
/// Underground Guerrillas in the space indicates that you don't know the exact location of
/// the Base, so you have no target for your Air Strike."
#[test]
fn underground_guerrillas_protect_the_sierra_maestra_base_after_the_unshaded_event() {
    let (_dir, _path, mut session) = open();
    for action in [
        "event:unshaded",
        "rally:beneficiary:26july",
        "rally:sierra-maestra:place:2",
        "directorio:pass",
        "government:assault",
        "air-strike",
    ] {
        act(&mut session, action);
    }
    let view = session.observe();
    assert_eq!(
        piece_count(
            &view,
            "sierra-maestra",
            M26,
            Kind::Guerrilla,
            State::Underground
        ),
        2
    );
    assert_eq!(
        strikes(&view),
        vec![
            "air-strike:strike:la-habana:syndicate:casino",
            "air-strike:strike:pinar-del-rio:syndicate:casino",
        ]
    );
    assert_eq!(
        reason(&view, "sierra-maestra"),
        "Guerrillas protect the Base"
    );
    let rev = view.revision;
    assert!(
        session
            .submit(
                Government,
                rev,
                &format!("{rev}:air-strike:strike:sierra-maestra:26july:base")
            )
            .is_err()
    );
    assert_eq!(session.observe(), view);
}

/// After 26July's Operation Government's Operations are Limited (R 2.3.5): Air Strike is
/// listed refused and changes nothing. Inside Train it is listed refused (R 4.2.2), with a
/// remedy only while Back still leads to an Operation that takes it. On card 18 the menu
/// row stays inspection-only; there Garrison and Sweep are inspection-only rows in this
/// build, and the one playable of the three, Assault, does not list `air-strike`.
#[test]
fn train_limited_operations_and_later_cards_refuse_air_strike() {
    for op in [
        "government:garrison",
        "government:sweep",
        "government:assault",
        "government:train",
    ] {
        let (_dir, path, mut session) = open();
        for action in [
            "march",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:finish",
            "directorio:pass",
            op,
        ] {
            act(&mut session, action);
        }
        let view = session.observe();
        let row = offered(&view, "air-strike");
        assert!(!row.supported, "{op}");
        if op == "government:train" {
            assert_eq!(row.rule, "R 4.1.1, 4.2.2", "{op}");
            assert!(
                row.remedies.is_empty(),
                "Back from a Limited Train reaches only Limited Operations, which take none"
            );
        } else {
            assert_eq!(row.rule, "R 2.3.5, 4.1, 4.2.2", "{op}");
            assert_eq!(
                row.explanation,
                "A Limited Operation takes no Special Activity."
            );
        }
        let bytes = std::fs::read(&path).unwrap();
        assert!(session.submit(Government, view.revision, &row.id).is_err());
        assert_eq!(session.observe(), view);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }

    // An ordinary Train lists it refused, pointing Back to the Operations that take it.
    let (_dir, _path, mut session) = open();
    for action in ["pass", "directorio:pass", "government:train"] {
        act(&mut session, action);
    }
    let train = session.observe();
    let row = offered(&train, "air-strike");
    assert!(!row.supported);
    assert_eq!(row.rule, "R 4.1.1, 4.2.2");
    assert_eq!(
        row.remedies,
        vec!["Go back and choose Garrison, Sweep or Assault"]
    );
    act(&mut session, "back-to-choice");
    act(&mut session, "government:garrison");
    assert!(offered(&session.observe(), "air-strike").supported);

    // Card 18: inspection-only. This build offers Garrison and Sweep there for
    // inspection only, and Assault does not list Air Strike.
    for op in ["government:assault"] {
        let (_dir, _path, mut card18) = open();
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
            act(&mut card18, step);
        }
        let view18 = card18.observe();
        assert_eq!(view18.current_card, 18);
        let row18 = offered(&view18, "government:air-strike");
        assert!(!row18.supported);
        assert!(row18.remedies.is_empty());
        assert!(!offered(&view18, "government:garrison").supported);
        assert!(!offered(&view18, "government:sweep").supported);
        act(&mut card18, op);
        assert!(
            !card18
                .observe()
                .choices
                .iter()
                .any(|c| c.action() == "air-strike"),
            "{op} on card 18"
        );
    }
}

/// Assault as 1st Eligible after two Passes: an Air Strike before its paid space, then
/// Santiago's Assault (its Guerrillas Underground, so nothing is removed, R 3.2.4).
/// Finish records the Operation + Special Activity and opens the Event to Syndicate.
#[test]
fn first_eligible_assault_with_air_strike_hands_the_event_to_syndicate() {
    let (_dir, path, mut session) = open();
    for action in [
        "pass",
        "directorio:pass",
        "government:assault",
        "air-strike",
        "air-strike:strike:sierra-maestra:26july:base",
        "assault:santiago:none",
        "end-assault",
    ] {
        act(&mut session, action);
    }
    let handed = session.observe();
    assert_eq!(handed.owner, Syndicate);
    assert_eq!(recorded(&handed), with_air_strike(Operation::Assault));
    assert!(offered(&handed, "event:unshaded").supported);
    assert!(offered(&handed, "event:shaded").supported);
    assert!(reported(
        &session,
        "Government's Air Strike removed 1 26July Base in Sierra Maestra."
    ));
    assert_eq!(reopen(&path).observe(), handed);
}

/// The defensive Cash guard (local policy; Air Strike has no Seizure, which R 3.2.4 gives
/// Assault) guards a case not found in play: wherever the explored card-17 graph offers
/// Government a playable Air Strike, no piece on the map holds Cash. The graph prunes
/// branches other modules cover, so positions only they reach are not examined.
#[test]
fn no_cash_is_on_the_map_wherever_air_strike_is_playable() {
    let mut offered_somewhere = false;
    for explored in crate::explore::explored() {
        for node in &explored.nodes {
            if node
                .supported
                .contains(&(Government, "air-strike".to_owned()))
            {
                offered_somewhere = true;
                assert!(
                    node.game.observe().spaces.iter().all(|s| s.cash.is_empty()),
                    "{}: Cash on the map while Air Strike is playable",
                    explored.start
                );
            }
        }
    }
    assert!(
        offered_somewhere,
        "the explored graph never offers Air Strike"
    );
}

/// Wrong-seat and stale submissions while Air Strike is open change nothing, and a
/// Format-42 save is refused with the save and its `.previous` byte for byte intact.
#[test]
fn format_42_save_is_refused_preserving_save_and_previous_and_wrong_seat_or_stale_fails() {
    let (_dir, path, mut session) = open();
    for action in [
        "pass",
        "directorio:pass",
        "government:assault",
        "air-strike",
    ] {
        act(&mut session, action);
    }
    let before = session.observe();
    let rev = before.revision;
    let bytes = std::fs::read(&path).unwrap();
    let strike = "air-strike:strike:sierra-maestra:26july:base";
    assert!(
        session
            .submit(Directorio, rev, &format!("{rev}:{strike}"))
            .is_err()
    );
    assert!(
        session
            .submit(Government, rev - 1, &format!("{}:{strike}", rev - 1))
            .is_err()
    );
    assert!(
        session
            .submit(
                Government,
                rev,
                &format!("{rev}:air-strike:strike:havana:directorio:guerrilla")
            )
            .is_err()
    );
    assert_eq!(session.observe(), before);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);

    let prev = previous_path(&path);
    assert!(prev.exists());
    let mut record: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    record["identity"]["format"] = serde_json::json!("42");
    let sealed = super::persistence::reseal(&record);
    std::fs::write(&path, &sealed).unwrap();
    let prev_before = std::fs::read(&prev).unwrap();
    let err = match Session::open(&path, None) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("Format 42 save must be refused"),
    };
    assert!(
        err.contains("in format 42; this build reads format 44"),
        "unexpected refusal wording: {err}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), sealed);
    assert_eq!(std::fs::read(&prev).unwrap(), prev_before);
}

/// #656: a settling Assault keeps its Air Strike, and where it committed, until card 18
/// starts; a reopen restores the record, and a format-43 save, written before the record
/// existed, is refused leaving the save and its `.previous` unchanged (ADR 0003).
#[test]
fn the_finished_operation_survives_reopen_and_a_format_43_save_is_refused() {
    let (_dir, path, mut session) = open();
    for action in [
        "event:shaded",
        "resolve-shaded",
        "directorio:pass",
        "government:assault",
        "assault:santiago:26july",
        "air-strike",
        "air-strike:strike:oriente:26july:guerrilla",
        "end-assault",
    ] {
        act(&mut session, action);
    }
    let settled = session.observe();
    let finished = settled
        .finished_operation
        .as_ref()
        .expect("the settled Assault's record");
    assert_eq!(finished.operation, Operation::Assault);
    assert_eq!(
        finished.air_strike.as_ref().map(|s| s.space.as_str()),
        Some("oriente")
    );
    assert_eq!(finished.transport, None);
    let after = finished
        .activity_after
        .expect("where the Air Strike committed");
    assert_eq!(
        (after.paid, after.activations, after.follow_up),
        (1, 0, false)
    );
    assert_eq!(reopen(&path).observe(), settled);

    let bytes = std::fs::read(&path).unwrap();
    let prev = previous_path(&path);
    assert!(prev.exists());
    let mut record: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    record["identity"]["format"] = serde_json::json!("43");
    let sealed = super::persistence::reseal(&record);
    std::fs::write(&path, &sealed).unwrap();
    let prev_before = std::fs::read(&prev).unwrap();
    let err = match Session::open(&path, None) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("Format 43 save must be refused"),
    };
    assert!(
        err.contains("in format 43; this build reads format 44"),
        "unexpected refusal wording: {err}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), sealed);
    assert_eq!(std::fs::read(&prev).unwrap(), prev_before);
}

/// Garrison and Sweep in the other earned role: 2nd Eligible after 26July's shaded Event.
/// Each takes an Air Strike on Oriente's now-Active 26July Guerrilla, records Operation +
/// Special Activity and settles card 17.
#[test]
fn garrison_and_sweep_as_second_eligible_after_the_event_settle_the_card() {
    for (operation, steps, record) in [
        (
            "government:garrison",
            &["garrison:commit-moves", "garrison:finish"][..],
            Operation::Garrison,
        ),
        (
            "government:sweep",
            &["sweep:dest:add:santiago", "sweep:commit", "sweep:finish"][..],
            Operation::Sweep,
        ),
    ] {
        let (_dir, path, mut session) = open();
        for action in [
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            operation,
        ] {
            act(&mut session, action);
        }
        act(&mut session, "air-strike");
        act(&mut session, "air-strike:strike:oriente:26july:guerrilla");
        assert_eq!(
            piece_count(
                &session.observe(),
                "oriente",
                M26,
                Kind::Guerrilla,
                State::Active
            ),
            0,
            "{operation}"
        );
        for step in steps {
            act(&mut session, step);
        }
        let settled = session.observe();
        assert_eq!(recorded(&settled), with_air_strike(record), "{operation}");
        assert!(settled.eligibility.next_card.is_some(), "{operation}");
        assert!(offered(&settled, "advance-card").supported, "{operation}");
        assert_eq!(reopen(&path).observe(), settled, "{operation}");
    }
}
