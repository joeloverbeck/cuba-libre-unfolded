//! #434: Play Directorio's ordinary paid Rally on Fangio (card 21).
//!
//! Independently worked expectations from the March 2019 Living Rules (§§1.4, 1.5.1,
//! 1.7–1.8, 2.3.4, 2.3.6–2.3.8, 3.1, 3.3.1, 4.4, 4.5.2) and third-printing playbook p. 33:
//! - Both Fangio Event endings (unshaded shifting Havana +2 → +1; shaded opening Las Villas
//!   Casino and placing Cash on Directorio's Havana Guerrilla; and the no-Cash two-Casino
//!   shaded route opening La Habana + Las Villas) offer `directorio:rally` (`supported: true`),
//!   `directorio:pass` (`supported: true`), and March, Attack, Terror, Subvert, Ambush and
//!   Assassinate for inspection (`supported: false`).
//! - Unshaded Fangio (Havana shifted to Passive Support, Pop 6, no Directorio Base, 1 DR
//!   Underground Guerrilla, 4 Resources, 10 Available): Havana is selectable for single
//!   recruitment (`paid-rally:havana:place:1`), paying 1 Resource (4 → 3), placing 1
//!   Underground Guerrilla (1 → 2 local, 10 → 9 Available), Government retains Control.
//! - Shaded Fangio (Havana stays Active Support): Havana is excluded (`Active Support blocks
//!   Rally.`). Camagüey Province (Passive Opposition, Pop 1, 1 DR Base, 4 DR Underground
//!   Guerrillas) offers `0..=2` recruitment, Base exchange (`base:2`), and `flip:0`.
//!   Recruiting 2 pays 1 Resource (4 → 3), local Guerrillas 4 → 6, Available 10 → 8,
//!   Directorio retains Control.
//! - On the two-Casino no-Cash shaded Fangio route (`cash_available == 4`), paid Rally
//!   finishes card 21 directly in the box "Operation after the Event" (R 2.3.4;
//!   Government & Directorio Ineligible, 26July & Syndicate Eligible, Raúl in preview),
//!   closes proclamations, clears `decision.faction`, leaves held seats at `AtTable` /
//!   `Awaiting`, preserves `.previous` as the exact pre-Finish save, and supports reopen.
//! - A Finish with zero payments is refused with nothing changed (#563), also after giving
//!   away the last Resource; after removing a needed piece, a paid space then finishes
//!   Rally with that removal kept.
//! - Intermediate #434 boundaries (until #435 and #436): Cash-bearing piece changes during
//!   Rally (holder removal, Cash-bearing flip/exchange) and `paid-rally:finish` after ≥ 1
//!   paid space while any faction holds Cash (R 2.3.6 Launder) remain visibly unsupported.
use super::persistence::{SPLIT, havana_tie};
use super::session::act;
use cuba_libre_unfolded::editions::Editions;
use cuba_libre_unfolded::faction_seats::{Host, Player, SeatState, Stands, Table, View};
use cuba_libre_unfolded::reports::{Action, Report};
use cuba_libre_unfolded::{
    CardEndEligibility, EligibilityReason, Faction, Game, Kind, RallyAction, RallyResolution,
    SequenceBox, State,
    save::{Proclamation, Session},
};
use std::path::Path;
use std::time::Instant;
use unfolded_record_replacement::previous_path;

struct SessionTable<'a>(&'a mut Session);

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
/// Directorio starts with 4 Resources, 10 Available Guerrillas; Government holds 1 Cash in Havana.
fn accepted_card_21_opening(path: &Path) -> Session {
    open_card_21_with_government_cash(havana_tie(path))
}

pub(super) fn open_card_21_with_government_cash(mut session: Session) -> Session {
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

/// Established no-Cash two-Casino shaded Fangio handoff (`cash_available == 4`):
/// card 20 closes La Habana's Casino via Profit Close and places Las Villas's closed Casino;
/// shaded Fangio opens both Casinos so zero Cash is on the map.
pub(super) fn two_casino_no_cash_shaded_handoff(path: &Path) -> Session {
    let mut session = havana_tie(path);
    for action in NO_CASH_FANGIO {
        act(&mut session, action);
    }
    let handoff = session.observe();
    assert_eq!(handoff.current_card, 21);
    assert_eq!(handoff.owner, Directorio);
    assert_eq!(handoff.cash_available, 4);
    assert_eq!(handoff.resources[Directorio.index()], 4);
    session
}

pub(super) const NO_CASH_FANGIO: &[&str] = &[
    "event:shaded",
    SPLIT,
    "syndicate:construct-profit",
    "profit",
    "profit:side:close",
    "profit:close:la-habana:casino:1",
    "profit:commit",
    "construct:las-villas:place",
    "end-construct",
    "advance-card",
    "event:shaded",
    "fangio:shaded:open:la-habana",
    "fangio:shaded:open:las-villas",
    "fangio:shaded:commit",
];

fn expected_card_22_rally_eligibility() -> [CardEndEligibility; 4] {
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
            eligible: false,
            reason: EligibilityReason::ExecutedRally,
        },
        CardEndEligibility {
            faction: Syndicate,
            eligible: true,
            reason: EligibilityReason::NoOperationOrEvent,
        },
    ]
}

fn count_piece(
    obs: &cuba_libre_unfolded::Observation,
    space_id: &str,
    faction: Faction,
    kind: Kind,
    state: Option<State>,
) -> u8 {
    obs.spaces
        .iter()
        .find(|s| s.id == space_id)
        .unwrap()
        .pieces
        .iter()
        .filter(|p| p.faction == faction && p.kind == kind && state.is_none_or(|st| p.state == st))
        .map(|p| p.count)
        .sum()
}

fn available_count(obs: &cuba_libre_unfolded::Observation, faction: Faction, kind: Kind) -> u8 {
    obs.available
        .iter()
        .filter(|p| p.faction == faction && p.kind == kind)
        .map(|p| p.count)
        .sum()
}

fn space_reason<'a>(obs: &'a cuba_libre_unfolded::Observation, space_id: &str) -> &'a str {
    obs.space_reasons
        .iter()
        .find(|r| r.space == space_id)
        .unwrap_or_else(|| panic!("no space_reason for {space_id}"))
        .reason
        .as_str()
}

fn assert_handoff_menu(obs: &cuba_libre_unfolded::Observation, expect_cash_transfer: bool) {
    let actual: Vec<(&str, bool)> = obs
        .choices
        .iter()
        .map(|c| (c.action(), c.supported))
        .collect();
    let mut expected = vec![
        ("directorio:pass", true),
        ("directorio:rally", true),
        ("directorio:march", false),
        ("directorio:attack", false),
        ("directorio:terror", false),
        ("directorio:subvert", false),
        ("directorio:ambush", false),
        ("directorio:assassinate", false),
    ];
    if expect_cash_transfer {
        expected.push(("cash-transfer", false));
    }
    assert_eq!(actual, expected);
}

