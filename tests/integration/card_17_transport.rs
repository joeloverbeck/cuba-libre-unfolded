//! #553: Government's Transport Special Activity (R 4.1, 4.1.1, 4.2.1, 2.3.4–2.3.5, 1.7) on card 17.
use super::SEED;
use cuba_libre_unfolded::{
    CardActionKind, Choice, Faction, Kind, Observation, Operation, SpecialActivity, State,
    SweepPhaseView, TrainPhaseView, TransportPhaseView, save::Session,
};
use std::path::Path;
use tempfile::TempDir;
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

fn open() -> (TempDir, std::path::PathBuf, Session) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("transport.json");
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
fn early_transport_before_assault_opens_event_and_reserves_cost() {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");

    // On card 17 Government's menu, `government:transport` points to the 4 playable Ops.
    let menu = session.observe();
    let preview = offered(&menu, "government:transport");
    assert!(!preview.supported);
    assert_eq!(
        preview.remedies,
        vec!["Choose Train, Garrison, Sweep or Assault"]
    );

    act(&mut session, "government:assault");
    act(&mut session, "transport");

    // SelectingOrigin: save/resume preserves phase and offers Havana & Santiago (not Provinces without Govt Base).
    let selecting_origin = session.observe();
    assert_eq!(
        selecting_origin.transport.as_ref().unwrap().phase,
        TransportPhaseView::SelectingOrigin
    );
    assert_eq!(reopen(&path).observe(), selecting_origin);
    assert!(offered(&selecting_origin, "transport:origin:havana").supported);
    assert!(offered(&selecting_origin, "transport:origin:santiago").supported);
    assert!(
        !selecting_origin
            .choices
            .iter()
            .any(|c| c.action() == "transport:origin:las-villas"),
        "Las Villas has no Government Base yet"
    );

    // SelectingDestination: save/resume preserves origin, Change origin & Back to Operation work cleanly.
    act(&mut session, "transport:origin:havana");
    let selecting_dest = session.observe();
    assert_eq!(
        selecting_dest.transport.as_ref().unwrap().phase,
        TransportPhaseView::SelectingDestination
    );
    assert_eq!(
        selecting_dest.transport.as_ref().unwrap().origin.as_deref(),
        Some("havana")
    );
    assert_eq!(reopen(&path).observe(), selecting_dest);
    // Havana itself is excluded; Sierra Maestra offers 1, 2, 3 Troops (never 0).
    assert!(
        !selecting_dest
            .choices
            .iter()
            .any(|c| c.action().starts_with("transport:move:havana:"))
    );
    assert!(
        !selecting_dest
            .choices
            .iter()
            .any(|c| c.action().ends_with(":0"))
    );
    for n in 1..=3 {
        let choice = offered(
            &selecting_dest,
            &format!("transport:move:sierra-maestra:{n}"),
        );
        assert!(choice.supported);
        assert!(choice.preview.is_some());
    }

    // Change origin returns to SelectingOrigin; Back to Operation leaves Transport unused and Back open.
    act(&mut session, "transport:change-origin");
    assert_eq!(
        session.observe().transport.as_ref().unwrap().phase,
        TransportPhaseView::SelectingOrigin
    );
    act(&mut session, "transport:cancel");
    let cancelled = session.observe();
    assert!(cancelled.transport.is_none());
    assert!(offered(&cancelled, "transport").supported);
    assert!(offered(&cancelled, "back-to-choice").supported);

    // Now commit early Transport: 2 Troops Havana -> Sierra Maestra.
    act(&mut session, "transport");
    act(&mut session, "transport:origin:havana");
    act(&mut session, "transport:move:sierra-maestra:2");

    let after_transport = session.observe();
    assert_eq!(
        after_transport.transport.as_ref().unwrap().phase,
        TransportPhaseView::Used
    );
    let outcome = after_transport
        .transport
        .as_ref()
        .unwrap()
        .outcome
        .as_ref()
        .unwrap();
    assert_eq!(outcome.origin, "havana");
    assert_eq!(outcome.destination, "sierra-maestra");
    assert_eq!(outcome.troops, 2);
    assert_eq!(
        piece_count(
            &after_transport,
            "havana",
            Government,
            Kind::Troops,
            State::Ordinary
        ),
        4
    );
    assert_eq!(
        piece_count(
            &after_transport,
            "sierra-maestra",
            Government,
            Kind::Troops,
            State::Ordinary
        ),
        2
    );
    // Control flips immediately in Sierra Maestra (2T > 1 M26 Base); Havana stays Government.
    assert_eq!(
        control_of(&after_transport, "sierra-maestra"),
        Some(Government)
    );
    assert_eq!(control_of(&after_transport, "havana"), Some(Government));
    // Early Transport closes Back and cannot be used a second time.
    assert!(
        !after_transport
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice")
    );
    assert!(
        !after_transport
            .choices
            .iter()
            .any(|c| c.action() == "transport")
    );
    // Exact replay persists the committed Transport and closed Back while Assault is still owed.
    assert_eq!(reopen(&path).observe(), after_transport);

    // Outgoing transfer reserves 2 Resources (Firm US Alliance Assault cost) until Assault pays.
    let govt_res = after_transport.resources[Government.index()];
    act(&mut session, "transfer");
    let transfer_view = session.observe();
    let max_give = transfer_view
        .choices
        .iter()
        .filter_map(|c| c.action().strip_prefix("give:1:"))
        .filter_map(|n| n.parse::<u8>().ok())
        .max()
        .unwrap();
    assert_eq!(max_give, govt_res - 2);
    act(&mut session, "back");

    // Assault Sierra Maestra (2 Troops in Mountain = floor(2/2) = 1 damage) removes M26 Base!
    act(&mut session, "assault:sierra-maestra:26july");
    let after_assault = session.observe();
    assert_eq!(
        piece_count(
            &after_assault,
            "sierra-maestra",
            M26,
            Kind::Base,
            State::Ordinary
        ),
        0
    );

    // Finish Assault records Operation + Special Activity (Transport) and opens Event to Syndicate!
    act(&mut session, "end-assault");
    let handed = session.observe();
    assert_eq!(handed.owner, Syndicate);
    assert!(handed.transport.is_none());
    let recorded = handed
        .eligibility
        .card_actions
        .iter()
        .find(|a| a.faction == Government)
        .unwrap();
    assert_eq!(
        recorded.kind,
        CardActionKind::OperationWithSpecialActivity {
            operation: Operation::Assault,
            special_activity: Some(SpecialActivity::Transport),
        }
    );
    assert!(offered(&handed, "event:unshaded").supported);
    assert!(offered(&handed, "event:shaded").supported);
    assert!(offered(&handed, "syndicate:pass").supported);
    assert!(offered(&handed, "syndicate:limited-operation").supported);

    // Action report records Transport cleanly.
    let history = session.reports();
    assert!(
        history.iter().any(|r| {
            r.faction == Government
                && r.articles.iter().any(|a| {
                    a.title == "Transport"
                        && a.lines
                            .iter()
                            .any(|l| l.contains("Havana") && l.contains("Sierra Maestra"))
                })
        }),
        "missing Transport report in {history:?}"
    );
    assert_eq!(reopen(&path).observe(), handed);
}

