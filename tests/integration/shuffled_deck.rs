//! A game from the printed standard set-up with a shuffled deck, in which each faction can
//! Pass and the cards turn one after another to the end (#789). What is expected here comes
//! from the printed cards, the playbook's card list (p. 36), the Living Rules' set-up (p. 20)
//! and its Sequence of Play (R 2.3), never from the game's own output.
use super::{
    faction_seats::unseen_changed,
    random_play::{Match, play_on},
    session::act,
};
use crate::explore::{Picks, parallel, pick_by_kind};
use cuba_libre_unfolded::{
    CardFacts, EventKind, Faction, Group, Kind, Observation, Refusal, Start, State, UsAlliance,
    faction_seats::{Player, Stands, View},
    save::Session,
};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

/// The Events of the deck.
pub(super) fn events() -> impl Iterator<Item = u8> {
    1..=48
}

/// Each printed faction order, by its initials, and the two cards that print it.
const ORDERS: [(&str, [u8; 2]); 24] = [
    ("GMDS", [1, 2]),
    ("GMSD", [3, 4]),
    ("GDMS", [5, 6]),
    ("GDSM", [7, 8]),
    ("GSMD", [9, 10]),
    ("GSDM", [11, 12]),
    ("MGDS", [13, 14]),
    ("MGSD", [15, 16]),
    ("MDGS", [17, 18]),
    ("MDSG", [19, 20]),
    ("MSGD", [21, 22]),
    ("MSDG", [23, 24]),
    ("DGMS", [25, 26]),
    ("DGSM", [27, 28]),
    ("DMGS", [29, 30]),
    ("DMSG", [31, 32]),
    ("DSGM", [33, 34]),
    ("DSMG", [35, 36]),
    ("SGMD", [37, 38]),
    ("SGDM", [39, 40]),
    ("SMGD", [41, 42]),
    ("SMDG", [43, 44]),
    ("SDGM", [45, 46]),
    ("SDMG", [47, 48]),
];

/// The Events with a single text. Every other one is dual-use.
const SINGLE: [u8; 5] = [11, 13, 18, 19, 35];

/// The Events with a text in a lasting-effect box (R 5.3, 5.4), as the playbook's "Event text
/// and background" (p. 32 onwards) prints the box above the text it belongs to.
const BOXES: [(u8, &str); 13] = [
    (1, "Shaded: Government Momentum"),
    (
        2,
        "Unshaded: Insurgent Capability, Shaded: Government Momentum",
    ),
    (4, "Shaded: Government Momentum"),
    (5, "Shaded: Government Momentum"),
    (6, "Shaded: Government Momentum"),
    (10, "Shaded: Government Momentum"),
    (13, "Insurgent Capability"),
    (18, "Insurgent Capability"),
    (
        22,
        "Unshaded: Insurgent Capability, Shaded: Government Momentum",
    ),
    (28, "Unshaded: Insurgent Capability"),
    (30, "Unshaded: Insurgent Capability"),
    (43, "Shaded: Insurgent Capability"),
    (48, "Shaded: Insurgent Capability"),
];

pub(super) const TITLES: [&str; 48] = [
    "Armored Cars",
    "Guantánamo Bay",
    "Eulogio Cantillo",
    "S.I.M.",
    "Rolando Masferrer",
    "Sánchez Mosquera",
    "Election",
    "General Strike",
    "Coup",
    "MAP",
    "Batista Flees",
    "BRAC",
    "El Che",
    "Operation Fisherman",
    "Come Comrades!",
    "Larrazábal",
    "Alberto Bayo",
    "Pact of Caracas",
    "Sierra Maestra Manifesto",
    "The Twelve",
    "Fangio",
    "Raúl",
    "Radio Rebelde",
    "Vilma Espín",
    "Escapade",
    "Rodríguez Loeches",
    "Echeverría",
    "Morgan",
    "Fauré Chomón",
    "The Guerrilla Life",
    "Escopeteros",
    "Resistencia Cívica",
    "Carlos Prío",
    "US Speaking Tour",
    "Defections",
    "Eloy Gutiérrez Menoyo",
    "Herbert Matthews",
    "Meyer Lansky",
    "Turismo",
    "Ambassador Smith",
    "Fat Butcher",
    "Llano",
    "Mafia Offensive",
    "Rebel Air Force",
    "Anastasia",
    "Sinatra",
    "Pact of Miami",
    "Santo Trafficante Jr",
];