#[test]
fn both_fangio_event_endings_offer_rally_and_apply_live_havana_and_camaguey_rules() {
    let dir = tempfile::tempdir().unwrap();

    // 1. Accepted unshaded Fangio (Havana shifts Active Support +2 -> Passive Support +1).
    let unshaded_path = dir.path().join("unshaded.json");
    let mut unshaded = accepted_card_21_opening(&unshaded_path);
    act(&mut unshaded, "event:unshaded");
    act(&mut unshaded, "fangio:shift:havana");
    let handoff = unshaded.observe();
    assert_handoff_menu(&handoff, true);

    act(&mut unshaded, "directorio:rally");
    let open = unshaded.observe();
    assert_eq!(open.owner, Directorio);
    assert_eq!(open.executing, Some(Directorio));
    assert_eq!(open.operation, "Directorio executes Rally");
    assert_eq!(open.next, None);
    assert!(open.paid_rally.is_some());

    // Havana (now Passive Support, no DR Base) offers single recruitment only.
    let havana_choices: Vec<(&str, bool)> = open
        .choices
        .iter()
        .filter(|c| c.space() == Some("havana"))
        .map(|c| (c.action(), c.supported))
        .collect();
    assert_eq!(havana_choices, [("paid-rally:havana:place:1", true)]);
    assert_eq!(
        space_reason(&open, "havana"),
        "Rally costs 1 Resource (R 3.3.1)."
    );
    assert_eq!(
        space_reason(&open, "ec-pinar-la-habana"),
        "No Rally in economic centers."
    );
    assert_eq!(
        space_reason(&open, "sierra-maestra"),
        "Active Opposition blocks Rally."
    );

    // Faction seat view matches the authoritative choices and reasons.
    let dr_view = View::of(
        &open,
        unshaded.reports(),
        unshaded.proclamations(),
        Directorio,
        [Player::Human; 4],
    );
    assert_eq!(dr_view.decision.stands, Stands::Open);
    assert_eq!(dr_view.decision.faction, Some(Directorio));
    assert!(dr_view.decision.yours);
    assert!(
        dr_view
            .choices
            .iter()
            .any(|c| c.id.ends_with(":paid-rally:havana:place:1") && c.supported)
    );
    assert!(
        dr_view
            .choices
            .iter()
            .any(|c| c.id.ends_with(":cash-transfer") && !c.supported)
    );

    // Recruit 1 in Havana: 1 Resource (4 -> 3), 1 -> 2 DR Underground Guerrillas, 10 -> 9 Available,
    // Government retains Control.
    let before_havana_rev = open.revision;
    act(&mut unshaded, "paid-rally:havana:place:1");
    let after_havana = unshaded.observe();
    assert_eq!(after_havana.resources[Directorio.index()], 3);
    assert_eq!(
        count_piece(
            &after_havana,
            "havana",
            Directorio,
            Kind::Guerrilla,
            Some(State::Underground)
        ),
        2
    );
    assert_eq!(
        available_count(&after_havana, Directorio, Kind::Guerrilla),
        9
    );
    assert_eq!(
        after_havana
            .spaces
            .iter()
            .find(|s| s.id == "havana")
            .unwrap()
            .control(),
        Some(Government)
    );
    assert_eq!(
        space_reason(&after_havana, "havana"),
        "Rally paid here (R 3.1)."
    );
    assert!(
        !after_havana
            .choices
            .iter()
            .any(|c| c.space() == Some("havana"))
    );

    // Previously paid space and stale revision are refused without mutation.
    let saved_after_havana = std::fs::read(&unshaded_path).unwrap();
    assert!(
        unshaded
            .submit(
                Directorio,
                after_havana.revision,
                &format!("{}:paid-rally:havana:place:1", after_havana.revision)
            )
            .is_err()
    );
    assert!(
        unshaded
            .submit(
                Directorio,
                before_havana_rev,
                &format!("{before_havana_rev}:paid-rally:havana:place:1")
            )
            .is_err()
    );
    assert_eq!(std::fs::read(&unshaded_path).unwrap(), saved_after_havana);
    // R 2.3.6 Launder (#436): Government holds 1 Cash in Havana (other-faction Cash only), so
    // Finish Rally closes the payment step and opens pending Launder before Eligibility adjusts.
    let finish = after_havana
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:finish")
        .expect("Finish Rally offered");
    assert!(finish.supported);
    assert!(
        finish.explanation.contains("2.3.6") && finish.explanation.contains("Launder"),
        "{}",
        finish.explanation
    );
    act(&mut unshaded, "paid-rally:finish");
    let unshaded_launder = unshaded.observe();
    assert!(
        unshaded_launder
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.launder_pending)
    );
    assert!(unshaded_launder.executing.is_none());
    assert!(unshaded_launder.space_reasons.is_empty());
    assert!(unshaded_launder.eligibility.next_card.is_none());
    assert!(
        unshaded_launder
            .choices
            .iter()
            .all(|c| c.action() != "paid-rally:launder:own")
    );
    let gov_launder = unshaded_launder
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:launder:other")
        .expect("other-faction Launder inspection offered");
    assert!(!gov_launder.supported);
    assert_eq!(gov_launder.label, "Launder · Government Cash");
    assert!(gov_launder.explanation.contains("Limited Operation"));
    assert!(gov_launder.explanation.contains("Construct"));
    assert!(
        unshaded
            .submit(Directorio, unshaded_launder.revision, &gov_launder.id)
            .is_err()
    );
    assert_eq!(unshaded.observe(), unshaded_launder);
    act(&mut unshaded, "paid-rally:decline-launder");
    let unshaded_done = unshaded.observe();
    assert_eq!(
        unshaded_done.eligibility.eligible,
        [false, true, false, true]
    );
    assert_eq!(unshaded_done.cash_available, 3);
    super::raul::assert_only_advance(&unshaded_done);

    // 2. Accepted shaded Fangio (Las Villas Casino opens, DR Havana Guerrilla gets Cash).
    let shaded_path = dir.path().join("shaded.json");
    let mut shaded = accepted_card_21_opening(&shaded_path);
    act(&mut shaded, "event:shaded");
    act(&mut shaded, "fangio:shaded:open:las-villas");
    act(
        &mut shaded,
        "fangio:shaded:cash:havana:directorio:underground",
    );
    act(&mut shaded, "fangio:shaded:commit");
    let shaded_handoff = shaded.observe();
    assert_handoff_menu(&shaded_handoff, true);

    act(&mut shaded, "directorio:rally");
    let shaded_open = shaded.observe();
    // Havana remains Active Support -> excluded from Rally.
    assert_eq!(
        space_reason(&shaded_open, "havana"),
        "Active Support blocks Rally."
    );
    assert!(
        !shaded_open
            .choices
            .iter()
            .any(|c| c.space() == Some("havana"))
    );

    // Camagüey Province (Passive Opposition, Pop 1, 1 DR Base, 4 Underground DR Guerrillas):
    // offers 0..=2 recruitment, Base exchange (base:2), and flip:0.
    let cam_choices: Vec<(&str, bool)> = shaded_open
        .choices
        .iter()
        .filter(|c| c.space() == Some("camaguey-province"))
        .map(|c| (c.action(), c.supported))
        .collect();
    assert_eq!(
        cam_choices,
        [
            ("paid-rally:camaguey-province:place:0", true),
            ("paid-rally:camaguey-province:place:1", true),
            ("paid-rally:camaguey-province:place:2", true),
            ("paid-rally:camaguey-province:base:2", true),
            ("paid-rally:camaguey-province:flip:0", true),
        ]
    );

    // #435: Voluntary removal of Directorio's Cash holder in Havana is now supported with
    // explicit R 4.5.2 Cash destination choices; bare `:holder:1` without a destination stays refused.
    act(&mut shaded, "remove");
    let removal = shaded.observe();
    let holder_lead = removal
        .choices
        .iter()
        .find(|c| c.action() == "remove:havana:underground:1:holder:1")
        .unwrap();
    assert!(!holder_lead.supported);
    let holder_dests: Vec<&str> = removal
        .choices
        .iter()
        .filter(|c| {
            c.action()
                .starts_with("remove:havana:underground:1:holder:1:cash:")
                && c.supported
        })
        .map(|c| c.action())
        .collect();
    assert_eq!(
        holder_dests,
        [
            "remove:havana:underground:1:holder:1:cash:government:troops",
            "remove:havana:underground:1:holder:1:cash:government:troops:1",
            "remove:havana:underground:1:holder:1:cash:government:police",
            "remove:havana:underground:1:holder:1:cash:syndicate:underground",
            "remove:havana:underground:1:holder:1:cash:available",
        ]
    );
    let removal_saved = std::fs::read(&shaded_path).unwrap();
    assert!(
        shaded
            .submit(Directorio, removal.revision, &holder_lead.id)
            .is_err()
    );
    assert_eq!(std::fs::read(&shaded_path).unwrap(), removal_saved);
    act(&mut shaded, "done-removal");

    // Recruit 2 in Camagüey Province: 1 Resource (4 -> 3), 4 -> 6 local, 10 -> 8 Available,
    // Directorio retains Control; Finish opens R 2.3.6 pending Launder with both Cash sources.
    act(&mut shaded, "paid-rally:camaguey-province:place:2");
    let after_cam = shaded.observe();
    assert_eq!(after_cam.resources[Directorio.index()], 3);
    assert_eq!(
        count_piece(
            &after_cam,
            "camaguey-province",
            Directorio,
            Kind::Guerrilla,
            Some(State::Underground)
        ),
        6
    );
    assert_eq!(available_count(&after_cam, Directorio, Kind::Guerrilla), 8);
    assert_eq!(
        after_cam
            .spaces
            .iter()
            .find(|s| s.id == "camaguey-province")
            .unwrap()
            .control(),
        Some(Directorio)
    );
    let shaded_finish = after_cam
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:finish")
        .unwrap();
    assert!(shaded_finish.supported);
    assert!(shaded_finish.explanation.contains("2.3.6"));
    act(&mut shaded, "paid-rally:finish");
    let shaded_launder = shaded.observe();
    assert!(
        shaded_launder
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.launder_pending)
    );
    assert!(
        shaded_launder
            .choices
            .iter()
            .any(|c| c.action() == "paid-rally:launder:own" && !c.supported)
    );
    assert!(
        shaded_launder
            .choices
            .iter()
            .any(|c| c.action() == "paid-rally:launder:other" && !c.supported)
    );
    act(&mut shaded, "paid-rally:decline-launder");
    let shaded_done = shaded.observe();
    assert_eq!(shaded_done.eligibility.eligible, [false, true, false, true]);
    assert_eq!(shaded_done.cash_available, 2);
}

#[test]
fn two_casino_no_cash_route_completes_paid_rally_reopens_and_recovers_previous_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("no-cash-rally.json");
    let mut session = two_casino_no_cash_shaded_handoff(&path);
    let handoff = session.observe();
    assert_handoff_menu(&handoff, false);

    // Open paid Rally, recruit 2 in Camagüey Province, and recruit 1 in Matanzas.
    act(&mut session, "directorio:rally");
    let rally_open = session.observe();
    let mut human_editions = Editions::from(&rally_open);
    let mut agent_editions = Editions::from(&rally_open);

    act(&mut session, "paid-rally:camaguey-province:place:2");
    let after_cam = session.observe();
    assert_eq!(after_cam.resources[Directorio.index()], 3);
    assert_eq!(
        count_piece(
            &after_cam,
            "camaguey-province",
            Directorio,
            Kind::Guerrilla,
            Some(State::Underground)
        ),
        6
    );

    // Reopen mid-Rally from same-build save.
    drop(session);
    let mut session = Session::open(&path, None).expect("reopen mid-Rally");
    assert_eq!(session.observe(), after_cam);

    // Pay a second space (Matanzas: Neutral, no DR Base -> single recruit).
    act(&mut session, "paid-rally:matanzas:place:1");
    let pre_finish = session.observe();
    assert_eq!(pre_finish.resources[Directorio.index()], 2);
    assert_eq!(
        count_piece(
            &pre_finish,
            "matanzas",
            Directorio,
            Kind::Guerrilla,
            Some(State::Underground)
        ),
        1
    );
    assert_eq!(available_count(&pre_finish, Directorio, Kind::Guerrilla), 7);
    let pre_finish_bytes = std::fs::read(&path).unwrap();

    // No Cash on map (cash_available == 4) -> Finish Rally is supported and previews card 22 Eligibility.
    let finish = pre_finish
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:finish")
        .unwrap();
    assert!(finish.supported);
    let preview = finish.preview.as_ref().expect("Finish Rally preview");
    assert_eq!(preview.records, Some(SequenceBox::OperationAfterEvent));
    assert_eq!(
        preview.next_card,
        Some(expected_card_22_rally_eligibility())
    );

    // Commit Finish Rally.
    act(&mut session, "paid-rally:finish");
    let settled = session.observe();
    assert_eq!(settled.current_card, 21);
    assert_eq!(settled.preview_card, Some(22));
    assert_eq!(settled.cards.current.title, "Fangio");
    assert_eq!(settled.cards.preview.as_ref().unwrap().title, "Raúl");
    assert_eq!(settled.resources[Directorio.index()], 2);
    assert_eq!(settled.eligibility.government_box, Some(SequenceBox::Event));
    assert_eq!(
        settled.eligibility.directorio_box,
        Some(SequenceBox::OperationAfterEvent)
    );
    assert_directorio_rally_recorded(&settled);
    assert_eq!(settled.eligibility.eligible, [false, true, false, true]);
    assert_eq!(
        settled.eligibility.next_card,
        Some(expected_card_22_rally_eligibility())
    );
    super::raul::assert_only_advance(&settled);
    assert_eq!(settled.next, None);
    assert_eq!(Stands::of(session.game()), Stands::Card);
    assert_eq!(
        settled.paid_rally.as_ref().map(|r| r.resolutions.clone()),
        Some(vec![
            RallyResolution::simple("camaguey-province".into(), RallyAction::Place(2)),
            RallyResolution::simple("matanzas".into(), RallyAction::Place(1)),
        ])
    );

    // Settled card 21 closes proclamations, clears decision.faction, and keeps held seats AtTable/Awaiting.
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
        &mut SessionTable(&mut session),
        now,
    );
    assert_eq!(join[0].1["status"], "joined", "{join:?}");
    assert_eq!(
        host.state(Directorio, session.game(), now),
        SeatState::AtTable
    );
    for faction in Faction::ALL {
        let view = View::of(
            &settled,
            session.reports(),
            session.proclamations(),
            faction,
            [Player::Human; 4],
        );
        assert_eq!(view.decision.stands, Stands::Card);
        assert_eq!(view.decision.faction, None);
        assert!(!view.decision.yours);
        assert!(!view.proclamations.can_publish);
    }
    assert!(
        session
            .publish(
                Directorio,
                settled.revision,
                21,
                "Too late after card 21 ended."
            )
            .is_err()
    );

    // Report and Edition policy.
    let reports = session.reports();
    let report = reports.last().expect("Rally report");
    assert_eq!(report.card, 21);
    assert_eq!(report.faction, Directorio);
    assert_eq!(report.action, Action::PaidRally);
    assert_eq!(report.recorded, Some("Operation after the Event"));
    assert!(report.complete);
    let elig_note = report
        .notes
        .iter()
        .find(|n| n.title == "Eligibility")
        .unwrap();
    assert!(
        elig_note.lines.iter().any(|l| l
            == "Card 22: 26July and Syndicate Eligible, Government and Directorio Ineligible."),
        "{:?}",
        elig_note.lines
    );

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
    let (_, ed) = agent_editions
        .open()
        .expect("agent-held Directorio Rally emits Edition");
    assert_eq!(ed.report.action, Action::PaidRally);

    // Stale, duplicate and wrong-seat refusals after Finish leave state and save intact.
    let settled_bytes = std::fs::read(&path).unwrap();
    for (seat, rev, action) in [
        (Directorio, pre_finish.revision, "paid-rally:finish"),
        (Directorio, settled.revision, "paid-rally:finish"),
        (Directorio, settled.revision, "directorio:pass"),
        (Government, settled.revision, "advance-card"),
    ] {
        assert!(
            session
                .submit(seat, rev, &format!("{rev}:{action}"))
                .is_err()
        );
    }
    assert_eq!(session.observe(), settled);
    assert_eq!(std::fs::read(&path).unwrap(), settled_bytes);

    // Reopen settled save and recover `.previous` (exact pre-Finish save!).
    drop(session);
    let reopened = Session::open(&path, None).expect("reopen settled Rally");
    assert_eq!(reopened.observe(), settled);
    assert_eq!(reopened.reports(), reports);

    let recovered_path = dir.path().join("recovered-pre-finish.json");
    let mut recovered =
        Session::open(&recovered_path, Some(&path)).expect("recover .previous pre-Finish save");
    assert_eq!(std::fs::read(&recovered_path).unwrap(), pre_finish_bytes);
    assert_eq!(recovered.observe(), pre_finish);
    // Completing Finish from the recovered save reproduces the settled position identically.
    act(&mut recovered, "paid-rally:finish");
    assert_eq!(recovered.observe(), settled);
}

