//! #555: Government's Reprisal Special Activity (R 4.1, 4.1.1, 4.2.3, 1.7, 2.3.4–2.3.5)
//! on card 17, played through the checked `Session` boundary.
//!
//! Each expected board is worked from the prepared *Alberto Bayo* opening. Government
//! Controls Havana (Active Support, 2 Underground Directorio Guerrillas), Camagüey City
//! (Passive Support), Santiago (Neutral, 2 Troops, 1 Police, 2 Underground 26July
//! Guerrillas) and Las Villas (Neutral, 3 Troops). Camagüey Province is at Passive
//! Opposition with 1 Underground Directorio Guerrilla; Sierra Maestra at Active
//! Opposition with 26July's Base alone. 26July's standing opens at 7 (Total Opposition 6:
//! Matanzas 1, Camagüey Province 1, Oriente 2, Sierra Maestra 2; and 1 Base), and
//! Directorio's at 1 (it Controls Camagüey Province, Population 1). Santiago borders only
//! Sierra Maestra; Havana only La Habana.
use super::SEED;
use cuba_libre_unfolded::{
    CardActionKind, Choice, Faction, Kind, Observation, Operation, ReprisalPhaseView,
    SpecialActivity, State, SweepPhaseView, save::Session,
};
use std::path::Path;
use tempfile::TempDir;
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

fn open() -> (TempDir, std::path::PathBuf, Session) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("reprisal.json");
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

/// The supported Reprisal choices whose action starts with `prefix`, sorted.
fn listed<'a>(view: &'a Observation, prefix: &str) -> Vec<&'a str> {
    let mut found: Vec<&str> = view
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with(prefix))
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

fn space<'a>(view: &'a Observation, id: &str) -> &'a cuba_libre_unfolded::Space {
    view.spaces.iter().find(|s| s.id == id).unwrap()
}

fn guerrillas(view: &Observation, id: &str, faction: Faction, state: State) -> u8 {
    space(view, id)
        .pieces
        .iter()
        .filter(|g| g.faction == faction && g.kind == Kind::Guerrilla && g.state == state)
        .map(|g| g.count)
        .sum()
}

fn score(view: &Observation, faction: Faction) -> i16 {
    view.standings[faction.index()].score
}

fn recorded(view: &Observation) -> CardActionKind {
    view.eligibility
        .card_actions
        .iter()
        .find(|a| a.faction == Government)
        .unwrap()
        .kind
}

fn with_reprisal(operation: Operation) -> CardActionKind {
    CardActionKind::OperationWithSpecialActivity {
        operation,
        special_activity: Some(SpecialActivity::Reprisal),
    }
}

fn reported(session: &Session, line: &str) -> bool {
    session.reports().iter().any(|r| {
        r.faction == Government
            && r.articles
                .iter()
                .any(|a| a.title == "Reprisal" && a.lines.iter().any(|l| l == line))
    })
}

