//! #795: Attack in any space, several in one Operation, with Ambush in one of them, by either
//! faction on any card (R 3.1, 3.3.3, 4.3.2, 4.4.2). Each position is described here on its own
//! terms, and what follows in it is worked by hand from the Living Rules.
use super::{
    any_role::{box_of, count, offered, open},
    m26_march::{board, playing},
    persistence::reseal,
    random_play::Match,
    session::act,
};
use cuba_libre_unfolded::{CashHolder, Faction, Kind, Refusal, State, save::Session};

use Faction::*;
use Kind::*;
use State::*;

/// Random states by the first die that each rolls.
const ROLLS_1: u64 = 19;
const ROLLS_2: u64 = 0;

/// The spaces that Attack may be paid in now.
fn payable(played: &Match) -> Vec<&str> {
    let choices = played.now().choices.iter().filter(|c| c.supported);
    choices.filter_map(|c| c.space()).collect()
}

/// The ticket's worked position. 26July Attacks in Havana, sees the result, and then Ambushes in
/// Santiago. Havana's cubes protect its Casino, and Santiago's Base stands behind a cube.
#[test]
fn an_attack_in_two_spaces_with_one_ambush_faces_a_base_and_a_protected_casino() {
    // Card 14, Operation Fisherman, prints 26July first and Government second.
    let mut start = board(
        &[14, 5],
        &[
            (
                "havana",
                2,
                &[
                    (Government, Troops, Ordinary, 1),
                    (Government, Police, Ordinary, 2),
                    (Syndicate, Casino, Open, 1),
                    (M26, Guerrilla, Active, 1),
                    (M26, Guerrilla, Underground, 1),
                ],
            ),
            (
                "santiago",
                0,
                &[
                    (Government, Police, Ordinary, 1),
                    (Government, Base, Ordinary, 1),
                    (M26, Guerrilla, Active, 1),
                    (M26, Guerrilla, Underground, 2),
                ],
            ),
        ],
    );
    start.random = ROLLS_1;
    let mut played = playing(start);
    assert_eq!(played.now().resources, [15, 10, 5, 15]);
    played.play(&["attack"]);
    // The printed set-up has a 26July Guerrilla and a Syndicate Casino in La Habana too.
    assert_eq!(payable(&played), ["havana", "santiago", "la-habana"]);

    // Both of its Guerrillas there attack, the Active one too: a 1 or a 2 succeeds, and this
    // state of the die rolls a 1.
    played.play(&["attack:havana"]);
    assert_eq!(played.now().resources[M26.index()], 9);
    assert!(payable(&played).is_empty(), "Havana is not resolved");
    played.play(&["attack:roll"]);
    assert_eq!(count(&played, "havana", (M26, Guerrilla, Active)), 2);
    let casino = "attack:remove:syndicate:open-casino";
    let guarded = |played: &Match| {
        let row = offered(played, casino);
        assert!(!row.supported && row.rule.contains("R 3.3.3"), "{row:?}");
        assert!(row.explanation.contains("Troops"), "{row:?}");
    };
    guarded(&played);
    assert!(!open(&played, "attack:finish"));
    played.play(&["attack:remove:government:troops"]);
    guarded(&played);
    played.play(&["attack:remove:government:police"]);
    assert_eq!(count(&played, "havana", (Government, Troops, Ordinary)), 0);
    assert_eq!(count(&played, "havana", (Government, Police, Ordinary)), 1);
    assert_eq!(count(&played, "havana", (Syndicate, Casino, Open)), 1);
    // The 1 places an Available Guerrilla there, Underground.
    assert_eq!(count(&played, "havana", (M26, Guerrilla, Underground)), 1);

    // Havana is resolved, so 26July may stop here or choose another space, but not Havana again
    // (R 3.1).
    assert!(open(&played, "attack:finish"));
    assert_eq!(payable(&played), ["santiago", "la-habana"]);
    played.play(&["attack:santiago"]);
    assert_eq!(played.now().resources[M26.index()], 8);
    let random = played.now.random_state();
    played.play(&["attack:ambush"]);
    assert_eq!(played.now.random_state(), random, "an Ambush does not roll");
    // Only 1 Underground Guerrilla Activates (R 4.3.2).
    assert_eq!(count(&played, "santiago", (M26, Guerrilla, Active)), 2);
    assert_eq!(count(&played, "santiago", (M26, Guerrilla, Underground)), 1);
    // Government's Base comes after its cubes there.
    let base = offered(&played, "attack:remove:government:base");
    assert!(
        !base.supported && base.explanation.contains("cube"),
        "{base:?}"
    );
    played.play(&[
        "attack:remove:government:police",
        "attack:remove:government:base",
    ]);
    assert_eq!(count(&played, "santiago", (Government, Base, Ordinary)), 0);
    assert_eq!(
        count(&played, "santiago", (Government, Police, Ordinary)),
        0
    );
    // An Ambush places a Guerrilla as a roll of 1 does.
    assert_eq!(count(&played, "santiago", (M26, Guerrilla, Underground)), 2);

    // Ambush is a Special Activity, so Government is offered a Limited Operation or the Event
    // (R 2.3.4).
    played.play(&["attack:finish"]);
    assert_eq!(box_of(&played, M26), Some("Operation + Special Activity"));
    let next = played.now().next.clone().unwrap();
    assert_eq!(next.faction, Government);
    assert_eq!(next.options, ["Pass", "Limited Operation", "Event"]);
}

