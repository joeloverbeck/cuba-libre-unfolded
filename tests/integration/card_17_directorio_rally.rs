//! #523: Directorio's paid Rally on *Alberto Bayo* (card 17) in every role its Sequence
//! of Play allows (R 1.5.1, 2.3.4–2.3.7, 3.1, 3.3.1).
//!
//! Independent expectations from the March 2019 Living Rules and the prepared opening:
//! - Opening Resources (Government, 26July, Directorio, Syndicate): 6, 0, 5, 15.
//! - R 3.3.1: Directorio Rallies only in Neutral or Passive Cities and Provinces, paying
//!   1 Resource per space. Without a Base there it places 1 Available Guerrilla.
//!   Camagüey Province (Passive Opposition, one Directorio Guerrilla, no Base) and
//!   Matanzas (Passive Opposition, empty) each take one Guerrilla. Havana and Pinar del
//!   Río (Active Support), Sierra Maestra (Active Opposition) and the Economic Centers
//!   are excluded.
//! - R 2.3.4: after the 1st Eligible's Operation the 2nd Eligible may take a Limited
//!   Operation, and the Event too after an Operation with a Special Activity; after the
//!   1st Eligible's Event, an Operation. R 2.3.5: a Limited Operation is in just one
//!   space. R 2.3.7: an executed Operation or Event leaves its faction Ineligible.
use super::persistence::act;
use cuba_libre_unfolded::{
    CardActionKind, EligibilityReason, Faction, Kind, Observation, Operation, SequenceBox, State,
    reports::Action, save::Session,
};
use std::{fs, path::Path};
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

const CAMAGUEY: &str = "camaguey-province";
const MATANZAS: &str = "matanzas";
const LIMITED: &str = "directorio:limited-operation";

fn refuse(session: &mut Session, path: &Path, faction: Faction, revision: u64, action: &str) {
    let before = session.observe();
    let bytes = fs::read(path).unwrap();
    let previous = fs::read(previous_path(path)).ok();
    let refused = session.submit(faction, revision, &format!("{revision}:{action}"));
    assert!(
        refused.is_err(),
        "{faction:?} `{action}` at {revision} must be refused"
    );
    assert_eq!(session.observe(), before);
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert_eq!(fs::read(previous_path(path)).ok(), previous);
}

fn refusal(session: &mut Session, action: &str) -> String {
    let view = session.observe();
    let revision = view.revision;
    session
        .submit(view.owner, revision, &format!("{revision}:{action}"))
        .expect_err("refused")
        .to_string()
}

fn choice<'a>(view: &'a Observation, action: &str) -> &'a cuba_libre_unfolded::Choice {
    view.choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| panic!("`{action}` not listed"))
}

fn offered(view: &Observation, action: &str) -> bool {
    view.choices
        .iter()
        .any(|c| c.action() == action && c.supported)
}

fn guerrillas_in(view: &Observation, space: &str, faction: Faction) -> u8 {
    view.spaces
        .iter()
        .find(|s| s.id == space)
        .unwrap()
        .pieces
        .iter()
        .filter(|g| g.faction == faction && g.kind == Kind::Guerrilla)
        .map(|g| g.count)
        .sum()
}

fn underground_in(view: &Observation, space: &str, faction: Faction) -> u8 {
    view.spaces
        .iter()
        .find(|s| s.id == space)
        .unwrap()
        .pieces
        .iter()
        .filter(|g| {
            g.faction == faction && g.kind == Kind::Guerrilla && g.state == State::Underground
        })
        .map(|g| g.count)
        .sum()
}

fn reason(view: &Observation, space: &str) -> String {
    view.space_reasons
        .iter()
        .find(|r| r.space == space)
        .unwrap_or_else(|| panic!("no reason for {space}"))
        .reason
        .clone()
}

fn place(space: &str, n: u8) -> String {
    format!("paid-rally:{space}:place:{n}")
}

fn eligible_next(view: &Observation) -> Vec<(Faction, bool)> {
    view.eligibility
        .next_card
        .as_ref()
        .expect("settled")
        .iter()
        .map(|r| (r.faction, r.eligible))
        .collect()
}

/// #522's worked case up to Directorio's decision: 26July Rallies in Sierra Maestra,
/// funded by 1 from Syndicate, and finishes.
fn after_m26_rally(session: &mut Session) {
    for action in [
        "rally",
        "transfer",
        &format!("ask:{}:1", Syndicate.index()),
        "authorize:1",
        &place("sierra-maestra", 4),
        "paid-rally:finish",
    ] {
        act(session, action);
    }
}

