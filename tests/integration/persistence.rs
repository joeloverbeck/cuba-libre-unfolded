//! The save session without a GPU: a save holds the match's start, its decisions in
//! order and their position, and opens only by exact replay (ADR 0003). Each test
//! opens a save, submits decisions, drops the session, reopens the file and compares
//! what a player or the seat observes. Every match here starts at the app's opening
//! position; `recorded_start` holds the others.
use super::session::{Submitted, act};
use crate::routes::HAVANA_TIE_DECISIONS;
use cuba_libre_unfolded::{
    ActionChoice, CardActionKind, EventText, Faction, Game, Kind, Observation, Operation,
    SpecialActivity, Start, State, Transfer, recorded_box, save::Session,
};
use std::path::Path;
use unfolded_record_replacement::{previous_path, save};

/// Reseal an edited record, so its checksum is intact and only what was edited
/// can be refused.
pub(super) fn reseal(record: &serde_json::Value) -> Vec<u8> {
    let identity = serde_json::from_value(record["identity"].clone()).unwrap();
    save::seal(&identity, &record["payload"])
}

/// The actions `view` offers, in order.
fn ids_of(view: &Observation) -> Vec<String> {
    view.choices.iter().map(|c| c.action().to_owned()).collect()
}

pub(super) fn record(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// The decisions the save at `path` holds, in order.
fn decisions(path: &Path) -> Vec<String> {
    serde_json::from_value(record(path)["payload"]["decisions"].clone()).unwrap()
}

/// The refusal of a save another build wrote: it says so, says every file is
/// unchanged, and says a match can be started under an unused save name.
fn assert_another_build(refusal: &str) {
    for words in [
        "Another build wrote this save",
        "Every file was left unchanged",
        "Start a match under an unused save name",
    ] {
        assert!(refusal.contains(words), "{refusal}");
    }
}

#[test]
fn completed_alberto_bayo_advances_once_and_reloads_at_government_opening() {
    let dir = tempfile::tempdir().unwrap();
    for (text, resolution, shaded) in [
        ("shaded", "resolve-shaded", true),
        ("unshaded", "rally:beneficiary:directorio", false),
    ] {
        let path = dir.path().join(format!("{text}.json"));
        let mut session = Session::create_seeded(&path, 5).unwrap();
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            &format!("event:{text}"),
            resolution,
        ] {
            act(&mut session, action);
        }
        let resolved = session.observe();
        let random = session.game().random_state();
        let card_end = std::fs::read(&path).unwrap();
        drop(session);
        let mut session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), resolved);
        assert_eq!(
            (
                resolved.current_card,
                resolved.preview_card,
                resolved.draw_count
            ),
            (17, Some(18), 34)
        );
        assert!(!resolved.played_cards.contains(&17));

        act(&mut session, "advance-card");
        let opening = session.observe();
        assert_eq!(opening.revision, resolved.revision + 1);
        assert_eq!(
            (
                opening.current_card,
                opening.preview_card,
                opening.draw_count
            ),
            (18, Some(19), 33)
        );
        let mut history = resolved.played_cards.clone();
        history.push(17);
        assert_eq!(opening.played_cards, history);
        let public = serde_json::to_value(&opening).unwrap();
        assert!(public.get("draw_deck").is_none());
        assert!(opening.capabilities.is_empty());
        assert!(opening.momentum.is_empty());
        assert_eq!(opening.owner, Faction::Government);
        assert_eq!(opening.eligibility.first, Faction::Government);
        assert_eq!(opening.eligibility.second, Some(Faction::Syndicate));
        assert_eq!(opening.executing, None);
        assert_eq!(opening.eligible, [true, false, false, true]);
        assert_eq!(
            opening
                .eligibility
                .event_restriction
                .map(|r| (r.faction, r.through_card)),
            shaded.then_some((Faction::M26, 18))
        );
        assert_eq!(opening.resources, resolved.resources);
        assert_eq!(opening.spaces, resolved.spaces);
        assert_eq!(opening.available, resolved.available);
        // What 26July's Kidnap took ends with its card.
        assert!(resolved.kidnap.is_some() && opening.kidnap.is_none());
        assert_eq!(opening.standings, resolved.standings);
        assert_eq!(session.game().random_state(), random);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), card_end);

        drop(session);
        let mut resumed = Session::open(&path, None).unwrap();
        assert_eq!(resumed.observe(), opening);
        assert_eq!(resumed.game().random_state(), random);
        let bytes = std::fs::read(&path).unwrap();
        // Art is not in the identity: the advance leaves it as it was.
        let identity = |bytes: &[u8]| {
            serde_json::from_slice::<serde_json::Value>(bytes).unwrap()["identity"].clone()
        };
        assert_eq!(identity(&bytes), identity(&card_end));
        let recovered = dir.path().join(format!("{text}-recovered.json"));
        assert_eq!(
            Session::open(&recovered, Some(&path)).unwrap().observe(),
            resolved
        );
        for (owner, revision) in [
            (resolved.owner, resolved.revision),
            (opening.owner, opening.revision),
        ] {
            assert!(
                resumed
                    .submit(owner, revision, &format!("{revision}:advance-card"))
                    .is_err()
            );
        }
        assert_eq!(resumed.observe(), opening);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), card_end);

        let pass = opening
            .choices
            .iter()
            .find(|choice| choice.action() == "government:pass")
            .unwrap();
        assert!(pass.supported);
        let preview = pass.preview.as_ref().unwrap();
        assert_eq!(preview.resources.len(), 1);
        assert_eq!(preview.resources[0].faction, Faction::Government);
        let before = opening.resources[Faction::Government.index()];
        assert_eq!(preview.resources[0].from, before);
        assert_eq!(preview.resources[0].to, before + 3);
        assert_eq!(preview.next.as_ref().unwrap().faction, Faction::Syndicate);
        assert!(
            preview
                .notes
                .iter()
                .any(|note| note.contains("Syndicate becomes 1st Eligible"))
        );
        assert!(preview.notes.iter().all(|note| !note.contains("Available")));
        assert_eq!(resumed.observe(), opening);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);

        act(&mut resumed, "government:pass");
        let handoff = resumed.observe();
        assert_eq!(handoff.revision, opening.revision + 1);
        let mut balances = opening.resources;
        balances[Faction::Government.index()] += 3;
        assert_eq!(handoff.resources, balances);
        assert_eq!(handoff.owner, Faction::Syndicate);
        assert_eq!(handoff.eligibility.first, Faction::Syndicate);
        assert_eq!(handoff.eligibility.second, None);
        assert_eq!(
            handoff.eligibility.government_box,
            Some(cuba_libre_unfolded::SequenceBox::Pass)
        );
        assert_eq!(handoff.eligible, opening.eligible);
        assert_eq!(handoff.current_card, 18);
        assert_eq!(handoff.preview_card, Some(19));
        assert_eq!(handoff.draw_count, 33);
        assert_eq!(handoff.played_cards, opening.played_cards);
        assert_eq!(handoff.kidnap, opening.kidnap);
        assert_eq!(handoff.spaces, opening.spaces);
        assert_eq!(handoff.available, opening.available);
        assert_eq!(handoff.recorded_resources, preview.resources);
        assert!(handoff.passed[Faction::Government.index()]);
        assert_eq!(handoff.next, preview.next);
        assert_eq!(handoff.next.as_ref().unwrap().role, "1st Eligible");
        assert_eq!(
            handoff
                .choices
                .iter()
                .map(|choice| choice.action())
                .collect::<Vec<_>>(),
            [
                "syndicate:pass",
                "event",
                "syndicate:rally",
                "syndicate:march",
                "syndicate:terror",
                "syndicate:construct",
                "syndicate:profit",
                "syndicate:muscle",
                "syndicate:bribe",
            ]
        );
        let owners = |choice: &cuba_libre_unfolded::Choice| choice.owner == Faction::Syndicate;
        assert!(handoff.choices.iter().all(owners));
        assert_eq!(
            supported(&handoff.choices),
            ["syndicate:pass", "syndicate:rally", "syndicate:construct"]
        );
        assert!(
            handoff.choices[4]
                .explanation
                .contains("No space has an Underground Syndicate Guerrilla")
        );
        assert_eq!(resumed.game().random_state(), random);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), bytes);
        let committed = std::fs::read(&path).unwrap();
        drop(resumed);

        let mut resumed = Session::open(&path, None).unwrap();
        assert_eq!(resumed.observe(), handoff);
        for (owner, revision, choice) in [
            (opening.owner, opening.revision, pass.id.clone()),
            (
                opening.owner,
                handoff.revision,
                format!("{}:government:pass", handoff.revision),
            ),
        ] {
            assert!(resumed.submit(owner, revision, &choice).is_err());
        }
        assert_eq!(resumed.observe(), handoff);
        assert_eq!(std::fs::read(&path).unwrap(), committed);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), bytes);

        let forged_path = dir.path().join(format!("{text}-extra-credit.json"));
        let mut record: serde_json::Value = serde_json::from_slice(&committed).unwrap();
        record["payload"]["position"]["resources"][0] = (balances[0] + 1).into();
        let forged = reseal(&record);
        std::fs::write(&forged_path, &forged).unwrap();
        let error = Session::open(&forged_path, None).err().unwrap();
        assert_another_build(&format!("{error:#}"));
        assert_eq!(std::fs::read(&forged_path).unwrap(), forged);
    }
}

/// The actions that `choices` offers.
fn supported(choices: &[cuba_libre_unfolded::Choice]) -> Vec<&str> {
    let offered = choices.iter().filter(|choice| choice.supported);
    offered.map(|choice| choice.action()).collect()
}

/// What Directorio may choose as 2nd Eligible after the Event (R 2.3.4), of what this build plays.
const DIRECTORIO_ACTS: [&str; 5] = [
    "directorio:pass",
    "directorio:rally",
    "directorio:march",
    "directorio:attack",
    "directorio:terror",
];

/// #127's case under the owner's decision of 2026-12-11 (#563): Government opens Assault
/// on card 18 holding 1 Resource, short of a space's 2. Finish is refused with nothing
/// changed until a space is paid (R 2.3.4, 3.1, 4.1), Back is offered before the first
/// effect, and after Back, Pass earns +3. Funded by Syndicate's 1, a Havana space that
/// removes nothing executes Assault, and Finish hands Syndicate Pass or a Limited
/// Operation as 2nd Eligible (R 2.3.4–5).
#[test]
fn pact_of_caracas_assault_without_funds_goes_back_or_finishes_after_a_funded_space() {
    // Seed 2 rolls 5 (see the shared RNG cases in kidnap.rs). R 4.3.3
    // leaves Government 1 of its original 6, as in both owner paths.
    let mut game = Game::opening_with_seed(2);
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
    ] {
        let view = game.observe();
        let choice = view
            .choices
            .iter()
            .find(|choice| choice.action() == action)
            .unwrap();
        game.submit(choice.owner, view.revision, &choice.id)
            .unwrap();
    }
    let opening = game.observe();
    let ids: Vec<_> = opening
        .choices
        .iter()
        .map(|choice| choice.action())
        .collect();
    assert_eq!(
        ids,
        [
            "government:pass",
            "event",
            "government:train",
            "government:garrison",
            "government:sweep",
            "government:assault",
            "government:transport",
            "government:air-strike",
            "government:reprisal",
        ]
    );
    assert!(
        opening
            .choices
            .iter()
            .all(|choice| choice.owner == Faction::Government)
    );
    assert_eq!(opening.resources[0], 1);
    let pass = &opening.choices[0];
    assert!(pass.supported);
    assert_eq!(pass.label, "Pass · +3 Resources (1 → 4)");
    assert!(pass.explanation.contains("1 → 4"));
    assert!(pass.explanation.contains("cap of 49"));
    assert!(pass.explanation.contains("Syndicate becomes 1st Eligible"));
    assert_eq!(opening.choices[5].label, "Assault · Operation");
    let assault = &opening.choices[5];
    assert!(assault.supported);
    assert!(assault.explanation.contains("Firm"));
    assert!(assault.explanation.contains("2 Resources per space"));
    assert!(
        assault
            .explanation
            .contains("1 Resource and needs a Resource transfer to pay for a space"),
        "{}",
        assault.explanation
    );
    assert!(
        assault
            .explanation
            .contains("Finish needs at least one paid space"),
        "{}",
        assault.explanation
    );
    assert!(!assault.explanation.contains("zero-space"));
    // Each Operation opens, since a Resource transfer can pay for it (R 1.5.1).
    assert!(opening.choices[2..5].iter().all(|choice| choice.supported));
    for choice in opening.choices[1..2].iter().chain(&opening.choices[6..]) {
        assert!(!choice.supported, "{}", choice.action());
        let refusal = game.submit(choice.owner, opening.revision, &choice.id);
        assert!(refusal.unwrap_err().starts_with(&choice.explanation));
    }
    assert_eq!(game.observe(), opening);
    let submit = |game: &mut Game, action: &str| {
        let view = game.observe();
        let choice = view
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is offered"));
        game.submit(choice.owner, view.revision, &choice.id)
            .unwrap_or_else(|e| panic!("{action}: {e}"));
    };
    submit(&mut game, "government:assault");
    let open = game.observe();
    let finish = open
        .choices
        .iter()
        .find(|c| c.action() == "end-assault")
        .unwrap();
    assert!(!finish.supported);
    assert!(
        finish
            .explanation
            .starts_with("Pay for a space on the map before finishing Assault"),
        "{}",
        finish.explanation
    );
    assert_eq!(finish.remedies, ["Pay for one space"]);
    let before = game.clone();
    assert!(
        game.submit(finish.owner, open.revision, &finish.id)
            .is_err()
    );
    assert_eq!(game, before);
    // A removal would commit the Assault short of a space's 2: it waits, and a
    // transfer can make up the cost (local policy, #563).
    let remove = open
        .choices
        .iter()
        .find(|c| c.action() == "remove")
        .unwrap();
    assert!(!remove.supported, "{}", remove.explanation);
    assert_eq!(remove.remedies, ["Request a Resource transfer"]);
    assert!(
        game.submit(remove.owner, open.revision, &remove.id)
            .is_err()
    );
    assert_eq!(game, before);
    // Back returns to the same choice; Pass then earns +3 (R 2.3.3).
    let mut passed = game.clone();
    submit(&mut passed, "back-to-choice");
    assert_eq!(passed.observe().resources, opening.resources);
    assert_eq!(ids_of(&passed.observe()), ids_of(&opening));
    submit(&mut passed, "government:pass");
    let mut expected = opening.resources;
    expected[Faction::Government.index()] += 3;
    assert_eq!(passed.observe().resources, expected);
    // Funded by Syndicate's 1, Havana's quiet plan executes Assault there.
    for action in ["transfer", "ask:3:1", "authorize:1", "assault:havana:none"] {
        submit(&mut game, action);
    }
    let paid = game.observe();
    let finish = paid
        .choices
        .iter()
        .find(|c| c.action() == "end-assault")
        .unwrap();
    assert!(finish.supported, "{}", finish.explanation);
    let notes = &finish.preview.as_ref().unwrap().notes;
    assert!(
        notes
            .iter()
            .any(|note| note.contains("Records Operation Only"))
    );
    assert!(notes.iter().all(|note| !note.contains("Available")));
    submit(&mut game, "end-assault");
    let handoff = game.observe();
    let mut funded = opening.resources;
    funded[Faction::Government.index()] = 0;
    funded[Faction::Syndicate.index()] -= 1;
    assert_eq!(handoff.resources, funded);
    assert_eq!(handoff.spaces, opening.spaces);
    assert_eq!(handoff.available, opening.available);
    assert_eq!(handoff.owner, Faction::Syndicate);
    let next = handoff.next.unwrap();
    assert_eq!(next.role, "2nd Eligible");
    assert_eq!(next.options, ["Pass", "Limited Operation"]);
    assert_eq!(
        supported(&handoff.choices),
        [
            "syndicate:pass",
            "syndicate:limited-rally",
            "syndicate:limited-operation"
        ]
    );
}

/// Menu steps are decisions: after loops through Assault's transfer and removal
/// menus a restart shows the same match revision, equal to the number of saved
/// decisions, and the giver still decides. Looking at the map is not a decision
/// (#169), so the loops hold no browse step.
#[test]
fn assault_menu_loops_preserve_revision_and_the_live_giver_decision() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("loops.json");
    // Seed 2 rolls 5 (see the shared RNG cases in kidnap.rs).
    let mut session = Session::create_seeded(&path, 2).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
        "government:assault",
        // A removal waits until Government can pay for the space its Assault owes
        // (local policy, #563): Syndicate brings it from 1 to 2.
        "transfer",
        "ask:3:1",
        "authorize:1",
    ] {
        act(&mut session, action);
    }
    let opening = session.observe();
    let loop_choices = [
        "transfer",
        "back",
        "transfer",
        "give:3:0",
        "remove",
        "done-removal",
        "transfer",
        "ask:1:1",
        "wait",
        "reopen",
        "decline",
        "transfer",
        "ask:2:1",
        "wait",
        "authorize:0",
    ];
    const LOOPS: u64 = 3;
    for _ in 0..LOOPS {
        for action in loop_choices {
            act(&mut session, action);
        }
    }
    let looped = session.observe();
    assert_eq!(
        looped.revision,
        opening.revision + LOOPS * loop_choices.len() as u64
    );
    assert_eq!(looped.resources, opening.resources);
    assert_eq!(looped.spaces, opening.spaces);
    assert_eq!(looped.available, opening.available);

    for action in ["transfer", "ask:1:1", "wait"] {
        act(&mut session, action);
    }
    let waiting = session.observe();
    drop(session);
    let mut reloaded = Session::open(&path, None).unwrap();
    assert_eq!(reloaded.observe(), waiting);
    assert_eq!(waiting.revision, decisions(&path).len() as u64);
    assert_eq!(waiting.owner, Faction::M26);
    assert_eq!(
        waiting.transfer,
        Some(Transfer::Authorizing {
            giver: Faction::M26,
            recipient: Faction::Government,
            amount: 1,
            waited: true,
        })
    );
    let bytes = std::fs::read(&path).unwrap();
    assert!(
        reloaded
            .submit(
                Faction::Government,
                waiting.revision,
                &format!("{}:authorize:2", waiting.revision)
            )
            .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    // Finish needs a paid space (#563): Havana's quiet plan costs 2.
    for action in [
        "reopen",
        "authorize:2",
        "assault:havana:none",
        "end-assault",
    ] {
        act(&mut reloaded, action);
    }
    let finished = reloaded.observe();
    assert_eq!(finished.resources, [2, 2, 5, 14]);
    assert_eq!(finished.owner, Faction::Syndicate);
    drop(reloaded);
    assert_eq!(Session::open(&path, None).unwrap().observe(), finished);
    assert_eq!(finished.revision, decisions(&path).len() as u64);
}

#[test]
fn event_transfer_refuses_the_executors_authorization_and_unrecorded_effects() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("event.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
        "event:shaded",
        "transfer",
        "ask:3:2",
    ] {
        act(&mut session, action);
    }
    let pending = session.observe();
    assert_eq!(pending.owner, Faction::Syndicate);
    assert_eq!(pending.executing, Some(Faction::Directorio));
    let saved = std::fs::read(&path).unwrap();
    let id = format!("{}:authorize:2", pending.revision);
    let refusal = session
        .submit(Faction::Directorio, pending.revision, &id)
        .unwrap_err();
    assert!(refusal.to_string().contains("decision owner"), "{refusal}");
    assert_eq!(session.observe(), pending);
    assert_eq!(std::fs::read(&path).unwrap(), saved);

    let mut forged: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    // Tally still balances, but Resources cannot already have moved while
    // the request awaits its giver.
    forged["payload"]["position"]["resources"][2] = (pending.resources[2] + 2).into();
    forged["payload"]["position"]["resources"][3] = (pending.resources[3] - 2).into();
    let forged_path = dir.path().join("unrecorded-transfer.json");
    let forged_bytes = reseal(&forged);
    std::fs::write(&forged_path, &forged_bytes).unwrap();
    assert_another_build(&format!(
        "{:#}",
        Session::open(&forged_path, None).err().unwrap()
    ));
    assert_eq!(std::fs::read(&forged_path).unwrap(), forged_bytes);

    session
        .submit(Faction::Syndicate, pending.revision, &id)
        .unwrap();
    let given = session.observe();
    assert_eq!(given.owner, Faction::Directorio);
    assert_eq!(given.resources[2], pending.resources[2] + 2);
    assert_eq!(given.resources[3], pending.resources[3] - 2);
    assert_eq!(Session::open(&path, None).unwrap().observe(), given);
}

#[test]
fn pending_removal_and_owed_piece_survive_restart_without_duplicates() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("removal.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "remove",
        "remove:santiago:underground:1",
        "done-removal",
        "remove",
        "done-removal",
        "terror:santiago:opposition",
        "remove",
        "remove:santiago:active:1",
        "remove:sierra-maestra:base:1",
        "done-removal",
        "terror:finish",
    ] {
        let v = session.observe();
        session
            .submit(v.owner, v.revision, &format!("{}:{action}", v.revision))
            .unwrap();
        let after = session.observe();
        let rng = session.game().random_state();
        let bytes = std::fs::read(&path).unwrap();
        drop(session);
        session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), after);
        assert_eq!(session.game().random_state(), rng);
        assert!(
            session
                .submit(v.owner, v.revision, &format!("{}:{action}", v.revision))
                .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    assert_eq!(session.observe().map_piece_count, 26);
    // 7 + 1 for Santiago's Terror − 1 for the Base.
    assert_eq!(session.observe().standings[1].score, 7);
}

/// #73: removal mode and a removal of several pieces are saved before they are
/// published, resume exactly, and cannot be applied twice.
#[test]
fn removal_mode_and_a_quantity_removal_resume_exactly_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("quantity.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    // A removal waits for the Resource Terror's first space needs (#563).
    for action in [
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "remove",
        "remove:santiago:underground:2",
    ] {
        let v = session.observe();
        session
            .submit(v.owner, v.revision, &format!("{}:{action}", v.revision))
            .unwrap();
        let after = session.observe();
        let bytes = std::fs::read(&path).unwrap();
        drop(session);
        session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), after);
        assert_eq!(
            session.observe().removal.is_some(),
            action.starts_with("remove")
        );
        assert!(
            session
                .submit(v.owner, v.revision, &format!("{}:{action}", v.revision))
                .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    // Both Guerrillas left once: 29 − 2 on the map, 12 + 2 Available.
    let view = session.observe();
    assert_eq!(view.map_piece_count, 27);
    let guerrillas = view
        .available
        .iter()
        .find(|p| p.faction == Faction::M26 && p.kind == cuba_libre_unfolded::Kind::Guerrilla)
        .unwrap()
        .count;
    assert_eq!(guerrillas, 14);
}

