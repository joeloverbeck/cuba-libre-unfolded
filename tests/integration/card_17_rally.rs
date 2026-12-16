//! #522: 26July's paid Rally as 1st Eligible on *Alberto Bayo* (card 17), from the
//! prepared opening through settlement (R 1.5.1, 2.3.4–2.3.7, 3.1, 3.3.1).
//!
//! Independent expectations from the March 2019 Living Rules and the prepared opening:
//! - Opening Resources (Government, 26July, Directorio, Syndicate): 6, 0, 5, 15.
//!   26July has 12 Available Guerrillas; Sierra Maestra holds a 26July Base and has
//!   Population 1.
//! - R 3.3.1: 26July Rallies only in Neutral or Opposition Cities and Provinces (not
//!   Economic Centers), paying 1 Resource per space. Where it has a Base it may place
//!   up to twice its Bases plus twice the Population: 2 × 1 + 2 × 1 = 4 in Sierra
//!   Maestra.
//! - R 1.5.1: Resources may be transferred while the receiver executes an Operation;
//!   only the giver decides.
//! - R 2.3.4: after the 1st Eligible's Operation Only, the 2nd Eligible may Pass or
//!   take a Limited Operation, not the Event. R 2.3.7: an executed Operation leaves
//!   26July Ineligible; Passing factions stay Eligible.
use super::persistence::act;
use cuba_libre_unfolded::{
    CardActionKind, EligibilityReason, Faction, Kind, Observation, Operation, SequenceBox, State,
    Terrain, reports::Action, save::Session,
};
use std::{fs, path::Path};
use unfolded_record_replacement::previous_path;

use Faction::{Directorio, Government, M26, Syndicate};

const SIERRA: &str = "sierra-maestra";

