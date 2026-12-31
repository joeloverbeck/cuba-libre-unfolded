//! Cash stays with the piece that holds it, whatever that piece does, and every choice means the
//! holder that the player picked (R 4.5.2, #800). Expected results are worked by hand from the
//! Living Rules, never taken from the game's own output.
use super::{
    explore::{self, Picks},
    m26_march::{board, playing},
    random_play::Match,
};
use cuba_libre_unfolded::{
    CashHolder, EventProgress, Faction, Kind, Observation, Space, Start, State,
};

use Faction::*;
use Kind::*;
use State::*;

type Piece = (Faction, Kind, State);

const TROOP: Piece = (Government, Troops, Ordinary);

/// Gives one Cash holder in `space` for each entry of `cash`, in that order.
fn holding(mut start: Start, space: &str, held: &[(Piece, u8)]) -> Start {
    let space = start.spaces.iter_mut().find(|s| s.id == space).unwrap();
    let holder = |&((faction, kind, state), cash): &(Piece, u8)| CashHolder {
        faction,
        kind,
        state,
        cash,
    };
    space.cash = held.iter().map(holder).collect();
    start
}

fn at<'a>(played: &'a Match, space: &str) -> &'a Space {
    let mut spaces = played.now().spaces.iter();
    spaces.find(|s| s.id == space).unwrap()
}

/// What `view` has wrong about Cash (R 1.4, 4.5.2): there are four markers, each Available or under
/// one Guerrilla or cube on the map, and several may share a piece.
pub(super) fn cash_faults(view: &Observation) -> Vec<String> {
    let mut faults = vec![];
    let mut all = view.cash_available;
    for space in &view.spaces {
        for held in &space.cash {
            let alike = space
                .cash
                .iter()
                .filter(|other| other.piece() == held.piece());
            let (holders, pieces) = (alike.count(), count(space, held.piece()));
            if holders > usize::from(pieces)
                || held.cash == 0
                || !matches!(held.kind, Guerrilla | Troops | Police)
            {
                let at = &space.id;
                faults.push(format!("{holders} of {pieces} hold Cash in {at}: {held:?}"));
            }
            all += held.cash;
        }
    }
    if all != 4 {
        faults.push(format!("{all} Cash markers, not 4"));
    }
    faults
}

/// The Cash of each holder in `space`, sorted, with the piece that holds it.
fn cash(played: &Match, space: &str) -> Vec<String> {
    let space = at(played, space);
    let holder = |held: &CashHolder| {
        format!(
            "{} {:?} {:?} {}",
            held.faction.name(),
            held.kind,
            held.state,
            held.cash
        )
    };
    let mut found: Vec<String> = space.cash.iter().map(holder).collect();
    found.sort();
    found
}

/// Government replaces a Troop holding 1 Cash with a Base (R 3.2.1), and before it answers where
/// that Cash goes it transfers the same Cash to Directorio (R 1.5.1, 4.5.2). The Troop now holds
/// none, so the exchange takes nobody's Cash: the 2 and the 1 of the other Troops stay with them.
#[test]
fn a_transfer_while_train_replaces_a_holder_leaves_the_other_holders_their_cash() {
    let start = board(
        &[5, 40],
        &[(
            "santiago",
            0,
            &[
                (Government, Troops, Ordinary, 3),
                (Government, Police, Ordinary, 1),
                (Directorio, Guerrilla, Underground, 1),
            ],
        )],
    );
    let held = [(TROOP, 1), (TROOP, 2), (TROOP, 1)];
    let mut played = playing(holding(start, "santiago", &held));
    played.play(&[
        "government:train",
        "train:select:santiago",
        "train:place:confirm",
        "train:followup:base",
        "train:base:space:santiago",
        "train:base:mix:1t1p:h:t1",
        "cash-transfer:santiago:government:troops:1:to:directorio:underground",
        "train:base:commit",
    ]);
    assert_eq!(
        cash(&played, "santiago"),
        [
            "Directorio Guerrilla Underground 1",
            "Government Troops Ordinary 1",
            "Government Troops Ordinary 2",
        ]
    );
    assert_eq!(played.now().cash_available, 0);
}

/// A faction's Underground and Active Guerrilla.
fn hidden(faction: Faction) -> Piece {
    (faction, Guerrilla, Underground)
}

fn turned(faction: Faction) -> Piece {
    (faction, Guerrilla, Active)
}

/// How many pieces alike `piece` `space` has.
fn count(space: &Space, piece: Piece) -> u8 {
    let alike = space.pieces.iter().filter(|group| group.piece() == piece);
    alike.map(|group| group.count).sum()
}

/// Every choice that starts with `start`, with its label.
fn rows(played: &Match, start: &str) -> Vec<(String, String)> {
    let choices = played.now().choices.iter();
    let supported = choices.filter(|c| c.supported && c.action().starts_with(start));
    supported
        .map(|c| (c.action().to_owned(), c.label.clone()))
        .collect()
}