pub(super) fn order(card: u8) -> [Faction; 4] {
    let (initials, _) = ORDERS
        .iter()
        .find(|(_, cards)| cards.contains(&card))
        .unwrap();
    let mut letters = initials.chars();
    std::array::from_fn(|_| match letters.next().unwrap() {
        'G' => Faction::Government,
        'M' => Faction::M26,
        'D' => Faction::Directorio,
        _ => Faction::Syndicate,
    })
}

/// The standard set-up with these cards in this order.
pub(super) fn dealt(cards: &[u8]) -> Match {
    Match::at(deal(cards).game().unwrap())
}

pub(super) fn deal(cards: &[u8]) -> Start {
    Start {
        current_card: cards[0],
        draw_deck: cards[1..].to_vec(),
        ..Start::standard(1)
    }
}

/// The Pass that ends a card says that no Event was executed only where none was (R 2.3.3,
/// 2.3.7).
#[test]
fn the_last_pass_says_that_a_card_ends_without_an_event_only_when_nobody_executed_it() {
    const DECLINE: &str = "manifesto:decline";
    let events: [(u8, &[&str]); 5] = [
        (17, &["event:shaded", "resolve-shaded"]),
        (19, &["event", DECLINE, DECLINE, DECLINE, DECLINE]),
        (
            20,
            &[
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1",
            ],
        ),
        (21, &["event:unshaded", "fangio:shift:havana"]),
        (
            21,
            &[
                "event:shaded",
                "fangio:shaded:cash:havana:government:police",
                "fangio:shaded:cash:la-habana:26july:underground",
                "fangio:shaded:commit",
            ],
        ),
    ];
    for (card, event) in events {
        for executed in [true, false] {
            let mut played = dealt(&[card, 42]);
            let at = format!("card {card}, the Event executed: {executed}");
            if executed {
                played.play(event);
            }
            let last = loop {
                let view = played.now();
                let action = pass(view.owner);
                let row = view.choices.iter().find(|c| c.action() == action);
                let said = row.unwrap_or_else(|| panic!("{at}")).explanation.clone();
                played.play(&[action]);
                if played.now().eligibility.next_card.is_some() {
                    break said;
                }
            };
            assert!(last.contains(&format!("Card {card} ends")), "{at}: {last}");
            assert_eq!(last.contains("without an Event"), !executed, "{at}: {last}");
        }
    }
}

#[test]
fn every_event_states_its_printed_title_order_kind_and_boxes() {
    let mut shown: BTreeMap<u8, CardFacts> = BTreeMap::new();
    for card in events() {
        shown.insert(card, dealt(&[card]).now().cards.current.clone());
    }
    assert!(shown.keys().copied().eq(1..=48));
    for (card, facts) in shown {
        assert_eq!(facts.title, TITLES[usize::from(card) - 1], "card {card}");
        assert_eq!(facts.order, order(card), "card {card}");
        let kind = if SINGLE.contains(&card) {
            EventKind::Single
        } else {
            EventKind::DualUse
        };
        assert_eq!(facts.kind, kind, "card {card}");
        // No Event is in effect here, which the tag says after the boxes it names.
        let boxes = BOXES.iter().find(|(boxed, _)| *boxed == card);
        let words = match boxes {
            None => "None".to_owned(),
            Some((_, boxes @ "Insurgent Capability")) => {
                format!("{boxes} · not in effect until executed")
            }
            Some((_, boxes)) if boxes.contains(", ") => {
                format!("{}\nNeither is in effect", boxes.replace(", ", "\n"))
            }
            Some((_, boxes)) => format!("{boxes}\nNot in effect until executed"),
        };
        assert_eq!(facts.words.lasting, words, "card {card}");
    }
}

