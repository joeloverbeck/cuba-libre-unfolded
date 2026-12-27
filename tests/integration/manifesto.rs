//! *Sierra Maestra Manifesto* (card 19) executed by any faction, on cards and boards that nobody
//! prepared (#792). The card says (Playbook, p. 33): "In card Faction order, each Faction may
//! place 2 non-Casino pieces in a space where they already have a piece. Executing Faction stays
//! Eligible." Its order is 26July, Directorio, Syndicate, Government. What is expected here comes
//! from that text, the Living Rules and the Playbook's extended example (p. 20), never from the
//! game's own output.
use super::{
    any_role::{box_of, count, offered, open},
    random_play::Match,
    shuffled_deck::{deal, dealt, order, pass},
};
use cuba_libre_unfolded::{
    Choice, EventStatus, Faction, Group, Kind, Observation, Start, State,
    faction_seats::{Player, View},
};

use Faction::{Directorio, Government, M26, Syndicate};

/// The card's printed order.
const ORDER: [Faction; 4] = [M26, Directorio, Syndicate, Government];
const DECLINE: &str = "manifesto:decline";

fn group(faction: Faction, kind: Kind, state: State, count: u8) -> Group {
    Group {
        faction,
        kind,
        state,
        count,
    }
}

/// The part of the Playbook's position that the example names, as its fourth card leaves it:
/// Syndicate executed that card's Event and 26July Rallied, so both are Ineligible, and
/// Government has 3 Resources.
fn playbook() -> Start {
    use Kind::*;
    use State::*;
    // The next card up after it is Larrazábal.
    let mut start = Start {
        eligible: [true, false, true, false],
        resources: [3, 3, 5, 24],
        ..deal(&[19, 16])
    };
    for space in &mut start.spaces {
        space.pieces = match space.id.as_str() {
            "havana" => vec![
                group(Government, Troops, Ordinary, 3),
                group(Government, Police, Ordinary, 4),
                group(Directorio, Guerrilla, Underground, 2),
                group(Syndicate, Casino, Open, 1),
            ],
            "camaguey-city" => vec![
                group(Government, Troops, Ordinary, 1),
                group(Government, Police, Ordinary, 2),
            ],
            "camaguey-province" => vec![
                group(Government, Base, Ordinary, 1),
                group(M26, Guerrilla, Underground, 1),
            ],
            "la-habana" => vec![
                group(Government, Troops, Ordinary, 2),
                group(Syndicate, Casino, Open, 1),
            ],
            "las-villas" => vec![
                group(M26, Guerrilla, Underground, 2),
                group(Directorio, Guerrilla, Underground, 1),
            ],
            "matanzas" => vec![group(M26, Guerrilla, Underground, 1)],
            "sierra-maestra" | "santiago" => vec![group(M26, Base, Ordinary, 1)],
            _ => vec![],
        };
    }
    start
}