/// Terror Activates 1 Underground Guerrilla of the faction's own (R 3.3.4), and the executing
/// faction picks which (R 3.1): here one without Cash, one holding 2 or one holding 1. The Cash
/// stays with its Guerrilla.
#[test]
fn each_faction_picks_the_guerrilla_that_terror_activates_and_cash_stays_with_it() {
    for (card, opens, faction, ways) in [
        (14, "terror", M26, &[":opposition", ":neutral"][..]),
        (26, "directorio:terror", Directorio, &[""][..]),
        (38, "syndicate:terror", Syndicate, &[""][..]),
    ] {
        let start = || {
            let start = board(
                &[card, 5],
                &[("havana", 0, &[(faction, Guerrilla, Underground, 3)])],
            );
            let held = [(hidden(faction), 2), (hidden(faction), 1)];
            playing(holding(start, "havana", &held))
        };
        let name = faction.name();
        for way in ways {
            let picks = [
                ("", "no Cash", ["Underground 1", "Underground 2"]),
                (":holder:1", "holding 2 Cash", ["Active 2", "Underground 1"]),
                (":holder:2", "holding 1 Cash", ["Active 1", "Underground 2"]),
            ];
            let mut played = start();
            played.play(&[opens]);
            let offered = rows(&played, &format!("terror:havana{way}"));
            assert_eq!(offered.len(), 3, "{offered:?}");
            for (pick, words, left) in picks {
                let action = format!("terror:havana{way}{pick}");
                let row = offered.iter().find(|(id, _)| *id == action);
                let (_, label) = row.unwrap_or_else(|| panic!("{action} in {offered:?}"));
                assert!(label.ends_with(&format!(" · {words}")), "{label}");
                let mut played = start();
                played.play(&[opens, &action]);
                let left = left.map(|held| format!("{name} Guerrilla {held}"));
                assert_eq!(cash(&played, "havana"), left, "{action}");
                assert_eq!(count(at(&played, "havana"), turned(faction)), 1);
                assert_eq!(count(at(&played, "havana"), hidden(faction)), 2);
            }
        }
    }
}

/// Where every Guerrilla that Terror could Activate is alike, there is nothing to pick: the choice
/// keeps its plain id and the Cash still stays with the Guerrilla that turns.
#[test]
fn terror_asks_for_no_pick_where_the_guerrillas_are_alike() {
    for (guerrillas, held, left) in [
        (1, &[2][..], &["Active 2"][..]),
        (2, &[1, 1], &["Active 1", "Underground 1"]),
    ] {
        let pieces = [(Directorio, Guerrilla, Underground, guerrillas)];
        let start = board(&[26, 5], &[("havana", 0, &pieces)]);
        let held: Vec<_> = held.iter().map(|&n| (hidden(Directorio), n)).collect();
        let mut played = playing(holding(start, "havana", &held));
        played.play(&["directorio:terror"]);
        let plain = ("terror:havana".to_owned(), "Terror · Havana".to_owned());
        assert_eq!(rows(&played, "terror:havana"), [plain]);
        played.play(&["terror:havana"]);
        let left: Vec<_> = left
            .iter()
            .map(|held| format!("Directorio Guerrilla {held}"))
            .collect();
        assert_eq!(cash(&played, "havana"), left);
    }
}

/// Ambush Activates only 1 Underground Guerrilla (R 4.3.2, 4.4.2), so its faction picks it as it
/// does for Terror; an Attack by a roll Activates them all (R 3.3.3) with whatever they hold.
#[test]
fn ambush_activates_the_guerrilla_picked_and_a_roll_every_one_each_with_its_cash() {
    for (card, opens, faction) in [(14, "attack", M26), (26, "directorio:attack", Directorio)] {
        let start = || {
            let pieces = [
                (faction, Guerrilla, Underground, 3),
                (Government, Police, Ordinary, 1),
            ];
            let start = board(&[card, 5], &[("havana", 0, &pieces)]);
            let held = [(hidden(faction), 2), (hidden(faction), 1)];
            let mut played = playing(holding(start, "havana", &held));
            played.play(&[opens, "attack:havana"]);
            played
        };
        let played = start();
        let pick = |id: &str, words: &str| {
            let label = format!("Ambush · Guerrilla {words}");
            (format!("attack:ambush{id}"), label)
        };
        assert_eq!(
            rows(&played, "attack:ambush"),
            [
                pick("", "with no Cash"),
                pick(":holder:1", "holding 2 Cash"),
                pick(":holder:2", "holding 1 Cash"),
            ]
        );
        for (action, left, active, turns) in [
            ("attack:ambush", ["Underground 1", "Underground 2"], 1, 0),
            (
                "attack:ambush:holder:1",
                ["Active 2", "Underground 1"],
                1,
                2,
            ),
            (
                "attack:ambush:holder:2",
                ["Active 1", "Underground 2"],
                1,
                1,
            ),
            ("attack:roll", ["Active 1", "Active 2"], 3, 0),
        ] {
            let mut played = start();
            // Ambush's briefing says what Cash turns with its Guerrilla. A roll has no preview.
            let choices = &played.now().choices;
            let choice = choices.iter().find(|choice| choice.action() == action);
            let notes = choice.unwrap().rule_notes.join(" ");
            let told = notes.contains(&format!("{turns} Cash turns Active with "));
            assert_eq!(told, turns > 0, "{action}: {notes}");
            played.play(&[action]);
            let left = left.map(|held| format!("{} Guerrilla {held}", faction.name()));
            assert_eq!(cash(&played, "havana"), left, "{action}");
            assert_eq!(count(at(&played, "havana"), turned(faction)), active);
        }
    }
}