#[test]
fn paid_no_effect_finish_unpaid_refusal_and_side_decisions_work_across_open_rally() {
    let dir = tempfile::tempdir().unwrap();

    // 1. Paid no-effect (`place:0` and `flip:0`) on no-Cash route spends 1 Resource, uses space,
    // moves no pieces, and finishes card 21 directly.
    for action in [
        "paid-rally:camaguey-province:place:0",
        "paid-rally:camaguey-province:flip:0",
    ] {
        let p = dir
            .path()
            .join(format!("no-effect-{}.json", action.replace(':', "-")));
        let mut s = two_casino_no_cash_shaded_handoff(&p);
        act(&mut s, "directorio:rally");
        let before = s.observe();
        act(&mut s, action);
        let after = s.observe();
        assert_eq!(after.resources[Directorio.index()], 3);
        assert_eq!(after.spaces, before.spaces);
        assert_eq!(after.available, before.available);
        assert_eq!(
            space_reason(&after, "camaguey-province"),
            "Rally paid here (R 3.1)."
        );
        act(&mut s, "paid-rally:finish");
        let done = s.observe();
        assert_eq!(
            done.eligibility.directorio_box,
            Some(SequenceBox::OperationAfterEvent)
        );
        assert_eq!(done.eligibility.eligible, [false, true, false, true]);
    }

    // 2. Paid no-effect WITH Cash on map triggers R 2.3.6 pending Launder (1 Resource was paid!).
    for procedure in [
        "paid-rally:camaguey-province:place:0",
        "paid-rally:camaguey-province:flip:0",
    ] {
        let cash_no_effect = dir.path().join(format!(
            "cash-no-effect-{}.json",
            procedure.replace(':', "-")
        ));
        let mut s = accepted_card_21_opening(&cash_no_effect);
        act(&mut s, "event:unshaded");
        act(&mut s, "fangio:shift:havana");
        act(&mut s, "directorio:rally");
        act(&mut s, procedure);
        let finish = s
            .observe()
            .choices
            .into_iter()
            .find(|c| c.action() == "paid-rally:finish")
            .unwrap();
        assert!(finish.supported);
        assert!(finish.explanation.contains("2.3.6"));
        act(&mut s, "paid-rally:finish");
        let pending = s.observe();
        assert!(
            pending
                .paid_rally
                .as_ref()
                .is_some_and(|r| r.launder_pending)
        );
        assert!(pending.eligibility.next_card.is_none());
        act(&mut s, "paid-rally:decline-launder");
        let settled = s.observe();
        assert_eq!(settled.eligibility.eligible, [false, true, false, true]);
        assert_eq!(settled.cash_available, 3);
    }

    // 3. With Cash on the map and no paid space, Finish is refused (R 2.3.4, 3.1, 4.1;
    // #563, replacing #432's zero-space policy); transfers commit nothing, so Back stays.
    let zero_path = dir.path().join("zero-payment.json");
    let mut zero = accepted_card_21_opening(&zero_path);
    act(&mut zero, "event:unshaded");
    act(&mut zero, "fangio:shift:havana");
    act(&mut zero, "directorio:rally");

    // Before first committed effect: pending request can be withdrawn via back-to-choice.
    act(&mut zero, "transfer");
    act(&mut zero, "ask:0:1");
    let pending = zero.observe();
    assert_eq!(pending.owner, Government);
    assert!(
        pending
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.owner == Directorio && c.supported)
    );
    // Directorio cannot authorize Government's Resources; only Government owns authorize.
    assert!(
        zero.submit(
            Directorio,
            pending.revision,
            &format!("{}:authorize:1", pending.revision)
        )
        .is_err()
    );
    act(&mut zero, "back-to-choice");
    assert!(zero.observe().paid_rally.is_none());

    // Reopen Rally, give away ALL 4 Directorio Resources to Government (leaving 0 Resources):
    // spaces become unpayable, Finish Rally stays refused, and since a transfer commits
    // no Rally (R 1.5.1; owner's decision of 2026-12-10, #531) back-to-choice stays.
    act(&mut zero, "directorio:rally");
    act(&mut zero, "transfer");
    act(&mut zero, "give:0:4");
    let broke = zero.observe();
    assert_eq!(broke.resources[Directorio.index()], 0);
    assert_eq!(broke.resources[Government.index()], 12);
    assert!(!broke.effected);
    assert!(
        broke
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.supported)
    );
    assert_eq!(
        space_reason(&broke, "havana"),
        "Needs 1 Directorio Resource."
    );
    // Government, holding 12, can fund a payment, so each space names that remedy and
    // is not merely unpayable (#563).
    assert!(
        broke
            .choices
            .iter()
            .filter(|c| c.site.is_some())
            .all(|c| !c.supported
                && !c.site.as_ref().unwrap().unpayable
                && c.remedies == ["Request a Resource transfer"])
    );
    // Unaffordable payment is refused without mutation.
    let broke_bytes = std::fs::read(&zero_path).unwrap();
    assert!(
        zero.submit(
            Directorio,
            broke.revision,
            &format!("{}:paid-rally:havana:place:1", broke.revision)
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&zero_path).unwrap(), broke_bytes);

    // Ask Government for 1 Resource. With no committed effect, Directorio's withdrawal
    // still goes back to the action choice; Government declines instead.
    act(&mut zero, "transfer");
    act(&mut zero, "ask:0:1");
    let after_ask = zero.observe();
    assert!(
        after_ask
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.owner == Directorio && c.supported)
    );
    assert!(
        after_ask
            .choices
            .iter()
            .all(|c| c.action() != "withdraw-request")
    );
    act(&mut zero, "decline");
    assert_eq!(zero.observe().resources[Directorio.index()], 0);

    // Finish without a paid space is refused unchanged, its remedy a payment that a new
    // request to Government (12 Resources) can fund; Back keeps the 4-Resource transfer.
    let declined = zero.observe();
    let finish = declined
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:finish")
        .unwrap();
    assert!(!finish.supported, "{}", finish.explanation);
    assert_eq!(finish.remedies, ["Pay for one Rally space"]);
    let havana = declined
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:havana:place:1")
        .unwrap();
    assert_eq!(havana.remedies, ["Request a Resource transfer"]);
    let declined_bytes = std::fs::read(&zero_path).unwrap();
    let declined_previous = std::fs::read(previous_path(&zero_path)).ok();
    assert!(
        zero.submit(Directorio, declined.revision, &finish.id)
            .is_err()
    );
    assert_eq!(zero.observe(), declined);
    assert_eq!(std::fs::read(&zero_path).unwrap(), declined_bytes);
    assert_eq!(
        std::fs::read(previous_path(&zero_path)).ok(),
        declined_previous
    );
    act(&mut zero, "back-to-choice");
    let back = zero.observe();
    assert!(back.paid_rally.is_none());
    assert_eq!(back.owner, Directorio);
    assert_eq!(back.resources[Directorio.index()], 0);
    assert_eq!(back.resources[Government.index()], 12);

    // 4. Voluntary removal of a needed piece (Camagüey Base) refreshes Rally choices
    // immediately; a paid space then allows Finish (#563).
    let rem_path = dir.path().join("removal-refresh.json");
    let mut rem = two_casino_no_cash_shaded_handoff(&rem_path);
    act(&mut rem, "directorio:rally");
    act(&mut rem, "remove");
    act(&mut rem, "remove:camaguey-province:base:1");
    act(&mut rem, "done-removal");
    let refreshed = rem.observe();
    assert!(refreshed.effected);
    assert!(
        refreshed
            .choices
            .iter()
            .all(|c| c.action() != "back-to-choice")
    );
    // Without its Base, Camagüey drops from 0..=2 + flip:0 to single recruit (place:1) + base:2.
    let cam_after_remove: Vec<&str> = refreshed
        .choices
        .iter()
        .filter(|c| c.space() == Some("camaguey-province"))
        .map(|c| c.action())
        .collect();
    assert_eq!(
        cam_after_remove,
        [
            "paid-rally:camaguey-province:place:1",
            "paid-rally:camaguey-province:base:2",
        ]
    );
    act(&mut rem, "paid-rally:camaguey-province:place:1");
    act(&mut rem, "paid-rally:finish");
    let rem_done = rem.observe();
    assert_eq!(
        count_piece(&rem_done, "camaguey-province", Directorio, Kind::Base, None),
        0
    );
    assert_eq!(rem_done.eligibility.eligible, [false, true, false, true]);
}

