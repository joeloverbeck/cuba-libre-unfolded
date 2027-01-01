//! *The Twelve* (card 20) executed by any faction, on cards and boards that nobody prepared
//! (#793). Its shaded text says (Playbook, p. 33): "Remove 1/2 rounded up of any Guerrillas from
//! the space with the most Guerrillas." Its order is 26July, Directorio, Syndicate, Government.
//! What is expected here comes from that text, the Living Rules and the Playbook's extended
//! example (pp. 9–10), never from the game's own output.
use super::{
    any_role::{box_of, count, offered, open},
    random_play::Match,
    shuffled_deck::{deal, dealt, order, pass},
};
use cuba_libre_unfolded::{
    CashHolder, CashQuestionAction, Choice, EventStatus, EventText, Faction, Group, Kind, Refusal,
    Start, State,
    faction_seats::{Player, View},
};

use Faction::{Directorio, Government, M26, Syndicate};

/// The card's printed order.
const ORDER: [Faction; 4] = [M26, Directorio, Syndicate, Government];

fn group(faction: Faction, kind: Kind, state: State, count: u8) -> Group {
    Group {
        faction,
        kind,
        state,
        count,
    }
}

/// The part of the Playbook's position that the example names: "On to The Twelve, with both rebel
/// groups Ineligible", Syndicate with 18 Resources. Las Villas has the Directorio's Base and the 2
/// Guerrillas of its Event on the card before, beside the 1 that it had Rallied there.
fn playbook() -> Start {
    use Kind::*;
    use State::*;
    // The next card up after it is Turismo.
    let mut start = Start {
        eligible: [true, false, false, true],
        resources: [25, 14, 8, 18],
        ..deal(&[20, 39])
    };
    for space in &mut start.spaces {
        space.pieces = match space.id.as_str() {
            "havana" => vec![
                group(Government, Troops, Ordinary, 6),
                group(Government, Police, Ordinary, 7),
                group(Directorio, Guerrilla, Underground, 2),
                group(Syndicate, Guerrilla, Underground, 1),
                group(Syndicate, Casino, Open, 1),
            ],
            "pinar-del-rio" => vec![
                group(Syndicate, Guerrilla, Underground, 1),
                group(Syndicate, Casino, Open, 1),
            ],
            "la-habana" => vec![
                group(M26, Guerrilla, Active, 1),
                group(Syndicate, Guerrilla, Underground, 1),
                group(Syndicate, Casino, Closed, 1),
            ],
            "las-villas" => vec![
                group(Government, Troops, Ordinary, 5),
                group(Government, Police, Ordinary, 2),
                group(Government, Base, Ordinary, 1),
                group(Directorio, Guerrilla, Underground, 3),
                group(Directorio, Base, Ordinary, 1),
            ],
            "camaguey-province" => vec![group(Directorio, Guerrilla, Underground, 2)],
            "oriente" => vec![
                group(Directorio, Guerrilla, Underground, 1),
                group(Directorio, Base, Ordinary, 1),
            ],
            "sierra-maestra" => vec![
                group(M26, Guerrilla, Underground, 2),
                group(M26, Base, Ordinary, 1),
            ],
            "santiago" => vec![
                group(Government, Troops, Ordinary, 2),
                group(M26, Guerrilla, Active, 1),
            ],
            _ => vec![],
        };
    }
    start
}