/// 1st Eligible after two Passes: Sweep Camagüey Province with 3 Troops from Las Villas,
/// which gives Government Control there (3 cubes against 1 Guerrilla) and leaves Las
/// Villas empty. With the Forest Activation still pending, Reprisal in Camagüey Province
/// places a marker, shifts Passive Opposition to Neutral (26July 7 → 6) and moves the
/// Underground Directorio Guerrilla into Las Villas, where Directorio now Controls
/// Population 2 (Directorio 0 → 2). Nothing Underground is left to Activate, so the Sweep
/// is done; Finish records Sweep with Reprisal and opens the Event to Syndicate.
#[test]
fn sweep_takes_control_and_reprisal_there_relocates_into_las_villas() {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");

    // The menu row points into the three Operations Reprisal accompanies.
    let menu = session.observe();
    let row = offered(&menu, "government:reprisal");
    assert!(!row.supported);
    assert_eq!(row.remedies, vec!["Choose Garrison, Sweep or Assault"]);

    act(&mut session, "government:sweep");
    act(&mut session, "reprisal");
    let selecting = session.observe();
    assert_eq!(
        selecting.reprisal.as_ref().unwrap().phase,
        ReprisalPhaseView::SelectingSpace
    );
    assert_eq!(
        listed(&selecting, "reprisal:space:"),
        vec!["reprisal:space:havana", "reprisal:space:santiago"]
    );
    assert_eq!(
        listed(&selecting, "reprisal:here:"),
        vec!["reprisal:here:camaguey-city", "reprisal:here:las-villas"]
    );
    assert_eq!(
        reason(&selecting, "camaguey-province"),
        "Not Government-controlled"
    );
    assert_eq!(reason(&selecting, "ec-pinar-la-habana"), "Economic center");
    assert_eq!(reason(&selecting, "santiago"), "Reprisal here");
    // Same-build save and resume while Reprisal is open.
    assert_eq!(reopen(&path).observe(), selecting);
    act(&mut session, "reprisal:cancel");
    assert!(offered(&session.observe(), "back-to-choice").supported);

    act(&mut session, "sweep:dest:add:camaguey-province");
    act(&mut session, "sweep:move:camaguey-province");
    act(&mut session, "sweep:origin:las-villas");
    for _ in 0..3 {
        act(&mut session, "sweep:quantity:troops:add");
    }
    act(&mut session, "sweep:plan-move");
    act(&mut session, "sweep:commit");
    let swept = session.observe();
    assert!(matches!(
        swept.sweep.as_ref().unwrap().phase,
        SweepPhaseView::Activating
    ));
    assert_eq!(score(&swept, Directorio), 0);

    act(&mut session, "reprisal");
    let selecting = session.observe();
    assert!(listed(&selecting, "reprisal:space:").contains(&"reprisal:space:camaguey-province"));
    assert_eq!(
        reason(&selecting, "las-villas"),
        "Not Government-controlled"
    );
    act(&mut session, "reprisal:space:camaguey-province");
    let relocating = session.observe();
    assert_eq!(
        relocating.reprisal.as_ref().unwrap().phase,
        ReprisalPhaseView::Relocating
    );
    assert_eq!(
        listed(&relocating, "reprisal:move:"),
        vec![
            "reprisal:move:camaguey-city:directorio:underground",
            "reprisal:move:ec-las-villas-camaguey:directorio:underground",
            "reprisal:move:las-villas:directorio:underground",
            "reprisal:move:oriente:directorio:underground",
        ]
    );
    assert_eq!(reason(&relocating, "camaguey-province"), "Reprisal space");
    assert_eq!(reason(&relocating, "las-villas"), "Relocate here");
    assert_eq!(reason(&relocating, "havana"), "Not adjacent");
    assert_eq!(reopen(&path).observe(), relocating);
    let row = offered(
        &relocating,
        "reprisal:move:las-villas:directorio:underground",
    );
    assert_eq!(row.label, "Move 1 Directorio Underground Guerrilla here");
    assert!(
        row.preview.is_some(),
        "the popover shows what Reprisal commits"
    );

    act(
        &mut session,
        "reprisal:move:las-villas:directorio:underground",
    );
    let done = session.observe();
    let province = space(&done, "camaguey-province");
    assert_eq!((province.terror, province.support), (1, 0));
    assert_eq!(province.control(), Some(Government));
    assert_eq!(
        guerrillas(&done, "las-villas", Directorio, State::Underground),
        1
    );
    assert_eq!(space(&done, "las-villas").control(), Some(Directorio));
    assert_eq!(score(&done, M26), 6);
    assert_eq!(score(&done, Directorio), 2);
    assert_eq!(done.sweep.as_ref().unwrap().phase, SweepPhaseView::Done);
    // One Special Activity per Operation (R 4.1).
    for activity in ["reprisal", "air-strike", "transport"] {
        assert!(
            !done.choices.iter().any(|c| c.action() == activity),
            "{activity}"
        );
    }
    assert_eq!(reopen(&path).observe(), done);

    act(&mut session, "sweep:finish");
    let handed = session.observe();
    assert_eq!(handed.owner, Syndicate);
    assert!(handed.reprisal.is_none());
    assert_eq!(recorded(&handed), with_reprisal(Operation::Sweep));
    assert!(offered(&handed, "event:unshaded").supported);
    assert!(reported(
        &session,
        "Government's Reprisal in Camagüey Province placed a Terror marker, shifted the space from Passive Opposition to Neutral and moved 1 Underground Directorio Guerrilla to Las Villas."
    ));
    assert_eq!(reopen(&path).observe(), handed);
}

