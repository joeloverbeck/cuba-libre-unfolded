//! #401: Fangio's shaded Event (card 21) and Directorio's 2nd Eligible handoff.
//!
//! Expectations worked from the March 2019 Living Rules (§§1.4.4, 1.7, 2.3.3–2.3.4,
//! 2.3.7, 4.5.2, 5.1.3, 5.2, 7.2–7.3) and third-printing playbook p. 33:
//! - Shaded Fangio: "In 2 spaces with any Casinos, open a closed Casino or place 1 Cash
//!   with a Guerrilla or cube."
//! - Qualifying spaces include closed-only Casino spaces (e.g. Las Villas after card 20
//!   Construct).
//! - Editing selections is authority-persisted (exact replay per ADR 0003) and mutates
//!   no pieces, Cash, Resources, Control or standings until the single commit.
//! - Commit applies every selected effect atomically, awards no Profit income, records
//!   Government's Event (Ineligible for card 22), and hands play to Directorio (2nd
//!   Eligible) with Pass and Operation + optional Special Activity for inspection.
use super::persistence::{SPLIT, havana_tie};
use super::session::act;
use cuba_libre_unfolded::faction_seats::{Brief, Player, Stands, View};
use cuba_libre_unfolded::{
    CardAction, CardActionKind, EventStatus, EventText, Faction, HeldCash, Kind, SequenceBox,
    State, reports::Action, save::Session,
};
use std::path::Path;

use Faction::{Directorio, Government, Syndicate};

fn card_21_session(path: &Path, card_20_actions: &[&str]) -> Session {
    let mut session = havana_tie(path);
    act(&mut session, "event:shaded");
    act(&mut session, SPLIT);
    for action in card_20_actions {
        act(&mut session, action);
    }
    act(&mut session, "end-construct");
    act(&mut session, "advance-card");
    assert_eq!(session.observe().current_card, 21);
    session
}

