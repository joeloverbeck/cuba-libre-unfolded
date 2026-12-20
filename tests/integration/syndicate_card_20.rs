//! Syndicate's 2nd Eligible action on card 20 after The Twelve (#344): Pass hands the
//! role to Government, and Construct without a Special Activity ends the card. Every
//! position here is reached in play: the Havana tie returning one Directorio and one
//! Syndicate Guerrilla.
use super::persistence::{SPLIT, havana_tie};
use super::session::act;
use cuba_libre_unfolded::faction_seats::Stands;
use cuba_libre_unfolded::reports::Action;
use cuba_libre_unfolded::{
    EligibilityReason, Faction, Kind, Observation, SequenceBox, State, save::Session,
};
use std::path::Path;
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

/// The six Cities and Provinces Government or Syndicate controls on the played board.
const CONSTRUCT_SPACES: [&str; 6] = [
    "havana",
    "camaguey-city",
    "santiago",
    "pinar-del-rio",
    "la-habana",
    "las-villas",
];

fn syndicate_decision(path: &Path) -> Session {
    let mut session = havana_tie(path);
    act(&mut session, "event:shaded");
    act(&mut session, SPLIT);
    session
}

fn offered(view: &Observation) -> Vec<(&str, bool)> {
    view.choices
        .iter()
        .map(|c| (c.action(), c.supported))
        .collect()
}

fn choice<'a>(view: &'a Observation, action: &str) -> &'a cuba_libre_unfolded::Choice {
    view.choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| panic!("{action} is not offered"))
}

fn casinos(view: &Observation, space: &str) -> (u8, u8) {
    let here = view.spaces.iter().find(|s| s.id == space).unwrap();
    let count = |state| {
        here.pieces
            .iter()
            .filter(|p| p.kind == Kind::Casino && p.state == state)
            .map(|p| p.count)
            .sum()
    };
    (count(State::Open), count(State::Closed))
}

/// Refuses `id` as `owner` and checks that neither the match, its save nor its recovery
/// copy changed.
fn refused(session: &mut Session, path: &Path, owner: Faction, revision: u64, id: &str) -> String {
    let (view, saved) = (session.observe(), std::fs::read(path).unwrap());
    let previous = std::fs::read(previous_path(path)).ok();
    let reason = session.submit(owner, revision, id).unwrap_err().to_string();
    assert_eq!(session.observe(), view, "{id}");
    assert_eq!(std::fs::read(path).unwrap(), saved, "{id}");
    assert_eq!(std::fs::read(previous_path(path)).ok(), previous, "{id}");
    reason
}

#[test]
fn syndicate_may_pass_or_construct_and_the_rest_is_for_inspection() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("decision.json");
    let mut session = syndicate_decision(&path);
    let decision = session.observe();
    assert_eq!(decision.resources[Syndicate.index()], 16);
    assert_eq!((decision.owner, decision.executing), (Syndicate, None));
    assert_eq!(
        offered(&decision),
        [
            ("syndicate:pass", true),
            ("syndicate:rally", false),
            ("syndicate:march", false),
            ("syndicate:terror", false),
            ("syndicate:construct", true),
            ("syndicate:construct-profit", true),
            ("syndicate:muscle", false),
            ("syndicate:bribe", false),
        ]
    );
    for c in decision.choices.iter().filter(|c| !c.supported) {
        assert!(
            c.explanation
                .ends_with("This build offers inspection only."),
            "{}",
            c.explanation
        );
    }
    assert!(decision.choices.iter().all(|c| c.owner == Syndicate));
    assert_eq!(Stands::of(session.game()), Stands::Open);
    let pass = choice(&decision, "syndicate:pass");
    assert!(
        pass.explanation.contains("(16 → 17)"),
        "{}",
        pass.explanation
    );

    // Muscle is refused as not supported, and a wrong seat, a stale or an unknown
    // identity changes nothing.
    let at = decision.revision;
    let muscle = refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:syndicate:muscle"),
    );
    assert!(muscle.contains("inspection only"), "{muscle}");
    refused(
        &mut session,
        &path,
        Government,
        at,
        &format!("{at}:syndicate:pass"),
    );
    refused(
        &mut session,
        &path,
        Syndicate,
        at - 1,
        &format!("{}:syndicate:pass", at - 1),
    );
    refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{}:syndicate:pass", at - 1),
    );
}