/// The spec's second worked case: after 26July's Rally, Directorio's Limited Rally in
/// Camagüey Province pays 1 (5 → 4) and places one Guerrilla. A second space is
/// refused without mutation, Finish records Limited Operation, and the card settles
/// once with 26July and Directorio Ineligible. Pact of Caracas then opens with Government
/// 1st Eligible, where this build stops (#545). Stale and wrong-seat submissions and
/// reopening run along the way.
#[test]
fn limited_rally_in_camaguey_after_m26_rally_settles_and_advances_to_pact() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-limited-rally.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    after_m26_rally(&mut session);

    // The 2nd Eligible menu: Pass, the playable Limited Rally and the other Limited
    // Operations for inspection; no Event after Operation Only.
    let menu = session.observe();
    assert_eq!(menu.owner, Directorio);
    assert_eq!(menu.resources, [6, 0, 5, 14]);
    let rows: Vec<_> = menu
        .choices
        .iter()
        .map(|c| (c.action(), c.label.as_str(), c.supported))
        .collect();
    assert_eq!(
        rows,
        [
            ("directorio:pass", "Pass · +1 Resource (5 → 6)", true),
            (LIMITED, "Rally · Limited Operation", true),
            ("directorio:march", "March · Limited Operation", true),
            ("directorio:attack", "Attack · Limited Operation", true),
            ("directorio:terror", "Terror · Limited Operation", true),
        ]
    );
    assert!(
        choice(&menu, "directorio:march")
            .explanation
            .contains("one final destination")
    );
    refuse(&mut session, &path, M26, menu.revision, LIMITED);
    refuse(&mut session, &path, Directorio, menu.revision - 1, LIMITED);
    refuse(
        &mut session,
        &path,
        Directorio,
        menu.revision,
        "event:shaded",
    );

    // Choosing Limited Rally commits nothing, and Back returns to the menu.
    act(&mut session, LIMITED);
    let open = session.observe();
    assert_eq!(open.owner, Directorio);
    assert_eq!(open.executing, Some(Directorio));
    assert_eq!(open.operation, "Directorio executes Limited Rally");
    assert_eq!(open.resources, menu.resources);
    assert!(offered(&open, "back-to-choice"));
    // A Limited Rally's Back cites R 2.3.5, as Limited Assault's and Limited
    // Construct's do (repair C of #521).
    assert_eq!(
        choice(&open, "back-to-choice").rule,
        "R 2.3.5 · local policy"
    );
    let finish = choice(&open, "paid-rally:finish");
    assert!(!finish.supported);
    assert!(
        finish
            .explanation
            .contains("Pay for one space on the map before finishing Limited Rally")
    );
    refuse(
        &mut session,
        &path,
        Directorio,
        open.revision,
        "paid-rally:finish",
    );
    // Neutral or Passive spaces only, each with its live reason.
    for (space, why) in [
        ("havana", "Active Support blocks Rally."),
        ("sierra-maestra", "Active Opposition blocks Rally."),
        ("ec-pinar-la-habana", "No Rally in economic centers."),
        (CAMAGUEY, "Rally costs 1 Resource (R 3.3.1)."),
        (MATANZAS, "Rally costs 1 Resource (R 3.3.1)."),
    ] {
        assert_eq!(reason(&open, space), why, "{space}");
    }
    act(&mut session, "back-to-choice");
    let back = session.observe();
    let rows_of = |view: &Observation| {
        view.choices
            .iter()
            .map(|c| (c.action().to_owned(), c.label.clone(), c.supported))
            .collect::<Vec<_>>()
    };
    assert_eq!(rows_of(&back), rows_of(&menu));
    assert_eq!(back.resources, menu.resources);
    assert_eq!(back.eligibility.card_actions, menu.eligibility.card_actions);

    act(&mut session, LIMITED);
    let open = session.observe();
    assert_eq!(Session::open(&path, None).unwrap().observe(), open);
    let before = guerrillas_in(&open, CAMAGUEY, Directorio);
    act(&mut session, &place(CAMAGUEY, 1));
    let paid = session.observe();
    assert_eq!(paid.resources, [6, 0, 4, 14], "pays 1 (5 → 4)");
    assert_eq!(guerrillas_in(&paid, CAMAGUEY, Directorio), before + 1);
    assert_eq!(underground_in(&paid, CAMAGUEY, Directorio), before + 1);
    assert!(
        !offered(&paid, "back-to-choice"),
        "the payment is an effect"
    );
    assert!(
        paid.choices.iter().all(|c| c.space().is_none()),
        "Limited Rally offers no further space"
    );
    assert_eq!(reason(&paid, CAMAGUEY), "Rally paid here (R 3.1).");
    assert_eq!(reason(&paid, MATANZAS), "Limited Rally: 1 space (R 2.3.5).");
    let second = refusal(&mut session, &place(MATANZAS, 1));
    assert!(
        second.contains("Limited Rally pays in just one space"),
        "{second}"
    );
    refuse(
        &mut session,
        &path,
        Directorio,
        paid.revision,
        &place(MATANZAS, 1),
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), paid);

    let finish = choice(&paid, "paid-rally:finish");
    assert!(finish.supported);
    assert!(
        finish
            .explanation
            .contains("Record Limited Operation after paying in Camagüey Province")
    );
    act(&mut session, "paid-rally:finish");
    let settled = session.observe();
    assert_eq!(settled.resources, [6, 0, 4, 14], "no Pass income");
    let actions: Vec<_> = settled
        .eligibility
        .card_actions
        .iter()
        .map(|a| (a.faction, a.kind))
        .collect();
    assert_eq!(
        actions,
        [
            (M26, CardActionKind::OperationOnly(Operation::Rally)),
            (
                Directorio,
                CardActionKind::LimitedOperation(Operation::Rally)
            ),
        ]
    );
    assert_eq!(
        settled.eligibility.directorio_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, false),
            (Directorio, false),
            (Syndicate, true)
        ]
    );
    let directorio = settled
        .eligibility
        .next_card
        .as_ref()
        .unwrap()
        .iter()
        .find(|r| r.faction == Directorio)
        .unwrap();
    assert_eq!(directorio.reason, EligibilityReason::ExecutedRally);
    assert_eq!(settled.operation, "Card 17 ended: Eligibility adjusted");
    refuse(
        &mut session,
        &path,
        Directorio,
        settled.revision,
        "paid-rally:finish",
    );

    // 26July's completed Rally keeps its attribution beside Directorio's.
    let reports = session.reports();
    for faction in [M26, Directorio] {
        let report = reports.iter().rev().find(|r| r.faction == faction).unwrap();
        assert_eq!(report.action, Action::PaidRally, "{faction:?}");
        assert!(report.complete, "{faction:?}");
    }
    assert_eq!(
        reports
            .iter()
            .rev()
            .find(|r| r.faction == Directorio)
            .unwrap()
            .recorded,
        Some("Limited Operation")
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), settled);
    // Government is 1st Eligible on a board this build has not played on card 18:
    // the advance stops at its opening decision (#545).
    let opening =
        super::card_17_advance::advance_to_pact(&mut session, &path, &[Government, Syndicate]);
    assert_eq!(opening.resources, settled.resources);
}