#[test]
fn mixed_pair_restarts_while_editing_and_after_commit_with_directorio_handoff() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fangio-mixed.json");
    let mut session = card_21_session(
        &path,
        &["syndicate:construct", "construct:las-villas:place"],
    );

    let before = session.observe();
    assert_eq!(Stands::of(session.game()), Stands::Open);
    assert!(
        before
            .choices
            .iter()
            .find(|c| c.action() == "event:shaded")
            .unwrap()
            .supported
    );
    assert!(
        before
            .choices
            .iter()
            .find(|c| c.action() == "event:unshaded")
            .unwrap()
            .supported
    );

    // Publish a card 21 proclamation before opening shaded Fangio.
    let rev = before.revision;
    session
        .publish_as_human(Government, rev, 21, "Government opens Fangio.")
        .unwrap();

    // Open shaded Fangio and build an edited selection (select, replace, remove, re-select).
    act(&mut session, "event:shaded");
    act(
        &mut session,
        "fangio:shaded:cash:las-villas:government:troops",
    );
    act(&mut session, "fangio:shaded:open:las-villas");
    act(&mut session, "fangio:shaded:unselect:las-villas");
    act(&mut session, "fangio:shaded:open:las-villas");
    act(
        &mut session,
        "fangio:shaded:cash:havana:directorio:underground",
    );

    let pending = session.observe();
    assert_eq!(pending.spaces, before.spaces);
    assert_eq!(pending.resources, before.resources);
    assert_eq!(pending.standings, before.standings);
    assert_eq!(pending.cash_available, before.cash_available);
    assert_eq!(
        pending.cards.current.status,
        EventStatus::InProgress {
            faction: Government,
            text: EventText::Shaded,
        }
    );
    let pending_fs = pending.fangio_shaded.as_ref().unwrap();
    assert!(pending_fs.open && !pending_fs.committed);
    assert_eq!(pending_fs.selections.len(), 2);

    // Faction-seat view exposes the same choices and ON COMMIT preview while editing.
    let players = [Player::Agent, Player::Human, Player::Agent, Player::Human];
    let govt_pending = View::of(
        &pending,
        session.reports(),
        session.proclamations(),
        Government,
        players,
    );
    assert_eq!(govt_pending.decision.stands, Stands::Open);
    assert!(govt_pending.decision.yours);
    let seat_commit = govt_pending
        .choices
        .iter()
        .find(|c| c.id.ends_with(":fangio:shaded:commit"))
        .unwrap();
    assert!(seat_commit.supported);
    let seat_on_commit: Vec<&str> = seat_commit
        .preview
        .as_ref()
        .unwrap()
        .on_commit
        .iter()
        .map(|i| i.text.as_str())
        .collect();
    assert!(seat_on_commit.contains(&"Las Villas: 1 Syndicate Casino closed → open"));
    assert!(seat_on_commit.contains(&"Directorio holds 1 Cash in Havana"));
    assert!(seat_on_commit.contains(&"Cash Available 4 → 3"));
    assert!(seat_on_commit.contains(&"Records Event (R 2.3.4)"));
    assert!(seat_on_commit.contains(&"Government becomes Ineligible for card 22"));

    // Exact replay on restart restores the pending selection without committing.
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), pending);

    // Wrong seat and stale revision are refused without mutating state or save.
    let saved_pending = std::fs::read(&path).unwrap();
    assert!(
        session
            .submit(
                Directorio,
                pending.revision,
                &format!("{}:fangio:shaded:commit", pending.revision)
            )
            .is_err()
    );
    assert!(
        session
            .submit(
                Government,
                pending.revision - 1,
                &format!("{}:fangio:shaded:commit", pending.revision - 1)
            )
            .is_err()
    );
    assert_eq!(session.observe(), pending);
    assert_eq!(std::fs::read(&path).unwrap(), saved_pending);

    // Single atomic commit hands play to Directorio (2nd Eligible).
    act(&mut session, "fangio:shaded:commit");
    let committed = session.observe();
    assert_eq!(committed.owner, Directorio);
    assert_eq!(committed.executing, None);
    assert_eq!(committed.resources, before.resources);
    assert_eq!(committed.cash_available, 3);
    assert_eq!(
        committed.eligibility.government_box,
        Some(SequenceBox::Event)
    );
    // #507: the commit appends Government's shaded Event to card 21's record, once.
    assert_eq!(
        committed.eligibility.card_actions,
        [CardAction {
            faction: Government,
            kind: CardActionKind::Event(Some(EventText::Shaded)),
        }]
    );
    assert_eq!(
        committed.cards.current.status,
        EventStatus::Resolved {
            faction: Government,
            text: EventText::Shaded,
        }
    );
    let held = HeldCash::on(&committed.spaces);
    assert_eq!(held.len(), 1);
    assert_eq!(
        (
            held[0].space.as_str(),
            held[0].owner,
            held[0].kind,
            held[0].cash
        ),
        ("havana", Directorio, Kind::Guerrilla, 1)
    );
    let las_villas = committed
        .spaces
        .iter()
        .find(|s| s.id == "las-villas")
        .unwrap();
    assert!(
        las_villas
            .pieces
            .iter()
            .any(|p| p.kind == Kind::Casino && p.state == State::Open && p.count == 1)
    );

    // Action report & Directorio seat view capture what Government actually did.
    let reports = session.reports();
    let last_report = reports.last().unwrap();
    assert_eq!(last_report.faction, Government);
    assert_eq!(last_report.action, Action::EventShaded);
    assert_eq!(last_report.card, 21);
    assert!(last_report.complete);
    assert_eq!(last_report.recorded, Some("Event"));
    let fangio_article = last_report
        .articles
        .iter()
        .find(|a| a.title == "Fangio")
        .unwrap();
    assert!(
        fangio_article
            .lines
            .iter()
            .any(|l| l.contains("Las Villas: 1 closed Casino opened")),
        "{:?}",
        fangio_article.lines
    );
    assert!(
        fangio_article
            .lines
            .iter()
            .any(|l| l.contains("Havana: 1 Cash under Directorio's Guerrilla, Directorio owns it")),
        "{:?}",
        fangio_article.lines
    );

    let dr_view = View::of(
        &committed,
        session.reports(),
        session.proclamations(),
        Directorio,
        players,
    );
    assert_eq!(dr_view.decision.stands, Stands::Open);
    assert_eq!(dr_view.decision.faction, Some(Directorio));
    assert!(dr_view.decision.yours);
    assert!(dr_view.proclamations.can_publish);
    assert_eq!(dr_view.proclamations.published.len(), 1);
    assert_eq!(
        dr_view
            .choices
            .iter()
            .map(|c| (c.id.split_once(':').unwrap().1, c.supported))
            .filter(|(action, _)| !action.starts_with("cash-transfer:"))
            .collect::<Vec<_>>(),
        [
            ("directorio:pass", true),
            ("directorio:rally", true),
            ("directorio:march", true),
            ("directorio:attack", false),
            ("directorio:terror", true),
            ("directorio:subvert", false),
            ("directorio:ambush", false),
            ("directorio:assassinate", false),
        ]
    );
    assert_eq!(dr_view.state.cash.len(), 1);
    assert_eq!(dr_view.state.cash[0].owner, Directorio);
    assert_eq!(dr_view.state.cash_available, 3);
    let dr_fs = dr_view.state.fangio_shaded.as_ref().unwrap();
    assert!(dr_fs.committed);
    assert_eq!(dr_fs.record.len(), 2);

    // Directorio's seat brief reflects updated Cash ownership, Cash Available, and standings.
    let dr_brief = Brief::of(&committed, Directorio);
    assert_eq!(dr_brief.faction, Directorio);
    assert_eq!(dr_brief.revision, committed.revision);
    assert_eq!(dr_brief.cash.available, 3);
    assert_eq!(dr_brief.cash.held.len(), 1);
    assert_eq!(dr_brief.cash.held[0].owner, Directorio);
    let syn_rival = dr_brief
        .rivals
        .iter()
        .find(|r| r.standing.faction == Syndicate)
        .unwrap();
    assert_eq!(syn_rival.standing, committed.standings[Syndicate.index()]);

    // Directorio can publish its own proclamation at the card 21 handoff.
    session
        .publish(
            Directorio,
            committed.revision,
            21,
            "Directorio notes Fangio.",
        )
        .unwrap();
    assert_eq!(session.proclamations().len(), 2);

    // Repeated commit refused without mutation; restart restores exact handoff.
    let saved_done = std::fs::read(&path).unwrap();
    assert!(
        session
            .submit(
                Government,
                committed.revision,
                &format!("{}:fangio:shaded:commit", committed.revision)
            )
            .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), saved_done);

    drop(session);
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), committed);
    assert_eq!(reopened.reports(), reports);
    assert_eq!(reopened.proclamations().len(), 2);
}

