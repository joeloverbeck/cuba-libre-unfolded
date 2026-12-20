//! #556: Syndicate's Rally and its Profit on *Alberto Bayo* (card 17) in every role
//! card 17's Sequence of Play gives it (R 2.3.4–2.3.7, 3.3.1, 4.1, 4.5.1–4.5.2).
//!
//! Independent expectations from the March 2019 Living Rules and the prepared opening:
//! - Syndicate acts last on card 17, holds 15 Resources and 6 Available Guerrillas, has
//!   none on the map, and has one open Casino each in Havana, Pinar del Río and La
//!   Habana. All 4 Cash markers are Available.
//! - Rally costs 1 Resource per City or Province and places 1 Guerrilla Underground. The
//!   Support limits name 26July and Directorio only (R 3.3.1), so Havana and Pinar del
//!   Río, at Active Support, are open to Syndicate.
//! - Profit may come before, during or after Rally (R 4.1) and places 1 Cash under a
//!   Guerrilla or cube in each of 1 or 2 spaces with an open Casino (R 4.5.1). The
//!   holder's faction owns it (R 4.5.2).
//! - The 2018 playbook (PDF p. 6) plays this route: "Syndicate Rallies to place a
//!   Guerrilla each in Havana, La Habana, and Pinar del Río (slide its Resources to 11),
//!   then Profits to add Cash markers to Guerrillas in Pinar and Havana."
use super::session::act;
use cuba_libre_unfolded::{
    Choice, Faction, Kind, Observation, SequenceBox, State, Terrain, save::Session,
};
use std::path::Path;
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, Syndicate};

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

fn played(path: &Path, actions: &[&str]) -> Session {
    let mut session = Session::create_seeded(path, 5).unwrap();
    for action in actions {
        act(&mut session, action);
    }
    session
}

fn syndicate_guerrillas(view: &Observation, space: &str) -> (u8, u8) {
    let count = |state| {
        view.spaces
            .iter()
            .find(|s| s.id == space)
            .unwrap()
            .pieces
            .iter()
            .filter(|p| p.faction == Syndicate && p.kind == Kind::Guerrilla && p.state == state)
            .map(|p| p.count)
            .sum()
    };
    (count(State::Underground), count(State::Active))
}

/// Every Cash marker on the map as its space, owner and count.
fn cash(view: &Observation) -> Vec<(&str, Faction, u8)> {
    view.spaces
        .iter()
        .flat_map(|s| s.cash.iter().map(|h| (s.id.as_str(), h.faction, h.cash)))
        .collect()
}

/// The playbook's route: after three Passes, Rally in the three Casino spaces, then
/// Profit under Syndicate's new Guerrillas in two of them.
#[test]
fn rally_in_the_casino_spaces_then_profit_under_the_new_guerrillas_settles_the_card() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = played(&path, &["pass", "directorio:pass", "government:pass"]);
    let menu = session.game().observe();
    assert_eq!(menu.owner, Syndicate);
    assert_eq!(menu.resources[3], 15);
    let rally = offered(&menu, "syndicate:rally");
    assert!(rally.supported);
    assert_eq!(rally.label, "Rally · Operation");

    act(&mut session, "syndicate:rally");
    let open = session.game().observe();
    assert_eq!(open.executing, Some(Syndicate));
    assert_eq!(open.operation, "Syndicate executes Rally");
    for space in ["havana", "la-habana", "pinar-del-rio"] {
        act(&mut session, &format!("paid-rally:{space}:place:1"));
        assert_eq!(
            syndicate_guerrillas(&session.game().observe(), space),
            (1, 0),
            "{space}"
        );
    }
    assert_eq!(session.game().observe().resources[3], 12);

    act(&mut session, "profit");
    act(
        &mut session,
        "profit:place:pinar-del-rio:syndicate:underground",
    );
    act(&mut session, "profit:place:la-habana:syndicate:underground");
    act(&mut session, "profit:commit");
    let placed = session.game().observe();
    assert_eq!(placed.cash_available, 2);
    assert_eq!(placed.resources[3], 12);
    let held = vec![("pinar-del-rio", Syndicate, 1), ("la-habana", Syndicate, 1)];
    assert_eq!(cash(&placed), held);

    let finish = offered(&placed, "paid-rally:finish");
    assert!(finish.supported);
    assert_eq!(
        finish.preview.as_ref().and_then(|p| p.records),
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    act(&mut session, "paid-rally:finish");
    let settled = session.game().observe();
    assert_eq!(
        settled
            .choices
            .iter()
            .map(Choice::action)
            .collect::<Vec<_>>(),
        ["advance-card"]
    );
    act(&mut session, "advance-card");
    let pact = session.game().observe();
    assert_eq!(pact.current_card, 18);
    assert_eq!(cash(&pact), held);
    assert_eq!(Session::open(&path, None).unwrap().game().observe(), pact);
}

