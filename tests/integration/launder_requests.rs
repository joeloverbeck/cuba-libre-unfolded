//! #808: the acting faction asks another to spend a Cash marker for its Launder. R 2.3.6:
//! "Alternatively, a different Faction may remove its own Cash marker to enable the 1st or 2nd
//! Eligible Faction to execute such a free Operation. A Faction may only benefit from 1 such Cash
//! marker per card." Expected results are worked by hand from the Living Rules, the rulings in
//! `docs/research/launder-and-cash-ransom.md` and the owner's decision that the acting faction
//! asks, never taken from the game's own output.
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
    CardActionKind, Faction, Game, Kind, LaunderPhase, Operation, Start, State,
    faction_seats::{Player, View},
    save::Session,
};

use Faction::*;
use Kind::*;
use State::*;

fn ug(faction: Faction) -> (Faction, Kind, State) {
    (faction, Guerrilla, Underground)
}

/// Card 17, where 26July is 1st Eligible and Directorio 2nd (M D G S), with plenty of Resources.
fn card_17(spaces: &[Prepared]) -> Start {
    let mut start = board(&[17, 5], spaces);
    start.resources = [20, 20, 20, 20];
    start
}

fn resources(played: &Match, faction: Faction) -> u8 {
    played.now().resources[faction.index()]
}

/// The choices that `faction` may submit now, without the Cash transfers that it may make beside
/// any decision (R 4.5.2).
fn open_to(played: &Match, faction: Faction) -> Vec<&str> {
    let choices = played.now().choices.iter();
    choices
        .filter(|c| c.owner == faction && c.supported)
        .map(|c| c.action())
        .filter(|action| !action.starts_with("cash-transfer:"))
        .collect()
}

/// Why `action` is listed and closed.
fn closed(played: &Match, action: &str) -> String {
    let row = offered(played, action);
    assert!(!row.supported, "{action} is open");
    row.explanation.to_string()
}

/// 26July has 2 Guerrillas in Oriente and none of its pieces holds Cash. Directorio has 2 Cash
/// with one Guerrilla in Las Villas and 1 with another in Camagüey Province.
pub(super) fn directorio_has_the_cash() -> Start {
    let start = card_17(&[
        ("oriente", 0, &[(M26, Guerrilla, Underground, 2)]),
        ("las-villas", 0, &[(Directorio, Guerrilla, Underground, 2)]),
        (
            "camaguey-province",
            0,
            &[(Directorio, Guerrilla, Underground, 1)],
        ),
    ]);
    let start = holding(start, "las-villas", &[(ug(Directorio), 2)]);
    holding(start, "camaguey-province", &[(ug(Directorio), 1)])
}

/// A request that is declined, one withdrawn after the next payment, and one agreed to after the
/// next, whose free March spends the marker: every state of a request and of what follows it.
const THREE_REQUESTS: [&str; 19] = [
    "rally",
    "paid-rally:oriente:place:1",
    "launder",
    "launder:ask:directorio",
    "launder:decline",
    "paid-rally:camaguey-province:place:1",
    "launder",
    "launder:ask:directorio",
    "withdraw-request",
    "paid-rally:sierra-maestra:place:1",
    "launder",
    "launder:ask:directorio",
    "launder:cash:las-villas:directorio:underground:1",
    "march",
    "march:origin:sierra-maestra",
    "march:destination:oriente",
    "march:group:3:0",
    "march:finish",
    "paid-rally:finish",
];

/// The same states for the seats' views (`faction_seats`) and the Cash transfers offered in each
/// (`cash_transfer_offers`).
pub(super) fn positions() -> Vec<Vec<Game>> {
    let mut game = directorio_has_the_cash().game().unwrap();
    let mut out = vec![game.clone()];
    for action in THREE_REQUESTS {
        explore::choose(&mut game, action);
        out.push(game.clone());
    }
    vec![out]
}

