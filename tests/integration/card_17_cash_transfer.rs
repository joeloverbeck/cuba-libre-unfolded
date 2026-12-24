//! #560: a Cash owner's transfer on *Alberto Bayo* (card 17), after Syndicate's Profit in
//! Construct or Rally (R 1.5.1, 2.3.6, 4.5.1–4.5.2).
//!
//! Independent expectations from the March 2019 Living Rules and the prepared opening:
//! - R 4.5.2: "The owner may transfer the Cash to another Guerrilla or cube in the same
//!   space at any time (even as the Guerrilla is removed or replaced and including to
//!   another Faction's piece)." The holder's faction owns it.
//! - Only Profit's Place Cash puts Cash on the map here, and Syndicate acts last. Havana
//!   opens with 6 Troops, 4 Police and 2 Underground Directorio Guerrillas; Syndicate has
//!   a Guerrilla there once it Rallies there. La Habana and Pinar del Río, the other two
//!   spaces with an open Casino, have no piece that can hold Cash until Syndicate Rallies
//!   there, and then only that one Guerrilla.
//! - After three Passes Government, 26July, Directorio and Syndicate hold 9, 1, 6 and 15
//!   Resources (R 2.3.3).
use super::card_17_advance::advance_to_pact;
use super::card_17_muscle::{Table, on_commit};
use super::session::{refused, refused_action};
use cuba_libre_unfolded::{
    Choice, Faction, HeldCash, Kind, Observation, SequenceBox, State, Transfer, editions::Editions,
    reports::Report, save::Session,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

use Faction::{Directorio, Government, M26, Syndicate};

const THREE_PASSES: [&str; 3] = ["pass", "directorio:pass", "government:pass"];
const AFTER_SHADED: [&str; 4] = [
    "event:shaded",
    "resolve-shaded",
    "directorio:pass",
    "government:pass",
];
const AFTER_UNSHADED: [&str; 5] = [
    "event:unshaded",
    "rally:beneficiary:26july",
    "rally:sierra-maestra:place:4",
    "directorio:pass",
    "government:pass",
];

/// Submits an offered action as the faction that owns its choice. No card-17 position
/// offers Launder, whoever owns the Cash: Profit is a Special Activity, and R 2.3.6 needs
/// an Operation without one.
#[track_caller]
fn act(session: &mut Session, action: &str) {
    super::session::act(session, action);
    let view = session.game().observe();
    assert!(
        view.choices.iter().all(|c| !c.action().contains("launder")),
        "Launder after `{action}`"
    );
}

fn offered<'a>(view: &'a Observation, action: &str) -> &'a Choice {
    view.choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| {
            panic!(
                "`{action}` is offered: {:?}",
                view.choices.iter().map(Choice::action).collect::<Vec<_>>()
            )
        })
}

fn played(path: &Path, route: &[&str], actions: &[&str]) -> Session {
    let mut session = Session::create_seeded(path, 5).unwrap();
    for action in route.iter().chain(actions) {
        act(&mut session, action);
    }
    session
}

/// Every Cash holder on the map: its space, faction, kind and Cash.
fn cash(view: &Observation) -> Vec<(String, Faction, Kind, u8)> {
    HeldCash::on(&view.spaces)
        .into_iter()
        .map(|held| (held.space, held.owner, held.kind, held.cash))
        .collect()
}

fn havana(owner: Faction, kind: Kind) -> Vec<(String, Faction, Kind, u8)> {
    vec![("havana".into(), owner, kind, 1)]
}

/// The transfers offered in `view`, by id, each with its owner.
fn transfers(view: &Observation) -> BTreeMap<String, Faction> {
    view.choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("cash-transfer:"))
        .map(|c| (c.action().to_owned(), c.owner))
        .collect()
}

fn reopens(session: &Session, path: &Path) {
    let reopened = Session::open(path, None).unwrap();
    assert_eq!(reopened.game().observe(), session.game().observe());
}

const CONSTRUCT_BOX: &str = "The 2nd Eligible's Construct takes the Operation + Special Activity box, with or without Profit, Muscle or Bribe (local policy; R 2.3.4).";
const RALLY_BOX: &str = "Syndicate's Rally after the Event takes the Operation + Special Activity box, with or without Profit, Muscle or Bribe (local policy, #556; R 2.3.4).";
const CARD_ENDS: &str =
    "Card 17 ends after Eligibility is adjusted. Pact of Caracas stays in preview (R 2.3.7).";

const POLICE: &str = "government:police";
const TROOPS: &str = "government:troops";
const DIRECTORIO: &str = "directorio:underground";
const SYNDICATE: &str = "syndicate:underground";

/// Havana's transfer from the one holder of group `from` to a piece of group `to`.
fn give(from: &str, to: &str) -> String {
    format!("cash-transfer:havana:{from}:1:to:{to}")
}

/// Construct pays Havana, then Profit places 1 Cash there under a piece of `holder`.
fn construct_with_cash(path: &Path, route: &[&str], holder: &str) -> Session {
    let mut session = played(
        path,
        route,
        &["syndicate:construct", "construct:havana:place", "profit"],
    );
    act(&mut session, &format!("profit:place:havana:{holder}"));
    act(&mut session, "profit:commit");
    session
}

