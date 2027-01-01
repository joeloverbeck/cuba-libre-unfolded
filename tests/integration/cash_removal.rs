//! #804: Ask the owner before Cash is lost (R 3.2.2, 3.2.4, 4.2.2, 4.5.2).
//! Expected results are worked by hand from the Living Rules and rulings, never taken from
//! the game's own output.
use super::{
    any_role::{count, offered},
    cash_holders::cash_faults,
    faction_seats::Sitting,
    m26_march::{board, playing},
    persistence::reseal,
    random_play::Match,
    seated,
    session::act,
};
use cuba_libre_unfolded::{
    CashHolder, CashQuestionAction, CashQuestionPhase, Faction, Kind, Observation, Space, Start,
    State, faction_seats::SeatState, save::Session,
};
use serde_json::json;

use Faction::*;
use Kind::*;
use State::*;

type Piece = (Faction, Kind, State);

pub(super) fn holding(mut start: Start, space: &str, held: &[(Piece, u8)]) -> Start {
    let space = start.spaces.iter_mut().find(|s| s.id == space).unwrap();
    space.cash.extend(
        held.iter()
            .map(|&((faction, kind, state), cash)| CashHolder {
                faction,
                kind,
                state,
                cash,
            }),
    );
    start
}

fn space<'a>(played: &'a Match, id: &str) -> &'a Space {
    played
        .now()
        .spaces
        .iter()
        .find(|s| s.id == id)
        .expect("known space")
}

pub(super) fn held_in(played: &Match, id: &str) -> Vec<(Faction, Kind, State, u8)> {
    let mut found: Vec<_> = space(played, id)
        .cash
        .iter()
        .map(|h| (h.faction, h.kind, h.state, h.cash))
        .collect();
    found.sort_by_key(|&(f, k, s, c)| (f.index(), k as u8, s as u8, c));
    found
}

pub(super) fn assert_cash_clean(view: &Observation) {
    assert_eq!(cash_faults(view), Vec::<String>::new());
}

/// R 4.2.2, 4.5.2 (#804 AC 4, AC 6): Air Strike removes a lone Cash-holding Active Guerrilla
/// (even beside a Base, which cannot hold Cash) without asking the owner, sending all of its
/// Cash directly back to Cash Available.
#[test]
fn air_strike_on_lone_cash_holder_removes_cash_without_asking_owner() {
    // Card 1: Government 1st Eligible.
    // Oriente has 1 Active 26July Guerrilla holding 2 Cash and 1 26July Base (no other
    // Guerrilla or cube). Air Strike must not ask 26July something with one answer.
    let start = board(
        &[1, 5],
        &[(
            "oriente",
            0,
            &[(M26, Guerrilla, Active, 1), (M26, Base, Ordinary, 1)],
        )],
    );
    let start = holding(start, "oriente", &[((M26, Guerrilla, Active), 2)]);
    let mut played = playing(start);

    played.play(&["government:assault", "air-strike"]);
    let strike = offered(&played, "air-strike:strike:oriente:26july:guerrilla");
    assert!(
        strike.supported,
        "Air Strike no longer refuses a holder: {}",
        strike.explanation
    );
    played.play(&["air-strike:strike:oriente:26july:guerrilla"]);

    assert_cash_clean(played.now());
    assert_eq!(played.now().owner, Government, "26July is not asked");
    assert_eq!(count(&played, "oriente", (M26, Guerrilla, Active)), 0);
    assert_eq!(held_in(&played, "oriente"), vec![]);
    assert_eq!(played.now().cash_available, 4);
}