#[test]
fn the_playbook_s_government_executes_the_twelve_as_2nd_eligible() {
    let mut played = Match::at(playbook().game().unwrap());
    assert_eq!(played.now().owner, Syndicate);
    // "Syndicate chooses Construct for their Op ... and Profit for a Special Activity, paying 10
    // Resources for 2 new but still closed Casinos", with "a Cash marker below a green Guerrilla
    // in each". "Syndicate Resources from 18 to 8."
    played.play(&[
        "syndicate:construct",
        "construct:pinar-del-rio:place",
        "construct:havana:place",
        "profit",
        "profit:place:pinar-del-rio:syndicate:underground",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
        "end-construct",
    ]);
    assert_eq!(played.now().resources[Syndicate.index()], 8);
    assert_eq!(
        box_of(&played, Syndicate),
        Some("Operation + Special Activity")
    );

    // "Government is 2nd Eligible", and may "take the current Event and kill off two of the
    // Directorio Guerrillas in Las Villas per the shaded text", "without spending Resources".
    assert_eq!(played.now().owner, Government);
    let before = played.now().clone();
    played.play(&["event:shaded"]);
    let view = played.now().clone();
    assert_eq!((view.owner, view.executing), (Government, Some(Government)));
    assert_eq!(view.event_executor, Some(Government));
    assert_eq!(
        view.cards.current.status,
        EventStatus::InProgress {
            faction: Government,
            text: EventText::Shaded
        }
    );
    played.play(&["the-twelve:remove:las-villas:directorio-underground-2"]);
    let guerrillas = (Directorio, Kind::Guerrilla, State::Underground);
    assert_eq!(count(&played, "las-villas", guerrillas), 1);
    assert_eq!(played.now().resources, before.resources);
    assert_eq!(
        box_of(&played, Government),
        Some("Limited Operation or Event")
    );
    let returned = |view: &cuba_libre_unfolded::Observation| -> u8 {
        let boxes = view.available.iter();
        boxes
            .filter(|p| (p.faction, p.kind) == (Directorio, Kind::Guerrilla))
            .map(|p| p.count)
            .sum()
    };
    assert_eq!(returned(played.now()), returned(&before) + 2);

    // Both acted, so Turismo opens with the Directorio 1st Eligible and 26July 2nd (its order is
    // Syndicate, Government, Directorio, 26July): "Karl (Directorio): With the loss of those
    // Guerrillas I feel I should reinforce my position".
    played.play(&["advance-card"]);
    assert_eq!(played.now().eligible, [false, true, true, false]);
    assert_eq!(played.now().owner, Directorio);
    assert_eq!(played.now().eligibility.second, Some(M26));
}

/// Every removal that the open Event offers.
fn removals(played: &Match) -> Vec<&Choice> {
    let choices = played.now().choices.iter();
    choices
        .filter(|c| c.action().starts_with("the-twelve:"))
        .collect()
}

/// The Event's shaded text as `executor` executes it on the standard set-up, where Havana and
/// Sierra Maestra hold the most Guerrillas, 2 each: the executor returns 1 of either space's,
/// its own included, and nobody pays (R 1.4.1, 5.1). Plays `removal`, of 1 Guerrilla.
fn executes(played: &mut Match, executor: Faction, removal: &str) {
    let before = played.now().clone();
    assert_eq!(before.owner, executor);
    played.play(&["event:shaded"]);
    let view = played.now().clone();
    let at = format!("{executor:?} executes");
    assert_eq!(
        (view.owner, view.executing),
        (executor, Some(executor)),
        "{at}"
    );
    assert_eq!(view.event_executor, Some(executor), "{at}");
    let status = EventStatus::InProgress {
        faction: executor,
        text: EventText::Shaded,
    };
    assert_eq!(view.cards.current.status, status, "{at}");
    // The executor alone decides, and may still return its own pieces and transfer (R 1.4.1,
    // 1.5.1).
    assert!(view.choices.iter().all(|c| c.owner == executor), "{at}");
    assert!(open(played, "transfer") && open(played, "remove"), "{at}");
    for faction in Faction::ALL {
        let seat = View::of(played.now(), vec![], &[], faction, [Player::Agent; 4]);
        assert_eq!(seat.decision.yours, faction == executor, "{at}");
    }
    played.play(&[removal]);
    assert_eq!(played.now().map_piece_count, before.map_piece_count - 1);
    assert_eq!(played.now().resources, before.resources, "{at}");
}