/// Garrison and Sweep Activate Guerrillas in a space that awaits it (R 3.2.2, 3.2.3), and
/// Government picks which of a faction's (R 3.1). With 1 cube in Santiago or on the road there, and
/// 3 Underground 26July Guerrillas, of which one holds 2 Cash and another 1, it has three picks.
/// `none` turns no Guerrilla.
#[test]
fn government_picks_the_guerrillas_that_garrison_and_sweep_activate_with_their_cash() {
    const EC: &str = "ec-oriente-sierra";
    for (space, step, opens) in [
        (
            EC,
            "garrison",
            &["government:garrison", "garrison:commit-moves"][..],
        ),
        (
            "santiago",
            "sweep",
            &[
                "government:sweep",
                "sweep:dest:add:santiago",
                "sweep:commit",
            ],
        ),
    ] {
        let start = || {
            let pieces = [
                (Government, Police, Ordinary, 1),
                (M26, Guerrilla, Underground, 3),
            ];
            let start = board(&[5, 40], &[(space, 0, &pieces)]);
            let mut played = playing(holding(start, space, &[(hidden(M26), 2), (hidden(M26), 1)]));
            played.play(opens);
            played
        };
        let prefix = format!("{step}:activate:{space}:");
        let picks = [
            ("m26=1", "no Cash", ["Underground 1", "Underground 2"]),
            (
                "m26=1:holders:m26:1",
                "holding 2 Cash",
                ["Active 2", "Underground 1"],
            ),
            (
                "m26=1:holders:m26:2",
                "holding 1 Cash",
                ["Active 1", "Underground 2"],
            ),
        ];
        let mut offered = rows(&start(), &prefix);
        let none = offered.pop().unwrap();
        assert_eq!(none.0, format!("{prefix}none"));
        let expected = picks.map(|(id, words, _)| {
            (
                format!("{prefix}{id}"),
                format!("Activate 1 26July · {words}"),
            )
        });
        assert_eq!(offered, expected);
        for (id, _, left) in picks {
            let mut played = start();
            played.play(&[&format!("{prefix}{id}")]);
            let left = left.map(|held| format!("26July Guerrilla {held}"));
            assert_eq!(cash(&played, space), left, "{id}");
            assert_eq!(count(at(&played, space), turned(M26)), 1);
            assert_eq!(count(at(&played, space), hidden(M26)), 2);
        }
    }
}

/// With 2 cubes in Santiago, Sweep turns 2 of 3 Guerrillas of which two hold Cash, so one or both
/// of the holders turn; and where it has cubes for every Guerrilla there is nothing to pick.
#[test]
fn an_activation_of_several_guerrillas_names_the_holders_among_them() {
    let start = |police: u8| {
        let pieces = [
            (Government, Police, Ordinary, police),
            (M26, Guerrilla, Underground, 3),
        ];
        let start = board(&[5, 40], &[("santiago", 0, &pieces)]);
        let held = [(hidden(M26), 2), (hidden(M26), 1)];
        let mut played = playing(holding(start, "santiago", &held));
        played.play(&[
            "government:sweep",
            "sweep:dest:add:santiago",
            "sweep:commit",
        ]);
        played
    };
    let row = |id: &str, label: &str| {
        (
            format!("sweep:activate:santiago:{id}"),
            format!("Activate {label}"),
        )
    };
    let none = (
        "sweep:activate:santiago:none".to_owned(),
        "Ignore all factions · Activate none".to_owned(),
    );
    let two = start(2);
    assert_eq!(
        rows(&two, "sweep:activate:"),
        [
            row(
                "m26=2:holders:m26:1",
                "2 26July · holding 2 Cash, 1 no Cash"
            ),
            row(
                "m26=2:holders:m26:2",
                "2 26July · holding 1 Cash, 1 no Cash"
            ),
            row(
                "m26=2:holders:m26:1,m26:2",
                "2 26July · holding 2 and 1 Cash"
            ),
            none.clone(),
        ]
    );
    let mut both = start(2);
    both.play(&["sweep:activate:santiago:m26=2:holders:m26:1,m26:2"]);
    assert_eq!(
        cash(&both, "santiago"),
        ["26July Guerrilla Active 1", "26July Guerrilla Active 2"]
    );
    let mut every = start(3);
    assert_eq!(
        rows(&every, "sweep:activate:"),
        [row("m26=3", "3 26July"), none]
    );
    every.play(&["sweep:activate:santiago:m26=3"]);
    assert_eq!(cash(&every, "santiago"), cash(&both, "santiago"));
}

/// Bribe flips up to 2 Guerrillas (R 4.5.4) and Syndicate picks which, here among one without Cash,
/// one holding 2 and two holding 1 each. The Cash stays with its Guerrilla and its owner.
#[test]
fn syndicate_picks_the_guerrillas_that_bribe_flips_and_their_cash_stays_with_them() {
    let start = || {
        let start = board(
            &[38, 5],
            &[
                ("havana", 0, &[(Syndicate, Guerrilla, Underground, 1)]),
                ("santiago", 0, &[(M26, Guerrilla, Active, 4)]),
            ],
        );
        let held = [(turned(M26), 1), (turned(M26), 2), (turned(M26), 1)];
        let mut played = playing(holding(start, "santiago", &held));
        played.play(&["syndicate:terror", "bribe"]);
        played
    };
    let row = |id: &str, words: &str| {
        (
            format!("bribe:flip:santiago:26july-active{id}"),
            format!("Flip 1 Active 26July Guerrilla · {words}"),
        )
    };
    assert_eq!(
        rows(&start(), "bribe:flip:santiago:"),
        [
            row("", "no Cash"),
            row(":cash:1", "holding 1 Cash"),
            row(":cash:2", "holding 2 Cash"),
        ]
    );
    for (picks, left) in [
        (["", ":cash:2"], ["Active 1", "Active 1", "Underground 2"]),
        (
            [":cash:1", ":cash:1"],
            ["Active 2", "Underground 1", "Underground 1"],
        ),
        (
            [":cash:1", ":cash:2"],
            ["Active 1", "Underground 1", "Underground 2"],
        ),
    ] {
        let mut played = start();
        for pick in picks {
            played.play(&[&row(pick, "").0]);
        }
        played.play(&["bribe:commit"]);
        let left = left.map(|held| format!("26July Guerrilla {held}"));
        assert_eq!(cash(&played, "santiago"), left, "{picks:?}");
        assert_eq!(count(at(&played, "santiago"), hidden(M26)), 2);
        assert_eq!(count(at(&played, "santiago"), turned(M26)), 2);
    }
}