/// 26July Rallies in Oriente, asks Directorio, which chooses the marker, and Marches for free. The
/// marker leaves with the March, and Directorio plays next as 2nd Eligible as if nothing was asked.
#[test]
fn a_faction_without_cash_asks_another_which_chooses_the_marker() {
    let mut played = playing(directorio_has_the_cash());
    played.play(&["rally", "paid-rally:oriente:place:1"]);
    let paid = resources(&played, M26);
    assert_eq!(paid, 19);
    played.play(&["launder"]);
    assert_eq!(played.now().owner, M26);
    assert_eq!(
        open_to(&played, M26),
        ["launder:ask:directorio", "launder:back"]
    );

    played.play(&["launder:ask:directorio"]);
    let view = played.now();
    assert_eq!((view.owner, view.executing), (Directorio, Some(M26)));
    let launder = view.launder.as_ref().unwrap();
    assert_eq!(launder.faction, M26);
    assert_eq!(launder.phase, LaunderPhase::Asking);
    assert_eq!(launder.asked, Some(Directorio));
    assert_eq!(
        open_to(&played, Directorio),
        [
            "launder:cash:las-villas:directorio:underground:1",
            "launder:cash:camaguey-province:directorio:underground:1",
            "launder:decline",
        ]
    );
    assert_eq!(open_to(&played, M26), ["withdraw-request"]);

    played.play(&["launder:cash:las-villas:directorio:underground:1"]);
    assert_eq!(played.now().owner, M26);
    assert!(offered(&played, "march").supported);
    assert_eq!(played.now().cash_available, 1, "nothing has left yet");
    played.play(&[
        "march",
        "march:origin:oriente",
        "march:destination:camaguey-province",
        "march:group:3:0",
    ]);
    assert_eq!(played.now().cash_available, 1, "only planned");
    played.play(&["march:finish"]);
    assert_eq!(
        held_in(&played, "las-villas"),
        [(Directorio, Guerrilla, Underground, 1)]
    );
    assert_eq!(played.now().cash_available, 2);
    assert_eq!(count(&played, "camaguey-province", ug(M26)), 3);
    assert_eq!(resources(&played, M26), paid, "the March is free");

    // 26July has benefited from its one marker on this card, and used no Special Activity.
    assert_eq!(played.now().owner, M26);
    assert!(closed(&played, "launder").contains("already used Launder"));
    assert!(closed(&played, "infiltrate").contains("has used Launder"));
    played.play(&["paid-rally:finish"]);
    let eligibility = &played.now().eligibility;
    assert_eq!(
        eligibility.card_actions[0].kind,
        CardActionKind::OperationOnly(Operation::Rally)
    );
    assert_eq!(
        eligibility.card_actions.len(),
        1,
        "Directorio has not acted"
    );
    assert_eq!(
        (played.now().owner, eligibility.second),
        (Directorio, Some(Directorio))
    );
    assert_cash_clean(played.now());
}

/// Declining, and withdrawing, cost nothing and close nothing: 26July goes on with its Rally and
/// may still use a Special Activity. Directorio is not asked again at that point of the Rally, but
/// it is after 26July pays for another space, and after Resources move.
#[test]
fn a_request_that_comes_to_nothing_leaves_the_operation_as_it_was() {
    for answer in ["launder:decline", "withdraw-request"] {
        let mut played = playing(directorio_has_the_cash());
        played.play(&["rally", "paid-rally:oriente:place:1"]);
        let before = played.now().clone();
        let asks = ["launder", "launder:ask:directorio", answer];
        played.play(&asks);
        // No Cash is left to choose or ask for here, so the Rally goes on at once.
        let after = played.now();
        assert_eq!((after.owner, after.executing), (M26, Some(M26)), "{answer}");
        assert!(after.launder.is_none(), "{answer}");
        assert_eq!(after.resources, before.resources);
        assert_eq!(after.spaces, before.spaces);
        assert_eq!(after.eligibility, before.eligibility);
        assert!(offered(&played, "infiltrate").supported);
        assert!(offered(&played, "paid-rally:sierra-maestra:place:1").supported);
        let why = closed(&played, "launder");
        assert!(why.contains("has asked Directorio already"), "{why}");

        played.play(&["paid-rally:sierra-maestra:place:1"]);
        played.play(&asks);
        assert!(!offered(&played, "launder").supported, "asked here too");
        played.play(&["transfer", "give:2:1"]);
        assert!(offered(&played, "launder").supported);
        played.play(&["launder"]);
        assert!(offered(&played, "launder:ask:directorio").supported);
    }
}