/// #435 played route 1: In the accepted shaded *Fangio* position (Las Villas Casino open,
/// Directorio's sole Underground Guerrilla in Havana holds 1 Cash, Government's Troop in
/// Havana holds 1 Cash, `cash_available == 2`), Directorio opens Rally and voluntarily
/// removes its Havana Cash holder, exercising:
/// - transferring to a different faction's piece (Syndicate Guerrilla, AND stacking onto
///   Government's existing Troop holder),
/// - returning to Cash Available (`2 → 3`),
/// - same-build reopen while removal mode is open and after commit,
/// - reports and seat briefs accounting for every marker.
#[test]
fn shaded_fangio_rally_voluntary_removal_moves_havana_cash_holder_and_reopens() {
    use cuba_libre_unfolded::HeldCash;
    use cuba_libre_unfolded::faction_seats::Brief;

    let dir = tempfile::tempdir().unwrap();
    let setup = |path: &Path| {
        let mut session = accepted_card_21_opening(path);
        for action in [
            "event:shaded",
            "fangio:shaded:open:las-villas",
            "fangio:shaded:cash:havana:directorio:underground",
            "fangio:shaded:commit",
            "directorio:rally",
            "remove",
        ] {
            act(&mut session, action);
        }
        session
    };

    // Branch A: Transfer to Syndicate's Underground Guerrilla in Havana (different faction).
    let syn_path = dir.path().join("to-syndicate.json");
    let syn = setup(&syn_path);
    let pending_obs = syn.observe();
    let pending_bytes = std::fs::read(&syn_path).unwrap();
    drop(syn);
    let mut syn = Session::open(&syn_path, None).unwrap();
    assert_eq!(syn.observe(), pending_obs);
    assert_eq!(std::fs::read(&syn_path).unwrap(), pending_bytes);

    let to_syn = "remove:havana:underground:1:holder:1:cash:syndicate:underground";
    let syn_choice = pending_obs
        .choices
        .iter()
        .find(|c| c.action() == to_syn)
        .unwrap();
    assert!(syn_choice.supported);
    let syn_preview = syn_choice.preview.as_ref().unwrap();
    assert!(
        syn_preview
            .on_commit
            .iter()
            .any(|i| i.text == "Havana: 1 Cash goes under Syndicate's Guerrilla, Syndicate owns it"),
        "{:?}",
        syn_preview.on_commit
    );
    assert!(
        syn_preview
            .notes
            .iter()
            .any(|n| n.contains("No Directorio Guerrilla stays in Havana")),
        "{:?}",
        syn_preview.notes
    );
    act(&mut syn, to_syn);
    act(&mut syn, "done-removal");
    let after_syn = syn.observe();
    assert!(after_syn.effected);
    assert!(
        after_syn
            .choices
            .iter()
            .all(|c| c.action() != "back-to-choice")
    );
    assert_eq!(after_syn.cash_available, 2);
    assert_eq!(
        count_piece(
            &after_syn,
            "havana",
            Directorio,
            Kind::Guerrilla,
            Some(State::Underground)
        ),
        0
    );
    assert_eq!(available_count(&after_syn, Directorio, Kind::Guerrilla), 11);
    let held_syn: Vec<_> = HeldCash::on(&after_syn.spaces)
        .into_iter()
        .map(|h| (h.space, h.owner, h.kind, h.holder, h.cash))
        .collect();
    assert_eq!(
        held_syn,
        [
            ("havana".into(), Government, Kind::Troops, 1, 1),
            ("havana".into(), Syndicate, Kind::Guerrilla, 1, 1),
        ]
    );
    // Reports and every seat brief account for both markers.
    let reports = syn.reports();
    let rally_report = reports.last().unwrap();
    assert_eq!(rally_report.action, Action::PaidRally);
    assert!(
        rally_report.articles.iter().any(|a| {
            a.lines.iter().any(|l| {
                l == "Havana: the 1 Cash returned with Directorio's Guerrilla goes under Syndicate's Guerrilla, Syndicate owns it."
            })
        }),
        "{:?}",
        rally_report.articles
    );
    for faction in Faction::ALL {
        let brief = serde_json::to_value(Brief::of(&after_syn, faction)).unwrap();
        assert_eq!(brief["cash"]["available"], 2);
        assert_eq!(brief["cash"]["held"].as_array().unwrap().len(), 2);
        let view = serde_json::to_value(View::of(
            &after_syn,
            syn.reports(),
            syn.proclamations(),
            faction,
            [Player::Human; 4],
        ))
        .unwrap();
        assert_eq!(view["state"]["cash_available"], 2);
        assert_eq!(view["state"]["cash"].as_array().unwrap().len(), 2);
    }
    // Same-build reopen preserves committed Cash custody and reports.
    drop(syn);
    let reopened_syn = Session::open(&syn_path, None).unwrap();
    assert_eq!(reopened_syn.observe(), after_syn);
    assert_eq!(reopened_syn.reports(), reports);

    // Branch B: Stack onto Government's existing Troop holder (`government:troops:1` -> 2 Cash).
    let stack_path = dir.path().join("stack-on-gov-troop.json");
    let mut stack = setup(&stack_path);
    act(
        &mut stack,
        "remove:havana:underground:1:holder:1:cash:government:troops:1",
    );
    act(&mut stack, "done-removal");
    let after_stack = stack.observe();
    let held_stack: Vec<_> = HeldCash::on(&after_stack.spaces)
        .into_iter()
        .map(|h| (h.space, h.owner, h.kind, h.holder, h.cash))
        .collect();
    assert_eq!(
        held_stack,
        [("havana".into(), Government, Kind::Troops, 1, 2)]
    );
    assert_eq!(after_stack.cash_available, 2);

    // Branch C: Return to Cash Available (`2 -> 3`).
    let avail_path = dir.path().join("to-available.json");
    let mut avail = setup(&avail_path);
    act(
        &mut avail,
        "remove:havana:underground:1:holder:1:cash:available",
    );
    act(&mut avail, "done-removal");
    let after_avail = avail.observe();
    assert_eq!(after_avail.cash_available, 3);
    let held_avail: Vec<_> = HeldCash::on(&after_avail.spaces)
        .into_iter()
        .map(|h| (h.space, h.owner, h.kind, h.holder, h.cash))
        .collect();
    assert_eq!(
        held_avail,
        [("havana".into(), Government, Kind::Troops, 1, 1)]
    );
    let avail_reports = avail.reports();
    assert!(
        avail_reports.last().unwrap().articles.iter().any(|a| {
            a.lines.iter().any(|l| {
                l == "Havana: the 1 Cash returned with Directorio's Guerrilla goes back to Available."
            }) && a.lines.iter().any(|l| l == "Cash Available 2 → 3.")
        }),
        "{:?}",
        avail_reports.last().unwrap().articles
    );
    drop(avail);
    let reopened_avail = Session::open(&avail_path, None).unwrap();
    assert_eq!(reopened_avail.observe(), after_avail);
}