/// R 4.2.2, 4.5.2 (#804 AC 1, AC 2, AC 4, AC 5, AC 7): Government chooses whether Air Strike
/// removes a bare Active Guerrilla or a Cash holder. Striking the holder asks its owner per
/// marker while Government waits, never offers the removed Guerrilla as a destination, lets
/// the owner save one marker by handing it to another faction's piece, and removes any let-go
/// marker to Available.
#[test]
fn air_strike_chooses_holder_asks_owner_per_marker_saves_to_other_faction_and_removes_let_go() {
    // Oriente: 2 Active 26July Guerrillas (one holding 2 Cash, one bare) and 1 Underground
    // Directorio Guerrilla.
    let start = board(
        &[1, 5],
        &[(
            "oriente",
            0,
            &[
                (M26, Guerrilla, Active, 2),
                (Directorio, Guerrilla, Underground, 1),
            ],
        )],
    );
    let start = holding(start, "oriente", &[((M26, Guerrilla, Active), 2)]);

    // Branch A: Government chooses the bare Active Guerrilla -> immediate removal, 26July keeps Cash.
    let mut bare = playing(start.clone());
    bare.play(&["government:assault", "air-strike"]);
    let bare_choice = offered(&bare, "air-strike:strike:oriente:26july:guerrilla");
    let holder_choice = offered(&bare, "air-strike:strike:oriente:26july:guerrilla:holder:1");
    assert!(bare_choice.supported && holder_choice.supported);
    assert_eq!(bare_choice.pick.as_deref(), Some("no Cash"));
    assert_eq!(holder_choice.pick.as_deref(), Some("holding 2 Cash"));
    bare.play(&["air-strike:strike:oriente:26july:guerrilla"]);
    assert_cash_clean(bare.now());
    assert_eq!(bare.now().owner, Government);
    assert_eq!(count(&bare, "oriente", (M26, Guerrilla, Active)), 1);
    assert_eq!(held_in(&bare, "oriente"), vec![(M26, Guerrilla, Active, 2)]);

    // Branch B: Government strikes the Cash-holding Active Guerrilla.
    let mut struck = playing(start);
    struck.play(&[
        "government:assault",
        "air-strike",
        "air-strike:strike:oriente:26july:guerrilla:holder:1",
    ]);
    // Before the piece is removed, 26July is asked and Government waits.
    assert_eq!(struck.now().owner, M26);
    assert_eq!(count(&struck, "oriente", (M26, Guerrilla, Active)), 2);
    // Government cannot act while 26July decides.
    let rev = struck.now().revision;
    assert!(
        struck
            .now
            .submit(Government, rev, &format!("{rev}:end-assault"))
            .is_err()
    );
    assert!(
        struck
            .now
            .submit(Government, rev, &format!("{rev}:air-strike:cash:remove"))
            .is_err()
    );
    // Surviving destinations: the OTHER (bare) Active 26July Guerrilla and Directorio's
    // Underground Guerrilla; NOT the removed holder (holder 1) itself.
    let cash_actions: Vec<&str> = struck
        .now()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("air-strike:cash:"))
        .map(|c| c.action())
        .collect();
    assert_eq!(
        cash_actions,
        vec![
            "air-strike:cash:transfer:26july:active",
            "air-strike:cash:transfer:directorio:underground",
            "air-strike:cash:remove",
        ]
    );
    // Marker 1 of 2: 26July saves it by handing it to Directorio's Underground Guerrilla (AC 7).
    struck.play(&["air-strike:cash:transfer:directorio:underground"]);
    assert_eq!(struck.now().owner, M26, "26July is asked for marker 2 of 2");
    // Marker 2 of 2: 26July lets it go -> removed to Available (AC 4).
    struck.play(&["air-strike:cash:remove"]);

    assert_cash_clean(struck.now());
    assert_eq!(
        struck.now().owner,
        Government,
        "Assault resumes for Government"
    );
    assert_eq!(count(&struck, "oriente", (M26, Guerrilla, Active)), 1);
    assert_eq!(
        held_in(&struck, "oriente"),
        vec![(Directorio, Guerrilla, Underground, 1)]
    );
    assert_eq!(struck.now().cash_available, 3);
}

/// R 3.2.4, 4.5.2 (#804 AC 1, AC 3, AC 5, AC 6, AC 7): In Assault, Government chooses whether
/// to remove a bare Active Guerrilla or a Cash holder; before the holder is removed its owner
/// can save the Cash to another faction's piece, or let it go so Government Seizes it onto a
/// chosen cube (Troops or Police) — and with only one distinct cube in the space, Seizure places
/// it without asking Government a one-answer question.
#[test]
fn assault_chooses_holder_lets_owner_save_or_government_seize_on_chosen_cube() {
    // Oriente (Forest): 1 Troop + 1 Police (capacity = 1 in Forest, Police still eligible for
    // Seizure as "a cube in the space", R 3.2.4), 2 Active 26July Guerrillas (one holding 1
    // Cash, one bare), and 1 Underground Directorio Guerrilla.
    let start = board(
        &[1, 5],
        &[(
            "oriente",
            0,
            &[
                (Government, Troops, Ordinary, 1),
                (Government, Police, Ordinary, 1),
                (M26, Guerrilla, Active, 2),
                (Directorio, Guerrilla, Underground, 1),
            ],
        )],
    );
    let start = holding(start, "oriente", &[((M26, Guerrilla, Active), 1)]);

    // Branch A (AC 5): Government targets bare Active Guerrilla -> commits without asking 26July.
    let mut bare = playing(start.clone());
    bare.play(&["government:assault"]);
    let bare_choice = offered(&bare, "assault:oriente:26july");
    let holder_choice = offered(&bare, "assault:oriente:26july:holders:m26:1");
    assert!(bare_choice.supported && holder_choice.supported);
    assert_eq!(bare_choice.pick.as_deref(), Some("no Cash"));
    assert_eq!(holder_choice.pick.as_deref(), Some("holding 1 Cash"));
    bare.play(&["assault:oriente:26july"]);
    assert_cash_clean(bare.now());
    assert_eq!(bare.now().owner, Government);
    assert_eq!(count(&bare, "oriente", (M26, Guerrilla, Active)), 1);
    assert_eq!(held_in(&bare, "oriente"), vec![(M26, Guerrilla, Active, 1)]);

    // Branch B (AC 1, AC 7): Government targets holder; 26July saves Cash to Directorio.
    let mut saved = playing(start.clone());
    let gov_before = saved.now().resources[Government.index()];
    saved.play(&["government:assault", "assault:oriente:26july:holders:m26:1"]);
    // Government paid immediately and waits while 26July answers before piece leaves.
    assert_eq!(saved.now().owner, M26);
    assert_eq!(saved.now().resources[Government.index()], gov_before - 2);
    assert_eq!(count(&saved, "oriente", (M26, Guerrilla, Active)), 2);
    saved.play(&["assault:cash:transfer:directorio:underground"]);
    assert_cash_clean(saved.now());
    assert_eq!(saved.now().owner, Government);
    assert_eq!(count(&saved, "oriente", (M26, Guerrilla, Active)), 1);
    assert_eq!(
        held_in(&saved, "oriente"),
        vec![(Directorio, Guerrilla, Underground, 1)]
    );

    // Branch C (AC 3): 26July lets Cash go -> Government chooses Troops vs Police for Seizure.
    let mut seized = playing(start);
    seized.play(&[
        "government:assault",
        "assault:oriente:26july:holders:m26:1",
        "assault:cash:remove",
    ]);
    assert_eq!(seized.now().owner, Government);
    assert_eq!(count(&seized, "oriente", (M26, Guerrilla, Active)), 2);
    let seize_actions: Vec<&str> = seized
        .now()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("assault:seize:"))
        .map(|c| c.action())
        .collect();
    assert_eq!(
        seize_actions,
        vec![
            "assault:seize:government:troops",
            "assault:seize:government:police",
        ]
    );
    seized.play(&["assault:seize:government:police"]);
    assert_cash_clean(seized.now());
    assert_eq!(seized.now().owner, Government);
    assert_eq!(count(&seized, "oriente", (M26, Guerrilla, Active)), 1);
    assert_eq!(
        held_in(&seized, "oriente"),
        vec![(Government, Police, Ordinary, 1)]
    );

    // Branch D (AC 6 for Seizure): With only bare Troops in Oriente (no Police), letting Cash go
    // auto-places Seizure onto Troops without asking Government a one-answer question.
    let single_cube = board(
        &[1, 5],
        &[(
            "oriente",
            0,
            &[
                (Government, Troops, Ordinary, 1),
                (M26, Guerrilla, Active, 1),
                (Directorio, Guerrilla, Underground, 1),
            ],
        )],
    );
    let single_cube = holding(single_cube, "oriente", &[((M26, Guerrilla, Active), 1)]);
    let mut auto_seized = playing(single_cube);
    auto_seized.play(&[
        "government:assault",
        "assault:oriente:26july",
        "assault:cash:remove",
    ]);
    assert_cash_clean(auto_seized.now());
    assert_eq!(auto_seized.now().owner, Government);
    assert!(auto_seized.now().cash_question.is_none());
    assert_eq!(count(&auto_seized, "oriente", (M26, Guerrilla, Active)), 0);
    assert_eq!(
        held_in(&auto_seized, "oriente"),
        vec![(Government, Troops, Ordinary, 1)]
    );
}

