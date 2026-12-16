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
    reports::Action, save::Session,
};
use std::path::Path;
use unfolded_record_replacement::previous_path;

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

/// The open Assault's empty Finish: offered, refused while no space is executed, and
/// submitting it changes nothing (R 2.3.4, 3.1, 4.1; owner's decision of 2026-12-11,
/// #563).
fn empty_finish_refused(session: &mut Session, path: &Path) {
    let open = session.game().observe();
    let finish = offered(&open, "end-assault");
    assert!(!finish.supported, "{}", finish.explanation);
    assert!(
        finish
            .explanation
            .starts_with("Pay for a space on the map before finishing Assault"),
        "{}",
        finish.explanation
    );
    assert!(
        !finish.explanation.contains("zero-space"),
        "{}",
        finish.explanation
    );
    refused(
        session,
        path,
        Government,
        open.revision,
        &format!("{}:end-assault", open.revision),
    );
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
/// Pass settles the card with Government Ineligible; the advance opens Pact of Caracas,
/// where this build stops (#545).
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
    // The Special Activities stay inspection-only.
    for other in [
        "government:transport",
        "government:air-strike",
        "government:reprisal",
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
    // 26July, Directorio and Syndicate Passed: 26July opens Pact of Caracas (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path, &[M26, Directorio, Syndicate]);
}

/// Government's 1st Eligible Assault on card 17 cannot finish before a paid space
/// (R 2.3.4, 3.1, 4.1; developer clarification, #563): the refused Finish changes
/// nothing, Back is offered, and Government may Pass instead.
#[test]
fn an_empty_1st_eligible_assault_is_refused_and_government_may_go_back_and_pass() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in ["pass", "directorio:pass"] {
        act(&mut session, action);
    }
    let menu = session.game().observe();
    act(&mut session, "government:assault");
    let open = session.game().observe();
    assert_eq!(open.resources, [6, 1, 6, 15]);
    empty_finish_refused(&mut session, &path);
    assert_eq!(
        offered(&open, "end-assault").remedies,
        ["Pay for one space"],
        "Government holds 6 and a space costs 2"
    );
    // Before its first effect Government may go back to the same action choice.
    let back = offered(&open, "back-to-choice");
    assert!(back.supported, "{}", back.explanation);
    assert_eq!(back.owner, Government);
    act(&mut session, "back-to-choice");
    let returned = session.game().observe();
    assert_eq!(returned.resources, menu.resources);
    assert_eq!(returned.owner, Government);
    assert_eq!(ids(&returned), ids(&menu));
    // Passing instead earns Government's +3 and leaves it Eligible (R 2.3.3);
    // Syndicate becomes 1st Eligible.
    act(&mut session, "government:pass");
    let passed = session.game().observe();
    assert_eq!(passed.resources, [9, 1, 6, 15]);
    assert_eq!(passed.eligibility.government_box, Some(SequenceBox::Pass));
    assert_eq!(passed.owner, Syndicate);
    assert_eq!(reopen(&path).game().observe(), passed);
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
                true
            ),
            (
                "government:garrison".to_owned(),
                "Garrison · Limited Operation".to_owned(),
                true
            ),
            (
                "government:sweep".to_owned(),
                "Sweep · Limited Operation".to_owned(),
                true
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
    // Directorio Passed and Syndicate did not act: Directorio opens Pact of Caracas.
    super::card_17_advance::advance_to_pact(&mut session, &path, &[Directorio, Syndicate]);
}

