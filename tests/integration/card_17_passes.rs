//! #501: Passes on *Alberto Bayo* (card 17) from the prepared opening through
//! settlement (R 2.3.2–2.3.7, R 1.8).
//!
//! Independent expectations from the March 2019 Living Rules and playbook p. 33:
//! - Card 17 printed order: 26July, Directorio, Government, Syndicate.
//! - Opening Resources (Government, 26July, Directorio, Syndicate): 6, 0, 5, 15.
//! - R 2.3.3: Passing credits +3 Resources for Government and +1 for others,
//!   capped at 49 (R 1.8), leaves the passer Eligible, and hands the same role
//!   (1st or 2nd Eligible) to the next Eligible faction in card order.
//! - R 2.3.4: 1st Eligible may Pass, execute an Operation (with or without a
//!   Special Activity), or execute the Event. After Operation Only, 2nd Eligible
//!   may Pass or take a Limited Operation (no Event). After Operation + Special
//!   Activity, 2nd Eligible may Pass, take a Limited Operation, or take the Event.
//! - R 2.3.7: After all Eligible factions Pass (or after both acting factions
//!   finish), adjust Eligibility once for Pact of Caracas (card 18).
use cuba_libre_unfolded::{
    CardEndEligibility, EligibilityReason, EventStatus, Faction, Game, Role, SequenceBox,
    faction_seats::{Host, SeatState, Table},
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

const CARD_17_ORDER: [Faction; 4] = [M26, Directorio, Government, Syndicate];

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

/// AC 1 & AC 2: From the ordinary opening, 26July, Directorio, Government and
/// Syndicate Pass in order, transferring 1st Eligible each time, crediting Pass
/// income immediately once, and settling card 17 once after all four Pass with
/// all four Eligible for Pact of Caracas and Resources [9, 1, 6, 16].
#[test]
fn opening_passes_transfer_first_eligible_and_settle_after_all_four_pass() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("all-four-pass.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();

    let opening = session.game().observe();
    assert_eq!(opening.current_card, 17);
    assert_eq!(opening.preview_card, 18);
    assert_eq!(opening.resources, [6, 0, 5, 15]);
    assert_eq!(opening.owner, M26);
    assert_eq!(opening.eligibility.order, CARD_17_ORDER);
    assert_eq!(opening.eligibility.first, M26);
    assert_eq!(opening.eligibility.second, Some(Directorio));

    // 1. 26July Passes: 0 -> 1, Directorio becomes 1st Eligible.
    act(&mut session, "pass");
    let after_m26 = session.game().observe();
    assert_eq!(after_m26.revision, 1);
    assert_eq!(after_m26.resources, [6, 1, 5, 15]);
    assert_eq!(after_m26.owner, Directorio);
    assert_eq!(after_m26.eligibility.first, Directorio);
    assert_eq!(after_m26.eligibility.second, Some(Government));
    assert_eq!(after_m26.eligibility.m26_box, Some(SequenceBox::Pass));
    assert_eq!(after_m26.eligibility.next_card, None);
    assert_eq!(after_m26.passed, [false, true, false, false]);
    assert_eq!(
        after_m26.cards.current.status,
        EventStatus::Open {
            faction: Directorio,
            role: Role::First,
        }
    );
    let dr_choices: Vec<_> = after_m26
        .choices
        .iter()
        .map(|c| (c.action(), c.owner, c.supported))
        .collect();
    assert_eq!(
        dr_choices,
        [
            ("directorio:pass", Directorio, true),
            ("event:unshaded", Directorio, true),
            ("event:shaded", Directorio, true),
            ("directorio:rally", Directorio, true),
            ("directorio:march", Directorio, true),
            ("directorio:attack", Directorio, true),
            ("directorio:terror", Directorio, true),
            ("directorio:subvert", Directorio, false),
            ("directorio:ambush", Directorio, false),
            ("directorio:assassinate", Directorio, false),
        ]
    );
    fn explanation<'a>(choices: &'a [cuba_libre_unfolded::Choice], action: &str) -> &'a str {
        choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("missing `{action}`"))
            .explanation
            .as_str()
    }
    let dr_rally = explanation(&after_m26.choices, "directorio:rally");
    assert!(
        dr_rally.contains("R 3.3.1") && dr_rally.contains("Neutral or Passive"),
        "Directorio Rally must cite R 3.3.1 Neutral or Passive spaces: {dr_rally}"
    );
    assert!(
        !dr_rally.contains("Neutral or Opposition"),
        "Directorio Rally must not state 26July's Neutral or Opposition restriction: {dr_rally}"
    );
    let dr_subvert = explanation(&after_m26.choices, "directorio:subvert");
    assert!(
        dr_subvert.contains("4.4.1")
            && dr_subvert.contains("Directorio-Controlled Province")
            && dr_subvert.contains("Population")
            && dr_subvert.contains("Neutral"),
        "Directorio Subvert must match R 4.4.1 (DR-Controlled Province, Population to Resources, set Neutral): {dr_subvert}"
    );
    assert!(
        !dr_subvert.contains("Police"),
        "Directorio Subvert must not describe Police removal: {dr_subvert}"
    );
    let dr_assassinate = explanation(&after_m26.choices, "directorio:assassinate");
    assert!(
        dr_assassinate.contains("4.4.3")
            && dr_assassinate.contains("Directorio Guerrillas outnumber Police")
            && dr_assassinate.contains("Cash"),
        "Directorio Assassinate must match R 4.4.3 (Terror space where DR Guerrillas outnumber Police and commandeer Cash): {dr_assassinate}"
    );
    // Reopen after 26July's Pass: identical state, no duplicate income.
    let reopened = reopen(&path);
    assert_eq!(reopened.game().observe(), after_m26);
    // Refusals: wrong seat, stale revision, repeated Pass.
    assert_refused_without_mutation(&mut session, &path, M26, 1, "1:directorio:pass");
    assert_refused_without_mutation(&mut session, &path, Directorio, 0, "0:directorio:pass");
    assert_refused_without_mutation(&mut session, &path, M26, 1, "1:pass");

    // 2. Directorio Passes: 5 -> 6, Government becomes 1st Eligible.
    act(&mut session, "directorio:pass");
    let after_dr = session.game().observe();
    assert_eq!(after_dr.revision, 2);
    assert_eq!(after_dr.resources, [6, 1, 6, 15]);
    assert_eq!(after_dr.owner, Government);
    assert_eq!(after_dr.eligibility.first, Government);
    assert_eq!(after_dr.eligibility.second, Some(Syndicate));
    assert_eq!(after_dr.eligibility.directorio_box, Some(SequenceBox::Pass));
    assert_eq!(after_dr.eligibility.next_card, None);
    assert_eq!(after_dr.passed, [false, true, true, false]);
    assert_eq!(
        after_dr.cards.current.status,
        EventStatus::Open {
            faction: Government,
            role: Role::First,
        }
    );
    let gov_choices: Vec<_> = after_dr
        .choices
        .iter()
        .map(|c| (c.action(), c.owner, c.supported))
        .collect();
    assert_eq!(
        gov_choices,
        [
            ("government:pass", Government, true),
            ("event:unshaded", Government, true),
            ("event:shaded", Government, true),
            // #550, #551, #552: Train, Garrison, and Sweep as 1st Eligible, Operation Only.
            ("government:train", Government, true),
            ("government:garrison", Government, true),
            ("government:sweep", Government, true),
            // #524: Assault as 1st Eligible, Operation Only.
            ("government:assault", Government, true),
            ("government:transport", Government, false),
            ("government:air-strike", Government, false),
            ("government:reprisal", Government, false),
        ]
    );
    assert_eq!(reopen(&path).game().observe(), after_dr);
    assert_refused_without_mutation(&mut session, &path, Directorio, 2, "2:directorio:pass");
    assert_refused_without_mutation(&mut session, &path, Directorio, 2, "2:government:pass");

    // 3. Government Passes: 6 -> 9 (+3), Syndicate becomes 1st Eligible (last Eligible).
    act(&mut session, "government:pass");
    let after_gov = session.game().observe();
    assert_eq!(after_gov.revision, 3);
    assert_eq!(after_gov.resources, [9, 1, 6, 15]);
    assert_eq!(after_gov.owner, Syndicate);
    assert_eq!(after_gov.eligibility.first, Syndicate);
    assert_eq!(after_gov.eligibility.second, None);
    assert_eq!(
        after_gov.eligibility.government_box,
        Some(SequenceBox::Pass)
    );
    assert_eq!(after_gov.eligibility.next_card, None);
    assert_eq!(after_gov.passed, [true, true, true, false]);
    assert_eq!(
        after_gov.cards.current.status,
        EventStatus::Open {
            faction: Syndicate,
            role: Role::First,
        }
    );
    let syn_choices: Vec<_> = after_gov
        .choices
        .iter()
        .map(|c| (c.action(), c.owner, c.supported))
        .collect();
    assert_eq!(
        syn_choices,
        [
            ("syndicate:pass", Syndicate, true),
            ("event:unshaded", Syndicate, true),
            ("event:shaded", Syndicate, true),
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
    assert_eq!(reopen(&path).game().observe(), after_gov);

    // 4. Syndicate Passes: 15 -> 16, card 17 settles once without an Event.
    act(&mut session, "syndicate:pass");
    let settled = session.game().observe();
    assert_eq!(settled.revision, 4);
    assert_eq!(settled.current_card, 17);
    assert_eq!(settled.preview_card, 18);
    assert_eq!(settled.resources, [9, 1, 6, 16]);
    assert_eq!(settled.event, None);
    assert_eq!(settled.cards.current.status, EventStatus::Unexecuted);
    assert_eq!(settled.cards.preview.order, CARD_17_ORDER);
    assert_eq!(settled.eligible, [true; 4]);
    assert_eq!(settled.eligibility.eligible, [true; 4]);
    assert_eq!(settled.passed, [true; 4]);
    assert_eq!(settled.next, None);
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
    // Refusals at settlement: repeated and stale Passes leave state intact.
    assert_refused_without_mutation(&mut session, &path, Syndicate, 4, "4:syndicate:pass");
    assert_refused_without_mutation(&mut session, &path, Syndicate, 3, "3:syndicate:pass");

    // Reopen at settlement: exact replay preserves resources, 4 reasons, and history.
    let reopened = reopen(&path);
    assert_eq!(reopened.game().observe(), settled);

    // All four Passed and stay Eligible: 26July is 1st Eligible on Pact of Caracas and
    // Directorio 2nd, where this build stops (#545).
    let opening = super::card_17_advance::advance_to_pact(
        &mut session,
        &path,
        &[M26, Directorio, Government, Syndicate],
    );
    assert_eq!(opening.resources, [9, 1, 6, 16]);
    assert_eq!(
        (opening.eligibility.first, opening.eligibility.second),
        (M26, Some(Directorio))
    );

    // Reports credit all four passers in order, each as 1st Eligible.
    let reports = reopened.reports();
    assert_eq!(reports.len(), 4);
    let summary: Vec<_> = reports
        .iter()
        .map(|r| (r.faction, r.action, r.role, r.recorded, r.complete))
        .collect();
    assert_eq!(
        summary,
        [
            (M26, Action::Pass, "1st Eligible", Some("Pass"), true),
            (Directorio, Action::Pass, "1st Eligible", Some("Pass"), true),
            (Government, Action::Pass, "1st Eligible", Some("Pass"), true),
            (Syndicate, Action::Pass, "1st Eligible", Some("Pass"), true),
        ]
    );
}

/// AC 3: On the Terror with Kidnap route, Directorio and Government can Pass in
/// turn, handing 2nd Eligible to Syndicate with Pass, Limited Operation, and Event
/// legal (with accurate support status). On an Operation Only control, replacement
/// 2nd Eligible can Pass or take a Limited Operation and its menu excludes Event.
#[test]
fn second_eligible_passes_on_kidnap_and_operation_only_routes() {
    // Route A: Terror with Kidnap (Operation + Special Activity).
    let dir = tempfile::tempdir().unwrap();
    let kidnap_path = dir.path().join("kidnap-passes.json");
    let mut session = Session::create_seeded(&kidnap_path, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
    ] {
        act(&mut session, action);
    }
    let at_dr = session.game().observe();
    assert_eq!(at_dr.owner, Directorio);
    assert_eq!(
        at_dr.eligibility.m26_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    // Directorio preserves existing supported Event choices AND now supports Pass.
    let dr_choices: Vec<_> = at_dr
        .choices
        .iter()
        .map(|c| (c.action(), c.supported))
        .collect();
    assert_eq!(
        dr_choices,
        [
            ("directorio:pass", true),
            ("event:unshaded", true),
            ("event:shaded", true),
            ("directorio:limited-operation", true),
            ("directorio:march", true),
            ("directorio:attack", true),
            ("directorio:terror", true),
        ]
    );

    // Directorio Passes as 2nd Eligible -> Government inherits 2nd Eligible.
    act(&mut session, "directorio:pass");
    let at_gov = session.game().observe();
    assert_eq!(at_gov.owner, Government);
    assert_eq!(at_gov.eligibility.first, M26);
    assert_eq!(at_gov.eligibility.second, Some(Government));
    assert_eq!(at_gov.resources[Directorio.index()], 6);
    assert_eq!(
        at_gov.cards.current.status,
        EventStatus::Open {
            faction: Government,
            role: Role::Second,
        }
    );
    let gov_choices: Vec<_> = at_gov
        .choices
        .iter()
        .map(|c| (c.action(), c.supported))
        .collect();
    assert_eq!(
        gov_choices,
        [
            ("government:pass", true),
            ("event:unshaded", true),
            ("event:shaded", true),
            // #524, #550, #551, #552: playable Limited Train, Garrison, Sweep, and Assault.
            ("government:train", true),
            ("government:garrison", true),
            ("government:sweep", true),
            ("government:assault", true),
        ]
    );
    assert_eq!(reopen(&kidnap_path).game().observe(), at_gov);

    // Government Passes as 2nd Eligible (+3 Resources) -> Syndicate inherits 2nd Eligible.
    let gov_before = at_gov.resources[Government.index()];
    act(&mut session, "government:pass");
    let at_syn = session.game().observe();
    assert_eq!(at_syn.owner, Syndicate);
    assert_eq!(at_syn.eligibility.first, M26);
    assert_eq!(at_syn.eligibility.second, Some(Syndicate));
    assert_eq!(at_syn.resources[Government.index()], gov_before + 3);
    assert_eq!(
        at_syn.cards.current.status,
        EventStatus::Open {
            faction: Syndicate,
            role: Role::Second,
        }
    );
    let syn_choices: Vec<_> = at_syn
        .choices
        .iter()
        .map(|c| (c.action(), c.supported))
        .collect();
    assert_eq!(
        syn_choices,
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
    assert_eq!(
        at_syn.next.as_ref().unwrap().options,
        ["Pass", "Limited Operation", "Event"]
    );
    assert_eq!(reopen(&kidnap_path).game().observe(), at_syn);

    // Syndicate Passes -> settles card 17 without an Event.
    act(&mut session, "syndicate:pass");
    let settled = session.game().observe();
    assert_eq!(settled.cards.current.status, EventStatus::Unexecuted);
    assert_eq!(settled.resources[Syndicate.index()], 16);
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
                reason: EligibilityReason::Passed,
            },
        ])
    );
    assert_eq!(reopen(&kidnap_path).game().observe(), settled);
    // 26July's Terror with Kidnap, then three Passes: Directorio opens Pact of Caracas
    // and Government is 2nd Eligible; the Kidnap stays recorded (#545).
    let opening = super::card_17_advance::advance_to_pact(
        &mut session,
        &kidnap_path,
        &[Directorio, Government, Syndicate],
    );
    assert_eq!(opening.kidnap, settled.kidnap);

    // Route B: Operation Only control (Terror without Kidnap).
    let op_only_path = dir.path().join("op-only-passes.json");
    let mut op_only = Session::create_seeded(&op_only_path, 5).unwrap();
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

    // #524: Government's Limited Operations are its playable Limited Assault after
    // the other Limited Operations, listed for inspection.
    let government_limited: &[(&str, bool)] = &[
        ("government:train", true),
        ("government:garrison", true),
        ("government:sweep", true),
        ("government:assault", true),
    ];
    for (expected_owner, pass_action, limited) in [
        // #523: Directorio's Limited Operation is its playable Limited Rally, beside
        // its other Limited Operations for inspection.
        (
            Directorio,
            "directorio:pass",
            &[
                ("directorio:limited-operation", true),
                ("directorio:march", true),
                ("directorio:attack", true),
                ("directorio:terror", true),
            ][..],
        ),
        (Government, "government:pass", government_limited),
        (
            Syndicate,
            "syndicate:pass",
            // Limited Construct, playable on card 17 since #525.
            &[
                ("syndicate:rally", false),
                ("syndicate:march", false),
                ("syndicate:terror", false),
                ("syndicate:limited-operation", true),
            ][..],
        ),
    ] {
        let view = op_only.game().observe();
        assert_eq!(view.owner, expected_owner);
        assert_eq!(view.eligibility.first, M26);
        assert_eq!(view.eligibility.second, Some(expected_owner));
        let offered: Vec<_> = view
            .choices
            .iter()
            .map(|c| (c.action(), c.supported))
            .collect();
        assert_eq!(offered[0], (pass_action, true));
        assert_eq!(offered[1..], *limited);
        // Event is strictly excluded after Operation Only (R 2.3.4).
        assert!(
            !view
                .choices
                .iter()
                .any(|c| c.action().starts_with("event:"))
        );
        let rev = view.revision;
        assert_refused_without_mutation(
            &mut op_only,
            &op_only_path,
            expected_owner,
            rev,
            &format!("{rev}:event:shaded"),
        );
        assert_refused_without_mutation(
            &mut op_only,
            &op_only_path,
            expected_owner,
            rev,
            &format!("{rev}:event:unshaded"),
        );
        act(&mut op_only, pass_action);
    }
    let op_settled = op_only.game().observe();
    assert_eq!(op_settled.cards.current.status, EventStatus::Unexecuted);
    assert_eq!(op_settled.eligible, [true, false, true, true]);
    // Syndicate funded Oriente's Terror (15 → 14) before its Pass (R 2.3.3).
    assert_eq!(op_settled.resources, [9, 0, 6, 15]);
    assert_eq!(reopen(&op_only_path).game().observe(), op_settled);
    super::card_17_advance::advance_to_pact(
        &mut op_only,
        &op_only_path,
        &[Directorio, Government, Syndicate],
    );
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

