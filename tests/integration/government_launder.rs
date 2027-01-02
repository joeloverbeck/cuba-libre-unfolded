//! #806: Government Launders its own Cash inside its Operation (R 2.3.6, 4.5.2).
//! Expected results are worked by hand from the Living Rules and the rulings in
//! `docs/research/launder-and-cash-ransom.md`, never taken from the game's own output.
use super::{
    any_role::{count, offered},
    cash_removal::{assert_cash_clean, held_in, holding},
    explore,
    m26_march::{Prepared, board, playing},
    persistence::{record, reseal},
    random_play::Match,
    session::act,
};
use cuba_libre_unfolded::{
    CardActionKind, Faction, Game, Group, Kind, Operation, Start, State, TrainPhaseView,
    UsAlliance, faction_seats,
    reports::{Article, Reports},
    save::Session,
};

use Faction::*;
use Kind::*;
use State::*;

const TROOPS: (Faction, Kind, State) = (Government, Troops, Ordinary);

/// Card 1, where Government is 1st Eligible and a space costs 2 Resources at Firm US Alliance
/// (R 6.3.1).
fn havana_and_la_habana() -> Start {
    let start = board(
        &[1, 5],
        &[
            (
                "havana",
                0,
                &[
                    (Government, Troops, Ordinary, 4),
                    (Directorio, Guerrilla, Active, 1),
                ],
            ),
            ("la-habana", 0, &[(Syndicate, Guerrilla, Underground, 2)]),
        ],
    );
    holding(start, "havana", &[((Directorio, Guerrilla, Active), 1)])
}

fn resources(played: &Match) -> u8 {
    played.now().resources[Government.index()]
}

/// The decisions of [`an_assault_seizes_cash_launders_it_for_a_sweep_and_then_resumes`].
const RUHNKES_CASE: [&str; 15] = [
    "government:assault",
    "assault:havana:directorio",
    "launder",
    "government:sweep",
    "sweep:dest:add:la-habana",
    "sweep:move:la-habana",
    "sweep:origin:havana",
    "sweep:quantity:troops:add",
    "sweep:quantity:troops:add",
    "sweep:quantity:troops:add",
    "sweep:plan-move",
    "sweep:commit",
    "sweep:activate:la-habana:syndicate=2",
    "sweep:finish",
    "assault:la-habana:syndicate",
];

/// Every position of [`RUHNKES_CASE`], and then one whose Assault has paid for a space that the
/// Launder comes before.
pub(super) fn positions() -> Vec<Vec<Game>> {
    let case = || RUHNKES_CASE.into_iter();
    let ahead = case().take(2).chain(["launder:assault:la-habana"]);
    [case().collect::<Vec<_>>(), ahead.collect()]
        .into_iter()
        .map(|actions| {
            let mut game = havana_and_la_habana().game().unwrap();
            let mut positions = vec![game.clone()];
            for action in actions {
                explore::choose(&mut game, action);
                positions.push(game.clone());
            }
            positions
        })
        .collect()
}

/// Volko Ruhnke's case: "Assault in Havana, seizing the Cash, then Launder it to Sweep into La
/// Habana, and then finish the Assault there" (research page, Launder).
#[test]
fn an_assault_seizes_cash_launders_it_for_a_sweep_and_then_resumes() {
    let mut played = playing(havana_and_la_habana());
    let before = resources(&played);
    played.play(&["government:assault", "assault:havana:directorio"]);
    assert_eq!(
        held_in(&played, "havana"),
        [(Government, Troops, Ordinary, 1)]
    );
    assert_eq!(resources(&played), before - 2);

    assert!(offered(&played, "launder").supported);
    played.play(&["launder", "government:sweep"]);
    // The marker stays until the free Sweep's first effect.
    played.play(&[
        "sweep:dest:add:la-habana",
        "sweep:move:la-habana",
        "sweep:origin:havana",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
    ]);
    assert_eq!(
        held_in(&played, "havana"),
        [(Government, Troops, Ordinary, 1)]
    );
    assert_eq!(played.now().cash_available, 3);
    // The commit that takes it says so, before what the Sweep does.
    let on_commit: Vec<&str> = (offered(&played, "sweep:commit").on_commit().iter())
        .map(|item| item.text.as_str())
        .collect();
    assert_eq!(
        on_commit[0],
        "Launder · Havana: 1 Cash leaves Government's Troops for Available"
    );
    played.play(&["sweep:commit"]);
    assert_eq!(held_in(&played, "havana"), []);
    assert_eq!(held_in(&played, "la-habana"), []);
    assert_eq!(played.now().cash_available, 4);
    assert_eq!(resources(&played), before - 2, "the Sweep is free");
    played.play(&["sweep:activate:la-habana:syndicate=2", "sweep:finish"]);

    // The same Assault goes on: Havana stays resolved, and La Habana is open to it.
    let view = played.now();
    assert_eq!(view.owner, Government);
    assert!(
        view.choices
            .iter()
            .all(|c| !c.action().starts_with("assault:havana:"))
    );
    played.play(&["assault:la-habana:syndicate"]);
    assert_eq!(resources(&played), before - 4);
    assert_eq!(
        count(&played, "la-habana", (Syndicate, Guerrilla, Active)),
        0
    );
    assert_eq!(count(&played, "la-habana", TROOPS), 3);
    played.play(&["end-assault"]);

    // The track records the Assault alone, without a Special Activity (R 2.3.4, 2.3.6).
    let actions = &played.now().eligibility.card_actions;
    assert_eq!(actions.len(), 1);
    assert_eq!(
        actions[0].kind,
        CardActionKind::OperationOnly(Operation::Assault)
    );
    assert_cash_clean(played.now());
}