/// Sweep Sierra Maestra with 2 Troops from Santiago: Government Controls it (2 Troops
/// against the Base), and Santiago passes to 26July (1 Police against 2 Guerrillas).
/// Reprisal in Sierra Maestra, where no Guerrilla is, commits at once: a marker and Active
/// → Passive Opposition (26July 7 → 6), nothing relocated (local policy, #555).
#[test]
fn sweep_into_sierra_maestra_and_reprisal_without_a_guerrilla() {
    let (_dir, path, mut session) = open();
    for action in [
        "pass",
        "directorio:pass",
        "government:sweep",
        "sweep:dest:add:sierra-maestra",
        "sweep:move:sierra-maestra",
        "sweep:origin:santiago",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "sweep:commit",
    ] {
        act(&mut session, action);
    }
    let swept = session.observe();
    assert_eq!(space(&swept, "santiago").control(), Some(M26));
    assert_eq!(space(&swept, "sierra-maestra").control(), Some(Government));
    act(&mut session, "reprisal");
    let selecting = session.observe();
    assert!(listed(&selecting, "reprisal:here:").contains(&"reprisal:here:sierra-maestra"));
    assert!(!listed(&selecting, "reprisal:space:").contains(&"reprisal:space:santiago"));
    act(&mut session, "reprisal:here:sierra-maestra");
    let done = session.observe();
    let sierra = space(&done, "sierra-maestra");
    assert_eq!((sierra.terror, sierra.support), (1, -1));
    assert_eq!(score(&done, M26), 6);
    let outcome = done.reprisal.as_ref().unwrap().outcome.clone().unwrap();
    assert!(outcome.relocated.is_none());
    assert_eq!(reopen(&path).observe(), done);
    act(&mut session, "sweep:finish");
    let handed = session.observe();
    assert_eq!(recorded(&handed), with_reprisal(Operation::Sweep));
    assert!(reported(
        &session,
        "Government's Reprisal in Sierra Maestra placed a Terror marker and shifted the space from Active Opposition to Passive Opposition."
    ));
}

/// Garrison with an early Reprisal outside the Operation's spaces (R 4.1.1): the
/// playbook's move of an Underground 26July Guerrilla from Santiago to Sierra Maestra,
/// which stays Underground; Santiago is Neutral, so it takes the marker and keeps its
/// level. The Garrison is then committed and its cost reserved; the save resumes with
/// Back closed.
#[test]
fn garrison_with_an_early_reprisal_relocates_from_santiago_and_finishes() {
    let (_dir, path, mut session) = open();
    for action in [
        "pass",
        "directorio:pass",
        "government:garrison",
        "reprisal",
        "reprisal:space:santiago",
    ] {
        act(&mut session, action);
    }
    assert_eq!(
        listed(&session.observe(), "reprisal:move:"),
        vec!["reprisal:move:sierra-maestra:26july:underground"]
    );
    act(
        &mut session,
        "reprisal:move:sierra-maestra:26july:underground",
    );
    let done = session.observe();
    let santiago = space(&done, "santiago");
    assert_eq!((santiago.terror, santiago.support), (1, 0));
    assert_eq!(guerrillas(&done, "santiago", M26, State::Underground), 1);
    assert_eq!(
        guerrillas(&done, "sierra-maestra", M26, State::Underground),
        1
    );
    assert!(
        !done.choices.iter().any(|c| c.action() == "back-to-choice"),
        "an early Reprisal commits the Garrison"
    );
    assert_eq!(reopen(&path).observe(), done);

    let balance = done.resources[Government.index()];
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
    assert_eq!(recorded(&handed), with_reprisal(Operation::Garrison));
    assert!(reported(
        &session,
        "Government's Reprisal in Santiago de Cuba placed a Terror marker and moved 1 Underground 26July Guerrilla to Sierra Maestra."
    ));
    assert_eq!(reopen(&path).observe(), handed);
}

