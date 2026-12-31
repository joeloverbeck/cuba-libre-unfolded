//! Where the rules leave Syndicate no space for Construct (#834; R 1.4.1, 1.7, 3.3.5, 4.1).
//! What Construct and its Bribe say where only Cash is in the way (#836; R 4.5.2, 4.5.4).
//! Expected results are worked by hand from the Living Rules, never taken from the game's own
//! output.
use super::{
    any_role::{box_of, offered, open},
    m26_march::{Prepared, SWEEP, board, playing},
    rally_space::refused_for_want_of_a_space,
    random_play::Match,
};
use cuba_libre_unfolded::{CashHolder, Faction, Kind, Refusal, Start, State};

use Faction::{Directorio, Government, M26, Syndicate};
use Kind::{Base, Casino, Guerrilla, Police, Troops};
use State::{Active, Closed, Open, Ordinary, Underground};

const NO_SPACE: &str = "Construct has no space: neither Government nor Syndicate Controls a City or Province with a Casino to place or open, and no one step that Syndicate may take first gives it one (R 1.4.1, 4.1; local policy).";
const OPERATION: &str = "syndicate:construct";
const LIMITED: &str = "syndicate:limited-operation";

/// Syndicate's action on a map with these pieces alone: as 1st Eligible on Ambassador Smith,
/// which prints it first, and on Armored Cars as 2nd Eligible after Government's Sweep.
fn syndicate_acts(pieces: &[Prepared]) -> [Match; 2] {
    let mut second = playing(start(&[1, 2], pieces));
    second.play(&SWEEP);
    second.play(&["pass", "directorio:pass"]);
    [playing(start(&[40, 1], pieces)), second]
}

fn start(cards: &[u8], pieces: &[Prepared]) -> Start {
    let mut start = board(cards, pieces);
    for space in &mut start.spaces {
        if pieces.iter().all(|(id, ..)| *id != space.id) {
            space.pieces.clear();
        }
    }
    start
}

/// "Select any Cities or Provinces that either the Government or the Syndicate Controls" (R
/// 3.3.5). A closed Casino gives no Control (R 1.7), and to Bribe 26July's lone Guerrilla away
/// leaves La Habana to nobody. Syndicate may still Pass or Rally.
#[test]
fn syndicate_cannot_open_construct_where_no_space_can_take_a_casino() {
    let [first, second] = syndicate_acts(&[(
        "la-habana",
        0,
        &[
            (M26, Guerrilla, Underground, 1),
            (Syndicate, Casino, Closed, 1),
        ],
    )]);
    refused_for_want_of_a_space(&first, OPERATION, "R 3.3.5", NO_SPACE);
    refused_for_want_of_a_space(&second, LIMITED, "R 2.3.4–5, 3.3.5", NO_SPACE);
    for (played, rally) in [
        (&first, "syndicate:rally"),
        (&second, "syndicate:limited-rally"),
    ] {
        assert!(open(played, "syndicate:pass") && open(played, rally));
    }
}

/// One Government Troop or one Syndicate Guerrilla alone Controls its Province, and there Syndicate
/// places a Casino.
#[test]
fn construct_opens_where_government_or_syndicate_controls_a_space() {
    for piece in [
        (Government, Troops, Ordinary, 1),
        (Syndicate, Guerrilla, Underground, 1),
    ] {
        let acts = syndicate_acts(&[("matanzas", 0, &[piece])]);
        for (mut played, (opens, recorded)) in acts.into_iter().zip([
            (OPERATION, "Operation Only"),
            (LIMITED, "Limited Operation"),
        ]) {
            played.play(&[opens, "construct:matanzas:place", "end-construct"]);
            assert_eq!(box_of(&played, Syndicate), Some(recorded), "{piece:?}");
        }
    }
}