/// Card 1, where Government is 1st Eligible, with 2 Troops that hold 1 Cash in Havana beside an
/// Active Directorio Guerrilla, and `more` spaces.
fn with_cash_in_havana(more: &[Prepared]) -> Start {
    let mut spaces: Vec<Prepared> = vec![(
        "havana",
        0,
        &[
            (Government, Troops, Ordinary, 2),
            (Directorio, Guerrilla, Active, 1),
        ],
    )];
    spaces.extend(more);
    holding(board(&[1, 5], &spaces), "havana", &[(TROOPS, 1)])
}

/// Why `action` is listed and closed.
fn closed(played: &Match, action: &str) -> String {
    let row = offered(played, action);
    assert!(!row.supported, "{action} is open");
    row.explanation.to_string()
}

fn is_offered(played: &Match, action: &str) -> bool {
    played
        .now()
        .choices
        .iter()
        .any(|c| c.action() == action && c.supported)
}

/// R 2.3.6: "pays Resources to execute an Operation ... but executes no Special Activity", "a
/// Cash marker that it owns", and "A Faction may only benefit from 1 such Cash marker per card".
#[test]
fn a_closed_launder_gives_the_one_reason_that_closes_it() {
    let mut played = playing(with_cash_in_havana(&[(
        "la-habana",
        0,
        &[(Government, Troops, Ordinary, 4)],
    )]));
    played.play(&["government:assault"]);
    assert_eq!(
        closed(&played, "launder"),
        "Government has paid nothing for Assault yet (R 2.3.6, 4.5.2)."
    );
    played.play(&["assault:havana:directorio"]);
    assert!(offered(&played, "launder").supported);
    played.play(&["launder", "government:sweep"]);
    assert!(closed(&played, "launder").contains("leads to no second Launder"));
    for activity in ["transport", "air-strike", "reprisal"] {
        assert!(
            !is_offered(&played, activity),
            "{activity} in the free Operation"
        );
    }
    played.play(&["sweep:dest:add:la-habana", "sweep:commit", "sweep:finish"]);
    assert!(closed(&played, "launder").contains("already used Launder on this card"));
    for activity in ["transport", "air-strike", "reprisal"] {
        assert!(
            closed(&played, activity).contains("has used Launder"),
            "{activity}"
        );
    }

    // A Special Activity closes it, whenever it came.
    let mut transported = playing(with_cash_in_havana(&[(
        "la-habana",
        0,
        &[(Government, Troops, Ordinary, 4)],
    )]));
    transported.play(&[
        "government:assault",
        "assault:havana:directorio",
        "transport",
    ]);
    transported.play(&["transport:origin:camaguey-city"]);
    let mut moves = transported
        .now()
        .choices
        .iter()
        .map(|c| c.action().to_owned());
    let to = moves.find(|a| a.starts_with("transport:move:")).unwrap();
    transported.play(&[&to]);
    assert!(closed(&transported, "launder").contains("has used Transport"));

    // No faction owns Cash.
    let bare = board(
        &[1, 5],
        &[(
            "havana",
            0,
            &[
                (Government, Troops, Ordinary, 2),
                (Directorio, Guerrilla, Active, 1),
            ],
        )],
    );
    let mut bare = playing(bare);
    bare.play(&["government:assault", "assault:havana:directorio"]);
    assert!(closed(&bare, "launder").contains("No piece on the map holds Cash"));
}

/// "Or after paying a space and before resolving it" (Ariander, research page): the payment and
/// the Assault are two steps while a Launder is possible, and one while it is not.
#[test]
fn an_assault_pays_for_a_space_launders_and_then_resolves_it() {
    let mut played = playing(with_cash_in_havana(&[(
        "la-habana",
        0,
        &[(Government, Troops, Ordinary, 3)],
    )]));
    let before = resources(&played);
    played.play(&["government:assault"]);
    // Where the commit's list names only the payment, the row still says what a Launder does.
    let row = (played.now().choices.iter()).find(|c| c.action() == "launder:assault:havana");
    let said = row.unwrap().rule_notes.join(" ");
    assert!(said.contains("free Limited Operation"), "{said}");
    assert!(said.contains("No Special Activity"), "{said}");
    played.play(&["launder:assault:havana"]);
    assert_eq!(resources(&played), before - 2);
    assert_eq!(
        count(&played, "havana", (Directorio, Guerrilla, Active)),
        1,
        "not resolved yet"
    );
    // Without the Launder, the paid space is still to be Assaulted, and no other before it.
    played.play(&["launder:back"]);
    assert!(closed(&played, "end-assault").contains("Havana"));
    let mut plans = played.now().choices.iter().map(|c| c.action());
    assert!(!plans.any(|a| a.starts_with("assault:la-habana:")));
    played.play(&["launder"]);
    // A free Garrison brings 3 more Troops first.
    played.play(&[
        "government:garrison",
        "garrison:origin:la-habana",
        "garrison:destination:havana",
        "garrison:quantity:troops:add",
        "garrison:quantity:troops:add",
        "garrison:quantity:troops:add",
        "garrison:plan-move",
        "garrison:commit-moves",
        "garrison:finish",
    ]);
    assert_eq!(count(&played, "havana", TROOPS), 5);
    assert_eq!(held_in(&played, "havana"), []);
    played.play(&["assault:havana:directorio"]);
    assert_eq!(resources(&played), before - 2, "paid once");
    assert_eq!(count(&played, "havana", (Directorio, Guerrilla, Active)), 0);
    played.play(&["end-assault"]);

    let mut bare = playing(board(
        &[1, 5],
        &[(
            "havana",
            0,
            &[
                (Government, Troops, Ordinary, 2),
                (Directorio, Guerrilla, Active, 1),
            ],
        )],
    ));
    bare.play(&["government:assault"]);
    assert!(
        !bare
            .now()
            .choices
            .iter()
            .any(|c| c.action().starts_with("launder:assault:"))
    );
}

