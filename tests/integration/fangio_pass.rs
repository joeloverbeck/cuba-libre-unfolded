//! #433: Pass as Directorio and settle Fangio (card 21).
//!
//! Independently worked expectations from the March 2019 Living Rules (§§1.8, 2.3.3–2.3.4,
//! 2.3.7–2.3.8) and third-printing playbook p. 33:
//! - Starting from the accepted card 20 Construct with Profit route (`HAVANA_TIE_ACTIONS` +
//!   The Twelve shaded + split Havana return + Construct Las Villas + Profit placing Cash
//!   under Government's Troops in Havana + Finish + Advance to Fangio):
//!   - Directorio opens card 21 with 4 Resources, 10 Guerrillas Available, 1 Underground
//!     Guerrilla in Havana, 4 Underground Guerrillas + 1 Base in Camagüey Province;
//!     Government holds 1 Cash on Troops in Havana (`cash_available == 3`).
//! - After Government executes either Fangio Event (unshaded shifting Havana +2 → +1, or
//!   shaded opening Las Villas's Casino and placing 1 Cash under Directorio's Guerrilla
//!   in Havana), Directorio is 2nd Eligible and rightmost Eligible faction on card 21.
//! - Passing as Directorio grants +1 Resource capped at 49 (4 → 5; at 49 stays 49),
//!   records `SequenceBox::Pass` (`eligibility.directorio_box`), keeps Directorio Eligible,
//!   and ends card 21 with one Eligibility adjustment for card 22 (*Raúl*, R 2.3.7):
//!   - Government: Ineligible (`ExecutedEvent`)
//!   - 26July: Eligible (`NoOperationOrEvent`)
//!   - Directorio: Eligible (`Passed`)
//!   - Syndicate: Eligible (`NoOperationOrEvent`)
//! - Card 21 remains current and *Raúl* (card 22) remains readable in preview (Advance
//!   in this build is human-owned). Government's earlier Fangio Event remains intact as context.
//! - Editions emit Directorio's Pass report when Directorio is agent-held and stay silent
//!   when human-played. Exact-replay reopen restores the settled position, report and
//!   Eligibility once. Stale, repeated, wrong-seat and inspection-only submissions are
//!   refused without mutating the match or save.
use super::persistence::{SPLIT, havana_tie};
use super::session::act;
use cuba_libre_unfolded::editions::Editions;
use cuba_libre_unfolded::faction_seats::{Host, Player, SeatState, Stands, Table, View};
use cuba_libre_unfolded::reports::{Action, Report};
use cuba_libre_unfolded::{
    CardEndEligibility, EligibilityReason, Faction, Game, ResourceChange, SequenceBox,
    save::{Proclamation, Session},
};
use std::path::Path;
use std::time::Instant;

pub(super) struct SessionTable<'a>(pub(super) &'a mut Session);

impl Table for SessionTable<'_> {
    fn game(&self) -> &Game {
        self.0.game()
    }
    fn reports(&self) -> Vec<Report> {
        self.0.reports()
    }
    fn proclamations(&self) -> &[Proclamation] {
        self.0.proclamations()
    }
    fn settled(&self) -> bool {
        true
    }
    fn commit(&mut self, faction: Faction, revision: u64, choice: &str) -> Result<(), String> {
        self.0
            .submit(faction, revision, choice)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    fn publish(
        &mut self,
        faction: Faction,
        revision: u64,
        card: u8,
        text: &str,
    ) -> Result<(), String> {
        self.0
            .publish(faction, revision, card, text)
            .map_err(|e| e.to_string())
    }
}

use Faction::{Directorio, Government, M26, Syndicate};

/// Accepted #403 card 21 opening: Construct Las Villas + Profit Cash under Government Troops.
fn card_21_accepted_opening(path: &Path) -> Session {
    advance_to_fangio(havana_tie(path))
}

pub(super) fn advance_to_fangio(mut session: Session) -> Session {
    for action in [
        "event:shaded",
        SPLIT,
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:government:troops",
        "profit:commit",
        "end-construct",
        "advance-card",
    ] {
        act(&mut session, action);
    }
    let opening = session.observe();
    assert_eq!(opening.current_card, 21);
    assert_eq!(opening.resources[Directorio.index()], 4);
    assert_eq!(opening.cash_available, 3);
    session
}

