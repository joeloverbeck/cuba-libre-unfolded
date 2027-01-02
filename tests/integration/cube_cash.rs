//! #803: Carry Cash with Garrison, Sweep, Transport and Muscle (R 3.2.2, 3.2.3, 4.2.1, 4.5.3, 4.5.2).
//! Expected results are worked by hand from the Living Rules, never taken from the game's own output.
use super::{
    any_role::{count, offered},
    cash_holders::cash_faults,
    m26_march::{board, playing},
    persistence::reseal,
    random_play::Match,
    session::act,
};
use cuba_libre_unfolded::{
    CashHolder, Faction, Kind, Observation, Space, Start, State, Token, reports::Reports,
    save::Session,
};

use Faction::*;
use Kind::*;
use State::*;

type Piece = (Faction, Kind, State);

const TROOPS: Piece = (Government, Troops, Ordinary);
const POLICE: Piece = (Government, Police, Ordinary);

fn holding(mut start: Start, space: &str, held: &[(Piece, u8)]) -> Start {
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

fn held_in(played: &Match, id: &str) -> Vec<(Faction, Kind, State, u8)> {
    let mut found: Vec<_> = space(played, id)
        .cash
        .iter()
        .map(|h| (h.faction, h.kind, h.state, h.cash))
        .collect();
    found.sort_by_key(|&(f, k, s, c)| (f.index(), k as u8, s as u8, c));
    found
}

fn assert_cash_clean(view: &Observation) {
    assert_eq!(cash_faults(view), Vec::<String>::new());
}

/// R 3.2.2 & R 4.5.2: Garrison moves Cash-holding Troops and Police to Cities and Economic Centers
/// with their Cash, lets Government choose separately between bare cubes and distinct Cash stacks,
/// keeps arriving cubes' Cash stacks separate from several origins, and names carried Cash in the
/// preview, DONE result, PieceLines and Action report.
#[test]
fn garrison_moves_cash_holding_troops_and_police_separately_and_converges_distinct_stacks() {
    // Card 1 (Armored Cars) has Government 1st Eligible.
    // Havana: 2 bare Troops + 1 Troop holding 2 Cash + 1 bare Police + 1 Police holding 1 Cash.
    // EC Pinar–La Habana (valid Garrison origin): 1 Troop holding 1 Cash.
    let start = board(
        &[1, 5],
        &[
            (
                "havana",
                2,
                &[
                    (Government, Troops, Ordinary, 3),
                    (Government, Police, Ordinary, 2),
                ],
            ),
            (
                "ec-pinar-la-habana",
                0,
                &[(Government, Troops, Ordinary, 1)],
            ),
            ("santiago", 1, &[]),
            ("ec-oriente-sierra", 0, &[]),
        ],
    );
    let start = holding(start, "havana", &[(TROOPS, 2), (POLICE, 1)]);
    let start = holding(start, "ec-pinar-la-habana", &[(TROOPS, 1)]);
    let mut played = playing(start);
    let mut reports = Reports::new(played.now());

    played.play(&["government:garrison"]);
    reports.record_decision(played.now(), "government:garrison");
    let origin_havana = offered(&played, "garrison:origin:havana");
    assert!(origin_havana.supported);
    assert!(
        origin_havana.explanation.contains("2 Cash")
            && origin_havana.explanation.contains("1 Cash"),
        "origin explanation should name Cash holders: {}",
        origin_havana.explanation
    );

    // Move 1 bare Troop + 1 Troop holding 2 Cash + 1 Police holding 1 Cash from Havana -> Oriente–Sierra EC.
    played.play(&[
        "garrison:origin:havana",
        "garrison:destination:ec-oriente-sierra",
    ]);
    // Verify Government sees distinct bare and Cash-holding choices on the destination popover.
    let bare_t = offered(&played, "garrison:quantity:troops:add");
    let cash_t = offered(&played, "garrison:quantity:troops:cash:2:add");
    let bare_p = offered(&played, "garrison:quantity:police:add");
    let cash_p = offered(&played, "garrison:quantity:police:cash:1:add");
    for (name, c) in [
        ("bare_t", &bare_t),
        ("cash_t", &cash_t),
        ("bare_p", &bare_p),
        ("cash_p", &cash_p),
    ] {
        assert!(c.supported, "{name} should be supported");
        assert_eq!(
            c.space(),
            Some("ec-oriente-sierra"),
            "{name} lives in destination popover"
        );
    }
    assert_eq!(bare_t.pick.as_deref(), Some("no Cash"));
    assert_eq!(cash_t.pick.as_deref(), Some("holding 2 Cash"));
    assert_eq!(bare_p.pick.as_deref(), Some("no Cash"));
    assert_eq!(cash_p.pick.as_deref(), Some("holding 1 Cash"));

    played.play(&[
        "garrison:quantity:troops:add",
        "garrison:quantity:troops:cash:2:add",
        "garrison:quantity:police:cash:1:add",
    ]);
    let plan = offered(&played, "garrison:plan-move");
    assert!(plan.supported);
    assert!(
        plan.label.contains("3 Cash") && plan.explanation.contains("2 Cash"),
        "plan move should name carried Cash: label={:?} exp={:?}",
        plan.label,
        plan.explanation
    );
    played.play(&["garrison:plan-move"]);

    // Also move 1 Troop holding 1 Cash from EC Pinar–La Habana -> Oriente–Sierra EC (multi-origin convergence),
    // and remaining bare Police from Havana -> Santiago (City destination).
    played.play(&[
        "garrison:origin:ec-pinar-la-habana",
        "garrison:destination:ec-oriente-sierra",
        "garrison:quantity:troops:cash:1:add",
        "garrison:plan-move",
        "garrison:origin:havana",
        "garrison:destination:santiago",
        "garrison:quantity:police:add",
        "garrison:plan-move",
    ]);

    // Inspect ON COMMIT preview before committing moves.
    let commit = offered(&played, "garrison:commit-moves");
    assert!(
        commit.supported,
        "commit should not be blocked by Cash: {}",
        commit.explanation
    );
    let on_commit = commit.on_commit();
    assert!(
        on_commit.iter().any(
            |item| item.text.contains("Havana → Oriente–Sierra Maestra EC")
                && item.text.contains("2 Cash")
                && item.text.contains("1 Cash")
        ),
        "ON COMMIT should name Havana's carried Cash: {on_commit:?}"
    );
    assert!(
        on_commit.iter().any(|item| item
            .text
            .contains("Pinar del Río–La Habana EC → Oriente–Sierra Maestra EC")
            && item.text.contains("1 Cash")),
        "ON COMMIT should name EC Pinar's carried Cash: {on_commit:?}"
    );
    let has_cash_token = on_commit.iter().any(|item| {
        item.piece_lines()
            .into_iter()
            .flatten()
            .any(|line| line.pieces.iter().any(|s| s.token == Token::Cash))
    });
    assert!(
        has_cash_token,
        "ON COMMIT PieceLine should draw Token::Cash"
    );

    played.play(&["garrison:commit-moves"]);
    reports.record_decision(played.now(), "garrison:commit-moves");
    // DONE items on the Garrison moves name the carried Cash.
    let done_moves: Vec<String> = played
        .now()
        .garrison
        .as_ref()
        .unwrap()
        .moves
        .iter()
        .map(|m| {
            let from = &space(&played, &m.origin).name;
            let to = &space(&played, &m.destination).name;
            m.done(from, to).text
        })
        .collect();
    assert!(
        done_moves
            .iter()
            .any(|t| t.contains("Havana → Oriente–Sierra Maestra EC")
                && t.contains("2 Cash")
                && t.contains("1 Cash")),
        "DONE moves should name Havana's carried Cash: {done_moves:?}"
    );
    assert!(
        done_moves.iter().any(|t| t
            .contains("Pinar del Río–La Habana EC → Oriente–Sierra Maestra EC")
            && t.contains("1 Cash")),
        "DONE moves should name EC Pinar's carried Cash: {done_moves:?}"
    );
    played.play(&["garrison:finish"]);
    reports.record_decision(played.now(), "garrison:finish");

    assert_cash_clean(played.now());
    // Havana kept 1 bare Troop and 0 Cash.
    assert_eq!(count(&played, "havana", TROOPS), 1);
    assert_eq!(count(&played, "havana", POLICE), 0);
    assert_eq!(held_in(&played, "havana"), vec![]);
    // EC Pinar–La Habana is empty.
    assert_eq!(count(&played, "ec-pinar-la-habana", TROOPS), 0);
    assert_eq!(held_in(&played, "ec-pinar-la-habana"), vec![]);
    // Santiago gained 1 bare Police.
    assert_eq!(count(&played, "santiago", POLICE), 1);
    assert_eq!(held_in(&played, "santiago"), vec![]);
    // Oriente–Sierra EC holds 3 Troops + 1 Police and keeps all 3 distinct Cash stacks separate:
    // Troops holding 1 Cash and 2 Cash (NOT merged into 3!) and Police holding 1 Cash.
    assert_eq!(count(&played, "ec-oriente-sierra", TROOPS), 3);
    assert_eq!(count(&played, "ec-oriente-sierra", POLICE), 1);
    assert_eq!(
        held_in(&played, "ec-oriente-sierra"),
        vec![
            (Government, Troops, Ordinary, 1),
            (Government, Troops, Ordinary, 2),
            (Government, Police, Ordinary, 1),
        ]
    );

    // Action report names carried Cash in Garrison movement.
    let report = reports.all().pop().expect("Garrison Action report");
    let lines: Vec<&str> = report
        .articles
        .iter()
        .flat_map(|a| a.lines.iter().map(String::as_str))
        .collect();
    assert!(
        lines
            .iter()
            .any(|l| l.contains("Havana → Oriente–Sierra Maestra EC") && l.contains("2 Cash")),
        "Action report should name Garrison carried Cash: {lines:?}"
    );
}

/// R 2.3.5, 3.2.2, 4.5.2: Limited Garrison moves Cash-holding cubes from several origins into one
/// single destination City, and a mid-plan Cash transfer onto/off a planned origin drops that
/// origin's stale planned move so Government re-plans cleanly.
#[test]
fn garrison_limited_convergence_and_mid_plan_cash_transfer_clears_origin_plan() {
    // Card 17 (M26, Directorio, Government, Syndicate): M26 marches as 1st Eligible (full Op),
    // Directorio passes, so Government is 2nd Eligible and gets a Limited Operation only (R 2.3.5).
    let start = board(
        &[17, 1],
        &[
            ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
            (
                "havana",
                2,
                &[
                    (Government, Troops, Ordinary, 2),
                    (Directorio, Guerrilla, Underground, 1),
                ],
            ),
            ("las-villas", 0, &[(Government, Police, Ordinary, 1)]),
            ("santiago", 1, &[]),
        ],
    );
    let start = holding(
        start,
        "havana",
        &[((Directorio, Guerrilla, Underground), 1)],
    );
    let start = holding(start, "las-villas", &[(POLICE, 2)]);
    let mut played = playing(start);

    // M26 takes a full Op + SA turn (March -> Oriente–Sierra Maestra EC) then Directorio passes.
    played.play(&[
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
        "directorio:pass",
    ]);

    played.play(&[
        "government:garrison",
        "garrison:origin:havana",
        "garrison:destination:santiago",
        "garrison:quantity:troops:add",
        "garrison:quantity:troops:add",
        "garrison:plan-move",
        "garrison:origin:las-villas",
        "garrison:destination:santiago",
        "garrison:quantity:police:cash:2:add",
        "garrison:plan-move",
    ]);
    assert_eq!(played.now().garrison.as_ref().unwrap().moves.len(), 2);

    // Directorio transfers its 1 Cash in Havana onto one of Havana's Government Troops.
    // Havana's stale 2-bare-Troop move drops, while Las Villas's planned Police move stays!
    played.play(&["cash-transfer:havana:directorio:underground:1:to:government:troops"]);
    let moves = &played.now().garrison.as_ref().unwrap().moves;
    assert_eq!(moves.len(), 1);
    assert_eq!(moves[0].origin, "las-villas");

    // Re-plan from Havana into Santiago (the single Limited Garrison destination): taking 1 bare
    // Troop + 1 Troop holding 1 Cash, and commit.
    played.play(&[
        "garrison:origin:havana",
        "garrison:destination:santiago",
        "garrison:quantity:troops:add",
        "garrison:quantity:troops:cash:1:add",
        "garrison:plan-move",
        "garrison:commit-moves",
        "garrison:finish",
    ]);
    assert_cash_clean(played.now());
    assert_eq!(
        held_in(&played, "santiago"),
        vec![
            (Government, Troops, Ordinary, 1),
            (Government, Police, Ordinary, 2),
        ]
    );
}

/// R 3.2.3 & R 4.5.2: Sweep moves Cash-holding Troops from Cities, Provinces and Economic Centers
/// (including simultaneously out of one selected destination into another), leaves Police Cash
/// untouched, lets Government pick separately between bare Troops and distinct Cash stacks, keeps
/// arriving stacks separate, Activates Guerrillas after arrival, and names carried Cash in the
/// preview, DONE result, PieceLines and Action report.
#[test]
fn sweep_moves_cash_holding_troops_from_cities_provinces_and_ecs_keeping_stacks_separate() {
    // Card 1: Government 1st Eligible.
    let start = board(
        &[1, 5],
        &[
            (
                "havana",
                2,
                &[
                    (Government, Troops, Ordinary, 4),
                    (Government, Police, Ordinary, 1),
                ],
            ),
            (
                "ec-pinar-la-habana",
                0,
                &[(Government, Troops, Ordinary, 1)],
            ),
            (
                "la-habana",
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (M26, Guerrilla, Underground, 2),
                ],
            ),
            ("matanzas", 0, &[(Directorio, Guerrilla, Underground, 1)]),
        ],
    );
    // Havana: 2 bare Troops, 1 Troop holding 2 Cash, 1 Troop holding 1 Cash (3 Cash total).
    // EC Pinar–La Habana: 1 Troop holding 1 Cash (4 Cash total on map, R 4.5.2).
    // La Habana: 1 bare Troop (moves simultaneously to Matanzas).
    let start = holding(start, "havana", &[(TROOPS, 2), (TROOPS, 1)]);
    let start = holding(start, "ec-pinar-la-habana", &[(TROOPS, 1)]);
    let mut played = playing(start);
    let mut reports = Reports::new(played.now());

    played.play(&[
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:dest:add:matanzas",
        "sweep:move:la-habana",
    ]);
    reports.record_decision(played.now(), "government:sweep");

    let origin_havana = offered(&played, "sweep:origin:havana");
    assert!(origin_havana.supported);
    assert!(
        origin_havana.explanation.contains("2 and 1 Cash"),
        "Sweep origin should name Troop Cash holders: {}",
        origin_havana.explanation
    );

    played.play(&["sweep:origin:havana"]);
    let bare_t = offered(&played, "sweep:quantity:troops:add");
    let cash_2 = offered(&played, "sweep:quantity:troops:cash:2:add");
    let cash_1 = offered(&played, "sweep:quantity:troops:cash:1:add");
    for (name, c) in [
        ("bare_t", &bare_t),
        ("cash_2", &cash_2),
        ("cash_1", &cash_1),
    ] {
        assert!(c.supported, "{name} should be supported");
        assert_eq!(
            c.space(),
            Some("la-habana"),
            "{name} lives in destination popover"
        );
    }
    assert_eq!(bare_t.pick.as_deref(), Some("no Cash"));
    assert_eq!(cash_2.pick.as_deref(), Some("holding 2 Cash"));
    assert_eq!(cash_1.pick.as_deref(), Some("holding 1 Cash"));

    // Plan Havana -> La Habana: 1 bare Troop + 1 Troop holding 2 Cash.
    played.play(&[
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:cash:2:add",
    ]);
    let plan = offered(&played, "sweep:plan-move");
    assert!(plan.supported);
    assert_eq!(plan.space(), Some("la-habana"));
    assert!(
        plan.label.contains("2 Cash"),
        "Sweep plan move should name carried Cash: {}",
        plan.label
    );
    played.play(&["sweep:plan-move"]);

    // Plan EC Pinar–La Habana -> La Habana: 1 Troop holding 1 Cash (converges distinct stacks).
    played.play(&[
        "sweep:move:la-habana",
        "sweep:origin:ec-pinar-la-habana",
        "sweep:quantity:troops:cash:1:add",
        "sweep:plan-move",
    ]);

    // Plan La Habana -> Matanzas: 1 bare Troop (simultaneous departure from selected dest).
    played.play(&[
        "sweep:move:matanzas",
        "sweep:origin:la-habana",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
    ]);

    // Preview ON COMMIT names carried Cash and draws Token::Cash.
    let commit = offered(&played, "sweep:commit");
    assert!(
        commit.supported,
        "Sweep commit should allow Troop Cash: {}",
        commit.explanation
    );
    let on_commit = commit.on_commit();
    assert!(
        on_commit
            .iter()
            .any(|item| item.text.contains("Havana → La Habana") && item.text.contains("2 Cash")),
        "ON COMMIT should name Havana's Sweep Cash: {on_commit:?}"
    );
    assert!(
        on_commit.iter().any(
            |item| item.text.contains("Pinar del Río–La Habana EC → La Habana")
                && item.text.contains("1 Cash")
        ),
        "ON COMMIT should name EC Pinar's Sweep Cash: {on_commit:?}"
    );
    let has_cash_token = on_commit.iter().any(|item| {
        item.piece_lines()
            .into_iter()
            .flatten()
            .any(|line| line.pieces.iter().any(|s| s.token == Token::Cash))
    });
    assert!(
        has_cash_token,
        "Sweep ON COMMIT PieceLine should draw Token::Cash"
    );

    played.play(&["sweep:commit"]);
    reports.record_decision(played.now(), "sweep:commit");
    let done_moves: Vec<String> = played
        .now()
        .sweep
        .as_ref()
        .unwrap()
        .moves
        .iter()
        .map(|m| {
            let from = &space(&played, &m.origin).name;
            let to = &space(&played, &m.destination).name;
            m.done(from, to).text
        })
        .collect();
    assert!(
        done_moves
            .iter()
            .any(|t| t.contains("Havana → La Habana") && t.contains("2 Cash")),
        "Sweep DONE moves should name carried Cash: {done_moves:?}"
    );

    // Activate Guerrillas in both destinations using arriving Troops.
    played.play(&[
        "sweep:activate:la-habana:m26=2",
        "sweep:activate:matanzas:directorio=1",
        "sweep:finish",
    ]);
    reports.record_decision(played.now(), "sweep:finish");

    assert_cash_clean(played.now());
    // Havana kept 1 bare Troop + 1 Troop holding 1 Cash + Police untouched.
    assert_eq!(count(&played, "havana", TROOPS), 2);
    assert_eq!(count(&played, "havana", POLICE), 1);
    assert_eq!(
        held_in(&played, "havana"),
        vec![(Government, Troops, Ordinary, 1)]
    );
    // EC Pinar–La Habana is empty.
    assert_eq!(count(&played, "ec-pinar-la-habana", TROOPS), 0);
    assert_eq!(held_in(&played, "ec-pinar-la-habana"), vec![]);
    // La Habana holds 3 arriving Troops with distinct Cash stacks (1 and 2, NOT merged) and 2 Active M26.
    assert_eq!(count(&played, "la-habana", TROOPS), 3);
    assert_eq!(count(&played, "la-habana", (M26, Guerrilla, Active)), 2);
    assert_eq!(
        held_in(&played, "la-habana"),
        vec![
            (Government, Troops, Ordinary, 1),
            (Government, Troops, Ordinary, 2),
        ]
    );
    // Matanzas holds 1 arriving Troop and 1 Active Directorio Guerrilla.
    assert_eq!(count(&played, "matanzas", TROOPS), 1);
    assert_eq!(
        count(&played, "matanzas", (Directorio, Guerrilla, Active)),
        1
    );
    assert_eq!(held_in(&played, "matanzas"), vec![]);

    let report = reports.all().pop().expect("Sweep Action report");
    let lines: Vec<&str> = report
        .articles
        .iter()
        .flat_map(|a| a.lines.iter().map(String::as_str))
        .collect();
    assert!(
        lines
            .iter()
            .any(|l| l.contains("Havana → La Habana") && l.contains("2 Cash")),
        "Action report should name Sweep carried Cash: {lines:?}"
    );
}