/// A success removes "up to 2 enemy pieces" (R 3.3.3), so the attacker takes both, one or none
/// of 26July's 2 Guerrillas, and an Ambush is a success without the roll (R 4.3.2; #850). The
/// Attack is paid and resolved all the same, and a 1 or an Ambush still captures goods.
#[test]
fn a_success_stops_after_none_one_or_both_pieces() {
    let hidden = |faction| (faction, Guerrilla, Underground, 2);
    let stop = "attack:remove-no-more";
    // What resolves it, how many Guerrillas that Activates and how many it then places.
    for (random, method, activated, placed) in [
        (ROLLS_1, "attack:roll", 2, 1),
        (ROLLS_2, "attack:roll", 2, 0),
        (ROLLS_2, "attack:ambush", 1, 1),
    ] {
        for taken in 0..=2 {
            // Card 26, Rodríguez Loeches, prints Directorio first.
            let mut start = board(
                &[26, 5],
                &[("las-villas", 0, &[hidden(M26), hidden(Directorio)])],
            );
            start.random = random;
            let mut played = playing(start);
            played.play(&["directorio:attack", "attack:las-villas", method]);
            for _ in 0..taken {
                assert!(open(&played, stop), "{method}, {taken}");
                played.play(&["attack:remove:26july:underground"]);
            }
            if taken < 2 {
                played.play(&[stop]);
            }
            let left = |faction, state| count(&played, "las-villas", (faction, Guerrilla, state));
            assert_eq!(left(M26, Underground), 2 - taken, "{method}, {taken}");
            assert_eq!(left(Directorio, Active), activated, "{method}, {taken}");
            assert_eq!(
                left(Directorio, Underground),
                2 - activated + placed,
                "{method}, {taken}"
            );
            assert_eq!(played.now().resources[Directorio.index()], 4);
            played.play(&["attack:finish"]);
            let done = match method {
                "attack:ambush" => "Operation + Special Activity",
                _ => "Operation Only",
            };
            assert_eq!(box_of(&played, Directorio), Some(done));
        }
    }
}