#[test]
fn sweep_with_transport_early_and_mid_activating() {
    // Route A: early Transport 3T Havana -> Oriente, then Sweep Oriente (activates 1U M26).
    {
        let (_dir, path, mut session) = open();
        act(&mut session, "pass");
        act(&mut session, "directorio:pass");
        act(&mut session, "government:sweep");
        act(&mut session, "transport");
        act(&mut session, "transport:origin:havana");
        act(&mut session, "transport:move:oriente:3");
        assert_eq!(control_of(&session.observe(), "oriente"), Some(Government));
        act(&mut session, "sweep:dest:add:oriente");
        act(&mut session, "sweep:commit");
        assert_eq!(
            session.observe().sweep.as_ref().unwrap().phase,
            SweepPhaseView::Activating
        );
        act(&mut session, "sweep:activate:oriente:m26=1");
        act(&mut session, "sweep:finish");
        let done = session.observe();
        assert_eq!(done.owner, Syndicate);
        assert!(offered(&done, "event:unshaded").supported);
        assert_eq!(reopen(&path).observe(), done);
    }

    // Route B (Oerjan BGG #1849404): select [Havana, Oriente], commit Sweep, Activate Havana
    // (2U DR -> phase enters Done), Transport 3T Havana -> Oriente -> re-enters Activating!
    {
        let (_dir, path, mut session) = open();
        act(&mut session, "pass");
        act(&mut session, "directorio:pass");
        act(&mut session, "government:sweep");
        act(&mut session, "sweep:dest:add:havana");
        act(&mut session, "sweep:dest:add:oriente");
        act(&mut session, "sweep:commit");
        let after_commit = session.observe();
        assert_eq!(
            after_commit.sweep.as_ref().unwrap().pending_spaces,
            vec!["havana".to_owned()]
        );
        act(&mut session, "sweep:activate:havana:directorio=2");
        assert_eq!(
            session.observe().sweep.as_ref().unwrap().phase,
            SweepPhaseView::Done
        );
        act(&mut session, "transport");
        act(&mut session, "transport:origin:havana");
        act(&mut session, "transport:move:oriente:3");
        let reopened = session.observe();
        assert_eq!(
            reopened.sweep.as_ref().unwrap().phase,
            SweepPhaseView::Activating
        );
        assert_eq!(
            reopened.sweep.as_ref().unwrap().pending_spaces,
            vec!["oriente".to_owned()]
        );
        assert_eq!(reopen(&path).observe(), reopened);
        act(&mut session, "sweep:activate:oriente:m26=1");
        assert_eq!(
            session.observe().sweep.as_ref().unwrap().phase,
            SweepPhaseView::Done
        );
        act(&mut session, "sweep:finish");
        let done = session.observe();
        assert_eq!(done.owner, Syndicate);
        assert!(offered(&done, "event:shaded").supported);
    }
}

