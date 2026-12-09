//! #524: Government's Assault on *Alberto Bayo* (card 17) in every role card 17's
//! Sequence of Play gives it (R 2.3.2–2.3.7, 3.1, 3.2.4, 6.3.1).
//!
//! Independent expectations from the March 2019 Living Rules and the prepared opening:
//! - Card 17's order is 26July, Directorio, Government, Syndicate. Opening Resources
//!   (Government, 26July, Directorio, Syndicate) are 6, 0, 5, 15; Pass gives +1 to an
//!   Insurgent or Syndicate (R 2.3.3).
//! - Assault costs the US Alliance level's amount per space, 2 at Firm (R 3.2.4, 6.3.1).
//!   Each Troop removes 1 Active Guerrilla; in a City each Police also removes 1 enemy
//!   piece, Bases last, and Underground Guerrillas are never removed (R 3.2.4). An open
//!   Casino is closed in place rather than removed (R 1.4.5).
//! - Havana holds 6 Troops, 4 Police, 2 Underground Directorio Guerrillas and an open
//!   Syndicate Casino with no Syndicate Guerrilla: its Police close the Casino, and both
//!   Directorio Guerrillas stay. Santiago de Cuba holds 2 Troops, 1 Police and 2
//!   Underground 26July Guerrillas: Assault there removes nothing until Terror
//!   Activates one, and then removes only that one.
//! - R 2.3.4: after the 1st Eligible's Operation Only the 2nd Eligible may Pass or take
//!   a Limited Operation, one space with no Special Activity (R 2.3.5); after its Event,
//!   an Operation. R 2.3.7: an executing faction becomes Ineligible.
use cuba_libre_unfolded::{
    CardEndEligibility, Choice, EligibilityReason, Faction, Kind, Observation, SequenceBox, State,
    faction_seats::Stands, reports::Action, save::Session,
};
use std::path::Path;

use Faction::{Directorio, Government, M26, Syndicate};

fn act(session: &mut Session, action: &str) {
    let view = session.game().observe();
    let id = format!("{}:{action}", view.revision);
    let owner = view
        .choices
        .iter()
        .find(|choice| choice.id == id)
        .unwrap_or_else(|| panic!("choice `{id}` not offered: {:?}", ids(&view)))
        .owner;
    session
        .submit(owner, view.revision, &id)
        .unwrap_or_else(|err| panic!("submitting `{id}` as {owner:?}: {err}"));
}

fn ids(view: &Observation) -> Vec<String> {
    view.choices.iter().map(|c| c.action().to_owned()).collect()
}

fn reopen(path: &Path) -> Session {
    Session::open(path, None).unwrap_or_else(|err| panic!("reopen {}: {err}", path.display()))
}

/// Submits `choice` as `owner` at `revision` and checks it is refused with the match,
/// its observation and its save unchanged.
fn refused(session: &mut Session, path: &Path, owner: Faction, revision: u64, choice: &str) {
    let before = session.game().observe();
    let bytes = std::fs::read(path).unwrap();
    assert!(
        session.submit(owner, revision, choice).is_err(),
        "expected refusal for {owner:?} at rev {revision} choice `{choice}`"
    );
    assert_eq!(session.game().observe(), before);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

fn count(view: &Observation, space: &str, faction: Faction, kind: Kind, state: State) -> u8 {
    view.spaces
        .iter()
        .find(|s| s.id == space)
        .unwrap()
        .pieces
        .iter()
        .filter(|p| p.faction == faction && p.kind == kind && p.state == state)
        .map(|p| p.count)
        .sum()
}

fn offered<'a>(view: &'a Observation, action: &str) -> &'a Choice {
    view.choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| panic!("`{action}` is offered: {:?}", ids(view)))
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

