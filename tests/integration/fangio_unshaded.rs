//! #400: Fangio's unshaded Event (card 21) and Directorio's 2nd Eligible handoff.
//!
//! Independently worked expectations from the March 2019 Living Rules (§§1.6, 2.3.3–2.3.4,
//! 2.3.7, 5.1.3, 5.2, 7.2–7.3) and third-printing playbook p. 33:
//! - Card 21 *Fangio* unshaded: "Shift a City 1 level toward Active Opposition, 2 levels
//!   if a 26July piece is there." Any 26July piece counts (Underground Guerrilla, Active
//!   Guerrilla, or 26July Base), bounded by Active Opposition (-2).
//! - Cities only (`havana`, `camaguey-city`, `santiago`); Provinces and Economic Centers
//!   are excluded.
//! - On the played Havana-tie route after card 20 Construct (with or without Profit):
//!   - Havana (Pop 6): Active Support (+2), no 26July piece -> Passive Support (+1),
//!     Total Support -6 (Government -6, margin -6), Total Opposition unchanged.
//!   - Camagüey City (Pop 1): Passive Support (+1), no 26July piece -> Neutral (0),
//!     Total Support -1 (Government -1, margin -1), Total Opposition unchanged.
//!   - Santiago de Cuba (Pop 1): Passive Opposition (-1), 26July Active Guerrilla present
//!     -> stops at Active Opposition (-2) (1-level remainder), Total Support unchanged,
//!     Total Opposition +1 (26July +1, margin +1).
//! - Committing records Government's Event (`eligibility.government_box == Some(Event)`),
//!   makes Government Ineligible for card 22, and hands play to Directorio (2nd Eligible)
//!   with Pass and Operation with optional Special Activity for inspection (R 2.3.3–2.3.4).
//! - Preserves Editions, action reports, public Proclamations, exact-replay reopen during
//!   the Event and at the handoff, and refusal of wrong-seat, repeated, and stale
//!   submissions without mutation.
use super::persistence::{SPLIT, havana_tie};
use super::session::act;
use cuba_libre_unfolded::editions::Editions;
use cuba_libre_unfolded::faction_seats::{Brief, Player, Stands, View};
use cuba_libre_unfolded::reports::Action;
use cuba_libre_unfolded::{
    EventStatement, EventStatus, EventText, Faction, SequenceBox, Terrain, save::Session,
};
use serde_json::json;
use std::path::Path;

use Faction::{Directorio, Government, M26};

fn card_21_from_construct(path: &Path, with_profit: bool) -> Session {
    let mut session = havana_tie(path);
    act(&mut session, "event:shaded");
    act(&mut session, SPLIT);
    if with_profit {
        act(&mut session, "syndicate:construct");
        act(&mut session, "construct:las-villas:place");
        act(&mut session, "profit");
        act(&mut session, "profit:place:havana:syndicate:underground");
        act(&mut session, "profit:commit");
    } else {
        act(&mut session, "syndicate:construct");
        act(&mut session, "construct:las-villas:place");
    }
    act(&mut session, "end-construct");
    act(&mut session, "advance-card");
    assert_eq!(session.observe().current_card, 21);
    session
}