/// Submits `action` as `owner` at `revision` and checks it is refused with the match,
/// its save and the save's previous record unchanged. Returns the refusal.
fn refused(
    session: &mut Session,
    path: &Path,
    owner: Faction,
    revision: u64,
    action: &str,
) -> String {
    let before = session.game().observe();
    let bytes = std::fs::read(path).unwrap();
    let previous = std::fs::read(previous_path(path)).ok();
    let refusal = session
        .submit(owner, revision, &format!("{revision}:{action}"))
        .expect_err(action);
    assert_eq!(session.game().observe(), before, "{action}");
    assert_eq!(std::fs::read(path).unwrap(), bytes, "{action}");
    assert_eq!(
        std::fs::read(previous_path(path)).ok(),
        previous,
        "{action}"
    );
    refusal.to_string()
}

/// [`refused`] for Syndicate at the current revision.
fn refuse(session: &mut Session, path: &Path, action: &str) -> String {
    let revision = session.game().observe().revision;
    refused(session, path, Syndicate, revision, action)
}

/// The match reopened from its save equals the one that wrote it.
fn reopens(session: &Session, path: &Path) {
    assert_eq!(
        Session::open(path, None).unwrap().game().observe(),
        session.game().observe()
    );
}

fn supported(view: &Observation, action: &str) -> bool {
    view.choices
        .iter()
        .any(|c| c.action() == action && c.supported)
}

/// The spaces of the supported choices that start with `prefix`, sorted.
fn spaces(view: &Observation, prefix: &str) -> Vec<String> {
    let mut spaces: Vec<String> = view
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with(prefix))
        .filter_map(|c| c.space().map(str::to_owned))
        .collect();
    spaces.sort();
    spaces.dedup();
    spaces
}

fn reason<'a>(view: &'a Observation, space: &str) -> &'a str {
    &view
        .space_reasons
        .iter()
        .find(|r| r.space == space)
        .unwrap()
        .reason
}

fn casinos(view: &Observation, space: &str) -> (u8, u8) {
    let count = |state| {
        view.spaces
            .iter()
            .find(|s| s.id == space)
            .unwrap()
            .pieces
            .iter()
            .filter(|p| p.faction == Syndicate && p.kind == Kind::Casino && p.state == state)
            .map(|p| p.count)
            .sum()
    };
    (count(State::Open), count(State::Closed))
}

/// What card 18 reads: each faction's Eligibility, in the order the card prints.
fn eligible_next(view: &Observation) -> Vec<(Faction, bool)> {
    let mut next: Vec<_> = view
        .eligibility
        .next_card
        .expect("card 17 settled")
        .iter()
        .map(|r| (r.faction, r.eligible))
        .collect();
    next.sort_by_key(|(f, _)| f.index());
    next
}

const THREE_PASSES: [&str; 3] = ["pass", "directorio:pass", "government:pass"];
/// 26July's Terror without Kidnap, funded by Syndicate (15 to 14), then two Passes.
const AFTER_TERROR: [&str; 8] = [
    "terror",
    "transfer",
    "ask:3:1",
    "authorize:1",
    "terror:santiago",
    "end-terror",
    "directorio:pass",
    "government:pass",
];
const AFTER_KIDNAP: [&str; 7] = [
    "terror",
    "kidnap",
    "kidnap:roll",
    "terror:santiago",
    "end-terror",
    "directorio:pass",
    "government:pass",
];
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

fn rally_after(path: &Path, route: &[&str], open: &str) -> Session {
    let mut session = played(path, route);
    act(&mut session, open);
    session
}