#[test]
fn removal_admission_refuses_foreign_changes_wrong_supply_and_impossible_obligation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("admission.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "remove",
        "remove:santiago:underground:1",
        "done-removal",
    ] {
        let v = session.observe();
        session
            .submit(v.owner, v.revision, &format!("{}:{action}", v.revision))
            .unwrap();
    }
    let source: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let previous = std::fs::read(previous_path(&path)).unwrap();
    let mut cases = vec![];
    let mut altered = source.clone();
    altered["payload"]["position"]["spaces"][2]["pieces"][1]["count"] = 0.into();
    cases.push(altered); // Government Police are not removable
    let mut altered = source.clone();
    altered["payload"]["position"]["available"][3]["count"] = 12.into();
    cases.push(altered); // missing returned Guerrilla
    let mut altered = source.clone();
    altered["payload"]["position"]["spaces"][2]["pieces"]
        .as_array_mut()
        .unwrap()
        .pop();
    altered["payload"]["position"]["available"][3]["count"] = 14.into();
    cases.push(altered); // exact totals, but owed Terror lost its last Underground
    let mut altered = source.clone();
    altered["payload"]["position"]["removal"] =
        serde_json::json!({"Selecting": {"faction": Faction::M26}});
    altered["payload"]["position"]["transfer"] =
        serde_json::json!({"Selecting": {"faction": Faction::M26}});
    cases.push(altered); // mutually exclusive local decisions
    let mut altered = source;
    altered["payload"]["position"]["spaces"][8]["pieces"][0]["state"] = "Active".into();
    cases.push(altered); // no Terror to activate this piece
    for record in cases {
        let bytes = reseal(&record);
        std::fs::write(&path, &bytes).unwrap();
        let refusal = Session::open(&path, None).err().expect("admitted");
        assert_another_build(&format!("{refusal:#}"));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
    }
}

#[test]
fn committed_roll_and_terror_resume_without_reroll_or_duplicate_effect() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kidnap.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "terror");
    let initial_rng = session.game().random_state();
    session.submit(Faction::M26, 1, "1:kidnap").unwrap();
    session.submit(Faction::M26, 2, "2:kidnap:roll").unwrap();
    let rolled = session.observe();
    let consumed = session.game().random_state();
    assert_ne!(consumed, initial_rng);
    let kidnap = rolled.kidnap.as_ref().unwrap();
    assert!((1..=6).contains(&kidnap.die));
    assert_eq!(kidnap.proceeds, kidnap.die);
    assert_eq!(rolled.owed_terror.as_deref(), Some("santiago"));
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), rolled);
    assert_eq!(session.game().random_state(), consumed);
    let bytes = std::fs::read(&path).unwrap();
    for (rev, action) in [
        (1, "1:kidnap"),
        (2, "2:kidnap:roll"),
        (3, "3:kidnap"),
        (3, "3:terror:finish"),
    ] {
        assert!(session.submit(Faction::M26, rev, action).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    session
        .submit(Faction::M26, 3, "3:terror:santiago:opposition")
        .unwrap();
    let terror = session.observe();
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), terror);
    assert_eq!(session.game().random_state(), consumed);
    assert_eq!(terror.standings[1].score, 8);
    assert_eq!(terror.owed_terror, None);
    assert!(
        session
            .submit(Faction::M26, 3, "3:terror:santiago:opposition")
            .is_err()
    );
    session.submit(Faction::M26, 4, "4:terror:finish").unwrap();
    assert!(
        session
            .observe()
            .next
            .unwrap()
            .options
            .contains(&"Event".into())
    );
}

#[test]
fn a_record_cannot_claim_a_proclamation_for_a_future_card_or_twice_for_one_author() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    session
        .publish(Faction::M26, 0, 17, "Our agreement is public.")
        .unwrap();
    drop(session);
    let valid = record(&path);
    let kept = std::fs::read(previous_path(&path)).unwrap();
    let document = &valid["payload"]["proclamations"][0];
    let mut future = document.clone();
    future["card"] = 18.into();
    let mut too_long = document.clone();
    too_long["text"] = "é".repeat(401).into();
    for (documents, reason) in [
        (vec![future], "card"),
        (
            vec![document.clone(), document.clone()],
            "already published",
        ),
        (vec![too_long], "400"),
    ] {
        let mut altered = valid.clone();
        altered["payload"]["proclamations"] = serde_json::json!(documents);
        let bytes = reseal(&altered);
        std::fs::write(&path, &bytes).unwrap();
        let error = Session::open(&path, None)
            .err()
            .expect("invalid publication record");
        assert!(error.to_string().contains(reason), "{error:#}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), kept);
    }
}

#[test]
fn new_sessions_seed_once_from_entropy_while_resume_preserves_the_exact_seed() {
    let dir = tempfile::tempdir().unwrap();
    let first_path = dir.path().join("first.json");
    let first = Session::open(&first_path, None).unwrap();
    let second = Session::open(&dir.path().join("second.json"), None).unwrap();
    assert_ne!(first.game().random_state(), second.game().random_state());
    assert_eq!(
        Session::open(&first_path, None)
            .unwrap()
            .game()
            .random_state(),
        first.game().random_state()
    );
    // The save's start holds the seed it drew, beside an empty decision list.
    let saved = record(&first_path);
    assert_eq!(
        saved["payload"]["start"]["random"],
        first.game().random_state()
    );
    assert_eq!(decisions(&first_path), Vec::<String>::new());
}

/// A save holds the start the match opened from, every decision in order as its
/// choice's action without the match revision, and the position, under an identity
/// of only the format and the accepted rules source. A restart keeps the consumed
/// randomness, and the match revision equals the number of decisions.
#[test]
fn a_save_holds_its_start_decisions_and_position_under_its_format() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("seeded.json");
    // Seed 5 rolls 3 (kidnap.rs's shared RNG cases).
    let mut session = Session::create_seeded(&path, 5).unwrap();
    assert_eq!(session.game(), &Game::opening_with_seed(5));
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
    ] {
        act(&mut session, action);
    }
    let played = session.observe();
    assert_eq!(played.kidnap.as_ref().unwrap().die, 3);
    let consumed = session.game().random_state();
    drop(session);

    let saved = record(&path);
    assert_eq!(
        saved["identity"],
        serde_json::json!({"format": "68", "source": cuba_libre_unfolded::assets::SOURCE})
    );
    assert_eq!(
        saved["payload"]["start"],
        serde_json::to_value(Start::prepared(5)).unwrap()
    );
    assert_eq!(
        decisions(&path),
        [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition"
        ]
    );
    assert_eq!(
        saved["payload"]["position"],
        serde_json::to_value(Session::open(&path, None).unwrap().game()).unwrap()
    );
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), played);
    assert_eq!(resumed.game().random_state(), consumed);
    assert_eq!(played.revision, 4);

    // The seeded entry creates only a new save: an existing one is refused unchanged.
    let bytes = std::fs::read(&path).unwrap();
    let previous = std::fs::read(previous_path(&path)).unwrap();
    assert!(Session::create_seeded(&path, 2).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
}

/// Each refusal leaves the save and its previous record byte for byte as they were.
/// Another format, and decisions that do not replay to the position, say another
/// build wrote the save; checksum and size refusals keep their own words.
#[test]
fn saves_this_build_cannot_continue_are_refused_with_every_file_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in ["terror", "kidnap", "kidnap:roll"] {
        act(&mut session, action);
    }
    drop(session);
    let valid = record(&path);
    let previous = std::fs::read(previous_path(&path)).unwrap();

    let mut cases: Vec<(&str, Vec<u8>)> = vec![];
    // Another format: the identity format 1 wrote, with the art it bound.
    let mut format_1 = valid.clone();
    format_1["identity"] = serde_json::json!({
        "format": "1", "source": cuba_libre_unfolded::assets::SOURCE, "art": "0".repeat(64),
    });
    format_1["payload"] = valid["payload"]["position"].clone();
    cases.push(("another build", reseal(&format_1)));
    // Format 29 kept separate completion fields in place of the Sequence of Play record.
    let mut format_29 = valid.clone();
    format_29["identity"]["format"] = "29".into();
    format_29["payload"]["position"]
        .as_object_mut()
        .unwrap()
        .remove("sequence");
    cases.push(("another build", reseal(&format_29)));
    // Format 34 predates the required March progress field.
    let mut format_34 = valid.clone();
    format_34["identity"]["format"] = "34".into();
    format_34["payload"]["position"]
        .as_object_mut()
        .unwrap()
        .remove("march");
    cases.push(("another build", reseal(&format_34)));
    // Format 35 predates Infiltrate state and staged March progress.
    let mut format_35 = valid.clone();
    format_35["identity"]["format"] = "35".into();
    format_35["payload"]["position"]
        .as_object_mut()
        .unwrap()
        .remove("infiltrate");
    cases.push(("another build", reseal(&format_35)));
    // Format 36 predates Subvert state.
    let mut format_36 = valid.clone();
    format_36["identity"]["format"] = "36".into();
    format_36["payload"]["position"]
        .as_object_mut()
        .unwrap()
        .remove("subvert");
    cases.push(("another build", reseal(&format_36)));
    let mut format_37 = valid.clone();
    format_37["identity"]["format"] = "37".into();
    format_37["payload"]["position"]
        .as_object_mut()
        .unwrap()
        .remove("directorio_terror");
    for space in format_37["payload"]["position"]["spaces"]
        .as_array_mut()
        .unwrap()
    {
        space.as_object_mut().unwrap().remove("sabotage");
    }
    cases.push(("another build", reseal(&format_37)));
    // Format 50 recorded the seed of the one opening, and no start.
    let mut format_50 = valid.clone();
    format_50["identity"]["format"] = "50".into();
    let payload = format_50["payload"].as_object_mut().unwrap();
    let start = payload.remove("start").unwrap();
    payload.insert("seed".into(), start["random"].clone());
    cases.push(("another build", reseal(&format_50)));
    // Format 51 kept each Operation in a field of its own, and no `operations`.
    let mut format_51 = valid.clone();
    format_51["identity"]["format"] = "51".into();
    let position = format_51["payload"]["position"].as_object_mut().unwrap();
    assert!(position.remove("operations").is_some());
    position.insert("kidnap_open".into(), false.into());
    cases.push(("another build", reseal(&format_51)));
    // The position does not follow from its decisions.
    let mut moved = valid.clone();
    moved["payload"]["position"]["resources"][1] = 9.into();
    cases.push(("another build", reseal(&moved)));
    let mut dropped = valid.clone();
    dropped["payload"]["decisions"]
        .as_array_mut()
        .unwrap()
        .pop();
    cases.push(("another build", reseal(&dropped)));
    let mut reseeded = valid.clone();
    reseeded["payload"]["start"]["random"] = 19.into();
    cases.push(("another build", reseal(&reseeded)));
    // A decision the rules do not offer at that point.
    let mut unoffered = valid.clone();
    unoffered["payload"]["decisions"][1] = "kidnap:roll".into();
    cases.push(("another build", reseal(&unoffered)));
    // A failed checksum.
    let mut damaged = valid.clone();
    damaged["checksum"] = "0".repeat(64).into();
    cases.push((
        "Save checksum mismatch",
        serde_json::to_vec(&damaged).unwrap(),
    ));
    // Over the size limit of about 4 MiB.
    let mut oversized = valid.clone();
    oversized["payload"]["padding"] = "x".repeat(4 * 1024 * 1024).into();
    cases.push(("Save exceeds its size limit", reseal(&oversized)));

    for (expected, bytes) in cases {
        std::fs::write(&path, &bytes).unwrap();
        let refusal = format!("{:#}", Session::open(&path, None).err().unwrap());
        if expected == "another build" {
            assert_another_build(&refusal);
        } else {
            assert!(refusal.starts_with(expected), "{refusal}");
            assert!(!refusal.contains("Another build"), "{refusal}");
        }
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
    }
    let unoffered = {
        let mut unoffered = valid.clone();
        unoffered["payload"]["decisions"][1] = "kidnap:roll".into();
        reseal(&unoffered)
    };
    std::fs::write(&path, &unoffered).unwrap();
    let refusal = format!("{:#}", Session::open(&path, None).err().unwrap());
    assert!(
        refusal.contains("decision 2 of 3, kidnap:roll"),
        "{refusal}"
    );
    let moved = {
        let mut moved = valid.clone();
        moved["payload"]["position"]["resources"][1] = 9.into();
        reseal(&moved)
    };
    std::fs::write(&path, &moved).unwrap();
    let refusal = format!("{:#}", Session::open(&path, None).err().unwrap());
    assert!(
        refusal.contains("(its 3 decisions do not reproduce its position)"),
        "{refusal}"
    );

    // The previous record still recovers into an unused path.
    let recovered = Session::open(&dir.path().join("recovered.json"), Some(&path)).unwrap();
    assert_eq!(recovered.observe().revision, 2);
    assert!(recovered.observe().kidnap_open);
}

/// A save decodes only in its current shape (#152): a save, or its position, lacking
/// any field, an absent `Option` included, or carrying a field this build does not
/// know, such as a removed one, is refused as a save another build wrote, and the
/// save and its previous record stay byte for byte as they were.
#[test]
fn a_save_lacking_a_field_or_with_an_unknown_one_is_refused_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shape.json");
    // Seed 2 rolls 5, and 26July funds the Assault. The position ends inside the paid
    // Assault with a request set aside, so it holds absent and present optional fields.
    let mut session = Session::create_seeded(&path, 2).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "transfer",
        "give:0:1",
        "terror:finish",
        "directorio:pass",
        "government:assault",
        "assault:santiago:26july",
        "transfer",
        "ask:1:1",
        "wait",
    ] {
        act(&mut session, action);
    }
    drop(session);
    let valid = record(&path);
    let position = &valid["payload"]["position"];
    assert!(position["removal"].is_null());
    assert_eq!(position["transfer"]["Authorizing"]["waited"], true);
    let (terror, assault) = (
        "/payload/position/operations/0/steps/Terror",
        "/payload/position/operations/1/steps/Assault",
    );
    let (kidnap, paid) = (
        format!("{terror}/activity/Kidnap/Rolled"),
        format!("{assault}/paid/0"),
    );
    assert!([&kidnap, &paid].map(|at| valid.pointer(at).unwrap().is_object()) == [true; 2]);
    let previous = std::fs::read(previous_path(&path)).unwrap();

    let mut cases = vec![];
    for field in position.as_object().unwrap().keys() {
        let mut altered = valid.clone();
        altered["payload"]["position"]
            .as_object_mut()
            .unwrap()
            .remove(field);
        cases.push((format!("missing field `{field}`"), altered));
    }
    for (pointer, field) in [
        (kidnap.as_str(), "revision"),
        ("/payload/position/transfer/Authorizing", "waited"),
        (assault, "paid"),
        (&paid, "detail"),
        ("/payload/position/operations/1", "steps"),
        ("/payload/position/operations/1", "limited"),
        ("/payload/position/operations/1", "free"),
        ("/payload/position/operations/1", "paid"),
        ("/payload/position/operations/1", "finished"),
        ("/payload/position/operations/1", "side_effect"),
        ("/payload/position/operations/1", "activity"),
        ("/payload/position/operations/1", "activity_after"),
    ] {
        let mut altered = valid.clone();
        let fields = altered
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap();
        assert!(fields.remove(field).is_some(), "{pointer}/{field}");
        cases.push((format!("missing field `{field}`"), altered));
    }
    for (pointer, field) in [
        ("/payload/position", "finished"),
        ("/payload/position", "event_side_decisions"),
        ("/payload/position/operations/1", "omitted"),
        // The browse position an earlier build's open Assault stored (#169).
        (assault, "browse"),
        (&kidnap, "unknown"),
    ] {
        let mut altered = valid.clone();
        let fields = altered
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap();
        fields.insert(field.into(), 0.into());
        cases.push((format!("unknown field `{field}`"), altered));
    }
    // Outside the position: the save itself, not its position, is not in this
    // build's shape.
    let mut altered = valid.clone();
    altered["payload"]
        .as_object_mut()
        .unwrap()
        .insert("seed".into(), 5.into());
    cases.push(("unknown field `seed`".to_owned(), altered));
    let mut altered = valid.clone();
    altered["payload"]
        .as_object_mut()
        .unwrap()
        .remove("decisions");
    cases.push(("missing field `decisions`".to_owned(), altered));
    // The recorded start is held to its shape as the position is.
    for field in valid["payload"]["start"].as_object().unwrap().keys() {
        let mut altered = valid.clone();
        altered["payload"]["start"]
            .as_object_mut()
            .unwrap()
            .remove(field);
        cases.push((format!("missing field `{field}`"), altered));
    }
    let mut altered = valid.clone();
    altered["payload"]["start"]["assault"] = 0.into();
    cases.push(("unknown field `assault`".to_owned(), altered));
    assert_eq!(cases.len(), position.as_object().unwrap().len() + 29);
    for (expected, altered) in cases {
        let bytes = reseal(&altered);
        std::fs::write(&path, &bytes).unwrap();
        let refusal = format!("{:#}", Session::open(&path, None).err().expect(&expected));
        assert_another_build(&refusal);
        assert!(
            refusal.contains("(the save is not in this build's shape: "),
            "{refusal}"
        );
        assert!(refusal.contains(&expected), "{expected}: {refusal}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
    }
    // The save as written still opens.
    std::fs::write(&path, reseal(&valid)).unwrap();
    assert_eq!(
        serde_json::to_value(Session::open(&path, None).unwrap().game()).unwrap(),
        *position
    );
}

/// ADR 0003 & `docs/agents/saves.md`: persisted `PaidRally`, `PendingHolderCash`, and
/// `RallyResolution` fields carry no `#[serde(default)]` or `skip_serializing_if`, so
/// every field serializes explicitly even when `null`/`false`/`[]`/`0` and omitting any
/// of them fails shape decoding without touching the save.
#[test]
fn paid_rally_cash_fields_serialize_explicitly_and_refuse_missing_fields() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("paid-rally-shape.json");
    let mut session = Session::create_seeded(&path, Session::KIDNAP_ROLLS_1).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
        "government:pass",
        "syndicate:pass",
        "advance-card",
        "event",
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
    ] {
        act(&mut session, action);
    }
    // 1. Open Rally with `faction: "Directorio"` and `pending_exchange: null`:
    // both fields serialize explicitly, omitting either fails shape decode, and a
    // format "25" save is refused without touching the save or its `.previous`.
    let open_saved = record(&path);
    assert_eq!(
        open_saved["payload"]["position"]["operations"][0]["steps"]["Rally"]["faction"],
        serde_json::json!("Directorio")
    );
    assert!(
        open_saved["payload"]["position"]["operations"][0]["steps"]["Rally"]["pending_exchange"]
            .is_null()
    );
    for field in ["faction", "pending_exchange"] {
        let mut altered = open_saved.clone();
        assert!(
            altered["payload"]["position"]["operations"][0]["steps"]["Rally"]
                .as_object_mut()
                .unwrap()
                .remove(field)
                .is_some()
        );
        let bytes = reseal(&altered);
        std::fs::write(&path, &bytes).unwrap();
        let refusal = format!("{:#}", Session::open(&path, None).err().unwrap());
        assert_another_build(&refusal);
        assert!(
            refusal.contains(&format!("missing field `{field}`")),
            "{refusal}"
        );
        std::fs::write(&path, reseal(&open_saved)).unwrap();
    }
    {
        let mut prior = open_saved.clone();
        prior["identity"]["format"] = serde_json::json!("25");
        let bytes = reseal(&prior);
        std::fs::write(&path, &bytes).unwrap();
        let previous_bytes = std::fs::read(previous_path(&path)).unwrap();
        let refusal = format!("{:#}", Session::open(&path, None).err().unwrap());
        assert_another_build(&refusal);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous_bytes);
        std::fs::write(&path, reseal(&open_saved)).unwrap();
    }

    // 2. Commit a plain Rally resolution (`cash_moves: []`, `carried_cash: 0`):
    // both fields serialize explicitly and omitting either must fail shape decode.
    let mut session = Session::open(&path, None).unwrap();
    act(&mut session, "paid-rally:camaguey-province:place:1");
    drop(session);
    let resolved = record(&path);
    let res0 =
        &resolved["payload"]["position"]["operations"][0]["steps"]["Rally"]["resolutions"][0];
    assert_eq!(res0["cash_moves"], serde_json::json!([]));
    assert_eq!(res0["carried_cash"], serde_json::json!(0));
    for field in ["cash_moves", "carried_cash"] {
        let mut altered = resolved.clone();
        assert!(
            altered["payload"]["position"]["operations"][0]["steps"]["Rally"]["resolutions"][0]
                .as_object_mut()
                .unwrap()
                .remove(field)
                .is_some()
        );
        let bytes = reseal(&altered);
        std::fs::write(&path, &bytes).unwrap();
        let refusal = format!("{:#}", Session::open(&path, None).err().unwrap());
        assert_another_build(&refusal);
        assert!(
            refusal.contains(&format!("missing field `{field}`")),
            "{refusal}"
        );
    }

    // 3. Played pending Base exchange (`PendingHolderCash.{destination, obsolete, destination_obsolete}`
    // all default-valued: `null`, `false`, `false`): every field serializes explicitly and
    // omitting any of them fails shape decode.
    let pending_path = dir.path().join("pending-exchange-shape.json");
    let mut p_session = havana_tie(&pending_path);
    for action in [
        "event:shaded",
        "the-twelve:remove:havana:syndicate-underground-2",
        "syndicate:construct",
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
        act(&mut p_session, action);
    }
    drop(p_session);
    let pending_saved = record(&pending_path);
    let holder0 = &pending_saved["payload"]["position"]["operations"][0]["steps"]["Rally"]["pending_exchange"]
        ["holders"][0];
    assert!(holder0["destination"].is_null());
    assert_eq!(holder0["obsolete"], serde_json::json!(false));
    assert_eq!(holder0["destination_obsolete"], serde_json::json!(false));
    for field in ["destination", "obsolete", "destination_obsolete"] {
        let mut altered = pending_saved.clone();
        assert!(
            altered["payload"]["position"]["operations"][0]["steps"]["Rally"]["pending_exchange"]["holders"][0]
                .as_object_mut()
                .unwrap()
                .remove(field)
                .is_some()
        );
        let bytes = reseal(&altered);
        std::fs::write(&pending_path, &bytes).unwrap();
        let refusal = format!("{:#}", Session::open(&pending_path, None).err().unwrap());
        assert_another_build(&refusal);
        assert!(
            refusal.contains(&format!("missing field `{field}`")),
            "{refusal}"
        );
    }
}

/// Submits each action and restarts after it: the reopened save shows exactly what
/// was published, with the same randomness; the match revision equals the number of
/// saved decisions; and resubmitting the decision is refused with the bytes unchanged.
fn restart_after_each(path: &Path, mut session: Session, actions: &[&str]) -> Session {
    for &action in actions {
        let Submitted {
            owner,
            revision,
            id,
        } = act(&mut session, action);
        let after = session.observe();
        let random = session.game().random_state();
        let bytes = std::fs::read(path).unwrap();
        drop(session);
        session = Session::open(path, None).unwrap();
        assert_eq!(session.observe(), after, "{action}");
        assert_eq!(session.game().random_state(), random, "{action}");
        assert_eq!(after.revision, decisions(path).len() as u64, "{action}");
        assert!(session.submit(owner, revision, &id).is_err(), "{action}");
        assert_eq!(session.observe(), after, "{action}");
        assert_eq!(std::fs::read(path).unwrap(), bytes, "{action}");
    }
    session
}