/// #435 played route 2: Full played Base exchange with a Directorio Cash holder in Havana!
/// Card 20 The Twelve returns 2 Syndicate Guerrillas (`syndicate-underground-2`), leaving
/// 2 Underground Directorio Guerrillas in Havana; Syndicate's Profit places 1 Cash on
/// Directorio's Havana Guerrilla; card 21 unshaded Fangio shifts Havana to Passive Support.
/// Exercises opening the pending Base exchange, same-build reopen mid-destination and
/// ready-to-commit, Rechoose, Cancel, atomic Commit (payment + both returns + Base + Cash),
/// reports, seat briefs, and same-build reopen after Commit.
#[test]
fn played_havana_base_exchange_with_cash_holder_commits_atomically_and_reopens() {
    use cuba_libre_unfolded::faction_seats::Brief;
    use cuba_libre_unfolded::{CashDestination, HeldCash};

    let dir = tempfile::tempdir().unwrap();
    let setup = |path: &Path| {
        let mut session = havana_tie(path);
        for action in [
            "event:shaded",
            "the-twelve:remove:havana:syndicate-underground-2",
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:directorio:underground",
            "profit:commit",
            "end-construct",
            "advance-card",
            "event:unshaded",
            "fangio:shift:havana",
            "directorio:rally",
        ] {
            act(&mut session, action);
        }
        session
    };

    // Branch 1: Open pending Base exchange, reopen awaiting destination, pick Police,
    // reopen ready to commit, rechoose to Available, commit atomically, verify reports/briefs/reopen!
    let path = dir.path().join("havana-exchange.json");
    let mut session = setup(&path);
    let open = session.observe();
    assert_eq!(open.cash_available, 3);
    assert_eq!(
        count_piece(
            &open,
            "havana",
            Directorio,
            Kind::Guerrilla,
            Some(State::Underground)
        ),
        2
    );
    // Only 1 non-holder Underground Guerrilla exists -> plain `base:2` is NOT offered;
    // `base:2:holders:underground:1` IS offered.
    assert!(
        !open
            .choices
            .iter()
            .any(|c| c.action() == "paid-rally:havana:base:2")
    );
    assert!(
        open.choices
            .iter()
            .any(|c| c.action() == "paid-rally:havana:base:2:holders:underground:1" && c.supported)
    );

    act(
        &mut session,
        "paid-rally:havana:base:2:holders:underground:1",
    );
    let awaiting_dest = session.observe();
    assert_eq!(awaiting_dest.resources[Directorio.index()], 4);
    assert_eq!(
        awaiting_dest
            .paid_rally
            .as_ref()
            .unwrap()
            .pending_exchange
            .as_ref()
            .unwrap()
            .space,
        "havana"
    );
    // Reopen while awaiting Cash destination preserves exact pending exchange.
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), awaiting_dest);

    // Choose Government Police as recipient, then reopen ready-to-commit!
    act(&mut session, "paid-rally:exchange:cash:1:government:police");
    let ready = session.observe();
    let commit = ready
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:exchange:commit")
        .unwrap();
    assert!(commit.supported);
    assert!(
        !commit.rule_notes.is_empty()
            && commit.rule_notes.iter().any(|n| n.contains("R 3.1, 3.3.1")),
        "expected EXCHANGE_COMMIT rule_notes: {:?}",
        commit.rule_notes
    );
    let preview = commit.preview.as_ref().unwrap();
    assert!(
        preview
            .on_commit
            .iter()
            .any(|i| i.text == "Havana: 1 Cash goes under Government's Police, Government owns it"),
        "{:?}",
        preview.on_commit
    );
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), ready);

    // Rechoose to Cash Available -> commits atomically -> `cash_available` 3 -> 4, so Finish is also open!
    act(&mut session, "paid-rally:exchange:rechoose");
    act(&mut session, "paid-rally:exchange:cash:1:available");
    let ready_avail = session.observe();
    let commit_avail = ready_avail
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:exchange:commit")
        .unwrap();
    assert!(
        commit_avail
            .on_commit()
            .iter()
            .any(|i| i.text == "Havana: 1 Cash goes back to Available")
    );
    assert!(
        commit_avail
            .on_commit()
            .iter()
            .any(|i| i.text == "Cash Available 3 → 4")
    );

    act(&mut session, "paid-rally:exchange:commit");
    let committed = session.observe();
    assert_eq!(committed.resources[Directorio.index()], 3);
    assert_eq!(
        count_piece(&committed, "havana", Directorio, Kind::Guerrilla, None),
        0
    );
    assert_eq!(
        count_piece(&committed, "havana", Directorio, Kind::Base, None),
        1
    );
    assert_eq!(available_count(&committed, Directorio, Kind::Guerrilla), 11);
    assert_eq!(available_count(&committed, Directorio, Kind::Base), 2);
    assert_eq!(committed.cash_available, 4);
    assert!(HeldCash::on(&committed.spaces).is_empty());
    let step = &committed.paid_rally.as_ref().unwrap().resolutions[0];
    assert_eq!(step.cash_moves.len(), 1);
    assert_eq!(step.cash_moves[0].destination, CashDestination::Available);

    // Report and seat briefs account for the returned Cash marker.
    let reports = session.reports();
    let rally_report = reports.last().unwrap();
    assert_eq!(rally_report.action, Action::PaidRally);
    assert!(
        rally_report.articles.iter().any(|a| {
            a.title == "Directorio Rallies in Havana"
                && a.lines.iter().any(|l| {
                    l == "Havana: the 1 Cash returned with Directorio's Guerrilla goes back to Available."
                })
                && a.lines.iter().any(|l| l == "Cash Available 3 → 4.")
        }),
        "{:?}",
        rally_report.articles
    );
    for faction in Faction::ALL {
        let brief = serde_json::to_value(Brief::of(&committed, faction)).unwrap();
        assert_eq!(brief["cash"]["available"], 4);
        assert!(brief["cash"]["held"].as_array().unwrap().is_empty());
    }
    // Same-build reopen after Commit reproduces exact position and reports.
    drop(session);
    let mut reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), committed);
    assert_eq!(reopened.reports(), reports);
    // Zero Cash remains on the map -> Finish Rally settles card 21 directly!
    act(&mut reopened, "paid-rally:finish");
    assert_eq!(
        reopened.observe().eligibility.eligible,
        [false, true, false, true]
    );

    // Branch 2: Cancel leaves Resources, pieces, Base, Cash, and `back-to-choice` intact!
    let cancel_path = dir.path().join("havana-cancel.json");
    let mut cancelled = setup(&cancel_path);
    let before_open = cancelled.observe();
    act(
        &mut cancelled,
        "paid-rally:havana:base:2:holders:underground:1",
    );
    act(
        &mut cancelled,
        "paid-rally:exchange:cash:1:government:troops",
    );
    act(&mut cancelled, "paid-rally:exchange:cancel");
    let after_cancel = cancelled.observe();
    assert_eq!(after_cancel.resources, before_open.resources);
    assert_eq!(after_cancel.spaces, before_open.spaces);
    assert_eq!(after_cancel.available, before_open.available);
    assert_eq!(after_cancel.cash_available, before_open.cash_available);
    assert!(
        after_cancel
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.supported)
    );
}

/// #435 EVID-9 recheck: standalone voluntary Cash transfer (`cash-transfer`) stays
/// inspection-only (`supported: false`, citing R 4.5.2, R 1.5.1, and local policy
/// `“Voluntary Cash transfers”`) across all new card 21 Rally occurrences (open Rally
/// on unshaded & shaded Fangio, removal mode, after Cash custody transfers to another
/// faction or Cash Available, pending Base exchange awaiting destination & ready to
/// commit) and representative challenge positions (no-Cash two-Casino route where none
/// is offered). Visible to BOTH the deciding seat (Directorio) and every Cash-owning
/// faction seat; refusal leaves revision, save, and all Cash in place.
#[test]
fn evid9_voluntary_cash_transfer_recheck_across_card_21_rally_occurrences() {
    let dir = tempfile::tempdir().unwrap();

    let assert_evid9_at = |session: &mut Session,
                           save_path: &Path,
                           expected_owners: &[Faction],
                           label: &str| {
        let obs = session.observe();
        let any_cash = !expected_owners.is_empty();
        let offered_count = obs
            .choices
            .iter()
            .filter(|c| c.action() == "cash-transfer")
            .count();
        let offered = obs.choices.iter().find(|c| c.action() == "cash-transfer");
        if !any_cash {
            assert_eq!(
                offered_count, 0,
                "{label}: no Cash held -> no cash-transfer"
            );
            for faction in Faction::ALL {
                let view = View::of(
                    &obs,
                    session.reports(),
                    session.proclamations(),
                    faction,
                    [Player::Human; 4],
                );
                assert!(
                    !view
                        .choices
                        .iter()
                        .any(|c| c.id.ends_with(":cash-transfer")),
                    "{label}: {faction:?} must not see cash-transfer when no Cash is held"
                );
            }
            return;
        }
        assert_eq!(
            offered_count, 1,
            "{label}: cash-transfer must appear exactly once"
        );
        let ct = offered.unwrap_or_else(|| panic!("{label}: cash-transfer must be offered"));
        assert!(
            !ct.supported,
            "{label}: cash-transfer must stay inspection-only"
        );
        for cited in ["R 4.5.2", "R 1.5.1", "“Voluntary Cash transfers”"] {
            assert!(
                ct.explanation.contains(cited),
                "{label}: missing {cited} in {}",
                ct.explanation
            );
        }
        for faction in Faction::ALL {
            let view = View::of(
                &obs,
                session.reports(),
                session.proclamations(),
                faction,
                [Player::Human; 4],
            );
            let should_see = faction == obs.owner || expected_owners.contains(&faction);
            let seen_count = view
                .choices
                .iter()
                .filter(|c| c.id.ends_with(":cash-transfer"))
                .count();
            assert_eq!(
                seen_count,
                usize::from(should_see),
                "{label}: {faction:?} cash-transfer count mismatch (owner={:?}, holders={expected_owners:?})",
                obs.owner
            );
            let seen = view
                .choices
                .iter()
                .find(|c| c.id.ends_with(":cash-transfer"));
            if let Some(offer) = seen {
                assert!(
                    !offer.supported,
                    "{label}: {faction:?} offer must be unsupported"
                );
            }
        }
        // Submitting `cash-transfer` as Directorio or any Cash owner is refused without mutation.
        let before_bytes = std::fs::read(save_path).unwrap();
        let before_spaces = obs.spaces.clone();
        for submitter in Faction::ALL {
            assert!(
                session.submit(submitter, obs.revision, &ct.id).is_err(),
                "{label}: {submitter:?} submission must be refused"
            );
        }
        assert_eq!(
            session.observe().revision,
            obs.revision,
            "{label}: revision mutated"
        );
        assert_eq!(
            session.observe().spaces,
            before_spaces,
            "{label}: Cash/spaces mutated"
        );
        assert_eq!(
            std::fs::read(save_path).unwrap(),
            before_bytes,
            "{label}: save mutated"
        );
    };

    // 1. Accepted unshaded Fangio -> open paid Rally (Government owns Cash; Directorio decides).
    let unshaded_path = dir.path().join("evid9-unshaded.json");
    let mut unshaded = accepted_card_21_opening(&unshaded_path);
    for action in ["event:unshaded", "fangio:shift:havana", "directorio:rally"] {
        act(&mut unshaded, action);
    }
    assert_evid9_at(
        &mut unshaded,
        &unshaded_path,
        &[Government],
        "unshaded open Rally",
    );

    // 2. Accepted shaded Fangio -> open paid Rally, removal mode, after transferring to Syndicate,
    //    and pending R 2.3.6 Launder after paying a space.
    let shaded_path = dir.path().join("evid9-shaded.json");
    let mut shaded = accepted_card_21_opening(&shaded_path);
    for action in [
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
        "directorio:rally",
    ] {
        act(&mut shaded, action);
    }
    assert_evid9_at(
        &mut shaded,
        &shaded_path,
        &[Government, Directorio],
        "shaded open Rally",
    );
    act(&mut shaded, "remove");
    assert_evid9_at(
        &mut shaded,
        &shaded_path,
        &[Government, Directorio],
        "shaded Rally removal mode",
    );
    act(
        &mut shaded,
        "remove:havana:underground:1:holder:1:cash:syndicate:underground",
    );
    act(&mut shaded, "done-removal");
    // Now Government and Syndicate own Cash; Directorio still decides and sees `cash-transfer`!
    assert_evid9_at(
        &mut shaded,
        &shaded_path,
        &[Government, Syndicate],
        "shaded Rally after Cash moves to Syndicate",
    );
    act(&mut shaded, "paid-rally:camaguey-province:place:2");
    act(&mut shaded, "paid-rally:finish");
    assert!(
        shaded
            .observe()
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.launder_pending)
    );
    assert_evid9_at(
        &mut shaded,
        &shaded_path,
        &[Government, Syndicate],
        "pending R 2.3.6 Launder after Rally Cash transfer",
    );

    // 3. Played Base exchange with Cash holder: awaiting Cash destination and ready to commit.
    let exch_path = dir.path().join("evid9-exchange.json");
    let mut exch = havana_tie(&exch_path);
    for action in [
        "event:shaded",
        "the-twelve:remove:havana:syndicate-underground-2",
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:directorio:underground",
        "profit:commit",
        "end-construct",
        "advance-card",
        "event:unshaded",
        "fangio:shift:havana",
        "directorio:rally",
        "paid-rally:havana:base:2:holders:underground:1",
    ] {
        act(&mut exch, action);
    }
    assert_evid9_at(
        &mut exch,
        &exch_path,
        &[Directorio],
        "pending Base exchange awaiting Cash destination",
    );
    act(&mut exch, "paid-rally:exchange:cash:1:government:police");
    assert_evid9_at(
        &mut exch,
        &exch_path,
        &[Directorio],
        "pending Base exchange ready to commit",
    );
    act(&mut exch, "paid-rally:exchange:commit");
    assert_evid9_at(
        &mut exch,
        &exch_path,
        &[Government],
        "after Base exchange transferred Cash to Government Police",
    );

    // 4. Challenge position: no-Cash two-Casino shaded route (`cash_available == 4`) -> none offered.
    let nocash_path = dir.path().join("evid9-nocash.json");
    let mut nocash = two_casino_no_cash_shaded_handoff(&nocash_path);
    act(&mut nocash, "directorio:rally");
    assert_evid9_at(&mut nocash, &nocash_path, &[], "two-Casino no-Cash Rally");
}