/// R 2.3.5, 3.2.3, 4.5.2: Limited Sweep converges Cash-holding Troops from two adjacent origins
/// into one destination, leaves Police Cash untouched, and a mid-plan Cash transfer onto Troops in
/// one planned origin drops only that origin's planned move while keeping the destination and other
/// origins' moves.
#[test]
fn sweep_limited_convergence_and_mid_plan_cash_transfer_clears_origin_plan() {
    // Card 17: M26 1st Eligible (full Op), Directorio passes -> Government Limited Op.
    let start = board(
        &[17, 1],
        &[
            ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
            (
                "havana",
                2,
                &[
                    (Government, Troops, Ordinary, 2),
                    (Government, Police, Ordinary, 1),
                    (Directorio, Guerrilla, Underground, 1),
                ],
            ),
            (
                "ec-pinar-la-habana",
                0,
                &[(Government, Troops, Ordinary, 1)],
            ),
            ("la-habana", 0, &[]),
        ],
    );
    let start = holding(
        start,
        "havana",
        &[(POLICE, 1), ((Directorio, Guerrilla, Underground), 1)],
    );
    let start = holding(start, "ec-pinar-la-habana", &[(TROOPS, 2)]);
    let mut played = playing(start);

    played.play(&[
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
        "directorio:pass",
    ]);

    played.play(&[
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:move:la-habana",
        "sweep:origin:havana",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "sweep:move:la-habana",
        "sweep:origin:ec-pinar-la-habana",
        "sweep:quantity:troops:cash:2:add",
        "sweep:plan-move",
    ]);
    assert_eq!(played.now().sweep.as_ref().unwrap().moves.len(), 2);

    // Directorio transfers 1 Cash in Havana onto a Troop: Havana's stale bare move drops,
    // while La Habana remains selected and EC Pinar's planned move stays.
    played.play(&["cash-transfer:havana:directorio:underground:1:to:government:troops"]);
    let sweep = played.now().sweep.as_ref().unwrap();
    assert_eq!(sweep.destinations, vec!["la-habana".to_owned()]);
    assert_eq!(sweep.moves.len(), 1);
    assert_eq!(sweep.moves[0].origin, "ec-pinar-la-habana");

    // Re-plan from Havana taking 1 Troop holding 1 Cash and commit Limited Sweep.
    played.play(&[
        "sweep:move:la-habana",
        "sweep:origin:havana",
        "sweep:quantity:troops:cash:1:add",
        "sweep:plan-move",
        "sweep:commit",
        "sweep:finish",
    ]);
    assert_cash_clean(played.now());
    assert_eq!(
        held_in(&played, "havana"),
        vec![(Government, Police, Ordinary, 1)]
    );
    assert_eq!(
        held_in(&played, "la-habana"),
        vec![
            (Government, Troops, Ordinary, 1),
            (Government, Troops, Ordinary, 2),
        ]
    );
}