/// "The 2 pieces may belong to different Factions" (R 3.3.3), Underground Guerrillas included, but
/// only "if the initial target Faction only has 1 piece in the space" (Oerjan Ariander, developer,
/// 8 Aug 2025, on R 3.1: <https://boardgamegeek.com/thread/3555816>). The Attack may also stop
/// before either (#850).
#[test]
fn the_second_piece_comes_from_the_same_faction_while_it_has_one() {
    // Card 26, Rodríguez Loeches, prints Directorio first.
    let mut start = board(
        &[26, 5],
        &[(
            "las-villas",
            0,
            &[
                (Directorio, Guerrilla, Active, 1),
                (Directorio, Guerrilla, Underground, 1),
                (M26, Guerrilla, Underground, 2),
                (Syndicate, Guerrilla, Active, 1),
            ],
        )],
    );
    start.random = ROLLS_1;
    let mut played = playing(start);
    played.play(&["directorio:attack"]);
    // Directorio's 2 Guerrillas in Havana meet cubes there. Its Guerrilla in Camagüey Province is
    // alone.
    assert_eq!(payable(&played), ["havana", "las-villas"]);
    played.play(&["attack:las-villas", "attack:roll"]);
    assert_eq!(played.now().resources[Directorio.index()], 4);
    let stop = "attack:remove-no-more";
    let from_26july = "attack:remove:26july:underground";
    let from_syndicate = "attack:remove:syndicate:active";
    let left = |played: &Match| {
        [
            count(played, "las-villas", (M26, Guerrilla, Underground)),
            count(played, "las-villas", (Syndicate, Guerrilla, Active)),
            // A 1 places an Available Guerrilla after the removals.
            count(played, "las-villas", (Directorio, Guerrilla, Underground)),
        ]
    };
    assert_eq!(offered(&played, stop).label, "Remove nothing here");
    // The commit says so beforehand, at the table and to a faction seat.
    let told = |action: &str| {
        let row = offered(&played, action);
        let to_seats = &row.preview.as_ref().unwrap().notes;
        assert!(
            row.rule_notes
                .iter()
                .eq(to_seats.iter().map(|note| &note.text))
        );
        row.rule_notes.join(" ")
    };
    assert!(told(from_26july).contains("would have to be 26July's too"));
    assert_eq!(told(from_syndicate), "");

    let mut same = played.clone();
    same.play(&[from_26july]);
    // 26July has another piece there, and the Attack may leave it.
    assert_eq!(offered(&same, stop).label, "Remove no more here");
    assert!(open(&same, stop));
    assert!(open(&same, from_26july));
    let row = offered(&same, from_syndicate);
    assert!(
        !row.supported && row.remedies.is_empty() && row.explanation.contains("R 1.4.1, 3.1"),
        "{row:?}"
    );
    same.play(&[from_26july]);
    assert_eq!(left(&same), [0, 1, 1]);
    assert_eq!(
        count(&same, "las-villas", (Directorio, Guerrilla, Active)),
        2
    );

    // Syndicate has only 1 there, so the other may be 26July's, or none.
    played.play(&[from_syndicate]);
    assert!(open(&played, stop) && open(&played, from_26july));
    let mut both = played.clone();
    both.play(&[from_26july]);
    assert_eq!(left(&both), [1, 0, 1]);
    played.play(&[stop]);
    assert_eq!(left(&played), [2, 0, 1]);
    assert!(open(&played, "attack:finish"));
}

/// Once the last cube is taken, Government's Base is what is left of the faction that the Attack has
/// targeted, so neither 26July's Guerrilla nor the Casino can be the second piece (R 3.1, 3.3.3).
#[test]
fn a_base_that_the_first_piece_uncovers_comes_before_another_faction() {
    let mut start = board(
        &[26, 5],
        &[(
            "la-habana",
            0,
            &[
                (Directorio, Guerrilla, Underground, 1),
                (Government, Police, Ordinary, 1),
                (Government, Base, Ordinary, 1),
                (M26, Guerrilla, Active, 1),
                (Syndicate, Casino, Open, 1),
            ],
        )],
    );
    start.random = ROLLS_1;
    let mut played = playing(start);
    played.play(&["directorio:attack", "attack:la-habana", "attack:ambush"]);
    let base = "attack:remove:government:base";
    let casino = "attack:remove:syndicate:open-casino";
    let from_26july = "attack:remove:26july:active";
    assert_eq!(
        offered(&played, base).remedies,
        ["Remove Police there first"]
    );
    // The last Police would leave the Base to take, and not the Casino.
    let row = offered(&played, casino);
    assert!(!row.supported && row.remedies.is_empty(), "{row:?}");

    let mut other = played.clone();
    played.play(&["attack:remove:government:police"]);
    for action in [from_26july, casino] {
        assert!(!offered(&played, action).supported, "{action}");
    }
    let actions = |played: &Match| -> Vec<String> {
        let taken = played.now().choices.iter().filter(|c| c.supported);
        let taken = taken.filter(|c| c.action().starts_with("attack:remove"));
        taken.map(|c| c.action().to_owned()).collect()
    };
    assert_eq!(actions(&played), [base, "attack:remove-no-more"]);
    played.play(&[base]);
    assert_eq!(count(&played, "la-habana", (Syndicate, Casino, Open)), 1);
    assert_eq!(count(&played, "la-habana", (M26, Guerrilla, Active)), 1);

    // 26July has only 1 piece there, so the Police may follow, or nothing.
    other.play(&[from_26july]);
    assert_eq!(
        actions(&other),
        ["attack:remove:government:police", "attack:remove-no-more"]
    );
}