/// #436: Full R 2.3.6 Launder lifecycle on card 21 played routes:
/// - Accepted shaded Fangio Camagüey Province route (both Directorio + Government Cash in Havana):
///   pending Launder inspection, seat views, proclamations open -> closed, refusals without mutation,
///   same-build exact-replay reopen while pending and after decline, `.previous` recovery, single
///   completed Rally report & Edition, and Cash preserved with current holders.
/// - Own-faction Cash only route (no card 20 Profit Cash; shaded Fangio gives Cash only to Directorio):
///   only `paid-rally:launder:own` + `paid-rally:decline-launder` + `cash-transfer` offered.
#[test]
fn launder_inspection_decline_reopen_seats_and_own_only_route() {
    let dir = tempfile::tempdir().unwrap();

    // 1. Accepted shaded Fangio Camagüey Province route (both own + other faction Cash).
    let shaded_path = dir.path().join("shaded-launder.json");
    let mut session = accepted_card_21_opening(&shaded_path);
    act(&mut session, "event:shaded");
    act(&mut session, "fangio:shaded:open:las-villas");
    act(
        &mut session,
        "fangio:shaded:cash:havana:directorio:underground",
    );
    act(&mut session, "fangio:shaded:commit");
    act(&mut session, "directorio:rally");

    let rally_open = session.observe();
    let mut human_editions = Editions::from(&rally_open);
    let mut agent_editions = Editions::from(&rally_open);
    let agent_directorio = [Player::Human, Player::Human, Player::Agent, Player::Human];

    act(&mut session, "paid-rally:camaguey-province:place:2");
    let after_cam = session.observe();
    let havana_cash_before = after_cam
        .spaces
        .iter()
        .find(|s| s.id == "havana")
        .unwrap()
        .cash
        .clone();
    assert_eq!(havana_cash_before.len(), 2);
    assert_eq!(after_cam.cash_available, 2);

    // Finish Rally closes the payment step and enters pending Launder without adjusting Eligibility.
    act(&mut session, "paid-rally:finish");
    let pending = session.observe();
    assert!(
        pending
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.launder_pending)
    );
    assert!(pending.executing.is_none());
    assert_eq!(pending.owner, Directorio);
    assert!(pending.space_reasons.is_empty());
    assert!(pending.eligibility.next_card.is_none());
    assert!(pending.choices.iter().all(|c| c.site.is_none()));
    assert_eq!(
        pending.operation,
        "Directorio decides whether to Launder Cash after Rally"
    );

    // No premature Edition or completed report while Launder is pending.
    let pending_report = session
        .reports()
        .into_iter()
        .rev()
        .find(|r| r.card == 21 && r.faction == Directorio)
        .expect("in-progress Directorio Rally report");
    assert!(!pending_report.complete);
    agent_editions.decided(
        &pending,
        Directorio,
        |rev| session.reports_since(rev),
        [true, true, false, true],
    );
    assert!(
        !agent_editions.due(),
        "must not emit Edition before Finish without laundering"
    );
    human_editions.decided(
        &pending,
        Directorio,
        |rev| session.reports_since(rev),
        [true, true, true, true],
    );
    assert!(!human_editions.due());

    // Offered choices during pending Launder (both Cash sources present).
    let summary: Vec<(&str, &str, bool)> = pending
        .choices
        .iter()
        .map(|c| (c.action(), c.label.as_str(), c.supported))
        .collect();
    assert_eq!(
        summary,
        [
            (
                "paid-rally:decline-launder",
                "Finish without laundering",
                true
            ),
            ("paid-rally:launder:own", "Launder · Directorio Cash", false),
            (
                "paid-rally:launder:other",
                "Launder · Government Cash",
                false
            ),
            ("cash-transfer", "Transfer Cash", false),
        ]
    );
    let decline = pending
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:decline-launder")
        .unwrap();
    let decline_preview = decline.preview.as_ref().expect("decline preview");
    let preview_next = decline_preview.next_card.expect("card 22 adjustment");
    assert_eq!(
        preview_next.map(|r| (r.faction, r.eligible)),
        [
            (Government, false),
            (M26, true),
            (Directorio, false),
            (Syndicate, true),
        ]
    );
    for act_name in ["paid-rally:launder:own", "paid-rally:launder:other"] {
        let opt = pending
            .choices
            .iter()
            .find(|c| c.action() == act_name)
            .unwrap();
        assert!(opt.explanation.contains("2.3.6"), "{}", opt.explanation);
        assert!(
            opt.explanation.contains("Limited Operation"),
            "{}",
            opt.explanation
        );
        assert!(opt.explanation.contains("Construct"), "{}", opt.explanation);
        assert!(opt.explanation.contains("3.3.5"), "{}", opt.explanation);
        assert!(opt.explanation.contains("4.5.2"), "{}", opt.explanation);
    }

    // Faction-seat views while Launder is pending: Directorio owns the decision, proclamations open,
    // and Cash owners (Directorio & Government) see `cash-transfer`.
    for seat in Faction::ALL {
        let view = View::of(
            &pending,
            session.reports(),
            session.proclamations(),
            seat,
            agent_directorio,
        );
        assert_eq!(view.decision.faction, Some(Directorio));
        assert_eq!(view.decision.stands, Stands::Open);
        assert_eq!(view.decision.yours, seat == Directorio);
        assert!(view.proclamations.can_publish);
        let sees_cash_transfer = view
            .choices
            .iter()
            .any(|c| c.id.ends_with(":cash-transfer") && !c.supported);
        assert_eq!(sees_cash_transfer, matches!(seat, Directorio | Government));
    }

    // Proclamations remain open while Launder is pending.
    session
        .publish(
            Directorio,
            pending.revision,
            21,
            "Holding Havana Cash while reviewing Launder.",
        )
        .unwrap();
    assert_eq!(session.proclamations().len(), 1);

    // Refusals while pending Launder leave state and save bytes untouched:
    // - paying Cash / taking inspection-only Launder options
    // - paying another Rally space / side decisions (payment step is closed)
    // - wrong-seat submission of Finish without laundering
    // - stale revision submission
    let pending_bytes = std::fs::read(&shaded_path).unwrap();
    let pending_rev = pending.revision;
    let refused_attempts = [
        (Directorio, pending_rev, "paid-rally:launder:own"),
        (Directorio, pending_rev, "paid-rally:launder:other"),
        (Government, pending_rev, "paid-rally:launder:other"),
        (Directorio, pending_rev, "cash-transfer"),
        (Government, pending_rev, "cash-transfer"),
        (Directorio, pending_rev, "paid-rally:matanzas:place:1"),
        (Directorio, pending_rev, "transfer"),
        (Directorio, pending_rev, "remove"),
        (Directorio, pending_rev, "back-to-choice"),
        (Directorio, pending_rev, "paid-rally:finish"),
        (Government, pending_rev, "paid-rally:decline-launder"),
        (M26, pending_rev, "paid-rally:decline-launder"),
        (Syndicate, pending_rev, "paid-rally:decline-launder"),
        (Directorio, pending_rev - 1, "paid-rally:decline-launder"),
    ];
    for (who, rev, act_name) in refused_attempts {
        assert!(
            session
                .submit(who, rev, &format!("{rev}:{act_name}"))
                .is_err(),
            "{who:?} at rev {rev} should be refused for {act_name}"
        );
    }
    assert_eq!(session.observe(), pending);
    assert_eq!(std::fs::read(&shaded_path).unwrap(), pending_bytes);

    // Same-build exact-replay reopen while Launder is pending preserves exact state & proclamations.
    drop(session);
    let mut reopened_pending = Session::open(&shaded_path, None).unwrap();
    assert_eq!(reopened_pending.observe(), pending);
    assert_eq!(reopened_pending.proclamations().len(), 1);
    let pre_decline_bytes = std::fs::read(&shaded_path).unwrap();

    // Confirm Finish without laundering -> settles card 21, adjusts Eligibility once, preserves Cash.
    act(&mut reopened_pending, "paid-rally:decline-launder");
    let settled = reopened_pending.observe();
    assert_eq!(settled.revision, pending.revision + 1);
    assert_eq!(settled.current_card, 21);
    assert_eq!(settled.preview_card, Some(22));
    assert_eq!(settled.cards.preview.as_ref().unwrap().title, "Raúl");
    super::raul::assert_only_advance(&settled);
    assert!(
        settled
            .paid_rally
            .as_ref()
            .is_some_and(|r| !r.launder_pending)
    );
    assert_eq!(
        settled.eligibility.directorio_box,
        Some(SequenceBox::OperationAfterEvent)
    );
    assert_directorio_rally_recorded(&settled);
    assert_eq!(settled.eligibility.eligible, [false, true, false, true]);
    let next_card = settled.eligibility.next_card.expect("adjusted once");
    assert_eq!(
        next_card.map(|r| (r.faction, r.eligible)),
        [
            (Government, false),
            (M26, true),
            (Directorio, false),
            (Syndicate, true),
        ]
    );
    assert_eq!(settled.cash_available, 2);
    assert_eq!(
        settled
            .spaces
            .iter()
            .find(|s| s.id == "havana")
            .unwrap()
            .cash,
        havana_cash_before
    );

    // Single completed Rally report & agent-held Edition (human-played stays silent).
    let settled_reports = reopened_pending.reports();
    let card_21_dr_reports: Vec<_> = settled_reports
        .iter()
        .filter(|r| r.card == 21 && r.faction == Directorio)
        .collect();
    assert_eq!(card_21_dr_reports.len(), 1);
    assert!(card_21_dr_reports[0].complete);
    assert_eq!(
        card_21_dr_reports[0].recorded,
        Some("Operation after the Event")
    );
    human_editions.decided(
        &settled,
        Directorio,
        |rev| reopened_pending.reports_since(rev),
        [true, true, true, true],
    );
    assert!(!human_editions.due());
    agent_editions.decided(
        &settled,
        Directorio,
        |rev| reopened_pending.reports_since(rev),
        [true, true, false, true],
    );
    assert!(agent_editions.due());
    agent_editions.open_next();
    let (_, edition) = agent_editions
        .open()
        .expect("agent-held Directorio Rally emits one Edition on decline");
    assert!(edition.report.complete);
    assert_eq!(edition.report.action, Action::PaidRally);

    // Proclamations close and decision.faction clears on settled card 21.
    for seat in Faction::ALL {
        let view = View::of(
            &settled,
            reopened_pending.reports(),
            reopened_pending.proclamations(),
            seat,
            agent_directorio,
        );
        assert_eq!(view.decision.faction, None);
        assert_eq!(view.decision.stands, Stands::Card);
        assert!(!view.decision.yours);
        assert!(!view.proclamations.can_publish);
    }
    assert!(
        reopened_pending
            .publish(Government, settled.revision, 21, "After settlement")
            .is_err()
    );

    // Repeated / stale / foreign submissions after settlement are refused without mutation.
    let settled_bytes = std::fs::read(&shaded_path).unwrap();
    for (who, rev, act_name) in [
        (Directorio, pending.revision, "paid-rally:decline-launder"),
        (Directorio, settled.revision, "paid-rally:decline-launder"),
        (Government, settled.revision, "paid-rally:decline-launder"),
        (Directorio, settled.revision, "paid-rally:launder:own"),
        (Government, settled.revision, "advance-card"),
    ] {
        assert!(
            reopened_pending
                .submit(who, rev, &format!("{rev}:{act_name}"))
                .is_err()
        );
    }
    assert_eq!(reopened_pending.observe(), settled);
    assert_eq!(std::fs::read(&shaded_path).unwrap(), settled_bytes);

    // Same-build reopen after settlement and `.previous` pre-decline recovery.
    assert_eq!(
        std::fs::read(unfolded_record_replacement::previous_path(&shaded_path)).unwrap(),
        pre_decline_bytes
    );
    drop(reopened_pending);
    let reopened_settled = Session::open(&shaded_path, None).unwrap();
    assert_eq!(reopened_settled.observe(), settled);
    drop(reopened_settled);

    let recovered_path = dir.path().join("recovered-pending-launder.json");
    std::fs::copy(
        unfolded_record_replacement::previous_path(&shaded_path),
        &recovered_path,
    )
    .unwrap();
    let mut recovered = Session::open(&recovered_path, None).unwrap();
    assert_eq!(recovered.observe(), pending);
    act(&mut recovered, "paid-rally:decline-launder");
    assert_eq!(recovered.observe(), settled);

    // 2. Own-faction Cash ONLY on card 21 (played route: no card 20 Profit Cash; shaded Fangio
    // opens Las Villas and places 1 Cash on Directorio's Havana Guerrilla -> only Directorio holds Cash).
    let own_only_path = dir.path().join("own-only-launder.json");
    let mut own = havana_tie(&own_only_path);
    for action in [
        "event:shaded",
        SPLIT,
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
        "directorio:rally",
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
    ] {
        act(&mut own, action);
    }
    let own_pending = own.observe();
    assert!(
        own_pending
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.launder_pending)
    );
    assert_eq!(own_pending.cash_available, 3);
    let own_summary: Vec<(&str, bool)> = own_pending
        .choices
        .iter()
        .map(|c| (c.action(), c.supported))
        .collect();
    assert_eq!(
        own_summary,
        [
            ("paid-rally:decline-launder", true),
            ("paid-rally:launder:own", false),
            ("cash-transfer", false),
        ]
    );
    act(&mut own, "paid-rally:decline-launder");
    let own_done = own.observe();
    assert_eq!(own_done.cash_available, 3);
    assert_eq!(own_done.eligibility.eligible, [false, true, false, true]);
}

