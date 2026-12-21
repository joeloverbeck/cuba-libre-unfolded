//! #525: Syndicate's Construct and Profit on *Alberto Bayo* (card 17) in every role
//! card 17's Sequence of Play gives it (R 2.3.2–2.3.7, 3.1, 3.3.5, 4.1, 4.5.1–4.5.2).
//!
//! Independent expectations from the March 2019 Living Rules and the prepared opening:
//! - Card 17's order is 26July, Directorio, Government, Syndicate, so Syndicate acts
//!   last and its action always settles the card (R 2.3.2, 2.3.7). Opening Resources
//!   (Government, 26July, Directorio, Syndicate) are 6, 0, 5, 15; Pass gives +3 to
//!   Government and +1 to the others (R 2.3.3).
//! - Construct costs 5 per City or Province that Government or Syndicate Controls, and
//!   places a closed Casino within stacking (2 Casinos) or opens a closed one (R 1.4.2,
//!   3.3.5). Control counts pieces, open Casinos only (R 1.7): Government Controls
//!   Havana (10 cubes against 2 Guerrillas and a Casino), Camagüey City, Santiago de
//!   Cuba and Las Villas; Syndicate Controls Pinar del Río and La Habana with one open
//!   Casino each. Matanzas, Camagüey Province, Oriente and Sierra Maestra are not
//!   Controlled by either.
//! - Profit accompanies Construct as its Special Activity: Place Cash under a Guerrilla
//!   or cube in 1 or 2 spaces with an open Casino, or close Casinos and remove Syndicate
//!   Cash for +3 each (R 4.1, 4.5.1). Only Havana has an open Casino with a Guerrilla or
//!   cube beside it.
//! - R 2.3.4: the 1st Eligible may take an Operation with or without a Special
//!   Activity; after the 1st Eligible's Operation the 2nd may take a Limited Operation
//!   (one space, no Special Activity, R 2.3.5), and after its Event an Operation, with a
//!   Special Activity if desired. R 2.3.6's Launder needs Cash on the map after an
//!   Operation without a Special Activity, which card 17 never has.
use super::session::act;
use cuba_libre_unfolded::{
    CardEndEligibility, Choice, EligibilityReason, Faction, Kind, Observation, SequenceBox, State,
    reports::Action, save::Session,
};
use std::path::Path;
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

/// The after-Event box note (cards 20 and 17).
const AFTER_EVENT_NOTE: &str = "The 2nd Eligible's Construct takes the Operation + Special Activity box, with or without Profit (local policy; R 2.3.4).";

fn act_without_launder(session: &mut Session, action: &str) {
    act(session, action);
    // No card-17 decision ever offers Launder (#521's derivation).
    assert!(
        session
            .game()
            .observe()
            .choices
            .iter()
            .all(|c| !c.action().contains("launder")),
        "card 17 offers no Launder after `{action}`"
    );
}

fn ids(view: &Observation) -> Vec<String> {
    view.choices.iter().map(|c| c.action().to_owned()).collect()
}

fn reopen(path: &Path) -> Session {
    Session::open(path, None).unwrap_or_else(|err| panic!("reopen {}: {err}", path.display()))
}

/// Submits `choice` as `owner` at `revision` and checks it is refused with the match,
/// its observation, its save and the save's previous record unchanged.
fn refused(session: &mut Session, path: &Path, owner: Faction, revision: u64, choice: &str) {
    let before = session.game().observe();
    let bytes = std::fs::read(path).unwrap();
    let previous = std::fs::read(previous_path(path)).ok();
    assert!(
        session.submit(owner, revision, choice).is_err(),
        "expected refusal for {owner:?} at rev {revision} choice `{choice}`"
    );
    assert_eq!(session.game().observe(), before);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
    assert_eq!(std::fs::read(previous_path(path)).ok(), previous);
}

fn casinos(view: &Observation, space: &str) -> (u8, u8) {
    let pieces = &view.spaces.iter().find(|s| s.id == space).unwrap().pieces;
    let count = |state| {
        pieces
            .iter()
            .filter(|p| p.faction == Syndicate && p.kind == Kind::Casino && p.state == state)
            .map(|p| p.count)
            .sum()
    };
    (count(State::Open), count(State::Closed))
}

fn offered<'a>(view: &'a Observation, action: &str) -> &'a Choice {
    view.choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| panic!("`{action}` is offered: {:?}", ids(view)))
}

/// The supported payments on the map, as `space:plan`.
fn payments(view: &Observation) -> Vec<String> {
    view.choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("construct:"))
        .map(|c| c.action().trim_start_matches("construct:").to_owned())
        .collect()
}

fn next_card(view: &Observation) -> Vec<(Faction, bool, EligibilityReason)> {
    view.eligibility
        .next_card
        .expect("card 17 settled")
        .iter()
        .map(
            |CardEndEligibility {
                 faction,
                 eligible,
                 reason,
             }| (*faction, *eligible, *reason),
        )
        .collect()
}

/// The settled card's Syndicate report: action, role, record and completion.
fn syndicate_report(session: &Session) -> (Action, &'static str, Option<&'static str>, bool) {
    let report = session
        .reports()
        .into_iter()
        .rev()
        .find(|r| r.faction == Syndicate)
        .expect("Syndicate's action is reported");
    (report.action, report.role, report.recorded, report.complete)
}

fn three_passes(path: &Path) -> Session {
    let mut session = Session::create_seeded(path, 5).unwrap();
    for action in ["pass", "directorio:pass", "government:pass"] {
        act_without_launder(&mut session, action);
    }
    session
}