/// Leaving Limited Construct, extended to Limited Assault, under the owner's decision of
/// 2026-12-10 (#530): Government may go back until its first Operation effect, a paid
/// space or a removal. A Resource transfer is not one: from Government's 6 it may give 5
/// to Syndicate with no reserve (R 1.5.1), leaving 1 of the 2 a space costs (R 6.3.1),
/// and Back stays offered. A removal commits the attempt, after which outgoing transfers
/// keep the 2 the owed space costs.
#[test]
fn a_limited_assault_goes_back_until_its_first_operation_effect() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("back.json");
    let mut session = after_terror_in_santiago(&path);
    let menu = session.game().observe();
    assert_eq!(menu.resources[Government.index()], 6);

    act(&mut session, "government:assault");
    act(&mut session, "back-to-choice");
    let back = session.game().observe();
    assert_eq!(back.resources, menu.resources);
    assert_eq!(back.spaces, menu.spaces);
    assert_eq!(ids(&back), ids(&menu));
    assert_eq!(back.owner, Government);

    let mut removing = after_terror_in_santiago(&dir.path().join("remove.json"));
    act(&mut session, "government:assault");
    act(&mut session, "transfer");
    let modal = session.game().observe();
    let give = |n: u8| format!("give:{}:{n}", Syndicate.index());
    assert!(offered(&modal, &give(6)).supported);
    act(&mut session, &give(5));
    let given = session.game().observe();
    let mut expected = menu.resources;
    expected[Government.index()] -= 5;
    expected[Syndicate.index()] += 5;
    assert_eq!(given.resources, expected);
    assert!(!given.effected);
    assert!(!offered(&given, "end-assault").supported);
    assert!(offered(&given, "back-to-choice").supported);
    assert_eq!(reopen(&path).game().observe(), given);
    act(&mut session, "back-to-choice");
    assert_eq!(session.game().observe().resources, expected);

    // A removal is an Operation effect: Back closes, and the owed space keeps 2.
    act(&mut removing, "government:assault");
    act(&mut removing, "remove");
    let selecting = removing.game().observe();
    let piece = selecting
        .choices
        .iter()
        .find(|c| c.supported && c.action().starts_with("remove:") && c.action().ends_with(":1"))
        .map(|c| c.action().to_owned())
        .expect("a Government piece to remove");
    act(&mut removing, &piece);
    act(&mut removing, "done-removal");
    let removed = removing.game().observe();
    assert!(removed.effected);
    assert!(
        removed
            .choices
            .iter()
            .all(|c| c.action() != "back-to-choice")
    );
    act(&mut removing, "transfer");
    let terms = removing
        .game()
        .observe()
        .transfer_terms
        .into_iter()
        .find(|t| t.giver == Government && t.recipient == Syndicate)
        .unwrap();
    assert_eq!((terms.reserved, terms.limit), (2, 4));
}