/// A restart at each pending decision of the shaded Event and Government's Assault:
/// an open Kidnap before its roll, the rolled Kidnap with Santiago's Terror owed, the
/// open Transfer modal, Directorio's handoff, the shaded Event before it resolves, a
/// request awaiting its giver and set aside with Wait, the card advance, the
/// open Assault, its payment and side decisions, and Syndicate's decision after
/// the finished Assault.
#[test]
fn every_decision_of_the_shaded_event_and_the_assault_resumes_exactly_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shaded.json");
    // Seed 2 rolls 5: Government keeps 1 Resource (R 4.3.3).
    let session = Session::create_seeded(&path, 2).unwrap();
    let session = restart_after_each(
        &path,
        session,
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "transfer",
            "give:0:1",
            "terror:finish",
            "event:shaded",
            "transfer",
            "ask:3:2",
            "wait",
            "reopen",
            "authorize:2",
            "resolve-shaded",
            "advance-card",
            "government:assault",
            "assault:santiago:26july",
            "transfer",
            "ask:1:1",
            "wait",
            "reopen",
            "authorize:1",
            "remove",
            "remove:santiago:troops:1",
            "done-removal",
            "end-assault",
        ],
    );
    let finished = session.observe();
    assert_eq!(finished.owner, Faction::Syndicate);
    assert_eq!(finished.next.as_ref().unwrap().role, "2nd Eligible");
}

/// #169: a save this build writes in the middle of an Assault is admitted by exact
/// replay and resumes with its paid spaces, in the order paid: the record of what each
/// paid and what was removed or closed, the map states and the choices that remain.
/// Seed 2 rolls 5 and 26July gives 4, so Government opens the Assault with 5
/// Resources: Santiago (2 Active Guerrillas return, R 3.2.4) and then Havana (the
/// Casino closes, R 1.4.5) leave 1.
#[test]
fn a_save_written_in_the_middle_of_an_assault_resumes_with_its_paid_spaces() {
    use cuba_libre_unfolded::targets::{SpaceState, space_targets};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("assault.json");
    let mut session = Session::create_seeded(&path, 2).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "transfer",
        "give:0:4",
        "terror:finish",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
        "government:assault",
        "assault:santiago:26july",
        "assault:havana:syndicate",
    ] {
        act(&mut session, action);
    }
    let middle = session.observe();
    let random = session.game().random_state();
    drop(session);
    // Only decisions are saved: no step for looking at a space.
    let saved = decisions(&path);
    assert_eq!(saved.len() as u64, middle.revision);
    assert_eq!(
        saved[saved.len() - 3..],
        [
            "government:assault",
            "assault:santiago:26july",
            "assault:havana:syndicate"
        ]
    );
    let stored = &record(&path)["payload"]["position"]["operations"][0]["steps"]["Assault"];
    assert_eq!(
        stored.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["ahead", "paid", "pending"]
    );

    let mut session = Session::open(&path, None).unwrap();
    let resumed = session.observe();
    assert_eq!(resumed, middle);
    assert_eq!(session.game().random_state(), random);
    assert_eq!(resumed.resources, [1, 0, 5, 15]);
    assert_eq!(
        resumed
            .assault_paid
            .iter()
            .map(|paid| paid.summary())
            .collect::<Vec<_>>(),
        [
            "Santiago de Cuba · paid 2 Resources · returned 2 26July Guerrillas",
            "Havana · paid 2 Resources · closed 1 Casino",
        ]
    );
    let targets = space_targets(&resumed).unwrap();
    for target in &targets {
        let paid = matches!(target.space.as_str(), "santiago" | "havana");
        assert_eq!(
            target.state,
            if paid {
                SpaceState::NotInvolved
            } else {
                SpaceState::NoEffect
            },
            "{}",
            target.space
        );
        assert_eq!(target.choices.is_empty(), paid);
    }
    // A paid space cannot be paid again after the restart, and the save is unchanged.
    let bytes = std::fs::read(&path).unwrap();
    for repeat in ["assault:santiago:26july", "assault:santiago:none"] {
        assert!(
            session
                .submit(
                    Faction::Government,
                    resumed.revision,
                    &format!("{}:{repeat}", resumed.revision)
                )
                .is_err()
        );
    }
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    act(&mut session, "end-assault");
    assert_eq!(session.observe().owner, Faction::Syndicate);
    assert_eq!(session.observe().assault_paid, middle.assault_paid);
}

/// #169: the match's record of an open Assault lost the browse position, so a save an
/// earlier build wrote in an Assault is a disposable save (foundation 2, ADR 0003). It
/// is refused as another build's, with the save and its previous record byte for byte
/// as they were, whether it carries the earlier format or, to show that nothing reads
/// the earlier shape, this build's.
#[test]
fn a_save_an_earlier_build_wrote_in_an_assault_is_refused_with_every_file_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("earlier.json");
    let mut session = Session::create_seeded(&path, 2).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "transfer",
        "give:0:1",
        "terror:finish",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
        "government:assault",
    ] {
        act(&mut session, action);
    }
    drop(session);
    let valid = record(&path);
    let previous = std::fs::read(previous_path(&path)).unwrap();
    assert_eq!(
        valid["payload"]["position"]["operations"][0]["steps"]["Assault"],
        serde_json::json!({ "ahead": null, "paid": [], "pending": null })
    );

    // The earlier build's open Assault: the paid spaces' ids, the latest result and
    // the browse position, here at the list of Cities after two menu decisions.
    let mut earlier = valid.clone();
    earlier["payload"]["position"]["operations"][0]["steps"]["Assault"] = serde_json::json!({
        "paid_spaces": [],
        "resolution": null,
        "finished": false,
        "browse": { "Spaces": "Cities" },
    });
    let decisions = earlier["payload"]["decisions"].as_array_mut().unwrap();
    decisions.push("assault:areas:cities".into());
    earlier["payload"]["position"]["revision"] = (decisions.len() as u64).into();
    let mut earlier_format = earlier.clone();
    earlier_format["identity"]["format"] = "2".into();

    for (case, altered) in [("earlier format", earlier_format), ("this format", earlier)] {
        let bytes = reseal(&altered);
        std::fs::write(&path, &bytes).unwrap();
        let refusal = format!("{:#}", Session::open(&path, None).err().expect(case));
        assert_another_build(&refusal);
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{case}");
        assert_eq!(
            std::fs::read(previous_path(&path)).unwrap(),
            previous,
            "{case}"
        );
    }
    // The same decisions without the browse step, in this build's shape, still open.
    std::fs::write(&path, reseal(&valid)).unwrap();
    assert!(Session::open(&path, None).is_ok());
}

/// R 2.3.7 and 2.3.8: all four finish families carry their distinct positions
/// into the Manifesto and reach Directorio's second-Eligible decision.
#[test]
fn card_18_finishes_reach_the_manifesto_endpoint_with_their_actual_consequences() {
    let dir = tempfile::tempdir().unwrap();
    for (name, actions, resources, eligible, assault, construct) in [
        (
            "both-pass",
            &["government:pass", "syndicate:pass"][..],
            [4, 4, 5, 16],
            [true, true, true, true],
            0,
            0,
        ),
        (
            "pass-and-multi-space-construct",
            &[
                "government:pass",
                "syndicate:construct",
                "construct:camaguey-city:place",
                "construct:havana:place",
                "end-construct",
            ],
            [4, 4, 5, 5],
            [true, true, true, false],
            0,
            2,
        ),
        // An Assault needs a paid space (#563): Syndicate funds a Havana space that
        // removes nothing.
        (
            "quiet-assault-and-pass",
            &[
                "government:assault",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "assault:havana:none",
                "end-assault",
                "syndicate:pass",
            ],
            [0, 4, 5, 15],
            [false, true, true, true],
            1,
            0,
        ),
        (
            "funded-assault-and-limited-construct",
            &[
                "government:assault",
                "transfer",
                "ask:3:12",
                "authorize:12",
                "assault:havana:syndicate",
                "end-assault",
                "syndicate:limited-operation",
                "transfer",
                "ask:1:2",
                "authorize:1",
                "transfer",
                "ask:2:1",
                "authorize:1",
                "construct:havana:open",
                "end-construct",
            ],
            [11, 3, 4, 0],
            [false, true, true, false],
            1,
            1,
        ),
    ] {
        let path = dir.path().join(format!("{name}.json"));
        let mut session = Session::create_seeded(&path, 2).unwrap();
        session
            .publish_as_human(Faction::M26, 0, 17, "At Santiago.")
            .unwrap();
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
        ] {
            act(&mut session, action);
        }
        if name == "both-pass" {
            // The free Rally adds four Underground Guerrillas in Sierra Maestra
            // without changing Resources or the two factions eligible on card 18.
            for action in [
                "event:unshaded",
                "rally:beneficiary:26july",
                "rally:sierra-maestra:place:4",
            ] {
                act(&mut session, action);
            }
            let rallied = session.observe();
            let sierra = rallied
                .spaces
                .iter()
                .find(|space| space.id == "sierra-maestra")
                .unwrap();
            assert_eq!(
                sierra
                    .pieces
                    .iter()
                    .filter(|p| p.faction == Faction::M26
                        && p.kind == Kind::Guerrilla
                        && p.state == State::Underground)
                    .map(|p| p.count)
                    .sum::<u8>(),
                4
            );
        } else {
            act(&mut session, "event:shaded");
            act(&mut session, "resolve-shaded");
        }
        act(&mut session, "advance-card");
        let card_18 = session.observe();
        session
            .publish_as_human(
                Faction::M26,
                card_18.revision,
                18,
                "We will wait for the next card.",
            )
            .unwrap();
        for action in actions {
            act(&mut session, action);
        }
        let before = session.observe();
        assert_eq!(before.resources, resources, "{name}");
        assert_eq!(before.eligible, eligible, "{name}");
        assert_eq!(before.assault_paid.len(), assault, "{name}");
        assert_eq!(before.construct_paid.len(), construct, "{name}");
        assert_eq!((before.piles.played, before.piles.deck), (19, 33));
        let havana = before
            .spaces
            .iter()
            .find(|space| space.id == "havana")
            .unwrap();
        let casinos = |state| {
            havana
                .pieces
                .iter()
                .filter(|p| p.kind == Kind::Casino && p.state == state)
                .map(|p| p.count)
                .sum::<u8>()
        };
        assert_eq!(
            (casinos(State::Open), casinos(State::Closed)),
            (1, u8::from(construct == 2))
        );
        assert_eq!(
            before
                .available
                .iter()
                .find(|p| p.kind == Kind::Casino)
                .unwrap()
                .count,
            if construct == 2 { 5 } else { 7 }
        );

        let reports = session.reports();
        assert_eq!(reports.last().unwrap().card, 18);
        assert!(reports.last().unwrap().complete, "{name}");
        let published = session.proclamations().to_vec();
        assert_eq!(
            published.iter().map(|p| p.card).collect::<Vec<_>>(),
            [17, 18]
        );
        let pre_advance = std::fs::read(&path).unwrap();
        let random = session.game().random_state();
        let advance = act(&mut session, "advance-card");
        let after = session.observe();
        assert_eq!((after.current_card, after.preview_card), (19, Some(20)));
        assert_eq!((after.piles.played, after.piles.deck), (20, 32));
        assert_eq!(
            (
                after.cards.current.title,
                after.cards.preview.as_ref().unwrap().title
            ),
            ("Sierra Maestra Manifesto", "The Twelve")
        );
        assert_eq!(
            after.eligibility.order,
            [
                Faction::M26,
                Faction::Directorio,
                Faction::Syndicate,
                Faction::Government
            ]
        );
        assert_eq!(after.eligibility.second, Some(Faction::Directorio));
        assert_eq!(after.owner, Faction::M26);
        assert!(
            after.choices.iter().all(|c| c.owner == Faction::M26),
            "{name}"
        );
        assert_eq!(after.eligible, before.eligible);
        assert_eq!(
            (
                after.resources,
                &after.spaces,
                &after.available,
                &after.standings
            ),
            (
                before.resources,
                &before.spaces,
                &before.available,
                &before.standings
            )
        );
        assert_eq!(
            session.reports(),
            reports,
            "advancing is not a faction action"
        );
        assert_eq!(session.proclamations(), published);
        assert_eq!(session.game().random_state(), random);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), pre_advance);
        let saved = std::fs::read(&path).unwrap();

        drop(session);
        let mut session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), after);
        assert_eq!(session.proclamations(), published);
        assert!(session.proclamation_is_read(0) && session.proclamation_is_read(1));
        assert_eq!(session.reports(), reports);
        assert_eq!(session.game().random_state(), random);
        assert!(
            session
                .submit(advance.owner, advance.revision, &advance.id)
                .is_err()
        );
        assert!(
            session
                .submit(
                    after.owner,
                    after.revision,
                    &format!("{}:advance-card", after.revision)
                )
                .is_err()
        );
        let stale = session
            .publish_as_human(Faction::M26, after.revision, 18, "Late.")
            .unwrap_err();
        assert!(stale.to_string().contains("Stale proclamation view"));
        assert_eq!(std::fs::read(&path).unwrap(), saved);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), pre_advance);
        session
            .publish_as_human(Faction::M26, after.revision, 19, "On the new card.")
            .unwrap();
        let with_publication = std::fs::read(&path).unwrap();
        drop(session);
        let mut session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), after);
        let documents = session.proclamations();
        assert_eq!(&documents[..2], published);
        assert_eq!((documents[2].card, documents[2].author), (19, Faction::M26));
        assert_eq!(documents[2].text, "On the new card.");
        assert!(session.proclamation_is_read(2));
        let spent = session
            .publish_as_human(Faction::M26, after.revision, 19, "Again.")
            .unwrap_err();
        assert!(spent.to_string().contains("already published"));
        assert_eq!(std::fs::read(&path).unwrap(), with_publication);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), saved);
        assert_manifesto_endpoint(session, &path, name);
    }
}

fn assert_manifesto_endpoint(mut session: Session, path: &Path, route: &str) {
    use Faction::{Directorio, Government, M26, Syndicate};

    const DECLINE: &str = "manifesto:decline";
    // Living Rules 1.4, 1.7, 2.3 and 7.2, the printed Event and the prepared
    // board determine these outcomes. Construct closes new Casinos (3.3.5);
    // only an open Casino contributes to Control or Syndicate's score.
    let (actions, lines, standings) = match route {
        "both-pass" => (
            [
                "manifesto:place:sierra-maestra:guerrilla-base",
                DECLINE,
                DECLINE,
                DECLINE,
            ],
            [
                "26July placed 1 Underground Guerrilla + 1 Base in Sierra Maestra.",
                "Directorio declined placement.",
                "Syndicate declined placement.",
                "Government declined placement.",
            ],
            [(16, -2), (9, -6), (1, -8), (3, -14)],
        ),
        "pass-and-multi-space-construct" => (
            [
                DECLINE,
                DECLINE,
                "manifesto:place:camaguey-city:guerrilla-guerrilla",
                DECLINE,
            ],
            [
                "26July declined placement.",
                "Directorio declined placement.",
                "Syndicate placed 2 Underground Guerrillas in Camagüey City.",
                "Government declined placement.",
            ],
            [(16, -2), (8, -7), (1, -8), (3, -25)],
        ),
        "quiet-assault-and-pass" => (
            [
                "manifesto:place:santiago:guerrilla-base",
                DECLINE,
                DECLINE,
                "manifesto:place:camaguey-city:troops-base",
            ],
            [
                "26July placed 1 Underground Guerrilla + 1 Base in Santiago de Cuba.",
                "Directorio declined placement.",
                "Syndicate declined placement.",
                "Government placed 1 Troop + 1 Base in Camagüey City.",
            ],
            // Syndicate's margin counts the Resource it gave toward Assault's space.
            [(16, -2), (9, -6), (1, -8), (3, -15)],
        ),
        "funded-assault-and-limited-construct" => (
            [
                DECLINE,
                "manifesto:place:havana:base-base",
                "manifesto:place:havana:guerrilla-guerrilla",
                "manifesto:place:havana:troops-police",
            ],
            [
                "26July declined placement.",
                "Directorio placed 2 Bases in Havana.",
                "Syndicate placed 2 Underground Guerrillas in Havana.",
                "Government placed 1 Troop + 1 Police cube in Havana.",
            ],
            [(16, -2), (8, -7), (3, -6), (3, -30)],
        ),
        _ => panic!("Unknown card 18 finish: {route}"),
    };
    let opening = session.observe();
    let prior_reports = session.reports();
    let random = session.game().random_state();
    act(&mut session, "event");
    for (faction, action) in [M26, Directorio, Syndicate, Government]
        .into_iter()
        .zip(actions)
    {
        let pending = session.observe();
        assert_eq!(pending.owner, faction, "{route}");
        assert_eq!(pending.executing, Some(M26), "{route}");
        assert_eq!(pending.eligible, opening.eligible, "{route}");
        assert_eq!(act(&mut session, action).owner, faction, "{route}");
    }
    let end = session.observe();
    assert_eq!(end.revision, opening.revision + 5, "{route}");
    assert_eq!(
        (end.current_card, end.preview_card),
        (19, Some(20)),
        "{route}"
    );
    assert_eq!((end.piles.played, end.piles.deck), (20, 32), "{route}");
    assert_eq!(end.eligible, opening.eligible, "{route}");
    assert_eq!(end.resources, opening.resources, "{route}");
    assert_eq!(end.eligibility.m26_next_card, Some(true), "{route}");
    assert_eq!(end.event_executor, Some(M26), "{route}");
    assert_eq!(end.executing, None, "{route}");
    assert_eq!(end.owner, Directorio, "{route}");
    assert!(end.manifesto.as_ref().unwrap().complete(), "{route}");
    let next = end.next.as_ref().unwrap();
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Directorio, "2nd Eligible"),
        "{route}"
    );
    assert_eq!(supported(&end.choices)[..5], DIRECTORIO_ACTS, "{route}");
    assert_eq!(
        end.standings
            .iter()
            .map(|s| (s.score, s.margin))
            .collect::<Vec<_>>(),
        standings,
        "{route}"
    );

    let check_space = |id, control, groups: &[(Faction, Kind, State, u8, u8)]| {
        let space = end.spaces.iter().find(|space| space.id == id).unwrap();
        assert_eq!(space.control(), Some(control), "{route}: {id}");
        for &(faction, kind, state, count, available) in groups {
            let on_map = space
                .pieces
                .iter()
                .find(|p| (p.faction, p.kind, p.state) == (faction, kind, state))
                .unwrap();
            let available_group = end
                .available
                .iter()
                .find(|p| (p.faction, p.kind) == (faction, kind))
                .unwrap();
            assert_eq!(
                (on_map.count, available_group.count),
                (count, available),
                "{route}: {id} {kind:?}"
            );
        }
    };
    match route {
        "both-pass" => check_space(
            "sierra-maestra",
            M26,
            &[
                (M26, Kind::Guerrilla, State::Underground, 5, 7),
                (M26, Kind::Base, State::Ordinary, 2, 2),
            ],
        ),
        "pass-and-multi-space-construct" => check_space(
            "camaguey-city",
            Government,
            &[
                (Syndicate, Kind::Casino, State::Closed, 1, 5),
                (Syndicate, Kind::Guerrilla, State::Underground, 2, 4),
            ],
        ),
        "quiet-assault-and-pass" => {
            check_space(
                "santiago",
                M26,
                &[
                    (M26, Kind::Guerrilla, State::Active, 2, 11),
                    (M26, Kind::Guerrilla, State::Underground, 1, 11),
                    (M26, Kind::Base, State::Ordinary, 1, 2),
                ],
            );
            check_space(
                "camaguey-city",
                Government,
                &[
                    (Government, Kind::Troops, State::Ordinary, 2, 2),
                    (Government, Kind::Base, State::Ordinary, 1, 1),
                ],
            );
        }
        "funded-assault-and-limited-construct" => check_space(
            "havana",
            Government,
            &[
                (Directorio, Kind::Base, State::Ordinary, 2, 2),
                (Syndicate, Kind::Casino, State::Open, 1, 7),
                (Syndicate, Kind::Guerrilla, State::Underground, 2, 4),
                (Government, Kind::Troops, State::Ordinary, 7, 2),
                (Government, Kind::Police, State::Ordinary, 5, 7),
            ],
        ),
        _ => unreachable!(),
    }

    let reports = session.reports();
    assert_eq!(reports.len(), prior_reports.len() + 1, "{route}");
    assert_eq!(&reports[..prior_reports.len()], prior_reports, "{route}");
    let report = reports.last().unwrap();
    assert_eq!(
        (report.card, report.faction, report.complete),
        (19, M26, true),
        "{route}"
    );
    assert_eq!(
        report
            .articles
            .iter()
            .flat_map(|article| &article.lines)
            .map(String::as_str)
            .collect::<Vec<_>>(),
        lines,
        "{route}"
    );
    assert_eq!(session.game().random_state(), random, "{route}");
    drop(session);
    let reopened = Session::open(path, None).unwrap();
    assert_eq!(reopened.observe(), end, "{route}");
    assert_eq!(reopened.reports(), reports, "{route}");
}

/// A restart at each pending decision of the unshaded Event: the Rally's beneficiary
/// choice, the free Rally, the card advance, Government's Pass and Syndicate's
/// decision after it.
#[test]
fn every_decision_of_the_free_rally_and_government_s_pass_resumes_exactly_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("unshaded.json");
    let session = Session::create_seeded(&path, 2).unwrap();
    let session = restart_after_each(
        &path,
        session,
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "transfer",
            "give:0:4",
            "terror:finish",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
            "advance-card",
            "government:pass",
        ],
    );
    let handoff = session.observe();
    assert_eq!(handoff.owner, Faction::Syndicate);
    assert!(handoff.passed[Faction::Government.index()]);
}

#[test]
fn admission_refuses_forged_roll_effects_and_impossible_revision_without_replacing_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("effects.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "terror");
    session.submit(Faction::M26, 1, "1:kidnap").unwrap();
    session.submit(Faction::M26, 2, "2:kidnap:roll").unwrap();
    let rolled: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    session
        .submit(Faction::M26, 3, "3:terror:santiago:opposition")
        .unwrap();
    let resolved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let previous = std::fs::read(previous_path(&path)).unwrap();
    let mut cases = vec![];
    for (field, value) in [
        ("die", 7u64),
        ("proceeds", 7),
        ("target_before", 49),
        ("random_before", u64::MAX),
    ] {
        let mut record = rolled.clone();
        *record["payload"]["position"]
            .pointer_mut(&format!(
                "/operations/0/steps/Terror/activity/Kidnap/Rolled/{field}"
            ))
            .unwrap() = value.into();
        cases.push(record);
    }
    let mut record = resolved.clone();
    record["payload"]["position"]["revision"] = 1.into();
    cases.push(record);
    let mut record = resolved.clone();
    record["payload"]["position"]["spaces"][2]["support"] = 0.into();
    cases.push(record);
    let mut record = resolved.clone();
    record["payload"]["position"]["spaces"][2]["terror"] = 2.into();
    cases.push(record);
    let mut record = resolved;
    record["payload"]["position"]["spaces"][2]["pieces"][3]["count"] = 2.into();
    cases.push(record);
    for record in cases {
        let bytes = reseal(&record);
        std::fs::write(&path, &bytes).unwrap();
        let refusal = Session::open(&path, None).err().expect("admitted");
        assert_another_build(&format!("{refusal:#}"));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
    }
}

#[test]
fn failed_record_replacement_does_not_consume_the_roll_or_publish_its_effect() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("roll.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "terror");
    act(&mut session, "kidnap");
    std::fs::remove_file(previous_path(&path)).unwrap();
    let before = session.game().clone();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::create_dir(previous_path(&path)).unwrap();
    assert!(session.submit(Faction::M26, 2, "2:kidnap:roll").is_err());
    assert_eq!(session.game(), &before);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}