/// Rally pays Havana, then Profit places 1 Cash there under a piece of `holder`.
fn rally_with_cash(path: &Path, route: &[&str], holder: &str) -> Session {
    let mut session = played(
        path,
        route,
        &["syndicate:rally", "paid-rally:havana:place:1", "profit"],
    );
    act(&mut session, &format!("profit:place:havana:{holder}"));
    act(&mut session, "profit:commit");
    session
}

/// The first worked position: Construct pays Havana (15 → 10), Profit places 1 Cash under
/// Police, and Government moves it to its Troops while Syndicate decides. Government still
/// owns it, no piece or Resource moved, and Syndicate's Construct continues.
#[test]
fn government_moves_its_cash_from_police_to_troops_while_syndicate_constructs() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = played(
        &path,
        &THREE_PASSES,
        &[
            "syndicate:construct",
            "construct:havana:place",
            "profit",
            "profit:place:havana:government:police",
            "profit:commit",
        ],
    );
    let placed = session.game().observe();
    assert_eq!(cash(&placed), havana(Government, Kind::Police));
    assert_eq!(placed.owner, Syndicate);
    let to_troops = "cash-transfer:havana:government:police:1:to:government:troops";
    let offer = offered(&placed, to_troops);
    assert!(offer.supported);
    assert_eq!(offer.owner, Government);

    act(&mut session, to_troops);
    let moved = session.game().observe();
    assert_eq!(cash(&moved), havana(Government, Kind::Troops));
    assert_eq!(moved.owner, Syndicate);
    assert_eq!(moved.executing, Some(Syndicate));
    assert_eq!(moved.resources, [9, 1, 6, 10]);
    assert_eq!(moved.cash_available, 3);
    assert!(offered(&moved, "end-construct").supported);
    let pieces =
        |view: &Observation| -> Vec<_> { view.spaces.iter().map(|s| s.pieces.clone()).collect() };
    assert_eq!(pieces(&moved), pieces(&placed));
}

/// Every pair of different groups among the four that can hold Cash in Havana, in both
/// directions: twelve transfers in one walk, all while Syndicate decides in its Rally.
/// At each step only the holder's faction may transfer, and only to the other three.
#[test]
fn cash_goes_between_every_two_groups_in_havana_in_both_directions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_with_cash(&path, &THREE_PASSES, TROOPS);
    let start = session.game().observe();
    let groups = [
        (TROOPS, Government, Kind::Troops),
        (POLICE, Government, Kind::Police),
        (DIRECTORIO, Directorio, Kind::Guerrilla),
        (SYNDICATE, Syndicate, Kind::Guerrilla),
    ];
    // T→P→T→D→T→S→P→D→P→S→D→S→T takes each of the twelve ordered pairs once.
    let walk = [0, 1, 0, 2, 0, 3, 1, 2, 1, 3, 2, 3, 0];
    let mut taken = std::collections::HashSet::new();
    for step in walk.windows(2) {
        let (from, owner, kind) = groups[step[0]];
        let view = session.game().observe();
        assert_eq!(cash(&view), havana(owner, kind));
        let expected = groups
            .iter()
            .filter(|(to, ..)| *to != from)
            .map(|(to, ..)| (give(from, to), owner))
            .collect();
        assert_eq!(transfers(&view), expected);
        act(&mut session, &give(from, groups[step[1]].0));
        assert!(taken.insert((step[0], step[1])));
        let after = session.game().observe();
        assert_eq!(after.owner, Syndicate);
        assert_eq!(after.resources, start.resources);
        assert_eq!(after.cash_available, 3);
        assert_eq!(after.standings, start.standings);
        for (was, is) in start.spaces.iter().zip(&after.spaces) {
            assert_eq!((&was.pieces, was.support), (&is.pieces, is.support));
        }
    }
    assert_eq!(taken.len(), 12);
    reopens(&session, &path);
}

/// La Habana's Cash sits under Syndicate's one new Guerrilla, beside a Casino and no
/// other Guerrilla or cube, so its transfer is refused and says why. Havana's, placed by
/// the same Profit, may go to any of three groups there and never to La Habana.
#[test]
fn cash_without_another_guerrilla_or_cube_beside_it_stays() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = played(
        &path,
        &THREE_PASSES,
        &[
            "syndicate:rally",
            "paid-rally:havana:place:1",
            "paid-rally:la-habana:place:1",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:place:la-habana:syndicate:underground",
            "profit:commit",
        ],
    );
    let view = session.game().observe();
    let expected = [POLICE, TROOPS, DIRECTORIO]
        .map(|to| (give(SYNDICATE, to), Syndicate))
        .into();
    assert_eq!(transfers(&view), expected);
    let stuck = "cash-transfer:la-habana:syndicate:underground:1";
    let refusal = "No other Guerrilla or cube is in La Habana to receive the Cash of Syndicate's Guerrilla (Underground) (R 1.5.1, 4.5.2).";
    let offer = offered(&view, stuck);
    assert!(!offer.supported);
    assert_eq!(offer.explanation, refusal);
    let revision = view.revision;
    assert_eq!(
        refused_action(&mut session, &path, Syndicate, revision, stuck),
        refusal
    );
    // Syndicate alone owns Cash, so Finish asks nobody.
    act(&mut session, "paid-rally:finish");
    let settled = session.game().observe();
    assert_eq!(settled.cash_ask, None);
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
}