/// The ticket's played case (#530): after 26July's Terror with Kidnap, Government
/// gives 26July its 3 remaining Resources, Directorio Passes, and Government, holding 0,
/// opens its Limited Assault. It asks Directorio for 2;
/// Directorio gives 1, which moves at once (R 1.5.1) and leaves Government below the 2 a
/// space costs (R 3.1, 6.3.1). Finish stays refused (R 2.3.5); Back stays offered.
/// Government goes back and Passes: 1 + 3 = 4 (R 2.3.3), and Directorio's Resources stay
/// reduced by 1. The save reopens while the request waits and after the reply.
#[test]
fn a_short_limited_assault_keeps_directorios_transfer_and_passes_for_four() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("short.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in ["terror", "kidnap", "kidnap:roll"] {
        act(&mut session, action);
    }
    // Seed 5's Kidnap leaves Government 3 of its 6.
    assert_eq!(session.game().observe().resources[Government.index()], 3);
    for action in [
        "transfer",
        "ask:0:3",
        "authorize:3",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
    ] {
        act(&mut session, action);
    }
    let menu = session.game().observe();
    assert_eq!(menu.owner, Government);
    assert_eq!(menu.resources[Government.index()], 0);
    let directorio = menu.resources[Directorio.index()];
    assert!(directorio >= 1);

    act(&mut session, "government:assault");
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:2", Directorio.index()));
    let pending = session.game().observe();
    assert_eq!(pending.owner, Directorio);
    drop(session);
    let mut session = reopen(&path);
    assert_eq!(session.game().observe(), pending);
    act(&mut session, "authorize:1");
    let short = session.game().observe();
    assert_eq!(short.resources[Government.index()], 1);
    assert_eq!(short.resources[Directorio.index()], directorio - 1);
    assert_eq!(short.owner, Government);
    assert!(!short.effected, "a transfer is not an Operation effect");
    let finish = offered(&short, "end-assault");
    assert!(!finish.supported, "{}", finish.explanation);
    assert!(
        short
            .choices
            .iter()
            .filter(|c| c.action().starts_with("assault:"))
            .all(|c| !c.supported)
    );
    let back = offered(&short, "back-to-choice");
    assert!(back.supported);
    assert!(
        back.explanation
            .contains("Resource transfers already made stay (R 1.5.1; #530, #531)"),
        "{}",
        back.explanation
    );
    assert_eq!(reopen(&path).game().observe(), short);

    act(&mut session, "back-to-choice");
    let returned = session.game().observe();
    assert_eq!(returned.owner, Government);
    assert_eq!(returned.executing, None);
    assert_eq!(returned.resources, short.resources);
    act(&mut session, "government:pass");
    let passed = session.game().observe();
    assert_eq!(passed.resources[Government.index()], 1 + 3);
    assert_eq!(passed.resources[Directorio.index()], directorio - 1);
    let told: Vec<String> = session
        .reports()
        .iter()
        .flat_map(|r| r.articles.iter().map(|a| a.title.clone()))
        .collect();
    assert!(
        told.iter()
            .any(|t| t == "Directorio gives Government 1 Resource"),
        "the Resource transfer is erased: {told:?}"
    );
    assert_eq!(reopen(&path).game().observe(), passed);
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
    assert_eq!(reopen(&path).game().observe(), settled);
    // The Event leaves 26July Ineligible through card 18 and Government executed
    // Assault: Directorio opens Pact of Caracas (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path, &[Directorio, Syndicate]);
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
            "government:train",
            "government:garrison",
            "government:sweep",
            "government:assault"
        ]
    );
    act(&mut session, "government:assault");
    let back = offered(&session.game().observe(), "back-to-choice").clone();
    assert!(
        back.explanation.contains(
            "Government may choose Pass, either Event text, Limited Train, Limited Garrison, Limited Sweep or Limited Assault"
        ),
        "{}",
        back.explanation
    );
    act(&mut session, "back-to-choice");
    let returned = session.game().observe();
    assert_eq!(supported(&returned), supported(&menu));
    assert_eq!(returned.owner, Government);
}

/// Plays `actions` from the seeded opening.
fn played(path: &Path, actions: &[&str]) -> Session {
    let mut session = Session::create_seeded(path, 5).unwrap();
    for action in actions {
        act(&mut session, action);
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

/// H6: after 26July's Terror with Kidnap (Operation + Special Activity) and
/// Directorio's Pass, Government's Limited Assault pays Santiago (3 → 1, R 3.2.4 at
/// Firm), removes the Guerrilla Terror Activated, and settles the card: the two
/// executing factions Ineligible, the passer and Syndicate Eligible (R 2.3.7).
#[test]
fn a_limited_assault_after_terror_with_kidnap_settles_with_both_executors_ineligible() {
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
        ],
    );
    let menu = session.game().observe();
    assert_eq!(menu.resources[Government.index()], 3);
    assert_eq!(
        offered(&menu, "government:assault").label,
        "Limited Operation · Assault"
    );
    act(&mut session, "government:assault");
    act(&mut session, "assault:santiago:26july");
    let paid = session.game().observe();
    assert_eq!(paid.resources[Government.index()], 1);
    assert_eq!(
        count(&paid, "santiago", M26, Kind::Guerrilla, State::Active),
        0
    );
    act(&mut session, "end-assault");
    let settled = session.game().observe();
    assert_eq!(
        settled.eligibility.government_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, false),
            (M26, false),
            (Directorio, true),
            (Syndicate, true)
        ]
    );
    assert_eq!(reopen(&path).game().observe(), settled);
}