#[test]
fn the_standard_start_is_the_printed_deployment() {
    use Faction::*;
    use State::{Open, Ordinary, Underground};
    let game = Start::standard(3).game().unwrap();
    let view = game.observe();
    // Every group on the map, as "Government Forces" to "Syndicate Forces" list them.
    let printed = [
        ("havana", Government, Kind::Troops, Ordinary, 6),
        ("havana", Government, Kind::Police, Ordinary, 4),
        ("camaguey-city", Government, Kind::Troops, Ordinary, 1),
        ("camaguey-city", Government, Kind::Police, Ordinary, 2),
        ("santiago", Government, Kind::Troops, Ordinary, 2),
        ("santiago", Government, Kind::Police, Ordinary, 2),
        ("las-villas", Government, Kind::Troops, Ordinary, 3),
        ("la-habana", M26, Kind::Guerrilla, Underground, 1),
        ("sierra-maestra", M26, Kind::Guerrilla, Underground, 2),
        ("sierra-maestra", M26, Kind::Base, Ordinary, 1),
        ("santiago", M26, Kind::Guerrilla, Underground, 1),
        ("havana", Directorio, Kind::Guerrilla, Underground, 2),
        (
            "camaguey-province",
            Directorio,
            Kind::Guerrilla,
            Underground,
            1,
        ),
        ("havana", Syndicate, Kind::Casino, Open, 1),
        ("la-habana", Syndicate, Kind::Casino, Open, 1),
        ("pinar-del-rio", Syndicate, Kind::Casino, Open, 1),
    ];
    let mut groups: Vec<_> = view
        .spaces
        .iter()
        .flat_map(|space| {
            let of = move |g: &Group| (space.id.as_str(), g.faction, g.kind, g.state, g.count);
            space.pieces.iter().map(of)
        })
        .collect();
    let on = |id: &str| view.spaces.iter().find(|space| space.id == id).unwrap();
    for group in printed {
        let at = groups.iter().position(|found| *found == group);
        groups.remove(at.unwrap_or_else(|| panic!("{group:?} is set up")));
    }
    assert_eq!(groups, [], "nothing else is set up");

    let control = [
        ("havana", Some(Government)),
        ("camaguey-city", Some(Government)),
        ("santiago", Some(Government)),
        ("las-villas", Some(Government)),
        ("sierra-maestra", Some(M26)),
        ("camaguey-province", Some(Directorio)),
        ("pinar-del-rio", Some(Syndicate)),
        ("la-habana", None),
        ("matanzas", None),
        ("oriente", None),
    ];
    for (space, faction) in control {
        assert_eq!(on(space).control(), faction, "Control of {space}");
    }
    let support = [
        ("pinar-del-rio", 2),
        ("havana", 2),
        ("la-habana", 1),
        ("camaguey-city", 1),
        ("matanzas", -1),
        ("camaguey-province", -1),
        ("oriente", -1),
        ("sierra-maestra", -2),
        ("las-villas", 0),
        ("santiago", 0),
    ];
    for (space, level) in support {
        assert_eq!(on(space).support, level, "Support of {space}");
    }
    assert!(view.spaces.iter().all(|s| s.terror == 0 && !s.sabotage));

    // The markers, and the four totals that the set-up prints for its check.
    assert_eq!(view.resources[Government.index()], 15);
    assert_eq!(view.resources[M26.index()], 10);
    assert_eq!(view.resources[Directorio.index()], 5);
    assert_eq!(view.resources[Syndicate.index()], 15);
    assert_eq!((view.aid, view.alliance), (15, UsAlliance::Firm));
    assert_eq!(view.eligible, [true; 4]);
    assert_eq!(
        Faction::ALL.map(|f| view.standings[f.index()].score),
        [16, 7, 1, 3],
        "Total Support, Opposition + Bases, Directorio Population + Bases, Open Casinos"
    );
    assert!(view.played_cards.is_empty());
    assert_eq!(view.cash_available, 4);
}