/// R 4.2.1 & R 4.5.2: Transport moves 1–3 Cash-holding Troops from a City or Government Base to
/// any other space, offers distinct bare and Cash-holder combinations with `pick` labels, keeps
/// arriving stacks separate from existing destination holders, and names carried Cash in the
/// preview, DONE result, PieceLines and Action report.
#[test]
fn transport_moves_cash_holding_troops_with_distinct_picks_and_separate_stacks() {
    // Card 1: Government 1st Eligible.
    let start = board(
        &[1, 5],
        &[
            ("havana", 2, &[(Government, Troops, Ordinary, 3)]),
            (
                "sierra-maestra",
                -2,
                &[
                    (Government, Troops, Ordinary, 1),
                    (M26, Guerrilla, Active, 1),
                ],
            ),
        ],
    );
    // Havana: 1 bare Troop, 1 holding 2 Cash, 1 holding 1 Cash (3 Cash).
    // Sierra Maestra: 1 Troop holding 1 Cash (4 Cash total).
    let start = holding(start, "havana", &[(TROOPS, 2), (TROOPS, 1)]);
    let start = holding(start, "sierra-maestra", &[(TROOPS, 1)]);
    let mut played = playing(start);
    let mut reports = Reports::new(played.now());

    played.play(&["government:assault"]);
    reports.record_decision(played.now(), "government:assault");
    assert!(offered(&played, "transport").supported);
    played.play(&["transport"]);
    let origin = offered(&played, "transport:origin:havana");
    assert!(origin.supported);
    assert!(
        origin.explanation.contains("2 and 1 Cash"),
        "Transport origin should name Troop Cash holders: {}",
        origin.explanation
    );
    played.play(&["transport:origin:havana"]);

    // Verify every distinct combination of 1..=3 Troops into Sierra Maestra is offered with pick.
    let expected = [
        ("transport:move:sierra-maestra:1", "no Cash"),
        ("transport:move:sierra-maestra:1:cash:2", "holding 2 Cash"),
        ("transport:move:sierra-maestra:1:cash:1", "holding 1 Cash"),
        (
            "transport:move:sierra-maestra:2:cash:2",
            "holding 2 Cash, 1 no Cash",
        ),
        (
            "transport:move:sierra-maestra:2:cash:1",
            "holding 1 Cash, 1 no Cash",
        ),
        (
            "transport:move:sierra-maestra:2:cash:2,1",
            "holding 2 and 1 Cash",
        ),
        (
            "transport:move:sierra-maestra:3:cash:2,1",
            "holding 2 and 1 Cash, 1 no Cash",
        ),
    ];
    for (action, pick) in expected {
        let choice = offered(&played, action);
        assert!(choice.supported, "{action} should be supported");
        assert_eq!(choice.pick.as_deref(), Some(pick), "{action} pick");
    }

    // Inspect ON COMMIT preview for moving 1 bare Troop + 1 Troop holding 2 Cash.
    let chosen = offered(&played, "transport:move:sierra-maestra:2:cash:2");
    let on_commit = chosen.on_commit();
    assert!(
        on_commit
            .iter()
            .any(|item| item.text.contains("2 Cash") && item.text.contains("Sierra Maestra")),
        "Transport ON COMMIT should name carried Cash: {on_commit:?}"
    );
    let has_cash_token = on_commit.iter().any(|item| {
        item.piece_lines()
            .into_iter()
            .flatten()
            .any(|line| line.pieces.iter().any(|s| s.token == Token::Cash))
    });
    assert!(
        has_cash_token,
        "Transport ON COMMIT PieceLine should draw Token::Cash"
    );

    played.play(&["transport:move:sierra-maestra:2:cash:2"]);
    reports.record_decision(played.now(), "transport:move:sierra-maestra:2:cash:2");

    // DONE outcome names carried Cash.
    let outcome = played
        .now()
        .transport
        .as_ref()
        .and_then(|t| t.outcome.as_ref())
        .expect("Transport outcome recorded");
    let done = outcome.done("Havana", "Sierra Maestra");
    assert!(
        done.text.contains("2 Cash"),
        "Transport DONE should name carried Cash: {}",
        done.text
    );

    // Finish Assault to produce Action report.
    played.play(&["assault:sierra-maestra:26july", "end-assault"]);
    reports.record_decision(played.now(), "end-assault");

    assert_cash_clean(played.now());
    // Havana kept 1 Troop holding 1 Cash.
    assert_eq!(count(&played, "havana", TROOPS), 1);
    assert_eq!(
        held_in(&played, "havana"),
        vec![(Government, Troops, Ordinary, 1)]
    );
    // Sierra Maestra holds 3 Troops with distinct Cash stacks (1 and 2, NOT merged!).
    assert_eq!(count(&played, "sierra-maestra", TROOPS), 3);
    assert_eq!(
        held_in(&played, "sierra-maestra"),
        vec![
            (Government, Troops, Ordinary, 1),
            (Government, Troops, Ordinary, 2),
        ]
    );

    let report = reports.all().pop().expect("Transport Action report");
    let lines: Vec<&str> = report
        .articles
        .iter()
        .flat_map(|a| a.lines.iter().map(String::as_str))
        .collect();
    assert!(
        lines
            .iter()
            .any(|l| l.contains("2 Cash") && l.contains("Sierra Maestra")),
        "Action report should name Transport carried Cash: {lines:?}"
    );
}