/// R 3.3.1 lets Rally select Cities and Provinces, and limits 26July and Directorio
/// alone by Support: Syndicate may select every one of them, whatever its level. All ten
/// are offered here and Havana is paid, at Active Support; the six-Guerrilla test below
/// pays in Neutral spaces and in the four Opposition spaces. Economic centers, a space already used (R 3.1), a
/// stale revision and another faction's submission are refused with nothing changed.
#[test]
fn every_city_and_province_takes_one_syndicate_guerrilla_and_economic_centers_none() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    let open = session.game().observe();
    let mut expected: Vec<String> = open
        .spaces
        .iter()
        .filter(|s| s.terrain != Terrain::EconomicCenter)
        .map(|s| s.id.clone())
        .collect();
    expected.sort();
    assert_eq!(expected.len(), 10);
    assert_eq!(spaces(&open, "paid-rally:"), expected);
    let levels: std::collections::BTreeSet<i8> = open
        .spaces
        .iter()
        .filter(|s| s.terrain != Terrain::EconomicCenter)
        .map(|s| s.support)
        .collect();
    assert!(
        levels.contains(&2) && levels.contains(&1) && levels.contains(&0),
        "{levels:?}"
    );
    for choice in open
        .choices
        .iter()
        .filter(|c| c.action().starts_with("paid-rally:") && c.space().is_some())
    {
        let space = choice.space().unwrap();
        let place = format!("paid-rally:{space}:place:1");
        // A flip that turns nothing is paid where an open Casino stands.
        let flip = format!("paid-rally:{space}:flip:0");
        assert!(
            choice.action() == place || (choice.action() == flip && casinos(&open, space).0 > 0),
            "{}",
            choice.action()
        );
    }
    for space in &open.spaces {
        if space.terrain == Terrain::EconomicCenter {
            let action = format!("paid-rally:{}:place:1", space.id);
            refuse(&mut session, &path, &action);
            assert!(!reason(&open, &space.id).is_empty());
        }
    }
    let revision = open.revision;
    refused(
        &mut session,
        &path,
        Government,
        revision,
        "paid-rally:havana:place:1",
    );
    refused(
        &mut session,
        &path,
        Syndicate,
        revision - 1,
        "paid-rally:havana:place:1",
    );
    refuse(&mut session, &path, "paid-rally:havana:place:2");
    refuse(&mut session, &path, "paid-rally:havana:base:0");
    act(&mut session, "paid-rally:havana:place:1");
    let paid = session.game().observe();
    assert_eq!(reason(&paid, "havana"), "Rally paid here (R 3.1).");
    refuse(&mut session, &path, "paid-rally:havana:place:1");
    reopens(&session, &path);
}

/// Six Available Guerrillas pay for six spaces and no seventh placement. An open Casino
/// still offers its flip (R 3.3.1), which turns no Guerrilla and costs 1 (R 3.1).
#[test]
fn rally_places_its_six_guerrillas_then_offers_only_a_paid_flip_that_turns_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    for space in [
        "camaguey-city",
        "camaguey-province",
        "las-villas",
        "matanzas",
        "oriente",
        "sierra-maestra",
    ] {
        act(&mut session, &format!("paid-rally:{space}:place:1"));
    }
    let six = session.game().observe();
    assert_eq!(six.resources[3], 9);
    assert_eq!(
        spaces(&six, "paid-rally:"),
        ["havana", "la-habana", "pinar-del-rio"]
    );
    assert_eq!(
        reason(&six, "santiago"),
        "No Guerrillas in Available Forces."
    );
    refuse(&mut session, &path, "paid-rally:santiago:place:1");
    refuse(&mut session, &path, "paid-rally:havana:place:1");
    act(&mut session, "paid-rally:havana:flip:0");
    let flipped = session.game().observe();
    assert_eq!(flipped.resources[3], 8);
    assert_eq!(syndicate_guerrillas(&flipped, "havana"), (0, 0));
    // Returning a Guerrilla makes it Available again (R 1.4.1).
    act(&mut session, "remove");
    act(&mut session, "remove:matanzas:underground:1");
    act(&mut session, "done-removal");
    act(&mut session, "paid-rally:santiago:place:1");
    act(&mut session, "paid-rally:finish");
    let settled = session.game().observe();
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationOnly)
    );
    assert!(supported(&settled, "advance-card"));
    reopens(&session, &path);
}