/// H6: after 26July's paid Rally (Operation Only) and Directorio's Pass, Government's
/// Limited Assault closes Havana's Casino for 2 (6 → 4) and settles the card.
#[test]
fn a_limited_assault_after_26july_s_rally_closes_havana_s_casino_and_settles() {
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
        ],
    );
    let menu = session.game().observe();
    assert_eq!(menu.owner, Government);
    assert_eq!(
        offered(&menu, "government:assault").label,
        "Limited Operation · Assault"
    );
    act(&mut session, "government:assault");
    act(&mut session, "assault:havana:syndicate");
    assert_eq!(session.game().observe().resources[Government.index()], 4);
    act(&mut session, "end-assault");
    let settled = session.game().observe();
    assert_eq!(
        settled.eligibility.government_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, false),
            (M26, false),
            (Directorio, true),
            (Syndicate, true)
        ]
    );
}

/// J1: after 26July Passes, Directorio's 1st Eligible Rally (Operation Only) makes
/// Government 2nd Eligible with Pass or a Limited Operation (R 2.3.4); its Limited
/// Assault pays Havana and settles the card, 26July Eligible as a passer.
#[test]
fn directorio_s_rally_then_government_s_limited_assault_settles_the_card() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("directorio-then-assault.json");
    let mut session = played(
        &path,
        &[
            "pass",
            "directorio:rally",
            "paid-rally:camaguey-province:place:1",
            "paid-rally:finish",
        ],
    );
    let menu = session.game().observe();
    assert_eq!(menu.owner, Government);
    assert!(offered(&menu, "government:pass").supported);
    assert!(
        offered(&menu, "government:pass")
            .on_commit()
            .iter()
            .any(|i| i.text.contains("Government Resources 6 → 9")),
        "{:?}",
        offered(&menu, "government:pass").on_commit()
    );
    let assault = offered(&menu, "government:assault");
    assert!(assault.supported);
    assert_eq!(assault.label, "Limited Operation · Assault");
    assert!(ids(&menu).iter().all(|a| !a.starts_with("event:")));
    act(&mut session, "government:assault");
    act(&mut session, "assault:havana:syndicate");
    act(&mut session, "end-assault");
    let settled = session.game().observe();
    assert_eq!(
        settled.eligibility.government_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, false),
            (M26, true),
            (Directorio, false),
            (Syndicate, true)
        ]
    );
    assert_eq!(reopen(&path).game().observe(), settled);
}

/// H6: after 26July's unshaded Event (its free Rally in Sierra Maestra) and
/// Directorio's Pass, Government's Assault is not Limited: it pays two spaces (6 → 2),
/// records the Operation + Special Activity box (local policy) and settles the card
/// with 26July and Government Ineligible (R 2.3.7).
#[test]
fn an_assault_after_26july_s_unshaded_event_pays_two_spaces_and_settles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("unshaded-assault.json");
    let mut session = played(
        &path,
        &[
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
            "directorio:pass",
        ],
    );
    let menu = session.game().observe();
    assert_eq!(menu.owner, Government);
    assert_eq!(
        offered(&menu, "government:assault").label,
        "Assault · without a Special Activity"
    );
    act(&mut session, "government:assault");
    act(&mut session, "assault:havana:syndicate");
    act(&mut session, "assault:santiago:none");
    assert_eq!(session.game().observe().resources[Government.index()], 2);
    act(&mut session, "end-assault");
    let settled = session.game().observe();
    assert_eq!(
        settled.eligibility.government_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, false),
            (M26, false),
            (Directorio, true),
            (Syndicate, true)
        ]
    );
}

