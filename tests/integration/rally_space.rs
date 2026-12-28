//! Where the rules leave a faction no space to Rally in (#818; R 2.3.5, 3.3.1, 4.1, 4.4.1).
//! Expected results are worked by hand from the Living Rules, never taken from the game's own
//! output.
use super::{
    any_role::{box_of, count, offered, open},
    m26_march::{SWEEP, board, playing},
    random_play::Match,
    shuffled_deck::pass,
};
use cuba_libre_unfolded::{Faction, Kind, Refusal, Start, State};

use Faction::{Directorio, Government, M26, Syndicate};
use Kind::{Guerrilla, Troops};
use State::{Ordinary, Underground};

/// The ten Cities and Provinces of the printed map, the only spaces that Rally may select
/// (R 3.3.1).
const CITIES_AND_PROVINCES: [&str; 10] = [
    "havana",
    "camaguey-city",
    "santiago",
    "pinar-del-rio",
    "la-habana",
    "matanzas",
    "las-villas",
    "camaguey-province",
    "oriente",
    "sierra-maestra",
];

/// `start` with every City and Province at `level`, from 2 for Active Support to -2 for Active
/// Opposition.
fn all_at(mut start: Start, level: i8) -> Start {
    for id in CITIES_AND_PROVINCES {
        space(&mut start, id).support = level;
    }
    start
}

fn space<'a>(start: &'a mut Start, id: &str) -> &'a mut cuba_libre_unfolded::Space {
    start.spaces.iter_mut().find(|s| s.id == id).unwrap()
}

/// Each faction Passes until `faction` decides.
fn pass_until(played: &mut Match, faction: Faction) {
    while played.now().owner != faction {
        let passes = pass(played.now().owner);
        played.play(&[passes]);
    }
}

const ALL_SUPPORT: &str =
    "Every City and Province has Support, so 26July has no space to Rally in.";
const ALL_ACTIVE: &str = "Every City and Province is at Active Support or Active Opposition, so Directorio has no space to Rally in.";

/// `row` is refused for want of a space, says so with `rule` and `reason`, the words that a
/// seat reads, and names no step that would open it.
pub(super) fn refused_for_want_of_a_space(played: &Match, row: &str, rule: &str, reason: &str) {
    let row = offered(played, row);
    assert_eq!(row.refusal, Some(Refusal::NoSpace), "{}", row.label);
    assert!(!row.supported);
    assert_eq!(row.explanation, format!("{rule}. {reason}"));
    assert_eq!(row.remedies, [""; 0], "{}", row.label);
}

/// "26July may only select spaces at Neutral or Opposition, not those with Support" (R 3.3.1).
/// With Support in all ten it has no space to Rally in, as an Operation or a Limited one, and
/// so none for an Infiltrate to accompany (R 4.1). It may still Pass.
#[test]
fn m26_cannot_open_a_rally_where_every_city_and_province_has_support() {
    // Operation Fisherman prints 26July first. On card 1 it answers Government's Sweep.
    let first = all_at(board(&[14, 1], &[]), 1);
    let second = all_at(board(&[1, 2], &[]), 1);
    let played = playing(first.clone());
    refused_for_want_of_a_space(&played, "rally", "R 3.3.1", ALL_SUPPORT);
    refused_for_want_of_a_space(
        &played,
        "rally:infiltrate",
        "R 4.1, 4.3.1",
        "Infiltrate goes with a Rally, and 26July has no space to Rally in.",
    );
    assert!(open(&played, "pass"));
    let mut limited = playing(second.clone());
    limited.play(&SWEEP);
    refused_for_want_of_a_space(&limited, "rally", "R 2.3.4–5, 3.3.1", ALL_SUPPORT);
    assert!(open(&limited, "pass"));

    // One space at Neutral or Opposition, whichever it is, is enough.
    let levels = [0, -1, -2];
    for (id, level) in (CITIES_AND_PROVINCES.iter()).flat_map(|id| levels.map(|level| (*id, level)))
    {
        for (start, before, recorded) in [
            (&first, &[][..], "Operation Only"),
            (&second, &SWEEP, "Limited Operation"),
        ] {
            let mut start = start.clone();
            space(&mut start, id).support = level;
            let mut played = playing(start);
            played.play(before);
            played.play(&["rally", &format!("paid-rally:{id}:place:1")]);
            played.play(&["paid-rally:finish"]);
            assert_eq!(box_of(&played, M26), Some(recorded), "{id} at {level}");
        }
    }
}