/// One owner is asked at a time, and another may be asked when it declines. Going back from the
/// Launder does not let a faction be asked twice at the same point.
#[test]
fn each_owner_is_asked_once_at_one_point_of_the_operation() {
    let mut start = directorio_has_the_cash();
    let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    havana.pieces = vec![cuba_libre_unfolded::Group {
        faction: Government,
        kind: Police,
        state: Ordinary,
        count: 1,
    }];
    let mut played = playing(holding(
        start,
        "havana",
        &[((Government, Police, Ordinary), 1)],
    ));
    played.play(&["rally", "paid-rally:oriente:place:1", "launder"]);
    assert_eq!(
        open_to(&played, M26),
        [
            "launder:ask:government",
            "launder:ask:directorio",
            "launder:back"
        ]
    );
    played.play(&["launder:ask:directorio", "launder:decline"]);
    assert_eq!(
        open_to(&played, M26),
        ["launder:ask:government", "launder:back"]
    );
    assert!(closed(&played, "launder:ask:directorio").contains("asked at this point already"));
    played.play(&["launder:back", "launder"]);
    assert!(!offered(&played, "launder:ask:directorio").supported);

    // Government agrees, and then 26July goes back: Government keeps its Cash.
    played.play(&[
        "launder:ask:government",
        "launder:cash:havana:government:police:1",
        "march",
        "back-to-choice",
    ]);
    assert!(offered(&played, "march").supported, "it may choose another");
    played.play(&["launder:back"]);
    assert_eq!(
        held_in(&played, "havana"),
        [(Government, Police, Ordinary, 1)]
    );
    assert_eq!(played.now().cash_available, 0);
    assert!(offered(&played, "infiltrate").supported, "nothing was used");
    assert!(closed(&played, "launder").contains("has asked Government and Directorio already"));
}

/// Resources that move reopen asking, even where a second transfer undoes the first.
#[test]
fn an_owner_can_be_asked_again_after_transfers_that_cancel_out() {
    let mut played = playing(directorio_has_the_cash());
    played.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "launder:ask:directorio",
        "launder:decline",
    ]);
    let before = played.now().resources;
    assert!(closed(&played, "launder").contains("has asked Directorio already"));
    // A request that moves nothing changes nothing.
    played.play(&["transfer", "ask:2:1", "authorize:0"]);
    assert!(closed(&played, "launder").contains("has asked Directorio already"));
    played.play(&["transfer", "give:2:1", "transfer", "ask:2:1", "authorize:1"]);
    assert_eq!(played.now().resources, before);
    assert!(offered(&played, "launder").supported);
    played.play(&["launder", "launder:ask:directorio"]);
    assert_eq!(played.now().owner, Directorio);
}

/// 26July has Cash of its own, and may keep it: the menu has both its marker and the request.
#[test]
fn a_faction_with_cash_may_keep_its_own() {
    let start = holding(directorio_has_the_cash(), "oriente", &[(ug(M26), 1)]);
    let mut played = playing(start);
    played.play(&["rally", "paid-rally:sierra-maestra:place:1", "launder"]);
    let own = "launder:cash:oriente:26july:underground:1";
    assert_eq!(
        open_to(&played, M26),
        [own, "launder:ask:directorio", "launder:back"]
    );
    // Its own marker is no answer of Directorio's, and Directorio's is not 26July's to choose.
    played.play(&["launder:ask:directorio"]);
    assert!(
        open_to(&played, Directorio)
            .iter()
            .all(|action| *action != own)
    );
    played.play(&["launder:decline"]);
    assert_eq!(open_to(&played, M26), [own, "launder:back"]);
    played.play(&["launder:back", "paid-rally:oriente:place:1", "launder"]);
    played.play(&[
        "launder:ask:directorio",
        "launder:cash:camaguey-province:directorio:underground:1",
        "march",
        "march:origin:sierra-maestra",
        "march:destination:oriente",
        "march:group:3:0",
        "march:finish",
    ]);
    assert_eq!(
        held_in(&played, "oriente"),
        [(M26, Guerrilla, Underground, 1)]
    );
    assert_eq!(held_in(&played, "camaguey-province"), []);
    assert_eq!(played.now().cash_available, 1);
}