/// After 26July Passes, Directorio Rallies as 1st Eligible in two spaces, records
/// Operation Only and hands Government the 2nd Eligible decision; two Passes settle the
/// card. A Finish before a paid space is refused (#563).
#[test]
fn first_eligible_rally_after_m26_passes_hands_government_the_limited_decision() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-directorio-first.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "pass");
    let menu = session.observe();
    assert_eq!(menu.owner, Directorio);
    assert_eq!(menu.resources, [6, 1, 5, 15]);
    let rally = choice(&menu, "directorio:rally");
    assert!(rally.supported, "{}", rally.explanation);
    assert!(rally.explanation.contains("recorded as Operation Only"));
    assert!(!offered(&menu, LIMITED));

    act(&mut session, "directorio:rally");
    let open = session.observe();
    assert_eq!(open.operation, "Directorio executes Rally");
    assert!(offered(&open, "back-to-choice"));
    // A Rally that is not Limited goes back by #284's transfer policy (R 1.5.1).
    assert_eq!(
        choice(&open, "back-to-choice").rule,
        "R 1.5.1 · local policy"
    );
    act(&mut session, &place(CAMAGUEY, 1));
    let one = session.observe();
    assert!(
        offered(&one, &place(MATANZAS, 1)),
        "a Rally, not a Limited Rally, takes more spaces"
    );
    refuse(
        &mut session,
        &path,
        Directorio,
        one.revision,
        &place(CAMAGUEY, 1),
    );
    act(&mut session, &place(MATANZAS, 1));
    let two = session.observe();
    assert_eq!(two.resources, [6, 1, 3, 15]);
    assert_eq!(guerrillas_in(&two, MATANZAS, Directorio), 1);
    let finish = choice(&two, "paid-rally:finish");
    assert!(
        finish
            .explanation
            .contains("Government can Pass or choose a Limited Operation"),
        "{}",
        finish.explanation
    );
    act(&mut session, "paid-rally:finish");
    let handoff = session.observe();
    assert_eq!(handoff.owner, Government);
    assert_eq!(handoff.operation, "Rally ended: Operation Only recorded");
    assert_eq!(
        handoff.eligibility.directorio_box,
        Some(SequenceBox::OperationOnly)
    );
    let next = handoff.next.as_ref().unwrap();
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Government, "2nd Eligible")
    );
    assert_eq!(next.options, ["Pass", "Limited Operation"]);
    assert!(offered(&handoff, "government:pass"));
    assert!(!offered(&handoff, "event:shaded"));
    refuse(
        &mut session,
        &path,
        Directorio,
        handoff.revision,
        "government:pass",
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), handoff);
    act(&mut session, "government:pass");
    act(&mut session, "syndicate:pass");
    let settled = session.observe();
    // Government Passes for 3 (R 2.3.3), Syndicate for 1.
    assert_eq!(settled.resources, [9, 1, 3, 16]);
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, true),
            (Directorio, false),
            (Syndicate, true)
        ]
    );
    // 26July, Government and Syndicate Passed: 26July opens Pact of Caracas (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path, &[M26, Government, Syndicate]);

    // An unpaid Finish is refused (R 2.3.4, 3.1, 4.1; #563): the match is unchanged,
    // and Back returns to Directorio's 1st Eligible choice.
    let path = dir.path().join("card-17-directorio-unpaid.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "pass");
    let menu = session.observe();
    act(&mut session, "directorio:rally");
    let open = session.observe();
    let finish = choice(&open, "paid-rally:finish");
    assert!(!finish.supported, "{}", finish.explanation);
    assert!(
        finish
            .explanation
            .starts_with("Pay for a space on the map before finishing Rally"),
        "{}",
        finish.explanation
    );
    assert_eq!(finish.remedies, ["Pay for one Rally space"]);
    refuse(
        &mut session,
        &path,
        Directorio,
        open.revision,
        "paid-rally:finish",
    );
    assert_eq!(session.observe(), open);
    act(&mut session, "back-to-choice");
    let back = session.observe();
    assert_eq!(back.owner, Directorio);
    assert_eq!(back.resources, menu.resources);
}