/// Every faction may execute the shaded text as 1st Eligible, whichever factions Passed before
/// it. The next faction in order is then 2nd Eligible for an Operation, and the executor is
/// Ineligible for the next card (R 2.3.4, 2.3.7).
#[test]
fn any_1st_eligible_executes_the_twelve_and_chooses_among_the_tied_spaces() {
    assert_eq!(order(20), ORDER);
    for (passed, executor) in ORDER.into_iter().enumerate() {
        for (space, removal, whose) in [
            (
                "havana",
                "the-twelve:remove:havana:directorio-underground-1",
                Directorio,
            ),
            (
                "sierra-maestra",
                "the-twelve:remove:sierra-maestra:26july-underground-1",
                M26,
            ),
        ] {
            // The Llano prints Syndicate, 26July, Government, Directorio.
            let mut played = dealt(&[20, 42]);
            for faction in &ORDER[..passed] {
                played.play(&[pass(*faction)]);
            }
            let mut opened = played.clone();
            opened.play(&["event:shaded"]);
            let offered: Vec<_> = removals(&opened)
                .iter()
                .map(|c| (c.action(), c.supported))
                .collect();
            assert_eq!(
                offered,
                [
                    ("the-twelve:remove:havana:directorio-underground-1", true),
                    (
                        "the-twelve:remove:sierra-maestra:26july-underground-1",
                        true
                    ),
                ]
            );
            executes(&mut played, executor, removal);
            let left = (whose, Kind::Guerrilla, State::Underground);
            assert_eq!(count(&played, space, left), 1);
            assert_eq!(box_of(&played, executor), Some("Event"));

            for faction in &ORDER[passed + 1..] {
                assert_eq!(played.now().owner, *faction);
                assert!(!open(&played, "event:shaded"));
                played.play(&[pass(*faction)]);
            }
            let ended = played.now().eligibility.next_card.expect("the card ended");
            for result in ended {
                let faction = result.faction;
                assert_eq!(result.eligible, faction != executor, "{faction:?}");
            }
            played.play(&["advance-card"]);
            assert_eq!(played.now().the_twelve, None);
            assert_eq!(played.now().event_executor, None);
            // The Llano opens with Syndicate, or with 26July when Syndicate executed the Event.
            let next = if executor == Syndicate {
                M26
            } else {
                Syndicate
            };
            assert_eq!(played.now().owner, next);
        }
    }
}

/// The 2nd Eligible may execute it after an Operation with a Special Activity, and the card ends
/// with it (R 2.3.4, 2.3.7).
#[test]
fn a_2nd_eligible_executes_the_twelve_after_an_operation_with_a_special_activity() {
    // 26July Rallies in Oriente and Infiltrates Santiago; Directorio Rallies and Subverts.
    let m26: &[&str] = &[
        "rally",
        "paid-rally:oriente:place:1",
        "infiltrate",
        "infiltrate:santiago:replace",
        "paid-rally:finish",
    ];
    let directorio: &[&str] = &[
        "directorio:rally",
        "paid-rally:camaguey-province:place:1",
        "subvert",
        "subvert:camaguey-province",
        "paid-rally:finish",
    ];
    for (at, lead) in [(0, m26), (1, directorio)] {
        let first = ORDER[at];
        for (after, executor) in ORDER.into_iter().enumerate().skip(at + 1) {
            let mut played = dealt(&[20, 42]);
            for faction in &ORDER[..at] {
                played.play(&[pass(*faction)]);
            }
            played.play(lead);
            for faction in &ORDER[at + 1..after] {
                played.play(&[pass(*faction)]);
            }
            executes(
                &mut played,
                executor,
                "the-twelve:remove:havana:directorio-underground-1",
            );
            assert_eq!(
                box_of(&played, executor),
                Some("Limited Operation or Event")
            );
            let ended = played.now().eligibility.next_card.expect("the card ended");
            for result in ended {
                let faction = result.faction;
                let acted = [first, executor].contains(&faction);
                assert_eq!(result.eligible, !acted, "{faction:?}");
            }
        }
    }
}

/// The standard set-up with Las Villas holding `pieces` beside its 3 Troops.
fn las_villas(pieces: Vec<Group>, cash: Vec<CashHolder>) -> Match {
    let mut start = deal(&[20, 42]);
    let las_villas = start.spaces.iter_mut().find(|s| s.id == "las-villas");
    let las_villas = las_villas.unwrap();
    las_villas.pieces.extend(pieces);
    las_villas.cash = cash;
    Match::at(start.game().unwrap())
}