/// A Casino closes in place (R 1.4.5) once no Syndicate Guerrilla, Troop or Police protects it
/// (R 3.3.3), also as the second piece of the same roll. A closed one is no target.
#[test]
fn a_casino_closes_once_its_last_protector_is_gone_and_a_closed_one_stays() {
    let mut start = board(
        &[14, 5],
        &[
            (
                "havana",
                2,
                &[
                    (Government, Police, Ordinary, 1),
                    (Syndicate, Casino, Open, 1),
                    (Syndicate, Casino, Closed, 1),
                    (M26, Guerrilla, Underground, 3),
                ],
            ),
            (
                "pinar-del-rio",
                0,
                &[
                    (Syndicate, Casino, Closed, 1),
                    (M26, Guerrilla, Underground, 6),
                ],
            ),
        ],
    );
    start.random = ROLLS_2;
    let mut played = playing(start);
    played.play(&["attack", "attack:havana", "attack:roll"]);
    let casino = "attack:remove:syndicate:open-casino";
    let guarded = offered(&played, casino);
    assert_eq!(guarded.refusal, Some(Refusal::EarlierStep));
    assert_eq!(guarded.remedies, ["Remove Police there first"]);
    played.play(&["attack:remove:government:police", casino]);
    assert_eq!(count(&played, "havana", (Syndicate, Casino, Open)), 0);
    assert_eq!(count(&played, "havana", (Syndicate, Casino, Closed)), 2);
    // A 2 captures no goods.
    assert_eq!(count(&played, "havana", (M26, Guerrilla, Active)), 3);
    assert_eq!(count(&played, "havana", (M26, Guerrilla, Underground)), 0);

    // Every roll of 6 Guerrillas succeeds, and nothing is there to remove or close.
    played.play(&["attack:pinar-del-rio", "attack:roll"]);
    assert_eq!(
        count(&played, "pinar-del-rio", (Syndicate, Casino, Closed)),
        1
    );
    assert!(open(&played, "attack:finish"));
}

/// "Insurgents without Available Guerrillas could remove" one of their own to place it (R 1.4.1).
/// With none Available and none returned, nothing is placed.
#[test]
fn with_no_guerrilla_available_an_ambush_places_a_returned_one_or_none() {
    // All 15 of 26July's Guerrillas are on the map.
    let start = board(
        &[14, 5],
        &[
            ("sierra-maestra", -2, &[(M26, Guerrilla, Underground, 12)]),
            (
                "santiago",
                0,
                &[
                    (Government, Police, Ordinary, 1),
                    (M26, Guerrilla, Underground, 3),
                ],
            ),
            ("la-habana", 1, &[(Syndicate, Casino, Open, 1)]),
        ],
    );
    let mut played = playing(start);
    played.play(&["attack", "attack:santiago"]);
    let ambush = &offered(&played, "attack:ambush").explanation;
    assert!(ambush.contains("none is Available"), "{ambush}");
    played.play(&["attack:ambush"]);
    // With nothing taken it waits for a Guerrilla too (#850).
    let mut stopped = played.clone();
    stopped.play(&["attack:remove-no-more"]);
    assert!(!offered(&stopped, "attack:place").supported);
    let mut declined = stopped.clone();
    declined.play(&["attack:place-none", "attack:finish"]);
    stopped.play(&[
        "remove",
        "remove:sierra-maestra:underground:1",
        "done-removal",
        "attack:place",
        "attack:finish",
    ]);
    for (played, own) in [(&declined, 2), (&stopped, 3)] {
        assert_eq!(
            count(played, "santiago", (M26, Guerrilla, Underground)),
            own
        );
        assert_eq!(count(played, "santiago", (Government, Police, Ordinary)), 1);
    }

    played.play(&["attack:remove:government:police"]);
    let place = offered(&played, "attack:place");
    assert!(!place.supported);
    let said = &place.explanation;
    assert!(said.contains("No 26July Guerrilla is Available"), "{said}");
    assert_eq!(place.remedies, ["Return a Guerrilla from the map"]);

    let mut returned = played.clone();
    returned.play(&[
        "remove",
        "remove:sierra-maestra:underground:1",
        "done-removal",
    ]);
    assert!(
        !returned
            .now()
            .choices
            .iter()
            .any(|c| c.action() == "attack:place-none")
    );
    returned.play(&["attack:place", "attack:finish"]);
    let hidden = (M26, Guerrilla, Underground);
    assert_eq!(count(&returned, "santiago", (M26, Guerrilla, Active)), 1);
    assert_eq!(count(&returned, "santiago", hidden), 3);
    assert_eq!(count(&returned, "sierra-maestra", hidden), 11);

    played.play(&["attack:place-none", "attack:finish"]);
    assert_eq!(count(&played, "santiago", (M26, Guerrilla, Active)), 1);
    assert_eq!(count(&played, "santiago", hidden), 2);
}