#[test]
fn pass_credits_one_resource_and_hands_the_second_role_to_government() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pass.json");
    let mut session = syndicate_decision(&path);
    let decision = session.observe();
    let preview = choice(&decision, "syndicate:pass").preview.clone().unwrap();
    assert_eq!(preview.resources.len(), 1);
    assert_eq!(
        (
            preview.resources[0].faction,
            preview.resources[0].from,
            preview.resources[0].to
        ),
        (Syndicate, 16, 17)
    );
    assert_eq!(preview.records, Some(SequenceBox::Pass));
    assert_eq!(preview.next_card, None);
    assert_eq!(preview.next.as_ref().unwrap().faction, Government);

    let committed = act(&mut session, "syndicate:pass");
    let passed = session.observe();
    assert_eq!(passed.revision, decision.revision + 1);
    assert_eq!(passed.resources[Syndicate.index()], 17);
    assert_eq!(passed.passed, [false, false, false, true]);
    assert_eq!(passed.recorded_resources.len(), 1);
    assert_eq!(passed.spaces, decision.spaces);
    // Government is 2nd Eligible with the same options, for inspection (R 2.3.3).
    assert_eq!(passed.eligibility.second, Some(Government));
    assert_eq!(passed.eligibility.syndicate_box, Some(SequenceBox::Pass));
    assert_eq!(passed.eligibility.next_card, None);
    assert_eq!(passed.eligibility.eligible, decision.eligibility.eligible);
    assert_eq!(passed.owner, Government);
    assert_eq!(passed.next.as_ref().unwrap().faction, Government);
    assert_eq!(passed.next.as_ref().unwrap().role, "2nd Eligible");
    assert_eq!(
        offered(&passed),
        [
            ("government:pass", false),
            ("government:operation", false),
            ("government:operation-special", false),
        ]
    );
    assert!(passed.choices.iter().all(|c| c.owner == Government));
    assert_eq!(Stands::of(session.game()), Stands::BuildEnds);
    assert_eq!(passed.current_card, 20);
    let report = session.reports().into_iter().last().unwrap();
    assert_eq!(
        (report.faction, report.action, report.complete),
        (Syndicate, Action::Pass, true)
    );

    // The duplicate is stale; a restart resumes the same decision.
    let at = passed.revision;
    refused(
        &mut session,
        &path,
        committed.owner,
        committed.revision,
        &committed.id,
    );
    refused(
        &mut session,
        &path,
        Government,
        at,
        &format!("{at}:government:pass"),
    );
    let reports = session.reports();
    drop(session);
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), passed);
    assert_eq!(resumed.reports(), reports);
}