/// "1/2 rounded up of any Guerrillas from the space with the most": of 5 Guerrillas there, 3 of
/// the executor's choice, whatever their faction or face, and none from another space.
#[test]
fn any_executor_mixes_factions_and_faces_in_the_one_space_with_the_most() {
    use Kind::Guerrilla;
    use State::{Active, Underground};
    for (passed, executor) in ORDER.into_iter().enumerate() {
        let mut played = las_villas(
            vec![
                group(M26, Guerrilla, Underground, 1),
                group(M26, Guerrilla, Active, 1),
                group(Directorio, Guerrilla, Underground, 2),
                group(Syndicate, Guerrilla, Active, 1),
            ],
            vec![],
        );
        for faction in &ORDER[..passed] {
            played.play(&[pass(*faction)]);
        }
        played.play(&["event:shaded"]);
        // With both of Directorio's, 1 of the 3 others; with 1 of them, 2 of the 3; with none,
        // all 3.
        let offered = removals(&played);
        assert_eq!(offered.len(), 3 + 3 + 1);
        assert!(offered.iter().all(|c| c.supported && c.owner == executor));
        assert!(
            offered
                .iter()
                .all(|c| c.action().contains(":las-villas:") && !c.action().contains("troops"))
        );
        let available = |played: &Match, faction: Faction| -> u8 {
            let boxes = played.now().available.iter();
            boxes
                .filter(|p| (p.faction, p.kind) == (faction, Guerrilla))
                .map(|p| p.count)
                .sum()
        };
        let before = Faction::ALL.map(|f| available(&played, f));
        played.play(&["the-twelve:remove:las-villas:26july-active-1,directorio-underground-2"]);
        assert_eq!(
            count(&played, "las-villas", (M26, Guerrilla, Underground)),
            1
        );
        assert_eq!(count(&played, "las-villas", (M26, Guerrilla, Active)), 0);
        let directorio = (Directorio, Guerrilla, Underground);
        assert_eq!(count(&played, "las-villas", directorio), 0);
        let syndicate = (Syndicate, Guerrilla, Active);
        assert_eq!(count(&played, "las-villas", syndicate), 1);
        // Government, 26July, Directorio, Syndicate.
        let after = Faction::ALL.map(|f| available(&played, f));
        assert_eq!(
            after,
            [before[0], before[1] + 1, before[2] + 2, before[3]],
            "{executor:?}"
        );
    }
}

/// With no Guerrilla on the map the Event removes none (R 5.1.3; the local policy of #301), and
/// any faction may still execute it.
#[test]
fn any_executor_resolves_the_twelve_with_no_guerrilla_on_the_map() {
    for (passed, executor) in ORDER.into_iter().enumerate() {
        let mut start = deal(&[20, 42]);
        for space in &mut start.spaces {
            space.pieces.retain(|p| p.kind != Kind::Guerrilla);
        }
        let mut played = Match::at(start.game().unwrap());
        for faction in &ORDER[..passed] {
            played.play(&[pass(*faction)]);
        }
        let before = played.now().spaces.clone();
        played.play(&["event:shaded"]);
        let [none] = removals(&played)[..] else {
            panic!("{:?}", removals(&played));
        };
        assert_eq!((none.owner, none.supported), (executor, true));
        let none = none.action().to_owned();
        played.play(&[&none]);
        assert_eq!(played.now().spaces, before);
        assert_eq!(box_of(&played, executor), Some("Event"));
    }
}