#[test]
fn the_playbook_s_directorio_executes_the_manifesto_and_stays_eligible() {
    use Kind::*;
    use State::*;
    let mut played = Match::at(playbook().game().unwrap());
    let score = |played: &Match, faction: Faction| played.now().standings[faction.index()].score;
    let control = |played: &Match, id: &str| {
        let space = played.now().spaces.iter().find(|s| s.id == id).unwrap();
        space.control()
    };

    // "DR plays the Event."
    assert_eq!(played.now().owner, Directorio);
    let (m26, directorio) = (score(&played, M26), score(&played, Directorio));
    played.play(&["event"]);
    assert_eq!(played.now().event_executor, Some(Directorio));

    // "26July is first out", though it is Ineligible: a Base and a Guerrilla in Las Villas, and
    // "Opposition + Bases increases" by the one Base.
    assert_eq!(played.now().owner, M26);
    played.play(&["manifesto:place:las-villas:guerrilla-base"]);
    assert_eq!(
        count(&played, "las-villas", (M26, Guerrilla, Underground)),
        3
    );
    assert_eq!(count(&played, "las-villas", (M26, Base, Ordinary)), 1);
    assert_eq!(score(&played, M26), m26 + 1);

    // "Next in card Faction order is the Directorio", and its "two DR Bases are placed" in Havana.
    assert_eq!(played.now().owner, Directorio);
    played.play(&["manifesto:place:havana:base-base"]);
    assert_eq!(count(&played, "havana", (Directorio, Base, Ordinary)), 2);
    assert_eq!(score(&played, Directorio), directorio + 2);
    assert_eq!(control(&played, "havana"), Some(Government));

    // "The Syndicate comes third. All of its Bases are Casinos, so it can only place Guerrillas."
    assert_eq!(played.now().owner, Syndicate);
    let mixes = played.now().choices.iter();
    let mixes: Vec<&str> = mixes
        .filter_map(|c| c.action().strip_prefix("manifesto:place:"))
        .collect();
    assert_eq!(
        mixes,
        [
            "havana:guerrilla-guerrilla",
            "la-habana:guerrilla-guerrilla"
        ]
    );
    // "so Govt Control of the City is removed."
    played.play(&["manifesto:place:havana:guerrilla-guerrilla"]);
    assert_eq!(control(&played, "havana"), None);

    // "The Government is last": a Base and a Police cube in La Habana.
    assert_eq!(played.now().owner, Government);
    played.play(&["manifesto:place:la-habana:police-base"]);
    assert_eq!(count(&played, "la-habana", (Government, Base, Ordinary)), 1);
    assert_eq!(
        count(&played, "la-habana", (Government, Police, Ordinary)),
        1
    );
    // Nobody paid (the text names no cost), and the Event is recorded for Directorio.
    assert_eq!(played.now().resources, [3, 3, 5, 24]);
    assert_eq!(box_of(&played, Directorio), Some("Event"));

    // "The Event is over and the Government now does Ops": Train for its last 2 Resources in one
    // space, 2 Police and 2 Troops, and Transport "again" as its Special Activity.
    assert_eq!(played.now().owner, Government);
    assert_eq!(played.now().next.as_ref().unwrap().role, "2nd Eligible");
    played.play(&[
        "government:train",
        "train:select:camaguey-province",
        "train:place:police:add",
        "train:place:police:add",
        "train:place:troops:add",
        "train:place:troops:add",
        "train:place:confirm",
        "transport",
        "transport:origin:camaguey-city",
        "transport:move:matanzas:1",
        "train:finish",
    ]);
    assert_eq!(played.now().resources[Government.index()], 1);
    // One Troop against 26July's one Guerrilla: "the 26July Control marker in Matanzas is removed."
    assert_eq!(control(&played, "matanzas"), None);
    assert_eq!(
        box_of(&played, Government),
        Some("Operation after the Event")
    );

    // "DR plays the Event (but remains Eligible according to the Event text)." Government acted.
    // 26July and Syndicate did nothing, so they are Eligible again (R 2.3.7).
    played.play(&["advance-card"]);
    assert_eq!(played.now().eligible, [false, true, true, true]);
    // On Larrazábal 26July is 1st Eligible, and "the Syndicate is 2nd Eligible".
    assert_eq!(played.now().owner, M26);
    assert_eq!(played.now().eligibility.second, Some(Syndicate));
}

/// Who may remove its own pieces and open a transfer now, as the choices offer it.
fn side_choices(view: &Observation) -> Vec<(Faction, &str)> {
    let choices = view.choices.iter().filter(|c| c.supported);
    choices
        .map(|c| (c.owner, c.action()))
        .filter(|(_, action)| ["transfer", "remove"].contains(action))
        .collect()
}