#[test]
fn stacked_cash_and_both_same_effect_pairs_replay_from_disk() {
    // 1. Stacked Cash carried from card 20 Profit + Open Las Villas.
    let dir = tempfile::tempdir().unwrap();
    let stacked_path = dir.path().join("fangio-stacked.json");
    let mut stacked = card_21_session(
        &stacked_path,
        &[
            "syndicate:construct",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
        ],
    );
    act(&mut stacked, "event:shaded");
    act(
        &mut stacked,
        "fangio:shaded:cash:havana:syndicate:underground:1",
    );
    act(&mut stacked, "fangio:shaded:open:las-villas");
    act(&mut stacked, "fangio:shaded:commit");
    let after_stacked = stacked.observe();
    assert_eq!(after_stacked.cash_available, 2);
    let held = HeldCash::on(&after_stacked.spaces);
    assert_eq!(held.len(), 1);
    assert_eq!((held[0].owner, held[0].cash), (Syndicate, 2));
    drop(stacked);
    assert_eq!(
        Session::open(&stacked_path, None).unwrap().observe(),
        after_stacked
    );

    // 2. Open + Open (La Habana closed by card 20 Profit Close + Las Villas closed by Construct).
    let open_path = dir.path().join("fangio-open-open.json");
    let mut open_pair = card_21_session(
        &open_path,
        &[
            "syndicate:construct",
            "profit",
            "profit:side:close",
            "profit:close:la-habana:casino:1",
            "profit:commit",
            "construct:las-villas:place",
        ],
    );
    let la_habana_before = open_pair
        .observe()
        .spaces
        .into_iter()
        .find(|s| s.id == "la-habana")
        .unwrap()
        .control();
    assert_eq!(la_habana_before, None);
    act(&mut open_pair, "event:shaded");
    act(&mut open_pair, "fangio:shaded:open:la-habana");
    act(&mut open_pair, "fangio:shaded:open:las-villas");
    act(&mut open_pair, "fangio:shaded:commit");
    let after_open = open_pair.observe();
    assert_eq!(
        after_open
            .spaces
            .iter()
            .find(|s| s.id == "la-habana")
            .unwrap()
            .control(),
        Some(Syndicate)
    );
    assert_eq!(after_open.cash_available, 4);
    drop(open_pair);
    assert_eq!(
        Session::open(&open_path, None).unwrap().observe(),
        after_open
    );

    // 3. Cash + Cash (Havana Directorio + Las Villas Government Troops).
    let cash_path = dir.path().join("fangio-cash-cash.json");
    let mut cash_pair = card_21_session(
        &cash_path,
        &["syndicate:construct", "construct:las-villas:place"],
    );
    let res_before = cash_pair.observe().resources;
    act(&mut cash_pair, "event:shaded");
    act(
        &mut cash_pair,
        "fangio:shaded:cash:havana:directorio:underground",
    );
    act(
        &mut cash_pair,
        "fangio:shaded:cash:las-villas:government:troops",
    );
    act(&mut cash_pair, "fangio:shaded:commit");
    let after_cash = cash_pair.observe();
    assert_eq!(after_cash.resources, res_before);
    assert_eq!(after_cash.cash_available, 2);
    drop(cash_pair);
    assert_eq!(
        Session::open(&cash_path, None).unwrap().observe(),
        after_cash
    );
}