/// AC 4 (Host/Session seam): Consecutive Passes wake each next decision owner
/// with accurate options, seat brief, factual reports, and refusals for wrong-seat,
/// stale, and repeated submissions.
#[test]
fn faction_seat_host_wakes_each_passer_and_credits_reports() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("host-passes.json");
    struct Driver {
        host: Host<u32>,
        room: Room,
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
    }
    let mut d = Driver {
        host: Host::new(),
        room: Room {
            session: Session::create_seeded(&path, 5).unwrap(),
            path: path.clone(),
        },
        now: Instant::now(),
        next_id: 0,
        answers: BTreeMap::new(),
    };

    for faction in Faction::ALL {
        d.host.hand_over(faction);
    }
    let mut players = HashMap::new();
    for faction in Faction::ALL {
        let req = d.send(json!({"op":"join","faction":faction.name()}));
        let joined = d.answers.remove(&req).unwrap();
        assert_eq!(joined["status"], "joined");
        assert_eq!(joined["brief"]["faction"], json!(faction));
        players.insert(faction, joined["player"].as_str().unwrap().to_owned());
    }

    // Directorio, Government, Syndicate wait while 26July decides.
    let dr_wait = d.send(json!({"op":"wait","player":players[&Directorio]}));
    let gov_wait = d.send(json!({"op":"wait","player":players[&Government]}));
    let syn_wait = d.send(json!({"op":"wait","player":players[&Syndicate]}));
    assert!(!d.answers.contains_key(&dr_wait));

    // Wrong seat (Directorio) refused before 26July acts.
    let wrong =
        d.send(json!({"op":"choose","player":players[&Directorio],"revision":0,"id":"0:pass"}));
    assert_eq!(d.answers.remove(&wrong).unwrap()["status"], "refused");

    // 26July Passes -> Directorio wakes!
    let m26_pass = d.send(json!({"op":"choose","player":players[&M26],"revision":0,"id":"0:pass"}));
    assert_eq!(d.answers.remove(&m26_pass).unwrap()["status"], "applied");
    let dr_woke = d
        .answers
        .remove(&dr_wait)
        .expect("Directorio woke on 26July Pass");
    assert_eq!(dr_woke["status"], "decision");
    assert_eq!(dr_woke["view"]["decision"]["yours"], true);
    assert_eq!(dr_woke["view"]["decision"]["faction"], "Directorio");
    assert_eq!(dr_woke["view"]["state"]["resources"], json!([6, 1, 5, 15]));
    assert!(
        dr_woke["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "1:directorio:pass" && c["supported"] == true)
    );
    assert!(!d.answers.contains_key(&gov_wait));

    // Stale submission by 26July refused without mutation.
    let stale = d.send(json!({"op":"choose","player":players[&M26],"revision":0,"id":"0:pass"}));
    assert_eq!(d.answers.remove(&stale).unwrap()["status"], "refused");

    // Directorio Passes -> Government wakes!
    let dr_pass = d.send(
        json!({"op":"choose","player":players[&Directorio],"revision":1,"id":"1:directorio:pass"}),
    );
    assert_eq!(d.answers.remove(&dr_pass).unwrap()["status"], "applied");
    let gov_woke = d
        .answers
        .remove(&gov_wait)
        .expect("Government woke on Directorio Pass");
    assert_eq!(gov_woke["status"], "decision");
    assert_eq!(gov_woke["view"]["decision"]["yours"], true);
    assert_eq!(gov_woke["view"]["state"]["resources"], json!([6, 1, 6, 15]));
    assert!(
        gov_woke["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "2:government:pass" && c["supported"] == true)
    );
    assert!(!d.answers.contains_key(&syn_wait));

    // Government Passes -> Syndicate wakes!
    let gov_pass = d.send(
        json!({"op":"choose","player":players[&Government],"revision":2,"id":"2:government:pass"}),
    );
    assert_eq!(d.answers.remove(&gov_pass).unwrap()["status"], "applied");
    let syn_woke = d
        .answers
        .remove(&syn_wait)
        .expect("Syndicate woke on Government Pass");
    assert_eq!(syn_woke["status"], "decision");
    assert_eq!(syn_woke["view"]["decision"]["yours"], true);
    assert_eq!(syn_woke["view"]["state"]["resources"], json!([9, 1, 6, 15]));
    assert!(
        syn_woke["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "3:syndicate:pass" && c["supported"] == true)
    );

    // Syndicate Passes -> card 17 settles, all seats wait for the human to turn the card
    // (#545), no faction decides, proclamations closed, and all four Pass reports present.
    let syn_pass = d.send(
        json!({"op":"choose","player":players[&Syndicate],"revision":3,"id":"3:syndicate:pass"}),
    );
    let syn_applied = d.answers.remove(&syn_pass).unwrap();
    assert_eq!(syn_applied["status"], "applied");
    assert_eq!(syn_applied["view"]["decision"]["stands"], "card");
    assert_eq!(syn_applied["view"]["decision"]["yours"], false);
    assert!(
        syn_applied["view"]["decision"]["note"]
            .as_str()
            .unwrap()
            .contains("The human turns the card")
    );
    assert_eq!(syn_applied["view"]["proclamations"]["can_publish"], false);
    assert_eq!(
        syn_applied["view"]["state"]["resources"],
        json!([9, 1, 6, 16])
    );
    assert_eq!(syn_applied["view"]["results"].as_array().unwrap().len(), 4);

    for faction in Faction::ALL {
        assert_eq!(
            d.host.state(faction, d.room.session.game(), d.now),
            SeatState::AtTable,
            "{faction:?} at settled card 17"
        );
    }
    assert_eq!(
        reopen(&d.room.path).game().observe(),
        d.room.session.game().observe()
    );
}