/// Syndicate's one Guerrilla is Active and holds 2 Cash. Bribe flips it (R 4.5.4) and Terror then
/// Activates it again (R 3.3.4), and the Cash stays with it both times.
#[test]
fn a_guerrilla_holding_cash_flips_by_bribe_and_then_commits_terror() {
    let pieces = [(Syndicate, Guerrilla, Active, 1)];
    let start = board(&[38, 5], &[("havana", 0, &pieces)]);
    let mut played = playing(holding(start, "havana", &[(turned(Syndicate), 2)]));
    played.play(&[
        "syndicate:terror",
        "bribe",
        "bribe:flip:havana:syndicate-active:cash:2",
        "bribe:commit",
    ]);
    assert_eq!(
        cash(&played, "havana"),
        ["Syndicate Guerrilla Underground 2"]
    );
    played.play(&["terror:havana"]);
    assert_eq!(cash(&played, "havana"), ["Syndicate Guerrilla Active 2"]);
}

/// The paid Rally's Base replaces 2 Guerrillas (R 3.3.1), and 26July transfers Cash there before
/// it says where the Cash of the one it picked goes. Giving away another holder's Cash leaves the
/// pick as it was, the one with 2; giving away that Guerrilla's own Cash leaves it nothing to hand
/// over.
#[test]
fn a_transfer_while_rally_replaces_a_holder_keeps_the_guerrilla_picked() {
    let start = || {
        let pieces = [
            (M26, Guerrilla, Underground, 4),
            (Directorio, Guerrilla, Underground, 1),
        ];
        let start = board(&[14, 5], &[("santiago", 0, &pieces)]);
        let held = [(hidden(M26), 1), (hidden(M26), 2), (hidden(M26), 1)];
        let mut played = playing(holding(start, "santiago", &held));
        played.play(&["rally", "paid-rally:santiago:base:2:holders:underground:2"]);
        played
    };
    for (transfer, then, left, available) in [
        (
            1,
            &["paid-rally:exchange:cash:1:available"][..],
            &["26July 1", "Directorio 1"][..],
            2,
        ),
        (2, &[], &["26July 1", "26July 1", "Directorio 2"], 0),
    ] {
        let mut played = start();
        played.play(&[&format!(
            "cash-transfer:santiago:26july:underground:{transfer}:to:directorio:underground"
        )]);
        played.play(then);
        played.play(&["paid-rally:exchange:commit"]);
        let left: Vec<_> = left
            .iter()
            .map(|held| held.replace(' ', " Guerrilla Underground "))
            .collect();
        assert_eq!(cash(&played, "santiago"), left);
        assert_eq!(played.now().cash_available, available);
        assert_eq!(count(at(&played, "santiago"), (M26, Base, Ordinary)), 1);
        assert_eq!(count(at(&played, "santiago"), hidden(M26)), 2);
    }
}

/// A Base replaces 2 pieces (R 3.2.1, 3.3.1), and there is one choice for each pair that leaves
/// another position: which of two pieces with equal Cash returns is no choice, and a pair has no
/// order. Of the 5 here 2 hold no Cash, two hold 1 and one holds 2.
#[test]
fn a_base_exchange_is_offered_once_for_each_pair_that_leaves_another_position() {
    let offered = |played: &Match, start: &str| {
        let mut ids: Vec<_> = (rows(played, start).into_iter())
            .map(|(id, _)| id.replacen(start, "", 1))
            .collect();
        ids.sort();
        ids
    };
    let pieces = [(Government, Troops, Ordinary, 5)];
    let start = board(&[5, 40], &[("santiago", 0, &pieces)]);
    let mut played = playing(holding(
        start,
        "santiago",
        &[(TROOP, 1), (TROOP, 1), (TROOP, 2)],
    ));
    played.play(&[
        "government:train",
        "train:select:santiago",
        "train:place:confirm",
        "train:followup:base",
        "train:base:space:santiago",
    ]);
    assert_eq!(
        offered(&played, "train:base:mix:2t"),
        ["", ":h:t1", ":h:t1-t2", ":h:t1-t3", ":h:t3"]
    );
    let first = rows(&played, "train:base:mix:2t:h:t1").remove(0);
    assert_eq!(first.1, "1 Troop + Troop (1 Cash)");

    let pieces = [(M26, Guerrilla, Underground, 5)];
    let start = board(&[14, 5], &[("santiago", 0, &pieces)]);
    let held = [(hidden(M26), 1), (hidden(M26), 1), (hidden(M26), 2)];
    let mut played = playing(holding(start, "santiago", &held));
    played.play(&["rally"]);
    assert_eq!(
        offered(&played, "paid-rally:santiago:base:2"),
        [
            "",
            ":holders:underground:1",
            ":holders:underground:1,underground:2",
            ":holders:underground:1,underground:3",
            ":holders:underground:3",
        ]
    );
}