fn refuse(session: &mut Session, path: &Path, faction: Faction, revision: u64, action: &str) {
    let before = session.observe();
    let bytes = fs::read(path).unwrap();
    let previous = fs::read(previous_path(path)).ok();
    assert!(
        session
            .submit(faction, revision, &format!("{revision}:{action}"))
            .is_err(),
        "{faction:?} `{action}` at {revision} must be refused"
    );
    assert_eq!(session.observe(), before);
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert_eq!(fs::read(previous_path(path)).ok(), previous);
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

fn available_guerrillas(view: &Observation, faction: Faction) -> u8 {
    view.available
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

/// The ticket's worked case: Rally chosen with nothing committed, a request withdrawn
/// by going back, a declined and a reduced authorization, Sierra Maestra paid for
/// four Guerrillas, Finish handing Directorio the Limited decision, and settlement
/// after the three Passes, with refusals and reopening along the way.
#[test]
fn funded_sierra_maestra_rally_hands_directorio_the_limited_decision_and_settles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-rally.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();

    let opening = session.observe();
    assert_eq!(opening.resources, [6, 0, 5, 15]);
    assert_eq!(available_guerrillas(&opening, M26), 12);
    let rally = choice(&opening, "rally");
    assert!(rally.supported, "{}", rally.label);
    assert_eq!(rally.label, "Rally · Operation");
    assert!(!choice(&opening, "rally:infiltrate").supported);

    // Choosing Rally commits nothing.
    act(&mut session, "rally");
    let open = session.observe();
    assert_eq!(open.owner, M26);
    assert_eq!(open.executing, Some(M26));
    assert_eq!(open.resources, opening.resources);
    assert!(open.eligibility.card_actions.is_empty());
    assert_eq!(open.operation, "26July executes Rally");
    assert!(offered(&open, "back-to-choice"));
    assert!(offered(&open, "transfer"));
    // With no Resource for a space, a removal would commit a Rally that cannot pay, and
    // Finish needs a paid space (local policy; R 2.3.4, 3.1, 4.1; #563).
    assert!(!offered(&open, "remove"));
    assert!(!offered(&open, "paid-rally:finish"));
    assert_eq!(
        choice(&open, "paid-rally:finish").remedies,
        ["Pay for one Rally space"]
    );

    // Spaces: Neutral or Opposition Cities and Provinces, each with a live reason.
    for space in &open.spaces {
        let why = reason(&open, &space.id);
        if space.terrain == Terrain::EconomicCenter {
            assert_eq!(why, "No Rally in economic centers.", "{}", space.id);
        } else if space.support == 1 {
            assert_eq!(why, "Passive Support blocks Rally.", "{}", space.id);
        } else if space.support == 2 {
            assert_eq!(why, "Active Support blocks Rally.", "{}", space.id);
        } else {
            assert_eq!(why, "Needs 1 26July Resource.", "{}", space.id);
        }
        let paid = open
            .choices
            .iter()
            .filter(|c| c.space() == Some(space.id.as_str()));
        if space.terrain == Terrain::EconomicCenter || space.support > 0 {
            assert_eq!(paid.count(), 0, "{} is excluded", space.id);
        } else {
            assert!(paid.clone().count() > 0, "{} qualifies", space.id);
            assert!(
                paid.clone().all(|c| !c.supported),
                "{} is unaffordable",
                space.id
            );
            // Spaces are chosen on the map only.
            assert!(paid.clone().all(|c| c.site.is_some()));
        }
    }
    let sierra = |n: u8| format!("paid-rally:{SIERRA}:place:{n}");
    assert!(
        choice(&open, &sierra(4))
            .explanation
            .contains("2 × 1 Base + 2 × 1 population")
    );
    assert_eq!(
        choice(&open, &sierra(4)).remedies,
        ["Request a Resource transfer"]
    );
    assert!(!open.choices.iter().any(|c| c.action() == sierra(5)));
    refuse(&mut session, &path, M26, open.revision, &sierra(4));

    // A pending request moves nothing, survives a reopen, and going back withdraws it.
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:1", Syndicate.index()));
    let requested = session.observe();
    assert_eq!(requested.owner, Syndicate);
    assert_eq!(requested.resources, opening.resources);
    refuse(&mut session, &path, M26, requested.revision, "authorize:1");
    refuse(
        &mut session,
        &path,
        Syndicate,
        requested.revision - 1,
        "authorize:1",
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), requested);
    let back = choice(&requested, "back-to-choice");
    assert_eq!(back.owner, M26);
    act(&mut session, "back-to-choice");
    let withdrawn = session.observe();
    assert_eq!(withdrawn.resources, opening.resources);
    assert_eq!(withdrawn.transfer, None);
    assert!(offered(&withdrawn, "rally") && offered(&withdrawn, "terror"));

    // A declined request moves nothing; a reduced one moves only what the giver allows.
    act(&mut session, "rally");
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:2", Syndicate.index()));
    act(&mut session, "decline");
    assert_eq!(session.observe().resources, opening.resources);
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:2", Syndicate.index()));
    act(&mut session, "authorize:1");
    let funded = session.observe();
    assert_eq!(funded.resources, [6, 1, 5, 14]);
    assert!(
        offered(&funded, "back-to-choice"),
        "a transfer is no effect (R 1.5.1; owner's decision of 2026-12-10, #531)"
    );
    assert!(choice(&funded, &sierra(4)).supported);
    assert_eq!(reason(&funded, SIERRA), "Rally costs 1 Resource (R 3.3.1).");

    // Sierra Maestra pays 1 and places four Underground Guerrillas.
    let before = underground_in(&funded, SIERRA, M26);
    act(&mut session, &sierra(4));
    let paid = session.observe();
    assert_eq!(paid.resources, [6, 0, 5, 14]);
    assert_eq!(available_guerrillas(&paid, M26), 8);
    assert_eq!(underground_in(&paid, SIERRA, M26), before + 4);
    assert_eq!(reason(&paid, SIERRA), "Rally paid here (R 3.1).");
    refuse(&mut session, &path, M26, paid.revision, &sierra(1));
    assert!(
        paid.choices
            .iter()
            .filter(|c| c.space().is_some())
            .all(|c| !c.supported),
        "no Resource left for another space"
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), paid);

    // Finish: Operation Only, no Pass income, Directorio 2nd Eligible.
    let finish = choice(&paid, "paid-rally:finish");
    assert!(
        finish
            .explanation
            .contains("Directorio can Pass or choose a Limited Operation")
    );
    act(&mut session, "paid-rally:finish");
    let handoff = session.observe();
    assert_eq!(handoff.resources, paid.resources);
    assert_eq!(handoff.executing, None);
    assert_eq!(handoff.owner, Directorio);
    assert_eq!(handoff.operation, "Rally ended: Operation Only recorded");
    assert_eq!(
        handoff.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(handoff.eligibility.second, Some(Directorio));
    assert_eq!(
        handoff.eligibility.card_actions[0].kind,
        CardActionKind::OperationOnly(Operation::Rally)
    );
    let next = handoff.next.as_ref().unwrap();
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Directorio, "2nd Eligible")
    );
    assert_eq!(next.options, ["Pass", "Limited Operation"]);
    assert!(offered(&handoff, "directorio:pass"));
    assert!(!offered(&handoff, "event:unshaded") && !offered(&handoff, "event:shaded"));
    let report = session
        .reports()
        .into_iter()
        .rev()
        .find(|r| r.faction == M26)
        .unwrap();
    assert_eq!(report.action, Action::PaidRally);
    assert_eq!(report.recorded, Some("Operation Only"));
    assert!(report.complete);
    refuse(
        &mut session,
        &path,
        M26,
        handoff.revision,
        "paid-rally:finish",
    );
    refuse(
        &mut session,
        &path,
        M26,
        handoff.revision,
        "directorio:pass",
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), handoff);

    // The three Passes settle the card once, 26July Ineligible for Pact.
    act(&mut session, "directorio:pass");
    act(&mut session, "government:pass");
    act(&mut session, "syndicate:pass");
    let settled = session.observe();
    assert_eq!(settled.resources, [9, 0, 6, 15]);
    let adjustment = settled.eligibility.next_card.as_ref().unwrap();
    let eligible: Vec<_> = adjustment.iter().map(|r| (r.faction, r.eligible)).collect();
    assert_eq!(
        eligible,
        [
            (Government, true),
            (M26, false),
            (Directorio, true),
            (Syndicate, true)
        ]
    );
    let m26 = adjustment.iter().find(|r| r.faction == M26).unwrap();
    assert_eq!(m26.reason, EligibilityReason::ExecutedRally);
    assert_eq!(settled.operation, "Card 17 ended: Eligibility adjusted");
    let rallies = session
        .reports()
        .into_iter()
        .filter(|r| r.faction == M26 && r.action == Action::PaidRally)
        .count();
    assert!(rallies >= 1);
    assert_eq!(Session::open(&path, None).unwrap().observe(), settled);
    // 26July's finished Rally is not carried as working state into card 18, where
    // Directorio opens Pact of Caracas, Government 2nd, and this build stops (#545).
    super::card_17_advance::advance_to_pact(
        &mut session,
        &path,
        &[Government, Directorio, Syndicate],
    );
}

