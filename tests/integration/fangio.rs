//! *Fangio* (card 21) executed by any faction, on cards and boards that nobody prepared (#793).
//! The card says (Playbook, p. 33): "Shift a City 1 level toward Active Opposition, 2 levels if a
//! 26July piece is there", and shaded: "In 2 spaces with any Casinos, open a closed Casino or
//! place 1 Cash with a Guerrilla or cube." Its order is 26July, Syndicate, Government,
//! Directorio. What is expected here comes from those texts, the Living Rules and the printed
//! set-up, never from the game's own output.
use super::{
    any_role::{box_of, count, offered, open},
    random_play::Match,
    shuffled_deck::{deal, dealt, order, pass},
};
use cuba_libre_unfolded::{
    CashHolder, EventStatus, EventText, Faction, Group, HeldCash, Kind, Start, State,
    faction_seats::{Player, View},
};

use Faction::{Directorio, Government, M26, Syndicate};

/// The card's printed order.
const ORDER: [Faction; 4] = [M26, Syndicate, Government, Directorio];

/// The Event's cash placements on the standard set-up, 1 in each space that can take one.
const PLACE: [&str; 3] = [
    "fangio:shaded:cash:havana:government:police",
    "fangio:shaded:cash:la-habana:26july:underground",
    "fangio:shaded:commit",
];

/// A match on card 21 from `start`, in which every faction before `executor` Passed.
fn passed_to(start: &Start, executor: Faction) -> Match {
    let mut played = Match::at(start.game().unwrap());
    for faction in ORDER.into_iter().take_while(|f| *f != executor) {
        played.play(&[pass(faction)]);
    }
    assert_eq!(played.now().owner, executor);
    played
}

/// Card 21 first and *The Llano*, which prints Syndicate, 26July, Government, Directorio, after.
fn standard() -> Start {
    deal(&[21, 42])
}

/// Chooses a text of the Event and checks that `executor` alone decides it.
fn executes(played: &mut Match, executor: Faction, action: &str, text: EventText) {
    played.play(&[action]);
    let view = played.now().clone();
    let at = format!("{executor:?} executes");
    let owner = (view.owner, view.executing, view.event_executor);
    assert_eq!(owner, (executor, Some(executor), Some(executor)), "{at}");
    let status = EventStatus::InProgress {
        faction: executor,
        text,
    };
    assert_eq!(view.cards.current.status, status, "{at}");
    let mut steps = view.choices.iter();
    assert!(
        steps.all(|c| c.owner == executor || c.action().starts_with("cash-transfer:")),
        "{at}"
    );
    // It may still return its own pieces and transfer Resources (R 1.4.1, 1.5.1).
    assert!(open(played, "transfer") && open(played, "remove"), "{at}");
    for faction in Faction::ALL {
        let seat = View::of(played.now(), vec![], &[], faction, [Player::Agent; 4]);
        assert_eq!(seat.decision.yours, faction == executor, "{at}");
    }
}

/// Government's, 26July's, Directorio's and Syndicate's scores: Total Support, Opposition +
/// Bases, Population + Bases, open Casinos.
fn scores(played: &Match) -> [i16; 4] {
    Faction::ALL.map(|f| played.now().standings[f.index()].score)
}

fn held(played: &Match) -> Vec<(String, Faction, Kind, u8)> {
    HeldCash::on(&played.now().spaces)
        .into_iter()
        .map(|held| (held.space, held.owner, held.kind, held.cash))
        .collect()
}