/// Las Villas starts with 3 Troops and no Base. A free Train can give it a Base
/// after the first Train pays but before it places cubes (R 2.3.6, 3.2.1).
#[test]
fn a_train_that_could_place_no_cubes_resumes_at_a_new_base_without_paying_twice() {
    let mut played = playing(with_cash_in_havana(&[]));
    let before = resources(&played);
    let select = "train:select:las-villas";
    let cancel = "train:place:cancel";
    let confirm = "train:place:confirm";
    let add = "train:place:troops:add";
    played.play(&["government:train", select]);
    assert_eq!(resources(&played), before);
    assert!(!is_offered(&played, add));
    played.play(&[cancel]);
    assert_eq!(resources(&played), before);
    played.play(&[select]);
    let mut ordinary = played.clone();
    ordinary.play(&[confirm]);
    assert_eq!(resources(&ordinary), before - 2);

    played.play(&["launder"]);
    assert_eq!(resources(&played), before - 2);
    played.play(&["government:train", select]);
    assert_eq!(played.now().train.as_ref().unwrap().paid[0].paid, 0);
    played.play(&[
        "train:followup:base",
        "train:base:space:las-villas",
        "train:base:mix:2t",
        "train:finish",
    ]);
    assert!(!is_offered(&played, cancel));
    assert!(
        offered(&played, confirm)
            .preview
            .as_ref()
            .unwrap()
            .resources
            .is_empty()
    );
    played.play(&[add, confirm]);
    assert_eq!(resources(&played), before - 2);
    assert_eq!(count(&played, "las-villas", TROOPS), 2);
    let paid = &played.now().train.as_ref().unwrap().paid;
    assert_eq!(paid.len(), 1);
    assert_eq!(
        (paid[0].space.as_str(), paid[0].paid, paid[0].troops),
        ("las-villas", 2, 1)
    );
}

/// Train pays for Havana, a free Train there places 4 more cubes, and the first one then places
/// its own (R 2.3.6 lets a free Operation repeat the type and the space; R 3.2.1 "up to 4 cubes").
#[test]
fn a_train_pays_for_a_space_launders_a_train_there_and_then_places() {
    let mut played = playing(with_cash_in_havana(&[]));
    let before = resources(&played);
    played.play(&[
        "government:train",
        "train:select:havana",
        "train:place:troops:add",
        "launder",
    ]);
    assert_eq!(resources(&played), before - 2);
    assert_eq!(count(&played, "havana", TROOPS), 2, "not placed yet");
    played.play(&["government:train", "train:select:havana"]);
    played.play(&["train:place:troops:add"; 4]);
    played.play(&["train:place:confirm"]);
    assert_eq!(count(&played, "havana", TROOPS), 6);
    assert_eq!(held_in(&played, "havana"), []);
    assert_eq!(
        resources(&played),
        before - 2,
        "the free Train costs nothing"
    );
    // R 2.3.5: one space.
    assert!(
        !played
            .now()
            .choices
            .iter()
            .any(|c| c.supported && c.action().starts_with("train:select:"))
    );
    played.play(&["train:finish", "train:place:confirm"]);
    assert_eq!(count(&played, "havana", TROOPS), 7);
    assert_eq!(resources(&played), before - 2, "paid once");
    played.play(&["train:finish"]);
    assert_eq!(
        played.now().eligibility.card_actions[0].kind,
        CardActionKind::OperationOnly(Operation::Train)
    );
}

/// "must pay added Resources per 6.3.2 (even if Training was free)" (R 3.2.1).
#[test]
fn civic_action_in_a_free_train_still_costs_four_resources_a_step() {
    let start = board(
        &[1, 5],
        &[(
            "havana",
            0,
            &[
                (Government, Troops, Ordinary, 2),
                (Government, Police, Ordinary, 2),
                (Directorio, Guerrilla, Active, 1),
            ],
        )],
    );
    let mut played = playing(holding(start, "havana", &[(TROOPS, 1)]));
    let before = resources(&played);
    played.play(&[
        "government:assault",
        "assault:havana:directorio",
        "launder",
        "government:train",
        "train:select:havana",
        "train:place:confirm",
        "train:followup:civic-action",
        // Choosing the space conducts the first step.
        "train:civic:space:havana",
    ]);
    assert_eq!(resources(&played), before - 2 - 4);
    let havana = played
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "havana")
        .unwrap();
    assert_eq!(havana.support, 1);
}

/// R 3.2.2: a Limited Garrison moves to one destination, Activates in every Economic Center, and
/// may Assault in the destination "at no added cost". It can repeat the first Operation's type.
#[test]
fn a_garrison_pays_launders_a_garrison_with_its_own_assault_and_then_moves() {
    const EC: &str = "ec-pinar-la-habana";
    let start = board(
        &[1, 5],
        &[
            ("havana", 0, &[(Government, Troops, Ordinary, 4)]),
            (EC, 0, &[(M26, Guerrilla, Underground, 2)]),
        ],
    );
    let mut played = playing(holding(start, "havana", &[(TROOPS, 1)]));
    let before = resources(&played);
    played.play(&["government:garrison", "launder"]);
    assert_eq!(
        resources(&played),
        before - 2,
        "once for the whole Operation"
    );
    played.play(&[
        "government:garrison",
        "garrison:origin:havana",
        &format!("garrison:destination:{EC}"),
        "garrison:quantity:troops:add",
        "garrison:quantity:troops:add",
        "garrison:plan-move",
        "garrison:commit-moves",
    ]);
    assert_eq!(held_in(&played, "havana"), []);
    played.play(&[&format!("garrison:activate:{EC}:m26=2")]);
    assert_eq!(count(&played, EC, (M26, Guerrilla, Active)), 2);
    let assaults: Vec<String> = (played.now().choices.iter())
        .map(|c| c.action().to_owned())
        .filter(|a| a.starts_with("garrison:assault:"))
        .collect();
    assert!(
        !assaults.is_empty(),
        "a free Garrison has its own free Assault"
    );
    played.play(&[&assaults[0]]);
    assert!(count(&played, EC, (M26, Guerrilla, Active)) < 2);
    played.play(&["garrison:finish"]);
    // The first Garrison is still to move its cubes, and has its own free Assault.
    assert_eq!(resources(&played), before - 2);
    played.play(&[
        "garrison:origin:havana",
        &format!("garrison:destination:{EC}"),
        "garrison:quantity:troops:add",
        "garrison:plan-move",
        "garrison:commit-moves",
    ]);
    assert_eq!(count(&played, EC, TROOPS), 3);
    assert_eq!(resources(&played), before - 2, "paid once");
    played.play(&["garrison:finish"]);
    assert_eq!(
        played.now().eligibility.card_actions[0].kind,
        CardActionKind::OperationOnly(Operation::Garrison)
    );
}