#[test]
fn train_with_transport_volko_base_combo_and_govt_base_origin_to_ec() {
    // Route A (Volko BGG #1068436 / Oerjan #2129242, 2nd Eligible after shaded Event):
    // Train Havana -> Transport 3T Havana -> Camagüey Province -> Train Camagüey Province ->
    // Follow-up Base exchange in Camagüey Province -> Finish settles card 17!
    {
        let (_dir, path, mut session) = open();
        act(&mut session, "event:shaded");
        act(&mut session, "resolve-shaded");
        // Directorio is 2nd Eligible after 26July's shaded Event; Directorio Passes -> Government.
        act(&mut session, "directorio:pass");
        act(&mut session, "government:train");
        act(&mut session, "train:select:havana");
        act(&mut session, "train:place:troops:add");
        act(&mut session, "train:place:troops:add");
        act(&mut session, "train:place:confirm");

        // Mid-Train Transport: 3T Havana -> Camagüey Province.
        act(&mut session, "transport");
        act(&mut session, "transport:origin:havana");
        act(&mut session, "transport:move:camaguey-province:3");

        // Pay Camagüey Province (no Govt Base yet -> pays immediately, 0 cubes), then Base follow-up!
        act(&mut session, "train:select:camaguey-province");
        act(&mut session, "train:followup:base");
        act(&mut session, "train:base:space:camaguey-province");
        act(&mut session, "train:base:mix:2t");
        let after_base = session.observe();
        assert_eq!(
            piece_count(
                &after_base,
                "camaguey-province",
                Government,
                Kind::Base,
                State::Ordinary
            ),
            1
        );
        assert_eq!(
            after_base.train.as_ref().unwrap().phase,
            TrainPhaseView::FollowUpDone
        );
        act(&mut session, "train:finish");
        let settled = session.observe();
        assert!(settled.finished && settled.eligibility.next_card.is_some());
        let recorded = settled
            .eligibility
            .card_actions
            .iter()
            .find(|a| a.faction == Government)
            .unwrap();
        assert_eq!(
            recorded.kind,
            CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Train,
                special_activity: Some(SpecialActivity::Transport),
            }
        );
        assert_eq!(reopen(&path).observe(), settled);
    }

    // Route B (FollowUpDone + Government Base Province origin + EC destination):
    // Train Las Villas (0 cubes) -> Base exchange 2t (places Govt Base in Las Villas, leaving 1T) ->
    // FollowUpDone Transport 1T Las Villas -> ec-las-villas-camaguey -> Finish Train!
    {
        let (_dir, path, mut session) = open();
        act(&mut session, "pass");
        act(&mut session, "directorio:pass");
        act(&mut session, "government:train");
        act(&mut session, "train:select:las-villas");
        act(&mut session, "train:followup:base");
        act(&mut session, "train:base:space:las-villas");
        act(&mut session, "train:base:mix:2t");
        let after_base = session.observe();
        assert_eq!(
            after_base.train.as_ref().unwrap().phase,
            TrainPhaseView::FollowUpDone
        );
        assert!(offered(&after_base, "transport").supported);
        act(&mut session, "transport");
        // Las Villas now has a Government Base and 1 Troop -> legal origin (max 1 Troop)!
        let orig = session.observe();
        assert!(offered(&orig, "transport:origin:las-villas").supported);
        act(&mut session, "transport:origin:las-villas");
        let dest = session.observe();
        assert!(offered(&dest, "transport:move:ec-las-villas-camaguey:1").supported);
        assert!(
            !dest
                .choices
                .iter()
                .any(|c| c.action() == "transport:move:ec-las-villas-camaguey:2")
        );
        act(&mut session, "transport:move:ec-las-villas-camaguey:1");
        let moved = session.observe();
        assert_eq!(
            piece_count(
                &moved,
                "ec-las-villas-camaguey",
                Government,
                Kind::Troops,
                State::Ordinary
            ),
            1
        );
        assert_eq!(control_of(&moved, "ec-las-villas-camaguey"), None);
        act(&mut session, "train:finish");
        let done = session.observe();
        assert_eq!(done.owner, Syndicate);
        assert!(offered(&done, "event:unshaded").supported);
        assert_eq!(reopen(&path).observe(), done);
    }
}