/// A piece that holds Cash gives it to the attacker (R 3.3.3, 4.5.2), which stage 3 of #785
/// brings. Until then it is refused with that reason, and the others there stay open.
#[test]
fn a_piece_with_cash_is_refused_and_the_others_there_stay_open() {
    let mut start = board(
        &[14, 5],
        &[(
            "camaguey-city",
            1,
            &[
                (Government, Police, Ordinary, 2),
                (Directorio, Guerrilla, Active, 1),
                (Syndicate, Guerrilla, Active, 1),
                (M26, Guerrilla, Underground, 3),
            ],
        )],
    );
    start.random = ROLLS_2;
    let city = start.spaces.iter_mut().find(|s| s.id == "camaguey-city");
    let holding = |faction, kind, state| CashHolder {
        faction,
        kind,
        state,
        cash: 1,
    };
    city.unwrap().cash = vec![
        holding(Government, Police, Ordinary),
        holding(Syndicate, Guerrilla, Active),
    ];
    let mut played = playing(start);
    played.play(&["attack", "attack:camaguey-city", "attack:roll"]);
    let refused = |played: &Match, action: &str| {
        let row = offered(played, action);
        let said = &row.explanation;
        assert!(!row.supported && said.contains("holds Cash"), "{row:?}");
    };
    let police = "attack:remove:government:police";
    assert!(offered(&played, police).label.contains(", no Cash"));
    refused(&played, &format!("{police}:holder"));
    refused(&played, "attack:remove:syndicate:active");
    played.play(&[police]);
    // Government's other Police would be next (R 3.1). Until its Cash can be captured the Attack
    // may go on to the piece of another faction that holds none (local policy, "Actions that Cash
    // blocks"), or stop as anywhere (#850).
    refused(&played, police);
    refused(&played, "attack:remove:syndicate:active");
    let mut other = played.clone();
    let turns = "attack:remove:directorio:active";
    let said = &offered(&other, turns).explanation;
    assert!(
        said.contains("still take of Government's pieces there holds Cash")
            && said.contains("local policy")
    );
    other.play(&[turns, "attack:finish"]);
    played.play(&["attack:remove-no-more", "attack:finish"]);
    assert_eq!(
        count(&played, "camaguey-city", (Government, Police, Ordinary)),
        1
    );
}

/// A Limited Attack is in just 1 space and takes no Ambush (R 2.3.5). An economic center costs
/// 1 Resource like any other space (R 3.3.3).
#[test]
fn a_limited_attack_takes_one_space_and_no_ambush() {
    let center = "ec-oriente-sierra";
    let mut start = board(
        &[26, 5],
        &[
            (
                center,
                0,
                &[
                    (Government, Troops, Ordinary, 3),
                    (M26, Guerrilla, Underground, 2),
                ],
            ),
            (
                "santiago",
                0,
                &[
                    (Government, Police, Ordinary, 1),
                    (M26, Guerrilla, Underground, 1),
                ],
            ),
        ],
    );
    start.random = ROLLS_1;
    let mut played = playing(start);
    played.play(&[
        "directorio:rally",
        "paid-rally:camaguey-province:place:1",
        "paid-rally:finish",
        "government:pass",
        "attack",
    ]);
    assert!(!open(&played, "attack:finish"));
    played.play(&[&format!("attack:{center}")]);
    assert_eq!(played.now().resources[M26.index()], 9);
    let ambush = offered(&played, "attack:ambush");
    assert!(!ambush.supported && ambush.explanation.contains("R 2.3.5"));
    let troops = "attack:remove:government:troops";
    played.play(&["attack:roll", troops, troops]);
    assert_eq!(count(&played, center, (Government, Troops, Ordinary)), 1);
    assert_eq!(count(&played, center, (M26, Guerrilla, Underground)), 1);
    assert_eq!(payable(&played), [""; 0], "Santiago stays out of reach");
    played.play(&["attack:finish"]);
    assert_eq!(box_of(&played, M26), Some("Limited Operation"));
}