/// R 3.2.4, 4.5.2 (#804 AC 1, AC 2, AC 3, AC 7): Multi-faction, multi-marker Assault removing
/// Cash holders of two factions alongside a Base excludes every removed piece from both owners'
/// destination lists, asks per marker in canonical order, offers stacking vs splitting on the
/// second Seizure marker, commits the Base atomically at the end, and records pre-payment
/// balance + Cash dispositions in Action reports.
#[test]
fn assault_multi_faction_multi_marker_excludes_removed_pieces_and_seizes_in_order() {
    // Havana (City): 3 Troops + 1 Police = capacity 4.
    // Targets: 26July (1 Active holding 2 Cash + 1 Base) and Directorio (1 Active holding 1 Cash),
    // plus Syndicate Underground surviving to receive Cash.
    let start = board(
        &[1, 5],
        &[(
            "havana",
            0,
            &[
                (Government, Troops, Ordinary, 3),
                (Government, Police, Ordinary, 1),
                (M26, Guerrilla, Active, 1),
                (M26, Base, Ordinary, 1),
                (Directorio, Guerrilla, Active, 1),
                (Syndicate, Guerrilla, Underground, 1),
            ],
        )],
    );
    let start = holding(
        start,
        "havana",
        &[
            ((M26, Guerrilla, Active), 2),
            ((Directorio, Guerrilla, Active), 1),
        ],
    );
    let mut played = playing(start);
    let gov_before = played.now().resources[Government.index()];

    played.play(&["government:assault", "assault:havana:26july+directorio"]);
    // Neither removed Active Guerrilla nor 26July's Base has left yet; 26July answers marker 1 of 2.
    assert_eq!(played.now().owner, M26);
    assert_eq!(count(&played, "havana", (M26, Base, Ordinary)), 1);
    let m26_actions: Vec<&str> = played
        .now()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("assault:cash:"))
        .map(|c| c.action())
        .collect();
    // AC 2: neither 26July Active nor Directorio Active is offered.
    assert_eq!(
        m26_actions,
        vec![
            "assault:cash:transfer:government:troops",
            "assault:cash:transfer:government:police",
            "assault:cash:transfer:syndicate:underground",
            "assault:cash:remove",
        ]
    );
    // 26July transfers marker 1 to Syndicate Underground, lets marker 2 go.
    played.play(&[
        "assault:cash:transfer:syndicate:underground",
        "assault:cash:remove",
    ]);
    // Now Directorio is asked for its 1 marker (sees Syndicate Underground now holding 1 Cash).
    assert_eq!(played.now().owner, Directorio);
    let dr_actions: Vec<&str> = played
        .now()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("assault:cash:"))
        .map(|c| c.action())
        .collect();
    assert!(
        dr_actions.contains(&"assault:cash:transfer:syndicate:underground:1"),
        "{dr_actions:?}"
    );
    assert!(
        !dr_actions
            .iter()
            .any(|a| a.contains("26july:active") || a.contains("directorio:active")),
        "{dr_actions:?}"
    );
    // Directorio lets its marker go -> Government Seizes 2 markers.
    played.play(&["assault:cash:remove"]);
    assert_eq!(played.now().owner, Government);
    played.play(&["assault:seize:government:troops"]);
    // Marker 2 of 2: Government can stack onto the Troop already holding 1 Cash, put on a bare
    // Troop, or put on Police!
    let seize2: Vec<&str> = played
        .now()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("assault:seize:"))
        .map(|c| c.action())
        .collect();
    assert_eq!(
        seize2,
        vec![
            "assault:seize:government:troops",
            "assault:seize:government:troops:1",
            "assault:seize:government:police",
        ]
    );
    // Stack the 2nd seized marker onto the same Troop.
    played.play(&["assault:seize:government:troops:1"]);

    assert_cash_clean(played.now());
    assert!(played.now().cash_question.is_none());
    assert_eq!(played.now().owner, Government);
    assert_eq!(count(&played, "havana", (M26, Guerrilla, Active)), 0);
    assert_eq!(count(&played, "havana", (M26, Base, Ordinary)), 0);
    assert_eq!(count(&played, "havana", (Directorio, Guerrilla, Active)), 0);
    assert_eq!(
        held_in(&played, "havana"),
        vec![
            (Government, Troops, Ordinary, 2),
            (Syndicate, Guerrilla, Underground, 1),
        ]
    );

    // Finish Assault and verify Action report has exact pre-payment balance + Cash sentences.
    played.play(&["end-assault"]);
    let reports = played.reports.all();
    let gov_report = reports
        .iter()
        .find(|r| r.faction == Government)
        .expect("Government report");
    let words = format!("{gov_report:?}");
    assert!(
        words.contains(&format!("{gov_before} → {}", gov_before - 2)),
        "expected pre-payment balance in report: {words}"
    );
    assert!(words.contains("Seizure"), "{words}");
    assert!(words.contains("Syndicate"), "{words}");
}