/// R 2.3.6 names "a different Faction", so each of the three others can enable each faction.
#[test]
fn each_faction_asks_each_other() {
    let holders = [
        (Government, "la-habana", (Government, Troops, Ordinary)),
        (M26, "sierra-maestra", ug(M26)),
        (Directorio, "las-villas", ug(Directorio)),
        (Syndicate, "camaguey-province", ug(Syndicate)),
    ];
    let pays_and_marches = |asker: Faction| -> (u8, [&str; 2], &'static [&'static str]) {
        match asker {
            Government => (
                1,
                ["government:assault", "assault:havana:26july"],
                &[
                    "government:sweep",
                    "sweep:dest:add:matanzas",
                    "sweep:commit",
                    "sweep:finish",
                ],
            ),
            M26 => (
                17,
                ["rally", "paid-rally:oriente:place:1"],
                &[
                    "march",
                    "march:origin:sierra-maestra",
                    "march:destination:oriente",
                    "march:group:2:0",
                    "march:finish",
                ],
            ),
            Directorio => (
                25,
                ["directorio:rally", "paid-rally:oriente:place:1"],
                &[
                    "directorio:march",
                    "march:origin:las-villas",
                    "march:destination:camaguey-province",
                    "march:group:2:0",
                    "march:finish",
                ],
            ),
            Syndicate => (
                37,
                ["syndicate:rally", "paid-rally:oriente:place:1"],
                &[
                    "syndicate:march",
                    "march:origin:camaguey-province",
                    "march:destination:las-villas",
                    "march:group:2:0",
                    "march:finish",
                ],
            ),
        }
    };
    for asker in Faction::ALL {
        for (owner, space, piece) in holders {
            if owner == asker {
                continue;
            }
            let pair = format!("{} asks {}", asker.name(), owner.name());
            let (card, pays, free) = pays_and_marches(asker);
            let mut start = board(
                &[card, 5],
                &[
                    (
                        "havana",
                        0,
                        &[
                            (Government, Troops, Ordinary, 2),
                            (M26, Guerrilla, Active, 1),
                        ],
                    ),
                    ("la-habana", 0, &[(Government, Troops, Ordinary, 2)]),
                    ("sierra-maestra", 0, &[(M26, Guerrilla, Underground, 2)]),
                    ("las-villas", 0, &[(Directorio, Guerrilla, Underground, 2)]),
                    (
                        "camaguey-province",
                        0,
                        &[(Syndicate, Guerrilla, Underground, 2)],
                    ),
                ],
            );
            start.resources = [20, 20, 20, 20];
            let mut played = playing(holding(start, space, &[(piece, 1)]));
            played.play(&pays);
            let eligibility = played.now().eligibility.clone();
            let paid = resources(&played, asker);
            played.play(&["launder", &format!("launder:ask:{}", owner.slug())]);
            assert_eq!(played.now().owner, owner, "{pair}");
            let marker = open_to(&played, owner)[0].to_owned();
            played.play(&[&marker]);
            assert_eq!(played.now().owner, asker, "{pair}");
            assert_eq!(held_in(&played, space).len(), 1, "{pair}");
            played.play(free);
            assert_eq!(held_in(&played, space), [], "{pair}");
            assert_eq!(played.now().cash_available, 4, "{pair}");
            assert_eq!(resources(&played, asker), paid, "{pair}: free");
            assert_eq!(played.now().owner, asker, "{pair}: its Operation goes on");
            assert_eq!(
                played.now().eligibility,
                eligibility,
                "{pair}: R 2.3.3 unchanged"
            );
            assert!(
                closed(&played, "launder").contains("already used Launder"),
                "{pair}"
            );
            assert_cash_clean(played.now());
        }
    }
}