/// After the 1st Eligible `executor` executed the Event: each faction after it may take an
/// Operation and not the Event, and Passes; the executor alone is Ineligible for the next card
/// (R 2.3.3, 2.3.4, 2.3.7).
fn rest_pass(played: &mut Match, executor: Faction) {
    assert_eq!(box_of(played, executor), Some("Event"));
    let after = ORDER.into_iter().skip_while(|f| *f != executor).skip(1);
    for faction in after {
        assert_eq!(played.now().owner, faction);
        let mut choices = played.now().choices.iter();
        assert!(!choices.any(|c| c.action().starts_with("event")));
        played.play(&[pass(faction)]);
    }
    let ended = played.now().eligibility.next_card.expect("the card ended");
    for result in ended {
        let faction = result.faction;
        assert_eq!(result.eligible, faction != executor, "{faction:?}");
    }
    played.play(&["advance-card"]);
    let view = played.now();
    assert!(view.fangio.is_none() && view.fangio_shaded.is_none());
    assert_eq!(view.event_executor, None);
    let next = if executor == Syndicate {
        M26
    } else {
        Syndicate
    };
    assert_eq!(view.owner, next);
}

/// Every faction may shift any City as 1st Eligible: 1 level, and 2 in Santiago de Cuba, where
/// 26July has a Guerrilla. Havana's Population is 6, the other Cities' 1, and Active counts
/// double (R 1.6.2).
#[test]
fn any_1st_eligible_shifts_a_city_toward_active_opposition() {
    assert_eq!(order(21), ORDER);
    for executor in ORDER {
        for (city, support, after) in [
            ("havana", 1, [16 - 6, 7, 1, 3]),
            ("camaguey-city", 0, [16 - 1, 7, 1, 3]),
            ("santiago", -2, [16, 7 + 2, 1, 3]),
        ] {
            let mut played = passed_to(&standard(), executor);
            let before = played.now().clone();
            executes(&mut played, executor, "event:unshaded", EventText::Unshaded);
            // Three Cities, and nothing else to shift.
            let shifts: Vec<_> = (played.now().choices.iter())
                .filter(|c| c.supported && c.action().starts_with("fangio:"))
                .map(|c| c.action().to_owned())
                .collect();
            assert_eq!(
                shifts,
                [
                    "fangio:shift:havana",
                    "fangio:shift:camaguey-city",
                    "fangio:shift:santiago"
                ]
            );
            played.play(&[&format!("fangio:shift:{city}")]);
            let mut spaces = played.now().spaces.iter();
            assert_eq!(spaces.find(|s| s.id == city).unwrap().support, support);
            assert_eq!(scores(&played), after, "{executor:?}, {city}");
            assert_eq!(played.now().resources, before.resources);
            assert_eq!(played.now().map_piece_count, before.map_piece_count);
            rest_pass(&mut played, executor);
        }
    }
}

/// Every faction may execute the shaded text as 1st Eligible. On the standard set-up no Casino is
/// closed, and Pinar del Río has neither Guerrilla nor cube, so the Event places 1 Cash in Havana
/// and 1 in La Habana, with any faction's piece there. Its faction owns the Cash, whoever
/// executes, and nobody gains Resources (R 4.5.2).
#[test]
fn any_1st_eligible_places_cash_with_any_faction_s_piece_beside_a_casino() {
    for executor in ORDER {
        let mut played = passed_to(&standard(), executor);
        let before = played.now().clone();
        executes(&mut played, executor, "event:shaded", EventText::Shaded);
        let effects: Vec<_> = (played.now().choices.iter())
            .filter(|c| c.supported && c.action().starts_with("fangio:"))
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(
            effects,
            [
                "fangio:shaded:cash:havana:government:troops",
                "fangio:shaded:cash:havana:government:police",
                "fangio:shaded:cash:havana:directorio:underground",
                "fangio:shaded:cash:la-habana:26july:underground",
            ]
        );
        assert!(!open(&played, "fangio:shaded:commit"));
        played.play(&PLACE);
        assert_eq!(
            held(&played),
            [
                ("havana".into(), Government, Kind::Police, 1),
                ("la-habana".into(), M26, Kind::Guerrilla, 1),
            ]
        );
        assert_eq!(played.now().cash_available, 2);
        assert_eq!(played.now().resources, before.resources);
        assert_eq!(scores(&played), [16, 7, 1, 3]);
        rest_pass(&mut played, executor);
    }
}