/// The third worked position: with Government's Cash on the map, Syndicate's Finish asks
/// Government before anything is recorded. Only Government acts then: its two transfers
/// and keeping the Cash. Keeping it settles the card with nothing moved.
#[test]
fn finish_asks_government_to_transfer_or_keep_before_the_card_settles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = construct_with_cash(&path, &THREE_PASSES, POLICE);
    act(&mut session, "end-construct");
    let asked = session.game().observe();
    assert_eq!(asked.owner, Government);
    assert_eq!(asked.cash_ask, Some(Government));
    assert_eq!(asked.executing, Some(Syndicate));
    assert_eq!(asked.eligibility.syndicate_box, None);
    let offers: Vec<(Faction, &str, bool)> = asked
        .choices
        .iter()
        .map(|c| (c.owner, c.action(), c.supported))
        .collect();
    assert_eq!(
        offers,
        [
            (Government, give(POLICE, TROOPS).as_str(), true),
            (Government, give(POLICE, DIRECTORIO).as_str(), true),
            (Government, "keep-cash", true),
        ]
    );
    reopens(&session, &path);
    for (faction, action) in [
        (Syndicate, "end-construct"),
        (Syndicate, "construct:santiago:place"),
        (Syndicate, "transfer"),
        (Syndicate, "remove"),
        (Syndicate, "back-to-choice"),
        (Syndicate, "keep-cash"),
        (Directorio, "keep-cash"),
        (Government, "advance-card"),
    ] {
        refused_action(&mut session, &path, faction, asked.revision, action);
    }

    act(&mut session, "keep-cash");
    let settled = session.game().observe();
    assert_eq!(settled.cash_ask, None);
    assert_eq!(cash(&settled), havana(Government, Kind::Police));
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    let left: Vec<&str> = settled.choices.iter().map(Choice::action).collect();
    assert_eq!(left, ["advance-card"]);
    reopens(&session, &path);
}

/// Each faction is asked at most once. Government transfers its Cash to Directorio, so
/// Directorio is asked; Directorio transfers it back, and the card settles.
#[test]
fn a_new_owner_is_asked_in_turn_and_nobody_twice() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_with_cash(&path, &THREE_PASSES, POLICE);
    act(&mut session, "paid-rally:finish");
    assert_eq!(session.game().observe().cash_ask, Some(Government));
    act(&mut session, &give(POLICE, DIRECTORIO));
    let next = session.game().observe();
    assert_eq!((next.owner, next.cash_ask), (Directorio, Some(Directorio)));
    assert_eq!(next.eligibility.syndicate_box, None);
    assert_eq!(cash(&next), havana(Directorio, Kind::Guerrilla));
    assert!(next.choices.iter().all(|c| c.owner == Directorio));
    reopens(&session, &path);
    act(&mut session, &give(DIRECTORIO, POLICE));
    let settled = session.game().observe();
    assert_eq!(settled.cash_ask, None);
    assert_eq!(cash(&settled), havana(Government, Kind::Police));
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(settled.choices.len(), 1);
    assert_eq!(settled.choices[0].action(), "advance-card");
}

/// Everything a transfer must leave as it was: who decides what, and every choice that is
/// not a Cash transfer.
fn pending(view: &Observation) -> impl PartialEq + std::fmt::Debug + use<> {
    (
        (view.owner, view.executing, view.operation.clone()),
        (view.transfer.clone(), view.removal.clone(), view.resources),
        (view.special_activity.clone(), view.construct_paid.clone()),
        view.choices
            .iter()
            .filter(|c| !c.action().starts_with("cash-transfer"))
            .map(|c| (c.owner, c.action().to_owned(), c.supported))
            .collect::<Vec<_>>(),
    )
}