/// A Sweep pays for two spaces and plans its Troops. A free Assault in one space takes none of
/// them, but the Cash leaves one, so the plan out of that space is made again on the new board.
#[test]
fn a_sweep_pays_for_its_spaces_launders_and_plans_again_where_the_board_changed() {
    let start = board(
        &[1, 5],
        &[
            (
                "havana",
                0,
                &[
                    (Government, Troops, Ordinary, 4),
                    (Directorio, Guerrilla, Active, 1),
                ],
            ),
            ("la-habana", 0, &[(Syndicate, Guerrilla, Underground, 2)]),
            ("pinar-del-rio", 0, &[(Government, Troops, Ordinary, 2)]),
            ("matanzas", 0, &[]),
        ],
    );
    let mut played = playing(holding(start, "havana", &[(TROOPS, 1)]));
    let before = resources(&played);
    played.play(&[
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:dest:add:matanzas",
        "sweep:move:la-habana",
        "sweep:origin:havana",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "sweep:move:la-habana",
        "sweep:origin:pinar-del-rio",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "launder",
    ]);
    assert_eq!(resources(&played), before - 4, "2 for each space");
    played.play(&[
        "government:assault",
        "assault:havana:directorio",
        "end-assault",
    ]);
    let mut choices = played.now().choices.iter().map(|c| c.action());
    assert!(
        !choices.any(|a| a.starts_with("sweep:dest:")),
        "the paid spaces stand"
    );
    assert_eq!(held_in(&played, "havana"), []);
    let sweep = played.now().sweep.clone().unwrap();
    assert_eq!(sweep.destinations, ["la-habana", "matanzas"]);
    let origins: Vec<&str> = sweep.moves.iter().map(|m| m.origin.as_str()).collect();
    assert_eq!(origins, ["pinar-del-rio"]);
    played.play(&["sweep:commit"]);
    assert_eq!(resources(&played), before - 4, "paid once");
    assert_eq!(count(&played, "la-habana", TROOPS), 1);
}

/// "The marker leaves with the free Operation's first effect. Until then the Government can go
/// back" (#806).
#[test]
fn government_goes_back_until_the_free_operation_has_an_effect() {
    let mut played = playing(with_cash_in_havana(&[(
        "la-habana",
        0,
        &[(Government, Troops, Ordinary, 1)],
    )]));
    played.play(&["government:assault", "assault:havana:directorio"]);
    let paid = played.now().clone();
    played.play(&["launder", "government:sweep", "sweep:dest:add:la-habana"]);
    // The piece that holds the chosen marker stays until it leaves (local policy), and the other
    // pieces with it.
    assert!(closed(&played, "remove").contains("Remove pieces after it, or go back first"));
    played.play(&["back-to-choice"]);
    assert_eq!(
        held_in(&played, "havana"),
        [(Government, Troops, Ordinary, 1)]
    );
    // Another Operation may be tried, or none.
    played.play(&["government:garrison", "back-to-choice", "launder:back"]);
    let (now, then) = (played.now(), &paid);
    assert_eq!(
        (&now.spaces, now.resources, &now.assault_paid),
        (&then.spaces, then.resources, &then.assault_paid)
    );
    assert!(offered(&played, "launder").supported, "not used yet");
    assert!(is_offered(&played, "remove"), "open again after going back");
    played.play(&[
        "launder",
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:commit",
    ]);
    assert!(!is_offered(&played, "back-to-choice"));
    assert!(
        is_offered(&played, "remove"),
        "and once the marker has left"
    );
    assert_eq!(held_in(&played, "havana"), []);
}

/// Each piece that holds a different amount, and each space, is its own choice. One marker
/// leaves a piece that holds more (R 2.3.6: "a Cash marker"), and a marked piece that the first
/// effect itself moves arrives without it.
#[test]
fn government_chooses_which_of_its_cash_markers_leaves() {
    let start = board(
        &[1, 5],
        &[
            (
                "havana",
                0,
                &[
                    (Government, Troops, Ordinary, 4),
                    (Directorio, Guerrilla, Active, 1),
                ],
            ),
            ("la-habana", 0, &[]),
            ("pinar-del-rio", 0, &[(Government, Police, Ordinary, 2)]),
        ],
    );
    let start = holding(start, "havana", &[(TROOPS, 2), (TROOPS, 1)]);
    let start = holding(
        start,
        "pinar-del-rio",
        &[((Government, Police, Ordinary), 1)],
    );
    let mut played = playing(start);
    played.play(&["government:assault", "assault:havana:directorio", "launder"]);
    let markers: Vec<(&str, Option<&str>)> = (played.now().choices.iter())
        .filter(|c| c.action().starts_with("launder:cash:"))
        .map(|c| (c.action(), c.space()))
        .collect();
    assert_eq!(markers.len(), 3, "{markers:?}");
    let labels: Vec<&str> = (played.now().choices.iter())
        .filter(|c| c.action().starts_with("launder:cash:havana"))
        .map(|c| c.label.as_str())
        .collect();
    assert_eq!(
        labels,
        [
            "Government Troops in Havana · holding 2 Cash",
            "Government Troops in Havana · holding 1 Cash",
        ]
    );
    let two = played
        .now()
        .choices
        .iter()
        .find(|c| c.space() == Some("havana") && c.label.contains("2 Cash"));
    let two = two.unwrap().action().to_owned();
    played.play(&[
        &two,
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:move:la-habana",
        "sweep:origin:havana",
        "sweep:quantity:troops:cash:2:add",
        "sweep:plan-move",
        "sweep:commit",
    ]);
    assert_eq!(
        held_in(&played, "la-habana"),
        [(Government, Troops, Ordinary, 1)]
    );
    assert_eq!(
        held_in(&played, "havana"),
        [(Government, Troops, Ordinary, 1)]
    );
    assert_eq!(played.now().cash_available, 1);
    assert_cash_clean(played.now());
}