/// 2nd Eligible after 26July's shaded Event (all its Guerrillas Active) and Directorio's
/// Pass: Reprisal in Santiago moves 1 of its 2 Active 26July Guerrillas to Sierra Maestra,
/// still Active. Santiago's Assault then reads the board as it is and removes the 1 left.
/// Finish records the Operation + Special Activity and settles card 17 (R 2.3.4).
#[test]
fn assault_after_the_shaded_event_reads_the_board_reprisal_left() {
    let (_dir, path, mut session) = open();
    for action in [
        "event:shaded",
        "resolve-shaded",
        "directorio:pass",
        "government:assault",
        "reprisal",
        "reprisal:space:santiago",
        "reprisal:move:sierra-maestra:26july:active",
    ] {
        act(&mut session, action);
    }
    let moved = session.observe();
    assert_eq!(guerrillas(&moved, "santiago", M26, State::Active), 1);
    assert_eq!(guerrillas(&moved, "sierra-maestra", M26, State::Active), 1);
    act(&mut session, "assault:santiago:26july");
    let assaulted = session.observe();
    assert_eq!(guerrillas(&assaulted, "santiago", M26, State::Active), 0);
    assert_eq!(
        guerrillas(&assaulted, "sierra-maestra", M26, State::Active),
        1
    );
    act(&mut session, "end-assault");
    let settled = session.observe();
    assert_eq!(recorded(&settled), with_reprisal(Operation::Assault));
    assert!(offered(&settled, "advance-card").supported);
    let finished = settled
        .finished_operation
        .as_ref()
        .expect("the settled Assault's record");
    assert_eq!(
        finished.reprisal.as_ref().map(|r| r.space.as_str()),
        Some("santiago")
    );
    assert!(reported(
        &session,
        "Government's Reprisal in Santiago de Cuba placed a Terror marker and moved 1 Active 26July Guerrilla to Sierra Maestra."
    ));
    let after = finished.activity_after.expect("where Reprisal committed");
    assert_eq!(
        (after.paid, after.activations, after.follow_up),
        (0, 0, false)
    );
    assert_eq!(reopen(&path).observe(), settled);
}