/// Worked case: 26July, Directorio and Government Pass, and Syndicate takes Construct
/// with Profit as 1st Eligible. It pays 5 in Havana (15 → 10); Profit's Place Cash is
/// offered in Havana alone; Transfer Cash is listed for inspection once Cash is placed;
/// Finish records Operation + Special Activity and settles the card once, with Cash on
/// the map, no Launder and Syndicate Ineligible. Each pending step reopens exactly.
#[test]
fn a_1st_eligible_construct_with_profit_places_cash_in_havana_and_settles_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profit.json");
    let mut session = three_passes(&path);

    let menu = session.game().observe();
    assert_eq!(menu.resources, [9, 1, 6, 15]);
    assert_eq!(menu.owner, Syndicate);
    let plain = offered(&menu, "syndicate:construct");
    assert!(plain.supported);
    assert_eq!(plain.label, "Construct · Operation");
    let profit = offered(&menu, "syndicate:construct-profit");
    assert!(profit.supported);
    assert_eq!(profit.label, "Construct · with Profit");
    // Rally is playable (#556), March and Terror lack a Guerrilla (#557), and Muscle and
    // Bribe stay inspection-only.
    for other in [
        "syndicate:march",
        "syndicate:terror",
        "syndicate:muscle",
        "syndicate:bribe",
    ] {
        assert!(!offered(&menu, other).supported, "{other}");
    }

    act_without_launder(&mut session, "syndicate:construct-profit");
    let open = session.game().observe();
    assert_eq!(open.executing, Some(Syndicate));
    assert_eq!(open.owner, Syndicate);
    assert_eq!(open.operation, "Syndicate executes Construct");
    assert_eq!(open.construct_box, Some(SequenceBox::OperationOnly));
    // Every Government- or Syndicate-Controlled City or Province can take a Casino.
    let mut spaces = payments(&open);
    spaces.sort();
    assert_eq!(
        spaces,
        [
            "camaguey-city:place",
            "havana:place",
            "la-habana:place",
            "las-villas:place",
            "pinar-del-rio:place",
            "santiago:place",
        ]
    );
    // Before its first effect Construct may go back, as Limited Construct may (local
    // policy, #563).
    assert!(offered(&open, "back-to-choice").supported);
    let pay = format!("{}:construct:havana:place", open.revision);
    refused(&mut session, &path, Government, open.revision, &pay);
    refused(&mut session, &path, Syndicate, open.revision - 1, &pay);

    act_without_launder(&mut session, "construct:havana:place");
    let paid = session.game().observe();
    assert_eq!(paid.resources[Syndicate.index()], 10);
    assert_eq!(casinos(&paid, "havana"), (1, 1));
    assert_eq!(reopen(&path).game().observe(), paid);

    act_without_launder(&mut session, "profit");
    let mode = session.game().observe();
    let view = mode.profit.as_ref().unwrap();
    assert!(view.mode && !view.committed);
    assert_eq!(view.reach, ["havana"]);
    let mut holders: Vec<&str> = mode
        .choices
        .iter()
        .filter(|c| c.space() == Some("havana"))
        .map(|c| c.label.as_str())
        .collect();
    holders.sort_unstable();
    assert_eq!(
        holders,
        [
            "Directorio Guerrilla · Underground",
            "Government Police",
            "Government Troops",
        ]
    );
    // Pinar del Río and La Habana have an open Casino but nothing to hold Cash.
    assert!(
        mode.choices
            .iter()
            .all(|c| !matches!(c.space(), Some("pinar-del-rio" | "la-habana")) || !c.supported)
    );
    assert_eq!(reopen(&path).game().observe(), mode);

    let police = mode
        .choices
        .iter()
        .find(|c| c.space() == Some("havana") && c.label == "Government Police")
        .unwrap()
        .action()
        .to_owned();
    act_without_launder(&mut session, &police);
    let selected = session.game().observe();
    assert_eq!(reopen(&path).game().observe(), selected);
    act_without_launder(&mut session, "profit:commit");
    let placed = session.game().observe();
    assert_eq!(placed.cash_available, 3);
    assert_eq!(
        cuba_libre_unfolded::HeldCash::on(&placed.spaces)
            .iter()
            .map(|h| (h.space.as_str(), h.owner, h.kind, h.cash))
            .collect::<Vec<_>>(),
        [("havana", Government, Kind::Police, 1)]
    );
    assert_eq!(placed.special_activity.as_deref(), Some("Profit"));
    assert_eq!(
        placed.construct_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    // Transfer Cash is listed for inspection for the rest of Syndicate's action.
    assert!(!offered(&placed, "cash-transfer").supported);
    assert_eq!(reopen(&path).game().observe(), placed);

    let finish = offered(&placed, "end-construct");
    assert!(finish.supported);
    // The after-Event box note is not a 1st Eligible Construct's (corrections item 12).
    assert!(
        finish.rule_notes.iter().all(|n| n != AFTER_EVENT_NOTE),
        "{:?}",
        finish.rule_notes
    );
    let pre_finish = std::fs::read(&path).unwrap();
    act_without_launder(&mut session, "end-construct");
    let settled = session.game().observe();
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(settled.resources, [9, 1, 6, 10]);
    assert_eq!(settled.cash_available, 3);
    assert_eq!(
        next_card(&settled),
        [
            (Government, true, EligibilityReason::Passed),
            (M26, true, EligibilityReason::Passed),
            (Directorio, true, EligibilityReason::Passed),
            (Syndicate, false, EligibilityReason::ExecutedConstruct),
        ]
    );
    assert_eq!(settled.operation, "Card 17 ended: Eligibility adjusted");
    assert_eq!(
        syndicate_report(&session),
        (
            Action::Construct,
            "1st Eligible",
            Some("Operation + Special Activity"),
            true
        )
    );
    // The settlement leaves the Cash with its holder after reopening and recovery.
    drop(session);
    assert_eq!(reopen(&path).game().observe(), settled);
    let recovered = dir.path().join("recovered.json");
    drop(Session::open(&recovered, Some(&path)).unwrap());
    assert_eq!(std::fs::read(&recovered).unwrap(), pre_finish);

    // The Cash carries through the advance: Syndicate's Construct with Profit settled
    // card 17 (Finish), and the three Passers open Pact of Caracas with 26July 1st
    // Eligible (#545).
    let mut session = reopen(&path);
    let opening = super::card_17_advance::advance_to_pact(
        &mut session,
        &path,
        &[M26, Directorio, Government],
    );
    assert_eq!(opening.cash_available, 3);
}

/// Card 17's Construct cannot finish with no space: executing nothing in any space is
/// no Operation (R 2.3.4, 3.1, 4.1; owner's decision of 2026-12-11, #563, replacing the
/// zero-space Construct policy). As 1st Eligible after three Passes, the refused Finish
/// changes nothing, Back returns to Syndicate's choice, and its Pass then earns +1 and
/// settles the card with every faction Eligible (R 2.3.3).
#[test]
fn an_empty_1st_eligible_construct_is_refused_and_syndicate_may_go_back_and_pass() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty.json");
    let mut session = three_passes(&path);
    let menu = session.game().observe();
    act_without_launder(&mut session, "syndicate:construct");
    let open = session.game().observe();
    let finish = offered(&open, "end-construct");
    assert!(!finish.supported, "{}", finish.explanation);
    assert!(
        finish
            .explanation
            .starts_with("Pay for a space on the map before finishing Construct"),
        "{}",
        finish.explanation
    );
    assert!(
        !finish.explanation.contains("zero"),
        "{}",
        finish.explanation
    );
    let id = finish.id.clone();
    refused(&mut session, &path, Syndicate, open.revision, &id);
    act_without_launder(&mut session, "back-to-choice");
    let returned = session.game().observe();
    assert_eq!(returned.resources, menu.resources);
    assert_eq!(ids(&returned), ids(&menu));
    act_without_launder(&mut session, "syndicate:pass");
    let settled = session.game().observe();
    assert_eq!(settled.resources, [9, 1, 6, 16]);
    assert_eq!(settled.eligibility.syndicate_box, Some(SequenceBox::Pass));
    assert!(next_card(&settled).iter().all(|(_, eligible, _)| *eligible));
    assert_eq!(reopen(&path).game().observe(), settled);
}