/// #437 cross-feature (#435 -> #436) verification on live played routes:
/// 1. Accepted shaded *Fangio* position (Directorio + Government each hold 1 Cash in Havana):
///    Directorio opens Rally, voluntarily removes its Havana Cash holder and transfers Cash
///    to Syndicate's Havana Guerrilla, pays Camagüey Province (`place:2` -> 6 local, 9 Available,
///    3 Resources, Directorio Control), and commits `paid-rally:finish`. R 2.3.6 pending Launder
///    reflects the live custody change: `paid-rally:launder:own` is absent, `paid-rally:launder:other`
///    is labeled `"Launder · other factions' Cash"` naming both Government and Syndicate, and
///    `paid-rally:decline-launder` settles card 21 once while preserving both transferred Cash
///    markers with their new owners (`cash_available == 2`), emitting one completed Rally report
///    and reopening cleanly.
/// 2. Played own-only shaded *Fangio* position (only Directorio holds 1 Cash in Havana,
///    `cash_available == 3`): voluntary removal returns Cash to Available (`3 -> 4`), Camagüey
///    Province pays `place:2`, and `paid-rally:finish` settles card 21 directly with NO pending
///    Launder decision.
/// 3. Played Havana Base exchange route (only Directorio holds 1 Cash in Havana): Base exchange
///    moves Directorio's Cash to Government Police, and `paid-rally:finish` opens other-faction-only
///    pending Launder (`"Launder · Government Cash"`, no `launder:own`), then decline preserves
///    Government's Police Cash and settles card 21.
#[test]
fn cash_custody_change_during_rally_feeds_later_launder_decision() {
    use cuba_libre_unfolded::HeldCash;
    use cuba_libre_unfolded::faction_seats::Brief;

    let dir = tempfile::tempdir().unwrap();

    // Route A: Accepted shaded Fangio -> transfer Directorio's Havana Cash to Syndicate ->
    // Camagüey place:2 -> Finish Rally -> other-factions-only Launder (Government + Syndicate).
    let route_a_path = dir.path().join("custody-to-syndicate-launder.json");
    let mut a = accepted_card_21_opening(&route_a_path);
    for action in [
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
        "directorio:rally",
    ] {
        act(&mut a, action);
    }
    let rally_open = a.observe();
    let mut human_editions = Editions::from(&rally_open);
    let mut agent_editions = Editions::from(&rally_open);
    assert_eq!(rally_open.cash_available, 2);
    assert_eq!(
        available_count(&rally_open, Directorio, Kind::Guerrilla),
        10
    );

    // Voluntary removal moves Directorio's Havana Cash to Syndicate's Havana Underground Guerrilla.
    for action in [
        "remove",
        "remove:havana:underground:1:holder:1:cash:syndicate:underground",
        "done-removal",
        "paid-rally:camaguey-province:place:2",
    ] {
        act(&mut a, action);
    }
    let before_finish = a.observe();
    assert_eq!(before_finish.resources[Directorio.index()], 3);
    assert_eq!(
        count_piece(
            &before_finish,
            "camaguey-province",
            Directorio,
            Kind::Guerrilla,
            Some(State::Underground)
        ),
        6
    );
    // 10 Available + 1 returned from Havana - 2 recruited in Camagüey Province = 9 Available.
    assert_eq!(
        available_count(&before_finish, Directorio, Kind::Guerrilla),
        9
    );
    assert_eq!(
        before_finish
            .spaces
            .iter()
            .find(|s| s.id == "camaguey-province")
            .unwrap()
            .control(),
        Some(Directorio)
    );

    // Finish Rally enters pending Launder reflecting ONLY other-faction Cash (Government + Syndicate).
    act(&mut a, "paid-rally:finish");
    let pending = a.observe();
    assert!(
        pending
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.launder_pending)
    );
    assert!(pending.executing.is_none());
    assert!(pending.eligibility.next_card.is_none());
    let summary: Vec<(&str, &str, bool)> = pending
        .choices
        .iter()
        .map(|c| (c.action(), c.label.as_str(), c.supported))
        .collect();
    assert_eq!(
        summary,
        [
            (
                "paid-rally:decline-launder",
                "Finish without laundering",
                true
            ),
            (
                "paid-rally:launder:other",
                "Launder · other factions' Cash",
                false
            ),
            ("cash-transfer", "Transfer Cash", false),
        ]
    );
    let other = pending
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:launder:other")
        .unwrap();
    assert!(
        other
            .explanation
            .contains("Government holds 1 Cash in Havana and Syndicate holds 1 Cash in Havana"),
        "{}",
        other.explanation
    );
    assert!(other.explanation.contains("Limited Operation"));
    assert!(other.explanation.contains("Construct"));

    // Seat views match live ownership and Cash-transfer visibility during pending Launder.
    for seat in Faction::ALL {
        let view = View::of(
            &pending,
            a.reports(),
            a.proclamations(),
            seat,
            [Player::Human, Player::Human, Player::Agent, Player::Agent],
        );
        assert_eq!(view.decision.faction, Some(Directorio));
        assert_eq!(view.decision.stands, Stands::Open);
        assert_eq!(view.decision.yours, seat == Directorio);
        assert!(view.proclamations.can_publish);
        let sees_ct = view
            .choices
            .iter()
            .any(|c| c.id.ends_with(":cash-transfer") && !c.supported);
        assert_eq!(sees_ct, matches!(seat, Directorio | Government | Syndicate));
    }

    // Confirm Finish without laundering -> settles card 21, retains Government + Syndicate Cash!
    act(&mut a, "paid-rally:decline-launder");
    let settled = a.observe();
    assert_eq!(settled.current_card, 21);
    assert_eq!(settled.preview_card, Some(22));
    assert_eq!(settled.cards.preview.as_ref().unwrap().title, "Raúl");
    super::raul::assert_only_advance(&settled);
    assert_eq!(settled.cash_available, 2);
    assert_eq!(
        settled.eligibility.directorio_box,
        Some(SequenceBox::OperationAfterEvent)
    );
    assert_eq!(settled.eligibility.eligible, [false, true, false, true]);
    assert_eq!(
        settled.eligibility.next_card,
        Some(expected_card_22_rally_eligibility())
    );
    let held_after: Vec<_> = HeldCash::on(&settled.spaces)
        .into_iter()
        .map(|h| (h.space, h.owner, h.kind, h.holder, h.cash))
        .collect();
    assert_eq!(
        held_after,
        [
            ("havana".into(), Government, Kind::Troops, 1, 1),
            ("havana".into(), Syndicate, Kind::Guerrilla, 1, 1),
        ]
    );
    // Single completed Rally report captures both Cash custody transfer and Camagüey recruitment.
    let reports = a.reports();
    let dr_reports: Vec<_> = reports
        .iter()
        .filter(|r| r.card == 21 && r.faction == Directorio)
        .collect();
    assert_eq!(dr_reports.len(), 1);
    assert!(dr_reports[0].complete);
    assert!(
        dr_reports[0].articles.iter().any(|art| {
            art.lines.iter().any(|l| {
                l == "Havana: the 1 Cash returned with Directorio's Guerrilla goes under Syndicate's Guerrilla, Syndicate owns it."
            })
        }),
        "{:?}",
        dr_reports[0].articles
    );
    assert!(
        dr_reports[0]
            .articles
            .iter()
            .any(|art| art.title == "Directorio Rallies in Camagüey Province"),
        "{:?}",
        dr_reports[0].articles
    );
    human_editions.decided(
        &settled,
        Directorio,
        |rev| a.reports_since(rev),
        [true, true, true, true],
    );
    assert!(!human_editions.due());
    agent_editions.decided(
        &settled,
        Directorio,
        |rev| a.reports_since(rev),
        [true, true, false, true],
    );
    assert!(agent_editions.due());
    for faction in Faction::ALL {
        let brief = serde_json::to_value(Brief::of(&settled, faction)).unwrap();
        assert_eq!(brief["cash"]["available"], 2);
        assert_eq!(brief["cash"]["held"].as_array().unwrap().len(), 2);
    }
    drop(a);
    let reopened_a = Session::open(&route_a_path, None).unwrap();
    assert_eq!(reopened_a.observe(), settled);
    assert_eq!(reopened_a.reports(), reports);

    // Route B: Played own-only shaded Fangio -> return sole Cash to Available before Finish ->
    // Finish Rally settles card 21 directly with NO pending Launder!
    let route_b_path = dir.path().join("custody-to-available-no-launder.json");
    let mut b = havana_tie(&route_b_path);
    for action in [
        "event:shaded",
        SPLIT,
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
        "directorio:rally",
        "remove",
        "remove:havana:underground:1:holder:1:cash:available",
        "done-removal",
        "paid-rally:camaguey-province:place:2",
    ] {
        act(&mut b, action);
    }
    let before_direct_finish = b.observe();
    assert_eq!(before_direct_finish.cash_available, 4);
    assert!(HeldCash::on(&before_direct_finish.spaces).is_empty());
    let direct_finish = before_direct_finish
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:finish")
        .unwrap();
    assert!(direct_finish.supported);
    assert!(
        direct_finish
            .preview
            .as_ref()
            .is_some_and(|p| p.next_card.is_some()),
        "zero Cash on map -> Finish Rally settles directly without Launder"
    );
    act(&mut b, "paid-rally:finish");
    let settled_b = b.observe();
    assert!(
        settled_b
            .paid_rally
            .as_ref()
            .is_some_and(|r| !r.launder_pending)
    );
    super::raul::assert_only_advance(&settled_b);
    assert_eq!(settled_b.cash_available, 4);
    assert_eq!(settled_b.eligibility.eligible, [false, true, false, true]);
    assert_eq!(
        settled_b.eligibility.next_card,
        Some(expected_card_22_rally_eligibility())
    );

    // Route C: Played Havana Base exchange transferring Directorio's sole Cash to Government
    // Police -> Finish Rally opens other-faction-only Launder ("Launder · Government Cash").
    let route_c_path = dir.path().join("exchange-to-gov-launder.json");
    let mut c = havana_tie(&route_c_path);
    for action in [
        "event:shaded",
        "the-twelve:remove:havana:syndicate-underground-2",
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:directorio:underground",
        "profit:commit",
        "end-construct",
        "advance-card",
        "event:unshaded",
        "fangio:shift:havana",
        "directorio:rally",
        "paid-rally:havana:base:2:holders:underground:1",
        "paid-rally:exchange:cash:1:government:police",
        "paid-rally:exchange:commit",
        "paid-rally:finish",
    ] {
        act(&mut c, action);
    }
    let pending_c = c.observe();
    assert!(
        pending_c
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.launder_pending)
    );
    let summary_c: Vec<(&str, &str, bool)> = pending_c
        .choices
        .iter()
        .map(|ch| (ch.action(), ch.label.as_str(), ch.supported))
        .collect();
    assert_eq!(
        summary_c,
        [
            (
                "paid-rally:decline-launder",
                "Finish without laundering",
                true
            ),
            (
                "paid-rally:launder:other",
                "Launder · Government Cash",
                false
            ),
            ("cash-transfer", "Transfer Cash", false),
        ]
    );
    act(&mut c, "paid-rally:decline-launder");
    let settled_c = c.observe();
    assert_eq!(settled_c.cash_available, 3);
    assert_eq!(settled_c.eligibility.eligible, [false, true, false, true]);
    let held_c: Vec<_> = HeldCash::on(&settled_c.spaces)
        .into_iter()
        .map(|h| (h.space, h.owner, h.kind, h.holder, h.cash))
        .collect();
    assert_eq!(held_c, [("havana".into(), Government, Kind::Police, 1, 1)]);
}