/// Profit's Place Cash reads the map when it is used (R 4.1, 4.5.1): Havana alone has a
/// Guerrilla or cube beside an open Casino at first, and La Habana joins it once Rally
/// has placed a Guerrilla there.
#[test]
fn a_guerrilla_placed_by_rally_opens_la_habana_to_profit_only_afterwards() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    act(&mut session, "profit");
    let before = session.game().observe();
    assert_eq!(spaces(&before, "profit:place:"), ["havana"]);
    for action in [
        "profit:place:la-habana:syndicate:underground",
        "profit:commit",
        // Rally waits while Profit mode is open.
        "paid-rally:la-habana:place:1",
        "paid-rally:finish",
        "transfer",
        "remove",
    ] {
        refuse(&mut session, &path, action);
    }
    reopens(&session, &path);
    act(&mut session, "profit:leave");
    let left = session.game().observe();
    assert!(supported(&left, "profit") && supported(&left, "back-to-choice"));

    act(&mut session, "paid-rally:la-habana:place:1");
    act(&mut session, "profit");
    let after = session.game().observe();
    assert_eq!(spaces(&after, "profit:place:"), ["havana", "la-habana"]);
    act(&mut session, "profit:place:la-habana:syndicate:underground");
    reopens(&session, &path);
    act(&mut session, "profit:commit");
    let committed = session.game().observe();
    assert_eq!(cash(&committed), [("la-habana", Syndicate, 1)]);
    assert_eq!(committed.cash_available, 3);
    assert_eq!(committed.special_activity.as_deref(), Some("Profit"));
    // One Special Activity (R 4.1); Rally goes on.
    refuse(&mut session, &path, "profit");
    act(&mut session, "paid-rally:havana:place:1");
    act(&mut session, "paid-rally:finish");
    assert_eq!(
        session.game().observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
}

/// Profit before Rally places Cash under Government's Police in Havana, so Government
/// owns it (R 4.5.2), and then needs a paid space (R 4.1): Finish is refused, Back is
/// closed and a transfer keeps 1 Resource (local policy, #556). The debt survives a
/// reopen; the paid space clears it, and Government still owns the Cash on card 18.
#[test]
fn cash_placed_before_rally_belongs_to_government_and_leaves_a_space_owed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    act(&mut session, "profit");
    let police = session
        .game()
        .observe()
        .choices
        .iter()
        .find(|c| c.space() == Some("havana") && c.label == "Government Police")
        .unwrap()
        .action()
        .to_owned();
    act(&mut session, &police);
    act(&mut session, "profit:commit");
    let owed = session.game().observe();
    assert_eq!(cash(&owed), [("havana", Government, 1)]);
    assert!(
        refuse(&mut session, &path, "paid-rally:finish")
            .contains("Profit needs Rally in at least one space")
    );
    refuse(&mut session, &path, "back-to-choice");
    reopens(&session, &path);
    act(&mut session, "transfer");
    let transfer = session.game().observe();
    let terms = transfer
        .transfer_terms
        .iter()
        .find(|t| t.giver == Syndicate && t.recipient == Government)
        .unwrap();
    assert_eq!((terms.balance, terms.reserved, terms.limit), (15, 1, 14));
    assert!(
        refuse(&mut session, &path, "give:0:15")
            .contains("Profit is committed, so Rally must still pay for a space")
    );
    act(&mut session, "give:0:14");
    act(&mut session, "paid-rally:havana:place:1");
    let paid = session.game().observe();
    assert_eq!(paid.resources[3], 0);
    act(&mut session, "paid-rally:finish");
    act(&mut session, "advance-card");
    assert_eq!(cash(&session.game().observe()), [("havana", Government, 1)]);
}

/// Profit's other side, after a paid space: closing La Habana's and Pinar del Río's
/// Casinos gains 3 each (R 4.5.1), drops Syndicate's open Casinos from 3 to 1, and ends
/// the flips those Casinos allowed (R 1.4.4).
#[test]
fn closing_two_casinos_during_rally_gains_six_and_ends_their_flips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    act(&mut session, "paid-rally:havana:place:1");
    assert!(supported(
        &session.game().observe(),
        "paid-rally:la-habana:flip:0"
    ));
    act(&mut session, "profit");
    act(&mut session, "profit:side:close");
    // An empty Close commits nothing (local policy).
    refuse(&mut session, &path, "profit:commit");
    act(&mut session, "profit:close:la-habana:casino:1");
    act(&mut session, "profit:close:pinar-del-rio:casino:1");
    reopens(&session, &path);
    act(&mut session, "profit:commit");
    let closed = session.game().observe();
    assert_eq!(closed.resources[3], 20);
    assert_eq!(closed.cash_available, 4);
    for space in ["la-habana", "pinar-del-rio"] {
        assert_eq!(casinos(&closed, space), (0, 1), "{space}");
        assert!(
            closed
                .choices
                .iter()
                .all(|c| c.action() != format!("paid-rally:{space}:flip:0")),
            "{space}"
        );
        assert!(supported(&closed, &format!("paid-rally:{space}:place:1")));
    }
    act(&mut session, "paid-rally:finish");
    assert_eq!(
        session.game().observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
}