/// Voluntary removal works as on card 20 (R 1.4.1, 1.4.5), and changes the legal spaces
/// (#526): during a 1st Eligible Construct, Pinar del Río is a legal space while Syndicate
/// Controls it with its open Casino (R 3.3.5). Syndicate closes that Casino in place,
/// which ends its Control there (R 1.7: closed Casinos do not count), so Construct no
/// longer offers Pinar del Río; it pays in Havana for 5 (15 → 10), and the card settles
/// once with the Casino still closed.
#[test]
fn a_1st_eligible_construct_closes_its_own_casino_in_place_as_on_card_20() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("manage.json");
    let mut session = three_passes(&path);
    act_without_launder(&mut session, "syndicate:construct");
    let open = session.game().observe();
    assert_eq!(casinos(&open, "pinar-del-rio"), (1, 0));
    assert!(
        payments(&open)
            .iter()
            .any(|p| p.starts_with("pinar-del-rio:")),
        "{:?}",
        payments(&open)
    );
    act_without_launder(&mut session, "remove");
    act_without_launder(&mut session, "close-casino:pinar-del-rio:open-casino:1");
    act_without_launder(&mut session, "done-removal");
    let closed = session.game().observe();
    assert_eq!(casinos(&closed, "pinar-del-rio"), (0, 1));
    assert_eq!(closed.resources, [9, 1, 6, 15]);
    drop(session);
    let mut session = reopen(&path);
    assert_eq!(session.game().observe(), closed);
    assert!(
        !payments(&closed)
            .iter()
            .any(|p| p.contains("pinar-del-rio"))
    );
    act_without_launder(&mut session, "construct:havana:place");
    act_without_launder(&mut session, "end-construct");
    let settled = session.game().observe();
    assert_eq!(casinos(&settled, "pinar-del-rio"), (0, 1));
    assert_eq!(settled.resources, [9, 1, 6, 10]);
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(reopen(&path).game().observe(), settled);
    // The closed Casino carries through the advance (#545).
    let opening = super::card_17_advance::advance_to_pact(
        &mut session,
        &path,
        &[M26, Directorio, Government],
    );
    assert_eq!(casinos(&opening, "pinar-del-rio"), (0, 1));
}

/// Profit before Construct and An empty Profit Close, rechecked on card 17 (`EVID-9`):
/// as 1st Eligible with 15 Resources, Use Profit and both sides are accepted before any
/// payment; a Close with nothing selected cannot commit; closing La Habana's Casino adds
/// 3 (15 → 18), takes away Syndicate's Control there, and Construct then refuses La
/// Habana. Finish waits for a paid space, then records Operation + Special Activity.
#[test]
fn a_1st_eligible_profit_close_before_construct_loses_la_habana_and_needs_a_space() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("close.json");
    let mut session = three_passes(&path);
    act_without_launder(&mut session, "syndicate:construct-profit");
    assert!(offered(&session.game().observe(), "profit").supported);
    act_without_launder(&mut session, "profit");
    let place = session.game().observe();
    assert!(offered(&place, "profit:side:close").supported);
    act_without_launder(&mut session, "profit:side:close");
    let empty = session.game().observe();
    // An empty Close commits nothing (local policy).
    assert!(
        empty
            .choices
            .iter()
            .all(|c| c.action() != "profit:commit" || !c.supported),
        "{:?}",
        ids(&empty)
    );
    act_without_launder(&mut session, "profit:close:la-habana:casino:1");
    act_without_launder(&mut session, "profit:commit");
    let closed = session.game().observe();
    assert_eq!(closed.resources[Syndicate.index()], 18);
    assert_eq!(casinos(&closed, "la-habana"), (0, 1));
    assert!(!payments(&closed).contains(&"la-habana:place".to_owned()));
    // A committed Profit owes Construct's first space before Finish (R 4.1).
    assert!(!offered(&closed, "end-construct").supported);
    assert_eq!(reopen(&path).game().observe(), closed);

    act_without_launder(&mut session, "construct:las-villas:place");
    act_without_launder(&mut session, "end-construct");
    let settled = session.game().observe();
    assert_eq!(settled.resources[Syndicate.index()], 13);
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(reopen(&path).game().observe(), settled);
}

/// 26July executes Terror alone in Santiago, funded by Syndicate's transfer, and
/// Directorio and Government Pass: Syndicate is 2nd Eligible after an Operation Only.
fn after_terror_and_two_passes(path: &Path) -> Session {
    let mut session = Session::create_seeded(path, 5).unwrap();
    for action in [
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "government:pass",
    ] {
        act_without_launder(&mut session, action);
    }
    session
}

/// After 26July's Terror and two Passes, Syndicate's Construct is Limited, although
/// Government Passed (corrections item 9): one paid space, no Profit and no Event. Back
/// leaves before the first effect; Finish waits for the space; a second space is
/// refused; the card settles once with 26July and Syndicate Ineligible.
#[test]
fn a_limited_construct_after_terror_pays_one_space_and_settles_the_card() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("limited.json");
    let mut session = after_terror_and_two_passes(&path);

    let menu = session.game().observe();
    assert_eq!(menu.owner, Syndicate);
    assert_eq!(menu.resources, [9, 0, 6, 14]);
    let limited = offered(&menu, "syndicate:limited-operation");
    assert!(limited.supported);
    assert_eq!(limited.label, "Construct · Limited Operation");
    assert!(offered(&menu, "syndicate:pass").supported);
    for other in ["syndicate:march", "syndicate:terror"] {
        let row = offered(&menu, other);
        assert!(!row.supported, "{other}");
        assert!(row.label.ends_with("· Limited Operation"), "{}", row.label);
    }
    // No Special Activity and no Event after an Operation Only (R 2.3.4–5).
    for absent in [
        "syndicate:construct-profit",
        "syndicate:construct",
        "event:unshaded",
    ] {
        assert!(
            menu.choices.iter().all(|c| c.action() != absent),
            "{absent}"
        );
    }

    act_without_launder(&mut session, "syndicate:limited-operation");
    let open = session.game().observe();
    assert_eq!(open.operation, "Syndicate executes Limited Construct");
    assert_eq!(open.construct_box, Some(SequenceBox::LimitedOperation));
    assert!(!offered(&open, "end-construct").supported);
    assert!(offered(&open, "back-to-choice").supported);
    act_without_launder(&mut session, "back-to-choice");
    let back = session.game().observe();
    assert_eq!(back.executing, None);
    assert_eq!(back.resources, menu.resources);
    assert_eq!(ids(&back), ids(&menu), "Back returns to the action choice");

    act_without_launder(&mut session, "syndicate:limited-operation");
    act_without_launder(&mut session, "construct:havana:place");
    let paid = session.game().observe();
    assert_eq!(paid.resources[Syndicate.index()], 9);
    assert_eq!(casinos(&paid, "havana"), (1, 1));
    // One space only: no other space is offered, and a stale-id second space is refused.
    assert!(payments(&paid).is_empty(), "{:?}", payments(&paid));
    refused(
        &mut session,
        &path,
        Syndicate,
        paid.revision,
        &format!("{}:construct:las-villas:place", paid.revision),
    );
    assert!(paid.choices.iter().all(|c| c.action() != "back-to-choice"));
    assert_eq!(reopen(&path).game().observe(), paid);

    act_without_launder(&mut session, "end-construct");
    let settled = session.game().observe();
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(
        next_card(&settled),
        [
            (Government, true, EligibilityReason::Passed),
            (M26, false, EligibilityReason::ExecutedOperation),
            (Directorio, true, EligibilityReason::Passed),
            (Syndicate, false, EligibilityReason::ExecutedConstruct),
        ]
    );
    assert_eq!(
        syndicate_report(&session),
        (
            Action::Construct,
            "2nd Eligible",
            Some("Limited Operation"),
            true
        )
    );
    let report = session
        .reports()
        .into_iter()
        .rev()
        .find(|r| r.faction == Syndicate)
        .unwrap();
    assert_eq!(report.construct, "Limited Construct");
    assert_eq!(reopen(&path).game().observe(), settled);
    // Directorio and Government Passed: Directorio opens Pact of Caracas (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path, &[Directorio, Government]);
}