#[test]
fn the_seed_shuffles_the_deck() {
    let deck = |seed| {
        let start = Start::standard(seed);
        let mut deck = vec![start.current_card];
        deck.extend(start.draw_deck);
        deck
    };
    let mut openings = BTreeSet::new();
    for seed in 0..40 {
        let dealt = deck(seed);
        assert_eq!(dealt, deck(seed), "seed {seed} deals one deck");
        assert_ne!(dealt, deck(seed + 1), "seed {seed} and the next differ");
        openings.insert(dealt[0]);
        let mut sorted = dealt;
        sorted.sort_unstable();
        assert!(
            sorted.into_iter().eq(events()),
            "seed {seed} deals each once"
        );
    }
    assert!(openings.len() > 20, "{openings:?}");
}

pub(super) fn pass(faction: Faction) -> &'static str {
    match faction {
        Faction::Government => "government:pass",
        Faction::M26 => "pass",
        Faction::Directorio => "directorio:pass",
        Faction::Syndicate => "syndicate:pass",
    }
}

/// The position that a Pass by each faction in the printed order leads to, on every card.
fn pass_through(cards: &[u8]) -> Match {
    let mut played = dealt(cards);
    // Government, 26July, Directorio, Syndicate (p. 20).
    let mut resources = [15u8, 10, 5, 15];
    for (at, &card) in cards.iter().enumerate() {
        let opened = played.now().clone();
        assert_eq!(opened.current_card, card);
        assert_eq!(opened.preview_card, cards.get(at + 1).copied());
        assert_eq!(opened.played_cards, cards[..at]);
        assert_eq!(opened.draw_count, cards.len() - at - 1);
        assert_eq!(opened.eligible, [true; 4], "on card {card}");
        assert!(!opened.ended);
        for faction in order(card) {
            let view = played.now().clone();
            assert_eq!(view.owner, faction, "on card {card}");
            assert_eq!(view.eligibility.first, faction);
            played.play(&[pass(faction)]);
            // R 2.3.3: 3 Resources for Government and 1 for each other, up to 49 (R 1.8).
            let gain = if faction == Faction::Government { 3 } else { 1 };
            let held = &mut resources[faction.index()];
            *held = (*held + gain).min(49);
            assert_eq!(played.now().resources, resources, "on card {card}");
        }
        // Whoever Passes stays Eligible (R 2.3.3, 2.3.7).
        assert_eq!(played.now().eligible, [true; 4]);
        if at + 1 < cards.len() {
            played.play(&["advance-card"]);
        }
    }
    played
}

#[test]
fn four_passes_on_every_card_play_a_shuffled_deck_to_its_end() {
    for seed in 1..=6 {
        let start = Start::standard(seed);
        let mut cards = vec![start.current_card];
        cards.extend(start.draw_deck);
        let end = pass_through(&cards);
        let view = end.now();
        // 48 cards: 3 for Government on each and 1 for each other faction reach the cap of 49.
        assert_eq!(view.resources, [49; 4]);
        assert_eq!(view.piles.played, 48);
        assert_eq!((view.piles.deck, view.draw_count), (0, 0));
        assert!(view.ended);
        assert!(view.choices.is_empty());
        assert_eq!(view.map_piece_count, dealt(&cards).now().map_piece_count);
    }
}

#[test]
fn any_card_opens_the_game_follows_any_other_and_comes_last() {
    let cards: Vec<u8> = events().collect();
    // A round goes 0, 1, -1, 2, -2 and so on from its own first card. Two neighbours in it
    // differ by another step each time, so over the rounds each ordered pair of cards meets
    // once, and each card is once first and once last.
    let count = cards.len();
    assert_eq!(count % 2, 0, "the steps of an even round all differ");
    let mut met = BTreeSet::new();
    let (mut first, mut last) = (BTreeSet::new(), BTreeSet::new());
    for start in 0..count {
        let round: Vec<u8> = (0..count)
            .map(|i| {
                let step = i.div_ceil(2);
                let step = if i % 2 == 1 { step } else { count - step };
                cards[(start + step) % count]
            })
            .collect();
        first.insert(round[0]);
        last.insert(round[count - 1]);
        met.extend(round.windows(2).map(|pair| (pair[0], pair[1])));
        pass_through(&round);
    }
    assert_eq!(first.len(), count);
    assert_eq!(last.len(), count);
    assert_eq!(met.len(), count * (count - 1), "every ordered pair");
}