/// The 2nd Eligible may execute either text after an Operation with a Special Activity, and the
/// card ends with it (R 2.3.4, 2.3.7).
#[test]
fn a_2nd_eligible_executes_fangio_after_an_operation_with_a_special_activity() {
    // 26July Rallies in Oriente and Infiltrates Santiago; Syndicate Rallies in Havana and Bribes
    // 2 Troops of Las Villas away; Government Sweeps 3 Troops into La Habana, and an Air Strike
    // removes the Guerrilla that they Activate there.
    let m26: &[&str] = &[
        "rally",
        "paid-rally:oriente:place:1",
        "infiltrate",
        "infiltrate:santiago:replace",
        "paid-rally:finish",
    ];
    let syndicate: &[&str] = &[
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "bribe",
        "bribe:remove:las-villas:troops",
        "bribe:remove:las-villas:troops",
        "bribe:commit",
        "paid-rally:finish",
    ];
    let government: &[&str] = &[
        "government:sweep",
        "sweep:dest:add:la-habana",
        "sweep:move:la-habana",
        "sweep:origin:havana",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "sweep:commit",
        "sweep:activate:la-habana:m26=1",
        "air-strike",
        "air-strike:strike:la-habana:26july:guerrilla",
        "sweep:finish",
    ];
    let shift = ["event:unshaded", "fangio:shift:santiago"];
    let place = [&["event:shaded"][..], &PLACE].concat();
    let with_troops = [
        "event:shaded",
        "fangio:shaded:cash:havana:government:police",
        "fangio:shaded:cash:la-habana:government:troops",
        "fangio:shaded:commit",
    ];
    for (first, lead, shaded) in [
        (M26, m26, &place[..]),
        (Syndicate, syndicate, &place),
        (Government, government, &with_troops),
    ] {
        let after = ORDER.into_iter().skip_while(|f| *f != first).skip(1);
        for executor in after {
            for event in [&shift[..], shaded] {
                let mut played = passed_to(&standard(), first);
                played.play(lead);
                while played.now().owner != executor {
                    let next = played.now().owner;
                    played.play(&[pass(next)]);
                }
                let resources = played.now().resources;
                played.play(event);
                assert_eq!(played.now().resources, resources);
                assert_eq!(
                    box_of(&played, executor),
                    Some("Limited Operation or Event")
                );
                if event == shift {
                    let mut spaces = played.now().spaces.iter();
                    let santiago = spaces.find(|s| s.id == "santiago").unwrap();
                    assert_eq!(santiago.support, -2);
                } else {
                    assert_eq!(held(&played).len(), 2);
                }
                let ended = played.now().eligibility.next_card.expect("the card ended");
                for result in ended {
                    let faction = result.faction;
                    let acted = [first, executor].contains(&faction);
                    assert_eq!(result.eligible, !acted, "{faction:?}");
                }
            }
        }
    }
}

/// Casinos as `spaces` name them, each open or closed, and no other.
fn casinos(spaces: &[(&str, State)]) -> Start {
    let mut start = standard();
    for space in &mut start.spaces {
        space.pieces.retain(|p| p.kind != Kind::Casino);
        let here = spaces.iter().filter(|(id, _)| *id == space.id);
        space.pieces.extend(here.map(|(_, state)| Group {
            faction: Syndicate,
            kind: Kind::Casino,
            state: *state,
            count: 1,
        }));
    }
    start
}

/// Every faction may open closed Casinos, for nothing: Syndicate's score counts them.
#[test]
fn any_executor_opens_closed_casinos_for_free() {
    use State::{Closed, Open};
    for executor in ORDER {
        let board = casinos(&[
            ("havana", Open),
            ("las-villas", Closed),
            ("pinar-del-rio", Closed),
        ]);
        let mut played = passed_to(&board, executor);
        let resources = played.now().resources;
        assert_eq!(scores(&played)[3], 1);
        played.play(&[
            "event:shaded",
            "fangio:shaded:open:las-villas",
            "fangio:shaded:open:pinar-del-rio",
            "fangio:shaded:commit",
        ]);
        let open = (Syndicate, Kind::Casino, Open);
        assert_eq!(count(&played, "las-villas", open), 1);
        assert_eq!(count(&played, "pinar-del-rio", open), 1);
        assert_eq!(scores(&played)[3], 3);
        assert_eq!(played.now().resources, resources);
        assert_eq!(played.now().cash_available, 4);
        rest_pass(&mut played, executor);
    }
}