/// Ambush needs an Underground Guerrilla in the Attack space (R 4.3.2). The menu says so where no
/// Attack space has one, and an open Attack names another space that has.
#[test]
fn an_ambush_needs_an_underground_guerrilla_in_the_space() {
    let mut start = board(
        &[14, 5],
        &[
            (
                "havana",
                2,
                &[
                    (Government, Police, Ordinary, 1),
                    (M26, Guerrilla, Active, 1),
                ],
            ),
            ("santiago", 0, &[(M26, Guerrilla, Underground, 1)]),
            ("la-habana", 1, &[(M26, Guerrilla, Underground, 1)]),
        ],
    );
    let menu = playing(start.clone());
    assert!(open(&menu, "attack"));
    let row = offered(&menu, "attack:ambush");
    assert_eq!(row.refusal, Some(Refusal::Rules), "{row:?}");
    assert_eq!(row.remedies, [""; 0]);

    // With a Police in Santiago too, 26July's Underground Guerrilla there meets an enemy.
    let police = start.spaces.iter().find(|s| s.id == "havana");
    let police = police.unwrap().pieces[0].clone();
    let city = start.spaces.iter_mut().find(|s| s.id == "santiago");
    city.unwrap().pieces.push(police);
    start.random = ROLLS_1;
    let mut played = playing(start);
    let row = offered(&played, "attack:ambush");
    assert_eq!(row.remedies, ["Choose Attack and pay for a space"]);
    played.play(&["attack", "attack:havana"]);
    let row = offered(&played, "attack:ambush");
    assert_eq!(row.refusal, Some(Refusal::EarlierStep), "{row:?}");
    assert_eq!(row.remedies, ["Ambush in another space"]);
    played.play(&[
        "attack:roll",
        "attack:remove:government:police",
        "attack:santiago",
    ]);
    assert!(open(&played, "attack:ambush"));
}

/// An Attack reopens between its spaces and inside one, and a save of the last format, whose
/// Attack had one space, stays as it was.
#[test]
fn an_open_attack_reopens_as_it_was_and_a_format_57_save_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("attack.json");
    let mut start = board(
        &[14, 5],
        &[
            (
                "havana",
                2,
                &[
                    (Government, Police, Ordinary, 2),
                    (M26, Guerrilla, Underground, 2),
                ],
            ),
            (
                "santiago",
                0,
                &[
                    (Government, Police, Ordinary, 2),
                    (M26, Guerrilla, Underground, 1),
                ],
            ),
        ],
    );
    start.random = ROLLS_1;
    let mut play = Session::create_from(&path, start).unwrap();
    let police = "attack:remove:government:police";
    for action in [
        "attack",
        "attack:havana",
        "attack:roll",
        police,
        police,
        "attack:santiago",
        "attack:ambush",
        police,
        police,
        "attack:finish",
    ] {
        act(&mut play, action);
        let seen = play.observe();
        drop(play);
        play = Session::open(&path, None).unwrap();
        assert_eq!(play.observe(), seen, "{action}");
    }
    drop(play);

    let previous = unfolded_record_replacement::previous_path(&path);
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["identity"]["format"] = serde_json::json!("57");
    std::fs::write(&path, reseal(&record)).unwrap();
    let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
    let before = files();
    let error = Session::open(&path, None).err().unwrap().to_string();
    let why = "in format 57; this build reads format 61";
    assert!(error.contains(why), "{error}");
    assert_eq!(files(), before);
}