/// After 26July's shaded Event, Directorio's Rally (not Limited Rally) in two spaces pays 2 (5 → 3),
/// is recorded in the Operation + Special Activity box under the extended local policy,
/// and settles the card once.
#[test]
fn rally_after_the_event_records_the_box_policy_and_settles_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-directorio-after-event.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "event:shaded");
    act(&mut session, "resolve-shaded");
    let menu = session.observe();
    assert_eq!(menu.owner, Directorio);
    let start = menu.resources;
    assert_eq!(start[Directorio.index()], 5);
    let rally = choice(&menu, "directorio:rally");
    assert!(rally.supported);
    assert!(
        rally
            .explanation
            .contains("Operation + Special Activity box")
    );
    assert!(!offered(&menu, "event:unshaded"), "no second Event");

    act(&mut session, "directorio:rally");
    // As 2nd Eligible after the Event, an unpaid Finish is refused with nothing changed
    // (R 2.3.4, 3.1, 4.1; #563).
    let open = session.observe();
    assert_eq!(
        choice(&open, "paid-rally:finish").remedies,
        ["Pay for one Rally space"]
    );
    refuse(
        &mut session,
        &path,
        Directorio,
        open.revision,
        "paid-rally:finish",
    );
    act(&mut session, &place(CAMAGUEY, 1));
    act(&mut session, &place(MATANZAS, 1));
    let paid = session.observe();
    assert_eq!(paid.resources[Directorio.index()], 3, "pays 2 (5 → 3)");
    let finish = choice(&paid, "paid-rally:finish");
    assert!(
        finish
            .explanation
            .contains("Operation + Special Activity box"),
        "{}",
        finish.explanation
    );
    act(&mut session, "paid-rally:finish");
    let settled = session.observe();
    assert_eq!(
        settled.eligibility.card_actions[1].kind,
        CardActionKind::OperationWithSpecialActivity {
            operation: Operation::Rally,
            special_activity: None,
        }
    );
    assert_eq!(settled.resources[Directorio.index()], 3);
    let directorio = settled
        .eligibility
        .next_card
        .as_ref()
        .unwrap()
        .iter()
        .find(|r| r.faction == Directorio)
        .unwrap();
    assert!(!directorio.eligible);
    refuse(
        &mut session,
        &path,
        Government,
        settled.revision,
        "government:pass",
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), settled);
    // The Event leaves 26July Ineligible through card 18 and Directorio executed Rally:
    // Government opens Pact of Caracas, where this build stops (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path, &[Government, Syndicate]);
}