/// Worked case: 26July and Directorio Pass, and Government Assaults Havana as 1st
/// Eligible. It pays 2 (6 → 4), its Police close Syndicate's Casino and Directorio's two
/// Underground Guerrillas stay; Santiago is choosable but quiet. Finish records
/// Operation Only, Syndicate is 2nd Eligible with Pass or a Limited Operation, and its
/// Pass settles the card with Government Ineligible, at the build boundary.
#[test]
fn a_1st_eligible_havana_assault_closes_the_casino_and_hands_syndicate_its_limited_options() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("havana.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");

    let menu = session.game().observe();
    assert_eq!(menu.resources, [6, 1, 6, 15]);
    assert_eq!(menu.owner, Government);
    let assault = offered(&menu, "government:assault");
    assert!(assault.supported);
    assert_eq!(assault.label, "Assault · Operation Only");
    assert!(
        assault
            .explanation
            .ends_with("Syndicate then decides as 2nd Eligible (R 2.3.4)."),
        "{}",
        assault.explanation
    );
    // The other Operations and the Special Activities stay inspection-only.
    for other in [
        "government:train",
        "government:sweep",
        "government:air-strike",
    ] {
        assert!(!offered(&menu, other).supported, "{other}");
    }

    act(&mut session, "government:assault");
    let open = session.game().observe();
    assert_eq!(open.executing, Some(Government));
    assert_eq!(open.owner, Government);
    assert_eq!(open.operation, "Government executes Assault");
    // Santiago is choosable and quiet: its one plan removes nothing.
    let santiago: Vec<_> = open
        .choices
        .iter()
        .filter(|c| c.site.as_ref().is_some_and(|site| site.space == "santiago"))
        .collect();
    assert_eq!(santiago.len(), 1);
    assert_eq!(santiago[0].action(), "assault:santiago:none");
    assert!(santiago[0].supported);
    assert!(!santiago[0].site.as_ref().unwrap().effect);
    // Wrong-seat and stale submissions change nothing.
    let pay = format!("{}:assault:havana:syndicate", open.revision);
    refused(&mut session, &path, Syndicate, open.revision, &pay);
    refused(&mut session, &path, Government, open.revision - 1, &pay);

    act(&mut session, "assault:havana:syndicate");
    let paid = session.game().observe();
    assert_eq!(paid.resources, [4, 1, 6, 15]);
    assert_eq!(
        count(&paid, "havana", Syndicate, Kind::Casino, State::Open),
        0
    );
    assert_eq!(
        count(&paid, "havana", Syndicate, Kind::Casino, State::Closed),
        1
    );
    assert_eq!(
        count(
            &paid,
            "havana",
            Directorio,
            Kind::Guerrilla,
            State::Underground
        ),
        2
    );
    assert_eq!(paid.assault_paid.len(), 1);
    // An Assault, not a Limited Assault, may continue in another space.
    assert!(offered(&paid, "assault:santiago:none").supported);
    assert_eq!(reopen(&path).game().observe(), paid);

    let finish = offered(&paid, "end-assault");
    assert!(finish.supported);
    assert!(
        finish.explanation.ends_with(
            "Finish to record Operation Only and give Syndicate Pass or Limited Operation as 2nd Eligible (R 2.3.4)."
        ),
        "{}",
        finish.explanation
    );
    act(&mut session, "end-assault");
    let handed = session.game().observe();
    assert_eq!(
        handed.eligibility.government_box,
        Some(SequenceBox::OperationOnly)
    );
    let next = handed.next.clone().expect("Syndicate decides next");
    assert_eq!(
        (next.faction, next.role.as_str(), next.options.clone()),
        (
            Syndicate,
            "2nd Eligible",
            vec!["Pass".to_owned(), "Limited Operation".to_owned()]
        )
    );
    assert_eq!(handed.owner, Syndicate);
    assert_eq!(
        handed.operation,
        "Operation Only recorded. Syndicate is 2nd Eligible"
    );
    assert!(offered(&handed, "syndicate:pass").supported);
    assert!(
        !handed
            .choices
            .iter()
            .any(|c| c.action().starts_with("assault:"))
    );

    act(&mut session, "syndicate:pass");
    let settled = session.game().observe();
    assert_eq!(settled.resources, [4, 1, 6, 16]);
    assert_eq!(
        next_card(&settled),
        [
            (Government, false, EligibilityReason::ExecutedAssault),
            (M26, true, EligibilityReason::Passed),
            (Directorio, true, EligibilityReason::Passed),
            (Syndicate, true, EligibilityReason::Passed),
        ]
    );
    // This settled position is not one the build continues from.
    assert!(settled.choices.is_empty());
    assert_eq!(Stands::of(session.game()), Stands::BuildEnds);
    assert_eq!(reopen(&path).game().observe(), settled);

    let reports = session.reports();
    let assault = reports
        .iter()
        .find(|r| r.faction == Government)
        .expect("Government's Assault is reported");
    assert_eq!(
        (
            assault.action,
            assault.role,
            assault.recorded,
            assault.complete
        ),
        (
            Action::Assault,
            "1st Eligible",
            Some("Operation Only"),
            true
        )
    );
}