/// Every Guerrilla of a group turns with its Cash where 26July's Rally turns them all Underground
/// (R 3.3.1) and where card 17's shaded Event turns them all Active.
#[test]
fn cash_stays_with_every_guerrilla_that_a_whole_group_s_turn_turns() {
    let base = (M26, Base, Ordinary, 1);
    for (card, from, to, actions) in [
        (
            14,
            Active,
            "Underground",
            &["rally", "paid-rally:santiago:flip:3"][..],
        ),
        (
            17,
            Underground,
            "Active",
            &["event:shaded", "resolve-shaded"],
        ),
    ] {
        let start = board(
            &[card, 5],
            &[("santiago", 0, &[(M26, Guerrilla, from, 3), base])],
        );
        let holder = (M26, Guerrilla, from);
        let mut played = playing(holding(start, "santiago", &[(holder, 2), (holder, 1)]));
        played.play(actions);
        let left = [1, 2].map(|held| format!("26July Guerrilla {to} {held}"));
        assert_eq!(cash(&played, "santiago"), left);
        assert_eq!(count(at(&played, "santiago"), holder), 0);
    }
}

/// 26July has planned to March 2 Guerrillas without Cash out of Santiago when it returns the third,
/// which holds 2 of the four markers (R 1.4.1). Its Cash goes where 26July says (R 4.5.2), and March
/// goes on.
#[test]
fn returning_a_holder_in_the_middle_of_march_moves_its_cash_and_march_goes_on() {
    let start = || {
        let pieces = [(M26, Guerrilla, Underground, 3)];
        let start = board(&[14, 5], &[("santiago", 0, &pieces)]);
        let mut played = playing(holding(start, "santiago", &[(hidden(M26), 2)]));
        played.play(&[
            "march",
            "march:origin:santiago",
            "march:destination:sierra-maestra",
            "march:quantity:0:2",
            "march:group:2:0",
            "remove",
        ]);
        played
    };
    let gives = "remove:santiago:underground:1:holder:1:cash:";
    for (to, left, available, moves) in [
        ("available", &[][..], 4, 2),
        (
            "26july:underground",
            &["26July Guerrilla Underground 2"],
            2,
            1,
        ),
    ] {
        let mut played = start();
        let was = count(at(&played, "sierra-maestra"), hidden(M26));
        played.play(&[&format!("{gives}{to}"), "done-removal"]);
        assert_eq!(cash(&played, "santiago"), left);
        assert_eq!(played.now().cash_available, available);
        played.play(&["march:origin:santiago", "march:destination:sierra-maestra"]);
        if moves == 1 {
            played.play(&["march:quantity:0:1"]);
        }
        played.play(&[&format!("march:group:{moves}:0"), "march:finish"]);
        assert_eq!(cash(&played, "santiago"), left);
        assert_eq!(
            count(at(&played, "sierra-maestra"), hidden(M26)),
            was + moves
        );
    }
}

/// Whatever Operation a faction is in the middle of, its owner may return a piece that holds Cash
/// or hand the Cash over, again and again: every marker stays in play and somebody can go on.
#[test]
fn returning_holders_part_way_through_any_operation_keeps_every_marker() {
    const WALKS: u64 = 8;
    let operations: [(Faction, u8, &[&str]); 5] = [
        (Government, 5, &["train", "garrison", "sweep", "assault"]),
        (M26, 14, &["rally", "march", "attack", "terror"]),
        (Directorio, 26, &["rally", "march", "attack", "terror"]),
        (Syndicate, 38, &["rally", "march", "terror", "construct"]),
        // *Alberto Bayo*'s free Rally.
        (M26, 17, &["event:unshaded"]),
    ];
    let walks: Vec<_> = operations
        .iter()
        .flat_map(|&(faction, card, names)| names.iter().map(move |name| (faction, card, *name)))
        .flat_map(|operation| (0..WALKS).map(move |seed| (operation, seed)))
        .collect();
    let returned = explore::parallel(&walks, |_, &((faction, card, name), seed)| {
        let mixed: Vec<_> = [M26, Directorio, Syndicate]
            .into_iter()
            .flat_map(|f| [(f, Guerrilla, Underground, 2), (f, Guerrilla, Active, 1)])
            .chain([
                (Government, Troops, Ordinary, 2),
                (Government, Police, Ordinary, 2),
            ])
            .chain([(Syndicate, Casino, Open, 1)])
            .chain((card == 17).then_some((M26, Base, Ordinary, 1)))
            .collect();
        let spaces = ["havana", "las-villas"];
        let start = board(&[card, 40], &spaces.map(|space| (space, 0, &mixed[..])));
        let [one, other] = match faction {
            Government => [TROOP, (Government, Police, Ordinary)],
            _ => [hidden(faction), turned(faction)],
        };
        // One holder of each group in both spaces, or two of a group that hold different Cash.
        let held = match seed % 2 {
            0 => [[(one, 1), (other, 1)]; 2],
            _ => [[(one, 2), (one, 1)], [(other, 1), (other, 0)]],
        };
        let start = spaces
            .iter()
            .zip(&held)
            .fold(start, |start, (space, held)| {
                let held = held.iter().copied().filter(|(_, cash)| *cash > 0);
                holding(start, space, &held.collect::<Vec<_>>())
            });
        let mut played = playing(start);
        let opens = match faction {
            M26 => name.to_owned(),
            _ => format!("{}:{name}", faction.slug()),
        };
        played.play(&[&opens]);
        let mut picks = Picks(seed);
        let (mut begun, mut returned) = (false, 0);
        for _ in 0..30 {
            let holder =
                |action: &str| action.starts_with("remove:") && action.contains(":holder:");
            let any = |picks: &mut Picks, keep: &dyn Fn(&str) -> bool| {
                explore::pick_any_of(played.now(), picks, keep)
            };
            let first = match picks.below(4) {
                _ if !begun => None,
                0 => any(&mut picks, &|action| action.starts_with("cash-transfer:")),
                _ => any(&mut picks, &holder).or_else(|| any(&mut picks, &|a| a == "remove")),
            };
            let action = first.or_else(|| {
                any(&mut picks, &|action| {
                    action != "back-to-choice" && !action.starts_with("give:")
                })
            });
            let action = action.unwrap_or_else(|| panic!("{opens} {seed}: nobody can go on"));
            begun |= [name, "paid-rally:", "rally:"]
                .iter()
                .any(|begins| action.starts_with(begins));
            returned += u32::from(holder(&action));
            played.play(&[&action]);
            let faults = cash_faults(played.now());
            assert!(faults.is_empty(), "{opens} {seed}, {action}: {faults:?}");
            if played.now().executing != Some(faction) {
                break;
            }
        }
        returned
    });
    for (of, returned) in walks
        .chunks(WALKS as usize)
        .zip(returned.chunks(WALKS as usize))
    {
        let ((faction, _, name), _) = of[0];
        let returned: u32 = returned.iter().sum();
        assert!(
            returned >= 4,
            "{faction:?}'s {name}: {returned} holders returned"
        );
    }
}

