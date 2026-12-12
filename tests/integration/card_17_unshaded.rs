//! #504: Unshaded *Alberto Bayo* Event (card 17) wherever a faction earns it in
//! the prepared position (R 1.4.1–1.4.2, 1.5.1, 2.3.2–2.3.4, 2.3.7, 3.1.2, 3.3.1,
//! 5.1–5.2, 5.5; Playbook p. 33).
//!
//! Independent expectations from the March 2019 Living Rules and Playbook p. 33:
//! - Card 17 printed order: 26July, Directorio, Government, Syndicate.
//! - Unshaded text: "26July or DR free Rallies in each space it has a Base (as if
//!   spaces Neutral)."
//! - Any faction that earns the Event (1st Eligible, or 2nd Eligible after Operation +
//!   Special Activity) may choose either text regardless of faction (R 5.2).
//! - The Event executor compares both beneficiaries (26July and Directorio) and grants
//!   one free Rally. A beneficiary without a qualifying Base resolves the grant without
//!   placement (R 5.1.3).
//! - The free Rally costs 0 Resources, consumes no additional card action, grants no
//!   Special Activity here, and does not change Eligibility by itself (R 3.1.2, 5.5).
//! - At the untouched opening, Sierra Maestra (1 26July Base, Pop 1, Active Opposition)
//!   is 26July's only qualifying Base space: ceiling 2 × (1 + 1) = 4, 12 Available
//!   Guerrillas -> 8 after placing 4, Base stays, actual Active Opposition unchanged.
//! - Executor keeps side decisions during `ChooseRallyBeneficiary` (including Syndicate
//!   Casino management when Syndicate executes); beneficiary keeps side decisions while
//!   directing the Rally; only the giver authorizes any Resource transfer (R 1.5.1).
//! - Partial execution and handback retain real owners across observations, briefs,
//!   factual reports and Editions.
use cuba_libre_unfolded::{
    CardActionKind, CardEndEligibility, EligibilityReason, EventOutcome, EventProgress,
    EventStatus, EventText, Faction, Game, Kind, Rally, SequenceBox, State,
    editions::Editions,
    faction_seats::{Brief, Host, SeatState, Table},
    reports::{Action, Report},
    save::{Proclamation, Session},
    targets::space_targets,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    time::Instant,
};

use Faction::{Directorio, Government, M26, Syndicate};

fn act(session: &mut Session, action: &str) {
    let view = session.game().observe();
    let id = format!("{}:{action}", view.revision);
    let owner = view
        .choices
        .iter()
        .find(|choice| choice.id == id)
        .unwrap_or_else(|| panic!("choice `{id}` not offered: {:?}", view.choices))
        .owner;
    session
        .submit(owner, view.revision, &id)
        .unwrap_or_else(|err| panic!("submitting `{id}` as {owner:?}: {err}"));
}

fn reopen(path: &Path) -> Session {
    Session::open(path, None).unwrap_or_else(|err| panic!("reopen {}: {err}", path.display()))
}