/// Card 17, Syndicate's Limited Construct after 26July's Terror and two Passes, from
/// [Government 9, 26July 0, Directorio 6, Syndicate 14]. Before its first Operation
/// effect a transfer commits nothing (R 1.5.1; owner's decision of 2026-12-10, #530):
/// Syndicate may give 11 to Government, leaving 3 of the 5 its one space costs (R 3.1,
/// 3.3.5), with no reserve; Directorio's 1 of the 2 asked moves at once and leaves it 4,
/// still short. Back stays offered through both, and the save reopens mid-request and
/// after the reply. Syndicate goes back and Passes for +1 (R 2.3.3): 4 + 1 = 5, and
/// neither Resource transfer returns: Government 9 + 11 = 20, Directorio 6 − 1 = 5.
#[test]
fn a_short_limited_construct_keeps_a_partial_transfer_and_goes_back_to_pass() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("short.json");
    let mut session = after_terror_and_two_passes(&path);
    let menu = session.game().observe();
    assert_eq!(menu.resources, [9, 0, 6, 14]);
    act_without_launder(&mut session, "syndicate:limited-operation");
    act_without_launder(&mut session, "transfer");
    let give = session
        .game()
        .observe()
        .transfer_terms
        .into_iter()
        .find(|t| t.giver == Syndicate && t.recipient == Government)
        .expect("Syndicate may give Government Resources");
    assert_eq!((give.limit, give.reserved), (14, 0));
    act_without_launder(&mut session, "give:0:11");
    let given = session.game().observe();
    assert_eq!(given.resources, [20, 0, 6, 3]);
    assert!(!given.effected);
    assert!(offered(&given, "back-to-choice").supported);

    act_without_launder(&mut session, "transfer");
    act_without_launder(&mut session, &format!("ask:{}:2", Directorio.index()));
    let pending = session.game().observe();
    assert_eq!(pending.owner, Directorio);
    let mut session = reopen(&path);
    assert_eq!(session.game().observe(), pending);
    let one = offered(&pending, "authorize:1");
    assert!(one.supported);
    assert!(
        one.explanation
            .contains("It stays with Syndicate if Syndicate goes back"),
        "{}",
        one.explanation
    );
    act_without_launder(&mut session, "authorize:1");
    let short = session.game().observe();
    assert_eq!(short.resources, [20, 0, 5, 4]);
    assert_eq!(short.owner, Syndicate);
    assert!(!short.effected);
    assert!(
        short
            .choices
            .iter()
            .filter(|c| c.action().starts_with("construct:"))
            .all(|c| !c.supported)
    );
    assert!(!offered(&short, "end-construct").supported);
    let back = offered(&short, "back-to-choice");
    assert!(back.supported);
    assert!(
        back.explanation
            .contains("Resource transfers already made stay (R 1.5.1; #530, #531)"),
        "{}",
        back.explanation
    );
    assert_eq!(reopen(&path).game().observe(), short);

    act_without_launder(&mut session, "back-to-choice");
    let returned = session.game().observe();
    assert_eq!(returned.executing, None);
    assert_eq!(returned.resources, [20, 0, 5, 4]);
    assert_eq!(returned.owner, Syndicate);
    act_without_launder(&mut session, "syndicate:pass");
    let passed = session.game().observe();
    assert_eq!(passed.resources, [20, 0, 5, 5]);
    let told: Vec<String> = session
        .reports()
        .iter()
        .flat_map(|r| r.articles.iter().map(|a| a.title.clone()))
        .collect();
    for transfer in [
        "Syndicate gives Government 11 Resources",
        "Directorio gives Syndicate 1 Resource",
    ] {
        assert!(
            told.iter().any(|t| t == transfer),
            "{transfer} erased: {told:?}"
        );
    }
    assert_eq!(reopen(&path).game().observe(), passed);
}

/// Worked case: Government Assaults Havana as 1st Eligible, closing Syndicate's Casino;
/// Syndicate's Limited Construct reopens it for 5 (15 → 10), and the card settles with
/// Government and Syndicate Ineligible.
#[test]
fn a_limited_construct_after_the_havana_assault_reopens_its_casino() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("reopen.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "pass",
        "directorio:pass",
        "government:assault",
        "assault:havana:syndicate",
        "end-assault",
    ] {
        act_without_launder(&mut session, action);
    }
    let menu = session.game().observe();
    assert_eq!(casinos(&menu, "havana"), (0, 1));
    assert!(offered(&menu, "syndicate:limited-operation").supported);
    act_without_launder(&mut session, "syndicate:limited-operation");
    let open = session.game().observe();
    assert!(offered(&open, "construct:havana:open").supported);
    act_without_launder(&mut session, "construct:havana:open");
    let reopened = session.game().observe();
    assert_eq!(reopened.resources[Syndicate.index()], 10);
    assert_eq!(casinos(&reopened, "havana"), (1, 0));
    act_without_launder(&mut session, "end-construct");
    let settled = session.game().observe();
    assert_eq!(
        next_card(&settled),
        [
            (Government, false, EligibilityReason::ExecutedAssault),
            (M26, true, EligibilityReason::Passed),
            (Directorio, true, EligibilityReason::Passed),
            (Syndicate, false, EligibilityReason::ExecutedConstruct),
        ]
    );
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(reopen(&path).game().observe(), settled);
}

/// After 26July's Terror with Kidnap (Operation + Special Activity), the 2nd Eligible
/// Syndicate may take a Limited Construct or the Event (R 2.3.4).
#[test]
fn after_terror_with_kidnap_syndicate_may_take_limited_construct_or_the_event() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kidnap.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "government:pass",
    ] {
        act_without_launder(&mut session, action);
    }
    let menu = session.game().observe();
    assert_eq!(menu.owner, Syndicate);
    assert!(offered(&menu, "syndicate:limited-operation").supported);
    assert!(offered(&menu, "event:unshaded").supported);
    assert!(
        menu.choices
            .iter()
            .all(|c| c.action() != "syndicate:construct-profit")
    );
    act_without_launder(&mut session, "syndicate:limited-operation");
    assert_eq!(
        session.game().observe().operation,
        "Syndicate executes Limited Construct"
    );
}