/// The Event does what it can where fewer than 2 spaces can take an effect, and nothing where
/// none can (R 5.1.3).
#[test]
fn shaded_fangio_does_what_the_board_allows() {
    use State::{Closed, Open};
    for executor in ORDER {
        // Pinar del Río's open Casino has no Guerrilla or cube beside it.
        let mut one = passed_to(
            &casinos(&[("pinar-del-rio", Open), ("matanzas", Closed)]),
            executor,
        );
        one.play(&["event:shaded"]);
        assert!(!open(&one, "fangio:shaded:commit"));
        one.play(&["fangio:shaded:open:matanzas", "fangio:shaded:commit"]);
        assert_eq!(scores(&one)[3], 2);
        rest_pass(&mut one, executor);

        let mut none = passed_to(&casinos(&[]), executor);
        let spaces = none.now().spaces.clone();
        none.play(&["event:shaded", "fangio:shaded:commit"]);
        assert_eq!(none.now().spaces, spaces);
        rest_pass(&mut none, executor);
    }
}

/// R 4.5.2: "The owner may transfer the Cash to another Guerrilla or cube in the same space at
/// any time", while another faction chooses where the Event places Cash too. What that faction
/// chose stays with the piece it chose.
#[test]
fn an_owner_hands_its_cash_over_while_another_faction_executes_fangio() {
    // La Habana also has 1 Police, and it holds Cash; so does a Directorio Guerrilla in Havana.
    let mut start = standard();
    let holder = |faction, kind, state| CashHolder {
        faction,
        kind,
        state,
        cash: 1,
    };
    for space in &mut start.spaces {
        if space.id == "la-habana" {
            space.pieces.push(Group {
                faction: Government,
                kind: Kind::Police,
                state: State::Ordinary,
                count: 1,
            });
            space.cash = vec![holder(Government, Kind::Police, State::Ordinary)];
        } else if space.id == "havana" {
            space.cash = vec![holder(Directorio, Kind::Guerrilla, State::Underground)];
        }
    }
    let mut played = passed_to(&start, Syndicate);
    played.play(&["event:shaded", PLACE[0], PLACE[1]]);
    assert_eq!(played.now().owner, Syndicate);
    // Government gives its Cash to 26July's only Guerrilla there, the one that Syndicate chose,
    // and Directorio gives its own to one of Havana's 4 Police.
    for (owner, handed) in [
        (
            Government,
            "cash-transfer:la-habana:government:police:1:to:26july:underground",
        ),
        (
            Directorio,
            "cash-transfer:havana:directorio:underground:1:to:government:police",
        ),
    ] {
        assert_eq!(offered(&played, handed).owner, owner);
        played.play(&[handed]);
        assert_eq!(played.now().owner, Syndicate);
    }
    played.play(&["fangio:shaded:commit"]);
    // Havana's Cash goes to a Police that held none, as Syndicate chose.
    assert_eq!(
        held(&played),
        [
            ("havana".into(), Government, Kind::Police, 1),
            ("havana".into(), Government, Kind::Police, 1),
            ("la-habana".into(), M26, Kind::Guerrilla, 2),
        ]
    );
    assert_eq!(played.now().cash_available, 0);
}