#[test]
fn garrison_with_transport_flips_origin_control_to_ec_and_finishes() {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:garrison");

    // Santiago de Cuba starts with 2 Troops + 1 Police vs 2 M26 Guerrillas + 1 DR Guerrilla
    // (3 vs 3? No: 2T + 1P = 3 vs 1 M26 + 1 DR = 2 -> Government Control).
    // Moving 2 Troops out leaves 1 Police vs 2 Insurgents -> flips Control!
    assert_eq!(control_of(&session.observe(), "santiago"), Some(Government));
    act(&mut session, "transport");
    act(&mut session, "transport:origin:santiago");
    act(&mut session, "transport:move:ec-oriente-sierra:2");
    let moved = session.observe();
    assert_ne!(control_of(&moved, "santiago"), Some(Government));
    assert_eq!(control_of(&moved, "ec-oriente-sierra"), None);
    assert_eq!(
        piece_count(
            &moved,
            "ec-oriente-sierra",
            Government,
            Kind::Troops,
            State::Ordinary
        ),
        2
    );

    act(&mut session, "garrison:commit-moves");
    act(&mut session, "garrison:finish");
    let handed = session.observe();
    assert_eq!(handed.owner, Syndicate);
    let recorded = handed
        .eligibility
        .card_actions
        .iter()
        .find(|a| a.faction == Government)
        .unwrap();
    assert_eq!(
        recorded.kind,
        CardActionKind::OperationWithSpecialActivity {
            operation: Operation::Garrison,
            special_activity: Some(SpecialActivity::Transport),
        }
    );
    assert!(offered(&handed, "event:unshaded").supported);
    assert_eq!(reopen(&path).observe(), handed);
}