/// R 3.2.2, 3.2.4, 4.5.2 (#804 AC 1, AC 3, AC 5, AC 7): Garrison's free Assault in an Economic
/// Center chooses bare vs Cash-holding Active Guerrillas, asks the owner before removal, lets
/// the owner save Cash to another faction's piece or let Government Seize it onto a chosen cube,
/// and pauses voluntary Cash transfers in that space while keeping other spaces open.
#[test]
fn garrison_free_assault_asks_owner_seizes_and_pauses_voluntary_transfer_only_in_that_space() {
    let ec = "ec-oriente-sierra";
    // EC has 1 Troop + 1 Police (capacity 2) and 3 Active 26July Guerrillas (1 holding 1 Cash,
    // 2 bare) so capacity 2 tests AC 5 split picking, plus 1 Underground Directorio Guerrilla in
    // the EC, plus 26July Cash in Oriente (another space) to verify non-paused voluntary transfer.
    let start = board(
        &[1, 5],
        &[
            (
                ec,
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (Government, Police, Ordinary, 1),
                    (M26, Guerrilla, Active, 3),
                    (Directorio, Guerrilla, Underground, 1),
                ],
            ),
            (
                "oriente",
                0,
                &[
                    (M26, Guerrilla, Underground, 1),
                    (M26, Guerrilla, Active, 1),
                ],
            ),
        ],
    );
    let start = holding(start, ec, &[((M26, Guerrilla, Active), 1)]);
    let start = holding(start, "oriente", &[((M26, Guerrilla, Underground), 1)]);

    let mut played = playing(start);
    // Garrison commits 0 moves, declines Activation in the EC so Directorio stays Underground,
    // and enters OptionalAssault.
    played.play(&[
        "government:garrison",
        "garrison:commit-moves",
        &format!("garrison:activate:{ec}:none"),
    ]);
    // AC 5: Government chooses 2 bare vs 1 bare + 1 holder.
    let bare = offered(&played, &format!("garrison:assault:{ec}:m26=2"));
    let holder = offered(
        &played,
        &format!("garrison:assault:{ec}:m26=2:holders:m26:1"),
    );
    assert!(bare.supported && holder.supported);
    assert_eq!(bare.pick.as_deref(), Some("no Cash"));
    assert_eq!(holder.pick.as_deref(), Some("holding 1 Cash, 1 no Cash"));

    // Branch A: target the holder, test voluntary transfer pause in `ec` vs open in `oriente`,
    // then let Cash go and Seize onto Police!
    let mut seized = played.clone();
    seized.play(&[&format!("garrison:assault:{ec}:m26=2:holders:m26:1")]);
    assert_eq!(seized.now().owner, M26);
    assert_eq!(count(&seized, ec, (M26, Guerrilla, Active)), 3);
    // Voluntary cash-transfer in `ec` is NOT offered while the question is open, while Oriente IS.
    assert!(
        !seized
            .now()
            .choices
            .iter()
            .any(|c| c.action().starts_with(&format!("cash-transfer:{ec}:")))
    );
    assert!(
        seized
            .now()
            .choices
            .iter()
            .any(|c| c.supported && c.action().starts_with("cash-transfer:oriente:"))
    );
    // Voluntary cash-transfer in Oriente succeeds cleanly during the open question!
    let oriente_xfer = seized
        .now()
        .choices
        .iter()
        .find(|c| c.supported && c.action().starts_with("cash-transfer:oriente:"))
        .unwrap()
        .action()
        .to_owned();
    seized.play(&[&oriente_xfer]);
    assert_eq!(
        seized.now().owner,
        M26,
        "still answering the EC Cash question"
    );
    // 26July lets Cash go -> Government chooses Troops vs Police for Seizure.
    seized.play(&["garrison:assault:cash:remove"]);
    assert_eq!(seized.now().owner, Government);
    seized.play(&["garrison:assault:seize:government:police"]);
    assert_cash_clean(seized.now());
    assert!(seized.now().cash_question.is_none());
    assert_eq!(count(&seized, ec, (M26, Guerrilla, Active)), 1);
    assert_eq!(
        held_in(&seized, ec),
        vec![(Government, Police, Ordinary, 1)]
    );

    // Branch B (AC 7): 26July saves Cash by handing it to Directorio's Underground Guerrilla.
    let mut saved = played;
    saved.play(&[
        &format!("garrison:assault:{ec}:m26=2:holders:m26:1"),
        "garrison:assault:cash:transfer:directorio:underground",
    ]);
    assert_cash_clean(saved.now());
    assert!(saved.now().cash_question.is_none());
    assert_eq!(saved.now().owner, Government);
    assert_eq!(count(&saved, ec, (M26, Guerrilla, Active)), 1);
    assert_eq!(
        held_in(&saved, ec),
        vec![(Directorio, Guerrilla, Underground, 1)]
    );
}