/// R 4.5.2: the Cash of a Police cube is no Troop's, so a free Sweep still moves its Troops with
/// what they hold, whether another Troop is beside them or not.
#[test]
fn a_police_cubes_marker_leaves_the_cash_of_the_troops_that_sweep() {
    for troops in [1, 2] {
        let start = board(
            &[1, 5],
            &[
                (
                    "havana",
                    0,
                    &[
                        (Government, Troops, Ordinary, troops),
                        (Government, Police, Ordinary, 1),
                        (Directorio, Guerrilla, Active, 1),
                    ],
                ),
                ("la-habana", 0, &[(Syndicate, Guerrilla, Underground, 1)]),
            ],
        );
        const POLICE: (Faction, Kind, State) = (Government, Police, Ordinary);
        let mut played = playing(holding(start, "havana", &[(TROOPS, 1), (POLICE, 1)]));
        played.play(&[
            "government:assault",
            "assault:havana:directorio",
            "launder",
            "launder:cash:havana:government:police:1",
            "government:sweep",
            "sweep:dest:add:la-habana",
            "sweep:move:la-habana",
            "sweep:origin:havana",
            "sweep:quantity:troops:cash:1:add",
            "sweep:plan-move",
        ]);
        let items: Vec<&str> = offered(&played, "sweep:commit")
            .on_commit()
            .iter()
            .map(|item| item.text.as_str())
            .collect();
        assert!(
            items.contains(&"Launder · Havana: 1 Cash leaves Government's Police for Available"),
            "{troops} Troops: {items:?}"
        );
        let moved = items
            .iter()
            .find(|text| text.starts_with("Move Havana → La Habana"))
            .unwrap_or_else(|| panic!("{troops} Troops: no move in {items:?}"));
        assert!(moved.contains("Cash"), "{troops} Troops: {moved}");
        let available: Vec<&str> = items
            .iter()
            .copied()
            .filter(|text| text.starts_with("Cash Available "))
            .collect();
        assert_eq!(
            available,
            ["Cash Available 2 → 3"],
            "{troops} Troops: {items:?}"
        );
        played.play(&["sweep:commit"]);
        assert_eq!(
            held_in(&played, "la-habana"),
            [(Government, Troops, Ordinary, 1)],
            "{troops} Troops"
        );
        assert_eq!(held_in(&played, "havana"), []);
        assert_cash_clean(played.now());
    }
}

/// The chosen marker leaves before the piece that held it moves, so the commit's list moves that
/// piece without it.
#[test]
fn a_commit_that_moves_the_marked_piece_draws_it_without_the_marker() {
    let listed = |steps: &[&str]| -> Vec<String> {
        let start = board(
            &[1, 5],
            &[
                (
                    "havana",
                    0,
                    &[
                        (Government, Troops, Ordinary, 3),
                        (Directorio, Guerrilla, Active, 1),
                    ],
                ),
                ("la-habana", 0, &[]),
            ],
        );
        let mut played = playing(holding(start, "havana", &[(TROOPS, 1)]));
        played.play(&["government:assault", "assault:havana:directorio", "launder"]);
        let (commit, planned) = steps.split_last().unwrap();
        played.play(planned);
        let items = offered(&played, commit).on_commit().iter();
        items.map(|item| item.text.clone()).collect()
    };
    let sweep = [
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:move:la-habana",
        "sweep:origin:havana",
        "sweep:quantity:troops:cash:1:add",
        "sweep:plan-move",
        "sweep:commit",
    ];
    let garrison = [
        "government:garrison",
        "garrison:origin:havana",
        "garrison:destination:santiago",
        "garrison:quantity:troops:cash:1:add",
        "garrison:plan-move",
        "garrison:commit-moves",
    ];
    for (operation, steps) in [("Sweep", &sweep[..]), ("Garrison", &garrison)] {
        let items = listed(steps);
        assert!(
            items
                .iter()
                .any(|text| text
                    == "Launder · Havana: 1 Cash leaves Government's Troops for Available"),
            "{operation}: {items:?}"
        );
        let moved = items.iter().find(|text| text.starts_with("Move Havana →"));
        let moved = moved.unwrap_or_else(|| panic!("{operation}: no move in {items:?}"));
        assert!(!moved.contains("Cash"), "{operation}: {moved}");
        let available: Vec<&str> = items
            .iter()
            .map(String::as_str)
            .filter(|text| text.starts_with("Cash Available "))
            .collect();
        assert_eq!(
            available,
            ["Cash Available 3 → 4"],
            "{operation}: {items:?}"
        );
    }
}

/// R 3.2.1: Train places cubes "in each selected Province with a Government Base" only. A space
/// that is paid for and loses its Base before the placement takes none.
#[test]
fn a_resumed_train_places_no_cubes_in_a_province_that_lost_its_base() {
    let start = with_cash_in_havana(&[(
        "la-habana",
        0,
        &[
            (Government, Base, Ordinary, 1),
            (Government, Troops, Ordinary, 1),
        ],
    )]);
    let mut played = playing(start);
    played.play(&[
        "government:train",
        "train:select:la-habana",
        "train:place:troops:add",
        "launder",
        "government:sweep",
        "sweep:dest:add:havana",
        "sweep:commit",
        "remove",
        "remove:la-habana:base:1",
        "done-removal",
    ]);
    while let Some(next) = (played.now().choices.iter())
        .map(|c| c.action().to_owned())
        .find(|a| a == "sweep:finish" || a.starts_with("sweep:activate:"))
    {
        played.play(&[&next]);
    }
    let before = count(&played, "la-habana", TROOPS);
    played.play(&["train:place:confirm"]);
    assert_eq!(count(&played, "la-habana", TROOPS), before);
}