/// Checks the four placement decisions that follow the Event's choice, each declined, as
/// `executor` executes it.
fn every_faction_decides(played: &mut Match, executor: Faction) {
    for faction in ORDER {
        let view = played.now().clone();
        let at = format!("{executor:?} executes, {faction:?} decides");
        assert_eq!(view.owner, faction, "{at}");
        assert_eq!(view.executing, Some(executor), "{at}");
        assert_eq!(
            view.cards.current.status,
            EventStatus::SingleInProgress {
                faction: executor,
                decider: faction
            }
        );
        // The executor alone removes pieces and opens transfers (R 1.4.1, 1.5.1).
        let own = [(executor, "transfer"), (executor, "remove")];
        assert_eq!(side_choices(&view), own, "{at}");
        // Each placement is 2 of the faction's own pieces where it already has one.
        let places: Vec<&Choice> = view
            .choices
            .iter()
            .filter(|c| c.action().starts_with("manifesto:place:"))
            .collect();
        assert!(!places.is_empty(), "{at}");
        for place in places {
            assert_eq!(place.owner, faction, "{at}");
            let (space, mix) = place.action()["manifesto:place:".len()..]
                .split_once(':')
                .unwrap();
            let space = view.spaces.iter().find(|s| s.id == space).unwrap();
            assert!(space.pieces.iter().any(|p| p.faction == faction), "{at}");
            assert_eq!(mix.split('-').count(), 2, "{at}: {mix}");
            assert!(!mix.contains("casino"), "{at}");
        }
        played.play(&[DECLINE]);
    }
}

/// Every faction may execute the Event as 1st Eligible, whichever factions Passed before it. The
/// placements keep the card's order whoever that is, a faction that Passed or that is still to
/// act among them, and the executor alone stays Eligible for having executed it.
#[test]
fn any_1st_eligible_executes_the_manifesto_and_stays_eligible() {
    assert_eq!(order(19), ORDER);
    for (passed, executor) in ORDER.into_iter().enumerate() {
        // The Llano prints Syndicate, 26July, Government, Directorio.
        let mut played = dealt(&[19, 42]);
        for faction in &ORDER[..passed] {
            played.play(&[pass(*faction)]);
        }
        let row = offered(&played, "event");
        assert!(row.supported && row.owner == executor);
        assert_eq!(row.label, "Event");
        let before = played.now().clone();
        played.play(&["event"]);
        every_faction_decides(&mut played, executor);
        assert_eq!(played.now().spaces, before.spaces);
        assert_eq!(played.now().resources, before.resources);
        assert_eq!(box_of(&played, executor), Some("Event"));

        // The next faction in order is 2nd Eligible for an Operation, and no Event (R 2.3.4).
        // The last one's Event settles the card.
        for faction in &ORDER[passed + 1..] {
            assert_eq!(played.now().owner, *faction);
            assert!(played.now().choices.iter().all(|c| c.action() != "event"));
            played.play(&[pass(*faction)]);
        }
        let ended = played
            .now()
            .eligibility
            .next_card
            .expect("the card settled");
        assert_eq!(
            ended.map(|e| (e.faction, e.eligible)),
            Faction::ALL.map(|f| (f, true))
        );
        played.play(&["advance-card"]);
        assert_eq!(played.now().eligible, [true; 4]);
        assert_eq!(played.now().owner, Syndicate);
        assert_eq!(played.now().manifesto, None);
        assert_eq!(played.now().event_executor, None);
    }
}

/// The 2nd Eligible executes it after an Operation with a Special Activity (R 2.3.4). It stays
/// Eligible by the card's text, and the 1st Eligible that acted does not (R 2.3.7).
#[test]
fn a_2nd_eligible_executes_the_manifesto_after_an_operation_with_a_special_activity() {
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
            let mut played = dealt(&[19, 42]);
            for faction in &ORDER[..at] {
                played.play(&[pass(*faction)]);
            }
            played.play(lead);
            for faction in &ORDER[at + 1..after] {
                played.play(&[pass(*faction)]);
            }
            assert_eq!(played.now().owner, executor);
            played.play(&["event"]);
            every_faction_decides(&mut played, executor);
            assert_eq!(
                box_of(&played, executor),
                Some("Limited Operation or Event")
            );
            // Nobody acts after the 2nd Eligible.
            let ended = played
                .now()
                .eligibility
                .next_card
                .expect("the card settled");
            for result in ended {
                let faction = result.faction;
                assert_eq!(result.eligible, faction != first, "{faction:?}");
            }
        }
    }
}