/// After 26July's shaded Event and Directorio's and Government's Passes, Syndicate is
/// 2nd Eligible with Construct, with or without Profit. Construct without Profit is
/// recorded in the Operation + Special Activity box (local policy) and settles the card.
#[test]
fn after_the_event_syndicate_constructs_in_the_operation_and_special_activity_box() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("event.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "event:shaded",
        "resolve-shaded",
        "directorio:pass",
        "government:pass",
    ] {
        act_without_launder(&mut session, action);
    }
    let menu = session.game().observe();
    assert_eq!(menu.owner, Syndicate);
    let plain = offered(&menu, "syndicate:construct");
    assert!(plain.supported);
    assert_eq!(plain.label, "Construct · Operation");
    assert!(
        plain.explanation.contains("after 26July's Event"),
        "{}",
        plain.explanation
    );
    assert!(offered(&menu, "syndicate:construct-profit").supported);
    assert!(
        menu.choices
            .iter()
            .all(|c| !c.action().starts_with("event:"))
    );

    act_without_launder(&mut session, "syndicate:construct");
    let open = session.game().observe();
    assert_eq!(open.operation, "Syndicate executes Construct");
    assert_eq!(
        open.construct_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    act_without_launder(&mut session, "construct:las-villas:place");
    act_without_launder(&mut session, "construct:santiago:place");
    let paid = session.game().observe();
    let finish = offered(&paid, "end-construct");
    assert!(
        finish.rule_notes.iter().any(|n| n == AFTER_EVENT_NOTE),
        "{:?}",
        finish.rule_notes
    );
    act_without_launder(&mut session, "end-construct");
    let settled = session.game().observe();
    assert_eq!(settled.resources[Syndicate.index()], 5);
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(
        next_card(&settled)[3],
        (Syndicate, false, EligibilityReason::ExecutedConstruct)
    );
    assert_eq!(
        syndicate_report(&session),
        (
            Action::Construct,
            "2nd Eligible",
            Some("Operation + Special Activity (local policy)"),
            true
        )
    );
    assert_eq!(reopen(&path).game().observe(), settled);
    // The shaded Event keeps 26July Ineligible through card 18; Directorio and
    // Government Passed: Directorio opens Pact of Caracas (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path, &[Directorio, Government]);
}

/// `EVID-9` challenge for Profit before Construct on card 17: Syndicate gives 26July
/// 15 or 11 Resources during its shaded Event, so after Directorio's and Government's
/// Passes it opens Construct with Profit at 0 or 4, unable to pay for a space. Use
/// Profit is accepted on its Close side only; closing the three open Casinos adds 9,
/// which pays for Havana, where Government keeps Control. Place Cash, which changes no
/// Resources, is refused before Construct there, as the policy says.
#[test]
fn profit_before_construct_without_funds_accepts_only_a_close_that_pays_for_a_space() {
    for (given, left) in [(15u8, 0u8), (11, 4)] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("poor.json");
        let mut session = Session::create_seeded(&path, 5).unwrap();
        for action in [
            "event:shaded".to_owned(),
            "transfer".to_owned(),
            format!("ask:3:{given}"),
            format!("authorize:{given}"),
            "resolve-shaded".to_owned(),
            "directorio:pass".to_owned(),
            "government:pass".to_owned(),
            "syndicate:construct-profit".to_owned(),
        ] {
            act_without_launder(&mut session, &action);
        }
        let open = session.game().observe();
        assert_eq!(open.resources[Syndicate.index()], left);
        assert!(payments(&open).is_empty(), "{given}: {:?}", payments(&open));
        assert!(offered(&open, "profit").supported, "{given}");
        act_without_launder(&mut session, "profit");
        let mode = session.game().observe();
        assert!(
            mode.choices
                .iter()
                .filter(|c| c.action() == "profit:side:place")
                .all(|c| !c.supported),
            "{given}: Place Cash cannot pay for a space"
        );
        assert!(
            mode.choices
                .iter()
                .filter(|c| c.action().starts_with("profit:place:"))
                .all(|c| !c.supported),
            "{given}"
        );
        // Profit mode opens on Close where Place Cash cannot commit.
        assert!(
            mode.choices
                .iter()
                .filter(|c| c.action() == "profit:side:close")
                .all(|c| !c.supported),
            "{given}: already on the Close side"
        );
        for casino in ["havana", "pinar-del-rio", "la-habana"] {
            act_without_launder(&mut session, &format!("profit:close:{casino}:casino:1"));
        }
        act_without_launder(&mut session, "profit:commit");
        let closed = session.game().observe();
        assert_eq!(closed.resources[Syndicate.index()], left + 9);
        assert!(payments(&closed).contains(&"havana:place".to_owned()));
        assert!(!payments(&closed).contains(&"la-habana:place".to_owned()));
        act_without_launder(&mut session, "construct:havana:place");
        act_without_launder(&mut session, "end-construct");
        let settled = session.game().observe();
        assert_eq!(settled.resources[Syndicate.index()], left + 4);
        assert_eq!(
            settled.eligibility.syndicate_box,
            Some(SequenceBox::OperationWithSpecialActivity)
        );
    }
}

/// Profit's Close remedies name what makes its commit available (honest hints, #75).
/// Each item closed adds 3 (R 4.5.1) and a space costs 5 (R 3.3.5), so at 0 Resources
/// one item gives 3 and two give 6: the empty commit needs two items, and with one
/// selected it needs another. At 4 Resources one item (7) is enough.
#[test]
fn profit_close_remedies_name_the_items_a_commit_still_needs() {
    let remedies = |session: &Session| -> (bool, Vec<String>) {
        let view = session.game().observe();
        let commit = offered(&view, "profit:commit");
        (commit.supported, commit.remedies.clone())
    };
    for (given, left) in [(15u8, 0u8), (11, 4)] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("remedies.json");
        let mut session = Session::create_seeded(&path, 5).unwrap();
        for action in [
            "event:shaded".to_owned(),
            "transfer".to_owned(),
            format!("ask:3:{given}"),
            format!("authorize:{given}"),
            "resolve-shaded".to_owned(),
            "directorio:pass".to_owned(),
            "government:pass".to_owned(),
            "syndicate:construct-profit".to_owned(),
            "profit".to_owned(),
        ] {
            act_without_launder(&mut session, &action);
        }
        assert_eq!(session.game().observe().resources[Syndicate.index()], left);
        if left == 0 {
            assert_eq!(
                remedies(&session),
                (false, vec!["Choose 2 Casinos or Cash to close".to_owned()])
            );
            act_without_launder(&mut session, "profit:close:havana:casino:1");
            assert_eq!(
                remedies(&session),
                (
                    false,
                    vec!["Choose another Casino or Cash to close".to_owned()]
                )
            );
            act_without_launder(&mut session, "profit:close:pinar-del-rio:casino:1");
            assert!(remedies(&session).0, "two items give 6");
        } else {
            assert_eq!(
                remedies(&session),
                (false, vec!["Choose a Casino or Cash to close".to_owned()])
            );
            act_without_launder(&mut session, "profit:close:havana:casino:1");
            assert!(remedies(&session).0, "one item gives 7");
        }
    }
}