/// R 4.2.1 & R 4.5.2: Transport works from a Government Base Province whose sole Troop holds Cash,
/// leaves Police Cash untouched at origin, and recomputes offered moves immediately when a mid-Transport
/// Cash transfer stacks more Cash onto that Troop.
#[test]
fn transport_from_base_with_sole_cash_troop_and_mid_transport_cash_transfer() {
    let mut start = board(
        &[1, 5],
        &[
            (
                "matanzas",
                0,
                &[
                    (Government, Base, Ordinary, 1),
                    (Government, Troops, Ordinary, 1),
                    (Government, Police, Ordinary, 1),
                    (Directorio, Guerrilla, Underground, 1),
                ],
            ),
            ("ec-oriente-sierra", 0, &[]),
        ],
    );
    // Clear all other Troops on the map so Matanzas's Cash-holding Troop is the sole origin.
    for space in &mut start.spaces {
        if space.id != "matanzas" {
            space.pieces.retain(|g| g.kind != Troops);
        }
    }
    let start = holding(
        start,
        "matanzas",
        &[
            (TROOPS, 1),
            (POLICE, 1),
            ((Directorio, Guerrilla, Underground), 1),
        ],
    );
    let mut played = playing(start);

    played.play(&["government:garrison"]);
    // Sole qualifying Troop holds Cash: Transport is STILL offered and supported.
    assert!(offered(&played, "transport").supported);
    played.play(&["transport", "transport:origin:matanzas"]);
    assert!(offered(&played, "transport:move:ec-oriente-sierra:1:cash:1").supported);
    assert!(
        !played
            .now()
            .choices
            .iter()
            .any(|c| c.action() == "transport:move:ec-oriente-sierra:1"),
        "bare move should not be offered when sole Troop holds Cash"
    );

    // Directorio transfers its 1 Cash onto the Troop (now 1 Troop holding 2 Cash).
    played.play(&["cash-transfer:matanzas:directorio:underground:1:to:government:troops:1"]);
    assert!(offered(&played, "transport:move:ec-oriente-sierra:1:cash:2").supported);
    assert!(
        !played
            .now()
            .choices
            .iter()
            .any(|c| c.action() == "transport:move:ec-oriente-sierra:1:cash:1")
    );

    // Commit Transport to Oriente–Sierra Maestra EC; Police Cash stays untouched in Matanzas.
    played.play(&[
        "transport:move:ec-oriente-sierra:1:cash:2",
        "garrison:commit-moves",
        "garrison:finish",
    ]);
    assert_cash_clean(played.now());
    assert_eq!(count(&played, "ec-oriente-sierra", TROOPS), 1);
    assert_eq!(
        held_in(&played, "ec-oriente-sierra"),
        vec![(Government, Troops, Ordinary, 2)]
    );
    assert_eq!(
        held_in(&played, "matanzas"),
        vec![(Government, Police, Ordinary, 1)]
    );
}