/// The zero-space Government Assault policy extended to card 17: Finish with no paid
/// space records Operation Only, pays nothing and earns no Pass income, and Syndicate
/// becomes 2nd Eligible.
#[test]
fn a_zero_space_1st_eligible_assault_records_operation_only() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("zero.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in ["pass", "directorio:pass", "government:assault"] {
        act(&mut session, action);
    }
    let open = session.game().observe();
    let finish = offered(&open, "end-assault");
    assert!(finish.supported);
    assert!(
        finish.explanation.starts_with(
            "No spaces selected. A zero-space Assault costs nothing and earns no Pass Resources (local policy)."
        ),
        "{}",
        finish.explanation
    );
    act(&mut session, "end-assault");
    let handed = session.game().observe();
    assert_eq!(handed.resources, [6, 1, 6, 15]);
    assert_eq!(
        handed.eligibility.government_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(handed.next.as_ref().map(|n| n.faction), Some(Syndicate));
    assert_eq!(reopen(&path).game().observe(), handed);
}

/// 26July executes Terror alone in Santiago, funded by Syndicate's transfer, and
/// Directorio Passes: Government is 2nd Eligible after an Operation Only.
fn after_terror_in_santiago(path: &Path) -> Session {
    let mut session = Session::create_seeded(path, 5).unwrap();
    for action in [
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
    ] {
        act(&mut session, action);
    }
    session
}

/// Worked case: after 26July's Terror in Santiago and Directorio's Pass, Government's
/// Limited Assault in Santiago pays 2 and removes the Activated Guerrilla; the
/// Underground one stays. It needs exactly one paid space: Finish is refused before
/// it, a second space is refused after it, and the card settles once.
#[test]
fn a_limited_assault_in_santiago_removes_only_the_activated_guerrilla() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("limited.json");
    let mut session = after_terror_in_santiago(&path);

    let menu = session.game().observe();
    assert_eq!(menu.owner, Government);
    assert_eq!(menu.resources, [6, 0, 6, 14]);
    assert_eq!(
        count(&menu, "santiago", M26, Kind::Guerrilla, State::Active),
        1
    );
    // The concrete playable Limited Assault, with the other Limited Operations
    // listed for inspection and no Event (R 2.3.4).
    let rows: Vec<_> = menu
        .choices
        .iter()
        .map(|c| (c.action().to_owned(), c.label.clone(), c.supported))
        .collect();
    assert_eq!(rows[0].0, "government:pass");
    assert_eq!(
        rows[1..],
        [
            (
                "government:train".to_owned(),
                "Train · Limited Operation".to_owned(),
                false
            ),
            (
                "government:garrison".to_owned(),
                "Garrison · Limited Operation".to_owned(),
                false
            ),
            (
                "government:sweep".to_owned(),
                "Sweep · Limited Operation".to_owned(),
                false
            ),
            (
                "government:assault".to_owned(),
                "Limited Operation · Assault".to_owned(),
                true
            ),
        ]
    );

    act(&mut session, "government:assault");
    let open = session.game().observe();
    let finish = offered(&open, "end-assault");
    assert!(!finish.supported);
    assert!(
        finish.explanation.starts_with(
            "Pay for one space on the map before finishing Limited Assault (R 2.3.5)."
        ),
        "{}",
        finish.explanation
    );
    refused(
        &mut session,
        &path,
        Government,
        open.revision,
        &format!("{}:end-assault", open.revision),
    );
    assert!(offered(&open, "back-to-choice").supported);
    assert!(open.next.is_none());

    act(&mut session, "assault:santiago:26july");
    let paid = session.game().observe();
    assert_eq!(paid.resources, [4, 0, 6, 14]);
    assert_eq!(
        count(&paid, "santiago", M26, Kind::Guerrilla, State::Active),
        0
    );
    assert_eq!(
        count(&paid, "santiago", M26, Kind::Guerrilla, State::Underground),
        1
    );
    // One space only, and Back is gone once an effect has committed.
    assert!(
        !paid
            .choices
            .iter()
            .any(|c| c.action().starts_with("assault:"))
    );
    assert!(!paid.choices.iter().any(|c| c.action() == "back-to-choice"));
    refused(
        &mut session,
        &path,
        Government,
        paid.revision,
        &format!("{}:assault:havana:syndicate", paid.revision),
    );
    assert_eq!(reopen(&path).game().observe(), paid);

    act(&mut session, "end-assault");
    let settled = session.game().observe();
    assert_eq!(
        settled.eligibility.government_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(settled.next, None);
    assert_eq!(
        next_card(&settled),
        [
            (Government, false, EligibilityReason::ExecutedAssault),
            (M26, false, EligibilityReason::ExecutedOperation),
            (Directorio, true, EligibilityReason::Passed),
            (Syndicate, true, EligibilityReason::NoOperationOrEvent),
        ]
    );
    assert!(settled.choices.is_empty());
    assert_eq!(reopen(&path).game().observe(), settled);
    let assault = session
        .reports()
        .into_iter()
        .find(|r| r.faction == Government)
        .expect("Government's Limited Assault is reported");
    assert_eq!(
        (assault.action, assault.role, assault.recorded),
        (Action::Assault, "2nd Eligible", Some("Limited Operation"))
    );
}