/// #804 AC 8: A save reopens by exact replay while the owner is being asked (including mid-stack
/// on a multi-marker holder) and while Government is choosing Seizure, for Assault, Garrison's
/// free Assault, and Air Strike.
#[test]
fn save_reopens_while_owner_or_government_seizure_is_being_asked() {
    // 1. Assault: multi-marker owner question -> reopen mid-stack -> reopen at Seizure -> finish.
    let assault_start = holding(
        board(
            &[1, 5],
            &[(
                "oriente",
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (Government, Police, Ordinary, 1),
                    (M26, Guerrilla, Active, 1),
                    (Directorio, Guerrilla, Underground, 1),
                ],
            )],
        ),
        "oriente",
        &[((M26, Guerrilla, Active), 2)],
    );
    let dir = tempfile::tempdir().unwrap();
    let assault_path = dir.path().join("assault.json");
    let mut session = Session::create_from(&assault_path, assault_start).unwrap();
    act(&mut session, "government:assault");
    act(&mut session, "assault:oriente:26july");
    act(&mut session, "assault:cash:transfer:directorio:underground");
    let mid_owner = session.observe();
    let q = mid_owner
        .cash_question
        .as_ref()
        .expect("open Cash question");
    assert_eq!(q.action, CashQuestionAction::Assault);
    assert_eq!(q.phase, CashQuestionPhase::Owner);
    assert_eq!((q.marker, q.total), (2, 2));
    drop(session);

    let mut session = Session::open(&assault_path, None).unwrap();
    assert_eq!(session.observe(), mid_owner);
    act(&mut session, "assault:cash:remove");
    let mid_seize = session.observe();
    let q = mid_seize
        .cash_question
        .as_ref()
        .expect("open Seizure question");
    assert_eq!(q.phase, CashQuestionPhase::Seize);
    assert_eq!((q.marker, q.total), (1, 1));
    drop(session);

    let mut session = Session::open(&assault_path, None).unwrap();
    assert_eq!(session.observe(), mid_seize);
    act(&mut session, "assault:seize:government:police");
    assert!(session.observe().cash_question.is_none());
    assert_cash_clean(&session.observe());
    drop(session);
    assert_eq!(
        Session::open(&assault_path, None).unwrap().observe().owner,
        Government
    );

    // 2. Garrison's free Assault: reopen during owner question -> finish cleanly.
    let ec = "ec-oriente-sierra";
    let garrison_start = holding(
        board(
            &[1, 5],
            &[(
                ec,
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (Government, Police, Ordinary, 1),
                    (M26, Guerrilla, Active, 1),
                ],
            )],
        ),
        ec,
        &[((M26, Guerrilla, Active), 1)],
    );
    let garrison_path = dir.path().join("garrison.json");
    let mut session = Session::create_from(&garrison_path, garrison_start).unwrap();
    for action in [
        "government:garrison",
        "garrison:commit-moves",
        &format!("garrison:assault:{ec}:m26=1"),
    ] {
        act(&mut session, action);
    }
    let mid_garrison = session.observe();
    assert_eq!(
        mid_garrison.cash_question.as_ref().unwrap().action,
        CashQuestionAction::GarrisonAssault
    );
    drop(session);

    let mut session = Session::open(&garrison_path, None).unwrap();
    assert_eq!(session.observe(), mid_garrison);
    act(&mut session, "garrison:assault:cash:remove");
    act(&mut session, "garrison:assault:seize:government:police");
    assert!(session.observe().cash_question.is_none());
    assert_cash_clean(&session.observe());

    // 3. Air Strike: reopen during owner question -> finish cleanly.
    let air_start = holding(
        board(
            &[1, 5],
            &[(
                "oriente",
                0,
                &[
                    (M26, Guerrilla, Active, 1),
                    (Directorio, Guerrilla, Underground, 1),
                ],
            )],
        ),
        "oriente",
        &[((M26, Guerrilla, Active), 1)],
    );
    let air_path = dir.path().join("air-strike.json");
    let mut session = Session::create_from(&air_path, air_start).unwrap();
    for action in [
        "government:assault",
        "air-strike",
        "air-strike:strike:oriente:26july:guerrilla",
    ] {
        act(&mut session, action);
    }
    let mid_air = session.observe();
    assert_eq!(
        mid_air.cash_question.as_ref().unwrap().action,
        CashQuestionAction::AirStrike
    );
    drop(session);

    let mut session = Session::open(&air_path, None).unwrap();
    assert_eq!(session.observe(), mid_air);
    act(&mut session, "air-strike:cash:remove");
    assert!(session.observe().cash_question.is_none());
    assert_eq!(session.observe().cash_available, 4);
    assert_cash_clean(&session.observe());
}