/// R 2.3.6 names a Limited Operation and a 2nd Eligible Faction. After an Operation without a
/// Special Activity the 2nd Eligible has a Limited Operation (R 2.3.4).
#[test]
fn a_2nd_eligible_launders_in_its_limited_operation() {
    let start = board(
        &[14, 1],
        &[
            ("sierra-maestra", 0, &[(M26, Guerrilla, Underground, 1)]),
            (
                "havana",
                0,
                &[
                    (Government, Troops, Ordinary, 2),
                    (Directorio, Guerrilla, Active, 1),
                ],
            ),
            ("la-habana", 0, &[(Government, Troops, Ordinary, 1)]),
        ],
    );
    let mut played = playing(holding(start, "havana", &[(TROOPS, 1)]));
    played.play(&["terror", "terror:sierra-maestra:opposition"]);
    while played.now().owner == M26 {
        let finish = played
            .now()
            .choices
            .iter()
            .find(|c| c.supported && c.action().contains("finish"));
        let finish = finish.map(|c| c.action().to_owned()).unwrap();
        played.play(&[&finish]);
    }
    let owner = played.now().owner;
    if owner == Directorio {
        played.play(&["directorio:pass"]);
    }
    assert_eq!(played.now().owner, Government);
    played.play(&[
        "government:assault",
        "assault:havana:directorio",
        "launder",
        "government:assault",
        "assault:la-habana:none",
        "end-assault",
    ]);
    // The free Assault is over, and the Limited one has had its one space.
    assert_eq!(resources(&played), 15 - 2);
    assert!(closed(&played, "launder").contains("already used"));
    let open = played.now().choices.iter().filter(|c| c.supported);
    assert!(
        open.clone()
            .all(|c| !c.action().starts_with("assault:la-habana"))
    );
    played.play(&["end-assault"]);
    assert_eq!(
        last_action(&played),
        CardActionKind::LimitedOperation(Operation::Assault)
    );
}

/// What the last faction to act on the card that is shown has recorded.
fn last_action(played: &Match) -> CardActionKind {
    played.now().eligibility.card_actions.last().unwrap().kind
}

/// After the 1st Eligible's Event the 2nd Eligible has a whole Operation (R 2.3.4), and its
/// Launder leaves that Operation's record as it was. At Reluctant a space costs 3 (R 6.3.1), and
/// the free Operation still nothing.
#[test]
fn a_2nd_eligible_launders_after_an_event_at_the_reluctant_rate() {
    let mut start = with_cash_in_havana(&[(
        "la-habana",
        0,
        &[
            (Government, Troops, Ordinary, 2),
            (Syndicate, Guerrilla, Active, 1),
        ],
    )]);
    (start.current_card, start.alliance) = (17, UsAlliance::Reluctant);
    let mut played = playing(start);
    played.play(&["event:shaded", "resolve-shaded"]);
    while played.now().owner != Government {
        let pass = (played.now().choices.iter()).find(|c| c.action().ends_with(":pass"));
        let pass = pass.unwrap().action().to_owned();
        played.play(&[&pass]);
    }
    let before = resources(&played);
    played.play(&["government:assault", "launder:assault:havana"]);
    assert_eq!(resources(&played), before - 3);
    played.play(&[
        "government:train",
        "train:select:havana",
        "train:place:confirm",
        "train:finish",
        "assault:havana:directorio",
    ]);
    assert_eq!(resources(&played), before - 3);
    played.play(&["assault:la-habana:syndicate", "end-assault"]);
    assert_eq!(resources(&played), before - 6);
    assert_eq!(
        last_action(&played),
        CardActionKind::OperationAfterEvent {
            operation: Operation::Assault,
            special_activity: None,
        }
    );
}

/// R 4.5.2 and 3.2.4 hold in the free Assault too: the owner answers for the Cash of the piece that
/// it removes, and Government seizes what is let go. That Cash pays for no second Launder.
#[test]
fn a_free_assault_asks_about_the_cash_it_removes_and_the_first_goes_on() {
    let start = with_cash_in_havana(&[(
        "la-habana",
        0,
        &[
            (Government, Troops, Ordinary, 1),
            (Syndicate, Guerrilla, Active, 1),
            (Syndicate, Guerrilla, Underground, 1),
        ],
    )]);
    let start = holding(start, "la-habana", &[((Syndicate, Guerrilla, Active), 1)]);
    let mut played = playing(start);
    played.play(&[
        "government:assault",
        "launder:assault:havana",
        // Syndicate's Cash could pay too (#808).
        "launder:cash:havana:government:troops:1",
        "government:assault",
        "assault:la-habana:syndicate",
    ]);
    assert_eq!(played.now().owner, Syndicate);
    played.play(&["assault:cash:remove"]);
    assert_eq!(held_in(&played, "havana"), [], "the marker left first");
    assert_eq!(
        held_in(&played, "la-habana"),
        [(Government, Troops, Ordinary, 1)]
    );
    played.play(&["end-assault", "assault:havana:directorio"]);
    assert_eq!(count(&played, "havana", (Directorio, Guerrilla, Active)), 0);
    assert!(closed(&played, "launder").contains("already used"));
    assert_cash_clean(played.now());
}