/// The explored graph's pruning (`tests/support/explore.rs`) keeps, from both opening
/// rolls, a paid Limited Construct after Government's Assault and after 26July's Rally,
/// a committed Profit, and a card settled by Syndicate's Construct (not its Event).
/// It checks no other Construct role.
#[test]
fn the_explored_graph_keeps_a_paid_construct_and_profit_through_settlement() {
    for crate::explore::Explored { start, nodes } in &crate::explore::explored()[..2] {
        // One observation at a time, as `card_17_rally` does, for the build scope.
        let (mut profit, mut settled) = (false, false);
        // The 1st Eligible Operations a paid Limited Construct follows: the module doc
        // of `explore` names Government's Assault and 26July's Rally.
        let mut after = std::collections::BTreeSet::new();
        for node in nodes {
            let v = node.game.observe();
            if v.current_card != 17 {
                continue;
            }
            if v.construct_box == Some(SequenceBox::LimitedOperation)
                && !v.construct_paid.is_empty()
            {
                let first = v
                    .eligibility
                    .card_actions
                    .iter()
                    .find(|a| !a.kind.is_pass());
                if let Some(op) = first.and_then(|a| a.kind.operation()) {
                    after.insert(op.name());
                }
            }
            profit |= v.profit.as_ref().is_some_and(|p| p.committed);
            settled |= v.eligibility.next_card.is_some()
                && v.eligibility.card_actions.last().is_some_and(|a| {
                    a.faction == Syndicate
                        && a.kind.operation().is_some_and(|o| o.name() == "Construct")
                });
            if after.len() >= 2 && profit && settled {
                break;
            }
        }
        assert!(
            after.contains("Assault") && after.contains("Rally"),
            "{start}: a paid Limited Construct after Assault and Rally: {after:?}"
        );
        assert!(profit, "{start}: a committed Profit");
        assert!(settled, "{start}: settlement after Syndicate's Construct");
    }
}

/// The 1st Eligible's Event, then Directorio's and Government's Passes.
fn after_the_shaded_event(path: &Path) -> Session {
    let mut session = Session::create_seeded(path, 5).unwrap();
    for action in [
        "event:shaded",
        "resolve-shaded",
        "directorio:pass",
        "government:pass",
    ] {
        act_without_launder(&mut session, action);
    }
    session
}

/// After the Event, Syndicate's Construct also needs a paid space (#563): the empty
/// Finish is refused with nothing changed, and Back returns to its 2nd Eligible choice,
/// where Pass earns +1. On a copy of the save, a paid Havana space records the
/// Operation + Special Activity box (local policy) and settles the card.
#[test]
fn after_the_event_a_construct_records_the_after_event_box_only_after_a_paid_space() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("event-empty.json");
    let mut session = after_the_shaded_event(&path);
    let before = session.game().observe().resources;
    act_without_launder(&mut session, "syndicate:construct");
    let copy = dir.path().join("event-paid.json");
    std::fs::copy(&path, &copy).unwrap();
    let open = session.game().observe();
    let finish = offered(&open, "end-construct").clone();
    assert!(!finish.supported, "{}", finish.explanation);
    refused(&mut session, &path, Syndicate, open.revision, &finish.id);
    act_without_launder(&mut session, "back-to-choice");
    act_without_launder(&mut session, "syndicate:pass");
    let passed = session.game().observe();
    assert_eq!(
        passed.resources[Syndicate.index()],
        before[Syndicate.index()] + 1
    );
    assert_eq!(passed.eligibility.syndicate_box, Some(SequenceBox::Pass));

    let mut paid = reopen(&copy);
    act_without_launder(&mut paid, "construct:havana:place");
    let finish = offered(&paid.game().observe(), "end-construct").clone();
    assert!(finish.supported, "{}", finish.explanation);
    assert!(finish.rule_notes.iter().any(|n| n == AFTER_EVENT_NOTE));
    act_without_launder(&mut paid, "end-construct");
    let settled = paid.game().observe();
    assert_eq!(
        settled.resources[Syndicate.index()],
        before[Syndicate.index()] - 5
    );
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(
        next_card(&settled)[3],
        (Syndicate, false, EligibilityReason::ExecutedConstruct)
    );
    assert_eq!(
        syndicate_report(&paid),
        (
            Action::Construct,
            "2nd Eligible",
            Some("Operation + Special Activity (local policy)"),
            true
        )
    );
    assert_eq!(reopen(&copy).game().observe(), settled);
}

/// After the Event, Construct with Profit: one paid space, Profit places Cash in Havana
/// and the Construct is recorded in the Operation + Special Activity box.
#[test]
fn after_the_event_construct_with_profit_places_cash_and_records_the_after_event_box() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("event-profit.json");
    let mut session = after_the_shaded_event(&path);
    let before = session.game().observe().resources[Syndicate.index()];
    act_without_launder(&mut session, "syndicate:construct-profit");
    act_without_launder(&mut session, "construct:havana:place");
    act_without_launder(&mut session, "profit");
    let place = session
        .game()
        .observe()
        .choices
        .iter()
        .find(|c| c.supported && c.action().starts_with("profit:place:havana:"))
        .map(|c| c.action().to_owned())
        .expect("Profit places Cash in Havana");
    act_without_launder(&mut session, &place);
    act_without_launder(&mut session, "profit:commit");
    let committed = session.game().observe();
    drop(session);
    let mut session = reopen(&path);
    assert_eq!(session.game().observe(), committed);
    act_without_launder(&mut session, "end-construct");
    let settled = session.game().observe();
    assert_eq!(settled.resources[Syndicate.index()], before - 5);
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    let held: u8 = settled
        .spaces
        .iter()
        .find(|s| s.id == "havana")
        .unwrap()
        .cash
        .iter()
        .map(|c| c.cash)
        .sum();
    assert!(held >= 1, "Havana holds the placed Cash");
    assert_eq!(
        syndicate_report(&session),
        (
            Action::Construct,
            "2nd Eligible",
            Some("Operation + Special Activity (local policy)"),
            true
        )
    );
    assert_eq!(reopen(&path).game().observe(), settled);
}

/// A Resource request during card 17's Construct waits on the giver: Government's
/// seat holds the decision, the game reopens exactly with it pending, and the
/// authorized amount funds the space (15 + 3 = 18 → 13).
#[test]
fn a_pending_request_during_construct_reopens_and_waits_on_the_giver() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("request.json");
    let mut session = three_passes(&path);
    act_without_launder(&mut session, "syndicate:construct");
    act_without_launder(&mut session, "transfer");
    act_without_launder(&mut session, "ask:0:3");
    let pending = session.game().observe();
    let authorize: Vec<&Choice> = pending
        .choices
        .iter()
        .filter(|c| c.action().starts_with("authorize:") || c.action() == "decline")
        .collect();
    assert!(!authorize.is_empty());
    assert!(authorize.iter().all(|c| c.owner == Government));
    refused(
        &mut session,
        &path,
        Syndicate,
        pending.revision,
        &format!("{}:authorize:3", pending.revision),
    );
    drop(session);
    let mut session = reopen(&path);
    assert_eq!(session.game().observe(), pending);
    act_without_launder(&mut session, "authorize:3");
    assert_eq!(session.game().observe().resources, [6, 1, 6, 18]);
    act_without_launder(&mut session, "construct:havana:place");
    act_without_launder(&mut session, "end-construct");
    let settled = session.game().observe();
    assert_eq!(settled.resources, [6, 1, 6, 13]);
    assert_eq!(reopen(&path).game().observe(), settled);
}