/// #804 AC 1, AC 8: An acting faction's agent seat waits while the Cash owner's agent seat
/// answers, and a disconnected Cash owner seat can reconnect and answer the open question.
#[test]
fn acting_agent_waits_and_disconnected_owner_seat_comes_back_to_cash_question() {
    let start = holding(
        board(
            &[1, 5],
            &[(
                "oriente",
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (Government, Police, Ordinary, 1),
                    (M26, Guerrilla, Active, 1),
                    (Directorio, Guerrilla, Underground, 1),
                ],
            )],
        ),
        "oriente",
        &[((M26, Guerrilla, Active), 1)],
    );
    let mut s = Sitting::starting(start);
    let gov = s.seat(Government);
    let m26 = s.seat(M26);
    // 26July's seat disconnects before Government triggers the Cash question.
    let old_wait = s.wait(&m26);
    s.hang_up(old_wait);
    s.ask(json!({"op": "leave", "player": m26}));
    assert_eq!(s.state(M26), SeatState::Gone);

    // Government starts Assault and selects Oriente, then waits for its next decision.
    s.applied(&gov, "government:assault");
    let gov_waiting = s.choose_and_wait(&gov, "assault:oriente:26july");
    assert!(
        s.answer(gov_waiting).is_none(),
        "Government must wait while 26July answers the Cash question"
    );
    // Government's seat sees that 26July is deciding Cash before removal.
    let gov_view = s.observe(&gov);
    assert_eq!(gov_view["decision"]["yours"], false);
    assert_eq!(gov_view["state"]["cash_question"]["phase"], "owner");

    // 26July reconnects to its open seat and immediately comes back to the open question!
    let rejoined = s.ask(json!({"op": "sit", "key": seated::key(M26)}));
    assert_eq!(rejoined["status"], "joined", "{rejoined}");
    let m26_back = rejoined["player"].as_str().unwrap().to_owned();
    let m26_view = s.observe(&m26_back);
    assert_eq!(m26_view["decision"]["yours"], true);
    assert_eq!(m26_view["state"]["cash_question"]["action"], "assault");
    assert_eq!(m26_view["state"]["cash_question"]["phase"], "owner");
    let m26_actions: Vec<&str> = m26_view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["supported"] == true)
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert!(
        m26_actions.contains(&"assault:cash:transfer:directorio:underground"),
        "{m26_actions:?}"
    );
    assert!(
        m26_actions.contains(&"assault:cash:remove"),
        "{m26_actions:?}"
    );

    // 26July lets Cash go -> Government wakes up with the Seizure question!
    s.applied(&m26_back, "assault:cash:remove");
    let woken = s
        .answer(gov_waiting)
        .expect("Government wakes up for Seizure");
    assert_eq!(woken["status"], "decision");
    assert_eq!(woken["view"]["decision"]["yours"], true);
    assert_eq!(woken["view"]["state"]["cash_question"]["phase"], "seize");

    // Government seizes onto Police and completes the Assault space cleanly.
    s.applied(&gov, "assault:seize:government:police");
    let final_view = s.observe(&gov);
    assert!(final_view["state"]["cash_question"].is_null());
    assert_cash_clean(&s.room.session.observe());
}

