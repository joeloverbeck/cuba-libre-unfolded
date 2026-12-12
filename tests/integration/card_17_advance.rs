//! #545: every settled *Alberto Bayo* (card 17) position advances once into *Pact of
//! Caracas* (card 18), and a newly reachable position stops at card 18's opening
//! decision.
//!
//! Independent expectations from the March 2019 Living Rules:
//! - R 2.3.7: the settled card's adjustment leaves every faction that executed an
//!   Operation or Event Ineligible and every other faction Eligible; card 17's shaded
//!   text keeps 26July Ineligible through card 18 even after an earlier Pass.
//! - R 2.3.8: the draw deck's top card, *Pact of Caracas*, moves to the played pile
//!   and the next card, *Sierra Maestra Manifesto*, is revealed: 19 played, 33 in
//!   the deck.
//! - R 2.3.2 and card 18's printed order (26July, Directorio, Government, Syndicate):
//!   the 1st Eligible is the leftmost Eligible faction, the 2nd Eligible the next.
//! - The advance moves no piece, Resource or Cash and changes no Control.
//!
//! Only the route this build already played on card 18 (26July's Terror with Kidnap,
//! then Directorio's Event) plays on there (`persistence`, `routes::CARD_18_ASSAULT`);
//! every other route stops at the opening decision (the owner's decision on #545,
//! 2026-12-12).
use super::explore::{Explored, all_explored, parallel};
use cuba_libre_unfolded::{
    ActionChoice, EventProgress, Faction, Observation, faction_seats::Stands, save::Session,
};
use std::{collections::HashMap, path::Path};
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

/// Card 18's printed faction order.
const PACT_ORDER: [Faction; 4] = [M26, Directorio, Government, Syndicate];

/// Card 18's 1st and 2nd Eligible factions, derived independently from the
/// factions Eligible for it.
pub(super) fn pact_roles(eligible: impl Fn(Faction) -> bool) -> (Faction, Option<Faction>) {
    let mut order = PACT_ORDER.into_iter().filter(|&faction| eligible(faction));
    let first = order
        .next()
        .expect("a settled card 17 leaves a faction Eligible");
    (first, order.next())
}

/// Advance the settled card 17 in `session`, saved at `path`, and check card 18's
/// opening against `eligible`, the factions the rules leave Eligible for it, whose
/// leftmost faction in card 18's order is the 1st Eligible. Returns the opening.
///
/// The position must be newly reachable: the advance stops at card 18's opening
/// decision, with no faction able to act.
#[track_caller]
pub(super) fn advance_to_pact(
    session: &mut Session,
    path: &Path,
    eligible: &[Faction],
) -> Observation {
    let settled = session.game().observe();
    assert_eq!((settled.current_card, settled.preview_card), (17, 18));
    assert!(
        settled.eligibility.next_card.is_some(),
        "card 17 has settled"
    );
    // At settlement the human's advance is the only choice (R 2.3.8).
    let [advance] = settled.choices.as_slice() else {
        panic!("settled card 17 offers {:?}", settled.choices);
    };
    assert_eq!(advance.action(), "advance-card");
    assert_eq!(advance.label, "Advance to Pact of Caracas");
    assert!(advance.supported);
    assert_eq!(Stands::of(session.game()), Stands::Card);
    let next_card = settled
        .eligibility
        .next_card
        .expect("a settled card 17 has its adjustment");
    for faction in PACT_ORDER {
        let result = next_card
            .iter()
            .find(|result| result.faction == faction)
            .unwrap();
        assert_eq!(
            result.eligible,
            eligible.contains(&faction),
            "{faction:?}'s Eligibility for card 18"
        );
    }

    let card_end = std::fs::read(path).unwrap();
    session
        .submit(advance.owner, settled.revision, &advance.id)
        .unwrap_or_else(|err| panic!("advancing to Pact of Caracas: {err}"));
    let opening = session.game().observe();
    let (first, second) = pact_roles(|faction| eligible.contains(&faction));

    // The card turns once (R 2.3.8).
    assert_eq!(opening.revision, settled.revision + 1);
    assert_eq!(
        (
            opening.current_card,
            opening.preview_card,
            opening.draw_count
        ),
        (18, 19, 33)
    );
    assert_eq!(opening.cards.current.title, "Pact of Caracas");
    assert_eq!(opening.cards.preview.title, "Sierra Maestra Manifesto");
    assert_eq!(opening.cards.current.order, PACT_ORDER);
    let mut played = settled.played_cards.clone();
    played.push(17);
    assert_eq!(opening.played_cards, played);

    // Nothing on the table moves.
    assert_eq!(opening.resources, settled.resources);
    assert_eq!(opening.spaces, settled.spaces);
    assert_eq!(opening.available, settled.available);
    assert_eq!(opening.standings, settled.standings);
    assert_eq!(opening.cash_available, settled.cash_available);
    assert_eq!(opening.marker_supply, settled.marker_supply);
    assert_eq!(
        (opening.aid, opening.alliance),
        (settled.aid, settled.alliance)
    );

    // Card 18 opens with card 17's adjustment and an empty action record (R 2.3.7).
    for faction in PACT_ORDER {
        assert_eq!(
            opening.eligible[faction.index()],
            eligible.contains(&faction),
            "{faction:?} on card 18"
        );
    }
    assert_eq!(opening.passed, [false; 4]);
    assert!(opening.eligibility.card_actions.is_empty());
    assert_eq!(opening.eligibility.first, first);
    assert_eq!(opening.eligibility.second, second);
    assert_eq!(
        opening.eligibility.event_restriction,
        settled.eligibility.event_restriction
    );
    assert_eq!(opening.owner, first);

    // No card-17 working state reaches card 18.
    assert_eq!(opening.executing, None);
    assert_eq!(opening.attack, None);
    assert_eq!(opening.paid_rally, None);
    assert_eq!(opening.transfer, None);
    assert_eq!(opening.removal, None);
    assert!(opening.assault_paid.is_empty());
    assert!(opening.construct_paid.is_empty());
    assert_eq!(opening.construct_box, None);
    assert_eq!(opening.next, None);

    // The build stops at the opening decision: no faction can act.
    assert!(opening.choices.is_empty(), "{:?}", opening.choices);
    assert_eq!(Stands::of(session.game()), Stands::BuildEnds);
    assert_eq!(
        opening.operation,
        format!(
            "{} is 1st Eligible on card 18. This build stops at that decision.",
            first.name()
        )
    );

    // The advance is saved, and neither it nor the settlement repeats.
    let saved = std::fs::read(path).unwrap();
    for (owner, revision) in [(advance.owner, settled.revision), (first, opening.revision)] {
        let id = format!("{revision}:advance-card");
        assert!(
            session.submit(owner, revision, &id).is_err(),
            "{id} repeated"
        );
    }
    assert_eq!(session.game().observe(), opening);
    assert_eq!(std::fs::read(path).unwrap(), saved);

    // A restart resumes card 18's opening; the previous record is the settlement.
    assert_eq!(std::fs::read(previous_path(path)).unwrap(), card_end);
    let reopened = Session::open(path, None).unwrap();
    assert_eq!(reopened.game().observe(), opening);
    opening
}