/// A Special Activity may come "immediately before" the Operation (R 4.1), and Syndicate "may
/// remove its own pieces" while it executes (R 1.4.1). So Construct stays open where either can
/// give it a space, and a Limited Operation, which takes no Special Activity (R 2.3.5), where a
/// removal can.
#[test]
fn construct_stays_open_where_syndicate_can_first_make_a_space() {
    // Beside one Guerrilla of 26July's, Syndicate's Controls nothing until Bribe removes it.
    let [mut first, second] = syndicate_acts(&[(
        "matanzas",
        0,
        &[
            (M26, Guerrilla, Underground, 1),
            (Syndicate, Guerrilla, Underground, 1),
        ],
    )]);
    refused_for_want_of_a_space(&second, LIMITED, "R 2.3.4–5, 3.3.5", NO_SPACE);
    first.play(&[
        OPERATION,
        "bribe",
        "bribe:remove:matanzas:26july-underground",
        "bribe:commit",
        "construct:matanzas:place",
        "end-construct",
    ]);
    let recorded = Some("Operation + Special Activity");
    assert_eq!(box_of(&first, Syndicate), recorded);

    // Beside one Troop, its removal leaves the Province to Government.
    for (mut played, opens) in syndicate_acts(&[(
        "matanzas",
        0,
        &[
            (Government, Troops, Ordinary, 1),
            (Syndicate, Guerrilla, Underground, 1),
        ],
    )])
    .into_iter()
    .zip([OPERATION, LIMITED])
    {
        played.play(&[
            opens,
            "remove",
            "remove:matanzas:underground:1",
            "done-removal",
            "construct:matanzas:place",
            "end-construct",
        ]);
        assert!(box_of(&played, Syndicate).is_some(), "{opens}");
    }

    // Government Controls Havana, whose 2 Casinos are open: none to open and no room for another
    // (R 1.4.2) until Syndicate closes one (R 1.4.5).
    for (mut played, opens) in syndicate_acts(&[(
        "havana",
        0,
        &[
            (Government, Troops, Ordinary, 4),
            (Syndicate, Casino, Open, 2),
            (Directorio, Guerrilla, Underground, 1),
        ],
    )])
    .into_iter()
    .zip([OPERATION, LIMITED])
    {
        played.play(&[
            opens,
            "remove",
            "close-casino:havana:open-casino:1",
            "done-removal",
            "construct:havana:open",
            "end-construct",
        ]);
        assert!(box_of(&played, Syndicate).is_some(), "{opens}");
    }
}

/// Government's 2 Troops Control Matanzas only once both of Syndicate's Guerrillas are gone (R
/// 1.7), which one removal cannot do: it takes pieces of one face. The rules let Syndicate make two
/// (R 1.4.1). Local policy refuses the first, since it would leave Construct no space, and so the
/// Limited Construct too, and the refusal says so.
#[test]
fn what_only_two_removals_would_open_stays_shut_by_local_policy() {
    let [_, limited] = syndicate_acts(&[(
        "matanzas",
        0,
        &[
            (Government, Troops, Ordinary, 2),
            (M26, Guerrilla, Underground, 1),
            (Syndicate, Guerrilla, Underground, 1),
            (Syndicate, Guerrilla, Active, 1),
        ],
    )]);
    refused_for_want_of_a_space(&limited, LIMITED, "R 2.3.4–5, 3.3.5", NO_SPACE);
}

/// Matanzas with one Syndicate and one 26July Guerrilla, of which `holder`'s has a Cash marker, as
/// Syndicate acts first. To Bribe 26July's away is the one step that gives Syndicate Control there
/// (R 1.7, 4.5.4).
fn matanzas_with_cash(holder: Faction) -> Match {
    let pieces: &[_] = &[
        (Syndicate, Guerrilla, Underground, 1),
        (M26, Guerrilla, Underground, 1),
    ];
    playing(with_cash(
        start(&[40, 1], &[("matanzas", 0, pieces)]),
        holder,
    ))
}

/// `start` with one Cash marker under `holder`'s Underground Guerrilla in Matanzas.
fn with_cash(start: Start, holder: Faction) -> Start {
    held_in_matanzas(start, (holder, Guerrilla, Underground))
}

/// `start` with one Cash marker under a Government Troop in Matanzas.
fn with_troops_cash(start: Start) -> Start {
    held_in_matanzas(start, (Government, Troops, Ordinary))
}

fn held_in_matanzas(mut start: Start, (faction, kind, state): (Faction, Kind, State)) -> Start {
    let matanzas = start.spaces.iter_mut().find(|s| s.id == "matanzas");
    matanzas.unwrap().cash.push(CashHolder {
        faction,
        kind,
        state,
        cash: 1,
    });
    start
}

/// Why `space` is as the map shows it.
fn tag<'a>(played: &'a Match, space: &str) -> &'a str {
    let mut tags = played.now().space_reasons.iter();
    &tags.find(|tag| tag.space == space).unwrap().reason
}

/// Asserts that `action` is refused for 26July's Cash, which it may hand on (R 4.5.2).
fn refused_for_cash(played: &Match, action: &str) {
    let refused = offered(played, action);
    assert!(!refused.supported && refused.explanation.contains("holds Cash"));
    assert_eq!(refused.refusal, Some(Refusal::EarlierStep));
    assert_eq!(refused.remedies, ["26July transfers its Cash there"]);
}