/// Before Rally's first payment, Profit commits only if a space stays payable after it
/// (local policy, #556). With 0 Resources, Place Cash is refused and a Close, which
/// gains 3, is accepted and pays for Rally; with 1, Place Cash is accepted.
#[test]
fn profit_before_rally_commits_only_while_one_resource_remains_for_a_space() {
    for (given, left) in [(15u8, 0u8), (14, 1)] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        let ask = format!("ask:3:{given}");
        let authorize = format!("authorize:{given}");
        let mut session = rally_after(
            &path,
            &[
                "event:shaded",
                "transfer",
                &ask,
                &authorize,
                "resolve-shaded",
                "directorio:pass",
                "government:pass",
            ],
            "syndicate:rally",
        );
        let open = session.game().observe();
        assert_eq!(open.resources[3], left);
        assert_eq!(spaces(&open, "paid-rally:").is_empty(), left == 0);
        act(&mut session, "profit");
        let mode = session.game().observe();
        assert_eq!(
            spaces(&mode, "profit:place:").is_empty(),
            left == 0,
            "{left}"
        );
        if left == 0 {
            act(&mut session, "profit:close:la-habana:casino:1");
        } else {
            act(&mut session, "profit:place:havana:directorio:underground");
        }
        act(&mut session, "profit:commit");
        let committed = session.game().observe();
        assert_eq!(committed.resources[3], if left == 0 { 3 } else { 1 });
        refuse(&mut session, &path, "paid-rally:finish");
        act(&mut session, "paid-rally:la-habana:place:1");
        act(&mut session, "paid-rally:finish");
        assert_eq!(
            session.game().observe().eligibility.syndicate_box,
            Some(SequenceBox::OperationWithSpecialActivity)
        );
    }
}