/// 26July's Rally cannot finish without a paid space: executing nothing in any space is
/// no Operation (R 2.3.4, 3.1, 4.1; owner's decision of 2026-12-11, #563, replacing
/// #522's zero-space policy). At the opening the refused Finish names paying as its
/// remedy once a transfer can fund a space; giving the last Resource away commits
/// nothing (#531), so 26July goes back from the reopened save and Passes (R 2.3.3).
#[test]
fn an_unpaid_rally_cannot_finish_and_giving_away_the_last_resource_leaves_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-unpaid-rally.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "rally");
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
    let saved = std::fs::read(&path).unwrap();
    assert!(session.submit(M26, open.revision, &finish.id).is_err());
    assert_eq!(session.observe(), open);
    assert_eq!(std::fs::read(&path).unwrap(), saved);

    let path = dir.path().join("card-17-given-away.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "rally",
        "transfer",
        &format!("ask:{}:1", Syndicate.index()),
        "authorize:1",
        "transfer",
        &format!("give:{}:1", Government.index()),
    ] {
        act(&mut session, action);
    }
    let broke = session.observe();
    assert_eq!(broke.resources, [7, 0, 5, 14]);
    let finish = choice(&broke, "paid-rally:finish");
    assert!(!finish.supported, "{}", finish.explanation);
    // Transfers commit no Rally (R 1.5.1; #531): going back is still offered.
    assert!(offered(&broke, "back-to-choice"));
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), broke);
    act(&mut session, "back-to-choice");
    act(&mut session, "pass");
    let passed = session.observe();
    assert_eq!(passed.resources, [7, 1, 5, 14]);
    assert_eq!(passed.eligibility.m26_box, Some(SequenceBox::Pass));
}

/// The explored graph's pruning (#522) keeps a representative path through 26July's
/// Rally from both opening starts: a funded paid space, then Finish, then settlement.
#[test]
fn the_explored_graph_keeps_a_paid_rally_through_settlement() {
    for crate::explore::Explored { start, nodes } in &crate::explore::explored()[..2] {
        // One observation at a time: holding every node's observation at once is more
        // than the build scope's memory once Government's Assault joins the graph (#524).
        let (mut paid, mut settled) = (false, false);
        for node in nodes {
            let v = node.game.observe();
            paid |= v
                .paid_rally
                .as_ref()
                .is_some_and(|r| r.payment_open() && !r.resolutions.is_empty());
            settled |= v.eligibility.next_card.is_some()
                && v.eligibility.card_actions.first().is_some_and(|a| {
                    a.faction == M26 && a.kind == CardActionKind::OperationOnly(Operation::Rally)
                });
            if paid && settled {
                break;
            }
        }
        assert!(paid, "{start}: a paid space");
        assert!(settled, "{start}: settlement after the Rally");
    }
}