#[test]
fn construct_pays_in_qualifying_spaces_once_each_and_ends_card_20() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("construct.json");
    let mut session = syndicate_decision(&path);
    let decision = session.observe();
    act(&mut session, "syndicate:construct");
    let open = session.observe();
    assert_eq!((open.owner, open.executing), (Syndicate, Some(Syndicate)));
    assert_eq!(open.next, None);
    // Each qualifying space offers its legal plans; La Habana's and Pinar del Río's
    // lone open Casinos give Syndicate Control, and none has a closed Casino.
    let mut spaces: Vec<&str> = open
        .choices
        .iter()
        .filter(|c| c.supported)
        .filter_map(|c| c.space())
        .collect();
    spaces.dedup();
    assert_eq!(spaces, CONSTRUCT_SPACES);
    assert!(
        open.choices
            .iter()
            .filter(|c| c.space().is_some())
            .all(|c| c.action().ends_with(":place"))
    );
    let reason = |view: &Observation, space: &str| {
        view.space_reasons
            .iter()
            .find(|r| r.space == space)
            .unwrap()
            .reason
            .clone()
    };
    for space in CONSTRUCT_SPACES {
        assert_eq!(
            reason(&open, space),
            "Construct costs 5 Resources",
            "{space}"
        );
    }
    for (space, why) in [
        (
            "matanzas",
            "Needs Government or Syndicate Control (R 3.3.5).",
        ),
        (
            "camaguey-province",
            "Needs Government or Syndicate Control (R 3.3.5).",
        ),
        (
            "oriente",
            "Needs Government or Syndicate Control (R 3.3.5).",
        ),
        ("ec-pinar-la-habana", "Choose a City or Province"),
    ] {
        assert_eq!(reason(&open, space), why, "{space}");
    }
    let at = open.revision;
    let elsewhere = refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:construct:matanzas:place"),
    );
    assert_eq!(
        elsewhere,
        "Construct requires Government or Syndicate Control (R 3.3.5)."
    );
    let opening = refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:construct:havana:open"),
    );
    assert_eq!(opening, "No closed Casino to open here (R 3.3.5).");

    // Las Villas: a closed Casino, Pay 5, and Government keeps Control.
    let place = choice(&open, "construct:las-villas:place");
    let preview = place.preview.clone().unwrap();
    assert!(preview.control.is_empty());
    assert_eq!(
        (
            preview.resources[0].faction,
            preview.resources[0].from,
            preview.resources[0].to
        ),
        (Syndicate, 16, 11)
    );
    assert!(preview.notes.iter().any(|n| n
        == "Control stays as it is: a closed Casino counts for neither Control nor Syndicate's open Casinos until it opens (R 1.4.4, 1.7)."));
    // Syndicate's standing moves only with its Resources (R 7.2): open Casinos stay 3.
    let syndicate = preview
        .standings
        .iter()
        .find(|s| s.faction == Syndicate)
        .unwrap();
    assert_eq!((syndicate.score_from, syndicate.score_to), (3, 3));
    act(&mut session, "construct:las-villas:place");
    let paid = session.observe();
    assert_eq!(paid.resources[Syndicate.index()], 11);
    assert_eq!(casinos(&paid, "las-villas"), (0, 1));
    let las_villas = paid.spaces.iter().find(|s| s.id == "las-villas").unwrap();
    assert_eq!(las_villas.control(), Some(Government));
    assert_eq!(paid.construct_paid.len(), 1);
    assert_eq!(reason(&paid, "las-villas"), "Construct already paid here");
    let at = paid.revision;
    let again = refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:construct:las-villas:place"),
    );
    assert_eq!(again, "Construct already paid in this space (R 3.1).");

    // A restart mid-Construct resumes exactly.
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), paid);

    // Two more spaces leave 1 Resource, so a fourth is refused for its cost.
    act(&mut session, "construct:havana:place");
    act(&mut session, "construct:santiago:place");
    let short = session.observe();
    assert_eq!(short.resources[Syndicate.index()], 1);
    assert_eq!(casinos(&short, "havana"), (1, 1));
    let at = short.revision;
    let cost = refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:construct:pinar-del-rio:place"),
    );
    assert_eq!(
        cost,
        "Syndicate needs 5 Resources to pay for Construct (R 3.3.5). Remedies: Request a Resource transfer."
    );
    let finish = choice(&short, "end-construct");
    assert!(finish.supported);
    assert!(
        finish.explanation.contains("Ineligible for card 21"),
        "{}",
        finish.explanation
    );
    let preview = finish.preview.clone().unwrap();
    assert_eq!(
        preview.records,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert!(
        preview
            .notes
            .iter()
            .any(|n| n.contains("Fangio stays in preview"))
    );

    let committed = act(&mut session, "end-construct");
    let ended = session.observe();
    let next_card = ended.eligibility.next_card.unwrap();
    assert_eq!(
        next_card.map(|r| (r.faction, r.eligible, r.reason)),
        [
            (Government, true, EligibilityReason::NoOperationOrEvent),
            (M26, false, EligibilityReason::ExecutedEvent),
            (Directorio, true, EligibilityReason::NoOperationOrEvent),
            (Syndicate, false, EligibilityReason::ExecutedConstruct),
        ]
    );
    assert_eq!(ended.eligible, [true, false, true, false]);
    assert_eq!(
        ended.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!((ended.current_card, ended.preview_card), (20, 21));
    assert_eq!(ended.executing, None);
    assert_eq!(ended.next, None);
    assert_eq!(ended.choices.len(), 1);
    assert_eq!(ended.choices[0].action(), "advance-card");
    assert!(ended.choices[0].supported);
    assert_eq!(Stands::of(session.game()), Stands::Card);
    assert_eq!(ended.passed, [false; 4]);
    assert_eq!(ended.resources[Syndicate.index()], 1);
    assert_eq!(ended.spaces.len(), decision.spaces.len());
    let report = session.reports().into_iter().last().unwrap();
    assert_eq!(
        (report.faction, report.action, report.complete),
        (Syndicate, Action::Construct, true)
    );
    assert_eq!(report.role, "2nd Eligible");

    refused(
        &mut session,
        &path,
        committed.owner,
        committed.revision,
        &committed.id,
    );
    let reports = session.reports();
    drop(session);
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), ended);
    assert_eq!(resumed.reports(), reports);
}