#[test]
fn after_the_last_event_the_game_has_ended_and_names_no_winner() {
    let mut played = pass_through(&[23, 17, 40]);
    let view = played.now().clone();
    assert!(view.ended);
    assert_eq!(view.current_card, 40);
    assert_eq!(
        (view.preview_card, view.cards.preview.as_ref()),
        (None, None)
    );
    assert_eq!(
        view.operation,
        "Card 40 ended, and the game with it: no card is left to play"
    );
    // The last Event stays face up on the three played, and the draw deck is empty.
    assert_eq!((view.piles.played, view.piles.deck), (3, 0));
    assert_eq!(view.deck.words.cards, "0 · the deck is empty");
    let position = played.now.clone();
    for faction in Faction::ALL {
        let seat = seen_by(&played, faction);
        assert_eq!(seat.decision.stands, Stands::Ended);
        assert_eq!(seat.decision.faction, None, "nobody decides any more");
        assert_eq!(
            seat.decision.note,
            "The game has ended: card 40 was the last, and no card is left to play. This build names no winner. Nothing more will come."
        );
        assert_eq!(seat.state.current_card.facts.number, 40);
        assert!(seat.state.preview_card.is_none());
        assert_eq!(seat.state.played.len(), 3);
        assert!(seat.choices.is_empty());
        assert!(!seat.proclamations.can_publish);
        for action in ["advance-card", pass(faction)] {
            let id = format!("{}:{action}", view.revision);
            assert!(played.now.submit(faction, view.revision, &id).is_err());
        }
    }
    assert_eq!(played.now, position, "a refused decision changes nothing");
    // The last action's report tells no Eligibility for a card that never comes.
    let notes = played.last().notes;
    assert!(
        notes
            .iter()
            .flat_map(|note| &note.lines)
            .eq(["26July is in the Pass box."]),
        "{notes:?}"
    );
}

fn seen_by(played: &Match, faction: Faction) -> View {
    View::of(
        played.now(),
        played.reports.all(),
        &[],
        faction,
        [Player::Agent; 4],
    )
}

#[test]
fn an_event_that_is_not_built_says_so_and_nobody_can_execute_it() {
    for card in events().filter(|card| ![17, 19, 20, 21].contains(card)) {
        let mut played = dealt(&[card, if card == 1 { 2 } else { 1 }]);
        for faction in order(card) {
            let view = played.now().clone();
            let texts: Vec<_> = view
                .choices
                .iter()
                .filter(|choice| choice.action().starts_with("event"))
                .collect();
            let expected: &[&str] = if SINGLE.contains(&card) {
                &["event"]
            } else {
                &["event:unshaded", "event:shaded"]
            };
            assert!(
                texts
                    .iter()
                    .map(|choice| choice.action())
                    .eq(expected.iter().copied())
            );
            for choice in texts {
                assert!(!choice.supported);
                assert_eq!(choice.owner, faction);
                assert_eq!(choice.refusal, Some(Refusal::NotBuilt));
                let said = format!(
                    "This build does not play {} yet, so nobody can execute it. The card's picture shows its text.",
                    TITLES[usize::from(card) - 1]
                );
                assert!(
                    choice.explanation.ends_with(&said),
                    "{}",
                    choice.explanation
                );
                assert!(
                    played
                        .now
                        .submit(faction, view.revision, &choice.id)
                        .is_err()
                );
            }

            // The seat reads it on the card and in its choices.
            let seat = seen_by(&played, faction);
            for statement in &seat.state.current_card.texts {
                assert_eq!(
                    statement.statement,
                    "This build does not play this Event yet, so its text is not stated here."
                );
            }
            assert_eq!(seat.state.current_card.texts.len(), expected.len());
            assert_eq!(
                seat.choices
                    .iter()
                    .filter(|c| c.id.contains(":event"))
                    .count(),
                expected.len()
            );
            played.play(&[pass(faction)]);
        }
    }
}