/// Ariander (26 March and 6 April 2021): any faction's Cash may be spent, even by one that has
/// acted on the card or used a Special Activity there. Here Syndicate Rallies with Profit, which
/// places the Cash, and then spends a marker for Government's Limited Operation. Syndicate's own
/// record stays as it was.
#[test]
fn a_faction_that_has_acted_with_a_special_activity_is_asked() {
    let mut start = board(
        &[37, 5],
        &[(
            "havana",
            0,
            &[
                (Government, Troops, Ordinary, 2),
                (M26, Guerrilla, Active, 1),
                (Syndicate, Guerrilla, Underground, 1),
                (Syndicate, Casino, Open, 1),
            ],
        )],
    );
    start.resources = [20, 20, 20, 20];
    let mut played = playing(start);
    played.play(&[
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
        "paid-rally:finish",
    ]);
    assert_eq!(played.now().owner, Government);
    let recorded = played.now().eligibility.clone();
    assert!(matches!(
        recorded.card_actions[0].kind,
        CardActionKind::OperationWithSpecialActivity { .. }
    ));
    played.play(&[
        "government:assault",
        "assault:havana:26july",
        "launder",
        "launder:ask:syndicate",
        "launder:cash:havana:syndicate:underground:1",
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:commit",
        "sweep:finish",
    ]);
    assert_eq!(held_in(&played, "havana"), []);
    assert_eq!(played.now().eligibility, recorded);
    played.play(&["end-assault"]);
    let actions = &played.now().eligibility.card_actions;
    assert_eq!(actions[0], recorded.card_actions[0]);
    assert_eq!(
        actions[1].kind,
        CardActionKind::LimitedOperation(Operation::Assault)
    );
}

/// "A Faction may only benefit from 1 such Cash marker per card" limits who benefits, not who
/// pays: Directorio spends one for 26July, and one of its own when it acts as 2nd Eligible.
#[test]
fn the_limit_of_one_marker_is_the_acting_factions() {
    let mut played = playing(directorio_has_the_cash());
    played.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "launder:ask:directorio",
        "launder:cash:las-villas:directorio:underground:1",
        "march",
        "march:origin:oriente",
        "march:destination:sierra-maestra",
        "march:group:3:0",
        "march:finish",
    ]);
    assert!(closed(&played, "launder").contains("may benefit from 1 Cash marker"));
    played.play(&["paid-rally:finish"]);
    assert_eq!(played.now().owner, Directorio);
    played.play(&[
        "directorio:limited-operation",
        "paid-rally:las-villas:place:1",
        "launder",
    ]);
    // Nobody else has Cash, and its two holders are two different choices.
    assert_eq!(
        open_to(&played, Directorio),
        [
            "launder:cash:las-villas:directorio:underground:1",
            "launder:cash:camaguey-province:directorio:underground:1",
            "launder:back",
        ]
    );
}

/// R 2.3.6: nobody Launders before paying for the Operation, or where no Cash is on the map.
#[test]
fn a_launder_needs_a_payment_and_cash_on_the_map() {
    let mut played = playing(directorio_has_the_cash());
    played.play(&["rally"]);
    assert!(closed(&played, "launder").contains("26July has paid nothing for Rally yet"));
    let bare = card_17(&[("oriente", 0, &[(M26, Guerrilla, Underground, 2)])]);
    let mut bare = playing(bare);
    bare.play(&["rally", "paid-rally:oriente:place:1"]);
    assert!(closed(&bare, "launder").contains("No piece on the map holds Cash"));
}

/// The request may also come after a space is paid for and before it is resolved. The payment
/// stays when the owner declines, and the space is then resolved.
#[test]
fn a_space_is_paid_for_before_the_request_and_resolved_after_it() {
    for agrees in [true, false] {
        let mut played = playing(directorio_has_the_cash());
        played.play(&["rally"]);
        let before = resources(&played, M26);
        played.play(&["launder:rally:oriente", "launder:ask:directorio"]);
        assert_eq!(resources(&played, M26), before - 1);
        if agrees {
            played.play(&[
                "launder:cash:camaguey-province:directorio:underground:1",
                "march",
                "march:origin:oriente",
                "march:destination:sierra-maestra",
                "march:group:2:0",
                "march:finish",
            ]);
        } else {
            played.play(&["launder:decline"]);
        }
        assert_eq!(played.now().owner, M26);
        played.play(&["paid-rally:oriente:place:1", "paid-rally:finish"]);
        assert_eq!(resources(&played, M26), before - 1, "paid once");
        let there = if agrees { 1 } else { 3 };
        assert_eq!(count(&played, "oriente", ug(M26)), there);
    }
}