/// Voluntary removal recomputes the legal spaces and procedures (R 1.4.1, 3.3.1): once
/// 26July removes its Sierra Maestra Base, that space recruits a single Guerrilla, and
/// the nonzero removal ends going back to the action choice. 26July is funded first: a
/// removal waits for the Resource Rally's space needs (local policy, #563).
#[test]
fn removing_the_sierra_maestra_base_recomputes_its_recruitment() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-rally-removal.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "rally");
    let place = |n: u8| format!("paid-rally:{SIERRA}:place:{n}");
    let sierra_ids = |view: &Observation| {
        view.choices
            .iter()
            .filter(|c| c.space() == Some(SIERRA))
            .map(|c| c.action().to_owned())
            .collect::<Vec<_>>()
    };
    let open = session.observe();
    assert!(offered(&open, "back-to-choice"));
    assert!(
        sierra_ids(&open).contains(&place(4)),
        "{:?}",
        sierra_ids(&open)
    );

    for action in [
        "transfer",
        &format!("ask:{}:1", Syndicate.index()),
        "authorize:1",
    ] {
        act(&mut session, action);
    }
    for action in ["remove", "remove:sierra-maestra:base:1", "done-removal"] {
        act(&mut session, action);
    }
    let funded = session.observe();
    assert_eq!(funded.owner, M26);
    assert_eq!(funded.resources, [6, 1, 5, 14]);
    assert!(!offered(&funded, "back-to-choice"));
    let ids = sierra_ids(&funded);
    assert!(ids.contains(&place(1)), "no Base: one Guerrilla, {ids:?}");
    assert!(!ids.contains(&place(2)), "{ids:?}");
    assert!(offered(&funded, &place(1)));
    // The recomputed preview: one Guerrilla from Available, 1 Resource paid (R 3.3.1).
    let preview = choice(&funded, &place(1))
        .preview
        .as_ref()
        .expect("a preview");
    assert!(
        preview
            .resources
            .iter()
            .any(|r| r.faction == M26 && (r.from, r.to) == (1, 0)),
        "{:?}",
        preview.resources
    );
    let placed: u8 = preview
        .placement_available_forces
        .iter()
        .filter(|c| c.piece.faction == M26 && c.piece.kind == Kind::Guerrilla)
        .map(|c| c.from - c.to)
        .sum();
    assert_eq!(placed, 1);
    assert_eq!(Session::open(&path, None).unwrap().observe(), funded);
}

fn pieces(view: &Observation, space: &str, faction: Faction, kind: Kind) -> u8 {
    view.spaces
        .iter()
        .find(|s| s.id == space)
        .unwrap()
        .pieces
        .iter()
        .filter(|p| p.faction == faction && p.kind == kind)
        .map(|p| p.count)
        .sum()
}