/// After Terror with Kidnap (Operation + Special Activity), Directorio's and
/// Government's Passes, Syndicate's menu offers Pass, either Event text and Limited
/// Construct (R 2.3.4), so Back's explanation names all of them and Back returns to
/// exactly that menu.
#[test]
fn back_from_a_limited_construct_after_kidnap_names_the_event_texts_it_returns_to() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kidnap-back.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "government:pass",
    ] {
        act_without_launder(&mut session, action);
    }
    let menu = session.game().observe();
    assert_eq!(menu.owner, Syndicate);
    let supported = |view: &Observation| -> Vec<String> {
        view.choices
            .iter()
            .filter(|c| c.supported)
            .map(|c| c.action().to_owned())
            .collect()
    };
    assert_eq!(
        supported(&menu),
        [
            "syndicate:pass",
            "event:unshaded",
            "event:shaded",
            "syndicate:limited-rally",
            "syndicate:limited-operation"
        ]
    );
    act_without_launder(&mut session, "syndicate:limited-operation");
    let back = offered(&session.game().observe(), "back-to-choice").clone();
    assert!(
        back.explanation.contains(
            "Syndicate may choose Pass, either Event text, Limited Rally or Limited Construct"
        ),
        "{}",
        back.explanation
    );
    act_without_launder(&mut session, "back-to-choice");
    let returned = session.game().observe();
    assert_eq!(supported(&returned), supported(&menu));
    assert_eq!(returned.owner, Syndicate);
}

/// #530's review (X4, X6): after 26July's Terror with Kidnap (seed 5 rolls 3:
/// Government 6 → 3, 26July 0 → 3, then 3 → 2 for Santiago's Terror), Directorio and
/// Government Pass (6 and 6, R 2.3.3). Syndicate opens Limited Construct and
/// Government authorizes 2 (Government 6 → 4, Syndicate 15 → 17). Syndicate goes
/// back; the transfer stays.
/// - Passing gives Syndicate 17 + 1 = 18 and settles the card: 26July executed and is
///   Ineligible for card 18, the three that Passed are Eligible (R 2.3.3, 2.3.7). The
///   agents' Edition of Syndicate's action, and Government's seat view, tell the
///   transfer.
/// - Taking the shaded Event instead, from a reopened copy, keeps the 17.
#[test]
fn back_from_a_limited_construct_keeps_a_received_transfer_for_pass_or_the_event() {
    use cuba_libre_unfolded::{
        editions::Editions,
        faction_seats::{Player, View},
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("limited-construct-back.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    // The human plays 26July only; the other three are agents' (Editions tell them).
    let plays = [false, true, false, false];
    let mut editions = Editions::from(&session.game().observe());
    let mut decide = |session: &mut Session, action: &str| {
        let view = session.game().observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view.choices.iter().find(|c| c.id == id).unwrap().owner;
        act_without_launder(session, action);
        editions.decided(
            &session.game().observe(),
            owner,
            |revision| session.reports_since(revision),
            plays,
        );
    };
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "government:pass",
        "syndicate:limited-operation",
        "transfer",
        &format!("ask:{}:2", Government.index()),
        "authorize:2",
    ] {
        decide(&mut session, action);
    }
    let funded = session.game().observe();
    assert_eq!(funded.resources, [4, 2, 6, 17]);
    assert!(ids(&funded).contains(&"back-to-choice".to_owned()));

    let copy = dir.path().join("limited-construct-event.json");
    std::fs::copy(&path, &copy).unwrap();

    decide(&mut session, "back-to-choice");
    let back = session.game().observe();
    assert_eq!(back.resources, [4, 2, 6, 17]);
    assert_eq!(back.owner, Syndicate);
    let seat = serde_json::to_string(&View::of(
        &back,
        session.reports_since(0),
        &[],
        Government,
        [Player::Human; 4],
    ))
    .unwrap();
    assert!(
        seat.contains("Government gives Syndicate 2 Resources"),
        "Government's seat view after Back"
    );
    decide(&mut session, "syndicate:pass");
    let settled = session.game().observe();
    assert_eq!(settled.resources, [4, 2, 6, 18]);
    let next: Vec<_> = settled
        .eligibility
        .next_card
        .as_ref()
        .expect("card 17 settles")
        .iter()
        .map(|r| (r.faction, r.eligible))
        .collect();
    assert_eq!(
        next,
        [
            (Government, true),
            (M26, false),
            (Directorio, true),
            (Syndicate, true)
        ]
    );
    // The human reads each due Edition in turn.
    while editions.due() {
        editions.open_next();
        editions.put_away();
    }
    let edition = editions
        .latest_first()
        .find(|e| e.report.faction == Syndicate)
        .expect("an Edition of Syndicate's action");
    assert!(
        edition
            .report
            .articles
            .iter()
            .any(|a| a.title == "Government gives Syndicate 2 Resources"),
        "{:?}",
        edition.report.articles
    );

    let mut event = Session::open(&copy, None).unwrap();
    act_without_launder(&mut event, "back-to-choice");
    act_without_launder(&mut event, "event:shaded");
    let shaded = event.game().observe();
    assert_eq!(shaded.resources[Syndicate.index()], 17);
    assert_eq!(shaded.resources[Government.index()], 4);
}

fn played(path: &Path, actions: &[&str]) -> Session {
    let mut session = Session::create_seeded(path, 5).unwrap();
    for action in actions {
        act_without_launder(&mut session, action);
    }
    session
}

/// Next-card Eligibility in faction order (Government, 26July, Directorio, Syndicate).
fn eligible_next(view: &Observation) -> Vec<(Faction, bool)> {
    next_card(view)
        .into_iter()
        .map(|(f, e, _)| (f, e))
        .collect()
}

/// Opens `open` for Syndicate, builds a closed Casino in Havana (Government Controls
/// it, R 1.7, 3.3.5) for 5, finishes, and returns the settled view after checking the
/// box and the Resources paid.
fn construct_havana(session: &mut Session, open: &str, recorded: SequenceBox) -> Observation {
    let menu = session.game().observe();
    assert_eq!(menu.owner, Syndicate);
    let before = menu.resources[Syndicate.index()];
    act_without_launder(session, open);
    act_without_launder(session, "construct:havana:place");
    act_without_launder(session, "end-construct");
    let settled = session.game().observe();
    assert_eq!(settled.resources[Syndicate.index()], before - 5);
    assert_eq!(
        casinos(&settled, "havana").1,
        casinos(&menu, "havana").1 + 1
    );
    assert_eq!(settled.eligibility.syndicate_box, Some(recorded));
    settled
}

/// K8: Limited Construct after 26July's Terror with Kidnap (Operation + Special
/// Activity) and two Passes settles with 26July and Syndicate Ineligible (R 2.3.7).
#[test]
fn a_limited_construct_after_kidnap_settles_with_both_executors_ineligible() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kidnap-limited.json");
    let mut session = played(
        &path,
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "directorio:pass",
            "government:pass",
        ],
    );
    let settled = construct_havana(
        &mut session,
        "syndicate:limited-operation",
        SequenceBox::LimitedOperation,
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, false),
            (Directorio, true),
            (Syndicate, false)
        ]
    );
}