/// A transfer made beside each decision Syndicate's action can wait at leaves that
/// decision pending, with the same owner, the same choices and, for a Resource request,
/// the same giver, recipient and amount. Each position reopens. Government owns the Cash
/// first; each transfer moves it to the other of Government and Directorio.
#[test]
fn a_transfer_leaves_every_pending_decision_as_it_was() {
    let request = |giver, amount| Transfer::Authorizing {
        giver,
        recipient: Syndicate,
        amount,
        waited: false,
    };
    for (open, second) in [
        (
            construct_with_cash as fn(&Path, &[&str], &str) -> Session,
            "construct:santiago:place",
        ),
        (rally_with_cash, "paid-rally:la-habana:place:1"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        let mut session = open(&path, &THREE_PASSES, POLICE);
        let mut owner = Government;
        for (steps, decider, transfer) in [
            // The Operation's own menu, before and after another paid space.
            (&[][..], Syndicate, None),
            (&[second][..], Syndicate, None),
            // The open Resource transfer; a request awaiting Government, then one awaiting
            // Directorio, each while Directorio owns the Cash; the menu once each is
            // answered.
            (
                &["transfer"][..],
                Syndicate,
                Some(Transfer::Selecting { faction: Syndicate }),
            ),
            (&["ask:0:1"][..], Government, Some(request(Government, 1))),
            (&["authorize:1"][..], Syndicate, None),
            (
                &["transfer", "ask:2:2"][..],
                Directorio,
                Some(request(Directorio, 2)),
            ),
            (&["decline"][..], Syndicate, None),
            // Own-piece management.
            (&["remove"][..], Syndicate, None),
            (&["done-removal"][..], Syndicate, None),
        ] {
            for step in steps {
                act(&mut session, step);
            }
            let before = session.game().observe();
            assert_eq!(before.owner, decider, "{steps:?}");
            assert_eq!(before.transfer, transfer, "{steps:?}");
            assert_eq!(before.removal.is_some(), steps == ["remove"], "{steps:?}");
            let (from, to) = if owner == Government {
                (POLICE, DIRECTORIO)
            } else {
                (DIRECTORIO, POLICE)
            };
            assert_eq!(transfers(&before).get(&give(from, to)), Some(&owner));
            act(&mut session, &give(from, to));
            owner = if owner == Government {
                Directorio
            } else {
                Government
            };
            let after = session.game().observe();
            assert_eq!(pending(&after), pending(&before), "{steps:?}");
            assert_eq!(cash(&after)[0].1, owner, "{steps:?}");
            reopens(&session, &path);
        }
    }
}

/// Profit may come before the Operation's first paid space (R 4.1). A transfer made then
/// leaves the payment owed: Finish stays refused, and paying for Havana goes on from the
/// moved Cash. Syndicate has 15 Resources; Construct costs 5 and Rally 1.
#[test]
fn a_transfer_before_the_first_payment_leaves_the_payment_owed() {
    for (operation, pay, finish, left) in [
        (
            "syndicate:construct",
            "construct:havana:place",
            "end-construct",
            10,
        ),
        (
            "syndicate:rally",
            "paid-rally:havana:place:1",
            "paid-rally:finish",
            14,
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        let mut session = played(
            &path,
            &THREE_PASSES,
            &[
                operation,
                "profit",
                "profit:place:havana:government:police",
                "profit:commit",
            ],
        );
        let before = session.game().observe();
        act(&mut session, &give(POLICE, DIRECTORIO));
        let after = session.game().observe();
        assert_eq!(pending(&after), pending(&before), "{operation}");
        assert_eq!(cash(&after), havana(Directorio, Kind::Guerrilla));
        assert_eq!(after.resources, [9, 1, 6, 15], "{operation}");
        assert!(!offered(&after, finish).supported, "{operation}");
        reopens(&session, &path);
        act(&mut session, pay);
        let paid = session.game().observe();
        assert_eq!(paid.resources, [9, 1, 6, left], "{operation}");
        assert_eq!(cash(&paid), havana(Directorio, Kind::Guerrilla));
        assert!(offered(&paid, finish).supported, "{operation}");
    }
}

/// A transfer is its owner's alone. With Syndicate deciding, each other faction's
/// submission of Government's transfer, Syndicate's included, and Government's own at a
/// stale revision are refused with the match, its save and its previous record unchanged.
/// So is a piece that is not there, one that cannot hold Cash, one in another space, and
/// one that would change nothing. The same holds once Finish asks Government, for keeping
/// the Cash too, and once the card has settled a transfer that Finish would have taken is
/// refused.
#[test]
fn only_the_owner_transfers_its_cash_and_only_to_a_piece_that_may_receive_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = construct_with_cash(&path, &THREE_PASSES, POLICE);
    for step in [None, Some("end-construct")] {
        if let Some(step) = step {
            act(&mut session, step);
        }
        let revision = session.game().observe().revision;
        let transfer = give(POLICE, TROOPS);
        for other in [M26, Directorio, Syndicate] {
            assert_eq!(
                refused_action(&mut session, &path, other, revision, &transfer),
                "Only the current decision owner may submit."
            );
        }
        refused(
            &mut session,
            &path,
            Government,
            revision - 1,
            &format!("{}:{transfer}", revision - 1),
        );
        assert_eq!(
            refused_action(
                &mut session,
                &path,
                Government,
                revision,
                &give(POLICE, POLICE)
            ),
            "The receiving piece is like the one that holds the Cash, so the transfer would change nothing (R 4.5.2)."
        );
        for absent in [
            give(POLICE, SYNDICATE),
            give(POLICE, "syndicate:open-casino"),
            give(POLICE, "directorio:active"),
            give(TROOPS, POLICE),
            "cash-transfer:havana:government:police:2:to:government:troops".into(),
            "cash-transfer:camaguey-city:government:police:1:to:government:troops".into(),
        ] {
            assert_eq!(
                refused_action(&mut session, &path, Government, revision, &absent),
                "That Cash, or another Guerrilla or cube as named to receive it, is not there (R 4.5.2).",
                "{absent}"
            );
        }
        refused_action(
            &mut session,
            &path,
            Government,
            revision,
            "cash-transfer:havana:government:police:1:to:la-habana:government:troops",
        );
    }
    // Keeping the Cash is the asked owner's too, at the present revision.
    let revision = session.game().observe().revision;
    for other in [M26, Directorio, Syndicate] {
        assert_eq!(
            refused_action(&mut session, &path, other, revision, "keep-cash"),
            "Only the current decision owner may submit."
        );
    }
    let stale = format!("{}:keep-cash", revision - 1);
    refused(&mut session, &path, Government, revision - 1, &stale);
    // Syndicate's Guerrilla is the only one of its group in Havana: no other is there.
    let lone = dir.path().join("lone.json");
    let mut alone = rally_with_cash(&lone, &THREE_PASSES, SYNDICATE);
    let revision = alone.game().observe().revision;
    let to_itself = give(SYNDICATE, SYNDICATE);
    assert_eq!(
        refused_action(&mut alone, &lone, Syndicate, revision, &to_itself),
        "That Cash, or another Guerrilla or cube as named to receive it, is not there (R 4.5.2)."
    );
    // Once the card has settled, the Cash and the Troops are still there.
    act(&mut session, "keep-cash");
    let revision = session.game().observe().revision;
    assert_eq!(
        refused_action(
            &mut session,
            &path,
            Government,
            revision,
            &give(POLICE, TROOPS)
        ),
        "This build plays Cash transfers on card 17 only, until the card settles (local policy; R 4.5.2)."
    );
}

/// Every route's last owner, after the route's own transfers, stays the owner through the
/// settlement, the turn and card 18's opening. The recorded action and every faction's
/// Eligibility are those of the same Operation whose Cash nobody transferred. After three
/// Passes the Passers are Eligible, and after an Event so are Directorio and Government.
#[test]
fn the_last_owner_keeps_the_cash_and_the_settlement_is_the_same() {
    type Route<'a> = (&'a [&'a str], &'a [&'a str], Faction, Kind);
    let to = |from: &str, to: &str| -> &'static str { give(from, to).leak() };
    let routes: [Route; 6] = [
        // Government transfers its Cash to Directorio before Finish, which then asks
        // Directorio.
        (
            &[to(POLICE, DIRECTORIO)],
            &["keep-cash"],
            Directorio,
            Kind::Guerrilla,
        ),
        (&[], &["keep-cash"], Government, Kind::Police),
        (&[], &[to(POLICE, TROOPS)], Government, Kind::Troops),
        (
            &[],
            &[to(POLICE, DIRECTORIO), "keep-cash"],
            Directorio,
            Kind::Guerrilla,
        ),
        // Directorio transfers it back, and Government is not asked again.
        (
            &[],
            &[to(POLICE, DIRECTORIO), to(DIRECTORIO, POLICE)],
            Government,
            Kind::Police,
        ),
        // Several transfers before Finish.
        (
            &[
                to(POLICE, TROOPS),
                to(TROOPS, DIRECTORIO),
                to(DIRECTORIO, TROOPS),
            ],
            &["keep-cash"],
            Government,
            Kind::Troops,
        ),
    ];
    type Open = fn(&Path, &[&str], &str) -> Session;
    let operations: [(&str, Open, &str); 2] = [
        ("Construct", construct_with_cash, "end-construct"),
        ("Rally", rally_with_cash, "paid-rally:finish"),
    ];
    let roles = [
        (
            "three Passes",
            &THREE_PASSES[..],
            &[M26, Directorio, Government][..],
        ),
        ("shaded", &AFTER_SHADED[..], &[Directorio, Government][..]),
        (
            "unshaded",
            &AFTER_UNSHADED[..],
            &[Directorio, Government][..],
        ),
    ];
    let cases: Vec<_> = roles
        .iter()
        .flat_map(|role| operations.iter().map(move |operation| (role, operation)))
        .flat_map(|(role, operation)| routes.iter().map(move |route| (role, operation, route)))
        .collect();
    let settled_so = super::explore::parallel(&cases, |_, case| {
        let ((role, opening, eligible), (operation, open, finish), route) = case;
        let (before, asked, owner, kind) = route;
        let at = format!("{operation} after {role}: {before:?}, {asked:?}");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        let mut session = open(&path, opening, POLICE);
        // The answer that settles the card says what Finish says when nobody is asked:
        // why the 2nd Eligible's Operation takes its box, and that the card ends.
        let steps: Vec<_> = before.iter().chain([finish]).chain(*asked).collect();
        let (last, earlier) = steps.split_last().unwrap();
        let said = |session: &Session, action: &str| {
            let view = session.observe();
            let choice = offered(&view, action);
            let notes = &choice.preview.as_ref().unwrap().notes;
            let ends = notes.iter().any(|note| note.text == CARD_ENDS);
            (choice.rule_notes.clone(), ends)
        };
        for action in earlier {
            assert_eq!(said(&session, action), (vec![], false), "{at}: {action}");
            act(&mut session, action);
        }
        let box_note = match (*role, *operation) {
            ("three Passes", _) => vec![],
            (_, "Construct") => vec![CONSTRUCT_BOX.to_owned()],
            _ => vec![RALLY_BOX.to_owned()],
        };
        assert_eq!(said(&session, last), (box_note, true), "{at}: {last}");
        act(&mut session, last);
        let settled = session.game().observe();
        assert_eq!(cash(&settled), havana(*owner, *kind), "{at}");
        assert_eq!(settled.cash_ask, None, "{at}");
        assert_eq!(
            settled.eligibility.syndicate_box,
            Some(SequenceBox::OperationWithSpecialActivity),
            "{at}"
        );
        let card_18 = advance_to_pact(&mut session, &path, eligible);
        assert_eq!(cash(&card_18), havana(*owner, *kind), "{at}");
        assert_eq!(card_18.cash_ask, None, "{at}");
        assert!(card_18.choices.is_empty(), "{at}");
        (at, settled.eligibility, settled.resources)
    });
    assert_eq!(settled_so.len(), 36);
    // The six routes of one role and Operation settle alike.
    for same in settled_so.chunks(routes.len()) {
        for (at, eligibility, resources) in same {
            assert_eq!((eligibility, resources), (&same[0].1, &same[0].2), "{at}");
        }
    }
}

/// The two worked positions that change Syndicate's part. Profit before Rally gives
/// Government the Cash, Rally then places Syndicate's Guerrilla (15 → 14), and Government
/// gives it the Cash at Finish: Syndicate owns it and is not asked. The other way round,
/// Syndicate gives its own Cash to Troops before Finish, which then asks Government.
#[test]
fn cash_that_reaches_syndicate_asks_nobody_and_cash_that_leaves_it_asks_the_new_owner() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = played(
        &path,
        &THREE_PASSES,
        &[
            "syndicate:rally",
            "profit",
            "profit:place:havana:government:police",
            "profit:commit",
        ],
    );
    // Before Rally places it, Syndicate has no piece there to receive the Cash.
    assert!(!transfers(&session.game().observe()).contains_key(&give(POLICE, SYNDICATE)));
    act(&mut session, "paid-rally:havana:place:1");
    assert_eq!(session.game().observe().resources[Syndicate.index()], 14);
    act(&mut session, "paid-rally:finish");
    assert_eq!(session.game().observe().cash_ask, Some(Government));
    act(&mut session, &give(POLICE, SYNDICATE));
    let settled = session.game().observe();
    assert_eq!(cash(&settled), havana(Syndicate, Kind::Guerrilla));
    assert_eq!(settled.choices[0].action(), "advance-card");

    let path = dir.path().join("second.json");
    let mut session = rally_with_cash(&path, &THREE_PASSES, SYNDICATE);
    act(&mut session, &give(SYNDICATE, TROOPS));
    let given = session.game().observe();
    assert_eq!(cash(&given), havana(Government, Kind::Troops));
    assert!(transfers(&given).values().all(|owner| *owner == Government));
    act(&mut session, "paid-rally:finish");
    assert_eq!(session.game().observe().cash_ask, Some(Government));
}

/// Syndicate removes its Guerrilla that holds the Cash: the holder-removal choice of
/// R 4.5.2 gives the Cash to any other Guerrilla or cube there, or to Available, and the
/// next decision's transfers are the new owner's.
#[test]
fn removing_the_holder_still_chooses_where_its_cash_goes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_with_cash(&path, &THREE_PASSES, SYNDICATE);
    act(&mut session, "remove");
    let view = session.game().observe();
    let lead = "remove:havana:underground:1:holder:1:cash:";
    let mut destinations: Vec<&str> = view
        .choices
        .iter()
        .filter(|c| c.supported)
        .filter_map(|c| c.action().strip_prefix(lead))
        .collect();
    destinations.sort_unstable();
    assert_eq!(destinations, ["available", DIRECTORIO, POLICE, TROOPS]);
    // Its transfers stay offered beside the removal.
    assert_eq!(transfers(&view).len(), 3);
    act(&mut session, &format!("{lead}{DIRECTORIO}"));
    let removed = session.game().observe();
    assert_eq!(cash(&removed), havana(Directorio, Kind::Guerrilla));
    assert_eq!(
        transfers(&removed),
        [TROOPS, POLICE]
            .map(|to| (give(DIRECTORIO, to), Directorio))
            .into()
    );
}

/// What each commit says it does before it is made, and what Finish says it opens. A
/// transfer names the space, both pieces and the owner afterwards. Answering the last
/// question also records Syndicate's Operation and settles the card.
#[test]
fn each_commit_states_the_pieces_the_owner_and_the_question() {
    let mut table = Table::after(&THREE_PASSES);
    table.play(&[
        "syndicate:construct",
        "construct:havana:place",
        "profit",
        "profit:place:havana:government:police",
        "profit:commit",
    ]);
    let view = table.view();
    let to_troops = "Havana: 1 Cash goes from Government's Police to Government's Troops, Government still owns it";
    let to_directorio = "Havana: 1 Cash goes from Government's Police to Directorio's Guerrilla (Underground), Directorio owns it";
    assert_eq!(on_commit(&view, &give(POLICE, TROOPS)), [to_troops]);
    assert_eq!(on_commit(&view, &give(POLICE, DIRECTORIO)), [to_directorio]);
    let offer = offered(&view, &give(POLICE, DIRECTORIO)).clone();
    assert_eq!(
        offer.label,
        "Transfer Government's Cash in Havana to Directorio Guerrilla · Underground"
    );
    assert_eq!(
        offer.explanation,
        format!(
            "{to_directorio} (R 1.5.1, 4.5.2). It costs nothing, moves no piece and leaves the open decision as it is."
        )
    );
    let asks = "Government transfers its Cash or keeps it before card 17 settles";
    assert_eq!(on_commit(&view, "end-construct"), [asks]);
    assert!(
        offered(&view, "end-construct").explanation.ends_with(
            " Before the card settles, Government transfers its Cash or keeps it (local policy; R 4.5.2)."
        )
    );

    table.play(&["end-construct"]);
    let asked = table.view();
    assert_eq!(asked.operation, asks);
    // A new owner is asked next, so this transfer settles nothing yet.
    assert_eq!(
        on_commit(&asked, &give(POLICE, DIRECTORIO)),
        [
            to_directorio,
            "Directorio transfers its Cash or keeps it before card 17 settles",
        ]
    );
    // It answers the question, whether or not another one follows.
    assert_eq!(
        offered(&asked, &give(POLICE, DIRECTORIO)).explanation,
        format!(
            "{to_directorio} (R 1.5.1, 4.5.2). It costs nothing, moves no piece and answers the question that Syndicate's Finish asks (local policy)."
        )
    );
    let settles = [
        "Records Operation + Special Activity (R 2.3.4)",
        "Government · Eligible for card 18 · Passed",
    ];
    for (action, first) in [
        (give(POLICE, TROOPS), to_troops),
        ("keep-cash".into(), "Government keeps its Cash"),
    ] {
        let items = on_commit(&asked, &action);
        assert_eq!(items[..3], [first, settles[0], settles[1]], "{action}");
    }
    table.reopens();
}

/// Every edition of Syndicate's action that the human playing `human` gets while `actions`
/// follow three Passes, in order.
fn syndicate_editions(human: Faction, actions: &[&str]) -> Vec<Report> {
    let plays = Faction::ALL.map(|faction| faction == human);
    let mut table = Table::after(&[]);
    let mut editions = Editions::from(&table.view());
    for action in THREE_PASSES.iter().chain(actions) {
        let owner = offered(&table.view(), action).owner;
        table.play(&[action]);
        editions.decided(
            &table.view(),
            owner,
            |revision| table.session.reports_since(revision),
            plays,
        );
    }
    while editions.due() {
        editions.open_next();
        editions.put_away();
    }
    let mut reports: Vec<Report> = editions
        .latest_first()
        .map(|edition| edition.report.clone())
        .filter(|report| report.faction == Syndicate)
        .collect();
    reports.reverse();
    reports
}

/// Syndicate's Construct and Profit, Government's transfer during it and, once Finish asks
/// Government, its gift to Directorio, which then keeps the Cash. The human playing 26July
/// reads one edition with Profit's own entry and each transfer in order. The human playing
/// Government is not interrupted by their own transfer, gets the edition so far with the
/// question, as a giver asked for Resources does, and the rest once the card settles.
#[test]
fn editions_report_each_transfer_and_tell_the_asked_human_first() {
    let (first, second) = (give(POLICE, TROOPS), give(TROOPS, DIRECTORIO));
    let actions = [
        "syndicate:construct",
        "construct:havana:place",
        "profit",
        "profit:place:havana:government:police",
        "profit:commit",
        &first,
        "end-construct",
        &second,
        "keep-cash",
    ];
    let transfers = [
        "Havana: 1 Cash goes from Government's Police to Government's Troops, Government still owns it.",
        "Havana: 1 Cash goes from Government's Troops to Directorio's Guerrilla (Underground), Directorio owns it.",
    ];
    let titles = |report: &Report| -> Vec<String> {
        report.articles.iter().map(|a| a.title.clone()).collect()
    };
    let profit = "Havana: 1 Cash under Government's Police, Government owns it.";

    let [whole] = &syndicate_editions(M26, &actions)[..] else {
        panic!("one edition of Syndicate's whole action");
    };
    assert!(whole.complete);
    assert_eq!(
        titles(whole),
        [
            "Construct in Havana",
            "Profit",
            "Cash transfer",
            "Cash transfer"
        ]
    );
    assert_eq!(whole.articles[1].lines[0], profit);
    assert_eq!(whole.articles[2].lines, [transfers[0]]);
    assert_eq!(whole.articles[3].lines, [transfers[1]]);

    let [so_far, rest] = &syndicate_editions(Government, &actions)[..] else {
        panic!("an edition at the question and one at the settlement");
    };
    assert!(!so_far.complete && rest.complete && rest.continues);
    assert_eq!(
        so_far.summary.as_deref(),
        Some("Syndicate has finished. Government transfers its Cash or keeps it.")
    );
    assert_eq!(
        titles(so_far),
        ["Construct in Havana", "Profit", "Cash transfer"]
    );
    assert_eq!(so_far.articles[2].lines, [transfers[0]]);
    assert_eq!(titles(rest), ["Cash transfer"]);
    assert_eq!(rest.articles[0].lines, [transfers[1]]);
}

/// A format-48 save, from before Cash transfers, is refused by name.
#[test]
fn a_format_48_save_is_refused_and_both_files_stay() {
    Table::after(&THREE_PASSES).refuses_as_format("48");
}

/// Profit's record, which the panel lists under DONE and the seats read, says who owns the
/// Cash only while the piece Profit chose still holds it.
#[test]
fn profit_s_record_follows_the_cash_once_it_is_transferred() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = construct_with_cash(&path, &THREE_PASSES, POLICE);
    let holds = "Havana: 1 Cash under Government's Police, Government owns it";
    let held = "Havana: placed 1 Cash under Government's Police, since moved";
    for (transfer, record) in [
        (None, holds),
        (Some(give(POLICE, DIRECTORIO)), held),
        (Some(give(DIRECTORIO, TROOPS)), held),
        (Some(give(TROOPS, POLICE)), holds),
    ] {
        if let Some(transfer) = transfer {
            act(&mut session, &transfer);
        }
        let profit = session.game().observe().profit.unwrap();
        assert_eq!(profit.record, [record]);
        let done: Vec<&str> = profit.done.iter().map(|item| item.text.as_str()).collect();
        assert_eq!(done, [format!("Profit · {record}")]);
    }
}