/// Limited Rally after 26July's Terror: beside the Event after Terror with Kidnap, alone
/// after Terror without it.
#[test]
fn limited_rally_follows_terror_with_or_without_kidnap() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-kidnap.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
    ] {
        act(&mut session, action);
    }
    let menu = session.observe();
    assert_eq!(menu.owner, Directorio);
    let ids: Vec<_> = menu
        .choices
        .iter()
        .filter(|c| c.supported)
        .map(|c| c.action())
        .collect();
    assert_eq!(
        ids,
        [
            "directorio:pass",
            "event:unshaded",
            "event:shaded",
            LIMITED,
            "directorio:march",
            "directorio:attack",
            "directorio:terror"
        ]
    );
    act(&mut session, LIMITED);
    act(&mut session, &place(CAMAGUEY, 1));
    act(&mut session, "paid-rally:finish");
    let settled = session.observe();
    assert_eq!(
        settled.eligibility.directorio_box,
        Some(SequenceBox::LimitedOperation)
    );
    // Terror with Kidnap, but Directorio Rallied instead of executing the Event:
    // Government is 1st Eligible on a board this build has not played on card 18, so
    // the advance stops at its opening decision (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path, &[Government, Syndicate]);

    let path = dir.path().join("card-17-zero-terror.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "terror");
    // End Terror follows a resolved space (#563): Syndicate funds Oriente's.
    for action in [
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente",
        "end-terror",
    ] {
        act(&mut session, action);
    }
    let menu = session.observe();
    let ids: Vec<_> = menu
        .choices
        .iter()
        .filter(|c| c.supported)
        .map(|c| c.action())
        .collect();
    assert_eq!(
        ids,
        [
            "directorio:pass",
            LIMITED,
            "directorio:march",
            "directorio:attack",
            "directorio:terror"
        ]
    );
    act(&mut session, LIMITED);
    act(&mut session, &place(CAMAGUEY, 1));
    act(&mut session, "paid-rally:finish");
    assert_eq!(
        session.observe().eligibility.directorio_box,
        Some(SequenceBox::LimitedOperation)
    );
    // Terror without Kidnap: the same two actors leave Government 1st Eligible and
    // Syndicate 2nd, and the advance stops at Government's decision (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path, &[Government, Syndicate]);
}