/// The executor returns its own Cash holder in the middle of the Event and hands the Cash to the
/// Guerrilla that it chose for the Event (R 1.4.1, 4.5.2). That Guerrilla still stands there, so
/// the choice stands too, and the Event adds its Cash to it.
#[test]
fn a_returned_holder_s_cash_leaves_the_event_s_choice_with_its_piece() {
    let mut start = standard();
    let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    havana.cash = vec![CashHolder {
        faction: Directorio,
        kind: Kind::Guerrilla,
        state: State::Underground,
        cash: 1,
    }];
    let mut played = passed_to(&start, Directorio);
    played.play(&[
        "event:shaded",
        "fangio:shaded:cash:la-habana:26july:underground",
        "fangio:shaded:cash:havana:directorio:underground",
        "remove",
        "remove:havana:underground:1:holder:1:cash:directorio:underground",
        "done-removal",
    ]);
    let event = played.now().fangio_shaded.as_ref().unwrap();
    assert!(event.obsolete.is_empty(), "{:?}", event.obsolete);
    played.play(&["fangio:shaded:commit"]);
    assert_eq!(
        held(&played),
        [
            ("havana".into(), Directorio, Kind::Guerrilla, 2),
            ("la-habana".into(), M26, Kind::Guerrilla, 1),
        ]
    );
}

/// The executor returns the very Guerrilla that it chose for the Event, which held no Cash. The
/// choice is then void until it chooses again, also when an owner's transfer later makes the
/// Guerrilla that stays there look like the one that left (R 1.4.1, 4.5.2).
#[test]
fn a_choice_whose_piece_left_stays_void_whatever_cash_moves_there() {
    let holder = |faction, kind, state| CashHolder {
        faction,
        kind,
        state,
        cash: 1,
    };
    for transfer in [
        // The Guerrilla that stays takes more Cash, and every one of the group holds Cash.
        "cash-transfer:havana:government:troops:1:to:directorio:underground:1",
        // It gives its own away, and holds none as the one that left did.
        "cash-transfer:havana:directorio:underground:1:to:government:police",
    ] {
        let mut start = standard();
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        havana.cash = vec![
            holder(Government, Kind::Troops, State::Ordinary),
            holder(Directorio, Kind::Guerrilla, State::Underground),
        ];
        let mut played = passed_to(&start, Directorio);
        played.play(&[
            "event:shaded",
            "fangio:shaded:cash:la-habana:26july:underground",
            "fangio:shaded:cash:havana:directorio:underground",
            "remove",
            "remove:havana:underground:1",
            "done-removal",
        ]);
        let void = |played: &Match| {
            played
                .now()
                .fangio_shaded
                .as_ref()
                .unwrap()
                .obsolete
                .clone()
        };
        assert_eq!(void(&played), ["havana"], "{transfer}");
        played.play(&[transfer]);
        assert_eq!(void(&played), ["havana"], "{transfer}");
        assert!(!open(&played, "fangio:shaded:commit"), "{transfer}");
        played.play(&["fangio:shaded:cash:havana:government:police"]);
        assert!(void(&played).is_empty(), "{transfer}");
        played.play(&["fangio:shaded:commit"]);
    }
}

/// Each commit says what follows the Event: the 2nd Eligible's Operation, the next card, or the
/// end of the game.
#[test]
fn fangio_s_commits_name_what_follows_it() {
    let said = |cards: &[u8], executor: Faction| {
        let mut shaded = passed_to(&deal(cards), executor);
        let mut unshaded = shaded.clone();
        shaded.play(&["event:shaded", PLACE[0], PLACE[1]]);
        unshaded.play(&["event:unshaded"]);
        [
            offered(&shaded, PLACE[2]).explanation.clone(),
            offered(&unshaded, "fangio:shift:havana")
                .explanation
                .clone(),
        ]
    };
    for (cards, executor, follows) in [
        (
            &[21, 42][..],
            M26,
            "Syndicate is then 2nd Eligible (R 2.3.4).",
        ),
        (&[21, 42], Directorio, "Card 21 ends"),
        (&[21], Directorio, "No card is left to play"),
    ] {
        for words in said(cards, executor) {
            assert!(words.contains(follows), "{words}");
        }
    }
    // Government acts after Syndicate, and nobody after a 2nd Eligible.
    let mut second = dealt(&[21, 42]);
    second.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "infiltrate",
        "infiltrate:santiago:replace",
        "paid-rally:finish",
        "event:unshaded",
    ]);
    let words = &offered(&second, "fangio:shift:havana").explanation;
    assert!(words.contains("Card 21 ends"), "{words}");
    assert!(!words.contains("2nd Eligible"), "{words}");
}