/// Alberto Bayo's shaded text keeps 26July "Ineligible through next card", whichever comes.
#[test]
fn shaded_alberto_bayo_keeps_26july_out_of_the_next_card_only() {
    use Faction::*;
    for deck in [[17, 1, 2], [17, 47, 13]] {
        let mut played = dealt(&deck);
        played.play(&["pass", "event:shaded", "resolve-shaded"]);
        // Government is 2nd Eligible after Directorio's Event, and Syndicate after it.
        played.play(&["government:pass", "syndicate:pass", "advance-card"]);
        let view = played.now().clone();
        assert_eq!(view.current_card, deck[1]);
        // Directorio executed the Event and 26July is named by it (R 2.3.7).
        assert_eq!(view.eligible, [true, false, false, true]);
        for faction in order(deck[1]) {
            if [Government, Syndicate].contains(&faction) {
                assert_eq!(played.now().owner, faction);
                played.play(&[pass(faction)]);
            }
        }
        assert_eq!(played.now().eligible, [true; 4], "through that card only");
        played.play(&["advance-card"]);
        assert_eq!(played.now().owner, order(deck[2])[0]);
    }
    // As the last card it names nobody's next one.
    let mut last = dealt(&[23, 17]);
    last.play(&[
        "pass",
        "syndicate:pass",
        "directorio:pass",
        "government:pass",
        "advance-card",
    ]);
    last.play(&["event:shaded", "resolve-shaded"]);
    last.play(&["directorio:pass", "government:pass", "syndicate:pass"]);
    assert!(last.now().ended && last.now().choices.is_empty());
}

/// R 2.3.7: whoever executed on card 17 is Ineligible on the card that follows, whichever it
/// is, and whoever Passed or did nothing is Eligible.
#[test]
fn a_turned_card_opens_with_the_eligibility_that_alberto_bayo_leaves() {
    use Faction::*;
    let rallies = [
        "rally",
        "paid-rally:sierra-maestra:place:2",
        "paid-rally:finish",
        "directorio:limited-operation",
        "paid-rally:camaguey-province:place:1",
        "paid-rally:finish",
    ];
    let event = [
        "event:unshaded",
        "rally:beneficiary:directorio",
        "directorio:pass",
        "government:pass",
        "syndicate:pass",
    ];
    for (play, out) in [
        (&rallies[..], &[M26, Directorio][..]),
        (&event[..], &[M26][..]),
    ] {
        for deck in [[17, 40, 1], [17, 23, 40]] {
            let mut played = dealt(&deck);
            played.play(play);
            played.play(&["advance-card"]);
            let mut takers = order(deck[1]).into_iter().filter(|f| !out.contains(f));
            let view = played.now().clone();
            assert_eq!(view.current_card, deck[1]);
            for faction in Faction::ALL {
                let eligible = view.eligible[faction.index()];
                assert_eq!(eligible, !out.contains(&faction), "{faction:?} {deck:?}");
            }
            assert_eq!(view.eligibility.first, takers.next().unwrap());
            played.play(&[pass(view.eligibility.first)]);
            for faction in takers {
                played.play(&[pass(faction)]);
            }
            // They Passed or did nothing on it, so every faction is Eligible again.
            assert_eq!(played.now().eligible, [true; 4]);
            played.play(&["advance-card"]);
            assert_eq!(played.now().owner, order(deck[2])[0]);
        }
    }
}

/// Card 17's shaded text prints "through next card", and that card may be any.
#[test]
fn alberto_bayo_s_shaded_text_names_no_card_that_the_deck_lacks() {
    for (cards, at) in [([17, 40], 0), ([40, 17], 1)] {
        let played = dealt(&cards);
        for faction in Faction::ALL {
            let view = serde_json::to_value(seen_by(&played, faction)).unwrap();
            let state = &view["state"];
            let card = [&state["current_card"], &state["preview_card"]][at];
            assert_eq!(card["number"], 17);
            assert_eq!(
                card["texts"][1]["statement"],
                "Every 26July Guerrilla on the map becomes Active, and 26July is Ineligible until the next card has been played."
            );
        }
    }
}