/// Limited Construct's policies at a cost of 1: with no Resource, Directorio may go
/// back or request one; removal waits for the Resource; any nonzero authorization moves
/// at once and commits nothing, so Back stays offered and Directorio may still give the
/// Resource away (R 1.5.1; #530).
#[test]
fn limited_rally_funding_back_and_giving_follow_the_limited_construct_policies() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-limited-funding.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    // Directorio gives 26July all 5 of its Resources during 26July's Rally.
    for action in [
        "rally",
        "transfer",
        &format!("ask:{}:5", Directorio.index()),
        "authorize:5",
        &place("sierra-maestra", 4),
        "paid-rally:finish",
    ] {
        act(&mut session, action);
    }
    act(&mut session, LIMITED);
    let broke = session.observe();
    assert_eq!(broke.resources, [6, 4, 0, 15]);
    assert!(!offered(&broke, &place(CAMAGUEY, 1)));
    assert_eq!(
        choice(&broke, &place(CAMAGUEY, 1)).remedies,
        ["Request a Resource transfer"]
    );
    let remove = choice(&broke, "remove");
    assert!(!remove.supported);
    assert!(
        remove
            .explanation
            .contains("Limited Rally needs 1 Directorio Resource")
    );
    assert!(!offered(&broke, "paid-rally:finish"));
    assert!(offered(&broke, "back-to-choice"));

    // A request and its decline commit nothing; going back is still open.
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:2", Syndicate.index()));
    act(&mut session, "decline");
    assert!(offered(&session.observe(), "back-to-choice"));
    // A partial authorization of 1 of 2 moves at once and funds the payment.
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:2", Syndicate.index()));
    let asked = session.observe();
    assert!(offered(&asked, "authorize:1"));
    assert_eq!(
        choice(&asked, "back-to-choice").rule,
        "R 2.3.5 · local policy"
    );
    act(&mut session, "authorize:1");
    let funded = session.observe();
    assert_eq!(funded.resources, [6, 4, 1, 14]);
    // The transfer commits nothing: Back stays offered (R 1.5.1; #530).
    assert!(offered(&funded, "back-to-choice"));
    assert!(!funded.effected);
    assert!(offered(&funded, &place(CAMAGUEY, 1)));
    assert!(offered(&funded, "remove"));
    // Reopened from a copy of this save, Directorio goes back and Passes: it keeps
    // Syndicate's Resource and gains its Pass Resource, 1 + 1 = 2 (R 2.3.3), and
    // Syndicate stays at 14.
    let copy = dir.path().join("card-17-limited-back.json");
    std::fs::copy(&path, &copy).unwrap();
    let mut back = Session::open(&copy, None).unwrap();
    assert_eq!(back.observe(), funded);
    act(&mut back, "back-to-choice");
    assert_eq!(back.observe().resources, [6, 4, 1, 14]);
    act(&mut back, "directorio:pass");
    assert_eq!(back.observe().resources, [6, 4, 2, 14]);
    assert!(
        back.reports()
            .iter()
            .flat_map(|r| &r.articles)
            .any(|a| a.title == "Syndicate gives Directorio 1 Resource"),
        "a Resource transfer is never erased"
    );

    // Before its first Operation effect, Directorio may give its one Resource away: no
    // reserve holds it, since the transfer would not commit the Limited Rally (#530).
    act(&mut session, "transfer");
    let giving = session.observe();
    assert!(offered(&giving, &format!("give:{}:1", Government.index())));
    act(&mut session, "back");
    act(&mut session, &place(CAMAGUEY, 1));
    let paid = session.observe();
    assert_eq!(paid.resources, [6, 4, 0, 14]);
    assert_eq!(Session::open(&path, None).unwrap().observe(), paid);
    act(&mut session, "paid-rally:finish");
    assert_eq!(
        session.observe().eligibility.directorio_box,
        Some(SequenceBox::LimitedOperation)
    );
}

/// #530's review (X5, X6): after 26July's Rally funded by Syndicate (6, 0, 5, 14),
/// Directorio opens its Limited Rally and gives Government 2 (Directorio 5 → 3,
/// Government 6 → 8). Back stays offered. Reopened, Directorio goes back and Passes
/// for 3 + 1 = 4 (R 2.3.3); Government, the next Eligible, is 2nd Eligible. Government
/// and Syndicate Pass (+3, +1), and the card settles with only 26July Ineligible
/// (R 2.3.7).
#[test]
fn limited_rally_goes_back_after_an_outgoing_transfer_and_passes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-limited-give.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    after_m26_rally(&mut session);
    act(&mut session, LIMITED);
    assert_eq!(session.observe().resources, [6, 0, 5, 14]);
    act(&mut session, "transfer");
    act(&mut session, &format!("give:{}:2", Government.index()));
    let given = session.observe();
    assert_eq!(given.resources, [8, 0, 3, 14]);
    assert!(!given.effected);
    assert!(offered(&given, "back-to-choice"));
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), given);
    act(&mut session, "back-to-choice");
    act(&mut session, "directorio:pass");
    let passed = session.observe();
    assert_eq!(passed.resources, [8, 0, 4, 14]);
    assert_eq!(passed.owner, Government);
    act(&mut session, "government:pass");
    act(&mut session, "syndicate:pass");
    let settled = session.observe();
    assert_eq!(settled.resources, [11, 0, 4, 15]);
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, false),
            (Directorio, true),
            (Syndicate, true)
        ]
    );
    assert!(
        session
            .reports()
            .iter()
            .flat_map(|r| &r.articles)
            .any(|a| a.title == "Directorio gives Government 2 Resources")
    );
}

fn played(path: &Path, actions: &[&str]) -> Session {
    let mut session = Session::create_seeded(path, 5).unwrap();
    for action in actions {
        act(&mut session, action);
    }
    session
}

fn supported(view: &Observation) -> Vec<String> {
    view.choices
        .iter()
        .filter(|c| c.supported)
        .map(|c| c.action().to_owned())
        .collect()
}

