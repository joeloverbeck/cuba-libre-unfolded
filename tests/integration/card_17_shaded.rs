//! #503: Shaded *Alberto Bayo* Event (card 17) wherever a faction earns it in
//! the prepared position (R 2.3.2–2.3.7, 5.1, 5.2, 1.4.1, 1.4.5, 1.5.1; Playbook p. 33).
//!
//! Independent expectations from the March 2019 Living Rules and Playbook p. 33:
//! - Card 17 printed order: 26July, Directorio, Government, Syndicate.
//! - Shaded text: "All 26July Guerrillas Active. 26July Ineligible through next card."
//! - Untouched opening 26July Guerrillas on the map: 2 Underground in Santiago de Cuba
//!   and 1 Underground in Oriente (0 Active).
//! - Any faction that earns the Event (1st Eligible, or 2nd Eligible after Operation +
//!   Special Activity) may choose either text regardless of faction (R 5.2).
//! - While executing the Event, the actual executor keeps voluntary Resource transfers
//!   (giver-only authorization, R 1.5.1), own-piece removal (R 1.4.1), and for Syndicate
//!   applicable Casino management (close open Casinos in place or return Casinos, R 1.4.5).
//!   Any committed side decision applies before final shaded effects are computed.
//! - After a 1st Eligible shaded Event (when another Eligible faction remains), the next
//!   Eligible becomes 2nd Eligible with Pass or Operation (with or without a Special
//!   Activity) — NO second Event (R 2.3.4).
//! - After a first Operation Only, Event is excluded and refused without mutation (R 2.3.4).
//! - Shaded overrides 26July's Pass so 26July is Ineligible through card 18 (Pact of
//!   Caracas) despite Passing earlier.
//! - Settle exactly once when the 2nd acting faction finishes or when the last Eligible
//!   faction acts, showing the true upcoming order and offering the human's advance
//!   into Pact of Caracas, which stops at its 1st Eligible faction's decision unless
//!   26July's Terror with Kidnap preceded Directorio's Event (#545).
use cuba_libre_unfolded::{
    CardActionKind, CardEndEligibility, EligibilityReason, EligibilityRestriction, EventOutcome,
    EventProgress, EventStatus, EventText, Faction, Game, Kind, Operation, SpecialActivity, State,
    editions::Editions,
    faction_seats::{Host, SeatState, Stands, Table},
    reports::{Action, Report},
    save::{Proclamation, Session},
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
        .filter(|p| p.faction == faction && p.kind == kind)
        .map(|p| p.count)
        .sum()
}