/// Card 20's Construct after 26July's Event needs a paid space (R 2.3.4, 3.1, 4.1;
/// owner's decision of 2026-12-11, #563, replacing the zero-space policy #343 applied
/// here): the empty Finish is refused with the save unchanged, and Back returns to
/// Syndicate's 2nd Eligible choice with nothing moved (local policy, #563).
#[test]
fn an_empty_construct_is_refused_and_syndicate_may_go_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty.json");
    let mut session = syndicate_decision(&path);
    let menu = session.observe();
    act(&mut session, "syndicate:construct");
    let open = session.observe();
    let finish = choice(&open, "end-construct");
    assert!(!finish.supported, "{}", finish.explanation);
    assert!(
        finish
            .explanation
            .starts_with("Pay for a space on the map before finishing Construct"),
        "{}",
        finish.explanation
    );
    let at = open.revision;
    refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:end-construct"),
    );
    assert!(choice(&open, "back-to-choice").supported);
    act(&mut session, "back-to-choice");
    let returned = session.observe();
    assert_eq!(returned.resources, menu.resources);
    assert_eq!(returned.owner, Syndicate);
    assert_eq!(
        returned
            .choices
            .iter()
            .map(|c| c.action())
            .collect::<Vec<_>>(),
        menu.choices.iter().map(|c| c.action()).collect::<Vec<_>>()
    );
}

#[test]
fn a_resource_transfer_funds_a_fourth_space_and_the_giver_decides() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("funded.json");
    let mut session = syndicate_decision(&path);
    for action in [
        "syndicate:construct",
        "construct:las-villas:place",
        "construct:havana:place",
        "construct:santiago:place",
        "transfer",
        "ask:0:4",
    ] {
        act(&mut session, action);
    }
    // Government, the giver, decides the amount (R 1.5.1); Syndicate cannot answer.
    let asked = session.observe();
    assert_eq!(asked.owner, Government);
    assert_eq!(asked.executing, Some(Syndicate));
    let at = asked.revision;
    refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:authorize:4"),
    );
    let government = asked.resources[Government.index()];
    act(&mut session, "authorize:4");
    let funded = session.observe();
    assert_eq!(funded.resources[Syndicate.index()], 5);
    assert_eq!(funded.resources[Government.index()], government - 4);
    assert_eq!(funded.owner, Syndicate);
    assert!(choice(&funded, "construct:pinar-del-rio:place").supported);
    act(&mut session, "construct:pinar-del-rio:place");
    act(&mut session, "end-construct");
    let ended = session.observe();
    assert_eq!(ended.resources[Syndicate.index()], 0);
    assert_eq!(ended.construct_paid.len(), 4);
    assert_eq!(ended.eligible, [true, false, true, false]);
}