/// J8: after 26July's Terror in Santiago without Kidnap (Operation Only, funded by 1
/// from Syndicate), Directorio
/// may Pass or take Limited Rally (R 2.3.4); Limited Rally in Camagüey Province pays 1
/// (5 → 4), places one Guerrilla and settles the card with 26July and Directorio
/// Ineligible (R 2.3.7).
#[test]
fn limited_rally_after_terror_without_kidnap_pays_one_space_and_settles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("terror-limited-rally.json");
    let ask = format!("ask:{}:1", Syndicate.index());
    let mut session = played(
        &path,
        &[
            "terror",
            "transfer",
            &ask,
            "authorize:1",
            "terror:santiago",
            "end-terror",
        ],
    );
    let menu = session.observe();
    assert_eq!(menu.owner, Directorio);
    assert_eq!(
        supported(&menu),
        [
            "directorio:pass",
            LIMITED,
            "directorio:march",
            "directorio:attack",
            "directorio:terror"
        ]
    );
    let before = guerrillas_in(&menu, CAMAGUEY, Directorio);
    act(&mut session, LIMITED);
    act(&mut session, &place(CAMAGUEY, 1));
    let paid = session.observe();
    assert_eq!(paid.resources[Directorio.index()], 4);
    assert_eq!(guerrillas_in(&paid, CAMAGUEY, Directorio), before + 1);
    act(&mut session, "paid-rally:finish");
    let settled = session.observe();
    assert_eq!(
        settled.eligibility.directorio_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, false),
            (Directorio, false),
            (Syndicate, true)
        ]
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), settled);
}

/// J8 (either Event text): after 26July's unshaded Event (its free Rally in Sierra
/// Maestra), Directorio's Rally is not Limited: two spaces pay 2 (5 → 3), the
/// Operation + Special Activity box is recorded (local policy) and the card settles
/// with 26July and Directorio Ineligible.
#[test]
fn rally_after_the_unshaded_event_pays_two_spaces_and_settles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("unshaded-rally.json");
    let mut session = played(
        &path,
        &[
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
        ],
    );
    let menu = session.observe();
    assert_eq!(menu.owner, Directorio);
    assert!(offered(&menu, "directorio:rally"));
    act(&mut session, "directorio:rally");
    act(&mut session, &place(CAMAGUEY, 1));
    act(&mut session, &place(MATANZAS, 1));
    assert_eq!(session.observe().resources[Directorio.index()], 3);
    act(&mut session, "paid-rally:finish");
    let settled = session.observe();
    assert_eq!(
        settled.eligibility.directorio_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(
        eligible_next(&settled),
        [
            (Government, true),
            (M26, false),
            (Directorio, false),
            (Syndicate, true)
        ]
    );
}

/// J8: after 26July's shaded Event, Directorio's Rally cannot finish with no space
/// (R 2.3.4, 3.1, 4.1; #563, replacing #523's zero-space extension). Back is offered;
/// one paid space then records the Operation + Special Activity box and settles.
#[test]
fn after_the_event_a_rally_settles_only_after_a_paid_space() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("unpaid-after-event.json");
    let mut session = played(
        &path,
        &["event:shaded", "resolve-shaded", "directorio:rally"],
    );
    let open = session.observe();
    assert!(!offered(&open, "paid-rally:finish"));
    assert!(offered(&open, "back-to-choice"));
    let pay = open
        .choices
        .iter()
        .find(|c| c.supported && c.action().starts_with("paid-rally:") && c.space().is_some())
        .expect("a payable Rally space")
        .action()
        .to_owned();
    act(&mut session, &pay);
    act(&mut session, "paid-rally:finish");
    let settled = session.observe();
    assert_eq!(
        settled.resources[Directorio.index()],
        open.resources[Directorio.index()] - 1
    );
    assert_eq!(
        settled.eligibility.directorio_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert!(settled.eligibility.next_card.is_some());
}

/// J8 (Back taken): from Directorio's 1st Eligible Rally, Back returns to the same
/// menu with nothing changed.
#[test]
fn back_from_the_1st_eligible_rally_returns_to_the_same_menu() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("first-back.json");
    let mut session = played(&path, &["pass"]);
    let menu = session.observe();
    act(&mut session, "directorio:rally");
    act(&mut session, "back-to-choice");
    let back = session.observe();
    assert_eq!(back.owner, Directorio);
    assert_eq!(back.resources, menu.resources);
    assert_eq!(back.spaces, menu.spaces);
    assert_eq!(supported(&back), supported(&menu));
}