fn assert_refused_without_mutation(
    session: &mut Session,
    path: &Path,
    owner: Faction,
    revision: u64,
    choice: &str,
) {
    let before = session.game().observe();
    let bytes = std::fs::read(path).unwrap();
    assert!(
        session.submit(owner, revision, choice).is_err(),
        "expected refusal for {owner:?} at rev {revision} choice `{choice}`"
    );
    assert_eq!(session.game().observe(), before);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

fn piece_count(
    view: &cuba_libre_unfolded::Observation,
    space_id: &str,
    faction: Faction,
    kind: Kind,
    state: State,
) -> u8 {
    view.spaces
        .iter()
        .find(|s| s.id == space_id)
        .expect("space exists")
        .pieces
        .iter()
        .filter(|p| p.faction == faction && p.kind == kind && p.state == state)
        .map(|p| p.count)
        .sum()
}

fn available_count(view: &cuba_libre_unfolded::Observation, faction: Faction, kind: Kind) -> u8 {
    view.available
        .iter()
        .filter(|g| g.faction == faction && g.kind == kind)
        .map(|g| g.count)
        .sum()
}

fn space_support(view: &cuba_libre_unfolded::Observation, space_id: &str) -> i8 {
    view.spaces
        .iter()
        .find(|s| s.id == space_id)
        .expect("space exists")
        .support
}

struct Room {
    session: Session,
    path: PathBuf,
}

impl Table for Room {
    fn game(&self) -> &Game {
        self.session.game()
    }
    fn reports(&self) -> Vec<Report> {
        self.session.reports()
    }
    fn proclamations(&self) -> &[Proclamation] {
        self.session.proclamations()
    }
    fn settled(&self) -> bool {
        true
    }
    fn commit(&mut self, faction: Faction, revision: u64, choice: &str) -> Result<(), String> {
        self.session
            .submit(faction, revision, choice)
            .map(|_| ())
            .map_err(|err| err.to_string())
    }
    fn publish(
        &mut self,
        faction: Faction,
        revision: u64,
        card: u8,
        text: &str,
    ) -> Result<(), String> {
        self.session
            .publish(faction, revision, card, text)
            .map_err(|err| err.to_string())
    }
}

/// AC 1 & AC 2: At the prepared opening, 26July executes unshaded, compares both
/// beneficiaries, grants itself the free Rally, places 4 Underground Guerrillas in
/// Sierra Maestra (cost 0, Available 12 -> 8, Base stays, Active Opposition unchanged,
/// no SA granted, Directorio becomes 2nd Eligible with NO 2nd Event), checks deliberate
/// zero placement and out-of-range refusal, checks granting to Directorio (no qualifying
/// Base), and checks Operation Only excludes unshaded Event.
#[test]
fn opening_26july_unshaded_places_four_checks_range_zero_and_no_base_and_hands_to_directorio() {
    let dir = tempfile::tempdir().unwrap();

    // Branch A: 26July opening unshaded -> grant to 26July -> place 4 in Sierra Maestra.
    let path_a = dir.path().join("m26-place-4.json");
    let mut session = Session::create_seeded(&path_a, 5).unwrap();
    let opening = session.game().observe();
    let unshaded_choice = opening
        .choices
        .iter()
        .find(|c| c.action() == "event:unshaded")
        .expect("event:unshaded offered at opening");
    assert!(
        unshaded_choice.supported,
        "26July must execute unshaded at opening"
    );
    assert_eq!(unshaded_choice.owner, M26);

    act(&mut session, "event:unshaded");
    let choose_ben = session.game().observe();
    assert_eq!(choose_ben.revision, 1);
    assert_eq!(choose_ben.owner, M26);
    assert_eq!(choose_ben.executing, Some(M26));
    assert_eq!(choose_ben.event_executor, Some(M26));
    assert_eq!(
        choose_ben.event,
        Some(EventProgress::ChooseRallyBeneficiary)
    );
    let ben_m26 = choose_ben
        .choices
        .iter()
        .find(|c| c.action() == "rally:beneficiary:26july")
        .expect("26July beneficiary option");
    let ben_dr = choose_ben
        .choices
        .iter()
        .find(|c| c.action() == "rally:beneficiary:directorio")
        .expect("Directorio beneficiary option");
    assert!(ben_m26.supported && ben_m26.explanation.contains("Sierra Maestra"));
    assert!(ben_dr.supported && ben_dr.explanation.contains("No qualifying Base spaces"));
    assert!(
        choose_ben
            .choices
            .iter()
            .any(|c| c.action() == "transfer" && c.supported && c.owner == M26)
    );
    assert!(
        choose_ben
            .choices
            .iter()
            .any(|c| c.action() == "remove" && c.supported && c.owner == M26)
    );

    act(&mut session, "rally:beneficiary:26july");
    let rally_open = session.game().observe();
    assert_eq!(rally_open.revision, 2);
    assert_eq!(rally_open.owner, M26);
    assert_eq!(rally_open.executing, Some(M26));
    assert_eq!(rally_open.event_executor, Some(M26));
    assert_eq!(rally_open.resources, opening.resources);
    // Untouched opening: Sierra Maestra is 26July's only qualifying Base space (no choice of space).
    assert!(space_targets(&rally_open).is_none());
    let place_actions: Vec<&str> = rally_open
        .choices
        .iter()
        .map(|c| c.action())
        .filter(|a| a.starts_with("rally:sierra-maestra:"))
        .collect();
    assert_eq!(
        place_actions,
        [
            "rally:sierra-maestra:place:0",
            "rally:sierra-maestra:place:1",
            "rally:sierra-maestra:place:2",
            "rally:sierra-maestra:place:3",
            "rally:sierra-maestra:place:4",
        ]
    );
    // Preview of placing 4 (completes 1st Eligible Event, hands off to Directorio 2nd Eligible).
    let place_4 = rally_open
        .choices
        .iter()
        .find(|c| c.action() == "rally:sierra-maestra:place:4")
        .unwrap();
    let p4 = place_4.preview.as_ref().expect("place:4 has preview");
    assert_eq!(p4.records, Some(SequenceBox::Event));
    assert!(p4.next_card.is_none());
    assert_eq!(p4.next.as_ref().map(|n| n.faction), Some(Directorio));
    assert!(
        p4.on_commit
            .iter()
            .any(|i| i.text == "26July becomes Ineligible for card 18"),
        "expected 26July Ineligible item: {:?}",
        p4.on_commit
    );

    // Out-of-range placement (5) and wrong-seat submission are refused without mutation.
    assert_refused_without_mutation(
        &mut session,
        &path_a,
        M26,
        2,
        "2:rally:sierra-maestra:place:5",
    );
    assert_refused_without_mutation(
        &mut session,
        &path_a,
        Directorio,
        2,
        "2:rally:sierra-maestra:place:4",
    );

    act(&mut session, "rally:sierra-maestra:place:4");
    let after_place = session.game().observe();
    assert_eq!(after_place.revision, 3);
    assert_eq!(
        after_place.resources, opening.resources,
        "free Rally costs 0"
    );
    assert_eq!(available_count(&after_place, M26, Kind::Guerrilla), 8);
    assert_eq!(
        piece_count(
            &after_place,
            "sierra-maestra",
            M26,
            Kind::Base,
            State::Ordinary
        ),
        1
    );
    assert_eq!(
        piece_count(
            &after_place,
            "sierra-maestra",
            M26,
            Kind::Guerrilla,
            State::Underground
        ),
        4
    );
    assert_eq!(
        space_support(&after_place, "sierra-maestra"),
        -2,
        "actual Active Opposition stays unchanged"
    );
    assert_eq!(after_place.eligibility.m26_box, Some(SequenceBox::Event));
    assert_eq!(after_place.eligibility.m26_next_card, Some(false));
    assert_eq!(after_place.eligibility.event_restriction, None);
    assert_eq!(after_place.eligibility.next_card, None);
    assert_eq!(after_place.owner, Directorio);
    assert_eq!(after_place.executing, None);
    assert_eq!(
        after_place.cards.current.status,
        EventStatus::Resolved {
            faction: M26,
            text: EventText::Unshaded,
        }
    );
    // Directorio is 2nd Eligible with Pass + Operations/SAs, NO 2nd Event and NO Limited Operation.
    assert!(
        after_place
            .choices
            .iter()
            .any(|c| c.action() == "directorio:pass" && c.supported && c.owner == Directorio)
    );
    assert!(
        after_place.choices.iter().all(|c| !matches!(
            c.action(),
            "event:unshaded" | "event:shaded" | "directorio:limited-operation"
        )),
        "no 2nd Event or Limited Operation after 1st Eligible Event: {:?}",
        after_place.choices
    );
    assert_refused_without_mutation(&mut session, &path_a, Directorio, 3, "3:event:unshaded");
    assert_refused_without_mutation(&mut session, &path_a, Directorio, 3, "3:event:shaded");
    assert_eq!(reopen(&path_a).game().observe(), after_place);

    // Branch B: deliberate zero placement (`rally:sierra-maestra:place:0`).
    let path_b = dir.path().join("m26-place-0.json");
    let mut zero = Session::create_seeded(&path_b, 5).unwrap();
    act(&mut zero, "event:unshaded");
    act(&mut zero, "rally:beneficiary:26july");
    act(&mut zero, "rally:sierra-maestra:place:0");
    let after_zero = zero.game().observe();
    assert_eq!(available_count(&after_zero, M26, Kind::Guerrilla), 12);
    assert_eq!(
        piece_count(
            &after_zero,
            "sierra-maestra",
            M26,
            Kind::Guerrilla,
            State::Underground
        ),
        0
    );
    assert_eq!(space_support(&after_zero, "sierra-maestra"), -2);
    assert_eq!(after_zero.owner, Directorio);
    assert_eq!(after_zero.eligibility.m26_box, Some(SequenceBox::Event));
    assert_eq!(reopen(&path_b).game().observe(), after_zero);

    // Branch C: 26July grants Rally to Directorio (no qualifying Base -> resolves without placement).
    let path_c = dir.path().join("m26-grant-dr-nobase.json");
    let mut nobase = Session::create_seeded(&path_c, 5).unwrap();
    act(&mut nobase, "event:unshaded");
    let preview_dr = nobase
        .game()
        .observe()
        .choices
        .into_iter()
        .find(|c| c.action() == "rally:beneficiary:directorio")
        .unwrap();
    let p_dr = preview_dr
        .preview
        .as_ref()
        .expect("no-Base beneficiary preview");
    assert_eq!(p_dr.records, Some(SequenceBox::Event));
    assert_eq!(p_dr.next.as_ref().map(|n| n.faction), Some(Directorio));
    assert!(
        p_dr.on_commit
            .iter()
            .any(|i| i.text == "26July becomes Ineligible for card 18"),
        "{:?}",
        p_dr.on_commit
    );
    act(&mut nobase, "rally:beneficiary:directorio");
    let after_nobase = nobase.game().observe();
    assert_eq!(after_nobase.owner, Directorio);
    assert_eq!(after_nobase.resources, opening.resources);
    assert_eq!(available_count(&after_nobase, M26, Kind::Guerrilla), 12);
    assert_eq!(
        after_nobase.event,
        Some(EventProgress::Complete(EventOutcome::Unshaded(Rally {
            beneficiary: Directorio,
            resolutions: vec![],
        })))
    );
    assert_eq!(reopen(&path_c).game().observe(), after_nobase);

    // Branch D: Operation Only (Terror without Kidnap) excludes unshaded Event.
    let path_d = dir.path().join("op-only-no-event.json");
    let mut op_only = Session::create_seeded(&path_d, 5).unwrap();
    act(&mut op_only, "terror");
    // End Terror follows a resolved space (#563): Syndicate funds Oriente's.
    for action in [
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente",
        "end-terror",
    ] {
        act(&mut op_only, action);
    }
    let dr_op = op_only.game().observe();
    assert!(dr_op.choices.iter().all(|c| c.action() != "event:unshaded"));
    assert_refused_without_mutation(
        &mut op_only,
        &path_d,
        Directorio,
        dr_op.revision,
        &format!("{}:event:unshaded", dr_op.revision),
    );
}

/// AC 3: Delegated Rally ownership, handback & Eligibility:
/// - `26July Pass -> Directorio unshaded -> grant to 26July`: Directorio spends card
///   action (becomes Ineligible), 26July directs Rally (stays Eligible!), Government
///   wakes as 2nd Eligible; if Gov & Syn Pass, 26July stays Eligible for Pact.
/// - `26July Pass -> Directorio Pass -> Government unshaded -> grant to 26July ->
///   Syndicate Pass`: 26July, Directorio, and Syndicate all stay Eligible for Pact;
///   unshaded introduces NO restriction on 26July (distinguishing it from shaded).
#[test]
fn delegated_directorio_and_government_unshaded_preserve_eligibility_and_no_restriction() {
    let dir = tempfile::tempdir().unwrap();

    // Route 1: 26July Pass -> Directorio unshaded -> grant to 26July -> Gov Pass -> Syn Pass.
    let path1 = dir.path().join("dr-first-delegates-to-m26.json");
    let mut session = Session::create_seeded(&path1, 5).unwrap();
    act(&mut session, "pass");
    act(&mut session, "event:unshaded");
    let choosing = session.game().observe();
    assert_eq!(choosing.owner, Directorio);
    assert_eq!(choosing.executing, Some(Directorio));
    assert_eq!(choosing.event_executor, Some(Directorio));

    act(&mut session, "rally:beneficiary:26july");
    let delegated = session.game().observe();
    assert_eq!(delegated.owner, M26);
    assert_eq!(delegated.executing, Some(M26));
    assert_eq!(delegated.event_executor, Some(Directorio));
    // Reopen during delegated Rally: exact same ownership and state.
    assert_eq!(reopen(&path1).game().observe(), delegated);
    // Refusals: executor (Directorio) cannot commit beneficiary's Rally; stale rev refused.
    assert_refused_without_mutation(
        &mut session,
        &path1,
        Directorio,
        delegated.revision,
        &format!("{}:rally:sierra-maestra:place:4", delegated.revision),
    );
    assert_refused_without_mutation(
        &mut session,
        &path1,
        M26,
        delegated.revision - 1,
        &format!("{}:rally:sierra-maestra:place:4", delegated.revision - 1),
    );
    // Preview must credit Directorio (Event executor) as Ineligible, NOT 26July!
    let place4 = delegated
        .choices
        .iter()
        .find(|c| c.action() == "rally:sierra-maestra:place:4")
        .unwrap();
    let p4 = place4.preview.as_ref().unwrap();
    assert_eq!(p4.records, Some(SequenceBox::Event));
    assert!(
        p4.on_commit
            .iter()
            .any(|i| i.text == "Directorio becomes Ineligible for card 18"),
        "expected Directorio Ineligible, not 26July: {:?}",
        p4.on_commit
    );
    assert!(
        p4.on_commit
            .iter()
            .all(|i| !i.text.contains("26July becomes Ineligible")),
        "{:?}",
        p4.on_commit
    );

    act(&mut session, "rally:sierra-maestra:place:4");
    let gov_turn = session.game().observe();
    assert_eq!(gov_turn.owner, Government);
    assert_eq!(gov_turn.executing, None);
    assert_eq!(
        gov_turn.eligibility.directorio_box,
        Some(SequenceBox::Event)
    );
    assert_eq!(gov_turn.eligibility.m26_next_card, Some(true));
    assert_eq!(gov_turn.eligibility.event_restriction, None);
    assert!(
        gov_turn
            .choices
            .iter()
            .all(|c| c.action() != "event:unshaded")
    );

    act(&mut session, "government:pass");
    act(&mut session, "syndicate:pass");
    let settled = session.game().observe();
    assert!(settled.eligibility.next_card.is_some());
    assert_eq!(settled.current_card, 17);
    assert_eq!(settled.preview_card, 18);
    assert_eq!(settled.resources, [9, 1, 5, 16]);
    assert_eq!(settled.eligibility.event_restriction, None);
    assert_eq!(
        settled.eligibility.next_card,
        Some([
            CardEndEligibility {
                faction: Government,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
            CardEndEligibility {
                faction: M26,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
            CardEndEligibility {
                faction: Directorio,
                eligible: false,
                reason: EligibilityReason::ExecutedEvent,
            },
            CardEndEligibility {
                faction: Syndicate,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
        ])
    );
    // The settled outcome reopens cleanly, then advances: the free Rally left 26July
    // Eligible (R 3.1.2), so 26July opens Pact of Caracas, Government 2nd (#545).
    assert_eq!(reopen(&path1).game().observe(), settled);
    super::card_17_advance::advance_to_pact(&mut session, &path1, &[Government, M26, Syndicate]);

    // Route 2: 26July Pass -> Directorio Pass -> Government unshaded -> grant to 26July -> Syn Pass.
    let path2 = dir.path().join("gov-first-unshaded-no-restriction.json");
    let mut gov_s = Session::create_seeded(&path2, 5).unwrap();
    act(&mut gov_s, "pass");
    act(&mut gov_s, "directorio:pass");
    act(&mut gov_s, "event:unshaded");
    assert_eq!(gov_s.game().observe().event_executor, Some(Government));
    act(&mut gov_s, "rally:beneficiary:26july");
    act(&mut gov_s, "rally:sierra-maestra:place:4");
    let syn_turn = gov_s.game().observe();
    assert_eq!(syn_turn.owner, Syndicate);
    assert_eq!(
        syn_turn.eligibility.government_box,
        Some(SequenceBox::Event)
    );
    assert_eq!(syn_turn.eligibility.event_restriction, None);

    act(&mut gov_s, "syndicate:pass");
    let gov_settled = gov_s.game().observe();
    assert!(gov_settled.eligibility.next_card.is_some());
    assert_eq!(gov_settled.resources, [6, 1, 6, 16]);
    assert_eq!(
        gov_settled.eligibility.event_restriction, None,
        "unshaded introduces no restriction on 26July"
    );
    assert_eq!(
        gov_settled.eligibility.next_card,
        Some([
            CardEndEligibility {
                faction: Government,
                eligible: false,
                reason: EligibilityReason::ExecutedEvent,
            },
            CardEndEligibility {
                faction: M26,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
            CardEndEligibility {
                faction: Directorio,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
            CardEndEligibility {
                faction: Syndicate,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
        ])
    );
    assert_eq!(reopen(&path2).game().observe(), gov_settled);
    // 26July opens Pact of Caracas, Directorio 2nd, where this build stops (#545).
    super::card_17_advance::advance_to_pact(&mut gov_s, &path2, &[M26, Directorio, Syndicate]);
}

/// AC 1 & AC 3: Government as replacement 2nd Eligible executes unshaded *Alberto Bayo*
/// (`Terror+Kidnap -> Directorio Pass -> Government unshaded`), both granting Rally to
/// 26July (delegated placement -> settles once) and granting Rally to Directorio
/// (no qualifying Base -> settles at once), with Directorio and Syndicate Eligible and
/// 26July and Government Ineligible; each advances to Pact of Caracas, which stops at
/// Directorio's opening decision (#545).
#[test]
fn government_replacement_second_eligible_unshaded_settles_card_17() {
    let dir = tempfile::tempdir().unwrap();

    // Branch A: Terror+Kidnap -> DR Pass -> Gov unshaded -> grant to 26July -> place 4 -> settle.
    let path_a = dir.path().join("gov-second-unshaded-m26.json");
    let mut s_a = Session::create_seeded(&path_a, 5).unwrap();
    for step in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
    ] {
        act(&mut s_a, step);
    }
    let gov_menu = s_a.game().observe();
    assert_eq!(gov_menu.owner, Government);
    assert!(
        gov_menu
            .choices
            .iter()
            .any(|c| c.action() == "event:unshaded" && c.supported && c.owner == Government)
    );
    act(&mut s_a, "event:unshaded");
    assert_eq!(s_a.game().observe().event_executor, Some(Government));
    act(&mut s_a, "rally:beneficiary:26july");
    let delegated = s_a.game().observe();
    assert_eq!(delegated.owner, M26);
    assert_eq!(delegated.executing, Some(M26));
    assert_eq!(delegated.event_executor, Some(Government));
    assert_eq!(reopen(&path_a).game().observe(), delegated);

    act(&mut s_a, "rally:sierra-maestra:place:4");
    let settled_a = s_a.game().observe();
    assert_eq!(settled_a.current_card, 17);
    assert_eq!(settled_a.preview_card, 18);
    assert_eq!(settled_a.eligibility.event_restriction, None);
    assert_eq!(settled_a.eligibility.card_actions.len(), 3);
    assert_eq!(settled_a.eligibility.card_actions[2].faction, Government);
    assert_eq!(
        settled_a.eligibility.card_actions[2].kind,
        CardActionKind::Event(Some(EventText::Unshaded))
    );
    assert_eq!(
        settled_a.eligibility.next_card,
        Some([
            CardEndEligibility {
                faction: Government,
                eligible: false,
                reason: EligibilityReason::ExecutedEvent,
            },
            CardEndEligibility {
                faction: M26,
                eligible: false,
                reason: EligibilityReason::ExecutedOperation,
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
        ])
    );
    assert_eq!(reopen(&path_a).game().observe(), settled_a);
    // Terror with Kidnap, but Government's Event: Directorio opens Pact of Caracas,
    // Syndicate 2nd, where this build stops (#545).
    super::card_17_advance::advance_to_pact(&mut s_a, &path_a, &[Directorio, Syndicate]);

    // Branch B: Terror+Kidnap -> DR Pass -> Gov unshaded -> grant to Directorio (no Base) -> settles at once.
    let path_b = dir.path().join("gov-second-unshaded-dr-nobase.json");
    let mut s_b = Session::create_seeded(&path_b, 5).unwrap();
    for step in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "event:unshaded",
        "rally:beneficiary:directorio",
    ] {
        act(&mut s_b, step);
    }
    let settled_b = s_b.game().observe();
    assert_eq!(
        settled_b.eligibility.next_card,
        settled_a.eligibility.next_card
    );
    assert_eq!(available_count(&settled_b, M26, Kind::Guerrilla), 12);
    assert_eq!(reopen(&path_b).game().observe(), settled_b);
    super::card_17_advance::advance_to_pact(&mut s_b, &path_b, &[Directorio, Syndicate]);
}

/// AC 1, AC 3, AC 4 & AC 5: Syndicate as 1st Eligible (after 3 Passes) and replacement
/// 2nd Eligible (after Terror+Kidnap + 2 Passes), Syndicate Casino management during
/// `ChooseRallyBeneficiary`, giver-only transfer authorization during delegated Rally,
/// reopen during a Transfer request, removing last qualifying Base closes Rally cleanly,
/// and Directorio's supported 2nd Eligible unshaded advance to Pact is preserved.
#[test]
fn syndicate_unshaded_first_and_second_eligible_with_casino_management_and_transfers() {
    let dir = tempfile::tempdir().unwrap();

    // Route A: 3 Passes -> Syndicate 1st Eligible unshaded -> Casino management ->
    // grant to 26July -> 26July asks Government -> reopen Transfer request ->
    // Government authorizes -> 26July removes last Base -> done-removal settles once!
    let path_a = dir
        .path()
        .join("syn-first-casino-transfer-remove-base.json");
    let mut session = Session::create_seeded(&path_a, 5).unwrap();
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:pass");
    act(&mut session, "event:unshaded");
    let syn_choose = session.game().observe();
    assert_eq!(syn_choose.owner, Syndicate);
    assert_eq!(syn_choose.executing, Some(Syndicate));
    assert_eq!(syn_choose.event_executor, Some(Syndicate));

    // Syndicate Casino management during ChooseRallyBeneficiary.
    act(&mut session, "remove");
    let syn_mgmt = session.game().observe();
    assert!(
        syn_mgmt
            .choices
            .iter()
            .any(|c| c.action() == "close-casino:havana:open-casino:1" && c.supported)
    );
    assert!(
        syn_mgmt
            .choices
            .iter()
            .any(|c| c.action() == "remove:havana:open-casino:1" && c.supported)
    );
    act(&mut session, "close-casino:havana:open-casino:1");
    assert_eq!(
        piece_count(
            &session.game().observe(),
            "havana",
            Syndicate,
            Kind::Casino,
            State::Closed
        ),
        1
    );
    act(&mut session, "done-removal");
    assert_eq!(
        session.game().observe().event,
        Some(EventProgress::ChooseRallyBeneficiary)
    );

    // Grant Rally to 26July -> 26July asks Government for 2 Resources (giver != executor/beneficiary).
    act(&mut session, "rally:beneficiary:26july");
    act(&mut session, "transfer");
    act(&mut session, "ask:0:2");
    let pending_tx = session.game().observe();
    assert_eq!(pending_tx.owner, Government);
    assert_eq!(pending_tx.executing, Some(M26));
    assert_eq!(pending_tx.event_executor, Some(Syndicate));
    assert_eq!(reopen(&path_a).game().observe(), pending_tx);
    // Neither executor (Syndicate) nor beneficiary (26July) may authorize Government's Resources!
    assert_refused_without_mutation(
        &mut session,
        &path_a,
        Syndicate,
        pending_tx.revision,
        &format!("{}:authorize:2", pending_tx.revision),
    );
    assert_refused_without_mutation(
        &mut session,
        &path_a,
        M26,
        pending_tx.revision,
        &format!("{}:authorize:2", pending_tx.revision),
    );
    act(&mut session, "authorize:2");
    assert_eq!(session.game().observe().resources, [7, 3, 6, 15]);
    assert_eq!(session.game().observe().owner, M26);

    // 26July removes its last Base in Sierra Maestra -> done-removal finishes Rally & settles once.
    act(&mut session, "remove");
    act(&mut session, "remove:sierra-maestra:base:1");
    let done_choice = session
        .game()
        .observe()
        .choices
        .into_iter()
        .find(|c| c.action() == "done-removal")
        .unwrap();
    assert_eq!(done_choice.label, "Done · finish free Rally");
    act(&mut session, "done-removal");
    let settled_a = session.game().observe();
    assert!(settled_a.eligibility.next_card.is_some());
    assert_eq!(
        settled_a.eligibility.syndicate_box,
        Some(SequenceBox::Event)
    );
    assert_eq!(
        settled_a.eligibility.next_card,
        Some([
            CardEndEligibility {
                faction: Government,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
            CardEndEligibility {
                faction: M26,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
            CardEndEligibility {
                faction: Directorio,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
            CardEndEligibility {
                faction: Syndicate,
                eligible: false,
                reason: EligibilityReason::ExecutedEvent,
            },
        ])
    );
    assert_eq!(reopen(&path_a).game().observe(), settled_a);
    // 26July opens Pact of Caracas, Directorio 2nd, where this build stops (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path_a, &[Government, M26, Directorio]);

    // Route B: Terror with Kidnap -> DR Pass -> Gov Pass -> Syndicate 2nd Eligible unshaded ->
    // grant to 26July -> place 4 -> settles once with 4 chronological actions.
    let path_b = dir.path().join("syn-second-unshaded.json");
    let mut s_b = Session::create_seeded(&path_b, 5).unwrap();
    for step in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "government:pass",
        "event:unshaded",
        "rally:beneficiary:26july",
        "rally:sierra-maestra:place:4",
    ] {
        act(&mut s_b, step);
    }
    let settled_b = s_b.game().observe();
    assert!(settled_b.eligibility.next_card.is_some());
    assert_eq!(settled_b.eligibility.card_actions.len(), 4);
    assert_eq!(
        settled_b.eligibility.card_actions[3].kind,
        CardActionKind::Event(Some(EventText::Unshaded))
    );
    assert_eq!(settled_b.eligibility.card_actions[3].faction, Syndicate);
    assert_eq!(
        settled_b.eligibility.next_card,
        Some([
            CardEndEligibility {
                faction: Government,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
            CardEndEligibility {
                faction: M26,
                eligible: false,
                reason: EligibilityReason::ExecutedOperation,
            },
            CardEndEligibility {
                faction: Directorio,
                eligible: true,
                reason: EligibilityReason::Passed,
            },
            CardEndEligibility {
                faction: Syndicate,
                eligible: false,
                reason: EligibilityReason::ExecutedEvent,
            },
        ])
    );
    assert_eq!(reopen(&path_b).game().observe(), settled_b);
    // Terror with Kidnap, but Syndicate's Event: Directorio opens Pact of Caracas,
    // Government 2nd, where this build stops (#545).
    super::card_17_advance::advance_to_pact(&mut s_b, &path_b, &[Government, Directorio]);

    // Route C: Preserve Directorio's supported 2nd Eligible unshaded advance to Pact of Caracas.
    let path_c = dir.path().join("dr-second-unshaded-advance.json");
    let mut s_c = Session::create_seeded(&path_c, 5).unwrap();
    for step in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "event:unshaded",
        "rally:beneficiary:26july",
        "rally:sierra-maestra:place:4",
    ] {
        act(&mut s_c, step);
    }
    let ready_advance = s_c.game().observe();
    assert!(
        ready_advance
            .choices
            .iter()
            .any(|c| c.action() == "advance-card" && c.supported)
    );
    act(&mut s_c, "advance-card");
    assert_eq!(s_c.game().observe().current_card, 18);
    assert_eq!(s_c.game().observe().owner, Government);
}

/// AC 4 & AC 5: Host wakes executor, beneficiary, giver and next Eligible in order;
/// factual Reports and Editions preserve executor vs beneficiary attribution;
/// Brief does not hardcode Directorio as card 17 unshaded executor.
#[test]
fn faction_seat_host_wakes_executor_beneficiary_giver_and_attributes_reports_and_editions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("host-delegated-unshaded.json");
    struct Driver {
        host: Host<u32>,
        room: Room,
        editions: Editions,
        plays: [bool; 4],
        now: Instant,
        next_id: u32,
        answers: BTreeMap<u32, Value>,
    }
    impl Driver {
        fn send(&mut self, req: Value) -> u32 {
            self.next_id += 1;
            for (id, answer) in
                self.host
                    .receive(&req.to_string(), self.next_id, &mut self.room, self.now)
            {
                self.answers.insert(id, answer);
            }
            self.next_id
        }
        fn note_decision(&mut self, decider: Faction) {
            let seen = self.room.session.game().observe();
            let plays = self.plays;
            let room = &self.room;
            self.editions
                .decided(&seen, decider, |rev| room.session.reports_since(rev), plays);
        }
    }

    // Human plays Syndicate; agents play 26July, Directorio, and Government.
    let session = Session::create_seeded(&path, 5).unwrap();
    let editions = Editions::from(&session.game().observe());
    let plays = [false, false, false, true];
    let mut d = Driver {
        host: Host::new(),
        room: Room {
            session,
            path: path.clone(),
        },
        editions,
        plays,
        now: Instant::now(),
        next_id: 0,
        answers: BTreeMap::new(),
    };
    for faction in [M26, Directorio, Government] {
        d.host.hand_over(faction);
    }
    let mut players = HashMap::new();
    for faction in [M26, Directorio, Government] {
        let req = d.send(json!({"op":"join","faction":faction.name()}));
        let joined = d.answers.remove(&req).unwrap();
        assert_eq!(joined["status"], "joined");
        players.insert(faction, joined["player"].as_str().unwrap().to_owned());
    }

    // Brief::of for 26July must not hardcode "if Directorio executes the unshaded Event".
    let brief = Brief::of(&d.room.session.game().observe(), M26);
    let rally_op = brief
        .operations
        .iter()
        .find(|op| op.name == "Rally")
        .expect("Rally operation in brief");
    assert!(
        !rally_op.played.contains("if Directorio executes"),
        "brief must not hardcode Directorio: {}",
        rally_op.played
    );

    // 26July Passes -> Directorio wakes as 1st Eligible.
    let dr_wait = d.send(json!({"op":"wait","player":players[&Directorio]}));
    assert!(!d.answers.contains_key(&dr_wait));
    let r = d.send(json!({"op":"choose","player":players[&M26],"revision":0,"id":"0:pass"}));
    assert_eq!(d.answers.remove(&r).unwrap()["status"], "applied");
    d.note_decision(M26);
    let dr_woke = d.answers.remove(&dr_wait).expect("Directorio woke");
    assert_eq!(dr_woke["status"], "decision");
    assert_eq!(dr_woke["view"]["decision"]["faction"], "Directorio");
    // Clear Pass edition so we inspect Directorio's Event edition cleanly.
    while d.editions.due() {
        d.editions.open_next();
        d.editions.put_away();
    }

    // Directorio opens unshaded Event and grants Rally to 26July -> 26July wakes!
    let m26_wait = d.send(json!({"op":"wait","player":players[&M26]}));
    assert!(!d.answers.contains_key(&m26_wait));
    for (rev, id) in [(1, "1:event:unshaded"), (2, "2:rally:beneficiary:26july")] {
        let r = d.send(json!({"op":"choose","player":players[&Directorio],"revision":rev,"id":id}));
        assert_eq!(d.answers.remove(&r).unwrap()["status"], "applied");
        d.note_decision(Directorio);
    }
    let m26_woke = d.answers.remove(&m26_wait).expect("26July woke for Rally");
    assert_eq!(m26_woke["status"], "decision");
    assert_eq!(m26_woke["view"]["decision"]["faction"], "M26");
    assert_eq!(m26_woke["view"]["state"]["event_executor"], "Directorio");
    assert_eq!(m26_woke["view"]["state"]["executing"], "M26");
    assert_eq!(
        d.host.state(M26, d.room.session.game(), d.now),
        SeatState::Thinking
    );
    // Directorio cannot commit 26July's Rally placement.
    let wrong = d.send(
        json!({"op":"choose","player":players[&Directorio],"revision":3,"id":"3:rally:sierra-maestra:place:4"}),
    );
    assert_eq!(d.answers.remove(&wrong).unwrap()["status"], "refused");

    // 26July asks Government for 1 Resource -> Government wakes as giver!
    let gov_wait = d.send(json!({"op":"wait","player":players[&Government]}));
    assert!(!d.answers.contains_key(&gov_wait));
    for (rev, id) in [(3, "3:transfer"), (4, "4:ask:0:1")] {
        let r = d.send(json!({"op":"choose","player":players[&M26],"revision":rev,"id":id}));
        assert_eq!(d.answers.remove(&r).unwrap()["status"], "applied");
        d.note_decision(M26);
    }
    let gov_woke = d
        .answers
        .remove(&gov_wait)
        .expect("Government woke as giver");
    assert_eq!(gov_woke["status"], "decision");
    assert_eq!(gov_woke["view"]["decision"]["faction"], "Government");
    // Neither executor nor beneficiary may authorize Government's Resources.
    for wrong_f in [Directorio, M26] {
        let bad = d.send(
            json!({"op":"choose","player":players[&wrong_f],"revision":5,"id":"5:authorize:1"}),
        );
        assert_eq!(d.answers.remove(&bad).unwrap()["status"], "refused");
    }
    let m26_wait2 = d.send(json!({"op":"wait","player":players[&M26]}));
    let r = d.send(
        json!({"op":"choose","player":players[&Government],"revision":5,"id":"5:authorize:1"}),
    );
    assert_eq!(d.answers.remove(&r).unwrap()["status"], "applied");
    d.note_decision(Government);
    assert_eq!(
        d.answers.remove(&m26_wait2).expect("26July woke again")["view"]["decision"]["faction"],
        "M26"
    );

    // 26July places 4 in Sierra Maestra -> Government wakes as 2nd Eligible, and Edition fires!
    let gov_wait2 = d.send(json!({"op":"wait","player":players[&Government]}));
    let r = d.send(
        json!({"op":"choose","player":players[&M26],"revision":6,"id":"6:rally:sierra-maestra:place:4"}),
    );
    assert_eq!(d.answers.remove(&r).unwrap()["status"], "applied");
    d.note_decision(M26);
    let gov_2nd = d
        .answers
        .remove(&gov_wait2)
        .expect("Government woke as 2nd Eligible");
    assert_eq!(gov_2nd["view"]["decision"]["faction"], "Government");
    assert_eq!(gov_2nd["view"]["state"]["resources"], json!([5, 2, 5, 15]));
    assert!(
        gov_2nd["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| !c["id"].as_str().unwrap().contains(":event:"))
    );

    // Completed Edition attributes Event to Directorio, Rally to 26July, transfer to Government!
    assert!(
        d.editions.due(),
        "human Syndicate receives completed Event Edition"
    );
    d.editions.open_next();
    let (_, edition) = d.editions.open().unwrap();
    let dr_report = &edition.report;
    assert_eq!(dr_report.faction, Directorio);
    assert_eq!(dr_report.action, Action::EventUnshaded);
    assert_eq!(dr_report.role, "1st Eligible");
    assert_eq!(dr_report.recorded, Some("Event"));
    assert_eq!(
        dr_report.summary.as_deref(),
        Some("Directorio grants the free Rally to 26July.")
    );
    assert!(
        dr_report
            .articles
            .iter()
            .any(|a| a.title == "26July Rallies in Sierra Maestra"),
        "{:?}",
        dr_report.articles
    );
    assert!(
        dr_report
            .articles
            .iter()
            .any(|a| a.title == "Government gives 26July 1 Resource"),
        "{:?}",
        dr_report.articles
    );
    let elig = dr_report
        .notes
        .iter()
        .find(|n| n.title == "Eligibility")
        .expect("Eligibility note");
    assert!(
        elig.lines
            .iter()
            .any(|l| l == "Directorio recorded the Event."),
        "{:?}",
        elig.lines
    );
    assert!(
        elig.lines
            .iter()
            .any(|l| l == "Directorio is Ineligible for the next card."),
        "{:?}",
        elig.lines
    );
    assert!(
        elig.lines
            .iter()
            .any(|l| l == "Next: Government, 2nd Eligible."),
        "{:?}",
        elig.lines
    );
    d.editions.put_away();

    // Government Passes, human Syndicate Passes -> card 17 settles and waits for the
    // human to turn the card (#545).
    let r = d.send(
        json!({"op":"choose","player":players[&Government],"revision":7,"id":"7:government:pass"}),
    );
    assert_eq!(d.answers.remove(&r).unwrap()["status"], "applied");
    d.note_decision(Government);
    d.room
        .session
        .submit(Syndicate, 8, "8:syndicate:pass")
        .unwrap();
    let view_m26 = d.send(json!({"op":"observe","player":players[&M26]}));
    let observed = d.answers.remove(&view_m26).unwrap();
    assert_eq!(observed["view"]["decision"]["stands"], "card");
    assert_eq!(observed["view"]["decision"]["yours"], false);
    assert_eq!(
        observed["view"]["state"]["eligibility"]["next_card"][1]["eligible"],
        json!(true),
        "26July stays Eligible for Pact"
    );
    assert_eq!(
        observed["view"]["state"]["eligibility"]["next_card"][2]["eligible"],
        json!(false),
        "Directorio is Ineligible for Pact"
    );
    assert_eq!(
        reopen(&d.room.path).game().observe(),
        d.room.session.game().observe()
    );
}