#[test]
fn real_record_replacement_resumes_both_states_and_preserves_previous() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("game.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    assert_eq!(session.observe().resources, [6, 0, 5, 15]);
    // Finish Terror follows a resolved space (#563): Syndicate funds Oriente's.
    for action in [
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente:opposition",
    ] {
        act(&mut session, action);
    }
    let initial = std::fs::read(&path).unwrap();
    act(&mut session, "terror:finish");
    let finished = std::fs::read(&path).unwrap();
    assert_ne!(initial, finished);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), initial);
    let resumed = Session::open(&path, None).unwrap();
    assert!(resumed.observe().finished);
    assert_eq!(resumed.observe().resources, [6, 0, 5, 14]);
    let recovered = Session::open(&dir.path().join("recovered.json"), Some(&path)).unwrap();
    assert!(!recovered.observe().finished);
    assert_eq!(std::fs::read(&path).unwrap(), finished);
}

/// Finish Terror before a resolved space, and a removal 26July cannot yet fund, are refused
/// by the saved match (R 2.3.4, 3.1, 4.1; developer clarification, #563; the removal
/// wait is local policy): the observation, the save and its previous record stay as
/// they were, and a reopen shows the same position, from which Back is still offered.
#[test]
fn a_refused_finish_terror_or_unfunded_removal_leaves_the_save_and_previous_record() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("refused.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "terror");
    let before = session.observe();
    let bytes = std::fs::read(&path).unwrap();
    let previous = std::fs::read(previous_path(&path)).unwrap();
    for action in ["terror:finish", "remove"] {
        let id = format!("{}:{action}", before.revision);
        let refusal = session
            .submit(Faction::M26, before.revision, &id)
            .unwrap_err()
            .to_string();
        assert!(refusal.contains("#563"), "{action}: {refusal}");
        assert_eq!(session.observe(), before, "{action}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{action}");
        assert_eq!(
            std::fs::read(previous_path(&path)).unwrap(),
            previous,
            "{action}"
        );
    }
    drop(session);
    let mut reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), before);
    act(&mut reopened, "back-to-choice");
    assert_eq!(reopened.observe().resources, [6, 0, 5, 15]);
}

#[test]
fn stale_writer_and_failed_replacement_do_not_publish_an_effect() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut first = Session::create_seeded(&path, 5).unwrap();
    let mut stale = Session::open(&path, None).unwrap();
    let opening = stale.observe();
    first.submit(Faction::M26, 0, "0:terror").unwrap();
    let valid = std::fs::read(&path).unwrap();
    assert_eq!(
        stale
            .submit(Faction::M26, 0, "0:terror")
            .unwrap_err()
            .to_string(),
        "Save changed in another session; reload before continuing"
    );
    assert_eq!(stale.observe(), opening);
    assert_eq!(std::fs::read(&path).unwrap(), valid);
    first.save().unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), valid);
    // Refused until it reloads: the reloaded session shows the decision the other
    // session saved, and its next decision is saved after it.
    drop(stale);
    let mut reloaded = Session::open(&path, None).unwrap();
    assert_eq!(reloaded.observe(), first.observe());
    reloaded.submit(Faction::M26, 1, "1:transfer").unwrap();
    assert_eq!(decisions(&path), ["terror", "transfer"]);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), valid);
    // Finish Terror follows a resolved space (#563): Syndicate funds Oriente's.
    for action in [
        "ask:3:1",
        "authorize:1",
        "terror:oriente:opposition",
        "terror:finish",
    ] {
        act(&mut reloaded, action);
    }
    assert!(Session::open(&path, None).unwrap().observe().finished);
    let blocked = dir.path().join("blocked.json");
    let mut session = Session::open(&blocked, None).unwrap();
    let initial = std::fs::read(&blocked).unwrap();
    std::fs::create_dir(previous_path(&dir.path().join("blocked.json"))).unwrap();
    assert!(session.submit(Faction::M26, 0, "0:pass").is_err());
    assert!(!session.observe().finished);
    assert_eq!(std::fs::read(&blocked).unwrap(), initial);
}

#[test]
fn corrupt_incompatible_and_semantically_wrong_records_preserve_recovery() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    let initial = std::fs::read(&path).unwrap();
    session.submit(Faction::M26, 0, "0:pass").unwrap();
    let finished = std::fs::read(&path).unwrap();
    let previous = previous_path(&dir.path().join("task.json"));
    let record: serde_json::Value = serde_json::from_slice(&finished).unwrap();
    let mut cases = vec![b"not JSON".to_vec(), vec![b'x'; 4 * 1024 * 1024 + 1]];
    for pointer in ["/identity/source", "/identity/format"] {
        let mut changed = record.clone();
        *changed.pointer_mut(pointer).unwrap() = "wrong identity".into();
        cases.push(reseal(&changed));
    }
    let mut changed = record.clone();
    changed["checksum"] = "wrong checksum".into();
    cases.push(serde_json::to_vec(&changed).unwrap());
    // Art is in no identity: an identity naming it is not this build's.
    let mut with_art = record.clone();
    with_art["identity"]["art"] = "0".repeat(64).into();
    cases.push(reseal(&with_art));
    // A valid checksum does not authorize a fabricated resource balance.
    let mut wrong = record.clone();
    wrong["payload"]["position"]["resources"][1] = 9.into();
    cases.push(reseal(&wrong));
    // An intact record whose position does not decode in this build's shape was
    // written by another build.
    let mut undecodable = record.clone();
    undecodable["payload"]["position"]["resources"] = "not resources".into();
    cases.push(reseal(&undecodable));
    for (index, bytes) in cases.into_iter().enumerate() {
        std::fs::write(&path, &bytes).unwrap();
        let refusal = Session::open(&path, None).err().unwrap().to_string();
        let expected = match index {
            0 => "Malformed save",
            1 => "Save exceeds its size limit",
            2..=3 | 5..=7 => "Another build wrote this save",
            4 => "Save checksum mismatch",
            _ => unreachable!(),
        };
        assert!(refusal.starts_with(expected), "{index}: {refusal}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(std::fs::read(&previous).unwrap(), initial);
        assert!(Session::open(&path, Some(&path)).is_err());
    }
    let recovered = Session::open(&dir.path().join("recovered.json"), Some(&path)).unwrap();
    assert_eq!(recovered.observe().resources, [6, 0, 5, 15]);
    assert!(!recovered.observe().finished);
}

#[test]
fn missing_main_with_recovery_history_is_not_a_fresh_task() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    session.submit(Faction::M26, 0, "0:pass").unwrap();
    let previous = previous_path(&dir.path().join("task.json"));
    let recovery = std::fs::read(&previous).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        Session::open(&path, None).err().unwrap().to_string(),
        "Main save is missing but recovery history exists; recover explicitly to an unused path"
    );
    assert!(!path.exists());
    assert_eq!(std::fs::read(&previous).unwrap(), recovery);
    assert!(Session::open(&dir.path().join("recovered.json"), Some(&path)).is_ok());
}

/// A write first admits the kept `.previous` before rotating it. When that record's
/// decisions do not replay to its position, the write is refused in a save that
/// opened, with the words for a save another build wrote, and neither record nor
/// the published position changes.
#[test]
fn a_previous_record_that_does_not_replay_refuses_the_next_write_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "terror");
    let main = std::fs::read(&path).unwrap();
    // The kept opening position, now claiming a decision it does not hold.
    let mut previous = record(&previous_path(&path));
    assert_eq!(previous["payload"]["decisions"], serde_json::json!([]));
    previous["payload"]["decisions"] = serde_json::json!(["terror"]);
    let previous = reseal(&previous);
    std::fs::write(previous_path(&path), &previous).unwrap();
    let published = session.observe();

    let refusal = session
        .submit(Faction::M26, 1, "1:back-to-choice")
        .unwrap_err()
        .to_string();
    assert_another_build(&refusal);
    assert!(
        refusal.contains("(its 1 decision does not reproduce its position)"),
        "{refusal}"
    );
    assert_eq!(session.observe(), published);
    assert_eq!(std::fs::read(&path).unwrap(), main);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
}

#[test]
fn pending_giver_choice_and_accepted_transfer_resume_without_duplicate_or_failed_effects() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("transfer.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for (owner, rev, action) in [
        (Faction::M26, 0, "terror"),
        (Faction::M26, 1, "transfer"),
        (Faction::M26, 2, "ask:3:1"),
    ] {
        session
            .submit(owner, rev, &format!("{rev}:{action}"))
            .unwrap();
    }
    let pending = session.observe();
    drop(session);
    let mut resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), pending);
    assert_eq!(resumed.observe().owner, Faction::Syndicate);
    // Wait is saved (#75): a restart finds the request set aside, exactly once.
    resumed.submit(Faction::Syndicate, 3, "3:wait").unwrap();
    let waited = resumed.observe();
    assert!(matches!(
        waited.transfer,
        Some(Transfer::Authorizing { waited: true, .. })
    ));
    drop(resumed);
    let mut resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), waited);
    let mut stale_writer = Session::open(&path, None).unwrap();
    resumed
        .submit(Faction::Syndicate, 4, "4:authorize:1")
        .unwrap();
    let accepted = std::fs::read(&path).unwrap();
    assert!(
        stale_writer
            .submit(Faction::Syndicate, 4, "4:authorize:1")
            .is_err()
    );
    assert_eq!(stale_writer.observe(), waited);
    drop(resumed);
    let mut resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe().resources, [6, 1, 5, 14]);
    assert!(
        resumed
            .submit(Faction::Syndicate, 4, "4:authorize:1")
            .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), accepted);
    let recovered = Session::open(&dir.path().join("recovered.json"), Some(&path)).unwrap();
    assert_eq!(recovered.observe(), waited);
}

/// A new game is the printed standard set-up with a shuffled deck (R 2.1), at the first
/// card's 1st Eligible.
#[test]
fn a_new_save_starts_at_the_action_choice_of_the_standard_set_up() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let session = Session::open(&path, None).unwrap();
    let view = session.observe();
    assert_eq!(view.action, ActionChoice::Open);
    assert_eq!((view.revision, view.executing), (0, None));
    assert_eq!(view.owner, view.eligibility.order[0]);
    assert_eq!(view.eligible, [true; 4]);
    let record = record(&path);
    assert_eq!(record["payload"]["position"]["action"], "Open");

    let drawn: Start = serde_json::from_value(record["payload"]["start"].clone()).unwrap();
    let mut standard = Start::standard(5);
    let deck = |start: &Start| {
        let mut deck = [&[start.current_card], &start.draw_deck[..]].concat();
        deck.sort_unstable();
        deck
    };
    assert_eq!(deck(&drawn), deck(&standard));
    standard.random = drawn.random;
    standard.current_card = drawn.current_card;
    standard.draw_deck.clone_from(&drawn.draw_deck);
    assert_eq!(drawn, standard);
}

/// Each new decision state saves before it is published and resumes exactly once:
/// a stale resubmission after restart is refused and leaves the bytes unchanged.
#[test]
fn action_choice_pending_request_and_pass_survive_restart_exactly_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "terror",
        "transfer",
        "ask:3:1",
        "back-to-choice",
        "terror",
        "back-to-choice",
        "pass",
    ] {
        let before = session.observe();
        let id = format!("{}:{action}", before.revision);
        let owner = before
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(before.owner, |c| c.owner);
        act(&mut session, action);
        let after = session.observe();
        let bytes = std::fs::read(&path).unwrap();
        drop(session);
        session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), after, "{action}");
        assert!(session.submit(owner, before.revision, &id).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    let view = session.observe();
    assert_eq!(view.action, ActionChoice::Pass);
    assert_eq!(view.resources, [6, 1, 5, 15]);
    assert_eq!(view.revision, 7);
    assert_eq!(
        decisions(&path),
        [
            "terror",
            "transfer",
            "ask:3:1",
            "back-to-choice",
            "terror",
            "back-to-choice",
            "pass"
        ]
    );
}

#[test]
fn manifesto_declines_replay_in_printed_order_without_taking_card_actions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("manifesto.json");
    let mut session = Session::create_seeded(&path, 2).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
        "government:pass",
        "syndicate:construct",
        "construct:camaguey-city:place",
        "end-construct",
        "advance-card",
        "event",
    ] {
        act(&mut session, action);
    }

    let before = session.observe();
    let random = session.game().random_state();
    let mut stale: Option<Submitted> = None;
    let owners = [
        Faction::M26,
        Faction::Directorio,
        Faction::Syndicate,
        Faction::Government,
    ];
    for owner in owners {
        let seen = session.observe();
        assert_eq!(seen.owner, owner);
        assert_eq!(seen.executing, Some(Faction::M26));
        assert_eq!(seen.event_executor, Some(Faction::M26));
        assert_eq!(seen.eligible, [true, true, true, false]);
        assert_eq!(seen.next, None);
        let decline = seen
            .choices
            .iter()
            .find(|c| c.action() == "manifesto:decline")
            .unwrap();
        let initial_save = std::fs::read(&path).unwrap();
        let previous_save = std::fs::read(previous_path(&path)).unwrap();
        let wrong_owner = if owner == Faction::M26 {
            Faction::Directorio
        } else {
            Faction::M26
        };
        assert!(
            session
                .submit(wrong_owner, seen.revision, &decline.id)
                .unwrap_err()
                .to_string()
                .contains("decision owner")
        );
        if let Some(stale) = stale {
            assert!(
                session
                    .submit(stale.owner, stale.revision, &stale.id)
                    .unwrap_err()
                    .to_string()
                    .contains("Stale match revision")
            );
            assert!(
                session
                    .submit(owner, seen.revision, &stale.id)
                    .unwrap_err()
                    .to_string()
                    .contains("Stale or unknown choice identity")
            );
        }
        assert_eq!(session.observe(), seen);
        assert_eq!(std::fs::read(&path).unwrap(), initial_save);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous_save);
        stale = Some(act(&mut session, "manifesto:decline"));
        let after = session.observe();
        assert_eq!(after.revision, seen.revision + 1);
        assert_eq!(after.spaces, before.spaces);
        assert_eq!(after.available, before.available);
        assert_eq!(after.resources, before.resources);
        assert_eq!(after.standings, before.standings);
        assert_eq!(after.eligible, before.eligible);
        assert_eq!(after.passed, [false; 4]);
        assert_eq!(session.game().random_state(), random);
        assert_eq!(std::fs::read(previous_path(&path)).unwrap(), initial_save);
        let reports = session.reports();
        drop(session);
        session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), after);
        assert_eq!(session.reports(), reports);
    }
    let after = session.observe();
    assert_eq!(after.owner, Faction::Directorio);
    assert_eq!(after.executing, None);
    assert_eq!(after.event_executor, Some(Faction::M26));
    assert_eq!(
        after.cards.current.status,
        cuba_libre_unfolded::EventStatus::SingleResolved {
            faction: Faction::M26
        }
    );
    assert_eq!(after.eligibility.m26_next_card, Some(true));
    assert_eq!(
        serde_json::to_value(&after).unwrap()["manifesto"]["declines"],
        serde_json::json!(owners)
    );
    let next = after.next.unwrap();
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Faction::Directorio, "2nd Eligible")
    );
    assert_eq!(
        next.options,
        ["Pass", "Operation (with or without a Special Activity)"]
    );
    assert_eq!(supported(&after.choices), DIRECTORIO_ACTS);
    let reports = session.reports();
    let report = reports.last().unwrap();
    assert_eq!(
        (report.card, report.faction, report.complete),
        (19, Faction::M26, true)
    );
    assert_eq!(report.recorded, Some("Event"));
    assert_eq!(
        report
            .articles
            .iter()
            .flat_map(|article| &article.lines)
            .map(String::as_str)
            .collect::<Vec<_>>(),
        [
            "26July declined placement.",
            "Directorio declined placement.",
            "Syndicate declined placement.",
            "Government declined placement.",
        ]
    );

    let finished = std::fs::read(&path).unwrap();
    let previous = std::fs::read(previous_path(&path)).unwrap();
    let recovery_path = dir.path().join("recovered.json");
    let mut recovered = Session::open(&recovery_path, Some(&path)).unwrap();
    let pending = recovered.observe();
    assert_eq!(pending.revision, session.observe().revision - 1);
    assert_eq!(pending.owner, Faction::Government);
    assert_eq!(
        serde_json::to_value(&pending).unwrap()["manifesto"]["declines"],
        serde_json::json!(owners[..3])
    );
    assert_eq!(std::fs::read(&recovery_path).unwrap(), previous);
    act(&mut recovered, "manifesto:decline");
    assert_eq!(recovered.observe(), session.observe());
    assert_eq!(recovered.reports(), reports);
    assert_eq!(std::fs::read(&path).unwrap(), finished);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
}

#[test]
fn manifesto_own_removal_recalculates_placement_and_control() {
    use Faction::M26;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("manifesto-removal.json");
    let mut session = open_manifesto(&path);

    // Oriente has one active 26July Guerrilla and no other piece after shaded
    // Alberto Bayo. Its lone Guerrilla qualifies the space and gives Control.
    let before = session.observe();
    let oriente = before.spaces.iter().find(|s| s.id == "oriente").unwrap();
    assert_eq!(oriente.control(), Some(M26));
    let placement = before
        .choices
        .iter()
        .find(|c| c.action() == "manifesto:place:oriente:guerrilla-guerrilla")
        .unwrap();
    assert_eq!(
        before
            .available
            .iter()
            .find(|g| g.faction == M26 && g.kind == Kind::Guerrilla)
            .unwrap()
            .count,
        12
    );

    act(&mut session, "remove");
    let removal = session.observe();
    assert_eq!(removal.owner, M26);
    assert_eq!(
        removal
            .choices
            .iter()
            .filter(|c| c.action().starts_with("remove:oriente:"))
            .map(|c| c.action())
            .collect::<Vec<_>>(),
        ["remove:oriente:active:1"]
    );
    for (owner, action) in [
        (M26, "remove:oriente:active:0"),
        (M26, "remove:oriente:active:2"),
        (M26, "remove:havana:active:1"),
        (Faction::Directorio, "remove:oriente:active:1"),
    ] {
        assert!(
            session
                .submit(
                    owner,
                    removal.revision,
                    &format!("{}:{action}", removal.revision)
                )
                .is_err()
        );
    }
    assert_eq!(session.observe(), removal);

    act(&mut session, "remove:oriente:active:1");
    let removed = session.observe();
    let oriente = removed.spaces.iter().find(|s| s.id == "oriente").unwrap();
    assert!(oriente.pieces.is_empty());
    assert_eq!(oriente.control(), None);
    assert_eq!(
        removed
            .available
            .iter()
            .find(|g| g.faction == M26 && g.kind == Kind::Guerrilla)
            .unwrap()
            .count,
        13
    );
    assert_eq!(removed.resources, before.resources);
    assert_eq!(removed.manifesto, before.manifesto);

    let pre_done = std::fs::read(&path).unwrap();
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), removed);
    act(&mut session, "done-removal");
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), pre_done);
    let returned = session.observe();
    assert_eq!(returned.owner, M26);
    assert_eq!(returned.removal, None);
    assert_eq!(
        returned
            .space_reasons
            .iter()
            .find(|r| r.space == "oriente")
            .unwrap()
            .reason,
        "26July has no piece here."
    );
    assert!(
        !returned
            .choices
            .iter()
            .any(|c| c.space() == Some("oriente"))
    );
    for (revision, id) in [
        (before.revision, placement.id.clone()),
        (
            returned.revision,
            format!("{}:{}", returned.revision, placement.action()),
        ),
    ] {
        assert!(session.submit(M26, revision, &id).is_err());
    }
    assert_eq!(session.observe(), returned);
    act(&mut session, "manifesto:place:santiago:guerrilla-base");
    assert_eq!(session.observe().owner, Faction::Directorio);

    // During Directorio's placement, 26July still executes the Event. It may
    // remove its own piece and then return the placement choice to Directorio.
    let directorio = session.observe();
    assert!(
        session
            .submit(
                Faction::Directorio,
                directorio.revision,
                &format!("{}:remove", directorio.revision)
            )
            .is_err()
    );
    assert_eq!(act(&mut session, "remove").owner, M26);
    assert_eq!(session.observe().owner, M26);
    act(&mut session, "remove:sierra-maestra:base:1");
    act(&mut session, "done-removal");
    let handed_back = session.observe();
    assert_eq!(handed_back.owner, Faction::Directorio);
    assert_eq!(handed_back.manifesto, directorio.manifesto);
    assert!(
        handed_back
            .choices
            .iter()
            .filter(|c| c.space().is_some())
            .all(|c| c.owner == Faction::Directorio)
    );
}

pub(super) fn open_manifesto(path: &Path) -> Session {
    let mut session = Session::create_seeded(path, Session::KIDNAP_ROLLS_1).unwrap();
    for action in &HAVANA_TIE_DECISIONS[..12] {
        act(&mut session, action);
    }
    session
}

#[test]
fn mixed_manifesto_reports_keep_the_transfer_between_placements_after_replay() {
    use Faction::{Directorio, Government, M26, Syndicate};
    use cuba_libre_unfolded::reports::Action;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("manifesto-mixed.json");
    let mut session = open_manifesto(&path);
    assert_eq!(act(&mut session, "manifesto:decline").owner, M26);
    assert_eq!(session.observe().owner, Directorio);
    act(&mut session, "transfer");
    act(&mut session, "ask:0:2");
    let pending = session.observe();
    assert_eq!(pending.owner, Government);
    assert_eq!(pending.executing, Some(M26));
    let revision = pending.revision;
    drop(session);

    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), pending);
    assert_eq!(act(&mut session, "authorize:2").owner, Government);
    assert_eq!(session.observe().owner, Directorio);
    assert_eq!(
        act(&mut session, "manifesto:place:havana:base-base").owner,
        Directorio
    );
    assert_eq!(act(&mut session, "manifesto:decline").owner, Syndicate);
    assert_eq!(
        act(&mut session, "manifesto:place:havana:troops-police").owner,
        Government
    );
    let finished = session.observe();
    assert_eq!(finished.owner, Directorio);
    assert_eq!(finished.executing, None);
    let next = finished.next.as_ref().unwrap();
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Directorio, "2nd Eligible")
    );

    let reports = session.reports();
    let whole = reports.last().unwrap();
    let since = session.reports_since(revision);
    let [continuation] = since.as_slice() else {
        panic!("expected one report after the request: {since:?}");
    };
    for report in [whole, continuation] {
        assert_eq!(
            (report.card, report.faction, report.action),
            (19, M26, Action::Manifesto)
        );
        assert_eq!(report.recorded, Some("Event"));
        assert!(report.complete);
        assert_eq!(report.to_revision, finished.revision);
    }
    assert!(!whole.continues);
    assert!(continuation.continues);
    assert_eq!(continuation.from_revision, revision);
    let [declined, transfer, directorio, syndicate, government] = whole.articles.as_slice() else {
        panic!(
            "expected four placement outcomes and a transfer: {:?}",
            whole.articles
        );
    };
    assert_eq!(declined.lines, ["26July declined placement."]);
    assert_eq!(transfer.title, "Government gives 26July 2 Resources");
    assert_eq!(directorio.lines, ["Directorio placed 2 Bases in Havana."]);
    assert_eq!(syndicate.lines, ["Syndicate declined placement."]);
    assert_eq!(
        government.lines,
        ["Government placed 1 Troop + 1 Police cube in Havana."]
    );
    assert_eq!(continuation.articles.len(), 4);
    assert_eq!(continuation.articles[0].title, transfer.title);
    assert_eq!(continuation.articles[1..], whole.articles[2..]);

    drop(session);
    let replayed = Session::open(&path, None).unwrap();
    assert_eq!(replayed.observe(), finished);
    assert_eq!(replayed.reports(), reports);
    assert_eq!(replayed.reports_since(revision), since);
}

