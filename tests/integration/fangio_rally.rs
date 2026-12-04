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
//!   finishes card 21 directly with card 19's Rally treatment (`directorio_box == None`,
//!   Government & Directorio Ineligible, 26July & Syndicate Eligible, Raúl in preview),
//!   closes proclamations, clears `decision.faction`, leaves held seats at `AtTable` /
//!   `Awaiting`, preserves `.previous` as the exact pre-Finish save, and supports reopen.
//! - Deliberate Finish with zero payments records Rally, preserves earlier committed side
//!   effects (including after giving away the last Resource or removing a needed piece),
//!   yields zero Pass income, and does not trigger R 2.3.6 Launder even when Cash is held.
//! - Intermediate #434 boundaries (until #435 and #436): Cash-bearing piece changes during
//!   Rally (holder removal, Cash-bearing flip/exchange) and `paid-rally:finish` after ≥ 1
//!   paid space while any faction holds Cash (R 2.3.6 Launder) remain visibly unsupported.
use super::persistence::{SPLIT, act, havana_tie};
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
    let mut session = havana_tie(path);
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
fn two_casino_no_cash_shaded_handoff(path: &Path) -> Session {
    let mut session = havana_tie(path);
    for action in [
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
    ] {
        act(&mut session, action);
    }
    let handoff = session.observe();
    assert_eq!(handoff.current_card, 21);
    assert_eq!(handoff.owner, Directorio);
    assert_eq!(handoff.cash_available, 4);
    assert_eq!(handoff.resources[Directorio.index()], 4);
    session
}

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
    assert!(unshaded_done.choices.is_empty());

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

    // Intermediate #434 R 4.5.2 gate: voluntary removal of Directorio's Cash holder in Havana
    // is visibly unsupported until #435, while removing non-Cash Camagüey pieces stays supported.
    act(&mut shaded, "remove");
    let removal = shaded.observe();
    let holder_removals: Vec<_> = removal
        .choices
        .iter()
        .filter(|c| c.action().starts_with("remove:havana:") && c.action().contains(":holder:"))
        .collect();
    assert!(!holder_removals.is_empty());
    assert!(holder_removals.iter().all(|c| !c.supported));
    assert!(
        holder_removals
            .iter()
            .any(|c| c.action().contains(":cash:") && c.explanation.contains("4.5.2"))
    );
    assert!(
        removal
            .choices
            .iter()
            .any(|c| c.action() == "remove:camaguey-province:underground:1" && c.supported)
    );
    let removal_saved = std::fs::read(&shaded_path).unwrap();
    for refused in &holder_removals {
        assert!(
            shaded
                .submit(Directorio, removal.revision, &refused.id)
                .is_err()
        );
    }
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
    assert_eq!(preview.records, None);
    assert_eq!(
        preview.next_card,
        Some(expected_card_22_rally_eligibility())
    );

    // Commit Finish Rally.
    act(&mut session, "paid-rally:finish");
    let settled = session.observe();
    assert_eq!(settled.current_card, 21);
    assert_eq!(settled.preview_card, 22);
    assert_eq!(settled.cards.current.title, "Fangio");
    assert_eq!(settled.cards.preview.title, "Raúl");
    assert_eq!(settled.resources[Directorio.index()], 2);
    assert_eq!(settled.eligibility.government_box, Some(SequenceBox::Event));
    assert_eq!(settled.eligibility.directorio_box, None);
    assert_eq!(settled.eligibility.eligible, [false, true, false, true]);
    assert_eq!(
        settled.eligibility.next_card,
        Some(expected_card_22_rally_eligibility())
    );
    assert!(settled.choices.is_empty());
    assert_eq!(settled.next, None);
    assert_eq!(Stands::of(session.game()), Stands::BuildEnds);
    assert_eq!(
        settled.paid_rally.as_ref().map(|r| r.resolutions.clone()),
        Some(vec![
            RallyResolution {
                space: "camaguey-province".into(),
                action: RallyAction::Place(2),
            },
            RallyResolution {
                space: "matanzas".into(),
                action: RallyAction::Place(1),
            },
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
        assert_eq!(view.decision.stands, Stands::BuildEnds);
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
    assert_eq!(report.recorded, None);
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
fn paid_no_effect_and_zero_payment_finish_and_side_decisions_work_across_open_rally() {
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
        assert_eq!(done.eligibility.directorio_box, None);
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

    // 3. Deliberate zero-payment Finish WITH Cash on map is supported (0 paid spaces => no R 2.3.6
    // Launder), yields 0 Pass income, preserves committed side effects, and settles card 21.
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
    // spaces become unpayable, back-to-choice disappears, and Finish Rally stays supported!
    act(&mut zero, "directorio:rally");
    act(&mut zero, "transfer");
    act(&mut zero, "give:0:4");
    let broke = zero.observe();
    assert_eq!(broke.resources[Directorio.index()], 0);
    assert_eq!(broke.resources[Government.index()], 12);
    assert!(broke.effected);
    assert!(broke.choices.iter().all(|c| c.action() != "back-to-choice"));
    assert_eq!(
        space_reason(&broke, "havana"),
        "Needs 1 Directorio Resource."
    );
    assert!(
        broke
            .choices
            .iter()
            .filter(|c| c.site.is_some())
            .all(|c| !c.supported && c.site.as_ref().unwrap().unpayable)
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

    // Ask Government for 1 Resource, then withdraw after a committed effect via paid-rally:withdraw.
    act(&mut zero, "transfer");
    act(&mut zero, "ask:0:1");
    let after_ask = zero.observe();
    assert!(
        after_ask
            .choices
            .iter()
            .any(|c| c.action() == "paid-rally:withdraw" && c.owner == Directorio && c.supported)
    );
    act(&mut zero, "paid-rally:withdraw");
    assert_eq!(zero.observe().resources[Directorio.index()], 0);

    // Deliberate zero-payment Finish preserves the 4-Resource transfer and yields 0 Pass income!
    act(&mut zero, "paid-rally:finish");
    let zero_done = zero.observe();
    assert_eq!(zero_done.resources[Directorio.index()], 0);
    assert_eq!(zero_done.resources[Government.index()], 12);
    assert_eq!(zero_done.eligibility.directorio_box, None);
    assert_eq!(zero_done.eligibility.eligible, [false, true, false, true]);

    // 4. Voluntary removal of a needed piece (Camagüey Base) refreshes Rally choices immediately
    // and still allows Finish cleanly!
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
    act(&mut rem, "paid-rally:finish");
    let rem_done = rem.observe();
    assert_eq!(
        count_piece(&rem_done, "camaguey-province", Directorio, Kind::Base, None),
        0
    );
    assert_eq!(rem_done.eligibility.eligible, [false, true, false, true]);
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
    assert_eq!(settled.preview_card, 22);
    assert_eq!(settled.cards.preview.title, "Raúl");
    assert!(settled.choices.is_empty());
    assert!(
        settled
            .paid_rally
            .as_ref()
            .is_some_and(|r| !r.launder_pending)
    );
    assert_eq!(settled.eligibility.directorio_box, None);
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
    assert_eq!(card_21_dr_reports[0].recorded, None);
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
        assert_eq!(view.decision.stands, Stands::BuildEnds);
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
        (Directorio, settled.revision, "advance-card"),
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