/// Every explored card-17 position with Cash, checked against the groups in its space: the
/// supported transfers are exactly the holder's to each other group of cubes or
/// Guerrillas there, whichever faction decides; the faction asked at Finish has only its
/// own and may keep the Cash; and the settled card has none. The transfers are Havana's,
/// 26July owns no Cash and no space holds two, on which the ticket's scope rests (#560).
#[test]
fn every_explored_position_offers_exactly_the_owner_s_transfers() {
    let group = |faction: Faction, kind: Kind, state: State| -> Option<String> {
        let group = match (kind, state) {
            (Kind::Troops, _) => "troops",
            (Kind::Police, _) => "police",
            (Kind::Guerrilla, State::Underground) => "underground",
            (Kind::Guerrilla, State::Active) => "active",
            _ => return None,
        };
        Some(format!("{}:{group}", faction.slug()))
    };
    let checked = [
        AtomicUsize::new(0),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
    ];
    for explored in super::explore::all_explored() {
        let on_card = |node: &&super::explore::Node| node.current_card == 17;
        let nodes: Vec<&super::explore::Node> = explored.nodes.iter().filter(on_card).collect();
        super::explore::parallel(&nodes, |_, node| {
            let view = node.game.observe();
            let start = explored.start;
            let settled = node.supported.iter().any(|(_, a)| a == "advance-card");
            let mut expected = BTreeSet::new();
            for space in &view.spaces {
                assert!(space.cash.len() <= 1, "{start}: {}", space.id);
                for held in &space.cash {
                    assert_ne!(held.faction, M26, "{start}");
                    assert_eq!(space.id, "havana", "{start}");
                    assert_eq!(held.cash, 1, "{start}");
                    let from = group(held.faction, held.kind, held.state).unwrap();
                    let others = space
                        .pieces
                        .iter()
                        .filter_map(|p| group(p.faction, p.kind, p.state))
                        .filter(|to| *to != from);
                    for to in others.filter(|_| !settled) {
                        expected.insert((held.faction.slug(), give(&from, &to)));
                    }
                }
            }
            let offered: BTreeSet<_> = node
                .supported
                .iter()
                .filter(|(_, action)| action.starts_with("cash-transfer"))
                .map(|(owner, action)| (owner.slug(), action.clone()))
                .collect();
            assert_eq!(offered, expected, "{start}: {:?}", view.operation);
            checked[0].fetch_add(usize::from(!offered.is_empty()), Ordering::Relaxed);
            if settled {
                let cash = view.spaces.iter().any(|s| !s.cash.is_empty());
                checked[2].fetch_add(usize::from(cash), Ordering::Relaxed);
            }
            if let Some(asked) = view.cash_ask {
                checked[1].fetch_add(1, Ordering::Relaxed);
                assert_ne!(asked, Syndicate, "{start}");
                assert!(node.supported.iter().all(|(owner, _)| *owner == asked));
                assert_eq!(node.supported.len(), expected.len() + 1, "{start}");
                assert!(node.supported.contains(&(asked, "keep-cash".to_owned())));
            }
        });
    }
    let [transfers, asks, settled] = checked.map(AtomicUsize::into_inner);
    eprintln!("{transfers} positions offer a transfer, {asks} ask, {settled} settled with Cash");
    assert!(transfers > 0 && asks > 0 && settled > 0);
}