/// Regression for #804 Spec Review (c)(1): An early Air Strike whose Cash owner transfers Cash
/// onto a Government cube inside an unpaid Garrison or Sweep clears that origin's uncommitted
/// cube-move plan cleanly instead of panicking in `pick::unassigned_cash` or leaving a broken
/// move plan behind.
#[test]
fn early_air_strike_cash_transfer_to_govt_cube_clears_unpaid_garrison_and_sweep_plans() {
    // 1. Unpaid Garrison: planned move from Oriente carries a Troop holding 1 Cash (with a
    // second Troop still unassigned in Oriente). Early Air Strike hits 26July's Cash-holding
    // Active Guerrilla in Oriente and 26July transfers its 1 Cash onto Government's 1-Cash
    // Troop (now 2 Cash). Oriente's stale plan must clear without panicking.
    let garrison_start = holding(
        board(
            &[1, 5],
            &[(
                "oriente",
                0,
                &[
                    (Government, Troops, Ordinary, 2),
                    (M26, Guerrilla, Active, 1),
                ],
            )],
        ),
        "oriente",
        &[
            ((Government, Troops, Ordinary), 1),
            ((M26, Guerrilla, Active), 1),
        ],
    );
    let mut g = playing(garrison_start);
    g.play(&[
        "government:garrison",
        "garrison:origin:oriente",
        "garrison:destination:ec-oriente-sierra",
        "garrison:quantity:troops:cash:1:add",
        "garrison:plan-move",
        "air-strike",
        "air-strike:strike:oriente:26july:guerrilla",
        "air-strike:cash:transfer:government:troops:1",
    ]);
    assert_cash_clean(g.now());
    assert_eq!(g.now().owner, Government);
    assert!(
        g.now().garrison.as_ref().unwrap().moves.is_empty(),
        "stale origin plan in Oriente must be cleared"
    );
    // Government can re-plan with the 2-Cash Troop and commit cleanly.
    g.play(&[
        "garrison:origin:oriente",
        "garrison:destination:ec-oriente-sierra",
        "garrison:quantity:troops:cash:2:add",
        "garrison:plan-move",
        "garrison:commit-moves",
        "garrison:finish",
    ]);
    assert_eq!(
        held_in(&g, "ec-oriente-sierra"),
        vec![(Government, Troops, Ordinary, 2)]
    );

    // 2. Unpaid Sweep: planned move from Oriente takes the sole bare Troop out of Oriente into
    // adjacent Sierra Maestra. Early Air Strike's owner transfers Cash onto that bare Troop;
    // Oriente's stale plan clears (keeping Sierra Maestra selected) and Government re-plans with
    // the 1-Cash Troop and commits.
    let sweep_start = holding(
        board(
            &[1, 5],
            &[(
                "oriente",
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (M26, Guerrilla, Active, 1),
                ],
            )],
        ),
        "oriente",
        &[((M26, Guerrilla, Active), 1)],
    );
    let mut sw = playing(sweep_start);
    sw.play(&[
        "government:sweep",
        "sweep:dest:add:sierra-maestra",
        "sweep:move:sierra-maestra",
        "sweep:origin:oriente",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "air-strike",
        "air-strike:strike:oriente:26july:guerrilla",
        "air-strike:cash:transfer:government:troops",
    ]);
    assert_cash_clean(sw.now());
    assert!(sw.now().sweep.as_ref().unwrap().moves.is_empty());
    assert_eq!(
        sw.now().sweep.as_ref().unwrap().destinations,
        vec!["sierra-maestra"]
    );
    sw.play(&[
        "sweep:move:sierra-maestra",
        "sweep:origin:oriente",
        "sweep:quantity:troops:cash:1:add",
        "sweep:plan-move",
        "sweep:commit",
        "sweep:activate:sierra-maestra:none",
        "sweep:finish",
    ]);
    assert_eq!(
        held_in(&sw, "sierra-maestra"),
        vec![(Government, Troops, Ordinary, 1)]
    );
}