/// Directorio "may only select Neutral or Passive spaces, not those with Active Support or
/// Active Opposition" (R 3.3.1), so with all ten Active it has no space to Rally in.
#[test]
fn directorio_cannot_open_a_rally_where_every_city_and_province_is_active() {
    // Directorio Controls no Province, so no Subvert can change that (R 4.4.1).
    let uncontrolled = [("camaguey-province", 0, &[][..])];
    // Rodríguez Loeches prints Directorio first. On card 14 it answers 26July's March.
    let march = [
        "march",
        "march:origin:sierra-maestra",
        "march:destination:oriente",
        "march:group:2:0",
        "march:finish",
        "government:pass",
    ];
    for (cards, before, row, rule) in [
        ([26, 1], &[][..], "directorio:rally", "R 3.3.1"),
        (
            [14, 1],
            &march,
            "directorio:limited-operation",
            "R 2.3.4–5, 3.3.1",
        ),
    ] {
        let mut start = all_at(board(&cards, &uncontrolled), 2);
        for id in ["matanzas", "oriente", "sierra-maestra"] {
            space(&mut start, id).support = -2;
        }
        let mut played = playing(start.clone());
        played.play(before);
        refused_for_want_of_a_space(&played, row, rule, ALL_ACTIVE);
        assert!(open(&played, "directorio:pass"));

        // One space at Neutral, Passive Support or Passive Opposition is enough.
        for (id, level) in [("havana", 1), ("matanzas", -1), ("oriente", 0)] {
            let mut start = start.clone();
            space(&mut start, id).support = level;
            let mut played = playing(start);
            played.play(before);
            played.play(&[row, &format!("paid-rally:{id}:place:1")]);
            played.play(&["paid-rally:finish"]);
            assert!(box_of(&played, Directorio).is_some(), "{id} at {level}");
        }
    }
}

/// Subvert may come "immediately before" its Rally (R 4.1), "in 1 Province with DR Control",
/// and "set the space to Neutral" (R 4.4.1), where Directorio may Rally (R 3.3.1). So with all
/// ten Active, a Province under its Control still lets it Rally, but not in a Limited
/// Operation, which takes no Special Activity (R 2.3.5). Until Subvert, removing a piece would
/// commit a Rally that has no space (local policy).
#[test]
fn subvert_makes_directorio_a_space_to_rally_in() {
    let held = [(
        "camaguey-province",
        0,
        &[(Directorio, Guerrilla, Underground, 2)][..],
    )];
    let mut played = playing(all_at(board(&[26, 1], &held), 2));
    played.play(&["directorio:rally"]);
    let removal = offered(&played, "remove");
    assert!(!removal.supported);
    assert_eq!(removal.refusal, Some(Refusal::EarlierStep));
    assert_eq!(removal.remedies, ["Subvert a Province first"]);
    let mut back = played.clone();
    back.play(&["back-to-choice", "directorio:pass"]);
    assert_eq!(back.now().resources[Directorio.index()], 6);

    played.play(&["subvert", "subvert:camaguey-province"]);
    assert!(open(&played, "remove"), "Rally has a space now");
    played.play(&["paid-rally:camaguey-province:place:1", "paid-rally:finish"]);
    let there = (Directorio, Guerrilla, Underground);
    assert_eq!(count(&played, "camaguey-province", there), 3);
    assert_eq!(
        box_of(&played, Directorio),
        Some("Operation + Special Activity")
    );

    // As 2nd Eligible after Government's Sweep on Rolando Masferrer, in a Limited Operation.
    let mut limited = playing(all_at(board(&[5, 1], &held), 2));
    limited.play(&SWEEP);
    refused_for_want_of_a_space(
        &limited,
        "directorio:limited-operation",
        "R 2.3.4–5, 3.3.1",
        ALL_ACTIVE,
    );
}

/// An Infiltrate may place 26July's last Available Guerrilla and leave its Rally none to place.
/// That is no dead end: "Insurgents without Available Guerrillas could remove Active Guerrillas
/// during a Rally (3.3.1) in order to place them Underground" (R 1.4.1).
#[test]
fn an_early_infiltrate_may_place_the_last_available_guerrilla() {
    let mut played = playing(board(
        &[14, 1],
        &[
            // 14 of its 15 Guerrillas, with Support, so none may Rally or turn there.
            (
                "la-habana",
                1,
                &[
                    (M26, Guerrilla, State::Active, 13),
                    (M26, Guerrilla, Underground, 1),
                ],
            ),
            ("matanzas", -1, &[(Government, Troops, Ordinary, 1)]),
            ("santiago", 0, &[]),
            ("sierra-maestra", -2, &[]),
        ],
    ));
    played.play(&["rally", "infiltrate", "infiltrate:matanzas:replace"]);
    assert!(
        !open(&played, "paid-rally:oriente:place:1"),
        "none Available"
    );
    played.play(&["remove", "remove:la-habana:active:1", "done-removal"]);
    played.play(&["paid-rally:oriente:place:1", "paid-rally:finish"]);
    assert_eq!(count(&played, "oriente", (M26, Guerrilla, Underground)), 1);
    assert_eq!(box_of(&played, M26), Some("Operation + Special Activity"));
}

/// "Select any Provinces or Cities" (R 3.3.1): its limits by level name 26July and Directorio
/// alone, so Syndicate may Rally wherever they may not.
#[test]
fn syndicate_opens_a_rally_at_any_level() {
    for level in [-2, -1, 0, 1, 2] {
        // Ambassador Smith prints Syndicate first. On card 1 it answers Government's Sweep.
        for (cards, before, row) in [
            ([40, 1], &[][..], "syndicate:rally"),
            ([1, 2], &SWEEP, "syndicate:limited-rally"),
        ] {
            let mut played = playing(all_at(board(&cards, &[]), level));
            played.play(before);
            if !before.is_empty() {
                pass_until(&mut played, Syndicate);
            }
            played.play(&[row, "paid-rally:oriente:place:1", "paid-rally:finish"]);
            assert!(box_of(&played, Syndicate).is_some(), "level {level}");
        }
    }
}