/// AC 1, 2, 3, 4, 5: 26July executes shaded *Alberto Bayo* at the opening, exercises
/// Resource transfer (giver-only authorization) and own-piece removal before resolving
/// (updating the preview and final flips), reopens pending and settled saves, and hands
/// 2nd Eligible to Directorio with Pass + Operations/SAs (no second Event, no Limited Op).
#[test]
fn opening_26july_shaded_previews_transfers_removes_flips_and_hands_to_directorio() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("m26-opening-shaded.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();

    let opening = session.game().observe();
    assert_eq!(opening.owner, M26);
    let shaded_offer = opening
        .choices
        .iter()
        .find(|c| c.action() == "event:shaded")
        .expect("event:shaded offered to 26July");
    assert!(shaded_offer.supported, "26July opening shaded is playable");
    let unshaded_offer = opening
        .choices
        .iter()
        .find(|c| c.action() == "event:unshaded")
        .expect("event:unshaded offered to 26July");
    assert!(
        unshaded_offer.supported,
        "26July opening unshaded is playable"
    );
    let shaded_note = shaded_offer.rule_notes.join(" ");
    assert!(
        shaded_note.contains("2 Underground 26July Guerrillas in Santiago de Cuba")
            && shaded_note.contains("1 in Oriente")
            && shaded_note.contains("keeps 26July Ineligible through card 18"),
        "opening shaded preview must name untouched flips and restriction: {shaded_note}"
    );

    // Commit event:shaded as 26July.
    act(&mut session, "event:shaded");
    let open = session.game().observe();
    assert_eq!(open.owner, M26);
    assert_eq!(open.executing, Some(M26));
    assert_eq!(open.event_executor, Some(M26));
    assert_eq!(open.event, Some(EventProgress::ExecuteShaded));
    assert_eq!(
        open.cards.current.status,
        EventStatus::InProgress {
            faction: M26,
            text: EventText::Shaded,
        }
    );
    let open_actions: Vec<_> = open.choices.iter().map(|c| c.action()).collect();
    assert_eq!(open_actions, ["resolve-shaded", "transfer", "remove"]);
    assert!(open.kidnap_stakes.is_none());

    // Untouched preview of resolve-shaded flips 2 in Santiago de Cuba and 1 in Oriente.
    let resolve_preview = open
        .choices
        .iter()
        .find(|c| c.action() == "resolve-shaded")
        .unwrap()
        .preview
        .as_ref()
        .expect("resolve-shaded has preview");
    let preview_flips: Vec<_> = resolve_preview
        .flips
        .iter()
        .map(|f| (f.space.as_str(), f.count, f.from, f.to))
        .collect();
    assert_eq!(
        preview_flips,
        [
            ("santiago", 2, State::Underground, State::Active),
            ("oriente", 1, State::Underground, State::Active),
        ]
    );
    assert!(
        resolve_preview.on_commit.iter().any(|item| item
            .text
            .contains("keeps 26July Ineligible through card 18")),
        "1st Eligible resolve-shaded ON COMMIT must include the restriction: {:?}",
        resolve_preview.on_commit
    );

    // Side decision 1: 26July asks Government for 1 Resource (giver-only authorization).
    act(&mut session, "transfer");
    act(&mut session, "ask:0:1");
    let asking = session.game().observe();
    assert_eq!(asking.owner, Government);
    // Neither Terror withdrawal nor 26July authorizing may appear during an Event!
    assert!(
        asking
            .choices
            .iter()
            .all(|c| c.action() != "end-terror" && c.action() != "back-to-choice"),
        "Event transfer must not offer Terror withdrawals: {:?}",
        asking.choices
    );
    let ask_rev = asking.revision;
    assert_refused_without_mutation(
        &mut session,
        &path,
        M26,
        ask_rev,
        &format!("{ask_rev}:authorize:1"),
    );
    act(&mut session, "authorize:1");
    assert_eq!(session.game().observe().resources, [5, 1, 5, 15]);

    // Side decision 2: 26July removes 1 Underground Guerrilla in Santiago de Cuba before resolving.
    act(&mut session, "remove");
    let removing = session.game().observe();
    let remove_santiago = removing
        .choices
        .iter()
        .find(|c| c.action() == "remove:santiago:underground:1")
        .expect("remove santiago underground 1 offered");
    assert!(
        !remove_santiago
            .explanation
            .contains("Earlier Terror markers"),
        "card 17 Event removal must not mention Terror/Kidnap: {}",
        remove_santiago.explanation
    );
    act(&mut session, "remove:santiago:underground:1");
    act(&mut session, "done-removal");

    // Reopen pending shaded Event on the same build.
    let pending_before = session.game().observe();
    let pending_bytes = std::fs::read(&path).unwrap();
    let reopened_pending = reopen(&path);
    assert_eq!(reopened_pending.game().observe(), pending_before);
    assert_eq!(std::fs::read(&path).unwrap(), pending_bytes);

    // Preview must now reflect the committed removal: only 1 in Santiago + 1 in Oriente.
    let updated_preview = pending_before
        .choices
        .iter()
        .find(|c| c.action() == "resolve-shaded")
        .unwrap()
        .preview
        .as_ref()
        .unwrap();
    let updated_flips: Vec<_> = updated_preview
        .flips
        .iter()
        .map(|f| (f.space.as_str(), f.count))
        .collect();
    assert_eq!(updated_flips, [("santiago", 1), ("oriente", 1)]);

    // Resolve shaded Event: 26July finishes as 1st Eligible, Directorio becomes 2nd Eligible.
    act(&mut session, "resolve-shaded");
    let after_shaded = session.game().observe();
    assert_eq!(after_shaded.event_executor, Some(M26));
    assert_eq!(after_shaded.executing, None);
    assert_eq!(after_shaded.owner, Directorio);
    assert!(after_shaded.finished);
    assert_eq!(
        piece_count(
            &after_shaded,
            "santiago",
            M26,
            Kind::Guerrilla,
            State::Underground
        ),
        0
    );
    assert_eq!(
        piece_count(
            &after_shaded,
            "santiago",
            M26,
            Kind::Guerrilla,
            State::Active
        ),
        1
    );
    assert_eq!(
        piece_count(
            &after_shaded,
            "oriente",
            M26,
            Kind::Guerrilla,
            State::Underground
        ),
        0
    );
    assert_eq!(
        piece_count(
            &after_shaded,
            "oriente",
            M26,
            Kind::Guerrilla,
            State::Active
        ),
        1
    );
    assert_eq!(available_count(&after_shaded, M26, Kind::Guerrilla), 13);
    assert_eq!(
        after_shaded.eligibility.event_restriction,
        Some(EligibilityRestriction {
            faction: M26,
            through_card: 18,
        })
    );
    assert_eq!(after_shaded.eligibility.first, M26);
    assert_eq!(after_shaded.eligibility.second, Some(Directorio));
    assert_eq!(after_shaded.eligibility.next_card, None);
    let next = after_shaded.next.as_ref().expect("2nd Eligible handoff");
    assert_eq!(next.faction, Directorio);
    assert_eq!(next.role, "2nd Eligible");
    assert_eq!(
        next.options,
        ["Pass", "Operation (with or without a Special Activity)"]
    );

    // Directorio's 2nd Eligible menu after a 1st Eligible Event: Pass + Ops/SAs, NO Event, NO LimOp.
    let dr_choices: Vec<_> = after_shaded
        .choices
        .iter()
        .map(|c| (c.action(), c.owner, c.supported))
        .collect();
    assert_eq!(
        dr_choices,
        [
            ("directorio:pass", Directorio, true),
            ("directorio:rally", Directorio, true),
            ("directorio:march", Directorio, true),
            ("directorio:attack", Directorio, true),
            ("directorio:terror", Directorio, true),
            ("directorio:subvert", Directorio, false),
            ("directorio:ambush", Directorio, false),
            ("directorio:assassinate", Directorio, false),
        ]
    );
    let dr_rev = after_shaded.revision;
    for illegal in [
        "event:shaded",
        "event:unshaded",
        "directorio:limited-operation",
    ] {
        assert_refused_without_mutation(
            &mut session,
            &path,
            Directorio,
            dr_rev,
            &format!("{dr_rev}:{illegal}"),
        );
    }

    // Remaining three factions Pass -> settles once; only the advance is offered (#545).
    act(&mut session, "directorio:pass");
    act(&mut session, "government:pass");
    act(&mut session, "syndicate:pass");
    let settled = session.game().observe();
    assert!(settled.eligibility.next_card.is_some());
    assert_eq!(Stands::of(session.game()), Stands::Card);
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
                eligible: false,
                reason: EligibilityReason::ExecutedEvent,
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

    // Reports attribute the shaded Event and side decisions to 26July.
    let reports = session.reports_since(0);
    let m26_report = reports
        .iter()
        .find(|r| r.faction == M26 && r.action == Action::EventShaded)
        .expect("26July shaded Event report");
    assert_eq!(m26_report.role, "1st Eligible");
    assert!(m26_report.complete);
    assert_eq!(reopen(&path).game().observe(), settled);
    // The Event keeps 26July Ineligible through card 18; the three Passers stay
    // Eligible: Directorio opens Pact of Caracas, Government 2nd (#545).
    let opening = super::card_17_advance::advance_to_pact(
        &mut session,
        &path,
        &[Directorio, Government, Syndicate],
    );
    assert_eq!(
        opening
            .eligibility
            .event_restriction
            .map(|r| (r.faction, r.through_card)),
        Some((M26, 18))
    );
}