/// H6: after 26July Passes and Directorio executes the unshaded Event as 1st
/// Eligible, Government's Assault cannot finish with no space (R 2.3.4, 3.1, 4.1; #563):
/// the empty Finish is refused with nothing changed, and Back returns to the 2nd
/// Eligible choice, where Pass earns +3 and Syndicate becomes 2nd Eligible (R 2.3.3).
/// On a copy of the save, a paid Havana space (6 → 4) records the Operation + Special
/// Activity box and settles the card with Directorio and Government Ineligible and
/// 26July Eligible.
#[test]
fn after_directorio_s_event_an_assault_settles_only_after_a_paid_space() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("directorio-event-assault.json");
    let mut session = played(
        &path,
        &[
            "pass",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
            "government:assault",
        ],
    );
    let copy = dir.path().join("directorio-event-paid.json");
    std::fs::copy(&path, &copy).unwrap();
    let open = session.game().observe();
    assert_eq!(open.resources[Government.index()], 6);
    let expected = [
        (Government, false),
        (M26, true),
        (Directorio, false),
        (Syndicate, true),
    ];

    empty_finish_refused(&mut session, &path);
    act(&mut session, "back-to-choice");
    act(&mut session, "government:pass");
    let passed = session.game().observe();
    assert_eq!(passed.resources[Government.index()], 9, "Pass earns +3");
    assert_eq!(passed.eligibility.government_box, Some(SequenceBox::Pass));
    assert_eq!(passed.owner, Syndicate);

    let mut paid = reopen(&copy);
    act(&mut paid, "assault:havana:syndicate");
    act(&mut paid, "end-assault");
    let settled = paid.game().observe();
    assert_eq!(settled.resources[Government.index()], 4);
    assert_eq!(
        settled.eligibility.government_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(eligible_next(&settled), expected);
}

/// H6: Back while Government's request waits on the giver withdraws the request, moves
/// nothing (R 1.5.1) and returns to the same action choice.
#[test]
fn back_during_a_pending_request_withdraws_it_and_returns_to_the_menu() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pending-back.json");
    let mut session = after_terror_in_santiago(&path);
    let menu = session.game().observe();
    act(&mut session, "government:assault");
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:2", Directorio.index()));
    let pending = session.game().observe();
    assert_eq!(pending.owner, Directorio);
    let back = offered(&pending, "back-to-choice");
    assert!(back.supported);
    assert_eq!(back.owner, Government);
    act(&mut session, "back-to-choice");
    let returned = session.game().observe();
    assert_eq!(returned.transfer, None);
    assert_eq!(returned.resources, menu.resources);
    assert_eq!(returned.owner, Government);
    assert_eq!(ids(&returned), ids(&menu));
    assert_eq!(reopen(&path).game().observe(), returned);
}

/// Government's cubes in `space` that count for Assault there: Troops and Police
/// (R 3.2.4; Havana is a City, so Police count).
fn cubes(view: &Observation, space: &str) -> u8 {
    count(view, space, Government, Kind::Troops, State::Ordinary)
        + count(view, space, Government, Kind::Police, State::Ordinary)
}

/// An Assault plan the map offers in a space.
#[derive(Debug, PartialEq)]
struct Plan {
    action: String,
    supported: bool,
    /// Whether the plan would change a piece there (`Site::effect`).
    effect: bool,
}

impl Plan {
    fn new(action: &str, supported: bool, effect: bool) -> Self {
        Self {
            action: action.to_owned(),
            supported,
            effect,
        }
    }
}

/// The plans the map offers for an Assault in `space`.
fn plans(view: &Observation, space: &str) -> Vec<Plan> {
    view.choices
        .iter()
        .filter(|c| c.action().starts_with(&format!("assault:{space}:")))
        .map(|c| {
            let site = c
                .site
                .as_ref()
                .expect("an Assault plan is chosen on the map");
            Plan::new(c.action(), c.supported, site.effect)
        })
        .collect()
}