/// Range boundaries of 26July's card-17 Rally (#522 review G4, G5), from R 3.1 and
/// 3.3.1 and the no-effect space policy (#522, kept by #563): "paying to recruit zero still
/// costs 1 Resource and uses the selected space":
/// - Sierra Maestra `place:0` costs 1 (3 → 2), places nothing and uses the space; a
///   second payment there is refused while 26July still holds 2 (each space once,
///   R 3.1);
/// - Santiago de Cuba (Neutral, two Underground 26July Guerrillas, no Base) exchanges
///   both Guerrillas for a Base for 1 (2 → 1): Guerrillas return to Available, a Base
///   leaves it;
/// - after Finish, Sierra Maestra still holds its Base;
/// - on a second match, `flip:0` (no Active Guerrilla there) costs 1 and changes no
///   piece.
#[test]
fn place_zero_flip_zero_and_the_santiago_base_exchange_each_pay_for_one_space() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-rally-bounds.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "rally",
        "transfer",
        &format!("ask:{}:3", Syndicate.index()),
        "authorize:3",
    ] {
        act(&mut session, action);
    }
    let funded = session.observe();
    assert_eq!(funded.resources, [6, 3, 5, 12]);
    let santiago = funded.spaces.iter().find(|s| s.id == "santiago").unwrap();
    assert_eq!(santiago.support, 0, "Santiago starts Neutral");
    assert_eq!(underground_in(&funded, "santiago", M26), 2);
    let sierra_base = pieces(&funded, SIERRA, M26, Kind::Base);
    assert_eq!(sierra_base, 1);
    let sierra_guerrillas = pieces(&funded, SIERRA, M26, Kind::Guerrilla);

    act(&mut session, &format!("paid-rally:{SIERRA}:place:0"));
    let zero = session.observe();
    assert_eq!(zero.resources, [6, 2, 5, 12]);
    assert_eq!(
        pieces(&zero, SIERRA, M26, Kind::Guerrilla),
        sierra_guerrillas
    );
    assert_eq!(available_guerrillas(&zero, M26), 12);
    assert_eq!(reason(&zero, SIERRA), "Rally paid here (R 3.1).");
    assert!(
        zero.choices
            .iter()
            .filter(|c| c.space() == Some(SIERRA))
            .all(|c| !c.supported),
        "Sierra Maestra was paid once"
    );
    refuse(
        &mut session,
        &path,
        M26,
        zero.revision,
        &format!("paid-rally:{SIERRA}:place:1"),
    );

    let exchange = "paid-rally:santiago:base:2";
    assert!(offered(&zero, exchange), "{:?}", choice(&zero, exchange));
    act(&mut session, exchange);
    let based = session.observe();
    assert_eq!(based.resources, [6, 1, 5, 12]);
    assert_eq!(pieces(&based, "santiago", M26, Kind::Guerrilla), 0);
    assert_eq!(pieces(&based, "santiago", M26, Kind::Base), 1);
    assert_eq!(available_guerrillas(&based, M26), 14);
    assert_eq!(reason(&based, "santiago"), "Rally paid here (R 3.1).");
    assert_eq!(Session::open(&path, None).unwrap().observe(), based);

    act(&mut session, "paid-rally:finish");
    let finished = session.observe();
    assert_eq!(pieces(&finished, SIERRA, M26, Kind::Base), sierra_base);
    assert_eq!(pieces(&finished, "santiago", M26, Kind::Base), 1);
    assert_eq!(
        finished.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );

    let flip_path = dir.path().join("card-17-rally-flip.json");
    let mut flipping = Session::create_seeded(&flip_path, 5).unwrap();
    for action in [
        "rally",
        "transfer",
        &format!("ask:{}:1", Syndicate.index()),
        "authorize:1",
    ] {
        act(&mut flipping, action);
    }
    let before = flipping.observe();
    let flip = format!("paid-rally:{SIERRA}:flip:0");
    assert!(offered(&before, &flip), "{:?}", choice(&before, &flip));
    act(&mut flipping, &flip);
    let flipped = flipping.observe();
    assert_eq!(flipped.resources, [6, 0, 5, 14]);
    let sierra = |v: &Observation| {
        v.spaces
            .iter()
            .find(|s| s.id == SIERRA)
            .unwrap()
            .pieces
            .clone()
    };
    assert_eq!(sierra(&flipped), sierra(&before));
    assert_eq!(reason(&flipped, SIERRA), "Rally paid here (R 3.1).");
}

/// An agent's Rally reaches the human through an Edition (#522 review G6): the human
/// plays Directorio, 26July (an agent) Rallies in Sierra Maestra with a transfer from
/// Syndicate, and Directorio's due Edition reports that Rally.
#[test]
fn an_edition_reports_26july_s_rally_to_the_human_playing_directorio() {
    use cuba_libre_unfolded::editions::Editions;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-rally-edition.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    // Faction order: Government, 26July, Directorio, Syndicate.
    let plays = [false, false, true, false];
    let mut editions = Editions::from(&session.observe());
    for action in [
        "rally",
        "transfer",
        &format!("ask:{}:1", Syndicate.index()),
        "authorize:1",
        &format!("paid-rally:{SIERRA}:place:4"),
        "paid-rally:finish",
    ] {
        let submitted = act(&mut session, action);
        editions.decided(
            &session.observe(),
            submitted.owner,
            |revision| session.reports_since(revision),
            plays,
        );
    }
    assert_eq!(session.observe().owner, Directorio);
    assert!(editions.due(), "Directorio's Edition is due");
    while editions.due() {
        editions.open_next();
        editions.put_away();
    }
    let edition = editions
        .latest_first()
        .find(|e| e.report.faction == M26)
        .expect("an Edition of 26July's action");
    assert_eq!(edition.report.action, Action::PaidRally);
    assert_eq!(edition.report.recorded, Some("Operation Only"));
    let titles: Vec<&str> = edition
        .report
        .articles
        .iter()
        .map(|a| a.title.as_str())
        .collect();
    assert!(
        titles.contains(&"Syndicate gives 26July 1 Resource"),
        "{titles:?}"
    );
    assert!(
        titles.iter().any(|t| t.contains("Sierra Maestra")),
        "{titles:?}"
    );
}