/// R 4.5.3 & R 4.5.2: Syndicate's Muscle moves Cash-holding Police to a City with an open Casino
/// and Cash-holding Troops to an Economic Center or Province with an open Casino, lets Syndicate
/// choose bare vs distinct Cash holders (including switching within an origin), keeps arriving
/// stacks separate across origins, preserves Government ownership of the Cash, and names carried
/// Cash in the preview, DONE result, PieceLines and Action report.
#[test]
fn muscle_moves_cash_holding_police_and_troops_keeping_government_ownership() {
    // Card 38: Syndicate 1st Eligible.
    let mut start = board(
        &[38, 5],
        &[
            (
                "havana",
                2,
                &[
                    (Syndicate, Casino, Open, 1),
                    (Government, Police, Ordinary, 1),
                ],
            ),
            ("camaguey-city", 1, &[(Government, Police, Ordinary, 3)]),
            ("santiago", 1, &[(Government, Police, Ordinary, 1)]),
        ],
    );
    start.resources[Syndicate.index()] = 10;
    // Camagüey City: 1 bare Police, 1 holding 2 Cash, 1 holding 1 Cash (3 Cash).
    // Santiago: 1 Police holding 1 Cash (4 Cash total).
    let start = holding(start, "camaguey-city", &[(POLICE, 2), (POLICE, 1)]);
    let start = holding(start, "santiago", &[(POLICE, 1)]);
    let mut played = playing(start);
    let mut reports = Reports::new(played.now());

    played.play(&["syndicate:rally", "muscle", "muscle:to:havana"]);
    reports.record_decision(played.now(), "syndicate:rally");

    // Verify every distinct pick of 1 and 2 Police from Camagüey City is offered with pick labels.
    let expected = [
        ("muscle:take:camaguey-city:1", "no Cash"),
        ("muscle:take:camaguey-city:1:cash:2", "holding 2 Cash"),
        ("muscle:take:camaguey-city:1:cash:1", "holding 1 Cash"),
        (
            "muscle:take:camaguey-city:2:cash:2",
            "holding 2 Cash, 1 no Cash",
        ),
        (
            "muscle:take:camaguey-city:2:cash:1",
            "holding 1 Cash, 1 no Cash",
        ),
        (
            "muscle:take:camaguey-city:2:cash:2,1",
            "holding 2 and 1 Cash",
        ),
    ];
    for (action, pick) in expected {
        let choice = offered(&played, action);
        assert!(choice.supported, "{action} should be supported");
        assert_eq!(choice.pick.as_deref(), Some(pick), "{action} pick");
    }

    // Select bare Police first, then switch within Camagüey City to the 2-Cash Police holder.
    played.play(&["muscle:take:camaguey-city:1"]);
    assert!(!offered(&played, "muscle:take:camaguey-city:1").supported);
    assert!(offered(&played, "muscle:take:camaguey-city:1:cash:2").supported);
    played.play(&[
        "muscle:take:camaguey-city:1:cash:2",
        "muscle:take:santiago:1:cash:1",
    ]);

    // Panel drop rows name the carried Cash.
    let drop_cam = offered(&played, "muscle:drop:camaguey-city");
    assert!(
        drop_cam.label.contains("2 Cash"),
        "Muscle drop row should name carried Cash: {}",
        drop_cam.label
    );

    // ON COMMIT preview names carried Cash, draws Token::Cash, and notes Government ownership.
    let commit = offered(&played, "muscle:commit");
    assert!(
        commit.supported,
        "Muscle commit should allow Cash: {}",
        commit.explanation
    );
    let on_commit = commit.on_commit();
    assert!(
        on_commit
            .iter()
            .any(|item| item.text.contains("Camagüey City") && item.text.contains("2 Cash")),
        "Muscle ON COMMIT should name Camagüey's Cash: {on_commit:?}"
    );
    assert!(
        on_commit
            .iter()
            .any(|item| item.text.contains("Santiago de Cuba") && item.text.contains("1 Cash")),
        "Muscle ON COMMIT should name Santiago's Cash: {on_commit:?}"
    );
    let has_cash_token = on_commit.iter().any(|item| {
        item.piece_lines()
            .into_iter()
            .flatten()
            .any(|line| line.pieces.iter().any(|s| s.token == Token::Cash))
    });
    assert!(
        has_cash_token,
        "Muscle ON COMMIT PieceLine should draw Token::Cash"
    );
    assert!(
        commit
            .preview
            .as_ref()
            .unwrap()
            .notes
            .iter()
            .any(|n| n.text.contains("Government") && n.text.contains("Cash")),
        "Muscle preview notes should affirm Government keeps Cash ownership: {:?}",
        commit.preview.as_ref().unwrap().notes
    );

    played.play(&["muscle:commit"]);
    reports.record_decision(played.now(), "muscle:commit");

    // DONE item names carried Cash and draws Token::Cash.
    let done = &played.now().muscle.as_ref().unwrap().done;
    assert!(
        done.iter()
            .any(|item| item.text.contains("2 Cash") && item.text.contains("1 Cash")),
        "Muscle DONE should name carried Cash: {done:?}"
    );
    let done_has_cash = done.iter().any(|item| {
        item.piece_lines()
            .into_iter()
            .flatten()
            .any(|line| line.pieces.iter().any(|s| s.token == Token::Cash))
    });
    assert!(
        done_has_cash,
        "Muscle DONE PieceLine should draw Token::Cash"
    );

    played.play(&["paid-rally:havana:place:1", "paid-rally:finish"]);
    reports.record_decision(played.now(), "paid-rally:finish");

    assert_cash_clean(played.now());
    // Camagüey City kept 2 Police (1 bare + 1 holding 1 Cash); Santiago has 0 Police and 0 Cash.
    assert_eq!(count(&played, "camaguey-city", POLICE), 2);
    assert_eq!(
        held_in(&played, "camaguey-city"),
        vec![(Government, Police, Ordinary, 1)]
    );
    assert_eq!(count(&played, "santiago", POLICE), 0);
    assert_eq!(held_in(&played, "santiago"), vec![]);
    // Havana holds 3 Police with two distinct Cash stacks (1 and 2) BOTH owned by Government!
    assert_eq!(count(&played, "havana", POLICE), 3);
    assert_eq!(
        held_in(&played, "havana"),
        vec![
            (Government, Police, Ordinary, 1),
            (Government, Police, Ordinary, 2),
        ]
    );

    let report = reports.all().pop().expect("Muscle Action report");
    let lines: Vec<&str> = report
        .articles
        .iter()
        .flat_map(|a| a.lines.iter().map(String::as_str))
        .collect();
    assert!(
        lines.iter().any(|l| l.contains("2 Cash")),
        "Action report should name Muscle carried Cash: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("Government") && l.contains("Cash")),
        "Action report should note Government keeps ownership of Cash: {lines:?}"
    );

    // Part B: Troops to an Economic Center with Cash (accompanying Syndicate March).
    let mut start_t = board(
        &[38, 5],
        &[
            ("havana", 2, &[(Government, Troops, Ordinary, 2)]),
            ("la-habana", 0, &[(Syndicate, Guerrilla, Underground, 1)]),
            ("ec-oriente-sierra", 0, &[]),
        ],
    );
    start_t.resources[Syndicate.index()] = 10;
    let start_t = holding(start_t, "havana", &[(TROOPS, 2), (TROOPS, 1)]);
    let mut played_t = playing(start_t);
    played_t.play(&[
        "syndicate:march",
        "muscle",
        "muscle:to:ec-oriente-sierra",
        "muscle:take:havana:2:cash:2,1",
        "muscle:commit",
        "march:origin:la-habana",
        "march:destination:ec-pinar-la-habana",
        "march:group:1:0",
        "march:finish",
    ]);
    assert_cash_clean(played_t.now());
    assert_eq!(count(&played_t, "ec-oriente-sierra", TROOPS), 2);
    assert_eq!(
        held_in(&played_t, "ec-oriente-sierra"),
        vec![
            (Government, Troops, Ordinary, 1),
            (Government, Troops, Ordinary, 2),
        ]
    );
}