#[test]
fn unshaded_fangio_shifts_havana_and_hands_play_to_directorio_with_reports_editions_and_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fangio-havana.json");
    let mut session = card_21_from_construct(&path, true);
    let mut editions = Editions::from(&session.observe());

    // Publish a proclamation on card 21 before opening the Event; verify it persists
    // through opening, shift commit, handoff, and reopen.
    let opening = session.observe();
    assert_eq!(opening.owner, Government);
    assert_eq!(Stands::of(session.game()), Stands::Open);
    let statements = EventStatement::of(21);
    assert_eq!(statements[0].text, Some(EventText::Unshaded));
    assert_eq!(
        statements[0].played,
        "in this build, by Government or 26July or Directorio or Syndicate"
    );
    assert_eq!(statements[1].text, Some(EventText::Shaded));
    assert_eq!(
        statements[1].played,
        "in this build, by Government or 26July or Directorio or Syndicate"
    );
    session
        .publish_as_human(Government, opening.revision, 21, "Fangio is announced.")
        .unwrap();

    // Open unshaded Fangio: commits nothing on the board yet.
    act(&mut session, "event:unshaded");
    let open = session.observe();
    assert_eq!(open.spaces, opening.spaces);
    assert_eq!(open.standings, opening.standings);
    assert_eq!(open.owner, Government);
    assert_eq!(open.executing, Some(Government));
    assert_eq!(open.event_executor, Some(Government));
    assert_eq!(
        open.cards.current.status,
        EventStatus::InProgress {
            faction: Government,
            text: EventText::Unshaded,
        }
    );

    // Offers all 3 Cities plus Government's side decisions; Provinces and ECs are excluded.
    // Syndicate, whose Cash Profit carried onto card 21, may transfer it.
    let own = open.choices.iter().filter(|c| c.owner == Government);
    let actions: Vec<&str> = own.map(|c| c.action()).collect();
    assert_eq!(
        actions,
        [
            "fangio:shift:havana",
            "fangio:shift:camaguey-city",
            "fangio:shift:santiago",
            "transfer",
            "remove",
        ]
    );
    for choice in open.choices.iter().filter(|c| c.site.is_some()) {
        let space_id = choice.space().expect("each shift choice targets a City");
        let space = open.spaces.iter().find(|s| s.id == space_id).unwrap();
        assert_eq!(space.terrain, Terrain::City);
    }
    // Space reasons explain Provinces and ECs as excluded.
    let province_reason = open
        .space_reasons
        .iter()
        .find(|r| r.space == "la-habana")
        .unwrap();
    assert!(
        province_reason.reason.contains("Province"),
        "{}",
        province_reason.reason
    );
    let ec_reason = open
        .space_reasons
        .iter()
        .find(|r| r.space == "ec-pinar-la-habana")
        .unwrap();
    assert!(
        ec_reason.reason.contains("Economic Center"),
        "{}",
        ec_reason.reason
    );

    // Same-build exact-replay reopen while unshaded Fangio is open.
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), open);

    // Check Havana (Pop 6, Active Support +2, no 26July piece) preview before committing.
    let havana_choice = open
        .choices
        .iter()
        .find(|c| c.action() == "fangio:shift:havana")
        .unwrap();
    let preview = havana_choice.preview.as_ref().unwrap();
    assert_eq!(preview.support.len(), 1);
    assert_eq!((preview.support[0].from, preview.support[0].to), (2, 1));
    assert_eq!(preview.support[0].label, "Active Support → Passive Support");
    let govt_before = opening.standings[Government.index()].score;
    let m26_before = opening.standings[M26.index()].score;
    assert_eq!(preview.standings.len(), 1);
    assert_eq!(preview.standings[0].faction, Government);
    assert_eq!(preview.standings[0].score_from, govt_before);
    assert_eq!(preview.standings[0].score_to, govt_before - 6);
    assert_eq!(preview.records, Some(SequenceBox::Event));
    let on_commit: Vec<&str> = preview.on_commit.iter().map(|i| i.text.as_str()).collect();
    assert!(
        on_commit.contains(&"Havana: Active Support → Passive Support"),
        "{on_commit:?}"
    );
    assert!(
        on_commit.contains(&"Records Event (R 2.3.4)"),
        "{on_commit:?}"
    );
    assert!(
        on_commit.contains(&"Government becomes Ineligible for card 22"),
        "{on_commit:?}"
    );
    assert!(
        preview
            .notes
            .iter()
            .any(|n| n.contains("Population 6") && n.contains("-6")),
        "{:?}",
        preview.notes
    );

    // Wrong-seat and stale submissions during open Event are refused without mutation.
    let saved_open = std::fs::read(&path).unwrap();
    assert!(
        session
            .submit(
                Directorio,
                open.revision,
                &format!("{}:fangio:shift:havana", open.revision)
            )
            .is_err()
    );
    assert!(
        session
            .submit(
                Government,
                opening.revision,
                &format!("{}:event:unshaded", opening.revision)
            )
            .is_err()
    );
    assert_eq!(session.observe(), open);
    assert_eq!(std::fs::read(&path).unwrap(), saved_open);

    // Commit Havana shift once -> Directorio becomes 2nd Eligible.
    act(&mut session, "fangio:shift:havana");
    let after = session.observe();
    let havana = after.spaces.iter().find(|s| s.id == "havana").unwrap();
    assert_eq!(havana.support, 1);
    assert_eq!(after.standings[Government.index()].score, govt_before - 6);
    assert_eq!(after.standings[M26.index()].score, m26_before);
    // Carried Profit Cash in Havana survives the Event.
    assert_eq!(after.cash_available, 3);
    assert_eq!(havana.cash.len(), 1);
    assert_eq!(after.owner, Directorio);
    assert_eq!(after.executing, None);
    assert_eq!(after.event_executor, Some(Government));
    assert_eq!(after.eligibility.government_box, Some(SequenceBox::Event));
    assert_eq!(
        after.cards.current.status,
        EventStatus::Resolved {
            faction: Government,
            text: EventText::Unshaded,
        }
    );
    let next = after.next.as_ref().expect("Directorio is next");
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Directorio, "2nd Eligible")
    );
    assert_eq!(
        next.options,
        ["Pass", "Operation (with or without a Special Activity)"]
    );
    assert_eq!(Stands::of(session.game()), Stands::Open);

    // Action report & Edition record Government's Event, City, shift, and standing change.
    let report = session.reports().pop().unwrap();
    assert_eq!(report.faction, Government);
    assert_eq!(report.action, Action::EventUnshaded);
    assert_eq!(report.card, 21);
    assert_eq!(report.card_title, "Fangio");
    assert_eq!(report.recorded, Some("Event"));
    assert!(report.complete);
    assert_eq!(report.spaces, ["Havana"]);
    assert_eq!(report.articles.len(), 1);
    assert_eq!(report.articles[0].title, "Fangio in Havana");
    assert!(
        report.articles[0].lines[0].contains("Active Support → Passive Support"),
        "{:?}",
        report.articles[0].lines
    );
    assert!(
        report.notes.iter().any(|n| n.title == "Victory totals"
            && n.lines
                .iter()
                .any(|l| l.contains("Government Total Support"))),
        "{:?}",
        report.notes
    );
    assert!(
        report.notes.iter().any(|n| n.title == "Eligibility"
            && n.lines
                .iter()
                .any(|l| l == "Government recorded the Event.")
            && n.lines
                .iter()
                .any(|l| l == "Next: Directorio, 2nd Eligible.")),
        "{:?}",
        report.notes
    );

    // Editions capture the completed Event report when Government is agent-held.
    let human_plays = [false, true, true, true];
    editions.decided(
        &open,
        Government,
        |rev| session.reports_since(rev),
        human_plays,
    );
    editions.decided(
        &after,
        Government,
        |rev| session.reports_since(rev),
        human_plays,
    );
    assert!(editions.due());
    editions.open_next();
    let (_, shown) = editions.open().expect("Fangio edition is open");
    assert_eq!(shown.report.card, 21);
    assert_eq!(shown.report.articles[0].title, "Fangio in Havana");

    // Directorio's faction-seat view & proclamations at handoff.
    let dr_view = View::of(
        &after,
        session.reports(),
        session.proclamations(),
        Directorio,
        [Player::Agent, Player::Human, Player::Agent, Player::Human],
    );
    assert_eq!(dr_view.decision.faction, Some(Directorio));
    assert_eq!(dr_view.decision.stands, Stands::Open);
    assert!(dr_view.decision.yours);
    assert!(
        dr_view.decision.note.contains("2nd Eligible"),
        "{}",
        dr_view.decision.note
    );
    assert!(dr_view.proclamations.can_publish);
    assert_eq!(dr_view.proclamations.published.len(), 1);
    let dr_actions: Vec<(&str, bool)> = dr_view
        .choices
        .iter()
        .map(|c| (c.id.split_once(':').unwrap().1, c.supported))
        .collect();
    assert_eq!(
        dr_actions,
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
    let dr_json = serde_json::to_value(&dr_view).unwrap();
    assert_eq!(dr_json["state"]["fangio"]["shift"]["space"], "havana");
    assert_eq!(dr_json["state"]["fangio"]["shift"]["from"], 2);
    assert_eq!(dr_json["state"]["fangio"]["shift"]["to"], 1);
    assert_eq!(
        dr_json["results"].as_array().unwrap().last().unwrap()["articles"][0]["title"],
        "Fangio in Havana"
    );

    // Directorio's seat brief reflects post-shift standings and carried Cash.
    let dr_brief = Brief::of(&after, Directorio);
    assert_eq!(dr_brief.faction, Directorio);
    assert_eq!(dr_brief.revision, after.revision);
    assert_eq!(dr_brief.cash.available, 3);
    assert_eq!(dr_brief.cash.held.len(), 1);
    let govt_rival = dr_brief
        .rivals
        .iter()
        .find(|r| r.standing.faction == Government)
        .unwrap();
    assert_eq!(govt_rival.standing.score, govt_before - 6);
    assert_eq!(govt_rival.standing, after.standings[Government.index()]);

    // Directorio can publish its own proclamation at handoff.
    session
        .publish(
            Directorio,
            after.revision,
            21,
            "Directorio notes Havana's shift.",
        )
        .unwrap();

    // Repeated, wrong-seat, and stale submissions at handoff are refused without mutation.
    let saved_handoff = std::fs::read(&path).unwrap();
    assert!(
        session
            .submit(
                Government,
                open.revision,
                &format!("{}:fangio:shift:havana", open.revision)
            )
            .is_err()
    );
    assert!(
        session
            .submit(
                Government,
                after.revision,
                &format!("{}:fangio:shift:santiago", after.revision)
            )
            .is_err()
    );
    assert!(
        session
            .submit(
                Directorio,
                after.revision,
                &format!("{}:directorio:attack", after.revision)
            )
            .is_err()
    );
    assert_eq!(session.observe(), after);
    assert_eq!(std::fs::read(&path).unwrap(), saved_handoff);

    // Same-build exact-replay reopen at handoff restores the shifted City once (never shifts twice).
    drop(session);
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after);
    assert_eq!(
        reopened
            .observe()
            .spaces
            .iter()
            .find(|s| s.id == "havana")
            .unwrap()
            .support,
        1
    );
    assert_eq!(
        serde_json::to_value(reopened.proclamations()).unwrap(),
        json!([
            {"card": 21, "author": "Government", "text": "Fangio is announced."},
            {"card": 21, "author": "Directorio", "text": "Directorio notes Havana's shift."}
        ])
    );
}