const CASINO: (Faction, Kind, State, u8) = (Syndicate, Casino, Open, 1);

/// Syndicate has chosen Cash for Profit to remove when it hands the Cash of its first holder to a
/// Troop (R 4.5.2). What it chose of that Cash is no longer its own. What it chose of the other
/// holder's stays chosen, though that Guerrilla is now the first holder. Profit removes it for
/// +3 Resources (R 4.5.1).
#[test]
fn a_transfer_while_profit_closes_keeps_what_was_chosen_of_other_holders() {
    let pieces = [
        (Syndicate, Guerrilla, Underground, 2),
        (Government, Troops, Ordinary, 1),
        CASINO,
    ];
    let first = ["1:1", "1:2"].map(|n| format!("profit:close:havana:cash:underground:{n}"));
    let second = ["2:1"].map(|n| format!("profit:close:havana:cash:underground:{n}"));
    for (chosen, then) in [
        (&first[..], &first[..1]),
        (&second[..], &[]),
        (&[first[0].clone(), second[0].clone()][..], &[]),
    ] {
        let start = board(&[38, 40], &[("havana", 0, &pieces)]);
        let held = [(hidden(Syndicate), 2), (hidden(Syndicate), 1)];
        let mut played = playing(holding(start, "havana", &held));
        played.play(&["syndicate:rally", "profit", "profit:side:close"]);
        let play = |played: &mut Match, actions: &[String]| {
            let actions: Vec<&str> = actions.iter().map(String::as_str).collect();
            played.play(&actions);
        };
        play(&mut played, chosen);
        let had = played.now().resources[Syndicate.index()];
        played.play(&["cash-transfer:havana:syndicate:underground:1:to:government:troops"]);
        play(&mut played, then);
        played.play(&["profit:commit"]);
        assert_eq!(cash(&played, "havana"), ["Government Troops Ordinary 2"]);
        assert_eq!(played.now().cash_available, 2, "{chosen:?}");
        assert_eq!(played.now().resources[Syndicate.index()], had + 3);
    }
}

/// Syndicate has chosen the Troop holding 1 Cash for Profit's marker when Government hands that
/// Cash to its Police (R 4.5.2). The marker goes to the chosen Troop, which holds none now, and not
/// to the one holding 2 that is the first holder since.
#[test]
fn a_transfer_while_profit_places_keeps_the_piece_that_was_chosen() {
    let pieces = [
        (Government, Troops, Ordinary, 2),
        (Government, Police, Ordinary, 1),
        CASINO,
    ];
    let start = board(&[38, 40], &[("havana", 0, &pieces)]);
    let mut played = playing(holding(start, "havana", &[(TROOP, 1), (TROOP, 2)]));
    played.play(&[
        "syndicate:rally",
        "profit",
        "profit:place:havana:government:troops:1",
        "cash-transfer:havana:government:troops:1:to:government:police",
        "profit:commit",
    ]);
    assert_eq!(
        cash(&played, "havana"),
        [
            "Government Police Ordinary 1",
            "Government Troops Ordinary 1",
            "Government Troops Ordinary 2",
        ]
    );
}