/// While another faction's placement waits, the executor returns a piece of its own and transfers
/// Resources, and the placement still waits afterwards (R 1.4.1, 1.5.1). The next faction places
/// from the pieces that are then Available.
#[test]
fn the_executor_removes_and_transfers_while_another_faction_places() {
    for (passed, executor) in ORDER.into_iter().enumerate() {
        let mut played = dealt(&[19, 42]);
        for faction in &ORDER[..passed] {
            played.play(&[pass(*faction)]);
        }
        played.play(&["event"]);
        // The faction that decides is another one than the executor.
        let decider = if executor == M26 {
            played.play(&[DECLINE]);
            Directorio
        } else {
            M26
        };
        let piece = match executor {
            Government => "remove:havana:troops:1",
            M26 => "remove:sierra-maestra:underground:1",
            Directorio => "remove:havana:underground:1",
            Syndicate => "remove:havana:open-casino:1",
        };
        let pieces = played.now().map_piece_count;
        played.play(&["remove"]);
        assert_eq!(played.now().owner, executor);
        played.play(&[piece, "done-removal"]);
        assert_eq!(played.now().map_piece_count, pieces - 1);
        assert_eq!(played.now().owner, decider);

        // The executor gives the deciding faction 1 Resource, which needs no answer.
        let before = played.now().resources;
        let give = format!("give:{}:1", decider.index());
        played.play(&["transfer"]);
        assert_eq!(played.now().owner, executor);
        played.play(&[&give]);
        let after = played.now().resources;
        assert_eq!(after[executor.index()], before[executor.index()] - 1);
        assert_eq!(after[decider.index()], before[decider.index()] + 1);
        assert_eq!(played.now().owner, decider);
        let remaining = ORDER.iter().position(|f| *f == decider).unwrap();
        for faction in &ORDER[remaining..] {
            assert_eq!(played.now().owner, *faction);
            played.play(&[DECLINE]);
        }
        assert_eq!(played.now().manifesto.as_ref().unwrap().pending(), None);
        assert!(!open(&played, "remove"));
    }
}

/// What the last decision and the seats say of the Event's end names the faction that executed it
/// and what comes next: the 2nd Eligible's Operation, the next card, or the end of the game.
#[test]
fn the_manifesto_s_end_names_its_executor_and_what_follows() {
    let last_words = |cards: &[u8], passed: usize| {
        let mut played = dealt(cards);
        for faction in &ORDER[..passed] {
            played.play(&[pass(*faction)]);
        }
        played.play(&["event", DECLINE, DECLINE, DECLINE]);
        let said = offered(&played, DECLINE).explanation.clone();
        let seat = |faction| View::of(played.now(), vec![], &[], faction, [Player::Agent; 4]);
        assert!(seat(Government).decision.yours);
        assert!(!seat(ORDER[passed]).decision.yours || passed == 3);
        said
    };
    let said = last_words(&[19, 42], 1);
    assert!(
        said.contains(
            "Directorio stays Eligible. The Event ends. Syndicate has the 2nd Eligible choices."
        ),
        "{said}"
    );
    let said = last_words(&[19, 42], 3);
    assert!(
        said.contains("Government stays Eligible. The Event ends. Card 19 ends"),
        "{said}"
    );
    let said = last_words(&[19], 3);
    assert!(said.contains("No card is left to play"), "{said}");

    // Nobody acts after the 2nd Eligible, so its Event ends the card (R 2.3.7).
    for executor in [Directorio, Syndicate, Government] {
        let mut played = dealt(&[19, 42]);
        played.play(&[
            "rally",
            "paid-rally:oriente:place:1",
            "infiltrate",
            "infiltrate:santiago:replace",
            "paid-rally:finish",
        ]);
        while played.now().owner != executor {
            let next = played.now().owner;
            played.play(&[pass(next)]);
        }
        played.play(&["event", DECLINE, DECLINE, DECLINE]);
        let said = &offered(&played, DECLINE).explanation;
        let end = format!(
            "{} stays Eligible. The Event ends. Card 19 ends",
            executor.name()
        );
        assert!(said.contains(&end), "{said}");
        assert!(!said.contains("choices"), "{said}");
    }
}