/// Without Profit, Syndicate's 1st Eligible Rally is Operation Only, and after either
/// Event text it takes the Operation + Special Activity box (local policy, #556). Every
/// faction's Eligibility for card 18 follows R 2.3.7, and the shaded text keeps 26July
/// Ineligible (R 5.1). No route opens Launder: no Cash is on the map (R 2.3.6).
#[test]
fn a_plain_rally_records_the_box_its_role_gives_it() {
    for (route, record, eligible) in [
        (
            &THREE_PASSES[..],
            SequenceBox::OperationOnly,
            [true, true, true, false],
        ),
        (
            &AFTER_SHADED[..],
            SequenceBox::OperationWithSpecialActivity,
            [true, false, true, false],
        ),
        (
            &AFTER_UNSHADED[..],
            SequenceBox::OperationWithSpecialActivity,
            [true, false, true, false],
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        let mut session = rally_after(&path, route, "syndicate:rally");
        assert!(
            refuse(&mut session, &path, "paid-rally:finish")
                .contains("Pay for a space on the map before finishing Rally")
        );
        act(&mut session, "paid-rally:havana:place:1");
        let finish = session.game().observe();
        let finish = offered(&finish, "paid-rally:finish");
        assert_eq!(
            finish.explanation.contains("local policy, #556"),
            route.len() != 3,
            "{}",
            finish.explanation
        );
        act(&mut session, "paid-rally:finish");
        let settled = session.game().observe();
        assert_eq!(settled.eligibility.syndicate_box, Some(record), "{route:?}");
        assert_eq!(
            eligible_next(&settled)
                .iter()
                .map(|(_, e)| *e)
                .collect::<Vec<_>>(),
            eligible,
            "{route:?}"
        );
        assert_eq!(settled.choices.len(), 1, "{route:?}");
        reopens(&session, &path);
    }
}

/// After the 1st Eligible's Operation, with or without its Special Activity, Syndicate's
/// Rally is Limited (R 2.3.4–5): one space, no Profit, and its own choice beside Limited
/// Construct. A second space, Profit and an unpaid Finish are refused with the reason.
#[test]
fn a_limited_rally_after_an_operation_pays_one_space_and_takes_no_profit() {
    for (route, event) in [(&AFTER_TERROR[..], false), (&AFTER_KIDNAP[..], true)] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        let mut session = played(&path, route);
        let menu = session.game().observe();
        let limited = offered(&menu, "syndicate:limited-rally");
        assert!(limited.supported);
        assert_eq!(limited.label, "Rally · Limited Operation");
        assert!(supported(&menu, "syndicate:limited-operation"));
        assert_eq!(supported(&menu, "event:shaded"), event);
        assert!(menu.choices.iter().all(|c| c.action() != "syndicate:rally"));
        let balance = menu.resources[3];

        act(&mut session, "syndicate:limited-rally");
        let open = session.game().observe();
        assert_eq!(open.operation, "Syndicate executes Limited Rally");
        assert!(!offered(&open, "profit").supported);
        for action in [
            "profit",
            "profit:commit",
            "profit:leave",
            "profit:side:place",
            "profit:side:close",
            "profit:place:havana:directorio:underground",
            "profit:close:la-habana:casino:1",
            "paid-rally:finish",
        ] {
            let reason = refuse(&mut session, &path, action);
            assert!(reason.contains("Limited"), "{action}: {reason}");
        }
        refused(
            &mut session,
            &path,
            Syndicate,
            open.revision - 1,
            "paid-rally:la-habana:place:1",
        );
        act(&mut session, "back-to-choice");
        act(&mut session, "syndicate:limited-rally");
        act(&mut session, "paid-rally:la-habana:place:1");
        let paid = session.game().observe();
        assert_eq!(paid.resources[3], balance - 1);
        assert!(spaces(&paid, "paid-rally:").is_empty());
        assert!(
            refuse(&mut session, &path, "paid-rally:havana:place:1")
                .contains("Limited Rally pays in just one space")
        );
        refuse(&mut session, &path, "profit");
        reopens(&session, &path);
        act(&mut session, "paid-rally:finish");
        let settled = session.game().observe();
        assert_eq!(
            settled.eligibility.syndicate_box,
            Some(SequenceBox::LimitedOperation)
        );
        assert!(supported(&settled, "advance-card"));
    }
}

/// Profit before Rally by Close (R 4.1, 4.5.1): La Habana's Casino closes for 3
/// Resources, which ends Syndicate's Control there and its flip. The save reopens with a
/// Rally space owed, and paying it frees Finish and own-piece management.
#[test]
fn an_early_close_ends_control_and_the_flip_and_leaves_a_space_owed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    let control = |view: &Observation| {
        let space = view.spaces.iter().find(|s| s.id == "la-habana");
        space.unwrap().control()
    };
    let margin = |view: &Observation| {
        let standing = view.standings.iter().find(|s| s.faction == Syndicate);
        standing.unwrap().margin
    };
    let open = session.game().observe();
    assert!(supported(&open, "paid-rally:la-habana:flip:0"));
    for action in [
        "profit",
        "profit:side:close",
        "profit:close:la-habana:casino:1",
        "profit:commit",
    ] {
        act(&mut session, action);
    }
    let owed = session.game().observe();
    assert_eq!((open.resources[3], owed.resources[3]), (15, 18));
    assert_eq!(casinos(&owed, "la-habana"), (0, 1));
    assert_eq!((control(&open), control(&owed)), (Some(Syndicate), None));
    assert_eq!((margin(&open), margin(&owed)), (-15, -12));
    assert!(!supported(&owed, "paid-rally:la-habana:flip:0"));
    reopens(&session, &path);
    refuse(&mut session, &path, "paid-rally:finish");

    act(&mut session, "paid-rally:la-habana:place:1");
    act(&mut session, "remove");
    act(&mut session, "close-casino:havana:open-casino:1");
    act(&mut session, "done-removal");
    act(&mut session, "paid-rally:finish");
    assert_eq!(
        session.game().observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
}