/// Bribe flips the Guerrilla that Syndicate chose, whatever Cash comes to it or goes from it before
/// the commit (R 4.5.2, 4.5.4).
#[test]
fn a_transfer_while_bribe_is_open_keeps_the_guerrilla_that_was_chosen() {
    let pieces = [
        (Syndicate, Guerrilla, Active, 1),
        (Directorio, Guerrilla, Underground, 1),
    ];
    for (holder, chosen, transfer, left) in [
        (
            turned(Syndicate),
            "bribe:flip:havana:syndicate-active:cash:2",
            "syndicate:active:1:to:directorio:underground",
            "Directorio Guerrilla Underground 2",
        ),
        (
            hidden(Directorio),
            "bribe:flip:havana:syndicate-active",
            "directorio:underground:1:to:syndicate:active",
            "Syndicate Guerrilla Underground 2",
        ),
    ] {
        let start = board(&[38, 40], &[("havana", 0, &pieces)]);
        let mut played = playing(holding(start, "havana", &[(holder, 2)]));
        played.play(&[
            "syndicate:rally",
            "bribe",
            chosen,
            &format!("cash-transfer:havana:{transfer}"),
            "bribe:commit",
        ]);
        assert_eq!(cash(&played, "havana"), [left]);
        assert_eq!(count(at(&played, "havana"), hidden(Syndicate)), 1);
    }
}

/// While 26July's free Rally asks where a holder's Cash goes, the map says that its other Base space
/// waits, and a piece that the Event's executor would return is not called 26July's to choose for:
/// here Directorio plays the Event and returns the Guerrilla that would take the Cash.
#[test]
fn the_free_rally_s_open_exchange_is_named_on_the_map_and_to_the_event_s_executor() {
    let base = (M26, Base, Ordinary, 1);
    let pieces = [
        base,
        (M26, Guerrilla, Underground, 2),
        (Directorio, Guerrilla, Underground, 1),
    ];
    let start = board(
        &[17, 40],
        &[("sierra-maestra", 0, &pieces), ("oriente", 0, &[base])],
    );
    let mut played = playing(holding(start, "sierra-maestra", &[(hidden(M26), 1)]));
    played.play(&[
        "pass",
        "event:unshaded",
        "rally:beneficiary:26july",
        "rally:sierra-maestra:base:2:holders:underground:1",
    ]);
    let reason = |played: &Match, id: &str| {
        let mut reasons = played.now().space_reasons.iter();
        reasons
            .find(|reason| reason.space == id)
            .unwrap()
            .reason
            .clone()
    };
    assert_eq!(
        reason(&played, "sierra-maestra"),
        "Choose Cash destination."
    );
    assert_eq!(reason(&played, "oriente"), "Pending exchange open.");
    played.play(&[
        "rally:exchange:cash:1:directorio:underground",
        "executor:remove",
    ]);
    let mut choices = played.now().choices.iter();
    let returns = choices.find(|c| c.action() == "remove:sierra-maestra:underground:1");
    let notes = &returns.unwrap().preview.as_ref().unwrap().notes;
    let named = "After Done, 26July's chosen Cash destination for its pending Base exchange in Sierra Maestra will be obsolete and must be replaced or cancelled.";
    assert!(notes.iter().any(|note| note == named), "{notes:?}");
}

/// This build lets Bribe remove no piece that holds Cash (local policy, until #805). Where the piece
/// that Syndicate chose to remove receives some, the commit is refused, and no second piece would
/// help. Clearing the selection does, and so does moving the Cash on.
#[test]
fn a_transfer_to_the_piece_that_bribe_would_remove_asks_to_clear_the_selection() {
    let pieces = [
        (Syndicate, Guerrilla, Active, 1),
        (Government, Troops, Ordinary, 1),
        (Government, Police, Ordinary, 1),
    ];
    let start = board(&[38, 40], &[("havana", 0, &pieces)]);
    let police = (Government, Police, Ordinary);
    let mut played = playing(holding(start, "havana", &[(police, 1)]));
    played.play(&[
        "syndicate:rally",
        "bribe",
        "bribe:remove:havana:troops",
        "cash-transfer:havana:government:police:1:to:government:troops",
    ]);
    let mut choices = played.now().choices.iter();
    let commit = choices.find(|c| c.action() == "bribe:commit").unwrap();
    assert!(!commit.supported);
    let ways_on = [
        "Clear Bribe's selection",
        "Government transfers its Cash there",
    ];
    assert_eq!(commit.remedies, ways_on);
    played.play(&["bribe:clear", "bribe:remove:havana:police", "bribe:commit"]);
    assert_eq!(cash(&played, "havana"), ["Government Troops Ordinary 1"]);
    assert_eq!(count(at(&played, "havana"), police), 0);
}

/// Bribe's briefing says what Cash each flip carries, once for each way that Guerrillas turn.
#[test]
fn bribe_says_what_cash_turns_with_the_guerrillas_it_flips() {
    let pieces = [
        (M26, Guerrilla, Underground, 2),
        (M26, Guerrilla, Active, 1),
    ];
    let hides = "1 Cash moves Underground with 26July's Guerrilla and stays 26July's (R 4.5.2).";
    let turns = |guerrillas: &str| {
        format!("2 Cash turns Active with 26July's {guerrillas} and stays 26July's (R 4.5.2).")
    };
    for (second, says) in [
        (
            "26july-active:cash:1",
            vec![turns("Guerrilla"), hides.to_owned()],
        ),
        ("26july-underground", vec![turns("Guerrillas")]),
    ] {
        let start = board(&[38, 40], &[("havana", 0, &pieces)]);
        let held = [(hidden(M26), 2), (turned(M26), 1)];
        let mut played = playing(holding(start, "havana", &held));
        played.play(&[
            "syndicate:rally",
            "bribe",
            "bribe:flip:havana:26july-underground:cash:2",
            &format!("bribe:flip:havana:{second}"),
        ]);
        let choices = &played.now().choices;
        let commit = choices.iter().find(|c| c.action() == "bribe:commit");
        let notes = &commit.unwrap().rule_notes;
        let said: Vec<_> = notes
            .iter()
            .filter(|note| note.contains(" Cash "))
            .collect();
        assert_eq!(said, says.iter().collect::<Vec<_>>());
    }
}