/// #441: Preserved open-decision precedence and card boundaries across paid Rally states:
/// - Card 21 with held Cash: ordinary payment (single `cash-transfer`), open Resource transfer
///   (no `cash-transfer`; Directorio owns `back-to-choice` before effect and `withdraw-request`
///   after effect), voluntary removal (single `cash-transfer` plus holder Cash destinations),
///   pending Launder (`executing == None`, single `cash-transfer`, no `remove`/`transfer`), and
///   settled completion (only Advance offered, Raúl in preview).
/// - Card 20 takes opening Eligibility from card 19's record of Eligibility, and keeps nothing
///   of its paid Rally.
#[test]
fn open_paid_rally_dispatch_preserves_state_precedence_and_card_boundaries() {
    let dir = tempfile::tempdir().unwrap();

    let path = dir.path().join("fangio-precedence.json");
    let mut s = accepted_card_21_opening(&path);
    for action in [
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
        "directorio:rally",
    ] {
        act(&mut s, action);
    }

    // 1. Ordinary payment open: executing is Directorio, single inspection-only `cash-transfer`.
    let open = s.observe();
    assert_eq!(open.executing, Some(Directorio));
    assert!(open.paid_rally.as_ref().is_some_and(|r| r.payment_open()));
    assert_eq!(
        open.choices
            .iter()
            .filter(|c| c.action() == "cash-transfer" && !c.supported)
            .count(),
        1
    );

    // 2. Resource transfer open before committed effect: no `cash-transfer`, Directorio owns
    // `back-to-choice` while Government owns authorization.
    act(&mut s, "transfer");
    let selecting = s.observe();
    assert_eq!(selecting.executing, Some(Directorio));
    assert_eq!(
        selecting
            .choices
            .iter()
            .filter(|c| c.action() == "cash-transfer")
            .count(),
        0
    );
    act(&mut s, "ask:0:1");
    let authorizing_before = s.observe();
    assert_eq!(authorizing_before.owner, Government);
    assert_eq!(authorizing_before.executing, Some(Directorio));
    assert_eq!(
        authorizing_before
            .choices
            .iter()
            .filter(|c| c.action() == "cash-transfer")
            .count(),
        0
    );
    assert!(
        authorizing_before
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.owner == Directorio && c.supported)
    );
    act(&mut s, "back-to-choice");
    assert!(s.observe().paid_rally.is_none());

    // 3. Reopen Rally, commit a paid space, then check transfer withdrawal (`withdraw-request`).
    act(&mut s, "directorio:rally");
    act(&mut s, "paid-rally:camaguey-province:place:2");
    act(&mut s, "transfer");
    act(&mut s, "ask:0:1");
    let authorizing_after = s.observe();
    assert_eq!(authorizing_after.owner, Government);
    assert_eq!(authorizing_after.executing, Some(Directorio));
    assert_eq!(
        authorizing_after
            .choices
            .iter()
            .filter(|c| c.action() == "cash-transfer")
            .count(),
        0
    );
    assert!(
        authorizing_after
            .choices
            .iter()
            .all(|c| c.action() != "back-to-choice")
    );
    assert!(
        authorizing_after
            .choices
            .iter()
            .any(|c| c.action() == "withdraw-request" && c.owner == Directorio && c.supported)
    );
    act(&mut s, "withdraw-request");

    // 4. Voluntary removal open: single `cash-transfer` (from `removal_menu`, never duplicated)
    // and holder Cash destination choices preserved.
    act(&mut s, "remove");
    let removing = s.observe();
    assert_eq!(removing.owner, Directorio);
    assert_eq!(removing.executing, Some(Directorio));
    assert_eq!(
        removing
            .choices
            .iter()
            .filter(|c| c.action() == "cash-transfer" && !c.supported)
            .count(),
        1
    );
    assert!(removing.choices.iter().any(|c| {
        c.action() == "remove:havana:underground:1:holder:1:cash:syndicate:underground"
            && c.supported
    }));
    act(&mut s, "done-removal");

    // 5. Pending Launder: payment closed (`executing == None`), Directorio owns Finish without
    // laundering, Launder options and single `cash-transfer` are inspection-only, no side menus.
    act(&mut s, "paid-rally:finish");
    let launder = s.observe();
    assert_eq!(launder.owner, Directorio);
    assert_eq!(launder.executing, None);
    assert!(
        launder
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.launder_pending && !r.payment_open())
    );
    let launder_summary: Vec<(&str, Faction, bool)> = launder
        .choices
        .iter()
        .map(|c| (c.action(), c.owner, c.supported))
        .collect();
    assert_eq!(
        launder_summary,
        [
            ("paid-rally:decline-launder", Directorio, true),
            ("paid-rally:launder:own", Directorio, false),
            ("paid-rally:launder:other", Directorio, false),
            ("cash-transfer", Directorio, false),
        ]
    );

    // 6. Settled card 21 after declining Launder: only Advance, Raúl in preview.
    act(&mut s, "paid-rally:decline-launder");
    let settled = s.observe();
    super::raul::assert_only_advance(&settled);
    assert_eq!(settled.preview_card, Some(22));
    assert!(settled.eligibility.next_card.is_some());

    // 7. Card 20 opens with the Eligibility that card 19's Rally left, and without the Rally.
    let card20_path = dir.path().join("card-20-retained-rally.json");
    let card20 = havana_tie(&card20_path).observe();
    assert_eq!(card20.current_card, 20);
    assert_eq!(card20.owner, M26);
    assert_eq!(card20.executing, None);
    assert!(card20.paid_rally.is_none());
    assert_eq!(card20.eligibility.eligible, [true, true, false, true]);
    assert!(
        card20
            .choices
            .iter()
            .all(|c| !c.action().starts_with("paid-rally:"))
    );
}

/// #507: Directorio's finished paid Rally on card 21 is the record's last entry, after
/// Government's Fangio Event, as an Operation after the Event (R 2.3.4).
fn assert_directorio_rally_recorded(settled: &cuba_libre_unfolded::Observation) {
    use cuba_libre_unfolded::{CardAction, CardActionKind, Operation};
    let actions = &settled.eligibility.card_actions;
    assert_eq!(actions.len(), 2, "{actions:?}");
    assert_eq!(actions[0].faction, Faction::Government);
    assert!(matches!(actions[0].kind, CardActionKind::Event(Some(_))));
    assert_eq!(
        actions[1],
        CardAction {
            faction: Directorio,
            kind: CardActionKind::OperationAfterEvent {
                operation: Operation::Rally,
                special_activity: None,
            },
        }
    );
}