/// R 4.5.3 & R 4.5.2: Early Muscle before Construct's first payment works when every qualifying
/// Government cube holds Cash, and a mid-Muscle Cash transfer onto a selected origin's cube drops
/// that stale origin from Muscle's selection so Syndicate re-selects cleanly.
#[test]
fn muscle_early_construct_with_only_cash_cubes_and_mid_plan_cash_transfer() {
    let mut start = board(
        &[38, 5],
        &[
            (
                "havana",
                2,
                &[
                    (Syndicate, Casino, Open, 1),
                    (Government, Police, Ordinary, 3),
                    (Directorio, Guerrilla, Underground, 2),
                ],
            ),
            (
                "santiago",
                1,
                &[
                    (Government, Police, Ordinary, 1),
                    (M26, Guerrilla, Underground, 1),
                ],
            ),
        ],
    );
    // Clear all other cubes and Casinos so Havana is the ONLY open Casino and Santiago's
    // Cash-holding Police cube is the ONLY Police outside Havana (Construct needs early Muscle!).
    for space in &mut start.spaces {
        if space.id != "havana" && space.id != "santiago" {
            space.pieces.clear();
        }
    }
    start.resources[Syndicate.index()] = 10;
    let start = holding(
        start,
        "santiago",
        &[(POLICE, 1), ((M26, Guerrilla, Underground), 1)],
    );
    let mut played = playing(start);

    // Construct is open only because early Muscle can relocate Santiago's Cash-holding Police!
    assert!(offered(&played, "syndicate:construct").supported);
    played.play(&["syndicate:construct"]);
    assert!(offered(&played, "muscle").supported);
    played.play(&[
        "muscle",
        "muscle:to:havana",
        "muscle:take:santiago:1:cash:1",
    ]);
    assert_eq!(played.now().muscle.as_ref().unwrap().from.len(), 1);

    // M26 transfers its 1 Cash in Santiago onto Santiago's Police (now 1 Police holding 2 Cash).
    // Muscle's stale `:cash:1` selection for Santiago drops cleanly!
    played.play(&["cash-transfer:santiago:26july:underground:1:to:government:police:1"]);
    assert!(played.now().muscle.as_ref().unwrap().from.is_empty());

    // Syndicate re-selects `:cash:2`, commits early Muscle, pays Construct in Havana, and finishes.
    played.play(&[
        "muscle:take:santiago:1:cash:2",
        "muscle:commit",
        "construct:havana:place",
        "end-construct",
    ]);
    assert_cash_clean(played.now());
    assert_eq!(count(&played, "havana", POLICE), 4);
    assert_eq!(
        held_in(&played, "havana"),
        vec![(Government, Police, Ordinary, 2)]
    );
}