#[test]
fn limited_government_operations_refuse_transport_and_later_cards_keep_it_inspection_only() {
    // 26July executes Operation Only (free March into ec-oriente-sierra); Directorio Passes ->
    // Government has Limited Train, Limited Garrison, Limited Sweep, Limited Assault.
    for op in [
        "government:train",
        "government:garrison",
        "government:sweep",
        "government:assault",
    ] {
        let (_dir, path, mut session) = open();
        act(&mut session, "march");
        act(&mut session, "march:origin:oriente");
        act(&mut session, "march:destination:ec-oriente-sierra");
        act(&mut session, "march:group:1:0");
        act(&mut session, "march:finish");
        act(&mut session, "directorio:pass");
        act(&mut session, op);

        let view = session.observe();
        let tr = offered(&view, "transport");
        assert!(
            !tr.supported,
            "{op}: Transport must be disabled in Limited Op"
        );
        assert_eq!(tr.rule, "R 2.3.5, 4.1, 4.2.1");
        assert!(
            tr.explanation
                .contains("A Limited Operation takes no Special Activity."),
            "{op}: unexpected explanation: {}",
            tr.explanation
        );
        let bytes_before = std::fs::read(&path).unwrap();
        assert!(session.submit(Government, view.revision, &tr.id).is_err());
        assert_eq!(session.observe(), view);
        assert_eq!(std::fs::read(&path).unwrap(), bytes_before);
    }

    // Card 18 (Pact of Caracas): `government:transport` stays inspection-only (no remedy).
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
    let tr18 = offered(&view18, "government:transport");
    assert!(!tr18.supported);
    assert!(tr18.remedies.is_empty());

    // Open card-18 Assault must not offer playable or disabled card-17 `transport`.
    act(&mut card18, "government:assault");
    let assault18 = card18.observe();
    assert!(
        !assault18.choices.iter().any(|c| c.action() == "transport"),
        "card-18 Assault must not offer transport"
    );
}

#[test]
fn format_41_save_is_refused_preserving_save_and_previous_and_wrong_seat_or_stale_fails() {
    let (_dir, path, mut session) = open();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:assault");
    act(&mut session, "transport");

    // Wrong seat and stale revision during Transport change nothing.
    let before = session.observe();
    let rev = before.revision;
    let bytes_before = std::fs::read(&path).unwrap();
    assert!(
        session
            .submit(Directorio, rev, &format!("{rev}:transport:origin:havana"))
            .is_err()
    );
    assert!(
        session
            .submit(
                Government,
                rev - 1,
                &format!("{}:transport:origin:havana", rev - 1)
            )
            .is_err()
    );
    assert_eq!(session.observe(), before);
    assert_eq!(std::fs::read(&path).unwrap(), bytes_before);

    // Format 41 refusal preserves save and .previous byte-for-byte.
    let prev = previous_path(&path);
    assert!(prev.exists());
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["identity"]["format"] = serde_json::json!("41");
    let sealed = super::persistence::reseal(&record);
    std::fs::write(&path, &sealed).unwrap();
    let prev_before = std::fs::read(&prev).unwrap();

    let err = match Session::open(&path, None) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("Format 41 save must be refused"),
    };
    assert!(
        err.contains("in format 41; this build reads format 44"),
        "unexpected refusal wording: {err}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), sealed);
    assert_eq!(std::fs::read(&prev).unwrap(), prev_before);
}