/// A Sweep that pauses between its two Activations resolves the second one by the board that the
/// free Assault leaves ("what is left is checked against the new board", #806).
#[test]
fn a_sweep_pauses_between_two_activations_and_reads_the_new_board() {
    let start = board(
        &[1, 5],
        &[
            (
                "havana",
                0,
                &[
                    (Government, Troops, Ordinary, 4),
                    (Directorio, Guerrilla, Active, 1),
                    (Directorio, Guerrilla, Underground, 1),
                ],
            ),
            (
                "la-habana",
                0,
                &[
                    (Government, Troops, Ordinary, 2),
                    (Syndicate, Guerrilla, Underground, 2),
                ],
            ),
        ],
    );
    let mut played = playing(holding(start, "havana", &[(TROOPS, 1)]));
    played.play(&[
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:dest:add:havana",
        "sweep:commit",
        "sweep:activate:la-habana:syndicate=2",
        "launder",
        "government:assault",
    ]);
    let before = resources(&played);
    // R 3.2.4: an Assault removes Active Guerrillas, so the Underground one is left to Activate.
    played.play(&["assault:havana:directorio", "end-assault"]);
    assert_eq!(resources(&played), before);
    let activations: Vec<&str> = (played.now().choices.iter())
        .map(|c| c.action())
        .filter(|a| a.starts_with("sweep:activate:"))
        .collect();
    assert_eq!(
        activations,
        [
            "sweep:activate:havana:directorio=1",
            "sweep:activate:havana:none"
        ]
    );
    played.play(&["sweep:activate:havana:directorio=1", "sweep:finish"]);
    assert_eq!(count(&played, "havana", (Directorio, Guerrilla, Active)), 1);
    assert_eq!(
        played.now().eligibility.card_actions[0].kind,
        CardActionKind::OperationOnly(Operation::Sweep)
    );
}

/// The report of Ruhnke's case tells the marker that left, the free Operation as the Launder's,
/// and the one Assault around it. Its amounts are those of the case above.
#[test]
fn the_report_tells_the_launder_inside_the_assault() {
    let mut game = havana_and_la_habana().game().unwrap();
    let mut reports = Reports::new(&game.observe());
    for action in RUHNKES_CASE.into_iter().chain(["end-assault"]) {
        explore::choose(&mut game, action);
        reports.record_decision(&game.observe(), action);
    }
    let all = reports.all();
    let report = all.last().unwrap();
    assert_eq!(
        report.headline,
        "Government executes Assault in Havana and La Habana"
    );
    let article = |title: &str| -> Vec<String> {
        let found = report.articles.iter().find(|a: &&Article| a.title == title);
        let titles = || report.articles.iter().map(|a| &a.title).collect::<Vec<_>>();
        let found = found.unwrap_or_else(|| panic!("no {title}: {:?}", titles()));
        found.lines.clone()
    };
    assert_eq!(
        article("Launder in Havana"),
        [
            "1 Cash leaves Government's Troops to pay for a free Limited Operation.",
            "Cash Available 3 → 4.",
        ]
    );
    assert_eq!(
        article("Launder · Sweep movement"),
        [
            "Free (R 3.1.2).",
            "Swept La Habana.",
            "Havana → La Habana · 3 Troops.",
        ]
    );
    article("Launder · Activation in La Habana");
    article("Assault in Havana");
    article("Assault in La Habana");
}

/// Going back undoes what is planned in any Operation but the one a Launder opens, so another
/// faction's abandoned plans stay out of the report after a Launder on the same card.
#[test]
fn another_factions_abandoned_march_after_a_launder_is_not_reported() {
    let mut game = havana_and_la_habana().game().unwrap();
    let mut reports = Reports::new(&game.observe());
    let mut play = |action: &str| {
        explore::choose(&mut game, action);
        reports.record_decision(&game.observe(), action);
        game.observe()
    };
    // Without the last Assault, which would remove Syndicate's Guerrillas.
    let mut seen = play(RUHNKES_CASE[0]);
    for action in RUHNKES_CASE[1..14].iter().chain(&["end-assault"]) {
        seen = play(action);
    }
    while seen.owner != Syndicate {
        let pass = (seen.choices.iter()).find(|c| c.action().ends_with("pass"));
        let pass = pass.unwrap().action().to_owned();
        seen = play(&pass);
    }
    play("syndicate:march");
    play("march:origin:la-habana");
    play("march:destination:matanzas");
    play("march:quantity:1:1");
    play("march:group:0:1");
    play("back-to-choice");
    play("syndicate:pass");
    for report in reports.all() {
        let march = report.articles.iter().any(|a| a.title.contains("March"));
        assert!(!march, "{:?}", report.headline);
    }
}

/// "A save reopens at every decision inside a Launder" (#806), the choice of its marker and a
/// space paid for before it included. One that the build before it wrote is refused, and both of
/// its files stay as they were.
#[test]
fn a_save_reopens_at_every_decision_of_a_launder_and_one_of_format_67_is_refused_intact() {
    let mut two_markers = havana_and_la_habana();
    two_markers = holding(two_markers, "havana", &[(TROOPS, 2), (TROOPS, 1)]);
    let case = RUHNKES_CASE.into_iter().chain(["end-assault"]).collect();
    let ahead = vec![
        "government:assault",
        "launder:assault:havana",
        "launder:cash:havana:government:troops:1",
        "government:train",
        "back-to-choice",
        "government:train",
        "train:select:havana",
        "train:place:troops:add",
        "train:place:confirm",
        "train:finish",
    ];
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name);
    for (name, start, actions) in [
        ("case.json", havana_and_la_habana(), case),
        ("ahead.json", two_markers, ahead),
    ] {
        let path = path(name);
        let mut session = Session::create_from(&path, start).unwrap();
        for action in actions {
            act(&mut session, action);
            let seen = session.observe();
            drop(session);
            session = Session::open(&path, None).unwrap();
            assert_eq!(session.observe(), seen, "after {action}");
        }
    }

    let path = path("case.json");
    let previous = unfolded_record_replacement::previous_path(&path);
    let mut saved = record(&path);
    saved["identity"]["format"] = serde_json::json!("67");
    std::fs::write(&path, reseal(&saved)).unwrap();
    let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
    let before = files();
    let error = Session::open(&path, None).err().unwrap().to_string();
    assert!(
        error.contains("in format 67; this build reads format 70"),
        "{error}"
    );
    assert_eq!(files(), before);
}