/// The fixed Attack, Terror and Kidnap of the prepared test position belong to it alone: where a
/// shuffled deck turns *Alberto Bayo* and *Pact of Caracas* one after the other, 26July and
/// Directorio have the choices of any other card on both (#792).
#[test]
fn a_shuffled_deck_with_cards_17_and_18_in_order_is_not_the_prepared_position() {
    for deck in [[17, 18, 23], [17, 18, 19]] {
        let mut played = dealt(&deck);
        for card in [17, 18] {
            for faction in order(card) {
                let view = played.now();
                assert_eq!((view.current_card, view.owner), (card, faction));
                for name in ["attack", "kidnap", "ambush"] {
                    let fixed = view.choices.iter().filter(|c| c.action().ends_with(name));
                    assert!(
                        fixed.into_iter().all(|c| !c.supported),
                        "{faction:?} {name}"
                    );
                }
                if faction == Faction::M26 {
                    let mut choices = view.choices.iter();
                    assert!(!choices.any(|c| c.action() == "terror" && c.supported));
                }
                played.play(&[pass(faction)]);
            }
            played.play(&["advance-card"]);
        }
        assert_eq!(played.now().current_card, deck[2]);
    }
}

/// Games of a few cards played at random, with *Alberto Bayo*, *Pact of Caracas*, the *Manifesto*,
/// *The Twelve*, *Fangio* or *Raúl* first, in the middle and last among them: every position keeps the game's pieces,
/// tells nobody the deck, and opens again.
#[test]
fn random_games_keep_their_pieces_and_their_deck_secret_to_the_end() {
    let told = |seen: &Observation, faction| {
        json!(View::of(seen, vec![], &[], faction, [Player::Agent; 4]))
    };
    let count = |view: &Observation| -> Vec<u8> {
        let on_map = view.spaces.iter().flat_map(|space| &space.pieces);
        let mut all = BTreeMap::new();
        for group in on_map.chain(&view.available) {
            *all.entry(format!("{:?} {:?}", group.faction, group.kind))
                .or_insert(0) += group.count;
        }
        all.into_values().collect()
    };
    // Two games for each place that Alberto Bayo can have in a deck of six, and one for each place
    // that each of the others can have in a deck of three.
    let bayo = (0..12).map(|seed| (seed, 17, seed as usize % 6, 6));
    let others = [18, 19, 20, 21, 22]
        .into_iter()
        .flat_map(|named| (0..3).map(move |place| (named, place)));
    let others = others
        .zip(12..)
        .map(|((named, place), seed)| (seed, named, place, 3));
    let games: Vec<(u64, u8, usize, usize)> = bayo.chain(others).collect();
    parallel(&games, |_, &(seed, named, place, cards)| {
        let mut start = Start::standard(seed);
        let mut deck = vec![start.current_card];
        deck.append(&mut start.draw_deck);
        deck.retain(|card| *card != named);
        deck.truncate(cards - 1);
        deck.insert(place, named);
        start.current_card = deck.remove(0);
        start.draw_deck = deck;
        let mut played = Match::at(start.game().unwrap());
        let printed = count(played.now());
        play_on(
            &mut played,
            &mut Picks(seed),
            3000,
            |played, picks| {
                let first = |action: &str| action.split(':').next().unwrap().to_owned();
                pick_by_kind(played.now(), picks, first, |_| true, &["pass"])
            },
            |played, _| {
                assert_eq!(count(played.now()), printed);
                // Another deck under the preview and other random states look the same.
                let other = unseen_changed(&played.now).observe();
                assert_eq!(json!(played.now()), json!(other));
                let owner = played.now().owner;
                assert_eq!(told(played.now(), owner), told(&other, owner));
            },
        );
        assert!(
            played.now().ended,
            "seed {seed} stands at {}",
            played.now().operation
        );
        assert_eq!(usize::from(played.now().piles.played), cards);

        // The save holds the start and the decisions, and opens on the same position.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("shuffled.json");
        let mut session = Session::create_from(&path, start).unwrap();
        for (_, action) in &played.decisions {
            act(&mut session, action);
        }
        drop(session);
        let reopened = Session::open(&path, None).unwrap();
        assert_eq!(reopened.observe(), *played.now());
        assert_eq!(reopened.game(), &played.now);
    });
}