/// K8: Limited Construct after 26July's paid Rally (Operation Only) and two Passes.
#[test]
fn a_limited_construct_after_26july_s_rally_settles_the_card() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rally-limited.json");
    let ask = format!("ask:{}:1", Syndicate.index());
    let mut session = played(
        &path,
        &[
            "rally",
            "transfer",
            &ask,
            "authorize:1",
            "paid-rally:sierra-maestra:place:4",
            "paid-rally:finish",
            "directorio:pass",
            "government:pass",
        ],
    );
    let settled = construct_havana(
        &mut session,
        "syndicate:limited-operation",
        SequenceBox::LimitedOperation,
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, false),
            (Directorio, true),
            (Syndicate, false)
        ]
    );
}

/// K8: after 26July Passes, Directorio's 1st Eligible Rally (Operation Only) and
/// Government's 2nd Eligible Pass hand Syndicate the 2nd Eligible role (R 2.3.3), with
/// Pass or a Limited Operation; Limited Construct settles with 26July Eligible.
#[test]
fn a_limited_construct_after_directorio_s_rally_settles_the_card() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("directorio-rally-limited.json");
    let mut session = played(
        &path,
        &[
            "pass",
            "directorio:rally",
            "paid-rally:camaguey-province:place:1",
            "paid-rally:finish",
            "government:pass",
        ],
    );
    let menu = session.game().observe();
    assert!(ids(&menu).iter().all(|a| !a.starts_with("event:")));
    let pass = offered(&menu, "syndicate:pass");
    assert!(
        pass.on_commit()
            .iter()
            .any(|i| i.text.contains("Syndicate Resources 15 → 16")),
        "{:?}",
        pass.on_commit()
    );
    let settled = construct_havana(
        &mut session,
        "syndicate:limited-operation",
        SequenceBox::LimitedOperation,
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, true),
            (Directorio, false),
            (Syndicate, false)
        ]
    );
}

/// K8: after 26July Passes and Directorio executes the unshaded Event as 1st Eligible,
/// Government Passes and Syndicate's Construct (not Limited) records the Operation +
/// Special Activity box (local policy) and settles with Directorio and Syndicate
/// Ineligible.
#[test]
fn a_construct_after_directorio_s_event_records_the_after_event_box() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("directorio-event-construct.json");
    let mut session = played(
        &path,
        &[
            "pass",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
            "government:pass",
        ],
    );
    let settled = construct_havana(
        &mut session,
        "syndicate:construct",
        SequenceBox::OperationWithSpecialActivity,
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, true),
            (Directorio, false),
            (Syndicate, false)
        ]
    );
}

/// K8: after 26July and Directorio Pass and Government executes the unshaded Event as
/// 1st Eligible, Syndicate's Construct records the after-Event box and settles with
/// Government and Syndicate Ineligible.
#[test]
fn a_construct_after_government_s_event_records_the_after_event_box() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("government-event-construct.json");
    let mut session = played(
        &path,
        &[
            "pass",
            "directorio:pass",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
        ],
    );
    let settled = construct_havana(
        &mut session,
        "syndicate:construct",
        SequenceBox::OperationWithSpecialActivity,
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, false),
            (M26, true),
            (Directorio, true),
            (Syndicate, false)
        ]
    );
}

/// K8 (unshaded Event route, Profit unused): after 26July's unshaded Event and two
/// Passes, Syndicate chooses Construct with Profit, builds in Havana and finishes
/// without using Profit (R 4.1 makes the Special Activity optional); the after-Event
/// box is recorded and the card settles with 26July and Syndicate Ineligible.
#[test]
fn construct_with_profit_finishes_with_profit_unused_after_the_unshaded_event() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("unshaded-profit-unused.json");
    let mut session = played(
        &path,
        &[
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
            "directorio:pass",
            "government:pass",
        ],
    );
    let menu = session.game().observe();
    assert!(offered(&menu, "syndicate:construct-profit").supported);
    let settled = construct_havana(
        &mut session,
        "syndicate:construct-profit",
        SequenceBox::OperationWithSpecialActivity,
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, false),
            (Directorio, true),
            (Syndicate, false)
        ]
    );
    let cash: u8 = settled
        .spaces
        .iter()
        .flat_map(|s| s.cash.iter().map(|c| c.cash))
        .sum();
    assert_eq!(cash, 0, "Profit placed no Cash");
}

/// K8: while Syndicate's request waits on Government, Back withdraws it and moves
/// nothing (R 1.5.1). On a copy saved while it waits, Government declines after a
/// reopen: nothing moves and Back stays offered.
#[test]
fn back_withdraws_a_pending_request_and_a_declined_one_moves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pending.json");
    let mut session = after_terror_and_two_passes(&path);
    let menu = session.game().observe();
    act_without_launder(&mut session, "syndicate:limited-operation");
    act_without_launder(&mut session, "transfer");
    act_without_launder(&mut session, &format!("ask:{}:2", Government.index()));
    let pending = session.game().observe();
    assert_eq!(pending.owner, Government);
    let copy = dir.path().join("pending-copy.json");
    std::fs::copy(&path, &copy).unwrap();

    assert_eq!(offered(&pending, "back-to-choice").owner, Syndicate);
    act_without_launder(&mut session, "back-to-choice");
    let back = session.game().observe();
    assert_eq!(back.transfer, None);
    assert_eq!(back.resources, menu.resources);
    assert_eq!(back.owner, Syndicate);
    assert_eq!(ids(&back), ids(&menu));

    let mut declined = reopen(&copy);
    assert_eq!(declined.game().observe(), pending);
    act_without_launder(&mut declined, "decline");
    let refused = declined.game().observe();
    assert_eq!(refused.resources, menu.resources);
    assert_eq!(refused.owner, Syndicate);
    assert!(offered(&refused, "back-to-choice").supported);
}

/// K8: an agent's Profit Close reaches the human through an Edition. The human plays
/// Government; Syndicate (an agent) closes La Habana's Casino with Profit (+3, 15 →
/// 18, R 4.5.1), constructs in Las Villas and finishes; Government's due Edition
/// reports that Construct and its Close.
#[test]
fn an_edition_reports_syndicate_s_profit_close_to_the_human_playing_government() {
    use cuba_libre_unfolded::editions::Editions;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profit-close-edition.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    let plays = [true, false, false, false];
    let mut editions = Editions::from(&session.game().observe());
    for action in [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:construct-profit",
        "profit",
        "profit:side:close",
        "profit:close:la-habana:casino:1",
        "profit:commit",
        "construct:las-villas:place",
        "end-construct",
    ] {
        let view = session.game().observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view.choices.iter().find(|c| c.id == id).unwrap().owner;
        act_without_launder(&mut session, action);
        editions.decided(
            &session.game().observe(),
            owner,
            |revision| session.reports_since(revision),
            plays,
        );
    }
    assert!(session.game().observe().eligibility.next_card.is_some());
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
    assert_eq!(titles, ["Profit", "Construct in Las Villas"]);
    let profit = &edition.report.articles[0].lines;
    assert!(profit.iter().any(|l| l.contains("La Habana")), "{profit:?}");
}