/// Construct with Profit on the played route (#346): Las Villas (16 → 11), then Profit
/// places Syndicate's Cash under its Guerrilla in Havana, the one space where it can.
/// Restarts in Profit mode and after the commit resume exactly, refusals change
/// neither the match nor its save, and the card ends as without a Special Activity.
#[test]
fn construct_with_profit_places_cash_in_havana_and_restarts_exactly() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profit.json");
    let mut session = syndicate_decision(&path);
    act(&mut session, "syndicate:construct-profit");
    let open = session.observe();
    assert_eq!(open.executing, Some(Syndicate));
    assert!(choice(&open, "profit").supported);
    act(&mut session, "construct:las-villas:place");
    assert_eq!(session.observe().resources[Syndicate.index()], 11);
    act(&mut session, "profit");
    let mode = session.observe();
    let profit = mode.profit.as_ref().unwrap();
    assert!(profit.mode && !profit.committed);
    assert_eq!(profit.reach, ["havana"]);
    // Only Profit's decisions are offered in Profit mode: Construct is paused.
    assert!(
        mode.choices
            .iter()
            .all(|c| c.action().starts_with("profit:"))
    );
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
            "Syndicate Guerrilla · Underground",
        ]
    );
    // A restart in Profit mode resumes it.
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), mode);

    act(&mut session, "profit:place:havana:syndicate:underground");
    let selected = session.observe();
    assert_eq!(selected.cash_available, 4);
    let at = selected.revision;
    // A wrong seat, a stale revision and a piece not in Havana change nothing.
    refused(
        &mut session,
        &path,
        Government,
        at,
        &format!("{at}:profit:commit"),
    );
    refused(
        &mut session,
        &path,
        Syndicate,
        at - 1,
        &format!("{}:profit:commit", at - 1),
    );
    refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:profit:place:havana:26july:underground"),
    );
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), selected);

    let commit = act(&mut session, "profit:commit");
    let placed = session.observe();
    assert_eq!(placed.cash_available, 3);
    assert_eq!(
        cuba_libre_unfolded::HeldCash::on(&placed.spaces)
            .iter()
            .map(|h| (h.space.as_str(), h.owner, h.kind, h.cash))
            .collect::<Vec<_>>(),
        [("havana", Syndicate, Kind::Guerrilla, 1)]
    );
    assert_eq!(placed.special_activity.as_deref(), Some("Profit"));
    assert!(placed.choices.iter().all(|c| c.action() != "profit"));
    refused(
        &mut session,
        &path,
        commit.owner,
        commit.revision,
        &commit.id,
    );
    let report = session.reports().into_iter().last().unwrap();
    let profit = report
        .articles
        .iter()
        .find(|a| a.title == "Profit")
        .unwrap();
    assert_eq!(
        profit.lines,
        [
            "Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it.",
            "Cash Available 4 → 3."
        ]
    );
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), placed);

    let pre_finish = std::fs::read(&path).unwrap();
    act(&mut session, "end-construct");
    let ended = session.observe();
    assert_eq!(ended.choices.len(), 1);
    assert_eq!(ended.choices[0].action(), "advance-card");
    assert_eq!(ended.eligible, [true, false, true, false]);
    assert_eq!(
        ended.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(ended.cash_available, 3);
    let report = session.reports().into_iter().last().unwrap();
    assert_eq!(
        report.recorded,
        Some("Operation + Special Activity (local policy)")
    );
    drop(session);
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), ended);
    drop(resumed);
    let recovered = dir.path().join("recovered.json");
    let recovery = Session::open(&recovered, Some(&path)).unwrap();
    assert_eq!(std::fs::read(&recovered).unwrap(), pre_finish);
    drop(recovery);
}

