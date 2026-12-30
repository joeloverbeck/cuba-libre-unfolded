//! What Back promises before the first Operation effect (#870) and the actions the
//! faction can take when it gets there (R 2.3.3–5).
use super::{
    any_role::offered, random_play::Match, routes, syndicate_march_terror::syndicate_start,
};
use cuba_libre_unfolded::{
    CashHolder,
    Faction::{self, Directorio, Government, Syndicate},
    Kind, Start,
    State::{Active, Underground},
    faction_seats::{Player, View},
};

/// Check the promise in both views before submitting Back as its owner, then
/// compare the returned action menu with the worked position.
#[track_caller]
fn check_back(played: &mut Match, faction: Faction, alternatives: &str, actions: &[&str]) {
    let before = played.now();
    let back = offered(played, "back-to-choice");
    assert_eq!(back.owner, faction);
    let promise = format!("{} may choose {alternatives} (", faction.name());
    assert!(back.explanation.contains(&promise), "{}", back.explanation);
    let seat = View::of(
        before,
        played.reports.all(),
        &[],
        faction,
        [Player::Agent; 4],
    );
    let offer = seat.choices.iter().find(|c| c.id == back.id).unwrap();
    assert_eq!(offer.explanation, back.explanation);
    let resources = before.resources;
    played.play(&["back-to-choice"]);
    let returned = played.now();
    assert_eq!(returned.owner, faction);
    assert_eq!(returned.resources, resources);
    assert!(returned.transfer.is_none());
    let menu: Vec<_> = returned
        .choices
        .iter()
        .filter(|c| c.owner == faction && c.supported && !c.action().starts_with("cash-transfer:"))
        .map(|c| c.action())
        .collect();
    assert_eq!(menu, actions);
}

#[test]
fn construct_names_only_the_operations_syndicate_can_open() {
    // Card 42 has no playable Event. Standard Deployment has no Syndicate Guerrillas.
    let mut played = Match::at(Start::standard(2).game().unwrap());
    played.play(&["syndicate:construct"]);
    check_back(
        &mut played,
        Syndicate,
        "Pass, Rally or Construct",
        &["syndicate:pass", "syndicate:rally", "syndicate:construct"],
    );
}

#[test]
fn the_manifesto_is_one_event_for_each_faction_replacing_a_pass() {
    let mut played = Match::at(Start::standard(132).game().unwrap());
    played.play(&["pass", "directorio:pass", "syndicate:construct"]);
    check_back(
        &mut played,
        Syndicate,
        "Pass, the Event, Rally or Construct",
        &[
            "syndicate:pass",
            "event",
            "syndicate:rally",
            "syndicate:construct",
        ],
    );
    played.play(&["syndicate:pass"]);
    let actions = [
        "government:pass",
        "event",
        "government:train",
        "government:garrison",
        "government:sweep",
        "government:assault",
    ];
    for operation in &actions[2..] {
        played.play(&[operation]);
        check_back(
            &mut played,
            Government,
            "Pass, the Event, Train, Garrison, Sweep or Assault",
            &actions,
        );
    }
}

#[test]
fn limited_construct_names_march_and_terror_only_with_qualifying_guerrillas() {
    // R 2.3.4–5, 3.3.2 and 3.3.4. One Active Guerrilla can March, but Limited
    // Terror needs an Underground one. Only the Rally with Infiltrate leaves the Event.
    for (guerrillas, operations, ids) in [
        (&[][..], "Limited Rally or Limited Construct", &[][..]),
        (
            &[("ec-pinar-la-habana", Active, 1)],
            "Limited Rally, Limited March or Limited Construct",
            &["syndicate:march"],
        ),
        (
            &[("havana", Underground, 1), ("oriente", Underground, 1)],
            "Limited Rally, Limited March, Limited Terror or Limited Construct",
            &["syndicate:march", "syndicate:terror"],
        ),
    ] {
        let start = syndicate_start(17, guerrillas);
        for infiltrate in [false, true] {
            let mut played = Match::at(start.game().unwrap());
            played.play(&["rally"]);
            let mut actions = vec!["syndicate:pass"];
            let mut names = String::from("Pass, ");
            if infiltrate {
                played.play(&["infiltrate", "infiltrate:santiago:remove"]);
                actions.extend(["event:unshaded", "event:shaded"]);
                names.push_str("either Event text, ");
            }
            played.play(&[
                "paid-rally:sierra-maestra:place:1",
                "paid-rally:finish",
                "directorio:pass",
                "government:pass",
                "syndicate:limited-operation",
            ]);
            names.push_str(operations);
            actions.push("syndicate:limited-rally");
            actions.extend_from_slice(ids);
            actions.push("syndicate:limited-operation");
            check_back(&mut played, Syndicate, &names, &actions);
            if infiltrate && guerrillas.len() == 2 {
                played.play(&["syndicate:limited-operation", "transfer", "ask:0:1"]);
                assert_eq!(played.now().owner, Government);
                check_back(&mut played, Syndicate, &names, &actions);
            }
        }
    }
}

const PASS_AND_ALL_FOUR: [&str; 5] = [
    "syndicate:pass",
    "syndicate:rally",
    "syndicate:march",
    "syndicate:terror",
    "syndicate:construct",
];

#[test]
fn after_the_twelve_the_asker_can_return_to_all_four_operations() {
    let tie = routes::HAVANA_TIE;
    let mut played = Match::played(tie.seed, tie.decisions);
    played.play(&["event:shaded", routes::SPLIT]);
    for transfer in [&[][..], &["transfer", "ask:0:1"], &["transfer", "give:0:1"]] {
        played.play(&["syndicate:construct"]);
        played.play(transfer);
        check_back(
            &mut played,
            Syndicate,
            "Pass, Rally, March, Terror or Construct",
            &PASS_AND_ALL_FOUR,
        );
    }
    // The gift stands. Withdrawing the earlier request moved nothing (R 1.5.1).
    assert_eq!(played.now().resources, [9, 0, 4, 15]);
}

#[test]
fn the_shaded_event_enters_the_list_when_a_cash_transfer_opens_it() {
    // The Twelve must remove two of Havana's three Guerrillas. Only one is
    // free of Cash until Syndicate transfers its marker.
    let mut start = syndicate_start(20, &[("havana", Underground, 1)]);
    let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    for faction in [Syndicate, Directorio] {
        havana.cash.push(CashHolder {
            faction,
            kind: Kind::Guerrilla,
            state: Underground,
            cash: 1,
        });
    }
    let mut played = Match::at(start.game().unwrap());
    played.play(&["pass", "directorio:pass", "syndicate:construct"]);
    check_back(
        &mut played,
        Syndicate,
        "Pass, Rally, March, Terror or Construct",
        &PASS_AND_ALL_FOUR,
    );
    played.play(&[
        "syndicate:construct",
        "cash-transfer:havana:syndicate:underground:1:to:government:police",
    ]);
    check_back(
        &mut played,
        Syndicate,
        "Pass, the shaded Event, Rally, March, Terror or Construct",
        &[
            "syndicate:pass",
            "event:shaded",
            "syndicate:rally",
            "syndicate:march",
            "syndicate:terror",
            "syndicate:construct",
        ],
    );
}