#[test]
fn manifesto_transfer_retains_giver_authority_and_resumes_the_placement() {
    use Faction::{Directorio, Government, M26, Syndicate};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("manifesto-transfer.json");
    let mut session = open_manifesto(&path);
    act(&mut session, "remove");
    act(&mut session, "remove:oriente:active:1");
    act(&mut session, "done-removal");
    act(&mut session, "manifesto:place:santiago:guerrilla-base");
    let placement = session.observe();
    assert_eq!(placement.owner, Directorio);
    assert_eq!(placement.resources, [8, 0, 5, 16]);
    let [placements @ .., transfer, remove] = placement.choices.as_slice() else {
        panic!("expected placement choices followed by transfer and removal");
    };
    assert!(!placements.is_empty());
    assert!(placements.iter().all(|choice| choice.owner == Directorio));
    for (choice, action, label) in [
        (transfer, "transfer", "26July · Resource transfer"),
        (remove, "remove", "26July · Remove own pieces"),
    ] {
        assert_eq!(choice.id, format!("{}:{action}", placement.revision));
        assert_eq!(choice.label, label);
        assert!(choice.supported);
        assert_eq!(choice.owner, M26);
    }

    let transfer = format!("{}:transfer", placement.revision);
    assert!(
        session
            .submit(Directorio, placement.revision, &transfer)
            .is_err()
    );
    assert_eq!(act(&mut session, "transfer").owner, M26);
    let transfer = session.observe();
    assert_eq!(transfer.owner, M26);
    assert_eq!(transfer.transfer_terms.len(), 6);
    assert!(
        transfer
            .transfer_terms
            .iter()
            .all(|t| t.giver == M26 || t.recipient == M26)
    );
    let government = transfer
        .transfer_terms
        .iter()
        .find(|t| t.giver == Government)
        .unwrap();
    assert_eq!(
        (
            government.balance,
            government.held,
            government.room,
            government.reserved,
            government.limit
        ),
        (8, 0, 49, 0, 8)
    );
    assert!(
        session
            .submit(
                M26,
                transfer.revision,
                &format!("{}:ask:0:9", transfer.revision)
            )
            .is_err()
    );
    assert!(
        session
            .submit(
                M26,
                transfer.revision,
                &format!("{}:give:3:1", transfer.revision)
            )
            .is_err()
    );
    act(&mut session, "give:3:0");
    assert_eq!(session.observe().resources, [8, 0, 5, 16]);
    assert_eq!(session.observe().owner, Directorio);

    act(&mut session, "transfer");
    let request = act(&mut session, "ask:0:2");
    let pending = session.observe();
    assert_eq!(pending.owner, Government);
    assert_eq!(pending.executing, Some(M26));
    assert_eq!(
        pending.manifesto.as_ref().unwrap().pending(),
        Some(Directorio)
    );
    assert_eq!(pending.resources, [8, 0, 5, 16]);
    assert_eq!(pending.transfer_terms.len(), 1);
    assert!(!pending.choices.is_empty());
    // Government answers, and 26July may withdraw its request (local policy, #757): no
    // placement is offered.
    let others = pending.choices.iter().filter(|c| c.owner != Government);
    let others: Vec<_> = others.map(|c| (c.owner, c.action())).collect();
    assert_eq!(others, [(M26, "withdraw-request")]);
    assert!(
        pending
            .choices
            .iter()
            .all(|choice| !choice.action().starts_with("manifesto:"))
    );
    let authorize = |revision| format!("{revision}:authorize:8");
    assert!(
        session
            .submit(
                Government,
                pending.revision,
                &format!("{}:authorize:9", pending.revision)
            )
            .is_err()
    );
    act(&mut session, "wait");
    let aside = session.observe();
    assert_eq!(aside.owner, Government);
    assert!(matches!(
        aside.transfer,
        Some(Transfer::Authorizing {
            amount: 2,
            waited: true,
            ..
        })
    ));
    assert!(
        !aside
            .choices
            .iter()
            .any(|c| matches!(c.action(), "terror:finish" | "back-to-choice"))
    );
    let bytes = std::fs::read(&path).unwrap();
    let previous = std::fs::read(previous_path(&path)).unwrap();
    drop(session);

    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), aside);
    for (owner, revision, id) in [
        (M26, aside.revision, authorize(aside.revision)),
        (
            Directorio,
            aside.revision,
            format!("{}:manifesto:decline", aside.revision),
        ),
        (Government, pending.revision, authorize(pending.revision)),
        (request.owner, request.revision, request.id),
    ] {
        assert!(session.submit(owner, revision, &id).is_err());
    }
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
    act(&mut session, "reopen");
    let reopened = session.observe();
    assert_eq!(reopened.owner, Government);
    assert_eq!(
        reopened
            .choices
            .iter()
            .filter_map(|c| c.action().strip_prefix("authorize:"))
            .collect::<Vec<_>>(),
        ["0", "1", "2", "3", "4", "5", "6", "7", "8"]
    );
    let before_authorization = std::fs::read(&path).unwrap();
    act(&mut session, "authorize:8");
    assert_eq!(
        std::fs::read(previous_path(&path)).unwrap(),
        before_authorization
    );
    let returned = session.observe();
    assert_eq!(returned.owner, Directorio);
    assert_eq!(returned.resources, [0, 8, 5, 16]);
    assert_eq!(returned.manifesto, placement.manifesto);
    assert_eq!(returned.spaces, placement.spaces);

    for answer in ["decline", "authorize:0"] {
        act(&mut session, "transfer");
        act(&mut session, "ask:3:1");
        let pending = session.observe();
        assert_eq!(pending.owner, Syndicate);
        assert_eq!(pending.resources, [0, 8, 5, 16]);
        act(&mut session, answer);
        assert_eq!(session.observe().owner, Directorio);
        assert_eq!(session.observe().resources, [0, 8, 5, 16]);
    }

    act(&mut session, "transfer");
    act(&mut session, "give:3:8");
    assert_eq!(session.observe().owner, Directorio);
    assert_eq!(session.observe().resources, [0, 0, 5, 24]);
    act(&mut session, "manifesto:decline");
    act(&mut session, "manifesto:decline");
    let pre_finish = std::fs::read(&path).unwrap();
    act(&mut session, "manifesto:decline");
    let finished = session.observe();
    let reports = session.reports();
    let observation = serde_json::to_value(&finished).unwrap();
    let manifesto = &observation["manifesto"];
    assert_eq!(finished.owner, Directorio);
    assert_eq!(finished.executing, None);
    assert!(
        !finished
            .choices
            .iter()
            .any(|choice| matches!(choice.action(), "transfer" | "remove"))
    );
    assert_eq!(finished.resources, [0, 0, 5, 24]);
    assert_eq!(manifesto["placements"].as_array().unwrap().len(), 1);
    assert_eq!(
        manifesto["declines"],
        serde_json::json!([Directorio, Syndicate, Government])
    );
    assert_eq!(finished.spaces, placement.spaces);
    assert_eq!(finished.available, placement.available);
    assert_eq!(supported(&finished.choices), DIRECTORIO_ACTS);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), pre_finish);
    drop(session);
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), finished);
    assert_eq!(resumed.reports(), reports);
    let recovery_path = dir.path().join("manifesto-transfer-recovered.json");
    let mut recovered = Session::open(&recovery_path, Some(&path)).unwrap();
    assert_eq!(std::fs::read(&recovery_path).unwrap(), pre_finish);
    assert_eq!(recovered.observe().owner, Government);
    act(&mut recovered, "manifesto:decline");
    assert_eq!(recovered.observe(), finished);
    assert_eq!(recovered.reports(), reports);
}

#[test]
fn directorio_recruits_two_in_camaguey_after_its_manifesto_placement() {
    use Faction::Directorio;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("paid-rally.json");
    let mut session = open_manifesto(&path);
    for action in [
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
    ] {
        act(&mut session, action);
    }
    let before = session.observe();
    assert_eq!(before.owner, Directorio);
    assert_eq!(before.executing, Some(Directorio));
    assert_eq!((before.current_card, before.preview_card), (19, Some(20)));
    let position = |view: &cuba_libre_unfolded::Observation| {
        let province = view
            .spaces
            .iter()
            .find(|s| s.id == "camaguey-province")
            .unwrap();
        assert_eq!(province.population, 1);
        assert!(province.pieces.iter().any(|piece| {
            piece.faction == Directorio && piece.kind == Kind::Base && piece.count == 1
        }));
        let quantity = |pieces: &[cuba_libre_unfolded::Group]| {
            pieces
                .iter()
                .filter(|g| {
                    g.faction == Directorio
                        && g.kind == Kind::Guerrilla
                        && g.state == State::Underground
                })
                .map(|g| g.count)
                .sum::<u8>()
        };
        (
            quantity(&province.pieces),
            quantity(&view.available),
            view.resources[Directorio.index()],
        )
    };
    assert_eq!(position(&before), (2, 11, 5));
    assert_eq!(
        before
            .choices
            .iter()
            .filter(|choice| {
                choice.supported
                    && choice
                        .action()
                        .starts_with("paid-rally:camaguey-province:place:")
            })
            .map(|choice| choice.action())
            .collect::<Vec<_>>(),
        [
            "paid-rally:camaguey-province:place:0",
            "paid-rally:camaguey-province:place:1",
            "paid-rally:camaguey-province:place:2",
        ],
    );
    let action = "paid-rally:camaguey-province:place:2";
    let choice = before
        .choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap();
    assert!(choice.supported);
    assert_eq!(choice.space(), Some("camaguey-province"));
    assert_eq!(choice.owner, Directorio);
    let payment = act(&mut session, action);

    let after = session.observe();
    assert_eq!(position(&after), (4, 9, 4));
    assert_eq!(after.manifesto, before.manifesto);
    assert_eq!(after.standings, before.standings);
    assert!(
        !after
            .choices
            .iter()
            .any(|c| c.space() == Some("camaguey-province"))
    );
    assert!(
        after
            .choices
            .iter()
            .any(|c| c.supported && c.space().is_some())
    );
    drop(session);

    let mut reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after);
    assert!(
        reopened
            .submit(payment.owner, payment.revision, &payment.id)
            .is_err()
    );
    assert_eq!(reopened.observe(), after);
}

#[test]
fn directorio_exchanges_two_in_camaguey_after_the_manifesto() {
    use Faction::Directorio;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("paid-exchange.json");
    let mut session = open_manifesto(&path);
    for action in [
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
    ] {
        act(&mut session, action);
    }
    let before = session.observe();
    let action = "paid-rally:camaguey-province:base:2";
    let offered = before
        .choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap();
    let preview = offered.preview.as_ref().unwrap();
    let [returned] = preview.removed.as_slice() else {
        panic!("Expected a Guerrilla return: {preview:?}");
    };
    assert_eq!(
        (
            returned.faction,
            returned.kind,
            returned.state,
            returned.count
        ),
        (Directorio, Kind::Guerrilla, State::Underground, 2)
    );
    let [base] = preview.placement_available_forces.as_slice() else {
        panic!("Expected a Base from Available Forces: {preview:?}");
    };
    assert_eq!((base.piece.kind, base.from, base.to), (Kind::Base, 3, 2));
    assert!(preview.control.is_empty());
    let payment = act(&mut session, action);
    let after = session.observe();
    let counts = |view: &cuba_libre_unfolded::Observation| {
        let space = view
            .spaces
            .iter()
            .find(|s| s.id == "camaguey-province")
            .unwrap();
        let count = |pieces: &[cuba_libre_unfolded::Group], kind| {
            pieces
                .iter()
                .filter(|p| p.faction == Directorio && p.kind == kind)
                .map(|p| p.count)
                .sum::<u8>()
        };
        let standing = view
            .standings
            .iter()
            .find(|s| s.faction == Directorio)
            .unwrap();
        assert_eq!(space.control(), Some(Directorio));
        (
            count(&space.pieces, Kind::Guerrilla),
            count(&view.available, Kind::Guerrilla),
            count(&space.pieces, Kind::Base),
            count(&view.available, Kind::Base),
            view.resources[Directorio.index()],
            standing.score,
        )
    };
    assert_eq!(counts(&before), (2, 11, 1, 3, 5, 2));
    assert_eq!(counts(&after), (0, 13, 2, 2, 4, 3));
    assert!(
        !after
            .choices
            .iter()
            .any(|c| c.space() == Some("camaguey-province"))
    );
    drop(session);
    let mut reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after);
    assert!(
        reopened
            .submit(payment.owner, payment.revision, &payment.id)
            .is_err()
    );
    assert_eq!(reopened.observe(), after);
}

#[test]
fn directorio_can_recruit_one_in_camaguey_after_declining_the_manifesto() {
    use Faction::Directorio;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("no-base.json");
    let mut session = open_manifesto(&path);
    for _ in Faction::ALL {
        act(&mut session, "manifesto:decline");
    }
    let menu = session.observe();
    act(&mut session, "directorio:rally");
    let before = session.observe();
    assert_eq!(before.resources, menu.resources);
    assert_eq!(before.spaces, menu.spaces);
    assert_eq!(before.available, menu.available);
    let camaguey = "camaguey-province";
    let province = before
        .spaces
        .iter()
        .find(|space| space.id == camaguey)
        .unwrap();
    assert_eq!(province.population, 1);
    assert_eq!(province.support, -1);
    assert!(
        !province
            .pieces
            .iter()
            .any(|piece| piece.faction == Directorio && piece.kind == Kind::Base)
    );
    let offers = before
        .choices
        .iter()
        .filter(|choice| choice.space() == Some(camaguey))
        .collect::<Vec<_>>();
    let [single] = offers.as_slice() else {
        panic!("Expected exactly one recruitment choice: {offers:?}")
    };
    assert!(single.supported);
    assert_eq!(single.action(), "paid-rally:camaguey-province:place:1");
    let preview = single.preview.as_ref().unwrap();
    let [change] = preview.placement_available_forces.as_slice() else {
        panic!("Expected a single placement: {preview:?}")
    };
    assert_eq!(
        (
            change.piece.state,
            change.piece.count,
            change.from,
            change.to
        ),
        (State::Underground, 1, 12, 11)
    );
    let checkpoint = std::fs::read(&path).unwrap();
    assert!(
        session
            .submit(Faction::M26, before.revision, &single.id)
            .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), checkpoint);
    assert_eq!(session.observe(), before);
    act(&mut session, single.action());
    let after = session.observe();
    let province = after
        .spaces
        .iter()
        .find(|space| space.id == camaguey)
        .unwrap();
    assert!(
        province
            .pieces
            .iter()
            .any(|piece| piece.faction == Directorio
                && piece.kind == Kind::Guerrilla
                && piece.state == State::Underground
                && piece.count == 2)
    );
    assert!(
        after
            .available
            .iter()
            .any(|piece| piece.faction == Directorio
                && piece.kind == Kind::Guerrilla
                && piece.count == 11)
    );
    assert_eq!(after.resources[Directorio.index()], 4);
    assert_eq!(after.manifesto, before.manifesto);
}

#[test]
fn an_unaffordable_paid_rally_can_resume_the_givers_request_and_recruit() {
    use Faction::{Directorio, Government};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rally-funding.json");
    let mut session = open_manifesto(&path);
    for action in [
        "transfer",
        "ask:2:5",
        "authorize:5",
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
    ] {
        act(&mut session, action);
    }

    let payment = "paid-rally:camaguey-province:place:2";
    let before = session.observe();
    assert_eq!(before.resources, [8, 5, 0, 16]);
    let unaffordable = before
        .choices
        .iter()
        .find(|c| c.action() == payment)
        .unwrap();
    assert!(!unaffordable.supported);
    let saved = std::fs::read(&path).unwrap();
    assert!(
        session
            .submit(Directorio, before.revision, &unaffordable.id)
            .is_err()
    );
    assert_eq!(session.observe(), before);
    assert_eq!(std::fs::read(&path).unwrap(), saved);
    assert_eq!(act(&mut session, "transfer").owner, Directorio);
    act(&mut session, "ask:0:1");
    let pending = session.observe();
    assert_eq!(pending.resources, before.resources);
    assert_eq!(pending.owner, Government);
    assert_eq!(pending.executing, Some(Directorio));
    let reply = format!("{}:authorize:2", pending.revision);
    assert!(
        session
            .submit(Directorio, pending.revision, &reply)
            .is_err()
    );
    assert_eq!(session.observe(), pending);

    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), pending);
    act(&mut session, "authorize:2");
    let funded = session.observe();
    assert_eq!(funded.owner, Directorio);
    assert_eq!(funded.resources, [6, 5, 2, 16]);
    // A transfer commits no Rally (R 1.5.1; owner's decision of 2026-12-10, #531).
    assert!(!funded.effected);
    assert!(
        funded
            .choices
            .iter()
            .any(|c| c.action() == payment && c.supported)
    );
    assert!(
        session
            .submit(Government, pending.revision, &reply)
            .is_err()
    );
    assert_eq!(session.observe(), funded);

    // A transfer is no Operation effect, so Finish still needs a paid space (#563);
    // Back keeps the transfer and charges nothing.
    let unpaid = dir.path().join("funded-unpaid.json");
    std::fs::copy(&path, &unpaid).unwrap();
    let mut departed = Session::open(&unpaid, None).unwrap();
    let finish = funded
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:finish")
        .unwrap();
    assert!(!finish.supported, "{}", finish.explanation);
    assert!(
        departed
            .submit(Directorio, funded.revision, &finish.id)
            .is_err()
    );
    assert_eq!(departed.observe(), funded);
    act(&mut departed, "back-to-choice");
    let result = departed.observe();
    assert_eq!(result.resources, funded.resources);
    assert!(result.paid_rally.is_none());
    assert!(result.eligibility.eligible[Directorio.index()]);

    act(&mut session, payment);
    let recruited = session.observe();
    assert_eq!(recruited.resources, [6, 5, 1, 16]);
    let province = recruited
        .spaces
        .iter()
        .find(|s| s.id == "camaguey-province")
        .unwrap();
    assert!(
        province
            .pieces
            .iter()
            .any(|piece| piece.faction == Directorio
                && piece.kind == Kind::Guerrilla
                && piece.state == State::Underground
                && piece.count == 4)
    );
    drop(session);
    assert_eq!(Session::open(&path, None).unwrap().observe(), recruited);
}

#[test]
fn paid_rally_withdrawal_keeps_committed_transfers_and_removal_refreshes_the_plan() {
    use Faction::{Directorio, Government};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rally-side-decisions.json");
    let mut session = open_manifesto(&path);
    for action in [
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
        "transfer",
        "ask:0:1",
        "wait",
        "reopen",
    ] {
        act(&mut session, action);
    }
    let pending = session.observe();
    assert_eq!(pending.resources, [8, 0, 5, 16]);
    assert_eq!(pending.owner, Government);
    assert_eq!(act(&mut session, "back-to-choice").owner, Directorio);
    let before = session.observe();
    assert!(before.paid_rally.is_none() && before.transfer.is_none());
    assert_eq!(before.resources, pending.resources);
    assert_eq!(before.spaces, pending.spaces);
    assert_eq!(before.manifesto, pending.manifesto);

    for action in [
        "directorio:rally",
        "transfer",
        "give:0:0",
        "transfer",
        "ask:0:1",
        "decline",
    ] {
        act(&mut session, action);
    }
    let after_decline = session.observe();
    assert!(
        after_decline
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice")
    );
    assert_eq!(after_decline.resources, before.resources);
    act(&mut session, "transfer");
    let selecting = session.observe();
    let error = session
        .submit(
            Directorio,
            selecting.revision,
            &format!("{}:give:0:6", selecting.revision),
        )
        .unwrap_err();
    assert!(
        error.to_string().contains("Directorio has 5 Resources"),
        "{error}"
    );
    assert_eq!(session.observe(), selecting);
    act(&mut session, "give:0:1");
    let given = session.observe();
    assert_eq!(given.resources, [9, 0, 4, 16]);
    // A transfer commits no Rally (R 1.5.1; owner's decision of 2026-12-10, #531):
    // going back is still offered, and the removal below commits it instead.
    assert!(!given.effected);
    assert!(given.choices.iter().any(|c| c.action() == "back-to-choice"));
    let before_removal = given;
    let payment = before_removal
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:camaguey-province:place:2")
        .unwrap();
    assert!(payment.supported);
    assert_eq!(act(&mut session, "remove").owner, Directorio);
    act(&mut session, "remove:camaguey-province:base:1");
    act(&mut session, "done-removal");
    assert!(session.observe().effected);
    act(&mut session, "transfer");
    act(&mut session, "ask:0:2");
    assert!(
        session
            .observe()
            .choices
            .iter()
            .all(|c| c.action() != "back-to-choice")
    );
    assert_eq!(act(&mut session, "withdraw-request").owner, Directorio);

    let after = session.observe();
    assert!(after.transfer.is_none());
    assert_eq!(after.resources, [9, 0, 4, 16]);
    let province = after
        .spaces
        .iter()
        .find(|s| s.id == "camaguey-province")
        .unwrap();
    assert_eq!(province.control(), Some(Directorio));
    assert_eq!(
        after
            .available
            .iter()
            .find(|p| p.faction == Directorio && p.kind == Kind::Base)
            .unwrap()
            .count,
        4
    );
    let choices = after
        .choices
        .iter()
        .filter(|c| c.space() == Some("camaguey-province"))
        .map(|c| c.action())
        .collect::<Vec<_>>();
    assert_eq!(
        choices,
        [
            "paid-rally:camaguey-province:place:1",
            "paid-rally:camaguey-province:base:2",
        ]
    );
    assert!(
        session
            .submit(Directorio, before_removal.revision, &payment.id)
            .unwrap_err()
            .to_string()
            .contains("Stale")
    );
    assert_eq!(session.observe(), after);
    let report = session.reports().pop().unwrap();
    assert!(report.headline.contains("Rally"), "{report:?}");
    let articles = serde_json::to_string(&report.articles).unwrap();
    assert!(
        articles.contains("Directorio withdraws 1 request"),
        "{articles}"
    );
    assert!(
        articles.contains("Directorio removes its own pieces"),
        "{articles}"
    );
    drop(session);
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after);
    assert_eq!(reopened.reports().last(), Some(&report));
}