/// R 4.5.2: "The owner may transfer the Cash ... at any time", so also while it is asked. Once it
/// has chosen a marker, the Cash in that space stays until the marker leaves.
#[test]
fn an_asked_owner_may_still_transfer_its_cash() {
    let mut played = playing(directorio_has_the_cash());
    played.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "launder:ask:directorio",
    ]);
    let transfers = |played: &Match| -> Vec<String> {
        let choices = played.now().choices.iter();
        choices
            .filter(|c| c.supported && c.action().starts_with("cash-transfer:las-villas:"))
            .map(|c| c.action().to_owned())
            .collect()
    };
    let one =
        "cash-transfer:las-villas:directorio:underground:1:to:directorio:underground:amount:1";
    assert!(transfers(&played).iter().any(|action| action == one));
    played.play(&[one]);
    assert_eq!(played.now().owner, Directorio, "still asked");
    // Two alike pieces with 1 Cash each leave the same position, so they are one choice.
    assert_eq!(
        open_to(&played, Directorio),
        [
            "launder:cash:las-villas:directorio:underground:1",
            "launder:cash:camaguey-province:directorio:underground:1",
            "launder:decline",
        ]
    );
    played.play(&["launder:cash:las-villas:directorio:underground:1"]);
    assert_eq!(transfers(&played), Vec::<String>::new());
}

/// The marker leaves with the free Operation's first effect, so that effect finds the board
/// without it. In La Habana, a Province, 2 Troops remove 1 Guerrilla and 4 remove 2 (R 3.2.4). Once
/// Directorio's marker there is spent, its 3 Active Guerrillas are alike, and nothing asks
/// Directorio where Cash goes.
#[test]
fn a_free_assault_finds_the_board_without_the_asked_factions_marker() {
    let active = (Directorio, Guerrilla, Active);
    let start = board(
        &[1, 5],
        &[
            (
                "havana",
                0,
                &[
                    (Government, Troops, Ordinary, 2),
                    (M26, Guerrilla, Active, 1),
                ],
            ),
            (
                "la-habana",
                0,
                &[
                    (Government, Troops, Ordinary, 2),
                    (Directorio, Guerrilla, Active, 3),
                ],
            ),
        ],
    );
    let mut played = playing(holding(start, "la-habana", &[(active, 1)]));
    let space_choices = |played: &Match| -> Vec<String> {
        let choices = played.now().choices.iter();
        choices
            .map(|c| c.action().to_owned())
            .filter(|action| action.starts_with("assault:la-habana:directorio"))
            .collect()
    };
    played.play(&["government:assault", "assault:havana:26july"]);
    assert!(
        space_choices(&played).len() > 1,
        "with the Cash on the map, which Guerrilla leaves is a choice"
    );
    let before = count(&played, "la-habana", active);
    played.play(&[
        "launder",
        "launder:ask:directorio",
        "launder:cash:la-habana:directorio:active:1",
        "government:assault",
    ]);
    assert_eq!(space_choices(&played), ["assault:la-habana:directorio"]);
    played.play(&["assault:la-habana:directorio"]);
    assert_eq!(played.now().owner, Government, "nobody is asked about Cash");
    assert_eq!(held_in(&played, "la-habana"), []);
    assert_eq!(played.now().cash_available, 4);
    assert!(count(&played, "la-habana", active) < before);
    assert_cash_clean(played.now());
}