#[test]
fn unshaded_fangio_santiago_one_level_remainder_stops_at_active_opposition() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fangio-santiago.json");
    let mut session = card_21_from_construct(&path, false);

    let opening = session.observe();
    let santiago0 = opening.spaces.iter().find(|s| s.id == "santiago").unwrap();
    assert_eq!((santiago0.population, santiago0.support), (1, -1));
    let govt0 = opening.standings[Government.index()].score;
    let m26_0 = opening.standings[M26.index()].score;

    act(&mut session, "event:unshaded");
    act(&mut session, "fangio:shift:santiago");

    let after = session.observe();
    let santiago1 = after.spaces.iter().find(|s| s.id == "santiago").unwrap();
    assert_eq!(santiago1.support, -2);
    assert_eq!(after.standings[Government.index()].score, govt0);
    assert_eq!(after.standings[M26.index()].score, m26_0 + 1);
    assert_eq!(after.owner, Directorio);
    let report = session.reports().pop().unwrap();
    assert_eq!(report.articles[0].title, "Fangio in Santiago de Cuba");
    assert!(
        report.articles[0].lines[0]
            .contains("Passive Opposition → Active Opposition (26July piece present; stops at Active Opposition)"),
        "{:?}",
        report.articles[0].lines
    );

    drop(session);
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after);
}