/// Card 19's Directorio Rally cannot finish without a paid space: executing nothing in
/// any space is no Operation (R 2.3.4, 3.1, 4.1; owner's decision of 2026-12-11, #563,
/// replacing #285's zero-space policy). The refused Finish leaves the match, the save
/// and its previous record unchanged; Back returns to Directorio's choice, and a
/// paid Camagüey Province space that places nothing then finishes the card.
#[test]
fn directorio_cannot_finish_card_19_without_paying_for_a_space() {
    use Faction::{Directorio, Government, M26, Syndicate};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty-rally.json");
    let mut session = open_manifesto(&path);
    for action in [
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
    ] {
        act(&mut session, action);
    }
    let menu = session.observe();
    act(&mut session, "directorio:rally");
    let before = session.observe();
    let finish = before
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:finish")
        .unwrap();
    assert!(!finish.supported, "{}", finish.explanation);
    assert!(
        finish
            .explanation
            .starts_with("Pay for a space on the map before finishing Rally"),
        "{}",
        finish.explanation
    );
    assert_eq!(finish.remedies, ["Pay for one Rally space"]);
    let bytes = std::fs::read(&path).unwrap();
    let previous = std::fs::read(previous_path(&path)).ok();
    assert!(
        session
            .submit(Directorio, before.revision, &finish.id)
            .is_err()
    );
    assert_eq!(session.observe(), before);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(std::fs::read(previous_path(&path)).ok(), previous);

    act(&mut session, "back-to-choice");
    let returned = session.observe();
    assert_eq!(returned.resources, menu.resources);
    assert_eq!(returned.spaces, menu.spaces);
    let actions = |view: &cuba_libre_unfolded::Observation| {
        view.choices
            .iter()
            .map(|c| (c.action().to_owned(), c.supported))
            .collect::<Vec<_>>()
    };
    assert_eq!(actions(&returned), actions(&menu));

    act(&mut session, "directorio:rally");
    act(&mut session, "paid-rally:camaguey-province:place:0");
    let paid = session.observe();
    act(&mut session, "paid-rally:finish");
    let result = session.observe();
    assert_eq!(result.spaces, before.spaces);
    assert_eq!(
        result.resources[Directorio.index()],
        before.resources[Directorio.index()] - 1
    );
    assert_eq!(result.paid_rally.as_ref().unwrap().resolutions.len(), 1);
    assert_eq!((result.current_card, result.preview_card), (19, Some(20)));
    assert_eq!(result.executing, None);
    assert!(
        paid.choices
            .iter()
            .any(|c| c.action() == "paid-rally:finish" && c.supported)
    );
    let adjusted = result.eligibility.next_card.unwrap();
    for (faction, eligible) in [
        (Government, true),
        (M26, true),
        (Directorio, false),
        (Syndicate, true),
    ] {
        assert_eq!(adjusted[faction.index()].faction, faction);
        assert_eq!(adjusted[faction.index()].eligible, eligible);
    }
    let reports = session.reports();
    drop(session);
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), result);
    assert_eq!(resumed.reports(), reports);
}

#[test]
fn directorio_rallies_in_two_spaces_in_either_order_and_replays_the_result() {
    use Faction::Directorio;

    const PROVINCE: &str = "camaguey-province";
    const CITY: &str = "camaguey-city";
    let dir = tempfile::tempdir().unwrap();
    for order in [[PROVINCE, CITY], [CITY, PROVINCE]] {
        let path = dir.path().join(format!("rally-first-{}.json", order[0]));
        let mut session = open_manifesto(&path);
        for action in [
            "manifesto:decline",
            "manifesto:place:camaguey-province:guerrilla-base",
            "manifesto:decline",
            "manifesto:decline",
        ] {
            act(&mut session, action);
        }
        act(&mut session, "directorio:rally");
        let opening = session.observe();
        let reason = |view: &cuba_libre_unfolded::Observation, space: &str| {
            view.space_reasons
                .iter()
                .find(|entry| entry.space == space)
                .unwrap()
                .reason
                .clone()
        };
        for (space, explanation) in [
            ("havana", "Active Support blocks Rally."),
            ("sierra-maestra", "Active Opposition blocks Rally."),
            ("ec-las-villas-camaguey", "No Rally in economic centers."),
        ] {
            let refused = format!("{}:paid-rally:{space}:place:1", opening.revision);
            assert_eq!(reason(&opening, space), explanation);
            assert!(
                session
                    .submit(Directorio, opening.revision, &refused)
                    .is_err()
            );
            assert_eq!(session.observe(), opening);
        }
        for (space, support) in [(PROVINCE, -1), (CITY, 1), ("las-villas", 0)] {
            assert_eq!(
                opening
                    .spaces
                    .iter()
                    .find(|entry| entry.id == space)
                    .unwrap()
                    .support,
                support
            );
            assert!(
                opening
                    .choices
                    .iter()
                    .any(|choice| choice.space() == Some(space) && choice.supported)
            );
        }
        let pay = |space| format!("paid-rally:{space}:place:1");
        act(&mut session, &pay(order[0]));
        let middle = session.observe();
        assert_eq!(middle.resources[Directorio.index()], 4);
        assert_eq!(reason(&middle, order[0]), "Rally paid here (R 3.1).");
        drop(session);
        let mut session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), middle);
        let bytes = std::fs::read(&path).unwrap();
        let duplicate = format!("{}:{}", middle.revision, pay(order[0]));
        assert!(
            session
                .submit(Directorio, middle.revision, &duplicate)
                .is_err()
        );
        assert_eq!(session.observe(), middle);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        act(&mut session, &pay(order[1]));
        let paid = session.observe();
        assert_eq!(paid.resources[Directorio.index()], 3);
        assert_eq!(
            paid.paid_rally
                .as_ref()
                .unwrap()
                .resolutions
                .iter()
                .map(|step| step.space.as_str())
                .collect::<Vec<_>>(),
            order,
        );
        act(&mut session, "paid-rally:finish");
        let final_view = session.observe();
        assert_eq!(final_view.resources, paid.resources);
        assert_eq!(final_view.spaces, paid.spaces);
        assert_eq!(final_view.manifesto, opening.manifesto);
        assert_eq!(final_view.eligibility.eligible, [true, true, false, true]);
        let reports = session.reports();
        let report = reports.last().unwrap();
        assert!(report.complete);
        let articles = serde_json::to_string(&report.articles).unwrap();
        let names = order.map(|id| {
            if id == PROVINCE {
                "Camagüey Province"
            } else {
                "Camagüey City"
            }
        });
        assert!(articles.find(names[0]).unwrap() < articles.find(names[1]).unwrap());
        drop(session);
        let resumed = Session::open(&path, None).unwrap();
        assert_eq!(resumed.observe(), final_view);
        assert_eq!(resumed.reports(), reports);
    }
}

#[test]
fn the_twelve_preserves_the_played_havana_board_and_reopens_at_the_action_choice() {
    use Faction::{Directorio, Government, M26, Syndicate};

    let dir = tempfile::tempdir().unwrap();
    for paid in [false, true] {
        let path = dir.path().join(format!("the-twelve-{paid}.json"));
        let mut session = open_manifesto(&path);
        for action in [
            "manifesto:decline",
            "manifesto:place:camaguey-province:guerrilla-base",
            "manifesto:place:havana:guerrilla-guerrilla",
            "manifesto:decline",
            "directorio:rally",
        ] {
            act(&mut session, action);
        }
        // Finish needs a paid space (#563); paying for no piece keeps Havana's lead.
        act(
            &mut session,
            if paid {
                "paid-rally:camaguey-province:place:2"
            } else {
                "paid-rally:camaguey-province:place:0"
            },
        );
        session
            .publish_as_human(M26, session.observe().revision, 19, "From the Sierra.")
            .unwrap();
        act(&mut session, "paid-rally:finish");
        let finished = session.observe();
        let reports = session.reports();
        assert_eq!(finished.current_card, 19);
        let turn = finished
            .choices
            .iter()
            .find(|choice| choice.turns_the_card())
            .unwrap();
        assert_eq!(turn.label, "Advance to The Twelve");
        assert!(session.submit(M26, finished.revision, &turn.id).is_err());
        assert_eq!(session.observe(), finished);

        act(&mut session, "advance-card");
        let opening = session.observe();
        assert_eq!(opening.revision, finished.revision + 1);
        assert_eq!((opening.current_card, opening.preview_card), (20, Some(21)));
        assert_eq!(
            (opening.played_cards.len() + 1, opening.draw_count),
            (21, 31)
        );
        assert_eq!(opening.cards.current.title, "The Twelve");
        assert_eq!(opening.cards.preview.as_ref().unwrap().title, "Fangio");
        assert_eq!(
            opening.cards.preview.as_ref().unwrap().order,
            [M26, Syndicate, Government, Directorio]
        );
        assert_eq!(opening.eligibility.eligible, [true, true, false, true]);
        assert_eq!(opening.eligibility.first, M26);
        assert_eq!(opening.eligibility.second, Some(Syndicate));
        assert_eq!(opening.owner, M26);
        // Living Rules §§2.3.3–2.3.4, 3.3.1–3.3.4 and 4.3.1–4.3.3 establish 26July's
        // ordered 1st Eligible Operation/Special Activity pairings on card 20. A Special
        // Activity waits for its Operation. Terror needs an Underground 26July Guerrilla
        // (R 3.3.4), and card 17's shaded Event left none.
        let rev = opening.revision;
        let listed: Vec<_> = opening
            .choices
            .iter()
            .map(|c| (c.id.as_str(), c.supported, c.accompanies.as_deref()))
            .collect();
        let expected_ids = [
            (format!("{rev}:pass"), true, None),
            (format!("{rev}:event:unshaded"), false, None),
            (format!("{rev}:event:shaded"), true, None),
            (format!("{rev}:rally"), true, None),
            (
                format!("{rev}:rally:infiltrate"),
                false,
                Some(format!("{rev}:rally")),
            ),
            (format!("{rev}:march"), true, None),
            (
                format!("{rev}:march:infiltrate"),
                false,
                Some(format!("{rev}:march")),
            ),
            (format!("{rev}:attack"), true, None),
            (
                format!("{rev}:attack:ambush"),
                false,
                Some(format!("{rev}:attack")),
            ),
            (format!("{rev}:terror"), false, None),
            (
                format!("{rev}:terror:kidnap"),
                false,
                Some(format!("{rev}:terror")),
            ),
        ];
        let expected: Vec<_> = expected_ids
            .iter()
            .map(|(id, supported, accompanies)| (id.as_str(), *supported, accompanies.as_deref()))
            .collect();
        assert_eq!(listed, expected);
        assert!(opening.choices.iter().all(|c| c.owner == M26));
        let choice = |action: &str| {
            opening
                .choices
                .iter()
                .find(|c| c.action() == action)
                .unwrap()
        };
        assert!(
            choice("terror")
                .explanation
                .contains("Underground 26July Guerrilla")
        );
        let shaded = choice("event:shaded");
        if paid {
            assert!(
                shaded
                    .explanation
                    .contains("Havana and Camagüey Province are tied for the most Guerrillas, 4 each, so the Event removes 2."),
                "{}",
                shaded.explanation
            );
        } else {
            assert!(
                shaded
                    .explanation
                    .contains("Havana has the most Guerrillas, 4, so the Event removes 2."),
                "{}",
                shaded.explanation
            );
        }
        for action in ["event:unshaded", "terror", "terror:kidnap"] {
            assert!(
                session
                    .submit(M26, rev, &format!("{rev}:{action}"))
                    .is_err(),
                "card 20 accepted unsupported {action}"
            );
            assert_eq!(session.observe(), opening);
        }
        assert_eq!(opening.action, ActionChoice::Open);
        assert_eq!(opening.executing, None);
        assert_eq!(opening.spaces, finished.spaces);
        assert_eq!(opening.available, finished.available);
        assert_eq!(opening.resources, finished.resources);
        assert_eq!(opening.standings, finished.standings);
        assert_eq!(session.reports(), reports);
        assert_eq!(session.proclamations()[0].card, 19);
        session
            .publish_as_human(M26, opening.revision, 20, "From the new card.")
            .unwrap();
        assert!(
            session
                .publish_as_human(M26, opening.revision, 20, "Again.")
                .is_err()
        );
        assert!(
            serde_json::to_value(&opening)
                .unwrap()
                .get("draw_deck")
                .is_none()
        );
        let main = std::fs::read(&path).unwrap();
        let previous = std::fs::read(previous_path(&path)).unwrap();
        for (revision, id) in [
            (finished.revision, turn.id.clone()),
            (
                opening.revision,
                format!("{}:advance-card", opening.revision),
            ),
        ] {
            assert!(session.submit(Directorio, revision, &id).is_err());
            assert_eq!(session.observe(), opening);
            assert_eq!(std::fs::read(&path).unwrap(), main);
            assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
        }
        drop(session);
        let resumed = Session::open(&path, None).unwrap();
        assert_eq!(resumed.observe(), opening);
        assert_eq!(resumed.reports(), reports);
        assert_eq!(resumed.proclamations().len(), 2);
    }
}

/// The played Havana tie (#300), [`crate::routes::HAVANA_TIE`], whose first 12 decisions
/// are [`open_manifesto`]'s.
pub(super) fn havana_tie(path: &Path) -> Session {
    let mut session = open_manifesto(path);
    for action in &HAVANA_TIE_DECISIONS[12..] {
        act(&mut session, action);
    }
    session
}

pub(super) use crate::routes::SPLIT;

#[test]
fn the_havana_tie_routes_open_on_the_kidnap_seed() {
    // `routes.rs` names nothing from its includer, so it states the seed as a literal.
    assert_eq!(crate::routes::KIDNAP_ROLLS_1, Session::KIDNAP_ROLLS_1);
}
/// After [`havana_tie`], the played holder route (spec #343): The Twelve returns `mix`,
/// Syndicate pays for Las Villas, places Profit's Cash under its Guerrilla in Havana,
/// then manages its own pieces.
pub(super) fn holder_route(mix: &str) -> [&str; 8] {
    [
        "event:shaded",
        mix,
        "syndicate:construct",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
        "remove",
    ]
}
pub(super) const TWO_DIRECTORIO: &str = "the-twelve:remove:havana:directorio-underground-2";
/// Syndicate's options as 2nd Eligible after The Twelve (#344).
pub(super) const SYNDICATE_CARD_20: [&str; 8] = [
    "syndicate:pass",
    "syndicate:rally",
    "syndicate:march",
    "syndicate:terror",
    "syndicate:construct",
    "syndicate:profit",
    "syndicate:muscle",
    "syndicate:bribe",
];

pub(super) fn guerrillas_of(
    view: &cuba_libre_unfolded::Observation,
    space: &str,
) -> Vec<(Faction, State, u8)> {
    view.spaces
        .iter()
        .find(|s| s.id == space)
        .unwrap()
        .pieces
        .iter()
        .filter(|p| p.kind == Kind::Guerrilla)
        .map(|p| (p.faction, p.state, p.count))
        .collect()
}

pub(super) fn available_guerrillas(
    view: &cuba_libre_unfolded::Observation,
    faction: Faction,
) -> u8 {
    view.available
        .iter()
        .filter(|g| g.faction == faction && g.kind == Kind::Guerrilla)
        .map(|g| g.count)
        .sum()
}

#[test]
fn the_twelve_shaded_event_offers_the_havana_tie_and_commits_the_split_once() {
    use Faction::{Directorio, Government, M26, Syndicate};
    use cuba_libre_unfolded::faction_seats::Stands;
    use cuba_libre_unfolded::reports::Action;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("the-twelve-tie.json");
    let mut session = havana_tie(&path);
    let opening = session.observe();
    // The played position: four in each, every other space fewer.
    assert_eq!(
        guerrillas_of(&opening, "havana"),
        [
            (Directorio, State::Underground, 2),
            (Syndicate, State::Underground, 2)
        ]
    );
    assert_eq!(
        guerrillas_of(&opening, "camaguey-province"),
        [(Directorio, State::Underground, 4)]
    );
    for space in &opening.spaces {
        if !matches!(space.id.as_str(), "havana" | "camaguey-province") {
            let here: u8 = guerrillas_of(&opening, &space.id).iter().map(|g| g.2).sum();
            assert!(here < 4, "{} has {here}", space.id);
        }
    }
    let selection = opening
        .choices
        .iter()
        .find(|c| c.action() == "event:shaded")
        .unwrap();
    assert!(selection.supported, "{}", selection.explanation);
    assert!(selection.explanation.contains(
        "Havana and Camagüey Province are tied for the most Guerrillas, 4 each, so the Event removes 2."
    ));

    act(&mut session, "event:shaded");
    let open = session.observe();
    assert_eq!((open.owner, open.executing), (M26, Some(M26)));
    let event = open.the_twelve.as_ref().unwrap();
    assert_eq!(
        event
            .targets
            .iter()
            .map(|t| (t.space.as_str(), t.guerrillas, t.quota))
            .collect::<Vec<_>>(),
        [("havana", 4, 2), ("camaguey-province", 4, 2)]
    );
    let offered: Vec<&str> = open.choices.iter().map(|c| c.action()).collect();
    assert_eq!(
        offered,
        [
            TWO_DIRECTORIO,
            SPLIT,
            "the-twelve:remove:havana:syndicate-underground-2",
            "the-twelve:remove:camaguey-province:directorio-underground-2",
            // 26July's side decisions while it executes the Event (#302).
            "transfer",
            "remove",
        ]
    );
    assert!(open.choices.iter().all(|c| c.supported && c.owner == M26));
    let reason = |space: &str| {
        open.space_reasons
            .iter()
            .find(|r| r.space == space)
            .unwrap()
            .reason
            .clone()
    };
    assert_eq!(reason("havana"), "Tied for most: 4 · remove 2");
    assert_eq!(reason("santiago"), "2 Guerrillas · fewer than 4");

    // The two Havana outcomes, as the authority previews them.
    let preview = |action: &str| {
        open.choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap()
            .preview
            .clone()
            .unwrap()
    };
    let split = preview(SPLIT);
    assert_eq!(
        split
            .removed
            .iter()
            .map(|r| (r.space.as_str(), r.faction, r.state, r.count))
            .collect::<Vec<_>>(),
        [
            ("havana", Directorio, State::Underground, 1),
            ("havana", Syndicate, State::Underground, 1)
        ]
    );
    assert!(split.control.is_empty());
    assert_eq!(split.next.as_ref().unwrap().faction, Syndicate);
    assert_eq!(split.records, Some(cuba_libre_unfolded::SequenceBox::Event));
    let two = preview(TWO_DIRECTORIO);
    assert_eq!(
        two.removed
            .iter()
            .map(|r| (r.faction, r.count))
            .collect::<Vec<_>>(),
        [(Directorio, 2)]
    );

    // Refusals leave the match and its save as they were.
    let main = std::fs::read(&path).unwrap();
    for (owner, id) in [
        (
            M26,
            format!(
                "{}:the-twelve:remove:havana:directorio-underground-1",
                open.revision
            ),
        ),
        (
            M26,
            format!(
                "{}:the-twelve:remove:santiago:26july-active-1",
                open.revision
            ),
        ),
        (Syndicate, format!("{}:{SPLIT}", open.revision)),
        (Government, format!("{}:{SPLIT}", open.revision)),
    ] {
        assert!(session.submit(owner, open.revision, &id).is_err(), "{id}");
        assert_eq!(session.observe(), open);
        assert_eq!(std::fs::read(&path).unwrap(), main);
    }

    let committed = act(&mut session, SPLIT);
    let after = session.observe();
    assert_eq!(after.revision, open.revision + 1);
    assert_eq!(
        guerrillas_of(&after, "havana"),
        [
            (Directorio, State::Underground, 1),
            (Syndicate, State::Underground, 1)
        ]
    );
    assert_eq!(
        guerrillas_of(&after, "camaguey-province"),
        [(Directorio, State::Underground, 4)]
    );
    let havana = after.spaces.iter().find(|s| s.id == "havana").unwrap();
    assert_eq!(havana.control(), Some(Government));
    assert_eq!(
        available_guerrillas(&after, Directorio),
        available_guerrillas(&opening, Directorio) + 1
    );
    assert_eq!(
        available_guerrillas(&after, Syndicate),
        available_guerrillas(&opening, Syndicate) + 1
    );
    assert_eq!(after.resources, opening.resources);
    assert_eq!(after.standings, opening.standings);
    assert_eq!(
        after
            .the_twelve
            .as_ref()
            .unwrap()
            .removal
            .as_ref()
            .unwrap()
            .space
            .as_deref(),
        Some("havana")
    );
    // Syndicate's 2nd Eligible decision (#344); card 20 Eligibility waits for its
    // adjustment.
    assert_eq!(after.owner, Syndicate);
    assert_eq!(after.executing, None);
    assert_eq!(after.eligibility.eligible, opening.eligibility.eligible);
    assert_eq!(after.eligibility.next_card, None);
    assert_eq!(
        after.eligibility.m26_box,
        Some(cuba_libre_unfolded::SequenceBox::Event)
    );
    assert_eq!(after.next.as_ref().unwrap().faction, Syndicate);
    assert_eq!(
        after.choices.iter().map(|c| c.action()).collect::<Vec<_>>(),
        SYNDICATE_CARD_20
    );
    assert!(after.choices.iter().all(|c| c.owner == Syndicate
        && c.supported
            == matches!(
                c.action(),
                "syndicate:pass"
                    | "syndicate:rally"
                    | "syndicate:march"
                    | "syndicate:terror"
                    | "syndicate:construct"
            )));
    assert_eq!(Stands::of(session.game()), Stands::Open);
    let report = session.reports().into_iter().last().unwrap();
    assert_eq!((report.faction, report.action), (M26, Action::EventShaded));
    assert!(report.complete);
    let article = report
        .articles
        .iter()
        .find(|a| a.title == "The Twelve in Havana")
        .unwrap();
    assert_eq!(
        article.lines,
        [
            "Directorio: 1 Underground Guerrilla returns to Available Forces.",
            "Syndicate: 1 Underground Guerrilla returns to Available Forces."
        ]
    );

    // A repeated commit is stale and changes nothing.
    let main = std::fs::read(&path).unwrap();
    assert!(
        session
            .submit(committed.owner, committed.revision, &committed.id)
            .is_err()
    );
    assert_eq!(session.observe(), after);
    assert_eq!(std::fs::read(&path).unwrap(), main);
    let reports = session.reports();
    drop(session);
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), after);
    assert_eq!(resumed.reports(), reports);
}

#[test]
fn the_twelve_returning_two_directorio_keeps_both_syndicate_guerrillas_and_survives_restart() {
    use Faction::{Directorio, Syndicate};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("the-twelve-directorio.json");
    let mut session = havana_tie(&path);
    let opening = session.observe();
    act(&mut session, "event:shaded");
    let open = session.observe();
    // The open Event is stored: a restart offers the same mixes at the same revision.
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), open);
    act(&mut session, TWO_DIRECTORIO);
    let after = session.observe();
    assert_eq!(
        guerrillas_of(&after, "havana"),
        [(Syndicate, State::Underground, 2)]
    );
    assert_eq!(
        available_guerrillas(&after, Directorio),
        available_guerrillas(&opening, Directorio) + 2
    );
    assert_eq!(
        available_guerrillas(&after, Syndicate),
        available_guerrillas(&opening, Syndicate)
    );
    let havana = after.spaces.iter().find(|s| s.id == "havana").unwrap();
    assert_eq!(havana.control(), Some(Faction::Government));
    drop(session);
    assert_eq!(Session::open(&path, None).unwrap().observe(), after);
}

/// Reaches card 20 from the ordinary opening through the given Manifesto placements
/// (26July, Directorio, Syndicate, Government) and a Directorio Rally that leaves the
/// board as it was: positions reached by play (#301). Finish needs a paid space (#563),
/// so Directorio pays for Matanzas and returns the Guerrilla it placed (R 1.4.1).
/// A paid Rally space whose Guerrilla Directorio returns, so the board is as it was:
/// Finish needs a paid space (#563), and the voluntary removal is R 1.4.1.
const PLACE_AND_RETURN: [&str; 4] = [
    "paid-rally:matanzas:place:1",
    "remove",
    "remove:matanzas:underground:1",
    "done-removal",
];

fn played_twelve(path: &Path, placements: [&str; 4]) -> Session {
    let mut session = open_manifesto(path);
    for action in placements
        .into_iter()
        .chain(["directorio:rally"])
        .chain(PLACE_AND_RETURN)
        .chain(["paid-rally:finish", "advance-card"])
    {
        act(&mut session, action);
    }
    assert_eq!(session.observe().current_card, 20);
    session
}