/// The Event may return a Guerrilla that holds Cash. Its owner may first transfer that Cash in the space
/// (R 4.5.2), and what it lets go returns to Available, since the text has nobody take it. The executor
/// chooses among Guerrillas that hold different Cash as it does among factions and faces.
#[test]
fn the_twelve_asks_an_owner_about_the_cash_of_a_guerrilla_that_it_returns() {
    use Kind::{Guerrilla, Troops};
    use State::{Ordinary, Underground};
    let holder = |faction| CashHolder {
        faction,
        kind: Guerrilla,
        state: Underground,
        cash: 1,
    };
    let four = vec![
        group(Directorio, Guerrilla, Underground, 2),
        group(Syndicate, Guerrilla, Underground, 2),
    ];
    for (passed, executor) in ORDER.into_iter().enumerate() {
        // 2 of the 4 must go, and 3 hold Cash.
        let three = [Directorio, Directorio, Syndicate].map(holder);
        let mut played = las_villas(four.clone(), three.to_vec());
        for faction in &ORDER[..passed] {
            played.play(&[pass(*faction)]);
        }
        played.play(&["event:shaded"]);
        let mixes: Vec<_> = removals(&played)
            .iter()
            .filter(|c| c.supported)
            .map(|c| c.action().to_owned())
            .collect();
        let of = |mix: &str| format!("the-twelve:remove:las-villas:{mix}");
        let both = of("directorio-underground-1-cash1,syndicate-underground-1-cash1");
        assert_eq!(
            mixes,
            [
                of("directorio-underground-2-cash1"),
                of("directorio-underground-1-cash1,syndicate-underground-1"),
                both.clone(),
                of("syndicate-underground-1,syndicate-underground-1-cash1"),
            ]
        );

        // Each owner is asked about its own Cash, and nothing leaves before the last answer.
        played.play(&[&both]);
        let question = played.now().cash_question.as_ref().unwrap();
        assert_eq!(question.action, CashQuestionAction::TheTwelve);
        assert_eq!(played.now().owner, Directorio);
        assert_eq!(
            count(&played, "las-villas", (Directorio, Guerrilla, Underground)),
            2
        );
        played.play(&["the-twelve:cash:transfer:government:troops"]);
        assert_eq!(played.now().owner, Syndicate);
        played.play(&["the-twelve:cash:remove"]);

        assert!(played.now().cash_question.is_none());
        for faction in [Directorio, Syndicate] {
            assert_eq!(
                count(&played, "las-villas", (faction, Guerrilla, Underground)),
                1
            );
        }
        let left = &played.now().spaces;
        let left = left.iter().find(|s| s.id == "las-villas").unwrap();
        let mut held: Vec<_> = left
            .cash
            .iter()
            .map(|c| (c.faction, c.kind, c.state, c.cash))
            .collect();
        held.sort_by_key(|held| held.0.index());
        assert_eq!(
            held,
            [
                (Government, Troops, Ordinary, 1),
                (Directorio, Guerrilla, Underground, 1)
            ]
        );
        assert_eq!(played.now().cash_available, 2);
        // The Event is then done.
        assert_eq!(box_of(&played, executor), Some("Event"));
    }
}

/// The unshaded text is not built: every faction reads that, and none can execute it.
#[test]
fn the_unshaded_twelve_says_that_it_is_not_built() {
    let mut played = dealt(&[20, 42]);
    for faction in ORDER {
        assert_eq!(played.now().owner, faction);
        let row = offered(&played, "event:unshaded");
        assert_eq!((row.owner, row.supported), (faction, false));
        assert_eq!(row.refusal, Some(Refusal::NotBuilt));
        assert!(
            row.explanation
                .starts_with("This build does not play this text of The Twelve yet"),
            "{}",
            row.explanation
        );
        played.play(&[pass(faction)]);
    }
}

/// Each removal says what follows the Event: the 2nd Eligible's Operation, the next card, or the
/// end of the game.
#[test]
fn a_removal_names_what_follows_the_twelve() {
    let said = |cards: &[u8], passed: usize| {
        let mut played = dealt(cards);
        for faction in &ORDER[..passed] {
            played.play(&[pass(*faction)]);
        }
        played.play(&["event:shaded"]);
        removals(&played)[0].explanation.clone()
    };
    let words = said(&[20, 42], 1);
    assert!(
        words.contains("Syndicate is then 2nd Eligible (R 2.3.4)."),
        "{words}"
    );
    let words = said(&[20, 42], 3);
    assert!(words.contains("Card 20 ends"), "{words}");
    let words = said(&[20], 3);
    assert!(words.contains("No card is left to play"), "{words}");
}