fn expected_card_22_eligibility() -> [CardEndEligibility; 4] {
    [
        CardEndEligibility {
            faction: Government,
            eligible: false,
            reason: EligibilityReason::ExecutedEvent,
        },
        CardEndEligibility {
            faction: M26,
            eligible: true,
            reason: EligibilityReason::NoOperationOrEvent,
        },
        CardEndEligibility {
            faction: Directorio,
            eligible: true,
            reason: EligibilityReason::Passed,
        },
        CardEndEligibility {
            faction: Syndicate,
            eligible: true,
            reason: EligibilityReason::NoOperationOrEvent,
        },
    ]
}

fn assert_pass_preview_and_settle(
    session: &mut Session,
    path: &Path,
    expected_cash_available: u8,
    unshaded: bool,
) {
    let handoff = session.observe();
    assert_eq!(handoff.current_card, 21);
    assert_eq!(handoff.preview_card, Some(22));
    assert_eq!(handoff.owner, Directorio);
    assert_eq!(handoff.resources[Directorio.index()], 4);
    assert_eq!(Stands::of(session.game()), Stands::Open);

    // Preview of Pass before committing: +1 Resource (4 → 5), Pass box, all four card 22
    // Eligibility adjustments, and rule notes.
    let pass = handoff
        .choices
        .iter()
        .find(|c| c.action() == "directorio:pass")
        .expect("directorio:pass is offered at Directorio handoff");
    assert!(pass.supported);
    assert_eq!(pass.owner, Directorio);
    assert!(pass.explanation.contains("(4 → 5)"), "{}", pass.explanation);
    let preview = pass.preview.as_ref().expect("Pass has a checked preview");
    assert_eq!(
        preview.resources,
        [ResourceChange {
            faction: Directorio,
            from: 4,
            to: 5,
        }]
    );
    assert_eq!(preview.records, Some(SequenceBox::Pass));
    assert_eq!(preview.next_card, Some(expected_card_22_eligibility()));
    assert_eq!(preview.next, None);
    let on_commit: Vec<&str> = preview.on_commit.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(
        on_commit,
        [
            "Directorio Resources 4 → 5",
            "Records Pass (R 2.3.3)",
            "Government · Ineligible for card 22 · executed the Event",
            "26July · Eligible for card 22 · took no Operation or Event",
            "Directorio · Eligible for card 22 · Passed",
            "Syndicate · Eligible for card 22 · took no Operation or Event",
        ]
    );

    // Wrong-seat and inspection-only submissions before Pass are refused without mutation.
    let saved_handoff = std::fs::read(path).unwrap();
    for (seat, action) in [
        (Government, "directorio:pass"),
        (M26, "directorio:pass"),
        (Syndicate, "directorio:pass"),
        (Directorio, "directorio:march"),
        (Directorio, "cash-transfer"),
    ] {
        assert!(
            session
                .submit(
                    seat,
                    handoff.revision,
                    &format!("{}:{action}", handoff.revision)
                )
                .is_err(),
            "{seat:?} submitting {action} must be refused"
        );
    }
    assert_eq!(session.observe(), handoff);
    assert_eq!(std::fs::read(path).unwrap(), saved_handoff);

    // Track editions under both human-played and agent-held Directorio policies.
    let mut human_editions = Editions::from(&handoff);
    let mut agent_editions = Editions::from(&handoff);

    // Commit Pass as Directorio.
    session
        .submit(Directorio, handoff.revision, &pass.id)
        .expect("Directorio commits Pass");
    let settled = session.observe();
    assert_eq!(settled.revision, handoff.revision + 1);
    assert_eq!(settled.current_card, 21);
    assert_eq!(settled.preview_card, Some(22));
    assert_eq!(settled.cards.current.number, 21);
    assert_eq!(settled.cards.current.title, "Fangio");
    assert_eq!(settled.cards.preview.as_ref().unwrap().number, 22);
    assert_eq!(settled.cards.preview.as_ref().unwrap().title, "Raúl");
    assert_eq!(settled.resources[Directorio.index()], 5);
    assert_eq!(settled.cash_available, expected_cash_available);
    assert_eq!(settled.passed, [false, false, true, false]);
    assert_eq!(
        settled.recorded_resources,
        [ResourceChange {
            faction: Directorio,
            from: 4,
            to: 5,
        }]
    );
    assert_eq!(settled.eligibility.government_box, Some(SequenceBox::Event));
    assert_eq!(settled.eligibility.directorio_box, Some(SequenceBox::Pass));
    assert_eq!(settled.eligibility.eligible, [false, true, true, true]);
    assert_eq!(
        settled.eligibility.next_card,
        Some(expected_card_22_eligibility())
    );
    assert_eq!(settled.next, None);
    super::raul::assert_only_advance(&settled);
    assert_eq!(Stands::of(session.game()), Stands::Card);

    // Government's earlier Fangio Event stays intact as context.
    if unshaded {
        assert_eq!(
            settled
                .fangio
                .as_ref()
                .and_then(|f| f.shift.as_ref())
                .map(|s| (s.space.as_str(), s.from, s.to)),
            Some(("havana", 2, 1))
        );
    } else {
        let fs = settled
            .fangio_shaded
            .as_ref()
            .expect("shaded Fangio context retained");
        assert!(fs.committed);
        assert_eq!(fs.record.len(), 2);
    }

    // Action report records Directorio's Pass and card 22 Eligibility adjustment.
    let reports = session.reports();
    let pass_report = reports.last().expect("Pass report present");
    assert_eq!(pass_report.faction, Directorio);
    assert_eq!(pass_report.action, Action::Pass);
    assert_eq!(pass_report.card, 21);
    assert_eq!(pass_report.card_title, "Fangio");
    assert_eq!(pass_report.recorded, Some("Pass"));
    assert!(pass_report.complete);
    assert_eq!(
        pass_report.summary.as_deref(),
        Some("Directorio receives 1 Resource, 4 → 5.")
    );
    let elig_note = pass_report
        .notes
        .iter()
        .find(|n| n.title == "Eligibility")
        .expect("Eligibility note present");
    assert!(
        elig_note
            .lines
            .iter()
            .any(|l| l == "Directorio is in the Pass box."),
        "{:?}",
        elig_note.lines
    );
    assert!(
        elig_note
            .lines
            .iter()
            .any(|l| l
                == "Card 22: 26July, Directorio and Syndicate Eligible, Government Ineligible."),
        "{:?}",
        elig_note.lines
    );

    // Edition policy: silent when human plays Directorio; emits Edition when agent holds it.
    human_editions.decided(
        &settled,
        Directorio,
        |rev| session.reports_since(rev),
        [true, true, true, true],
    );
    assert!(!human_editions.due());

    agent_editions.decided(
        &settled,
        Directorio,
        |rev| session.reports_since(rev),
        [true, true, false, true],
    );
    assert!(agent_editions.due());
    agent_editions.open_next();
    let (_, edition) = agent_editions.open().expect("Directorio Pass edition open");
    assert_eq!(edition.report.faction, Directorio);
    assert_eq!(edition.report.action, Action::Pass);
    assert_eq!(edition.report.card, 21);
    assert_eq!(
        edition.report.summary.as_deref(),
        Some("Directorio receives 1 Resource, 4 → 5.")
    );

    // Faction-seat views for every faction show settled card 21, Raúl in preview,
    // Government Ineligible, 26July/Syndicate/Directorio Eligible, Government's Event
    // context, and Directorio's Pass report.
    let players = [Player::Human, Player::Human, Player::Agent, Player::Human];
    // Settled card 21 closes proclamations, clears decision.faction, and keeps held seats
    // at AtTable / Awaiting rather than BuildEnds (#433 spec review).
    let mut host: Host<usize> = Host::new();
    let now = Instant::now();
    host.hand_over(Directorio);
    assert_eq!(
        host.state(Directorio, session.game(), now),
        SeatState::Awaiting
    );
    let join = host.receive(
        r#"{"op":"join","faction":"directorio"}"#,
        1,
        &mut SessionTable(session),
        now,
    );
    assert_eq!(join[0].1["status"], "joined", "{join:?}");
    assert_eq!(
        host.state(Directorio, session.game(), now),
        SeatState::AtTable
    );
    assert!(
        session
            .publish(
                Directorio,
                settled.revision,
                21,
                "Too late after Pass settled card 21."
            )
            .is_err()
    );
    for seat in Faction::ALL {
        let view = View::of(
            &settled,
            session.reports(),
            session.proclamations(),
            seat,
            players,
        );
        assert_eq!(view.decision.stands, Stands::Card);
        assert_eq!(view.decision.faction, None);
        assert!(!view.decision.yours);
        assert!(!view.proclamations.can_publish);
        assert!(
            view.decision.note.contains("Raúl"),
            "{seat:?}: {}",
            view.decision.note
        );
        assert!(view.choices.is_empty(), "{seat:?}: {:?}", view.choices);
        assert_eq!(view.state.current_card.facts.number, 21);
        assert_eq!(view.state.preview_card.as_ref().unwrap().facts.number, 22);
        assert_eq!(
            view.state.preview_card.as_ref().unwrap().facts.title,
            "Raúl"
        );
        assert_eq!(view.state.eligibility.eligible, [false, true, true, true]);
        assert_eq!(
            view.state.eligibility.directorio_box,
            Some(SequenceBox::Pass)
        );
        assert_eq!(
            view.state.eligibility.next_card,
            Some(expected_card_22_eligibility())
        );
        assert_eq!(view.results.last().unwrap().action, Action::Pass);
        assert_eq!(view.results.last().unwrap().faction, Directorio);
        if unshaded {
            assert!(view.state.fangio.as_ref().unwrap().is_resolved());
        } else {
            assert!(view.state.fangio_shaded.as_ref().unwrap().committed);
        }
    }

    // Stale, repeated, wrong-seat, and inspection-only submissions after settle are
    // refused without mutating the match or save.
    let saved_settled = std::fs::read(path).unwrap();
    for (seat, rev, action) in [
        (Directorio, handoff.revision, "directorio:pass"),
        (Directorio, settled.revision, "directorio:pass"),
        (Directorio, settled.revision, "directorio:march"),
        (Directorio, settled.revision, "cash-transfer"),
        (Government, settled.revision, "directorio:pass"),
        (M26, settled.revision, "advance-card"),
    ] {
        assert!(
            session
                .submit(seat, rev, &format!("{rev}:{action}"))
                .is_err(),
            "{seat:?} at rev {rev} submitting {action} must be refused"
        );
    }
    assert_eq!(session.observe(), settled);
    assert_eq!(std::fs::read(path).unwrap(), saved_settled);

    // Exact-replay reopen restores the exact settled position, report and Eligibility
    // without running the adjustment or Pass income twice.
    let expected_reports = session.reports();
    let reopened = Session::open(path, None).expect("same-build reopen succeeds");
    assert_eq!(reopened.observe(), settled);
    assert_eq!(reopened.reports(), expected_reports);
    assert_eq!(reopened.observe().resources[Directorio.index()], 5);
    assert_eq!(
        reopened.observe().eligibility.next_card,
        Some(expected_card_22_eligibility())
    );
}

#[test]
fn directorio_passes_after_unshaded_fangio_and_settles_card_21() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fangio-unshaded-pass.json");
    let mut session = card_21_accepted_opening(&path);
    act(&mut session, "event:unshaded");
    act(&mut session, "fangio:shift:havana");
    assert_pass_preview_and_settle(&mut session, &path, 3, true);
}

#[test]
fn directorio_passes_after_shaded_fangio_and_settles_card_21() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fangio-shaded-pass.json");
    let mut session = card_21_accepted_opening(&path);
    act(&mut session, "event:shaded");
    act(&mut session, "fangio:shaded:open:las-villas");
    act(
        &mut session,
        "fangio:shaded:cash:havana:directorio:underground",
    );
    act(&mut session, "fangio:shaded:commit");
    assert_pass_preview_and_settle(&mut session, &path, 2, false);
}