/// AC 3, 4, 5: Play `26July Pass -> Directorio Pass -> Government shaded -> Syndicate Pass`.
/// From the untouched piece position, two Guerrillas in Santiago de Cuba and one in Oriente
/// turn Active in place. Syndicate receives the 2nd Eligible menu (no second Event) and
/// Passes. Settlement shows Directorio and Syndicate Eligible for Pact, Government
/// Ineligible for executing the Event, and 26July Ineligible through Pact because of shaded
/// despite its Pass.
#[test]
fn government_shaded_after_two_passes_overrides_26july_pass_and_hands_to_syndicate() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("gov-shaded.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();

    let untouched_map_pieces = session.game().observe().map_piece_count;
    act(&mut session, "pass");
    act(&mut session, "directorio:pass");

    let gov_turn = session.game().observe();
    assert_eq!(gov_turn.owner, Government);
    assert!(
        gov_turn
            .choices
            .iter()
            .any(|c| c.action() == "event:shaded" && c.supported)
    );
    assert!(
        gov_turn
            .choices
            .iter()
            .any(|c| c.action() == "event:unshaded" && c.supported)
    );

    act(&mut session, "event:shaded");
    let open = session.game().observe();
    assert_eq!(open.owner, Government);
    assert_eq!(open.executing, Some(Government));
    assert_eq!(open.event_executor, Some(Government));
    assert_eq!(
        open.cards.current.status,
        EventStatus::InProgress {
            faction: Government,
            text: EventText::Shaded,
        }
    );

    // Check Government removal menu offers Government's own cubes/Bases, then leave without mutating.
    act(&mut session, "remove");
    let gov_removal = session.game().observe();
    assert!(
        gov_removal
            .choices
            .iter()
            .any(|c| c.action().starts_with("remove:") && c.label.contains("Troop")),
        "Government removal offers Troops"
    );
    act(&mut session, "done-removal");

    // Commit resolve-shaded from the untouched piece position.
    act(&mut session, "resolve-shaded");
    let after_gov = session.game().observe();
    assert_eq!(after_gov.event_executor, Some(Government));
    assert_eq!(after_gov.map_piece_count, untouched_map_pieces);
    assert_eq!(
        piece_count(
            &after_gov,
            "santiago",
            M26,
            Kind::Guerrilla,
            State::Underground
        ),
        0
    );
    assert_eq!(
        piece_count(&after_gov, "santiago", M26, Kind::Guerrilla, State::Active),
        2
    );
    assert_eq!(
        piece_count(
            &after_gov,
            "oriente",
            M26,
            Kind::Guerrilla,
            State::Underground
        ),
        0
    );
    assert_eq!(
        piece_count(&after_gov, "oriente", M26, Kind::Guerrilla, State::Active),
        1
    );
    assert_eq!(after_gov.owner, Syndicate);
    assert_eq!(after_gov.eligibility.first, Government);
    assert_eq!(after_gov.eligibility.second, Some(Syndicate));
    assert_eq!(
        after_gov.eligibility.government_box,
        Some(cuba_libre_unfolded::SequenceBox::Event)
    );
    assert_eq!(after_gov.eligibility.m26_next_card, Some(false));
    let syn_pass = after_gov
        .choices
        .iter()
        .find(|c| c.action() == "syndicate:pass")
        .expect("syndicate:pass offered after Government shaded Event");
    assert!(
        !syn_pass.explanation.contains("without an Event"),
        "post-Event Pass explanation must not claim card 17 ends without an Event: {}",
        syn_pass.explanation
    );
    assert!(
        syn_pass.explanation.contains(
            "Card 17 ends and Eligibility is adjusted for Pact of Caracas (R 1.8, 2.3.3, 2.3.7)."
        ),
        "{}",
        syn_pass.explanation
    );
    assert_eq!(
        after_gov.eligibility.event_restriction,
        Some(EligibilityRestriction {
            faction: M26,
            through_card: 18,
        })
    );
    assert_eq!(
        after_gov.cards.current.status,
        EventStatus::Resolved {
            faction: Government,
            text: EventText::Shaded,
        }
    );

    // Syndicate receives 2nd Eligible menu: Pass + Operations/SAs, NO second Event, NO LimOp.
    let syn_choices: Vec<_> = after_gov
        .choices
        .iter()
        .map(|c| (c.action(), c.owner, c.supported))
        .collect();
    assert_eq!(
        syn_choices,
        [
            ("syndicate:pass", Syndicate, true),
            ("syndicate:rally", Syndicate, false),
            ("syndicate:march", Syndicate, false),
            ("syndicate:terror", Syndicate, false),
            // Playable on card 17 since #525.
            ("syndicate:construct", Syndicate, true),
            ("syndicate:construct-profit", Syndicate, true),
            ("syndicate:muscle", Syndicate, false),
            ("syndicate:bribe", Syndicate, false),
        ]
    );
    let syn_rev = after_gov.revision;
    for illegal in [
        "event:shaded",
        "event:unshaded",
        "syndicate:limited-operation",
    ] {
        assert_refused_without_mutation(
            &mut session,
            &path,
            Syndicate,
            syn_rev,
            &format!("{syn_rev}:{illegal}"),
        );
    }

    // Syndicate Passes -> card 17 settles once!
    act(&mut session, "syndicate:pass");
    let settled = session.game().observe();
    assert!(settled.eligibility.next_card.is_some());
    assert_eq!(settled.resources, [6, 1, 6, 16]);
    assert_eq!(settled.eligibility.eligible, [false, false, true, true]);
    assert_eq!(
        settled.eligibility.next_card,
        Some([
            CardEndEligibility {
                faction: Government,
                eligible: false,
                reason: EligibilityReason::ExecutedEvent,
            },
            CardEndEligibility {
                faction: M26,
                eligible: false,
                reason: EligibilityReason::EventMakesIneligible,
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

    // Reopen settled save: identical state, no duplicate flips or eligibility mutation.
    let settled_bytes = std::fs::read(&path).unwrap();
    let reopened = reopen(&path);
    assert_eq!(reopened.game().observe(), settled);
    assert_eq!(std::fs::read(&path).unwrap(), settled_bytes);

    // Reports attribute Government's shaded Event and Syndicate's 2nd Eligible Pass accurately.
    let reports = session.reports_since(0);
    let gov_report = reports
        .iter()
        .find(|r| r.faction == Government && r.action == Action::EventShaded)
        .expect("Government shaded Event report");
    assert_eq!(gov_report.role, "1st Eligible");
    assert_eq!(
        gov_report.headline,
        "Government executes the Event, shaded text"
    );
    let syn_report = reports
        .iter()
        .find(|r| r.faction == Syndicate && r.action == Action::Pass)
        .expect("Syndicate Pass report");
    assert_eq!(syn_report.role, "2nd Eligible");
    // 26July Passed earlier, but the shaded text keeps it Ineligible through card 18:
    // Directorio opens Pact of Caracas, Syndicate 2nd (#545).
    let opening =
        super::card_17_advance::advance_to_pact(&mut session, &path, &[Directorio, Syndicate]);
    assert_eq!(
        opening
            .eligibility
            .event_restriction
            .map(|r| (r.faction, r.through_card)),
        Some((M26, 18))
    );
}

/// AC 1, 2, 4, 5: After three Passes, Syndicate is 1st Eligible and the last faction left.
/// Syndicate exercises Casino management (closing an open Casino in place and returning a
/// closed Casino to Available) during its shaded Event, reopens pending, and resolves shaded
/// settling card 17 once immediately.
#[test]
fn syndicate_shaded_after_three_passes_exercises_casino_management_and_settles_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("syn-shaded.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();

    act(&mut session, "pass");
    act(&mut session, "directorio:pass");
    act(&mut session, "government:pass");

    let syn_turn = session.game().observe();
    assert_eq!(syn_turn.owner, Syndicate);
    assert_eq!(syn_turn.resources, [9, 1, 6, 15]);
    assert!(
        syn_turn
            .choices
            .iter()
            .any(|c| c.action() == "event:shaded" && c.supported)
    );

    act(&mut session, "event:shaded");
    let open = session.game().observe();
    assert_eq!(open.owner, Syndicate);
    assert_eq!(open.executing, Some(Syndicate));
    assert_eq!(open.event_executor, Some(Syndicate));
    let manage = open
        .choices
        .iter()
        .find(|c| c.action() == "remove")
        .expect("Syndicate piece management choice");
    assert_eq!(manage.label, "Manage own pieces");

    // Open Syndicate piece management: verify close-casino and return options with accurate labels.
    act(&mut session, "remove");
    let managing = session.game().observe();
    let close_havana = managing
        .choices
        .iter()
        .find(|c| c.action() == "close-casino:havana:open-casino:1")
        .expect("close-casino offered for Havana open Casino");
    assert!(close_havana.supported);
    assert_eq!(close_havana.label, "Close 1 Casino in place");
    assert!(
        close_havana
            .preview
            .as_ref()
            .and_then(|p| p.management.as_ref())
            .is_some(),
        "close-casino carries management preview for the Casino popover"
    );
    let return_havana = managing
        .choices
        .iter()
        .find(|c| c.action() == "remove:havana:open-casino:1")
        .expect("return offered for Havana open Casino");
    assert!(return_havana.supported);
    assert_eq!(return_havana.label, "Return 1 Casino to Available");
    assert!(
        managing
            .choices
            .iter()
            .all(|c| !c.label.contains("Underground Guerrilla")
                || c.action().contains(":underground:")),
        "Casinos must never be mislabeled as Underground Guerrillas"
    );

    // Close Havana's open Casino in place (Available Casinos unchanged: 7 -> 7; score 3 -> 2).
    let avail_before = available_count(&managing, Syndicate, Kind::Casino);
    assert_eq!(avail_before, 7);
    act(&mut session, "close-casino:havana:open-casino:1");
    let after_close = session.game().observe();
    assert_eq!(
        piece_count(&after_close, "havana", Syndicate, Kind::Casino, State::Open),
        0
    );
    assert_eq!(
        piece_count(
            &after_close,
            "havana",
            Syndicate,
            Kind::Casino,
            State::Closed
        ),
        1
    );
    assert_eq!(
        available_count(&after_close, Syndicate, Kind::Casino),
        avail_before
    );
    assert_eq!(after_close.standings[Syndicate.index()].score, 2);

    // Return that closed Casino to Available (Available Casinos 7 -> 8).
    act(&mut session, "remove:havana:closed-casino:1");
    let after_return = session.game().observe();
    assert_eq!(
        piece_count(
            &after_return,
            "havana",
            Syndicate,
            Kind::Casino,
            State::Closed
        ),
        0
    );
    assert_eq!(
        available_count(&after_return, Syndicate, Kind::Casino),
        avail_before + 1
    );
    act(&mut session, "done-removal");

    // Reopen pending Syndicate shaded Event before resolving.
    let pending = session.game().observe();
    assert_eq!(reopen(&path).game().observe(), pending);

    // Resolve shaded: Syndicate is the last Eligible faction, so card 17 settles ONCE immediately!
    act(&mut session, "resolve-shaded");
    let settled = session.game().observe();
    assert!(settled.eligibility.next_card.is_some());
    assert_eq!(
        piece_count(&settled, "santiago", M26, Kind::Guerrilla, State::Active),
        2
    );
    assert_eq!(
        piece_count(&settled, "oriente", M26, Kind::Guerrilla, State::Active),
        1
    );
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
                eligible: false,
                reason: EligibilityReason::EventMakesIneligible,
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

    // Factual report attributes both the Event and Casino management to Syndicate.
    let reports = session.reports_since(0);
    let syn_report = reports
        .iter()
        .find(|r| r.faction == Syndicate && r.action == Action::EventShaded)
        .expect("Syndicate shaded Event report");
    assert_eq!(syn_report.role, "1st Eligible");
    assert_eq!(
        syn_report.headline,
        "Syndicate executes the Event, shaded text"
    );
    assert!(
        syn_report
            .articles
            .iter()
            .any(|a| a.title.contains("Casino") || a.lines.iter().any(|l| l.contains("Casino"))),
        "Syndicate report should record Casino management: {:?}",
        syn_report.articles
    );
    assert_eq!(reopen(&path).game().observe(), settled);
    // The flipped Guerrillas and managed Casinos carry through the advance; Directorio
    // opens Pact of Caracas, Government 2nd (#545).
    super::card_17_advance::advance_to_pact(&mut session, &path, &[Government, Directorio]);
}

/// AC 1, 3, 4: Replacement 2nd Eligible (Government & Syndicate after Terror with Kidnap),
/// Directorio 1st Eligible shaded boundary (no premature advance!), Directorio 2nd Eligible
/// shaded (preserved advance into Pact!), and refusal of shaded after Operation Only.
#[test]
fn replacement_second_eligible_directorios_preserved_advance_and_operation_only_refusal() {
    let dir = tempfile::tempdir().unwrap();

    // Branch A: Terror with Kidnap -> Directorio Pass -> Government Pass -> Syndicate shaded!
    let path_a = dir.path().join("kidnap-syn-shaded.json");
    let mut s_a = Session::create_seeded(&path_a, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "government:pass",
    ] {
        act(&mut s_a, action);
    }
    let before_syn = s_a.game().observe();
    assert_eq!(before_syn.owner, Syndicate);
    let syn_menu: Vec<_> = before_syn
        .choices
        .iter()
        .map(|c| (c.action(), c.supported))
        .collect();
    assert_eq!(
        syn_menu,
        [
            ("syndicate:pass", true),
            ("event:unshaded", true),
            ("event:shaded", true),
            ("syndicate:rally", false),
            ("syndicate:march", false),
            ("syndicate:terror", false),
            // Limited Construct, playable on card 17 since #525.
            ("syndicate:limited-operation", true),
        ]
    );
    act(&mut s_a, "event:shaded");
    act(&mut s_a, "resolve-shaded");
    let settled_a = s_a.game().observe();
    assert!(settled_a.eligibility.next_card.is_some());
    assert_eq!(
        settled_a
            .eligibility
            .card_actions
            .iter()
            .map(|a| (a.faction, a.kind))
            .collect::<Vec<_>>(),
        [
            (
                M26,
                CardActionKind::OperationWithSpecialActivity {
                    operation: Operation::Terror,
                    special_activity: Some(SpecialActivity::Kidnap),
                }
            ),
            (Directorio, CardActionKind::Pass { from: 5, to: 6 }),
            (Government, CardActionKind::Pass { from: 3, to: 6 }),
            (Syndicate, CardActionKind::Event(Some(EventText::Shaded))),
        ]
    );
    // 1 remaining Underground Guerrilla in Santiago + 1 in Oriente flipped Active.
    assert_eq!(
        settled_a.event,
        Some(EventProgress::Complete(EventOutcome::Shaded {
            flips: vec![
                cuba_libre_unfolded::Flip {
                    space: "santiago".into(),
                    faction: M26,
                    kind: Kind::Guerrilla,
                    from: State::Underground,
                    to: State::Active,
                    count: 1,
                },
                cuba_libre_unfolded::Flip {
                    space: "oriente".into(),
                    faction: M26,
                    kind: Kind::Guerrilla,
                    from: State::Underground,
                    to: State::Active,
                    count: 1,
                },
            ],
        }))
    );
    assert_eq!(settled_a.eligibility.eligible, [true, false, true, false]);
    assert_eq!(reopen(&path_a).game().observe(), settled_a);
    // Terror with Kidnap, but Syndicate's Event: Directorio opens Pact of Caracas,
    // Government 2nd, where this build stops (#545).
    super::card_17_advance::advance_to_pact(&mut s_a, &path_a, &[Government, Directorio]);

    // Branch B: Terror with Kidnap -> Directorio Pass -> Government shaded!
    let path_b = dir.path().join("kidnap-gov-shaded.json");
    let mut s_b = Session::create_seeded(&path_b, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
        "event:shaded",
        "resolve-shaded",
    ] {
        act(&mut s_b, action);
    }
    let settled_b = s_b.game().observe();
    assert!(settled_b.eligibility.next_card.is_some());
    assert_eq!(settled_b.event_executor, Some(Government));
    assert_eq!(
        settled_b.eligibility.next_card,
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
    // Terror with Kidnap, but Government's Event: Directorio opens Pact of Caracas,
    // Syndicate 2nd, where this build stops (#545).
    super::card_17_advance::advance_to_pact(&mut s_b, &path_b, &[Directorio, Syndicate]);

    // Branch C: 26July Pass -> Directorio 1st Eligible shaded -> Gov Pass -> Syndicate Pass.
    // Even though [Gov, Syndicate] are Eligible for Pact, 26July did NOT take Terror+Kidnap,
    // so the advance reaches a new Pact opening and stops at Government's decision (#545).
    let path_c = dir.path().join("dr-first-shaded.json");
    let mut s_c = Session::create_seeded(&path_c, 5).unwrap();
    for action in [
        "pass",
        "event:shaded",
        "resolve-shaded",
        "government:pass",
        "syndicate:pass",
    ] {
        act(&mut s_c, action);
    }
    let settled_c = s_c.game().observe();
    assert!(settled_c.eligibility.next_card.is_some());
    assert_eq!(settled_c.eligibility.eligible, [true, false, false, true]);
    super::card_17_advance::advance_to_pact(&mut s_c, &path_c, &[Government, Syndicate]);

    // Branch D: Directorio's supported 2nd Eligible shaded Event after Terror with Kidnap
    // preserves its supported advance into Pact of Caracas.
    let path_d = dir.path().join("dr-second-shaded-advance.json");
    let mut s_d = Session::create_seeded(&path_d, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "event:shaded",
        "resolve-shaded",
    ] {
        act(&mut s_d, action);
    }
    let settled_d = s_d.game().observe();
    assert_eq!(Stands::of(s_d.game()), Stands::Card);
    assert_eq!(settled_d.choices[0].action(), "advance-card");
    act(&mut s_d, "advance-card");
    let pact = s_d.game().observe();
    assert_eq!(pact.current_card, 18);
    assert_eq!(pact.owner, Government);
    assert_eq!(
        pact.eligibility.event_restriction,
        Some(EligibilityRestriction {
            faction: M26,
            through_card: 18,
        })
    );

    // Branch E: Operation Only excludes shaded Event for Directorio, Government, and Syndicate.
    let path_e = dir.path().join("op-only-refuses-shaded.json");
    let mut s_e = Session::create_seeded(&path_e, 5).unwrap();
    act(&mut s_e, "terror");
    // End Terror follows a resolved space (#563): Syndicate funds Oriente's.
    for action in [
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente",
        "end-terror",
    ] {
        act(&mut s_e, action);
    }
    for (faction, pass_action) in [
        (Directorio, "directorio:pass"),
        (Government, "government:pass"),
        (Syndicate, "syndicate:pass"),
    ] {
        let view = s_e.game().observe();
        assert_eq!(view.owner, faction);
        assert!(
            view.choices
                .iter()
                .all(|c| c.action() != "event:shaded" && c.action() != "event:unshaded")
        );
        let rev = view.revision;
        assert_refused_without_mutation(
            &mut s_e,
            &path_e,
            faction,
            rev,
            &format!("{rev}:event:shaded"),
        );
        act(&mut s_e, pass_action);
    }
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

/// AC 2 & AC 5 (Host/Editions seam): Government plays shaded after two Passes with a
/// Resource request to human-played Syndicate; the right seat wakes at every step,
/// wrong-seat and stale submissions are refused without mutation, and factual Editions
/// attribute the Event and transfer to the right factions.
#[test]
fn faction_seat_host_wakes_shaded_executor_giver_and_second_eligible_with_editions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("host-shaded.json");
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

    let gov_wait = d.send(json!({"op":"wait","player":players[&Government]}));
    assert!(!d.answers.contains_key(&gov_wait));

    // 26July Pass, Directorio Pass -> Government wakes!
    let r = d.send(json!({"op":"choose","player":players[&M26],"revision":0,"id":"0:pass"}));
    assert_eq!(d.answers.remove(&r).unwrap()["status"], "applied");
    d.note_decision(M26);

    let r = d.send(
        json!({"op":"choose","player":players[&Directorio],"revision":1,"id":"1:directorio:pass"}),
    );
    assert_eq!(d.answers.remove(&r).unwrap()["status"], "applied");
    d.note_decision(Directorio);

    let gov_woke = d.answers.remove(&gov_wait).expect("Government woke");
    assert_eq!(gov_woke["status"], "decision");
    assert_eq!(gov_woke["view"]["decision"]["faction"], "Government");
    assert!(
        gov_woke["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "2:event:shaded" && c["supported"] == true)
    );

    // Clear the two Pass editions so we inspect Government's Event editions cleanly.
    while d.editions.due() {
        d.editions.open_next();
        d.editions.put_away();
    }

    // Wrong seat (Directorio) refused on Government's event:shaded.
    let wrong = d.send(
        json!({"op":"choose","player":players[&Directorio],"revision":2,"id":"2:event:shaded"}),
    );
    assert_eq!(d.answers.remove(&wrong).unwrap()["status"], "refused");

    // Government chooses shaded Event, opens transfer, asks human Syndicate for 2 Resources.
    for (rev, id) in [(2, "2:event:shaded"), (3, "3:transfer"), (4, "4:ask:3:2")] {
        let req =
            d.send(json!({"op":"choose","player":players[&Government],"revision":rev,"id":id}));
        assert_eq!(d.answers.remove(&req).unwrap()["status"], "applied");
        d.note_decision(Government);
    }

    // Interim Edition notifies human Syndicate of Government's request; Government cannot authorize.
    assert!(
        d.editions.due(),
        "human Syndicate receives transfer request Edition"
    );
    d.editions.open_next();
    let (_, req_edition) = d.editions.open().unwrap();
    assert_eq!(req_edition.report.faction, Government);
    assert_eq!(req_edition.report.action, Action::EventShaded);
    assert!(
        req_edition
            .report
            .summary
            .as_deref()
            .is_some_and(|s| s.contains("Government asks Syndicate for 2 Resources")),
        "unexpected interim summary: {:?}",
        req_edition.report.summary
    );
    d.editions.put_away();

    let gov_auth_refused = d.send(
        json!({"op":"choose","player":players[&Government],"revision":5,"id":"5:authorize:2"}),
    );
    assert_eq!(
        d.answers.remove(&gov_auth_refused).unwrap()["status"],
        "refused"
    );

    // Government waits while human Syndicate authorizes 2 Resources -> Government wakes!
    let gov_wait_2 = d.send(json!({"op":"wait","player":players[&Government]}));
    assert!(!d.answers.contains_key(&gov_wait_2));
    d.room
        .session
        .submit(Syndicate, 5, "5:authorize:2")
        .unwrap();
    d.note_decision(Syndicate);
    for (id, answer) in d.host.poll(&mut d.room, |_| false, d.now) {
        d.answers.insert(id, answer);
    }
    let gov_woke_2 = d
        .answers
        .remove(&gov_wait_2)
        .expect("Government woke after Syndicate authorized transfer");
    assert_eq!(gov_woke_2["status"], "decision");
    assert_eq!(gov_woke_2["view"]["decision"]["faction"], "Government");
    assert_eq!(
        d.host.state(Government, d.room.session.game(), d.now),
        SeatState::Thinking
    );

    // Government resolves shaded Event -> final Edition attributes Event to Government!
    let r = d.send(
        json!({"op":"choose","player":players[&Government],"revision":6,"id":"6:resolve-shaded"}),
    );
    let applied = d.answers.remove(&r).unwrap();
    assert_eq!(applied["status"], "applied");
    assert_eq!(applied["view"]["state"]["event_executor"], "Government");
    d.note_decision(Government);

    assert!(
        d.editions.due(),
        "human Syndicate receives completed Government Event Edition"
    );
    d.editions.open_next();
    let (_, event_edition) = d.editions.open().unwrap();
    assert_eq!(event_edition.report.faction, Government);
    assert_eq!(event_edition.report.action, Action::EventShaded);
    assert!(event_edition.report.complete);
    assert!(
        event_edition
            .report
            .articles
            .iter()
            .any(|a| a.title.contains("Alberto Bayo")
                || a.lines.iter().any(|l| l.contains("Santiago de Cuba"))),
        "Event Edition should report shaded flips: {:?}",
        event_edition.report.articles
    );
    d.editions.put_away();

    // Stale revision refused for Government after resolving.
    let stale = d.send(
        json!({"op":"choose","player":players[&Government],"revision":6,"id":"6:resolve-shaded"}),
    );
    assert_eq!(d.answers.remove(&stale).unwrap()["status"], "refused");

    // Human Syndicate sees 2nd Eligible Pass and settles card 17.
    d.room
        .session
        .submit(Syndicate, 7, "7:syndicate:pass")
        .unwrap();
    assert!(
        d.room
            .session
            .game()
            .observe()
            .eligibility
            .next_card
            .is_some()
    );
    assert_eq!(
        reopen(&d.room.path).game().observe(),
        d.room.session.game().observe()
    );
}