/// A free Garrison moves a Troop with Government's own Cash out of the space where Directorio's
/// marker pays. The Troop keeps its Cash: only Directorio's leaves.
#[test]
fn the_asked_factions_marker_leaves_the_cash_of_moving_cubes() {
    let start = board(
        &[1, 5],
        &[
            (
                "havana",
                0,
                &[
                    (Government, Troops, Ordinary, 2),
                    (M26, Guerrilla, Active, 1),
                ],
            ),
            (
                "la-habana",
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (Directorio, Guerrilla, Underground, 1),
                ],
            ),
        ],
    );
    let troops = (Government, Troops, Ordinary);
    let start = holding(start, "la-habana", &[(troops, 1), (ug(Directorio), 1)]);
    let mut played = playing(start);
    played.play(&[
        "government:assault",
        "assault:havana:26july",
        "launder",
        "launder:ask:directorio",
        "launder:cash:la-habana:directorio:underground:1",
        "government:garrison",
        "garrison:origin:la-habana",
        "garrison:destination:havana",
        "garrison:quantity:troops:cash:1:add",
        "garrison:plan-move",
    ]);
    let items: Vec<&str> = offered(&played, "garrison:commit-moves")
        .on_commit()
        .iter()
        .map(|item| item.text.as_str())
        .collect();
    assert!(
        items.contains(&"Launder · La Habana: 1 Cash leaves Directorio's Guerrilla for Available"),
        "{items:?}"
    );
    let moved = items
        .iter()
        .find(|text| text.starts_with("Move La Habana → Havana"))
        .unwrap_or_else(|| panic!("no Garrison move in {items:?}"));
    assert!(moved.contains("Cash"), "{moved}");
    let available: Vec<&str> = items
        .iter()
        .copied()
        .filter(|text| text.starts_with("Cash Available "))
        .collect();
    assert_eq!(available, ["Cash Available 2 → 3"], "{items:?}");
    played.play(&["garrison:commit-moves"]);
    assert_eq!(held_in(&played, "la-habana"), []);
    assert_eq!(
        held_in(&played, "havana"),
        [(Government, Troops, Ordinary, 1)]
    );
    assert_eq!(played.now().cash_available, 3);
    assert_cash_clean(played.now());
}