/// Own-piece management waits for Rally's 1 Resource, in an ordinary Rally and in a
/// Limited one, and once it commits Rally a transfer keeps that Resource (local policy).
#[test]
fn managing_pieces_before_the_first_space_needs_and_keeps_one_resource() {
    for (first, rest, open) in [
        ("event:shaded", &["resolve-shaded"][..], "syndicate:rally"),
        (
            "terror",
            &["terror:santiago", "end-terror"][..],
            "syndicate:limited-rally",
        ),
    ] {
        for (given, left) in [(15u8, 0u8), (13, 2)] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("match.json");
            let ask = format!("ask:3:{given}");
            let authorize = format!("authorize:{given}");
            let mut route = vec![first, "transfer", &ask, &authorize];
            route.extend(rest);
            route.extend(["directorio:pass", "government:pass"]);
            let mut session = rally_after(&path, &route, open);
            let view = session.game().observe();
            assert_eq!(view.resources[3], left, "{open}");
            assert_eq!(supported(&view, "remove"), left > 0, "{open}");
            if left == 0 {
                let reason = refuse(&mut session, &path, "remove");
                assert!(reason.contains("needs 1 Syndicate Resource"), "{reason}");
                continue;
            }
            for action in [
                "remove",
                "close-casino:la-habana:open-casino:1",
                "done-removal",
                "transfer",
            ] {
                act(&mut session, action);
            }
            let view = session.game().observe();
            let terms = view
                .transfer_terms
                .iter()
                .find(|t| t.giver == Syndicate && t.recipient == Government)
                .unwrap();
            assert_eq!((terms.balance, terms.reserved, terms.limit), (2, 1, 1));
            refuse(&mut session, &path, "give:0:2");
        }
    }
}

/// Government may be the 1st Eligible faction that plays the Event: Syndicate's Rally
/// after it is the same 2nd Eligible Operation (R 2.3.4).
#[test]
fn rally_after_government_s_event_takes_the_same_box() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let route = ["pass", "directorio:pass", "event:shaded", "resolve-shaded"];
    let mut session = rally_after(&path, &route, "syndicate:rally");
    assert!(supported(&session.game().observe(), "profit"));
    act(&mut session, "paid-rally:matanzas:place:1");
    act(&mut session, "paid-rally:finish");
    assert_eq!(
        session.game().observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
}

/// Managing its own pieces before the first payment commits Rally and closes Back
/// (local policy), and Finish still waits for a paid space.
#[test]
fn closing_a_casino_in_place_commits_rally_before_its_first_space() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    let open = session.game().observe();
    assert_eq!(offered(&open, "remove").label, "Manage own pieces");
    act(&mut session, "remove");
    act(&mut session, "close-casino:la-habana:open-casino:1");
    act(&mut session, "done-removal");
    let closed = session.game().observe();
    assert_eq!(closed.resources[3], 15);
    assert_eq!(casinos(&closed, "la-habana"), (0, 1));
    assert!(!supported(&closed, "back-to-choice"));
    refuse(&mut session, &path, "paid-rally:finish");
    reopens(&session, &path);
    // Profit is still unused, and its other side may follow.
    assert!(supported(&closed, "profit"));
    act(&mut session, "paid-rally:la-habana:place:1");
    act(&mut session, "paid-rally:finish");
    assert_eq!(
        session.game().observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationOnly)
    );
}

/// Syndicate's Rally stays an inspection on the later cards this build plays.
#[test]
fn syndicate_s_rally_is_inspection_only_after_card_17() {
    use crate::routes::{CARD_18_ASSAULT, CARDS_17_TO_22};
    let mut seen = std::collections::BTreeSet::new();
    for route in [CARDS_17_TO_22, CARD_18_ASSAULT] {
        let dir = tempfile::tempdir().unwrap();
        let mut session =
            Session::create_seeded(&dir.path().join("match.json"), route.seed).unwrap();
        for action in route.decisions {
            act(&mut session, action);
            let view = session.game().observe();
            if view.current_card == 17 {
                continue;
            }
            for choice in view
                .choices
                .iter()
                .filter(|c| matches!(c.action(), "syndicate:rally" | "syndicate:limited-rally"))
            {
                assert_eq!(choice.action(), "syndicate:rally");
                assert!(!choice.supported, "card {}", view.current_card);
                seen.insert(view.current_card);
            }
        }
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [18, 20, 22]);
}