/// After 26July's Operation Government's Operations are Limited (R 2.3.5): Reprisal is
/// listed refused and changes nothing. Inside Train it is listed refused (R 4.2.3), with
/// a remedy only while Back still leads to an Operation that takes it. On card 18 the
/// menu row stays inspection-only, and Assault does not list Reprisal.
#[test]
fn train_limited_operations_and_later_cards_refuse_reprisal() {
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
        let row = offered(&view, "reprisal");
        assert!(!row.supported, "{op}");
        if op == "government:train" {
            assert_eq!(row.rule, "R 4.1.1, 4.2.3", "{op}");
            assert!(row.remedies.is_empty());
        } else {
            assert_eq!(row.rule, "R 2.3.5, 4.1, 4.2.3", "{op}");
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

    let (_dir, _path, mut session) = open();
    for action in ["pass", "directorio:pass", "government:train"] {
        act(&mut session, action);
    }
    let row = offered(&session.observe(), "reprisal").clone();
    assert!(!row.supported);
    assert_eq!(row.rule, "R 4.1.1, 4.2.3");
    assert_eq!(
        row.remedies,
        vec!["Go back and choose Garrison, Sweep or Assault"]
    );
    act(&mut session, "back-to-choice");
    act(&mut session, "government:garrison");
    assert!(offered(&session.observe(), "reprisal").supported);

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
    let row18 = offered(&view18, "government:reprisal");
    assert!(!row18.supported);
    assert!(row18.remedies.is_empty());
    act(&mut card18, "government:assault");
    assert!(
        !card18
            .observe()
            .choices
            .iter()
            .any(|c| c.action() == "reprisal")
    );
}

/// Wherever the explored card-17 graph offers Government a playable Reprisal, no piece on
/// the map holds Cash, so a relocated Guerrilla's Cash (R 4.5.2) is reached only by the
/// unit fixture `reprisal::tests::government_chooses_a_guerrilla_with_or_without_its_cash`.
/// The graph prunes branches other modules cover, so positions only they reach are not
/// examined.
#[test]
fn no_cash_is_on_the_map_wherever_reprisal_is_playable() {
    let mut offered_somewhere = false;
    for explored in crate::explore::explored() {
        for node in &explored.nodes {
            if node
                .supported
                .contains(&(Government, "reprisal".to_owned()))
            {
                offered_somewhere = true;
                assert!(
                    node.game.observe().spaces.iter().all(|s| s.cash.is_empty()),
                    "{}: Cash on the map while Reprisal is playable",
                    explored.start
                );
            }
        }
    }
    assert!(
        offered_somewhere,
        "the explored graph never offers Reprisal"
    );
}

/// Wrong-seat, stale and illegal submissions change nothing: an economic center or a
/// space Government does not Control while Reprisal awaits its space; a skipped
/// relocation, a non-adjacent destination, a wrong face or a Cash holder that is not there
/// while it awaits its relocation. A Format-44 save is refused with the save and its
/// `.previous` byte for byte intact.
#[test]
fn format_44_save_is_refused_and_wrong_seat_stale_or_illegal_reprisal_fails() {
    let (_dir, path, mut session) = open();
    for action in ["pass", "directorio:pass", "government:assault", "reprisal"] {
        act(&mut session, action);
    }
    let selecting = session.observe();
    let rev = selecting.revision;
    let bytes = std::fs::read(&path).unwrap();
    for illegal in [
        "reprisal:here:ec-oriente-sierra",
        "reprisal:space:ec-las-villas-camaguey",
        "reprisal:here:camaguey-province",
        "reprisal:space:camaguey-province",
        "reprisal:move:la-habana:directorio:underground",
    ] {
        assert!(
            session
                .submit(Government, rev, &format!("{rev}:{illegal}"))
                .is_err(),
            "{illegal}"
        );
    }
    assert_eq!(session.observe(), selecting);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    act(&mut session, "reprisal:space:havana");
    let before = session.observe();
    let rev = before.revision;
    let bytes = std::fs::read(&path).unwrap();
    let relocate = "reprisal:move:la-habana:directorio:underground";
    assert!(
        session
            .submit(Directorio, rev, &format!("{rev}:{relocate}"))
            .is_err()
    );
    assert!(
        session
            .submit(Government, rev - 1, &format!("{}:{relocate}", rev - 1))
            .is_err()
    );
    for illegal in [
        "reprisal:here:havana",
        "reprisal:move:matanzas:directorio:underground",
        "reprisal:move:la-habana:directorio:active",
        "reprisal:move:la-habana:directorio:underground:cash:1",
    ] {
        assert!(
            session
                .submit(Government, rev, &format!("{rev}:{illegal}"))
                .is_err(),
            "{illegal}"
        );
    }
    assert_eq!(session.observe(), before);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);

    let prev = previous_path(&path);
    assert!(prev.exists());
    let mut record: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    record["identity"]["format"] = serde_json::json!("44");
    let sealed = super::persistence::reseal(&record);
    std::fs::write(&path, &sealed).unwrap();
    let prev_before = std::fs::read(&prev).unwrap();
    let err = match Session::open(&path, None) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("Format 44 save must be refused"),
    };
    assert!(
        err.contains("in format 44; this build reads format 45"),
        "unexpected refusal wording: {err}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), sealed);
    assert_eq!(std::fs::read(&prev).unwrap(), prev_before);
}