/// Where Cash alone keeps this build from the step that would give Construct a space, the row says
/// so, and not that Syndicate has no such step (#836). Once 26July has handed the Cash on, it opens.
#[test]
fn construct_says_when_only_cash_leaves_it_no_space() {
    let mut played = matanzas_with_cash(M26);
    refused_for_cash(&played, OPERATION);
    played.play(&[
        "cash-transfer:matanzas:26july:underground:1:to:syndicate:underground",
        OPERATION,
    ]);
    assert!(open(&played, "bribe"));
}

/// Syndicate's Cash, handed to the Guerrilla that it would Bribe away, shuts Use Bribe, which
/// names the Cash (#836).
#[test]
fn bribe_says_when_only_cash_is_in_its_way() {
    let mut played = matanzas_with_cash(Syndicate);
    played.play(&[OPERATION]);
    assert!(open(&played, "bribe"));
    played.play(&["cash-transfer:matanzas:syndicate:underground:1:to:26july:underground"]);
    refused_for_cash(&played, "bribe");
}

/// Inside Bribe mode the same holds for one space. In Oriente one Guerrilla removed gives Syndicate
/// Control. In Matanzas it takes both of 26July's, and one of them has the Cash (#836).
#[test]
fn a_space_in_bribe_mode_says_when_only_cash_is_in_its_way() {
    let one: &[_] = &[
        (Syndicate, Guerrilla, Underground, 1),
        (M26, Guerrilla, Underground, 1),
    ];
    let two: &[_] = &[
        (Syndicate, Guerrilla, Underground, 1),
        (M26, Guerrilla, Underground, 2),
    ];
    let start = start(&[40, 1], &[("oriente", 0, one), ("matanzas", 0, two)]);
    let mut played = playing(with_cash(start, M26));
    played.play(&[OPERATION, "bribe"]);
    let rows = ["oriente", "matanzas"].map(|at| format!("bribe:remove:{at}:26july-underground"));
    assert!(open(&played, &rows[0]));
    refused_for_cash(&played, &rows[1]);
}

/// Syndicate has selected one of the two that Bribe takes in Matanzas when its Cash goes to the
/// other. No second piece serves then, and no other Bribe would, so the commit names the Cash and
/// not a step that could not help (#800).
#[test]
fn a_selected_bribe_whose_second_piece_receives_cash_names_the_cash() {
    let two: &[_] = &[
        (Syndicate, Guerrilla, Underground, 1),
        (M26, Guerrilla, Underground, 2),
    ];
    let start = start(&[40, 1], &[("matanzas", 0, two)]);
    let mut played = playing(with_cash(start, Syndicate));
    played.play(&[
        OPERATION,
        "bribe",
        "bribe:remove:matanzas:26july-underground",
    ]);
    let commit = offered(&played, "bribe:commit");
    assert_eq!(commit.remedies, ["Choose a second piece for Bribe"]);
    played.play(&["cash-transfer:matanzas:syndicate:underground:1:to:26july:underground"]);
    let commit = offered(&played, "bribe:commit");
    assert!(!commit.supported && commit.explanation.contains("holds Cash"));
    assert_eq!(commit.refusal, Some(Refusal::CashBlocked));
    assert!(commit.remedies.is_empty(), "{:?}", commit.remedies);
}

/// Before Construct's first space, a Bribe in Oriente could keep it one. In Matanzas none could,
/// with the Troop's Cash or without it, so the space does not blame the Cash (#836).
#[test]
fn a_space_where_no_bribe_could_commit_does_not_blame_the_cash_there() {
    let oriente: &[_] = &[
        (Syndicate, Guerrilla, Underground, 1),
        (M26, Guerrilla, Underground, 1),
    ];
    let matanzas: &[_] = &[(Government, Troops, Ordinary, 1), (M26, Base, Ordinary, 2)];
    let start = start(
        &[40, 1],
        &[("oriente", 0, oriente), ("matanzas", 0, matanzas)],
    );
    let mut played = playing(with_troops_cash(start));
    played.play(&[OPERATION, "bribe"]);
    assert_eq!(tag(&played, "matanzas"), "Bribe cannot commit here");
}

/// Once Syndicate has selected both Police for Bribe, the space says so, though a Troop there holds
/// Cash (#836).
#[test]
fn a_selected_bribe_is_named_on_its_space_beside_a_troop_with_cash() {
    let cubes: &[_] = &[
        (Government, Troops, Ordinary, 1),
        (Government, Police, Ordinary, 2),
    ];
    let mut played = playing(with_troops_cash(start(&[40, 1], &[("matanzas", 0, cubes)])));
    played.play(&["syndicate:rally", "paid-rally:oriente:place:1", "bribe"]);
    played.play(&["bribe:remove:matanzas:police"; 2]);
    assert_eq!(tag(&played, "matanzas"), "Selected · 2 pieces");
}