/// Profit's Close side before any Construct space (#347): La Habana's Casino closes for
/// +3 (16 → 19), Syndicate loses Control there and Construct then refuses it. The
/// selection survives a restart, refusals change neither the match nor its save, and
/// the commit, Construct in Las Villas and Finish each reopen exactly.
#[test]
fn construct_with_profit_closes_la_habana_for_resources_and_restarts_exactly() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profit-close.json");
    let mut session = syndicate_decision(&path);
    act(&mut session, "syndicate:construct-profit");
    act(&mut session, "profit");
    let place = session.observe();
    assert_eq!(
        choice(&place, "profit:side:close").label,
        "Close · up to +9"
    );
    act(&mut session, "profit:side:close");
    act(&mut session, "profit:close:la-habana:casino:1");
    let selected = session.observe();
    let profit = selected.profit.as_ref().unwrap();
    assert_eq!(
        profit
            .tags
            .iter()
            .map(|t| (t.action.as_str(), t.selected))
            .collect::<Vec<_>>(),
        [
            ("profit:close:havana:casino:1", false),
            ("profit:close:pinar-del-rio:casino:1", false),
            ("profit:close:la-habana:casino:1", true),
        ]
    );
    assert_eq!(
        choice(&selected, "profit:commit").label,
        "Profit · Close 1 Casino (+3)"
    );
    // A restart in Profit mode resumes the selection.
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), selected);
    let at = selected.revision;
    refused(
        &mut session,
        &path,
        Government,
        at,
        &format!("{at}:profit:commit"),
    );
    refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:profit:close:la-habana:casino:2"),
    );
    refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{at}:end-construct"),
    );

    act(&mut session, "profit:commit");
    let closed = session.observe();
    assert_eq!(closed.resources[Syndicate.index()], 19);
    assert_eq!(casinos(&closed, "la-habana"), (0, 1));
    let la_habana = closed.spaces.iter().find(|s| s.id == "la-habana").unwrap();
    assert_eq!(la_habana.control(), None);
    assert_eq!(closed.cash_available, 4);
    assert!(
        closed
            .choices
            .iter()
            .all(|c| c.space() != Some("la-habana"))
    );
    assert!(!choice(&closed, "end-construct").supported);
    let report = session.reports().into_iter().last().unwrap();
    let article = report
        .articles
        .iter()
        .find(|a| a.title == "Profit")
        .unwrap();
    assert_eq!(
        article.lines,
        [
            "La Habana: 1 open Casino closed.",
            "Syndicate gains 3 Resources, 16 → 19."
        ]
    );
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), closed);

    act(&mut session, "construct:las-villas:place");
    assert_eq!(session.observe().resources[Syndicate.index()], 14);
    let pre_finish = std::fs::read(&path).unwrap();
    act(&mut session, "end-construct");
    let ended = session.observe();
    assert_eq!(ended.choices.len(), 1);
    assert_eq!(ended.choices[0].action(), "advance-card");
    assert_eq!(ended.eligible, [true, false, true, false]);
    assert_eq!(
        ended.profit.as_ref().unwrap().record,
        ["La Habana: 1 open Casino closed"]
    );
    drop(session);
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), ended);
    drop(resumed);
    let recovered = dir.path().join("recovered.json");
    let recovery = Session::open(&recovered, Some(&path)).unwrap();
    assert_eq!(std::fs::read(&recovered).unwrap(), pre_finish);
    drop(recovery);
}

/// Card 20's Construct after the Event: a received transfer commits nothing (#530,
/// #531), so Syndicate, given 1 by Government, may still go back and Pass for +1
/// (R 2.3.3), keeping the transfer (local policy, #563).
#[test]
fn a_received_transfer_leaves_back_and_syndicate_passes_keeping_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("given.json");
    let mut session = syndicate_decision(&path);
    let start = session.observe().resources;
    for action in ["syndicate:construct", "transfer", "ask:0:1", "authorize:1"] {
        act(&mut session, action);
    }
    let given = session.observe();
    assert_eq!(
        given.resources[Syndicate.index()],
        start[Syndicate.index()] + 1
    );
    assert_eq!(
        given.resources[Government.index()],
        start[Government.index()] - 1
    );
    assert!(choice(&given, "back-to-choice").supported);
    act(&mut session, "back-to-choice");
    act(&mut session, "syndicate:pass");
    let passed = session.observe();
    assert_eq!(
        passed.resources[Syndicate.index()],
        start[Syndicate.index()] + 2
    );
    assert_eq!(
        passed.resources[Government.index()],
        start[Government.index()] - 1
    );
}