/// Leaving Limited Construct, extended to Limited Assault: before the first committed
/// effect Government may go back to its action choice, and nothing has changed; a
/// nonzero Resource transfer commits the attempt. While the one space is owed,
/// Government keeps the Assault's cost.
#[test]
fn a_limited_assault_goes_back_only_before_its_first_effect() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("back.json");
    let mut session = after_terror_in_santiago(&path);
    let menu = session.game().observe();

    act(&mut session, "government:assault");
    act(&mut session, "back-to-choice");
    let back = session.game().observe();
    assert_eq!(back.resources, menu.resources);
    assert_eq!(back.spaces, menu.spaces);
    assert_eq!(ids(&back), ids(&menu));
    assert_eq!(back.owner, Government);

    act(&mut session, "government:assault");
    act(&mut session, "transfer");
    let modal = session.game().observe();
    // Government may give at most 4 of its 6: 2 stay for the owed space.
    let give = |n: u8| format!("give:{}:{n}", Syndicate.index());
    assert!(offered(&modal, &give(4)).supported);
    assert!(!modal.choices.iter().any(|c| c.action() == give(5)));
    act(&mut session, &give(1));
    let given = session.game().observe();
    assert_eq!(given.resources, [5, 0, 6, 15]);
    assert!(!given.choices.iter().any(|c| c.action() == "back-to-choice"));
    assert_eq!(reopen(&path).game().observe(), given);
}