/// Two Guerrillas March past each other, and the one that leaves Santiago holds Cash. The board
/// afterwards would have a Guerrilla there to hold it, but R 4.5.2 has the Cash move with its own.
/// Until #802 carries it, March refuses the plan.
#[test]
fn march_does_not_leave_cash_to_a_guerrilla_that_takes_its_holder_s_place() {
    let one = [(M26, Guerrilla, Underground, 1)];
    let start = board(
        &[14, 5],
        &[("santiago", 0, &one), ("sierra-maestra", 0, &one)],
    );
    let mut played = playing(holding(start, "santiago", &[(hidden(M26), 2)]));
    played.play(&[
        "march",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:1:0",
        "march:origin:sierra-maestra",
        "march:destination:santiago",
        "march:group:1:0",
    ]);
    let choices = &played.now().choices;
    let finish = choices.iter().find(|c| c.action() == "march:finish");
    let finish = finish.unwrap();
    assert!(!finish.supported);
    assert!(
        finish.explanation.contains("holds Cash"),
        "{}",
        finish.explanation
    );
}

/// *Alberto Bayo*'s unshaded text lets 26July Rally free where it has a Base. It replaces 2
/// Guerrillas with a second Base (R 3.3.1), and picks among those with and without Cash. Before the
/// Base is placed it says where the Cash of each holder that returns goes (R 4.5.2).
#[test]
fn the_free_rally_asks_where_the_cash_of_a_replaced_guerrilla_goes() {
    let pieces = [
        (M26, Base, Ordinary, 1),
        (M26, Guerrilla, Underground, 3),
        (Government, Troops, Ordinary, 1),
    ];
    let open = || {
        let start = board(&[17, 40], &[("sierra-maestra", 0, &pieces)]);
        let held = [(hidden(M26), 2), (hidden(M26), 1)];
        let mut played = playing(holding(start, "sierra-maestra", &held));
        played.play(&["event:unshaded", "rally:beneficiary:26july"]);
        played
    };
    let bases = |played: &Match| count(at(played, "sierra-maestra"), (M26, Base, Ordinary));
    let exchange = |k| format!("rally:sierra-maestra:base:2:holders:underground:{k}");

    // Only one of the three holds no Cash, so no 2 return without any.
    let played = open();
    let offered: Vec<_> = (played.now().choices.iter())
        .map(|choice| choice.action())
        .filter(|action| action.contains(":base:"))
        .collect();
    assert_eq!(
        offered,
        [exchange("1"), exchange("2"), exchange("1,underground:2")]
    );
    // Each row says what the two hold. The Cash's place is chosen on the map, and so is the space,
    // though it is the only one.
    let rows = rows(&played, "rally:sierra-maestra:base:");
    let labels: Vec<_> = rows.iter().map(|(_, label)| label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Replace 2 Underground with a Base · 2 Cash, no Cash",
            "Replace 2 Underground with a Base · 1 Cash, no Cash",
            "Replace 2 Underground with a Base · 2 Cash, 1 Cash",
        ]
    );
    let mut choices = played.now().choices.iter();
    assert!(choices.all(|c| !c.action().starts_with("rally:") || c.site.is_some()));

    // The Guerrilla holding 1 Cash returns with the one that holds none.
    let mut played = open();
    played.play(&[&exchange("2")]);
    assert_eq!(
        bases(&played),
        1,
        "nothing moves before the Cash has a place"
    );
    played.play(&[
        "rally:exchange:cash:1:government:troops",
        "rally:exchange:commit",
    ]);
    assert_eq!(bases(&played), 2);
    assert_eq!(
        cash(&played, "sierra-maestra"),
        [
            "26July Guerrilla Underground 2",
            "Government Troops Ordinary 1"
        ]
    );
    assert_eq!(played.now().resources, open().now().resources, "it is free");
    let event = &played.now().event;
    assert!(
        matches!(event, Some(EventProgress::Complete(_))),
        "{event:?}"
    );

    // Both holders return, and the Guerrilla that is left takes the Cash of the first.
    let mut played = open();
    played.play(&[
        &exchange("1,underground:2"),
        "rally:exchange:cash:1:26july:underground",
        "rally:exchange:rechoose",
        "rally:exchange:cash:1:26july:underground",
        "rally:exchange:cash:2:available",
        "rally:exchange:commit",
    ]);
    assert_eq!(
        cash(&played, "sierra-maestra"),
        ["26July Guerrilla Underground 2"]
    );
    assert_eq!(played.now().cash_available, 2);

    // A transfer meanwhile leaves the Guerrilla that was picked without Cash, and 26July may still
    // think again.
    let mut played = open();
    played.play(&[
        &exchange("1"),
        "cash-transfer:sierra-maestra:26july:underground:1:to:government:troops",
        "rally:exchange:cancel",
        &exchange("1"),
        "rally:exchange:cash:1:available",
        "rally:exchange:commit",
    ]);
    assert_eq!(
        cash(&played, "sierra-maestra"),
        ["Government Troops Ordinary 2"]
    );
    assert_eq!((bases(&played), played.now().cash_available), (2, 2));
}