/// J8 and #531's M4: Directorio's Rally as 2nd Eligible after 26July's shaded Event,
/// with an outgoing transfer of 2 to Government and then Back: the transfer stays
/// (R 1.5.1; #531), the menu returns, and Directorio's Pass gives +1 (3 → 4, R 2.3.3)
/// and hands the 2nd Eligible role to Government.
#[test]
fn back_from_the_rally_after_the_event_keeps_a_transfer_and_passes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("after-event-back.json");
    let mut session = played(&path, &["event:shaded", "resolve-shaded"]);
    let menu = session.observe();
    assert_eq!(menu.owner, Directorio);
    assert_eq!(menu.resources[Directorio.index()], 5);
    let government = menu.resources[Government.index()];
    act(&mut session, "directorio:rally");
    act(&mut session, "transfer");
    act(&mut session, &format!("give:{}:2", Government.index()));
    let given = session.observe();
    assert_eq!(given.resources[Directorio.index()], 3);
    assert_eq!(given.resources[Government.index()], government + 2);
    assert!(offered(&given, "back-to-choice"));
    assert_eq!(Session::open(&path, None).unwrap().observe(), given);
    act(&mut session, "back-to-choice");
    let back = session.observe();
    assert_eq!(back.resources, given.resources);
    assert_eq!(back.owner, Directorio);
    assert_eq!(supported(&back), supported(&menu));
    let pass = choice(&back, "directorio:pass");
    assert!(
        pass.on_commit()
            .iter()
            .any(|i| i.text.contains("Directorio Resources 3 → 4")),
        "Directorio's card-17 Pass lists its commit: {:?}",
        pass.on_commit()
    );
    act(&mut session, "directorio:pass");
    let passed = session.observe();
    assert_eq!(passed.resources[Directorio.index()], 4);
    assert_eq!(passed.owner, Government);
    assert_eq!(passed.eligibility.second, Some(Government));
}

/// J8: a request pending on Syndicate survives a reopen; going back withdraws it and
/// moves nothing. On a copy saved while it waits, Syndicate authorizes after a reopen
/// and Directorio receives 1 (5 → 6).
#[test]
fn a_pending_request_reopens_and_back_withdraws_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pending.json");
    let ask = format!("ask:{}:1", Syndicate.index());
    let mut session = played(&path, &["pass", "directorio:rally", "transfer", &ask]);
    let pending = session.observe();
    assert_eq!(pending.owner, Syndicate);
    let copy = dir.path().join("pending-copy.json");
    fs::copy(&path, &copy).unwrap();
    let mut session_again = Session::open(&path, None).unwrap();
    assert_eq!(session_again.observe(), pending);
    drop(session_again);

    let back = choice(&pending, "back-to-choice");
    assert_eq!(back.owner, Directorio);
    assert_eq!(back.rule, "R 1.5.1 · local policy");
    act(&mut session, "back-to-choice");
    let withdrawn = session.observe();
    assert_eq!(withdrawn.transfer, None);
    assert_eq!(withdrawn.resources, pending.resources);
    assert_eq!(withdrawn.owner, Directorio);

    session_again = Session::open(&copy, None).unwrap();
    act(&mut session_again, "authorize:1");
    let funded = session_again.observe();
    assert_eq!(funded.owner, Directorio);
    assert_eq!(funded.resources[Directorio.index()], 6);
    assert_eq!(funded.resources[Syndicate.index()], 14);
}

/// J8 and #531's M1: no card-17 position in the explored graph offers Directorio a
/// Base exchange or a flip in its Rally. Derivation: a flip needs a Directorio Base in
/// the space and the opening has none; an exchange needs two Directorio Guerrillas in a
/// Neutral or Passive space (R 3.3.1), and only Havana (Active Support) holds two. No
/// card-17 decision before Directorio's Rally places a Directorio Guerrilla (its free
/// Rally from the unshaded Event needs a Base) or shifts Havana. The graph is pruned
/// (see `explore.rs`), so this checks the derivation on the positions it holds.
#[test]
fn no_card_17_position_offers_directorio_a_base_exchange_or_flip() {
    let mut rallies = 0;
    for crate::explore::Explored { start, nodes } in crate::explore::explored().iter() {
        rallies += crate::explore::parallel_chunks(
            nodes,
            || 0usize,
            |count, _, node| {
                if node.current_card != 17 || node.executing != Some(Directorio) {
                    return;
                }
                let v = node.game.observe();
                for c in &v.choices {
                    let a = c.action();
                    if let Some(rest) = a.strip_prefix("paid-rally:") {
                        *count += 1;
                        let parts: Vec<_> = rest.split(':').collect();
                        assert!(
                            !matches!(parts.get(1), Some(&"base" | &"flip")),
                            "{start}: Directorio offered `{a}`"
                        );
                    }
                }
            },
        )
        .into_iter()
        .sum::<usize>();
    }
    assert!(rallies > 0, "the graph reaches Directorio's Rally");
}