/// The Event's own choices, without 26July's side decisions (#302).
fn offered(view: &cuba_libre_unfolded::Observation) -> Vec<&str> {
    view.choices
        .iter()
        .map(|c| c.action())
        .filter(|action| action.starts_with("the-twelve:"))
        .collect()
}

fn control_of(view: &cuba_libre_unfolded::Observation, space: &str) -> Option<Faction> {
    view.spaces
        .iter()
        .find(|s| s.id == space)
        .unwrap()
        .control()
}

/// Played: 26July's Manifesto puts two Underground Guerrillas beside its two Active
/// ones in Santiago de Cuba, and Syndicate's two join Directorio's two in Havana: a
/// tie at four, quota two. In Santiago 26July's four outnumber Government's three
/// cubes (8 > 7), so returning any two of its own leaves 2 against 3 and Government
/// takes Control (6 > 5). Every Havana mix keeps Government Control (20 > 13), and
/// no standing moves: Government's counts Support, 26July's Opposition and Bases.
#[test]
fn the_twelve_tie_changes_control_only_in_the_space_chosen() {
    use Faction::{Government, M26};
    use cuba_libre_unfolded::reports::Action;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("the-twelve-santiago.json");
    let mut session = played_twelve(
        &path,
        [
            "manifesto:place:santiago:guerrilla-guerrilla",
            "manifesto:decline",
            "manifesto:place:havana:guerrilla-guerrilla",
            "manifesto:decline",
        ],
    );
    let opening = session.observe();
    assert_eq!(
        guerrillas_of(&opening, "santiago"),
        [(M26, State::Active, 2), (M26, State::Underground, 2)]
    );
    assert_eq!(control_of(&opening, "santiago"), Some(M26));
    act(&mut session, "event:shaded");
    let open = session.observe();
    let targets: Vec<_> = open
        .the_twelve
        .as_ref()
        .unwrap()
        .targets
        .iter()
        .map(|t| (t.space.as_str(), t.guerrillas, t.quota))
        .collect();
    assert_eq!(targets, [("havana", 4, 2), ("santiago", 4, 2)]);
    // Independently: Havana's 2 + 2 Underground give 2/0, 1/1, 0/2; Santiago's
    // 2 Underground and 2 Active give the same three, 26July's own.
    assert_eq!(
        offered(&open),
        [
            "the-twelve:remove:havana:directorio-underground-2",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            "the-twelve:remove:havana:syndicate-underground-2",
            "the-twelve:remove:santiago:26july-underground-2",
            "the-twelve:remove:santiago:26july-underground-1,26july-active-1",
            "the-twelve:remove:santiago:26july-active-2",
        ]
    );
    for choice in open
        .choices
        .iter()
        .filter(|c| c.action().starts_with("the-twelve:"))
    {
        let preview = choice.preview.as_ref().unwrap();
        assert!(preview.standings.is_empty(), "{}", choice.id);
        let flips: Vec<_> = preview
            .control
            .iter()
            .map(|c| (c.space.as_str(), c.from, c.to))
            .collect();
        if choice.action().contains(":santiago:") {
            assert_eq!(flips, [("santiago", Some(M26), Some(Government))]);
        } else {
            assert_eq!(flips, []);
        }
    }
    let available = available_guerrillas(&open, M26);
    act(&mut session, "the-twelve:remove:santiago:26july-active-2");
    let after = session.observe();
    assert_eq!(
        guerrillas_of(&after, "santiago"),
        [(M26, State::Underground, 2)]
    );
    assert_eq!(
        guerrillas_of(&after, "havana"),
        guerrillas_of(&open, "havana")
    );
    assert_eq!(available_guerrillas(&after, M26), available + 2);
    assert_eq!(control_of(&after, "santiago"), Some(Government));
    assert_eq!(control_of(&after, "havana"), Some(Government));
    assert_eq!(after.standings, open.standings);
    let report = session.reports().into_iter().last().unwrap();
    assert_eq!((report.faction, report.action), (M26, Action::EventShaded));
    let article = report
        .articles
        .iter()
        .find(|a| a.title == "The Twelve in Santiago de Cuba")
        .unwrap();
    assert_eq!(
        article.lines,
        ["26July: 2 Active Guerrillas return to Available Forces."]
    );
    drop(session);
    assert_eq!(Session::open(&path, None).unwrap().observe(), after);
}

/// Played: 26July's Manifesto adds two Underground Guerrillas to its Active one in
/// Oriente and Directorio's adds two to its one in Camagüey Province: a tie at three,
/// an odd total, so each returns two. Oriente's 1 Active and 2 Underground give two
/// mixes, 26July's own; the province gives one.
#[test]
fn the_twelve_odd_tie_returns_two_of_three() {
    use Faction::{Directorio, M26};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("the-twelve-oriente.json");
    let mut session = played_twelve(
        &path,
        [
            "manifesto:place:oriente:guerrilla-guerrilla",
            "manifesto:place:camaguey-province:guerrilla-guerrilla",
            "manifesto:decline",
            "manifesto:decline",
        ],
    );
    let opening = session.observe();
    let selection = opening
        .choices
        .iter()
        .find(|c| c.action() == "event:shaded")
        .unwrap();
    assert!(selection.explanation.contains(
        "Camagüey Province and Oriente are tied for the most Guerrillas, 3 each, so the Event removes 2."
    ));
    act(&mut session, "event:shaded");
    let open = session.observe();
    assert_eq!(
        offered(&open),
        [
            "the-twelve:remove:camaguey-province:directorio-underground-2",
            "the-twelve:remove:oriente:26july-underground-2",
            "the-twelve:remove:oriente:26july-underground-1,26july-active-1",
        ]
    );
    let (m26, directorio) = (
        available_guerrillas(&open, M26),
        available_guerrillas(&open, Directorio),
    );
    act(
        &mut session,
        "the-twelve:remove:oriente:26july-underground-1,26july-active-1",
    );
    let after = session.observe();
    assert_eq!(
        guerrillas_of(&after, "oriente"),
        [(M26, State::Underground, 1)]
    );
    assert_eq!(
        guerrillas_of(&after, "camaguey-province"),
        [(Directorio, State::Underground, 3)]
    );
    assert_eq!(available_guerrillas(&after, M26), m26 + 2);
    assert_eq!(available_guerrillas(&after, Directorio), directorio);
    assert_eq!(control_of(&after, "oriente"), Some(M26));
    assert_eq!(after.standings, open.standings);
}

/// Played: only 26July places, in Santiago de Cuba, so its four Guerrillas are the
/// sole maximum: "has the most", quota two, and the other spaces are not targets.
#[test]
fn the_twelve_sole_maximum_is_the_only_target() {
    use Faction::M26;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("the-twelve-sole.json");
    let mut session = played_twelve(
        &path,
        [
            "manifesto:place:santiago:guerrilla-guerrilla",
            "manifesto:decline",
            "manifesto:decline",
            "manifesto:decline",
        ],
    );
    let opening = session.observe();
    let selection = opening
        .choices
        .iter()
        .find(|c| c.action() == "event:shaded")
        .unwrap();
    assert!(
        selection
            .explanation
            .contains("Santiago de Cuba has the most Guerrillas, 4, so the Event removes 2.")
    );
    act(&mut session, "event:shaded");
    let open = session.observe();
    let mixes: Vec<_> = open
        .choices
        .iter()
        .filter(|c| c.action().starts_with("the-twelve:"))
        .collect();
    assert!(
        mixes
            .iter()
            .all(|c| c.site.as_ref().is_some_and(|s| s.space == "santiago"))
    );
    assert_eq!(mixes.len(), 3);
    let reason = |id: &str| {
        open.space_reasons
            .iter()
            .find(|s| s.space == id)
            .map(|s| s.reason.clone())
    };
    assert_eq!(
        reason("santiago").as_deref(),
        Some("Most Guerrillas: 4 · remove 2")
    );
    assert_eq!(
        reason("havana").as_deref(),
        Some("2 Guerrillas · fewer than 4")
    );
    let refused = format!(
        "{}:the-twelve:remove:havana:directorio-underground-2",
        open.revision
    );
    assert!(session.submit(M26, open.revision, &refused).is_err());
    assert_eq!(session.observe(), open);
    act(
        &mut session,
        "the-twelve:remove:santiago:26july-underground-1,26july-active-1",
    );
    let after = session.observe();
    assert_eq!(
        guerrillas_of(&after, "santiago"),
        [(M26, State::Active, 1), (M26, State::Underground, 1)]
    );
    assert_eq!(control_of(&after, "santiago"), Some(Faction::Government));
}

/// Played (exact review of #301): Directorio's Manifesto adds a Base and a Guerrilla
/// to its two in Havana and Syndicate's adds two, the placements
/// `tests/native/force_travel.rs` plays at the table, so Havana alone has five, all
/// Underground. Half of five, rounded up, is three: Directorio's three or two of them
/// with one Syndicate, or one with both Syndicate. Government's 10 cubes outnumber
/// Directorio's 3 Guerrillas and Base with Syndicate's 2 and its Casino (7), and
/// still do once three return, so no Control and no standing moves.
#[test]
fn the_twelve_sole_five_in_havana_returns_three() {
    use Faction::{Directorio, Government, Syndicate};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("the-twelve-five.json");
    let mut session = played_twelve(
        &path,
        [
            "manifesto:decline",
            "manifesto:place:havana:guerrilla-base",
            "manifesto:place:havana:guerrilla-guerrilla",
            "manifesto:decline",
        ],
    );
    let opening = session.observe();
    assert_eq!(
        guerrillas_of(&opening, "havana"),
        [
            (Directorio, State::Underground, 3),
            (Syndicate, State::Underground, 2)
        ]
    );
    assert_eq!(control_of(&opening, "havana"), Some(Government));
    let selection = opening
        .choices
        .iter()
        .find(|c| c.action() == "event:shaded")
        .unwrap();
    assert!(
        selection
            .explanation
            .contains("Havana has the most Guerrillas, 5, so the Event removes 3."),
        "{}",
        selection.explanation
    );
    act(&mut session, "event:shaded");
    let open = session.observe();
    let targets: Vec<_> = open
        .the_twelve
        .as_ref()
        .unwrap()
        .targets
        .iter()
        .map(|t| (t.space.as_str(), t.guerrillas, t.quota))
        .collect();
    assert_eq!(targets, [("havana", 5, 3)]);
    assert_eq!(
        offered(&open),
        [
            "the-twelve:remove:havana:directorio-underground-3",
            "the-twelve:remove:havana:directorio-underground-2,syndicate-underground-1",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-2",
        ]
    );
    for choice in open
        .choices
        .iter()
        .filter(|c| c.action().starts_with("the-twelve:"))
    {
        let preview = choice.preview.as_ref().unwrap();
        assert!(preview.control.is_empty(), "{}", choice.id);
        assert!(preview.standings.is_empty(), "{}", choice.id);
    }
    let reason = open
        .space_reasons
        .iter()
        .find(|s| s.space == "havana")
        .unwrap();
    assert_eq!(reason.reason, "Most Guerrillas: 5 · remove 3");
    let (directorio, syndicate) = (
        available_guerrillas(&open, Directorio),
        available_guerrillas(&open, Syndicate),
    );
    act(
        &mut session,
        "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-2",
    );
    let after = session.observe();
    assert_eq!(
        guerrillas_of(&after, "havana"),
        [(Directorio, State::Underground, 2)]
    );
    assert_eq!(available_guerrillas(&after, Directorio), directorio + 1);
    assert_eq!(available_guerrillas(&after, Syndicate), syndicate + 2);
    assert_eq!(control_of(&after, "havana"), Some(Government));
    assert_eq!(after.standings, open.standings);
    assert_eq!(after.owner, Syndicate);
}

/// Played (exact review of #301): 26July returns its own three Guerrillas during the
/// Manifesto it executes (R 1.4.1), every faction declines to place, and Directorio
/// returns its own three during its Rally and pays for no space. Card 20 opens with
/// no Guerrilla on the map, so the shaded Event is selected with nothing to remove
/// and resolves at zero (R 5.1.3; local policy, #301).
#[test]
fn the_twelve_is_selected_with_no_guerrilla_on_the_map() {
    use Faction::{M26, Syndicate};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("the-twelve-none-at-selection.json");
    let mut session = open_manifesto(&path);
    for action in [
        "remove",
        "remove:santiago:active:2",
        "remove:oriente:active:1",
        "done-removal",
        "manifesto:decline",
        "manifesto:decline",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
        "remove",
        "remove:havana:underground:2",
        "remove:camaguey-province:underground:1",
        "done-removal",
        "paid-rally:matanzas:place:1",
        "remove",
        "remove:matanzas:underground:1",
        "done-removal",
        "paid-rally:finish",
        "advance-card",
    ] {
        act(&mut session, action);
    }
    let opening = session.observe();
    assert_eq!(opening.current_card, 20);
    assert!(
        opening
            .spaces
            .iter()
            .all(|s| s.pieces.iter().all(|p| p.kind != Kind::Guerrilla))
    );
    let selection = opening
        .choices
        .iter()
        .find(|c| c.action() == "event:shaded")
        .unwrap();
    assert!(selection.supported);
    assert!(
        selection.explanation.contains(
            "No Guerrilla is on the map, so the Event removes none and needs no space (local policy, #301; R 5.1.3)."
        ),
        "{}",
        selection.explanation
    );
    act(&mut session, "event:shaded");
    let open = session.observe();
    assert!(open.the_twelve.as_ref().unwrap().targets.is_empty());
    assert_eq!(offered(&open), ["the-twelve:remove-none"]);
    let none = open
        .choices
        .iter()
        .find(|c| c.action() == "the-twelve:remove-none")
        .unwrap();
    assert!(
        none.explanation
            .contains("The Event returns no piece (local policy, #301; R 5.1.3)."),
        "{}",
        none.explanation
    );
    act(&mut session, "the-twelve:remove-none");
    let after = session.observe();
    assert_eq!(after.spaces, open.spaces);
    assert_eq!(after.owner, Syndicate);
    let report = session.reports().into_iter().last().unwrap();
    assert_eq!(report.faction, M26);
    let article = report
        .articles
        .iter()
        .find(|a| a.title == "The Twelve")
        .unwrap();
    assert_eq!(
        article.lines,
        ["No Guerrilla was on the map, so none returned (local policy, #301; R 5.1.3)."]
    );
}

/// Played (#301, review finding C2 on #302's merge): every faction declines the
/// Manifesto; during its Rally Directorio returns its own three Guerrillas and pays
/// for no space; on card 20 26July selects the shaded Event and returns its own last
/// three. No Guerrilla is left, so no space has the most: the Event resolves at zero
/// (R 5.1.3) without a space, Syndicate is 2nd Eligible, and a reopen restores it.
#[test]
fn the_twelve_resolves_at_zero_after_26july_returns_the_last_guerrillas() {
    use Faction::{M26, Syndicate};
    use cuba_libre_unfolded::reports::Action;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("the-twelve-zero.json");
    let mut session = open_manifesto(&path);
    for action in [
        "manifesto:decline",
        "manifesto:decline",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
        "remove",
        "remove:havana:underground:2",
        "remove:camaguey-province:underground:1",
        "done-removal",
        "paid-rally:matanzas:place:1",
        "remove",
        "remove:matanzas:underground:1",
        "done-removal",
        "paid-rally:finish",
        "advance-card",
    ] {
        act(&mut session, action);
    }
    let opening = session.observe();
    assert_eq!(opening.current_card, 20);
    let every_guerrilla =
        |view: &cuba_libre_unfolded::Observation| -> Vec<(String, Faction, State, u8)> {
            view.spaces
                .iter()
                .flat_map(|s| s.pieces.iter().map(move |p| (s, p)))
                .filter(|(_, p)| p.kind == Kind::Guerrilla)
                .map(|(s, p)| (s.id.clone(), p.faction, p.state, p.count))
                .collect()
        };
    assert_eq!(
        every_guerrilla(&opening),
        [
            ("santiago".to_owned(), M26, State::Active, 2),
            ("oriente".to_owned(), M26, State::Active, 1),
        ]
    );
    act(&mut session, "event:shaded");
    let open = session.observe();
    assert_eq!(
        offered(&open),
        // Santiago alone has the most, 2: half, rounded up, is 1.
        ["the-twelve:remove:santiago:26july-active-1"]
    );
    let available = available_guerrillas(&open, M26);
    for action in [
        "remove",
        "remove:santiago:active:2",
        "remove:oriente:active:1",
        "done-removal",
    ] {
        act(&mut session, action);
    }
    let empty = session.observe();
    assert!(every_guerrilla(&empty).is_empty());
    assert_eq!((empty.owner, empty.executing), (M26, Some(M26)));
    assert!(empty.the_twelve.as_ref().unwrap().targets.is_empty());
    assert_eq!(offered(&empty), ["the-twelve:remove-none"]);
    assert_eq!(available_guerrillas(&empty, M26), available + 3);
    act(&mut session, "the-twelve:remove-none");
    let after = session.observe();
    assert_eq!(after.spaces, empty.spaces);
    assert_eq!(after.available, empty.available);
    let removal = after.the_twelve.as_ref().unwrap().removal.as_ref().unwrap();
    assert_eq!((removal.space.as_deref(), removal.pieces.len()), (None, 0));
    assert_eq!(after.owner, Syndicate);
    assert_eq!(after.next.as_ref().unwrap().faction, Syndicate);
    assert_eq!(
        after.choices.iter().map(|c| c.action()).collect::<Vec<_>>(),
        SYNDICATE_CARD_20
    );
    let report = session.reports().into_iter().last().unwrap();
    assert_eq!((report.faction, report.action), (M26, Action::EventShaded));
    let titles: Vec<&str> = report.articles.iter().map(|a| a.title.as_str()).collect();
    assert!(titles.contains(&"The Twelve"), "{titles:?}");
    let reports = session.reports();
    drop(session);
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), after);
    assert_eq!(resumed.reports(), reports);
}

#[test]
fn santiago_attack_can_be_funded_and_replayed_before_resolution() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("attack.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "attack");
    let opening = session.observe();
    let path_bytes = std::fs::read(&path).unwrap();
    let previous = std::fs::read(previous_path(&path)).unwrap();
    let finish = format!("{}:attack:finish", opening.revision);
    assert!(
        session
            .submit(Faction::M26, opening.revision, &finish)
            .is_err()
    );
    assert_eq!(session.observe(), opening);
    assert_eq!(std::fs::read(&path).unwrap(), path_bytes);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), previous);
    for action in [
        "transfer",
        "ask:0:1",
        "decline",
        "back-to-choice",
        "attack",
        "transfer",
        "ask:0:1",
        "authorize:1",
        "back-to-choice",
    ] {
        act(&mut session, action);
    }
    assert_eq!(session.observe().resources, [5, 1, 5, 15]);
    act(&mut session, "attack");
    act(&mut session, "attack:santiago");
    let paid = session.observe();
    assert_eq!(paid.resources, [5, 0, 5, 15]);
    assert!(
        paid.choices
            .iter()
            .any(|c| c.action() == "attack:roll" && c.supported)
    );
    assert!(
        paid.choices
            .iter()
            .any(|c| c.action() == "attack:ambush" && c.supported)
    );
    let roll_id = format!("{}:attack:roll", paid.revision);
    assert!(
        session
            .submit(Faction::Directorio, paid.revision, &roll_id)
            .is_err()
    );
    assert!(
        session
            .submit(Faction::M26, paid.revision - 1, &roll_id)
            .is_err()
    );
    assert_eq!(session.observe(), paid);
    drop(session);
    assert_eq!(Session::open(&path, None).unwrap().observe(), paid);
}

/// A removal commits the Operation. It must leave an executable space and its
/// payment. After payment the remaining Guerrilla can be removed and Ambush lapses.
#[test]
fn santiago_attack_voluntary_removal_preserves_its_owed_space() {
    let dir = tempfile::tempdir().unwrap();
    let allowed = |session: &Session, action: &str| {
        session
            .observe()
            .choices
            .iter()
            .any(|c| c.supported && c.action() == action)
    };
    let assert_policy = |session: &Session, action: &str| {
        let view = session.observe();
        let choice = view.choices.iter().find(|c| c.action() == action).unwrap();
        assert!(!choice.supported, "{action}");
        assert!(
            choice.explanation.contains("local policy"),
            "{}",
            choice.explanation
        );
    };
    for (seed, face) in [(19, 1), (0, 2)] {
        let path = dir.path().join(format!("attack-{face}.json"));
        let mut session = Session::create_seeded(&path, seed).unwrap();
        act(&mut session, "attack");
        assert_policy(&session, "remove");
        for action in ["transfer", "ask:0:1", "authorize:1", "remove"] {
            act(&mut session, action);
        }
        assert_policy(&session, "remove:santiago:underground:2");
        act(&mut session, "remove:santiago:underground:1");
        act(&mut session, "done-removal");
        assert!(!allowed(&session, "back-to-choice"));
        act(&mut session, "transfer");
        let reserved = session
            .observe()
            .transfer_terms
            .into_iter()
            .find(|terms| terms.giver == Faction::M26 && terms.recipient == Faction::Government)
            .unwrap();
        assert!(reserved.refusal(1).unwrap().contains("local policy"));
        assert!(!allowed(&session, "give:0:1"));
        act(&mut session, "back");
        for action in [
            "attack:santiago",
            "remove",
            "remove:santiago:underground:1",
            "done-removal",
        ] {
            act(&mut session, action);
        }
        assert!(!allowed(&session, "attack:ambush"));
        act(&mut session, "attack:roll");
        let rolled = session.observe();
        let [attacked] = rolled.attack.as_ref().unwrap().spaces() else {
            panic!("one Attack space")
        };
        let result = attacked.result.as_ref().unwrap();
        assert_eq!(
            (result.face, result.strength, result.activated),
            (Some(face), 0, 0)
        );
        assert!(result.removed.is_empty() && result.remaining == 0);
        let city = rolled
            .spaces
            .iter()
            .find(|space| space.id == "santiago")
            .unwrap();
        let count = |faction, kind, state| {
            city.pieces
                .iter()
                .filter(|g| g.piece() == (faction, kind, state))
                .map(|g| g.count)
                .sum::<u8>()
        };
        assert_eq!(count(Faction::Government, Kind::Troops, State::Ordinary), 2);
        assert_eq!(count(Faction::Government, Kind::Police, State::Ordinary), 1);
        assert_eq!(
            count(Faction::M26, Kind::Guerrilla, State::Underground),
            u8::from(face == 1)
        );
        assert!(!allowed(&session, "attack:remove:government:troops"));
        assert_eq!(Session::open(&path, None).unwrap().observe(), rolled);
        act(&mut session, "attack:finish");
        assert_eq!(session.observe().owner, Faction::Directorio);
    }
}