/// #901: Free Limited Train's `train:place:cancel` returns to Train without claiming payment was
/// avoided (R 2.3.6, 3.1.2, 3.2.1), while paid Train (`ChooseCubes`, `PayNext`, and Paid Limited
/// Train) keeps `"without paying"` and a resumed already-paid space omits cancel.
#[test]
fn free_limited_train_cancel_space_selection_matches_free_and_paid_execution() {
    let prepared_with_havana_cash = || {
        holding(
            Start::prepared(5),
            "havana",
            &[((Government, Troops, Ordinary), 1)],
        )
    };
    let assert_cancel_explanation = |played: &Match, expected: &str| {
        let cancel = offered(played, "train:place:cancel");
        assert!(cancel.supported);
        assert_eq!(cancel.label, "Cancel space selection");
        assert_eq!(cancel.rule, "R 3.2.1");
        assert_eq!(cancel.explanation, expected);
        let view = played.now();
        let seat = faction_seats::View::of(
            view,
            vec![],
            &[],
            Government,
            [faction_seats::Player::Human; 4],
        );
        let seat_explanation = seat
            .choices
            .into_iter()
            .find(|c| c.id.ends_with(":train:place:cancel"))
            .expect("Government seat offer for train:place:cancel")
            .explanation;
        assert_eq!(seat_explanation, expected);
    };

    // 1. Free Limited Train in a City (Havana): reporter's exact path.
    let mut city = playing(prepared_with_havana_cash());
    city.play(&[
        "pass",
        "directorio:pass",
        "government:train",
        "train:select:las-villas",
        "launder",
        "government:train",
        "train:select:havana",
    ]);
    assert_eq!(city.now().operation_cost, 0);
    let train_view = city.now().train.as_ref().unwrap();
    assert_eq!(train_view.phase, TrainPhaseView::PlacingCubes);
    assert!(!train_view.placing.as_ref().unwrap().paid);
    assert_cancel_explanation(&city, "Return to Train without selecting Havana.");

    // Cancelling restores SelectingSpace without changing Resources or spending the Launder Cash.
    let before = resources(&city);
    city.play(&["train:place:cancel"]);
    let after = city.now();
    assert_eq!(
        after.train.as_ref().unwrap().phase,
        TrainPhaseView::SelectingSpace
    );
    assert!(after.train.as_ref().unwrap().paid.is_empty());
    assert_eq!(resources(&city), before);
    assert_eq!(
        held_in(&city, "havana"),
        [(Government, Troops, Ordinary, 1)]
    );
    assert_eq!(after.cash_available, 3);
    assert_cash_clean(after);

    // 2. Free Limited Train in a Government-Base Province (Las Villas with a Government Base).
    let mut base_start = prepared_with_havana_cash();
    base_start
        .spaces
        .iter_mut()
        .find(|s| s.id == "las-villas")
        .unwrap()
        .pieces
        .push(Group {
            faction: Government,
            kind: Base,
            state: Ordinary,
            count: 1,
        });
    let mut base_province = playing(base_start);
    base_province.play(&[
        "pass",
        "directorio:pass",
        "government:train",
        "train:select:la-habana",
        "train:place:confirm",
        "launder",
        "government:train",
        "train:select:las-villas",
    ]);
    assert_cancel_explanation(
        &base_province,
        "Return to Train without selecting Las Villas.",
    );

    // 3. Controls:
    // 3a. Ordinary paid Train (ChooseCubes) across all three US Alliance rates.
    for alliance in [
        UsAlliance::Firm,
        UsAlliance::Reluctant,
        UsAlliance::Embargoed,
    ] {
        let mut start = prepared_with_havana_cash();
        start.alliance = alliance;
        let mut paid_city = playing(start);
        paid_city.play(&[
            "pass",
            "directorio:pass",
            "government:train",
            "train:select:havana",
        ]);
        assert_cancel_explanation(&paid_city, "Return to Train without paying for Havana.");
    }

    // 3b. Ordinary paid Train (`PayNext` in La Habana while Launder is possible).
    let mut pay_next = playing(prepared_with_havana_cash());
    pay_next.play(&[
        "pass",
        "directorio:pass",
        "government:train",
        "train:select:la-habana",
    ]);
    assert_cancel_explanation(&pay_next, "Return to Train without paying for La Habana.");

    // 3c. Paid Limited Train (2nd Eligible after 26July Operation Only).
    let mut limited_start = Start::prepared(5);
    limited_start.resources[M26.index()] = 1;
    let mut paid_limited = playing(limited_start);
    paid_limited.play(&[
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
        "directorio:pass",
        "government:train",
        "train:select:havana",
    ]);
    assert_cancel_explanation(&paid_limited, "Return to Train without paying for Havana.");

    // 3d. Already-paid outer Train space resumed after Launder (`Price::Paid`): cancel omitted.
    let mut resumed = playing(prepared_with_havana_cash());
    resumed.play(&[
        "pass",
        "directorio:pass",
        "government:train",
        "train:select:havana",
        "launder",
        "government:train",
        "train:select:havana",
        "train:place:confirm",
        "train:finish",
    ]);
    let resumed_train = resumed.now().train.as_ref().unwrap();
    assert_eq!(resumed_train.phase, TrainPhaseView::PlacingCubes);
    assert!(resumed_train.placing.as_ref().unwrap().paid);
    assert!(
        resumed
            .now()
            .choices
            .iter()
            .all(|c| c.action() != "train:place:cancel")
    );
}