/// Whether `opening`, a card 18 opening, is the one this build plays on: card 17's
/// Terror with Kidnap and Directorio's Event, which card 18 still shows.
fn pact_plays_on(opening: &Observation) -> bool {
    opening.action == ActionChoice::Terror
        && opening.kidnap.is_some()
        && opening.event_executor == Some(Directorio)
        && opening
            .event
            .as_ref()
            .and_then(EventProgress::outcome)
            .is_some()
}

/// Across the explored card-17 graph, every settled position offers the human's advance
/// alone, and the card it turns to opens with its leftmost Eligible faction (R 2.3.7–8).
/// Only the route this build already plays on offers a card-18 choice; every other
/// opening stops at its 1st Eligible's decision. Each faction can open card 18:
/// Syndicate when 26July's Pass is overridden by the shaded text and Directorio and
/// Government both act.
#[test]
fn every_explored_settlement_advances_once_to_its_pact_opening() {
    let mut openers: HashMap<(Faction, bool), usize> = HashMap::new();
    for Explored { start, nodes } in all_explored() {
        let found = parallel(nodes, |_, node| {
            let view = node.game.observe();
            let settled = view.current_card == 17 && view.eligibility.next_card.is_some();
            if settled {
                let actions: Vec<_> = view.choices.iter().map(|c| c.action()).collect();
                assert_eq!(actions, ["advance-card"], "{start}: settled card 17");
                assert_eq!(node.next.len(), 1, "{start}: the advance leads on");
            }
            if view.current_card != 18 || !view.eligibility.card_actions.is_empty() {
                return None;
            }
            let (first, second) = pact_roles(|faction| view.eligible[faction.index()]);
            assert_eq!(view.owner, first, "{start}");
            assert_eq!(
                (view.eligibility.first, view.eligibility.second),
                (first, second),
                "{start}"
            );
            let plays_on = pact_plays_on(&view);
            if plays_on {
                assert_eq!(first, Government, "{start}");
                assert!(!view.choices.is_empty(), "{start}: Government's decision");
            } else {
                assert!(view.choices.is_empty(), "{start}: {:?}", view.choices);
            }
            assert_eq!(view.attack, None, "{start}");
            assert_eq!(view.paid_rally, None, "{start}");
            assert!(view.assault_paid.is_empty() && view.construct_paid.is_empty());
            Some((first, plays_on))
        });
        for opener in found.into_iter().flatten() {
            *openers.entry(opener).or_default() += 1;
        }
    }
    let mut reached: Vec<_> = openers.keys().copied().collect();
    reached.sort_by_key(|&(faction, plays_on)| {
        (PACT_ORDER.iter().position(|&f| f == faction), plays_on)
    });
    assert_eq!(
        reached,
        [
            (M26, false),
            (Directorio, false),
            (Government, false),
            (Government, true),
            (Syndicate, false),
        ],
        "{openers:?}"
    );
}

/// The one-faction opening: 26July Passes, Directorio executes the shaded text as 1st
/// Eligible and Government Assaults as 2nd Eligible (R 2.3.4). 26July's Pass leaves it
/// Eligible but the shaded text keeps it Ineligible through card 18, and the two actors
/// are Ineligible (R 2.3.7), so Syndicate alone opens Pact of Caracas, with no 2nd
/// Eligible faction.
#[test]
fn syndicate_alone_opens_pact_after_the_shaded_text_and_two_actions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("syndicate-alone.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "pass",
        "event:shaded",
        "resolve-shaded",
        "government:assault",
        "assault:havana:syndicate",
        "end-assault",
    ] {
        super::persistence::act(&mut session, action);
    }
    let opening = advance_to_pact(&mut session, &path, &[Syndicate]);
    assert_eq!(opening.eligibility.second, None);
    assert_eq!(
        opening
            .eligibility
            .event_restriction
            .map(|r| (r.faction, r.through_card)),
        Some((M26, 18))
    );
}