/// The Edition of Syndicate's action reports each Rally space and Profit in order.
#[test]
fn an_edition_reports_rally_and_profit_in_the_order_they_happened() {
    use cuba_libre_unfolded::editions::Editions;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    let mut editions = Editions::from(&session.game().observe());
    for action in THREE_PASSES.into_iter().chain([
        "syndicate:rally",
        "paid-rally:la-habana:place:1",
        "profit",
        "profit:place:la-habana:syndicate:underground",
        "profit:commit",
        "paid-rally:havana:place:1",
        "paid-rally:finish",
    ]) {
        let owner = offered(&session.game().observe(), action).owner;
        act(&mut session, action);
        editions.decided(
            &session.game().observe(),
            owner,
            |revision| session.reports_since(revision),
            [true, false, false, false],
        );
    }
    while editions.due() {
        editions.open_next();
        editions.put_away();
    }
    let edition = editions
        .latest_first()
        .find(|e| e.report.faction == Syndicate)
        .expect("an Edition of Syndicate's action");
    let titles: Vec<&str> = edition
        .report
        .articles
        .iter()
        .map(|a| a.title.as_str())
        .collect();
    assert_eq!(
        titles,
        [
            "Syndicate Rallies in La Habana",
            "Profit",
            "Syndicate Rallies in Havana"
        ]
    );
}

/// Place Cash takes one or two spaces (R 4.5.1). A second holder in one space replaces
/// the first, and a third space is refused. Profit may follow the last paid space
/// (R 4.1).
#[test]
fn place_cash_after_the_last_space_takes_two_spaces_and_no_third() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    for space in ["havana", "la-habana", "pinar-del-rio"] {
        act(&mut session, &format!("paid-rally:{space}:place:1"));
    }
    act(&mut session, "profit");
    refuse(&mut session, &path, "profit:commit");
    act(&mut session, "profit:place:havana:government:troops");
    act(&mut session, "profit:place:havana:directorio:underground");
    act(&mut session, "profit:place:la-habana:syndicate:underground");
    refuse(
        &mut session,
        &path,
        "profit:place:pinar-del-rio:syndicate:underground",
    );
    act(&mut session, "profit:commit");
    let committed = session.game().observe();
    let mut held = cash(&committed);
    held.sort_by_key(|(space, ..)| *space);
    assert_eq!(
        held,
        [("havana", Directorio, 1), ("la-habana", Syndicate, 1)]
    );
    assert_eq!(committed.cash_available, 2);
}

/// After an early Profit a transfer keeps Rally's 1 Resource only until a space is paid
/// (local policy, #556).
#[test]
fn an_early_profit_s_transfer_reserve_ends_with_the_first_paid_space() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    for action in [
        "profit",
        "profit:side:close",
        "profit:close:la-habana:casino:1",
        "profit:commit",
    ] {
        act(&mut session, action);
    }
    let terms = |session: &mut Session| {
        act(session, "transfer");
        let view = session.game().observe();
        let terms = view
            .transfer_terms
            .iter()
            .find(|t| t.giver == Syndicate && t.recipient == Government)
            .unwrap();
        let read = (terms.balance, terms.reserved);
        act(session, "back");
        read
    };
    assert_eq!(terms(&mut session), (18, 1));
    act(&mut session, "paid-rally:la-habana:place:1");
    assert_eq!(terms(&mut session), (17, 0));
}

/// A format-45 save, whose paid Rally has no Profit, is refused by name. The save and
/// its previous record stay byte for byte (ADR 0003).
#[test]
fn a_format_45_save_is_refused_and_both_files_stay() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = rally_after(&path, &THREE_PASSES, "syndicate:rally");
    act(&mut session, "paid-rally:havana:place:1");
    drop(session);
    let previous = previous_path(&path);
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["identity"]["format"] = serde_json::json!("45");
    std::fs::write(&path, super::persistence::reseal(&record)).unwrap();
    let before = (
        std::fs::read(&path).unwrap(),
        std::fs::read(&previous).unwrap(),
    );
    let Err(error) = Session::open(&path, None) else {
        panic!("a format-45 save must be refused");
    };
    let error = error.to_string();
    assert!(
        error.contains("in format 45; this build reads format 46"),
        "{error}"
    );
    let after = (
        std::fs::read(&path).unwrap(),
        std::fs::read(&previous).unwrap(),
    );
    assert_eq!(before, after);
}