/// #919: when Directorio spends its own marker to pay for 26July's free Rally Base exchange,
/// ON COMMIT keeps Directorio's Launder payment and 26July's exchange Cash movement distinct
/// and lists the combined Cash Available balance change once in choice and seat previews.
#[test]
fn an_asked_factions_payment_for_a_free_rally_base_exchange_shows_cash_available_once() {
    for (police, dest_action, exchange_line, expected_available, final_available) in [
        (
            false,
            "paid-rally:exchange:cash:1:available",
            "Sierra Maestra: 1 Cash goes back to Available",
            "Cash Available 2 → 4",
            4,
        ),
        (
            true,
            "paid-rally:exchange:cash:1:government:police",
            "Sierra Maestra: 1 Cash goes under Government's Police, Government owns it",
            "Cash Available 2 → 3",
            3,
        ),
    ] {
        let mut sm_pieces = vec![(M26, Guerrilla, Underground, 2)];
        if police {
            sm_pieces.push((Government, Police, Ordinary, 1));
        }
        let mut start = card_17(&[
            ("oriente", 0, &[(Directorio, Guerrilla, Underground, 1)]),
            ("sierra-maestra", -1, &sm_pieces),
        ]);
        start = holding(start, "oriente", &[(ug(Directorio), 1)]);
        start = holding(start, "sierra-maestra", &[(ug(M26), 1)]);
        let mut played = playing(start);
        played.play(&[
            "rally",
            "paid-rally:oriente:place:1",
            "launder",
            "launder:ask:directorio",
            "launder:cash:oriente:directorio:underground:1",
            "rally",
            "paid-rally:sierra-maestra:base:2:holders:underground:1",
            dest_action,
        ]);
        let choice = offered(&played, "paid-rally:exchange:commit");
        let items: Vec<&str> = choice
            .on_commit()
            .iter()
            .map(|item| item.text.as_str())
            .collect();
        let seat = View::of(played.now(), vec![], &[], M26, [Player::Human; 4]);
        let offer = seat
            .choices
            .iter()
            .find(|offer| offer.id == choice.id)
            .expect("26July seat offer for exchange commit");
        let seat_items: Vec<&str> = offer
            .preview
            .as_ref()
            .map(|preview| {
                preview
                    .on_commit
                    .iter()
                    .map(|item| item.text.as_str())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(seat_items, items);
        assert!(
            items
                .contains(&"Launder · Oriente: 1 Cash leaves Directorio's Guerrilla for Available"),
            "{items:?}"
        );
        assert!(items.contains(&exchange_line), "{items:?}");
        let available: Vec<&str> = items
            .iter()
            .copied()
            .filter(|text| text.starts_with("Cash Available "))
            .collect();
        assert_eq!(available, [expected_available], "{items:?}");
        played.play(&["paid-rally:exchange:commit"]);
        assert_eq!(played.now().cash_available, final_available);
        assert_cash_clean(played.now());
    }
}

/// A March that has paid and planned its groups waits below the free Rally. Directorio's marker
/// leaves the space that a group starts from, which changes none of 26July's pieces or Cash, so the
/// group stays planned.
#[test]
fn a_planned_march_keeps_its_groups_when_anothers_cash_leaves() {
    let start = card_17(&[
        (
            "oriente",
            0,
            &[
                (M26, Guerrilla, Underground, 2),
                (Directorio, Guerrilla, Underground, 1),
            ],
        ),
        ("camaguey-province", 0, &[]),
        ("sierra-maestra", 0, &[]),
    ]);
    let mut played = playing(holding(start, "oriente", &[(ug(Directorio), 1)]));
    let before = resources(&played, M26);
    played.play(&[
        "march",
        "march:origin:oriente",
        "march:destination:camaguey-province",
        "march:group:2:0",
        "launder", // pays for Camagüey Province
        "launder:ask:directorio",
        "launder:cash:oriente:directorio:underground:1",
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
        "march:finish",
    ]);
    assert_eq!(held_in(&played, "oriente"), []);
    assert_eq!(count(&played, "camaguey-province", ug(M26)), 2);
    assert_eq!(resources(&played, M26), before - 1);
}

/// A save reopens as it was after every decision, so also while the owner is asked, and one from
/// before requests is refused with both its files left alone.
#[test]
fn a_save_reopens_while_the_owner_is_asked_and_format_69_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("asked.json");
    let mut session = Session::create_from(&path, directorio_has_the_cash()).unwrap();
    let mut asked = 0;
    for action in THREE_REQUESTS {
        act(&mut session, action);
        let (game, seen) = (session.game().clone(), session.observe());
        drop(session);
        session = Session::open(&path, None).unwrap();
        assert_eq!(session.game(), &game, "after {action}");
        assert_eq!(session.observe(), seen, "after {action}");
        // Each sentence has its stop, which follows the rule that it cites.
        for choice in seen
            .choices
            .iter()
            .filter(|c| c.action().contains("launder"))
        {
            let words = choice.explanation.to_string();
            let mut joins = words.split(") ").skip(1);
            let runs_on = joins.any(|next| next.starts_with(char::is_uppercase));
            assert!(!runs_on, "{}: {words}", choice.action());
        }
        let asks = seen.launder.as_ref().and_then(|launder| launder.asked);
        if asks.is_some() {
            assert_eq!((asks, seen.owner), (Some(Directorio), Directorio));
            asked += 1;
        }
    }
    assert_eq!(asked, 3);
    drop(session);

    let previous = unfolded_record_replacement::previous_path(&path);
    let mut saved = record(&path);
    saved["identity"]["format"] = serde_json::json!("69");
    std::fs::write(&path, reseal(&saved)).unwrap();
    let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
    let before = files();
    let error = Session::open(&path, None).err().unwrap().to_string();
    assert!(
        error.contains("in format 69; this build reads format 70"),
        "{error}"
    );
    assert_eq!(files(), before);
}

/// The reports say who asked whom and what came of it, and whose Cash paid.
#[test]
fn the_reports_name_the_asked_owner_and_its_answer() {
    let mut played = playing(directorio_has_the_cash());
    played.play(&THREE_REQUESTS[..4]);
    let asked = played.last();
    assert_eq!(
        asked.summary.as_deref(),
        Some("26July asks Directorio to spend 1 Cash for its Launder. Directorio decides.")
    );
    played.play(&THREE_REQUESTS[4..]);
    let report = played.last();
    assert!(report.complete);
    let lines = |title: &str| -> Vec<&str> {
        let articles = report.articles.iter().filter(|a| a.title == title);
        let lines = articles.flat_map(|article| &article.lines);
        lines.map(String::as_str).collect()
    };
    assert_eq!(
        lines("26July asks Directorio for Cash to Launder"),
        [
            "Directorio declines to spend Cash.",
            "26July withdraws its request.",
            "Directorio agrees to spend 1 Cash.",
        ]
    );
    assert_eq!(
        lines("Launder in Las Villas"),
        [
            "1 Cash leaves Directorio's Guerrilla to pay for a free Limited Operation.",
            "Cash Available 1 → 2.",
        ]
    );
}