/// R 3.3.3 and 4.3.2 against the two Guerrillas, two Troops and one Police at
/// Santiago. Seeds and their first die faces come from the recorded Kidnap cases.
#[test]
fn santiago_attack_resolves_the_committed_face_or_ambush_and_hands_off() {
    use cuba_libre_unfolded::{AttackResult, CapturedGoods, Operation, SequenceBox};
    let dir = tempfile::tempdir().unwrap();
    for (seed, face) in [
        (19, Some(1)),
        (0, Some(2)),
        (5, Some(3)),
        (3, Some(4)),
        (2, Some(5)),
        (1, Some(6)),
        (19, None),
    ] {
        let path = dir.path().join(format!("{seed}-{face:?}.json"));
        let mut session = Session::create_seeded(&path, seed).unwrap();
        for action in [
            "attack",
            "transfer",
            "ask:0:1",
            "authorize:1",
            "attack:santiago",
        ] {
            act(&mut session, action);
        }
        let random_before = session.game().random_state();
        act(
            &mut session,
            if face.is_some() {
                "attack:roll"
            } else {
                "attack:ambush"
            },
        );
        let resolved = session.observe();
        let success = face.is_none_or(|die| die <= 2);
        let hits = if success { 2 } else { 0 };
        let [attacked] = resolved.attack.as_ref().unwrap().spaces() else {
            panic!("one Attack space")
        };
        assert_eq!((attacked.space.as_str(), attacked.paid), ("santiago", 1));
        assert_eq!(
            attacked.result,
            Some(AttackResult {
                face,
                revision: resolved.revision,
                strength: 2,
                activated: if face.is_none() { 1 } else { 2 },
                removed: vec![],
                cash: vec![],
                remaining: hits,
                // A 1 and an Ambush place a Guerrilla, after the removals (R 3.3.3, 4.3.2).
                captured_goods: match face {
                    None | Some(1) => CapturedGoods::Owed,
                    _ => CapturedGoods::NotEarned,
                },
            })
        );
        let count = |view: &Observation, faction, kind, state| -> u8 {
            view.spaces
                .iter()
                .find(|space| space.id == "santiago")
                .unwrap()
                .pieces
                .iter()
                .filter(|g| g.piece() == (faction, kind, state))
                .map(|g| g.count)
                .sum()
        };
        let captured = face == Some(1) || face.is_none();
        let active = if face.is_none() { 1 } else { 2 };
        assert_eq!(
            count(&resolved, Faction::M26, Kind::Guerrilla, State::Active),
            active
        );
        assert_eq!(
            count(&resolved, Faction::M26, Kind::Guerrilla, State::Underground),
            2 - active
        );
        assert_eq!(resolved.resources, [5, 0, 5, 15]);
        let random_after = session.game().random_state();
        assert_eq!(random_before == random_after, face.is_none());
        drop(session);
        let mut session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), resolved);
        assert_eq!(session.game().random_state(), random_after);
        let offered = |s: &Session, action| {
            s.observe()
                .choices
                .iter()
                .any(|c| c.action() == action && c.supported)
        };
        assert_eq!(
            offered(&session, "attack:remove:government:police"),
            success
        );
        assert!(!offered(&session, "attack:roll") && !offered(&session, "attack:ambush"));
        let refuse_finish = |s: &mut Session| {
            let before = s.observe();
            let id = format!("{}:attack:finish", before.revision);
            assert!(s.submit(Faction::M26, before.revision, &id).is_err());
            assert_eq!(s.observe(), before);
            assert_eq!(Session::open(&path, None).unwrap().observe(), before);
        };
        if success {
            refuse_finish(&mut session);
            act(&mut session, "attack:remove:government:police");
            assert!(!offered(&session, "attack:remove:government:police"));
            refuse_finish(&mut session);
            assert_eq!(
                count(
                    &session.observe(),
                    Faction::M26,
                    Kind::Guerrilla,
                    State::Underground
                ),
                2 - active
            );
            drop(session);
            session = Session::open(&path, None).unwrap();
            act(&mut session, "attack:remove:government:troops");
            assert!(!offered(&session, "attack:remove:government:troops"));
        }
        let complete = session.observe();
        assert_eq!(
            count(&complete, Faction::M26, Kind::Guerrilla, State::Underground),
            2 - active + u8::from(captured)
        );
        assert_eq!(Session::open(&path, None).unwrap().observe(), complete);
        act(&mut session, "attack:finish");
        let done = session.observe();
        assert_eq!(done.owner, Faction::Directorio);
        let kind = done.eligibility.card_actions[0].kind;
        assert_eq!(kind.operation(), Some(Operation::Attack));
        assert_eq!(
            recorded_box(&done.eligibility.card_actions, Faction::M26),
            Some(if face.is_some() {
                SequenceBox::OperationOnly
            } else {
                SequenceBox::OperationWithSpecialActivity
            })
        );
        for text in ["event:shaded", "event:unshaded"] {
            assert_eq!(offered(&session, text), face.is_none());
        }
        assert_eq!(
            count(&done, Faction::Government, Kind::Troops, State::Ordinary),
            2 - u8::from(success)
        );
        assert_eq!(
            count(&done, Faction::Government, Kind::Police, State::Ordinary),
            1 - u8::from(success)
        );
        assert_eq!(Session::open(&path, None).unwrap().observe(), done);
    }
}

/// On card 18, Government's empty Assault and then, after Back and Government's Pass,
/// Syndicate's empty Construct are refused with the observation, the save and its
/// recovery copy unchanged (R 2.3.4, 3.1, 4.1; #563).
#[test]
fn card_18_empty_assault_and_construct_refusals_leave_both_save_records() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-18-empty.json");
    let mut session = Session::create_seeded(&path, 2).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
    ] {
        act(&mut session, action);
    }
    let refuse = |session: &mut Session, finish: &str| {
        let view = session.observe();
        let offered = view.choices.iter().find(|c| c.action() == finish).unwrap();
        assert!(!offered.supported, "{finish}: {}", offered.explanation);
        let (bytes, previous) = (
            std::fs::read(&path).unwrap(),
            std::fs::read(previous_path(&path)).ok(),
        );
        let error = session
            .submit(offered.owner, view.revision, &offered.id)
            .unwrap_err()
            .to_string();
        assert!(error.contains("Remedies: "), "{finish}: {error}");
        assert_eq!(session.observe(), view, "{finish}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "{finish}");
        assert_eq!(
            std::fs::read(previous_path(&path)).ok(),
            previous,
            "{finish}"
        );
    };
    act(&mut session, "government:assault");
    refuse(&mut session, "end-assault");
    assert_eq!(
        Session::open(&path, None).unwrap().observe(),
        session.observe()
    );
    act(&mut session, "back-to-choice");
    act(&mut session, "government:pass");
    act(&mut session, "syndicate:construct");
    refuse(&mut session, "end-construct");
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), session.observe());
}

/// #788: a save reopens after every decision of each kind of Operation, by each faction that
/// may execute it on card 17 in this build, and the Operation then plays on to its record in the Sequence of Play
/// (R 2.3.4). Each route goes through the reopened match, so a step that a save dropped would
/// close the next one. The unshaded Event's free Rally is the Event's (R 5.5).
#[test]
fn a_save_reopens_in_the_middle_of_each_kind_of_operation() {
    use CardActionKind::{Event, OperationOnly, OperationWithSpecialActivity};
    use Faction::{Directorio, Government, M26, Syndicate};
    let with = |operation, activity| OperationWithSpecialActivity {
        operation,
        special_activity: activity,
    };
    let to_government = ["pass", "directorio:pass"];
    let to_syndicate = ["pass", "directorio:pass", "government:pass"];
    let funded = ["transfer", "ask:3:1", "authorize:1"];
    let routes: [(&[&str], &[&str], Faction, CardActionKind); 15] = [
        (
            &[],
            &[
                "terror",
                "kidnap",
                "kidnap:roll",
                "terror:santiago:opposition",
                "terror:finish",
            ],
            M26,
            with(Operation::Terror, SpecialActivity::Kidnap),
        ),
        (
            &[],
            &[
                &["rally"],
                &funded[..],
                &[
                    "infiltrate",
                    "infiltrate:santiago:replace",
                    "paid-rally:oriente:place:1",
                    "paid-rally:finish",
                ],
            ]
            .concat(),
            M26,
            with(Operation::Rally, SpecialActivity::Infiltrate),
        ),
        (
            &[],
            &[
                &["march"],
                &funded[..],
                &[
                    "march:origin:oriente",
                    "march:destination:sierra-maestra",
                    "march:group:1:0",
                    "march:finish",
                ],
            ]
            .concat(),
            M26,
            OperationOnly(Operation::March),
        ),
        (
            &[],
            &[
                &["attack"],
                &funded[..],
                &[
                    "attack:santiago",
                    "attack:ambush",
                    "attack:remove:government:troops",
                    "attack:remove:government:police",
                    "attack:finish",
                ],
            ]
            .concat(),
            M26,
            with(Operation::Attack, SpecialActivity::Ambush),
        ),
        (
            &[],
            &[
                "event:unshaded",
                "rally:beneficiary:26july",
                "rally:sierra-maestra:place:4",
            ],
            M26,
            Event(Some(EventText::Unshaded)),
        ),
        (
            &["pass"],
            &[
                "directorio:rally",
                "subvert",
                "subvert:camaguey-province",
                "paid-rally:matanzas:place:1",
                "paid-rally:finish",
            ],
            Directorio,
            with(Operation::Rally, SpecialActivity::Subvert),
        ),
        (
            &["pass"],
            &["directorio:terror", "terror:havana", "terror:finish"],
            Directorio,
            OperationOnly(Operation::Terror),
        ),
        (
            &["pass"],
            &[
                "directorio:march",
                "march:origin:camaguey-province",
                "march:destination:oriente",
                "march:group:1:0",
                "march:finish",
            ],
            Directorio,
            OperationOnly(Operation::March),
        ),
        (
            &["pass"],
            &[
                "directorio:attack",
                "attack:havana",
                "attack:ambush",
                "attack:remove:government:troops",
                "attack:remove:government:police",
                "attack:finish",
            ],
            Directorio,
            with(Operation::Attack, SpecialActivity::Ambush),
        ),
        (
            &to_government,
            &[
                "government:train",
                "train:select:camaguey-city",
                "train:place:confirm",
                "train:followup:civic-action",
                "train:civic:space:camaguey-city",
                "train:finish",
            ],
            Government,
            OperationOnly(Operation::Train),
        ),
        (
            &to_government,
            &[
                "government:garrison",
                "garrison:origin:havana",
                "garrison:destination:ec-oriente-sierra",
                "garrison:quantity:troops:add",
                "garrison:plan-move",
                "garrison:commit-moves",
                "garrison:finish",
            ],
            Government,
            OperationOnly(Operation::Garrison),
        ),
        (
            &to_government,
            &[
                "government:sweep",
                "sweep:dest:add:sierra-maestra",
                "sweep:move:sierra-maestra",
                "sweep:origin:santiago",
                "sweep:quantity:troops:add",
                "sweep:quantity:troops:add",
                "sweep:plan-move",
                "sweep:commit",
                "reprisal",
                "reprisal:here:sierra-maestra",
                "sweep:finish",
            ],
            Government,
            with(Operation::Sweep, SpecialActivity::Reprisal),
        ),
        (
            &to_government,
            &[
                "government:assault",
                "transport",
                "transport:origin:havana",
                "transport:move:sierra-maestra:2",
                "assault:sierra-maestra:26july",
                "end-assault",
            ],
            Government,
            with(Operation::Assault, SpecialActivity::Transport),
        ),
        (
            &to_syndicate,
            &[
                "syndicate:construct",
                "construct:havana:place",
                "profit",
                "profit:place:havana:government:police",
                "profit:commit",
                "end-construct",
            ],
            Syndicate,
            with(Operation::Construct, SpecialActivity::Profit),
        ),
        (
            &to_syndicate,
            &[
                "syndicate:rally",
                "paid-rally:havana:place:1",
                "paid-rally:finish",
            ],
            Syndicate,
            OperationOnly(Operation::Rally),
        ),
    ];
    for (before, during, faction, recorded) in routes {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("operation.json");
        let mut session = Session::create_seeded(&path, 5).unwrap();
        for action in before {
            act(&mut session, action);
        }
        for action in during {
            assert!(
                session
                    .observe()
                    .eligibility
                    .card_actions
                    .iter()
                    .all(|done| done.faction != faction)
            );
            act(&mut session, action);
            let (seen, position) = (session.observe(), serde_json::to_value(session.game()));
            drop(session);
            session = Session::open(&path, None).unwrap();
            assert_eq!(session.observe(), seen, "{during:?} at {action}");
            assert_eq!(
                serde_json::to_value(session.game()).unwrap(),
                position.unwrap()
            );
        }
        let done = &session.observe().eligibility.card_actions;
        assert!(
            done.iter()
                .any(|done| (done.faction, &done.kind) == (faction, &recorded)),
            "{during:?}: {done:?}"
        );
    }
}

/// Consecutive decisions, proclamations, read markers and unchanged saves preserve a
/// pending decision, consumed random result, action reports, proclamations and read state
/// across restart and recovery to an unused path (#837).
#[test]
fn incremental_writes_preserve_pending_decision_random_result_reports_proclamations_and_read_state_across_restart_and_recovery()
 {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    // Seed 5 rolls 3 on Kidnap (kidnap.rs's shared RNG cases).
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "transfer",
        "ask:3:1",
    ] {
        act(&mut session, action);
    }
    let roll_state = session.game().random_state();
    assert_eq!(session.observe().kidnap.as_ref().unwrap().die, 3);
    assert_eq!(session.observe().owner, Faction::Syndicate);

    // Proclamation and read-state writes preserve position and decisions.
    let rev = session.observe().revision;
    session
        .publish(Faction::M26, rev, 17, "Public dispatch from the Sierra.")
        .unwrap();
    session
        .publish_as_human(
            Faction::Directorio,
            rev,
            17,
            "The Directorate holds Havana.",
        )
        .unwrap();
    assert!(!session.proclamation_is_read(0));
    assert!(session.proclamation_is_read(1));
    session.read_proclamation(0).unwrap();
    assert!(session.proclamation_is_read(0));

    // Rereading and unchanged saves preserve `.previous` byte for byte.
    let previous_before = std::fs::read(previous_path(&path)).unwrap();
    session.read_proclamation(0).unwrap();
    session.save().unwrap();
    assert_eq!(
        std::fs::read(previous_path(&path)).unwrap(),
        previous_before
    );

    let before_wait = (
        session.observe(),
        session.game().random_state(),
        session.reports(),
        session.proclamations().to_vec(),
    );
    // One more decision rotates `before_wait` into `.previous`, leaving a pending waited transfer.
    act(&mut session, "wait");
    let after_wait = (
        session.observe(),
        session.game().random_state(),
        session.reports(),
        session.proclamations().to_vec(),
    );
    assert_eq!(after_wait.1, roll_state);
    assert_eq!(
        after_wait.0.transfer,
        Some(Transfer::Authorizing {
            giver: Faction::Syndicate,
            recipient: Faction::M26,
            amount: 1,
            waited: true,
        })
    );
    let main_bytes = std::fs::read(&path).unwrap();
    let prev_bytes = std::fs::read(previous_path(&path)).unwrap();
    drop(session);

    // Full-replay reopen reproduces the pending decision, roll, reports, proclamations and read state.
    let mut reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after_wait.0);
    assert_eq!(reopened.game().random_state(), after_wait.1);
    assert_eq!(reopened.reports(), after_wait.2);
    assert_eq!(reopened.proclamations(), after_wait.3);
    assert!(reopened.proclamation_is_read(0));
    assert!(reopened.proclamation_is_read(1));

    // Recovery into an unused path reproduces the rotated `.previous` and leaves source files untouched.
    let recovered_path = dir.path().join("recovered.json");
    let recovered = Session::open(&recovered_path, Some(&path)).unwrap();
    assert_eq!(recovered.observe(), before_wait.0);
    assert_eq!(recovered.game().random_state(), before_wait.1);
    assert_eq!(recovered.reports(), before_wait.2);
    assert_eq!(recovered.proclamations(), before_wait.3);
    assert!(recovered.proclamation_is_read(0));
    assert!(recovered.proclamation_is_read(1));
    assert_eq!(std::fs::read(&path).unwrap(), main_bytes);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), prev_bytes);

    // Recovery refuses the source, its `.previous`, or an occupied destination.
    for refused_dest in [&path, &previous_path(&path), &recovered_path] {
        assert!(Session::open(refused_dest, Some(&path)).is_err());
    }

    // Continuing after reopen (first write checks unseen `.previous`, second rotates known `.previous`).
    for action in ["reopen", "authorize:1", "terror:finish"] {
        act(&mut reopened, action);
    }
    let finished = (
        reopened.observe(),
        reopened.game().random_state(),
        reopened.reports(),
        reopened.proclamations().to_vec(),
    );
    drop(reopened);

    let final_reopen = Session::open(&path, None).unwrap();
    assert_eq!(final_reopen.observe(), finished.0);
    assert_eq!(final_reopen.game().random_state(), finished.1);
    assert_eq!(final_reopen.reports(), finished.2);
    assert_eq!(final_reopen.proclamations(), finished.3);
    assert!(final_reopen.proclamation_is_read(0));
    assert!(final_reopen.proclamation_is_read(1));
}

/// Stale writers, failed saves and checksum-valid `.previous` records that fail replay
/// publish nothing across decisions, proclamations and read markers (#837).
#[test]
fn stale_writer_and_failed_writes_publish_nothing_across_decisions_and_proclamations() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("guards.json");
    let mut active = Session::create_seeded(&path, 5).unwrap();
    act(&mut active, "terror");
    active
        .publish(Faction::M26, 1, 17, "First proclamation.")
        .unwrap();
    let mut stale = Session::open(&path, None).unwrap();

    // Active session advances, making `stale` outdated.
    act(&mut active, "kidnap");
    let disk_main = std::fs::read(&path).unwrap();
    let disk_prev = std::fs::read(previous_path(&path)).unwrap();
    let stale_before = (
        stale.observe(),
        stale.reports(),
        stale.proclamations().to_vec(),
        stale.proclamation_is_read(0),
    );

    for err in [
        stale
            .submit(Faction::M26, 1, "1:kidnap")
            .unwrap_err()
            .to_string(),
        stale
            .publish(Faction::Directorio, 1, 17, "Stale dispatch.")
            .unwrap_err()
            .to_string(),
        stale.read_proclamation(0).unwrap_err().to_string(),
        stale.save().unwrap_err().to_string(),
    ] {
        assert_eq!(
            err,
            "Save changed in another session; reload before continuing"
        );
    }
    assert_eq!(stale.observe(), stale_before.0);
    assert_eq!(stale.reports(), stale_before.1);
    assert_eq!(stale.proclamations(), stale_before.2);
    assert_eq!(stale.proclamation_is_read(0), stale_before.3);
    assert_eq!(std::fs::read(&path).unwrap(), disk_main);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), disk_prev);

    // Reopen fresh, keep an unseen tampered `.previous`, verify unchanged `save()` does not
    // rotate or bypass it, and verify decision/proclamation/read writes are all blocked.
    drop(stale);
    drop(active);
    let mut reopened = Session::open(&path, None).unwrap();
    let mut bad_prev = record(&previous_path(&path));
    bad_prev["payload"]["position"]["resources"][0] = 49.into();
    let bad_prev_bytes = reseal(&bad_prev);
    std::fs::write(previous_path(&path), &bad_prev_bytes).unwrap();

    reopened.save().unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), disk_main);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), bad_prev_bytes);

    let before_bad = (
        reopened.observe(),
        reopened.reports(),
        reopened.proclamations().to_vec(),
        reopened.proclamation_is_read(0),
    );
    for err in [
        reopened
            .submit(Faction::M26, 2, "2:kidnap:roll")
            .unwrap_err()
            .to_string(),
        reopened
            .publish(Faction::Directorio, 2, 17, "Blocked dispatch.")
            .unwrap_err()
            .to_string(),
        reopened.read_proclamation(0).unwrap_err().to_string(),
    ] {
        assert_another_build(&err);
    }
    assert_eq!(reopened.observe(), before_bad.0);
    assert_eq!(reopened.reports(), before_bad.1);
    assert_eq!(reopened.proclamations(), before_bad.2);
    assert_eq!(reopened.proclamation_is_read(0), before_bad.3);
    assert_eq!(std::fs::read(&path).unwrap(), disk_main);
    assert_eq!(std::fs::read(previous_path(&path)).unwrap(), bad_prev_bytes);

    // Failed replacement (directory at `.previous`) publishes nothing for proclamation or read writes either.
    std::fs::remove_file(previous_path(&path)).unwrap();
    std::fs::create_dir(previous_path(&path)).unwrap();
    assert!(
        reopened
            .publish(Faction::Directorio, 2, 17, "Blocked.")
            .is_err()
    );
    assert!(reopened.read_proclamation(0).is_err());
    assert_eq!(reopened.proclamations(), before_bad.2);
    assert_eq!(reopened.proclamation_is_read(0), before_bad.3);
    assert_eq!(std::fs::read(&path).unwrap(), disk_main);
}

/// Saving every decision of a long played route across multiple cards, reopening mid-route,
/// continuing past rotation, and recovering `.previous` all preserve exact state (#837).
#[test]
fn long_played_route_persists_every_decision_and_reopens_identically() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("long-route.json");
    let mut session = Session::create_from(&path, Start::standard(7)).unwrap();
    let mut picks = super::explore::Picks(7);
    let mut published_cards = std::collections::BTreeSet::new();

    for step in 0..160 {
        let view = session.observe();
        if view.ended {
            break;
        }
        if published_cards.len() < 3
            && published_cards.insert(view.current_card)
            && session
                .publish(
                    view.owner,
                    view.revision,
                    view.current_card,
                    &format!("Notice on card {}.", view.current_card),
                )
                .is_ok()
        {
            let idx = session.proclamations().len() - 1;
            if idx.is_multiple_of(2) {
                session.read_proclamation(idx).unwrap();
            }
        }
        let action = super::explore::pick_any(&view, &mut picks).expect("legal choice");
        act(&mut session, &action);

        // Reopen once mid-route to exercise full replay on open, unseen `.previous` on the
        // next write, and known-previous rotation after that.
        if step == 120 {
            let expected_game = session.game().clone();
            let expected_reports = session.reports();
            let expected_proclamations = session.proclamations().to_vec();
            drop(session);
            session = Session::open(&path, None).unwrap();
            assert_eq!(session.game(), &expected_game);
            assert_eq!(session.reports(), expected_reports);
            assert_eq!(session.proclamations(), expected_proclamations);
        }
    }

    let before_last = (
        session.game().clone(),
        session.observe(),
        session.reports(),
        session.proclamations().to_vec(),
        (0..session.proclamations().len())
            .map(|i| session.proclamation_is_read(i))
            .collect::<Vec<_>>(),
    );
    let last_view = session.observe();
    if !last_view.ended {
        let action = super::explore::pick_any(&last_view, &mut picks).expect("legal choice");
        act(&mut session, &action);
    }
    let final_state = (
        session.game().clone(),
        session.observe(),
        session.reports(),
        session.proclamations().to_vec(),
        (0..session.proclamations().len())
            .map(|i| session.proclamation_is_read(i))
            .collect::<Vec<_>>(),
    );
    drop(session);

    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.game(), &final_state.0);
    assert_eq!(reopened.observe(), final_state.1);
    assert_eq!(reopened.reports(), final_state.2);
    assert_eq!(reopened.proclamations(), final_state.3);
    for (i, &read) in final_state.4.iter().enumerate() {
        assert_eq!(reopened.proclamation_is_read(i), read);
    }

    if !last_view.ended {
        let recovered = Session::open(&dir.path().join("recovered.json"), Some(&path)).unwrap();
        assert_eq!(recovered.game(), &before_last.0);
        assert_eq!(recovered.observe(), before_last.1);
        assert_eq!(recovered.reports(), before_last.2);
        assert_eq!(recovered.proclamations(), before_last.3);
        for (i, &read) in before_last.4.iter().enumerate() {
            assert_eq!(recovered.proclamation_is_read(i), read);
        }
    }
}