/// #804 AC 5, AC 6 & UI space-tag check:
/// - With 3 distinct Active Guerrillas (bare, 1 Cash, 2 Cash), Government gets all 3 picks in
///   both Assault and Air Strike, and Assault's space tag still reads `"Can remove 1 Guerrilla"`
///   (not `"Can remove up to 1 Guerrilla"`).
/// - With only 1 Government cube surviving in an Assault space (even against a 2-Cash holder),
///   AC 6 auto-seizes all markers without asking a one-outcome question; with 2 bare Troops and
///   2 markers, the owner IS asked because stacking vs splitting differs.
#[test]
fn distinct_cash_amounts_space_tag_and_single_cube_auto_seizure() {
    let three_way = holding(
        board(
            &[1, 5],
            &[(
                "oriente",
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (M26, Guerrilla, Active, 3),
                ],
            )],
        ),
        "oriente",
        &[((M26, Guerrilla, Active), 2), ((M26, Guerrilla, Active), 1)],
    );

    // Assault offers bare, holder 1 (2 Cash) and holder 2 (1 Cash), and tag omits "up to ".
    let mut assault = playing(three_way.clone());
    assault.play(&["government:assault"]);
    let picks: Vec<(&str, Option<&str>)> = assault
        .now()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("assault:oriente:26july"))
        .map(|c| (c.action(), c.pick.as_deref()))
        .collect();
    assert_eq!(
        picks,
        vec![
            ("assault:oriente:26july", Some("no Cash")),
            (
                "assault:oriente:26july:holders:m26:1",
                Some("holding 2 Cash")
            ),
            (
                "assault:oriente:26july:holders:m26:2",
                Some("holding 1 Cash")
            ),
        ]
    );
    let reason = assault
        .now()
        .space_reasons
        .iter()
        .find(|r| r.space == "oriente")
        .unwrap()
        .reason
        .as_str();
    assert_eq!(reason, "Can remove 1 Guerrilla");

    // Air Strike also offers bare, holder 1 (2 Cash) and holder 2 (1 Cash).
    assault.play(&["air-strike"]);
    let air_picks: Vec<(&str, Option<&str>)> = assault
        .now()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("air-strike:strike:oriente:26july:"))
        .map(|c| (c.action(), c.pick.as_deref()))
        .collect();
    assert_eq!(
        air_picks,
        vec![
            (
                "air-strike:strike:oriente:26july:guerrilla",
                Some("no Cash")
            ),
            (
                "air-strike:strike:oriente:26july:guerrilla:holder:1",
                Some("holding 2 Cash")
            ),
            (
                "air-strike:strike:oriente:26july:guerrilla:holder:2",
                Some("holding 1 Cash")
            ),
        ]
    );

    // AC 6 single-cube Assault: 1 Troop vs 1 Active 26July holding 2 Cash (no other piece).
    // Every path puts both markers on that 1 Troop -> auto-seizes immediately without asking.
    let one_cube = holding(
        board(
            &[1, 5],
            &[(
                "oriente",
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (M26, Guerrilla, Active, 1),
                ],
            )],
        ),
        "oriente",
        &[((M26, Guerrilla, Active), 2)],
    );
    let mut auto = playing(one_cube);
    auto.play(&["government:assault", "assault:oriente:26july"]);
    assert!(auto.now().cash_question.is_none());
    assert_eq!(auto.now().owner, Government);
    assert_eq!(count(&auto, "oriente", (M26, Guerrilla, Active)), 0);
    assert_eq!(
        held_in(&auto, "oriente"),
        vec![(Government, Troops, Ordinary, 2)]
    );
    assert_cash_clean(auto.now());

    // AC 6 contrast: 2 bare Troops vs 1 Active 26July holding 2 Cash -> 26July IS asked
    // because stacking [2] vs splitting [1, 1] across the 2 Troops is a real choice.
    let two_cubes = holding(
        board(
            &[1, 5],
            &[(
                "oriente",
                0,
                &[
                    (Government, Troops, Ordinary, 2),
                    (M26, Guerrilla, Active, 1),
                ],
            )],
        ),
        "oriente",
        &[((M26, Guerrilla, Active), 2)],
    );
    let mut asked = playing(two_cubes);
    asked.play(&["government:assault", "assault:oriente:26july"]);
    assert_eq!(asked.now().owner, M26);
    assert!(asked.now().cash_question.is_some());
}

/// #804 AC 3 + Format 66 refusal: Limited Garrison's free Assault in its destination Economic
/// Center asks the Cash owner and supports Seizure, and a Format-65 save is refused leaving both
/// the save and `.previous` byte-for-byte intact.
#[test]
fn limited_garrison_free_assault_seizes_and_format_65_save_is_refused_intact() {
    // Card 17: 26July, Directorio, Government, Syndicate.
    // 26July takes Rally (1st Eligible Operation Only) -> Directorio Passes -> Government is
    // 2nd Eligible with Limited Operation (Limited Garrison!).
    let ec = "ec-oriente-sierra";
    let start = holding(
        board(
            &[17, 5],
            &[
                (
                    "havana",
                    0,
                    &[
                        (Government, Troops, Ordinary, 1),
                        (Government, Police, Ordinary, 1),
                    ],
                ),
                ("sierra-maestra", 0, &[(M26, Base, Ordinary, 1)]),
                (ec, 0, &[(M26, Guerrilla, Active, 1)]),
            ],
        ),
        ec,
        &[((M26, Guerrilla, Active), 1)],
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("limited-garrison.json");
    let mut session = Session::create_from(&path, start).unwrap();
    for action in [
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
        "paid-rally:decline-launder",
        "directorio:pass",
        "government:garrison",
        "garrison:origin:havana",
        &format!("garrison:destination:{ec}"),
        "garrison:quantity:troops:add",
        "garrison:quantity:police:add",
        "garrison:plan-move",
        "garrison:commit-moves",
        &format!("garrison:assault:{ec}:m26=1"),
    ] {
        act(&mut session, action);
    }
    assert_eq!(session.observe().owner, M26);
    assert_eq!(
        session.observe().cash_question.as_ref().unwrap().action,
        CashQuestionAction::GarrisonAssault
    );
    act(&mut session, "garrison:assault:cash:remove");
    assert_eq!(session.observe().owner, Government);
    act(&mut session, "garrison:assault:seize:government:police");
    let after = session.observe();
    assert!(after.cash_question.is_none());
    assert_cash_clean(&after);
    let ec_space = after.spaces.iter().find(|s| s.id == ec).unwrap();
    assert_eq!(
        ec_space.cash,
        vec![CashHolder {
            faction: Government,
            kind: Police,
            state: Ordinary,
            cash: 1,
        }]
    );
    drop(session);

    // Format-65 save refusal preserves both save and `.previous` byte-for-byte intact.
    let previous = unfolded_record_replacement::previous_path(&path);
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["identity"]["format"] = serde_json::json!("65");
    std::fs::write(&path, reseal(&record)).unwrap();
    let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
    let before = files();
    let error = Session::open(&path, None).err().unwrap().to_string();
    assert!(
        error.contains("in format 65; this build reads format 67"),
        "{error}"
    );
    assert_eq!(files(), before);
}