/// Leaving Limited Construct's "A nonzero Resource transfer commits the attempt and
/// stands", extended to Limited Assault: a short incoming transfer commits the attempt
/// even when Government still cannot pay for a space, so Back closes and the Resources
/// stay. Government then holds 1 of the 2 its space costs (R 3.2.4, 6.3.1), and its exit
/// is a zero-space Finish (local policy), which records the Limited Operation and makes
/// Government Ineligible (R 2.3.7).
///
/// 26July asks Government for all 6 and passes them to Directorio, ends Terror without a
/// space (Operation Only) and Directorio Passes (+1). The save is taken while
/// Government's request to Directorio awaits its reply; the reopened match takes the
/// pending reply and Finish, and the recovery record holds the exact pre-Finish save.
#[test]
fn a_short_incoming_transfer_commits_a_limited_assault_and_a_zero_space_finish_exits() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("short.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "terror",
        "transfer",
        "ask:0:6",
        "authorize:6",
        "transfer",
        "give:2:6",
        "end-terror",
        "directorio:pass",
        "government:assault",
        "transfer",
        "ask:2:1",
    ] {
        act(&mut session, action);
    }
    let pending = session.game().observe();
    assert_eq!(pending.resources, [0, 0, 12, 15]);
    assert_eq!(pending.owner, Directorio);
    drop(session);

    let mut session = reopen(&path);
    assert_eq!(session.game().observe(), pending);
    act(&mut session, "authorize:1");
    let short = session.game().observe();
    assert_eq!(short.resources, [1, 0, 11, 15]);
    assert_eq!(short.owner, Government);
    assert!(short.effected, "the nonzero transfer is the first effect");
    assert!(
        !short.choices.iter().any(|c| c.action() == "back-to-choice"),
        "the transfer stands, so Back is closed: {:?}",
        ids(&short)
    );
    // No space is payable at 1 Resource.
    assert!(
        short
            .choices
            .iter()
            .filter(|c| c.action().starts_with("assault:"))
            .all(|c| !c.supported)
    );
    let finish = offered(&short, "end-assault");
    assert!(finish.supported, "{:?}", finish.explanation);
    let preview = finish.preview.as_ref().unwrap();
    assert_eq!(preview.records, Some(SequenceBox::LimitedOperation));
    assert_eq!(preview.next, None);

    let before_finish = std::fs::read(&path).unwrap();
    act(&mut session, "end-assault");
    let settled = session.game().observe();
    assert_eq!(settled.resources, [1, 0, 11, 15]);
    assert_eq!(
        settled.eligibility.government_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(settled.next, None);
    assert_eq!(
        next_card(&settled),
        [
            (Government, false, EligibilityReason::ExecutedAssault),
            (M26, false, EligibilityReason::ExecutedOperation),
            (Directorio, true, EligibilityReason::Passed),
            (Syndicate, true, EligibilityReason::NoOperationOrEvent),
        ]
    );
    assert_eq!(reopen(&path).game().observe(), settled);
    assert_eq!(
        std::fs::read(unfolded_record_replacement::previous_path(&path)).unwrap(),
        before_finish
    );
}

/// After 26July's Event and Directorio's Pass, Government is 2nd Eligible with a full
/// Assault (R 2.3.4): two spaces, recorded in the Operation + Special Activity box (the
/// box policy extended to card 17), and the card settles once.
#[test]
fn a_2nd_eligible_assault_after_the_event_takes_two_spaces_and_settles_the_card_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("after-event.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in ["event:shaded", "resolve-shaded", "directorio:pass"] {
        act(&mut session, action);
    }
    let menu = session.game().observe();
    assert_eq!(menu.owner, Government);
    let assault = offered(&menu, "government:assault");
    assert!(assault.supported);
    assert_eq!(assault.label, "Assault · without a Special Activity");
    let before = menu.resources[Government.index()];

    act(&mut session, "government:assault");
    act(&mut session, "assault:havana:syndicate");
    act(&mut session, "assault:santiago:none");
    let paid = session.game().observe();
    assert_eq!(paid.resources[Government.index()], before - 4);
    assert_eq!(paid.assault_paid.len(), 2);
    act(&mut session, "end-assault");
    let settled = session.game().observe();
    assert_eq!(
        settled.eligibility.government_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert!(settled.eligibility.next_card.is_some());
    assert_eq!(settled.next, None);
    assert!(settled.choices.is_empty());
    assert_eq!(reopen(&path).game().observe(), settled);
}

/// After Terror with Kidnap (Operation + Special Activity) and Directorio's Pass,
/// Government's menu offers Pass, either Event text and Limited Assault (R 2.3.4), so
/// Back's explanation names all of them and Back returns to exactly that menu.
#[test]
fn back_from_a_limited_assault_after_kidnap_names_the_event_texts_it_returns_to() {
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
    ] {
        act(&mut session, action);
    }
    let menu = session.game().observe();
    assert_eq!(menu.owner, Government);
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
            "government:pass",
            "event:unshaded",
            "event:shaded",
            "government:assault"
        ]
    );
    act(&mut session, "government:assault");
    let back = offered(&session.game().observe(), "back-to-choice").clone();
    assert!(
        back.explanation
            .contains("Government may choose Pass, either Event text or Limited Assault"),
        "{}",
        back.explanation
    );
    act(&mut session, "back-to-choice");
    let returned = session.game().observe();
    assert_eq!(supported(&returned), supported(&menu));
    assert_eq!(returned.owner, Government);
}