/// Format 65 exact replay restores Cash-carrying Garrison, Sweep, Transport and Muscle states
/// identically, and refuses a format-64 save without touching its bytes.
#[test]
fn format_65_reopens_cube_cash_moves_and_refuses_format_64_intact() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cube_cash_save.json");
    let mut start = board(
        &[1, 38, 5],
        &[
            (
                "havana",
                2,
                &[
                    (Syndicate, Casino, Open, 1),
                    (Government, Troops, Ordinary, 2),
                    (Government, Police, Ordinary, 1),
                ],
            ),
            ("camaguey-city", 1, &[(Government, Police, Ordinary, 1)]),
            ("ec-oriente-sierra", 0, &[]),
            ("sierra-maestra", -2, &[]),
        ],
    );
    start.resources[Syndicate.index()] = 10;
    let start = holding(start, "havana", &[(TROOPS, 2), (TROOPS, 1)]);
    let start = holding(start, "camaguey-city", &[(POLICE, 1)]);

    let mut session = Session::create_from(&path, start).unwrap();
    // Play Garrison with Cash + Transport with Cash in one Government turn, then reopen mid-plan
    // and after commit, and play Syndicate Muscle with Cash on the next card.
    for action in [
        "government:garrison",
        "garrison:origin:havana",
        "garrison:destination:ec-oriente-sierra",
        "garrison:quantity:troops:cash:2:add",
        "garrison:plan-move",
        "garrison:commit-moves",
        "transport",
        "transport:origin:havana",
        "transport:move:sierra-maestra:1:cash:1",
        "garrison:finish",
        "pass",
        "directorio:pass",
        "syndicate:pass",
        "advance-card",
        "syndicate:rally",
        "muscle",
        "muscle:to:havana",
        "muscle:take:camaguey-city:1:cash:1",
        "muscle:commit",
    ] {
        act(&mut session, action);
    }
    let expected = session.observe();
    drop(session);

    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), expected);
    assert_cash_clean(&reopened.observe());
    let havana = reopened
        .observe()
        .spaces
        .into_iter()
        .find(|s| s.id == "havana")
        .unwrap();
    assert_eq!(
        havana.cash,
        vec![CashHolder {
            faction: Government,
            kind: Police,
            state: Ordinary,
            cash: 1,
        }]
    );

    // Mutate format to 64 and verify refusal leaves the save and .previous byte-for-byte intact.
    let previous = unfolded_record_replacement::previous_path(&path);
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["identity"]["format"] = serde_json::json!("64");
    std::fs::write(&path, reseal(&record)).unwrap();
    let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
    let before = files();
    let error = Session::open(&path, None).err().unwrap().to_string();
    assert!(
        error.contains("in format 64; this build reads format 70"),
        "{error}"
    );
    assert_eq!(files(), before);
}