/// #526 coverage (a Voluntary removal that changes the plans offered in a space, R 1.4.1,
/// 3.2.4): during Government's 1st Eligible Assault, before any payment, Government
/// returns Havana's 6 Troops and 4 Police to Available. Havana stays a legal space (R
/// 3.2.4: any spaces) but quiet: its only plan removes nothing, and its Syndicate plan is
/// gone, so the open Casino stays open. Nothing is paid, and the removed cubes are counted
/// once in Available. Back is offered before the removal and closed by it (local policy,
/// #563); a removal closing a Limited Assault's Back is
/// `a_limited_assault_goes_back_until_its_first_operation_effect`. The save reopens to the
/// same position. Finish is refused until a space is paid (R 2.3.4, 3.1, 4.1; #563);
/// paying for quiet Havana executes Assault there with no effect, and Finish then
/// records Operation Only as 1st Eligible.
#[test]
fn removing_havana_s_cubes_during_the_assault_leaves_havana_quiet() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("removal.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:assault");

    let open = session.game().observe();
    assert_eq!(
        count(&open, "havana", Government, Kind::Troops, State::Ordinary),
        6
    );
    assert_eq!(
        count(&open, "havana", Government, Kind::Police, State::Ordinary),
        4
    );
    let havana_cubes = cubes(&open, "havana");
    assert!(offered(&open, "back-to-choice").supported);
    assert!(
        plans(&open, "havana").contains(&Plan::new("assault:havana:syndicate", true, true)),
        "{:?}",
        plans(&open, "havana")
    );
    let available = |view: &Observation| -> u8 {
        view.available
            .iter()
            .filter(|a| a.faction == Government && matches!(a.kind, Kind::Troops | Kind::Police))
            .map(|a| a.count)
            .sum()
    };
    let available_before = available(&open);

    act(&mut session, "remove");
    // Each choice returns that many cubes at once: take the largest offered. Every
    // removal returns at least one cube, so this ends.
    while cubes(&session.game().observe(), "havana") > 0 {
        let selecting = session.game().observe();
        let next = selecting
            .choices
            .iter()
            .filter(|c| {
                c.supported
                    && (c.action().starts_with("remove:havana:troops:")
                        || c.action().starts_with("remove:havana:police:"))
            })
            .max_by_key(|c| {
                c.action()
                    .rsplit(':')
                    .next()
                    .unwrap()
                    .parse::<u8>()
                    .unwrap()
            })
            .map(|c| c.action().to_owned())
            .expect("a removal is offered while Havana holds cubes");
        act(&mut session, &next);
    }
    act(&mut session, "done-removal");

    let removed = session.game().observe();
    assert_eq!(cubes(&removed, "havana"), 0, "{:?}", ids(&removed));
    assert_eq!(
        available(&removed),
        available_before + havana_cubes,
        "counted once"
    );
    assert_eq!(removed.resources, open.resources, "a removal costs nothing");
    assert!(removed.effected);
    assert!(!ids(&removed).iter().any(|id| id == "back-to-choice"));
    // Havana is still choosable, but no plan there changes a piece.
    let havana = plans(&removed, "havana");
    assert_eq!(
        havana,
        [Plan::new("assault:havana:none", true, false)],
        "{havana:?}"
    );
    assert_eq!(
        count(&removed, "havana", Syndicate, Kind::Casino, State::Open),
        1
    );
    assert_eq!(reopen(&path).game().observe(), removed);

    empty_finish_refused(&mut session, &path);
    act(&mut session, "assault:havana:none");
    act(&mut session, "end-assault");
    let handed = session.game().observe();
    assert_eq!(handed.owner, Syndicate);
    let mut paid = open.resources;
    paid[Government.index()] -= 2;
    assert_eq!(handed.resources, paid, "Havana's quiet space cost 2");
    assert_eq!(
        handed.eligibility.government_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(reopen(&path).game().observe(), handed);
}
