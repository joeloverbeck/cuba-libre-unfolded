//! #550, Living Rules §§1.4.1–2, 1.5.1, 1.6–1.7, 2.3.4–5, 3.1, 3.2.1, 4.5.2, 6.3.1–2.
//! Government's Train Operation and its optional follow-up (Base exchange or Civic Action)
//! in one selected space on Alberto Bayo (card 17).
use super::persistence::act;
use cuba_libre_unfolded::{CardActionKind, Faction, Kind, Observation, Operation, save::Session};

fn piece_count(view: &Observation, space_id: &str, faction: Faction, kind: Kind) -> u8 {
    view.spaces
        .iter()
        .find(|space| space.id == space_id)
        .unwrap()
        .pieces
        .iter()
        .filter(|piece| piece.faction == faction && piece.kind == kind)
        .map(|piece| piece.count)
        .sum()
}

fn available_count(view: &Observation, faction: Faction, kind: Kind) -> u8 {
    view.available
        .iter()
        .filter(|piece| piece.faction == faction && piece.kind == kind)
        .map(|piece| piece.count)
        .sum()
}

#[test]
fn first_eligible_train_places_cubes_conducts_civic_action_reopens_and_hands_off_to_syndicate() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("first-eligible-train.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    act(&mut play, "pass");
    act(&mut play, "directorio:pass");
    let menu = play.observe();
    assert_eq!(menu.owner, Faction::Government);
    assert!(menu.choices.iter().any(|choice| {
        choice.action() == "government:train"
            && choice.supported
            && choice.label == "Train · Operation"
    }));

    act(&mut play, "government:train");
    act(&mut play, "train:select:camaguey-city");
    act(&mut play, "train:place:troops:add");
    act(&mut play, "train:place:troops:add");
    act(&mut play, "train:place:police:add");
    act(&mut play, "train:place:police:add");
    act(&mut play, "train:place:confirm");

    let after_place = play.observe();
    assert_eq!(after_place.owner, Faction::Government);
    assert_eq!(after_place.resources[Faction::Government as usize], 4);
    assert_eq!(
        piece_count(
            &after_place,
            "camaguey-city",
            Faction::Government,
            Kind::Troops
        ),
        3
    );
    assert_eq!(
        piece_count(
            &after_place,
            "camaguey-city",
            Faction::Government,
            Kind::Police
        ),
        4
    );
    assert_eq!(
        available_count(&after_place, Faction::Government, Kind::Troops),
        1
    );
    assert_eq!(
        available_count(&after_place, Faction::Government, Kind::Police),
        6
    );
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), after_place);

    act(&mut play, "train:followup:civic-action");
    act(&mut play, "train:civic:space:camaguey-city");
    let after_civic = play.observe();
    assert_eq!(after_civic.resources[Faction::Government as usize], 0);
    let camaguey = after_civic
        .spaces
        .iter()
        .find(|space| space.id == "camaguey-city")
        .unwrap();
    assert_eq!(camaguey.support, 2);
    let govt = &after_civic.standings[Faction::Government as usize];
    assert_eq!(govt.score, 17);
    assert_eq!(govt.margin, -1);
    assert_eq!(govt.extra, "Active Support cities 2/3 (not met)");
    assert!(
        after_civic
            .choices
            .iter()
            .all(|choice| !choice.action().starts_with("train:select:"))
    );
    assert!(
        after_civic
            .choices
            .iter()
            .all(|choice| choice.action() != "train:followup:base")
    );
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), after_civic);

    act(&mut play, "train:finish");
    let next = play.observe();
    assert_eq!(next.owner, Faction::Syndicate);
    assert_eq!(next.eligibility.second, Some(Faction::Syndicate));
    assert!(next.eligibility.card_actions.iter().any(|action| {
        action.faction == Faction::Government
            && action.kind == CardActionKind::OperationOnly(Operation::Train)
    }));
    assert!(
        next.choices
            .iter()
            .any(|choice| { choice.supported && choice.action() == "syndicate:limited-operation" })
    );
    drop(play);
    assert_eq!(Session::open(&path, None).unwrap().observe(), next);
}

#[test]
fn multi_space_train_places_in_city_exchanges_base_in_las_villas_and_locks_further_spaces() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("las-villas-base.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    act(&mut play, "pass");
    act(&mut play, "directorio:pass");
    act(&mut play, "government:train");

    // 1st space: Camagüey City (1T + 1P placed, costs 2 -> 4 left).
    act(&mut play, "train:select:camaguey-city");
    act(&mut play, "train:place:troops:add");
    act(&mut play, "train:place:police:add");
    act(&mut play, "train:place:confirm");
    assert_eq!(play.observe().resources[Faction::Government as usize], 4);
    // Duplicate space selection is refused without mutation.
    let before_dup = play.observe();
    assert!(
        play.submit(
            before_dup.owner,
            before_dup.revision,
            &format!("{}:train:select:camaguey-city", before_dup.revision)
        )
        .is_err()
    );
    // Economic center selection is refused without mutation.
    assert!(
        play.submit(
            before_dup.owner,
            before_dup.revision,
            &format!(
                "{}:train:select:ec-las-villas-camaguey",
                before_dup.revision
            )
        )
        .is_err()
    );
    assert_eq!(play.observe(), before_dup);

    // 2nd space: Las Villas (Province without a Government Base -> 0 cubes placed, costs 2 -> 2 left).
    act(&mut play, "train:select:las-villas");
    let after_lv = play.observe();
    assert_eq!(after_lv.resources[Faction::Government as usize], 2);
    assert_eq!(
        piece_count(&after_lv, "las-villas", Faction::Government, Kind::Troops),
        3
    );

    // Follow-up: Base exchange in Las Villas (replace 2 Troops with 1 Government Base).
    act(&mut play, "train:followup:base");
    act(&mut play, "train:base:space:las-villas");
    act(&mut play, "train:base:mix:2t");
    let after_base = play.observe();
    assert_eq!(
        piece_count(&after_base, "las-villas", Faction::Government, Kind::Troops),
        1
    );
    assert_eq!(
        piece_count(&after_base, "las-villas", Faction::Government, Kind::Base),
        1
    );
    assert_eq!(
        available_count(&after_base, Faction::Government, Kind::Troops),
        4
    );
    assert_eq!(
        available_count(&after_base, Faction::Government, Kind::Base),
        1
    );
    // Even with 2 Resources and 4 Troops now Available, no further Train space or Civic Action is offered!
    assert!(
        after_base
            .choices
            .iter()
            .all(|choice| !choice.action().starts_with("train:select:"))
    );
    assert!(
        after_base
            .choices
            .iter()
            .all(|choice| choice.action() != "train:followup:civic-action")
    );
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), after_base);

    act(&mut play, "train:finish");
    assert_eq!(play.observe().owner, Faction::Syndicate);
}

#[test]
fn santiago_base_exchange_with_zero_cubes_placed_loses_government_control() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("santiago-control-loss.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    act(&mut play, "pass");
    act(&mut play, "directorio:pass");
    act(&mut play, "government:train");
    act(&mut play, "train:select:santiago");
    act(&mut play, "train:place:confirm"); // 0 cubes placed
    act(&mut play, "train:followup:base");
    act(&mut play, "train:base:space:santiago");
    act(&mut play, "train:base:mix:1t1p");

    let view = play.observe();
    let santiago = view.spaces.iter().find(|s| s.id == "santiago").unwrap();
    // 2T+1P -> 1T+1B (2 Govt pieces vs 2 M26 Guerrillas) => Uncontrolled!
    assert_eq!(santiago.control(), None);
    assert_eq!(
        piece_count(&view, "santiago", Faction::Government, Kind::Troops),
        1
    );
    assert_eq!(
        piece_count(&view, "santiago", Faction::Government, Kind::Police),
        0
    );
    assert_eq!(
        piece_count(&view, "santiago", Faction::Government, Kind::Base),
        1
    );
}

#[test]
fn second_eligible_after_event_gets_ordinary_train_and_after_operation_gets_limited_train_with_terror_removal()
 {
    let dir = tempfile::tempdir().unwrap();

    // 1) 2nd Eligible after 1st Eligible Event (26July shaded Event -> DR Pass -> Government ordinary Train).
    let event_path = dir.path().join("after-event.json");
    let mut play = Session::create_seeded(&event_path, 5).unwrap();
    act(&mut play, "event:shaded");
    act(&mut play, "resolve-shaded");
    act(&mut play, "directorio:pass");
    act(&mut play, "government:train");
    act(&mut play, "train:select:camaguey-city");
    act(&mut play, "train:place:confirm");
    // Ordinary Train allows selecting a 2nd space!
    assert!(
        play.observe()
            .choices
            .iter()
            .any(|c| c.action() == "train:select:las-villas" && c.supported)
    );
    act(&mut play, "train:select:las-villas");
    act(&mut play, "train:finish");
    let settled = play.observe();
    assert!(settled.eligibility.card_actions.iter().any(|a| {
        a.faction == Faction::Government
            && a.kind
                == CardActionKind::OperationWithSpecialActivity {
                    operation: Operation::Train,
                    special_activity: None,
                }
    }));
    assert!(
        settled
            .choices
            .iter()
            .any(|c| c.action() == "advance-card" && c.supported)
    );

    // 2) 2nd Eligible Limited Train after 1st Eligible Operation (26July Pass -> DR Terror in Havana).
    // Havana drops Active -> Passive Support and gains 1 Terror marker.
    // Government gets Limited Train (1 space), receives 4 Resources from Syndicate, trains Havana (2),
    // runs Civic Action step 1 (4, removes Terror) and step 2 (4, shifts Passive -> Active Support)!
    let lim_path = dir.path().join("limited-after-terror.json");
    let mut play = Session::create_seeded(&lim_path, 5).unwrap();
    act(&mut play, "pass");
    act(&mut play, "directorio:terror");
    act(&mut play, "directorio:terror:havana");
    act(&mut play, "directorio:terror:finish");
    let offer = play.observe();
    assert_eq!(offer.owner, Faction::Government);
    assert!(offer.choices.iter().any(|c| {
        c.action() == "government:train" && c.supported && c.label == "Train · Limited Operation"
    }));
    act(&mut play, "government:train");
    // Ask Syndicate for 4 Resources (6 -> 10) before paying.
    act(&mut play, "transfer");
    act(&mut play, "ask:3:4");
    act(&mut play, "authorize:4");
    assert_eq!(play.observe().resources[Faction::Government as usize], 10);

    // Pay for Havana (10 -> 8, place 0 cubes). Limited Train refuses any 2nd space!
    act(&mut play, "train:select:havana");
    act(&mut play, "train:place:confirm");
    let one_paid = play.observe();
    assert!(
        one_paid
            .choices
            .iter()
            .all(|c| !c.action().starts_with("train:select:"))
    );
    assert!(
        play.submit(
            one_paid.owner,
            one_paid.revision,
            &format!("{}:train:select:santiago", one_paid.revision)
        )
        .is_err()
    );

    // Step 1 of Civic Action in Havana: removes Terror (8 -> 4, Support stays Passive 1).
    act(&mut play, "train:followup:civic-action");
    act(&mut play, "train:civic:space:havana");
    let after_step1 = play.observe();
    assert_eq!(after_step1.resources[Faction::Government as usize], 4);
    let havana1 = after_step1
        .spaces
        .iter()
        .find(|s| s.id == "havana")
        .unwrap();
    assert_eq!(havana1.terror, 0);
    assert_eq!(havana1.support, 1);
    assert_eq!(after_step1.marker_supply.available, 20);

    // Reopen mid-Civic-Action, then take step 2 (4 -> 0, Passive -> Active Support 2)!
    drop(play);
    let mut play = Session::open(&lim_path, None).unwrap();
    assert_eq!(play.observe(), after_step1);
    act(&mut play, "train:civic:step");
    let after_step2 = play.observe();
    assert_eq!(after_step2.resources[Faction::Government as usize], 0);
    let havana2 = after_step2
        .spaces
        .iter()
        .find(|s| s.id == "havana")
        .unwrap();
    assert_eq!(havana2.support, 2);

    act(&mut play, "train:finish");
    let ended = play.observe();
    assert!(ended.eligibility.card_actions.iter().any(|a| {
        a.faction == Faction::Government
            && a.kind == CardActionKind::LimitedOperation(Operation::Train)
    }));
    assert!(
        ended
            .choices
            .iter()
            .any(|c| c.action() == "advance-card" && c.supported)
    );
}

#[test]
fn back_transfers_unpaid_finish_removal_reserve_and_quiet_zero_effect_space_work() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("train-policies.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    act(&mut play, "pass");
    act(&mut play, "directorio:pass");
    act(&mut play, "government:train");

    // Unpaid Finish is refused (#563).
    let open = play.observe();
    let finish = open
        .choices
        .iter()
        .find(|c| c.action() == "train:finish")
        .unwrap();
    assert!(!finish.supported);
    assert!(play.submit(open.owner, open.revision, &finish.id).is_err());

    // Entering cube placement and cancelling mutates nothing and leaves Back open!
    act(&mut play, "train:select:camaguey-city");
    act(&mut play, "train:place:troops:add");
    act(&mut play, "train:place:cancel");
    // A Resource transfer stands and does not commit Train (#530/#531).
    act(&mut play, "transfer");
    act(&mut play, "give:3:1"); // Government 6 -> 5, Syndicate 15 -> 16
    assert!(
        play.observe()
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.supported)
    );
    act(&mut play, "back-to-choice");
    assert_eq!(play.observe().resources[Faction::Government as usize], 5);
    assert_eq!(play.observe().resources[Faction::Syndicate as usize], 16);

    // Reopen Train, commit a voluntary removal -> closes Back and reserves 2 Resources!
    act(&mut play, "government:train");
    act(&mut play, "remove");
    act(&mut play, "remove:havana:troops:1");
    act(&mut play, "done-removal");
    assert!(
        play.observe()
            .choices
            .iter()
            .all(|c| c.action() != "back-to-choice")
    );
    act(&mut play, "transfer");
    let terms = play.observe().transfer_terms;
    let give_syn = terms
        .iter()
        .find(|t| t.giver == Faction::Government && t.recipient == Faction::Syndicate)
        .unwrap();
    assert_eq!(give_syn.reserved, 2);
    assert_eq!(give_syn.limit, 3);
    act(&mut play, "back");

    // Select Matanzas (Province without Base, 0 cubes, quiet zero-effect space) -> pays 2 -> Finish works!
    act(&mut play, "train:select:matanzas");
    assert_eq!(play.observe().resources[Faction::Government as usize], 3);
    act(&mut play, "train:finish");
    assert_eq!(play.observe().owner, Faction::Syndicate);
}

#[test]
fn format_38_save_is_visibly_refused_preserving_save_and_previous() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("format-38.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    act(&mut play, "pass");
    drop(play);

    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["identity"]["format"] = serde_json::json!("38");
    let identity = serde_json::from_value(record["identity"].clone()).unwrap();
    let sealed = unfolded_record_replacement::save::seal(&identity, &record["payload"]);
    std::fs::write(&path, &sealed).unwrap();

    let previous = unfolded_record_replacement::previous_path(&path);
    let prev_bytes = std::fs::read(&previous).unwrap();

    let err = match Session::open(&path, None) {
        Ok(_) => panic!("format 38 save must be refused"),
        Err(err) => format!("{err:#}"),
    };
    assert!(err.contains("Another build wrote this save"), "{err}");
    assert!(err.contains("Every file was left unchanged"), "{err}");
    assert_eq!(std::fs::read(&path).unwrap(), sealed);
    assert_eq!(std::fs::read(&previous).unwrap(), prev_bytes);
}

#[test]
fn card_18_and_card_21_keep_government_train_inspection_only() {
    let dir = tempfile::tempdir().unwrap();
    // Card 18 opening (Pact of Caracas): Government is 1st Eligible; Train stays inspection-only.
    let c18_path = dir.path().join("card-18.json");
    let mut play = Session::create_seeded(&c18_path, 5).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
    ] {
        act(&mut play, action);
    }
    let c18 = play.observe();
    assert_eq!(c18.current_card, 18);
    assert_eq!(c18.owner, Faction::Government);
    let c18_train = c18
        .choices
        .iter()
        .find(|c| c.action() == "government:train")
        .unwrap();
    assert!(!c18_train.supported);
    assert!(play.submit(c18.owner, c18.revision, &c18_train.id).is_err());

    // Card 21 opening (Fangio): Government is 1st Eligible; Train stays inspection-only.
    let c21_path = dir.path().join("card-21.json");
    let mut play21 = super::persistence::havana_tie(&c21_path);
    for action in [
        "event:shaded",
        super::persistence::SPLIT,
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
    ] {
        act(&mut play21, action);
    }
    let c21 = play21.observe();
    assert_eq!(c21.current_card, 21);
    assert_eq!(c21.owner, Faction::Government);
    let c21_train = c21
        .choices
        .iter()
        .find(|c| c.action() == "government:train")
        .unwrap();
    assert!(!c21_train.supported);
    assert!(
        play21
            .submit(c21.owner, c21.revision, &c21_train.id)
            .is_err()
    );
}

#[test]
fn pending_transfer_withdrawal_refusals_reopens_and_two_police_base_exchange() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("train-guards.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    act(&mut play, "pass");
    act(&mut play, "directorio:pass");

    // Special Activities stay inspection-only on card 17 and are refused without mutation.
    let menu = play.observe();
    for sa in [
        "government:transport",
        "government:air-strike",
        "government:reprisal",
    ] {
        let choice = menu.choices.iter().find(|c| c.action() == sa).unwrap();
        assert!(!choice.supported, "{sa} must stay inspection-only");
        assert!(play.submit(menu.owner, menu.revision, &choice.id).is_err());
    }
    assert_eq!(play.observe(), menu);

    // Wrong-seat and stale-revision submissions are refused without mutating state.
    let open_id = menu
        .choices
        .iter()
        .find(|c| c.action() == "government:train")
        .unwrap()
        .id
        .clone();
    assert!(
        play.submit(Faction::Syndicate, menu.revision, &open_id)
            .is_err()
    );
    assert!(
        play.submit(Faction::Government, menu.revision - 1, &open_id)
            .is_err()
    );
    assert_eq!(play.observe(), menu);

    // Open Train, ask Syndicate for 2 Resources, then withdraw via `back-to-choice` while pending!
    act(&mut play, "government:train");
    act(&mut play, "transfer");
    act(&mut play, "ask:3:2");
    let pending = play.observe();
    let withdraw = pending
        .choices
        .iter()
        .find(|c| c.action() == "back-to-choice")
        .expect("uncommitted Train offers Back withdrawal while request is pending");
    assert!(withdraw.supported);
    assert_eq!(withdraw.owner, Faction::Government);
    assert_eq!(
        withdraw.label,
        "Government withdraws · back to action choice"
    );
    play.submit(Faction::Government, pending.revision, &withdraw.id)
        .unwrap();
    let backed = play.observe();
    assert!(backed.train.is_none());
    assert!(backed.transfer.is_none());
    assert_eq!(backed.owner, Faction::Government);

    // Reopen Train; verify preview semantics: reversible City select has None, immediate
    // 0-cube Las Villas select has Some with empty `unavailable` and non-empty `notes`.
    act(&mut play, "government:train");
    let open = play.observe();
    let cam_select = open
        .choices
        .iter()
        .find(|c| c.action() == "train:select:camaguey-city")
        .unwrap();
    assert!(
        cam_select.preview.is_none(),
        "reversible cube staging should not emit a commit preview"
    );
    let lv_select = open
        .choices
        .iter()
        .find(|c| c.action() == "train:select:las-villas")
        .unwrap();
    let lv_preview = lv_select
        .preview
        .as_ref()
        .expect("0-cube Province previews");
    assert!(
        lv_preview.unavailable.is_empty(),
        "{:?}",
        lv_preview.unavailable
    );
    assert!(!lv_preview.notes.is_empty());

    // Pay Las Villas first (6 -> 4, 0 cubes; no Police -> Civic Action must refuse Las Villas).
    act(&mut play, "train:select:las-villas");
    let after_lv = play.observe();
    let civic_lv = after_lv
        .choices
        .iter()
        .find(|c| c.action() == "train:followup:civic-action")
        .unwrap();
    assert!(!civic_lv.supported);
    assert!(
        civic_lv.explanation.contains("Police"),
        "{}",
        civic_lv.explanation
    );
    assert!(
        play.submit(after_lv.owner, after_lv.revision, &civic_lv.id)
            .is_err()
    );

    // Enter PlacingCubes in Camagüey City, reopen mid-PlacingCubes, verify confirm preview, then commit.
    act(&mut play, "train:select:camaguey-city");
    act(&mut play, "train:place:police:add");
    let mid_place = play.observe();
    let confirm = mid_place
        .choices
        .iter()
        .find(|c| c.action() == "train:place:confirm")
        .unwrap();
    let confirm_preview = confirm.preview.as_ref().expect("confirm previews");
    assert!(
        confirm_preview.unavailable.is_empty(),
        "{:?}",
        confirm_preview.unavailable
    );
    assert!(!confirm_preview.notes.is_empty());
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), mid_place);
    act(&mut play, "train:place:confirm"); // 4 -> 2, Camagüey City now has 1T + 3P

    // Pay Santiago (2 -> 0) and confirm unaffordable space submission is refused.
    act(&mut play, "train:select:santiago");
    act(&mut play, "train:place:confirm");
    let broke = play.observe();
    assert_eq!(broke.resources[Faction::Government as usize], 0);
    let havana_unfunded = broke
        .choices
        .iter()
        .find(|c| c.action() == "train:select:havana")
        .unwrap();
    assert!(!havana_unfunded.supported);
    assert!(
        play.submit(broke.owner, broke.revision, &havana_unfunded.id)
            .is_err()
    );
    assert_eq!(play.observe(), broke);

    // Open Base exchange on Camagüey City, reopen mid-ChoosingBaseCubes, then take `2p` mix!
    act(&mut play, "train:followup:base");
    act(&mut play, "train:base:space:camaguey-city");
    let mid_base = play.observe();
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), mid_base);
    act(&mut play, "train:base:mix:2p");
    let after_base = play.observe();
    assert_eq!(
        piece_count(
            &after_base,
            "camaguey-city",
            Faction::Government,
            Kind::Base
        ),
        1
    );
    assert_eq!(
        piece_count(
            &after_base,
            "camaguey-city",
            Faction::Government,
            Kind::Police
        ),
        1
    );

    // Post-follow-up space selection and second follow-up are refused without mutation.
    for forbidden in [
        "train:select:havana",
        "train:followup:base",
        "train:followup:civic-action",
    ] {
        assert!(
            play.submit(
                after_base.owner,
                after_base.revision,
                &format!("{}:{forbidden}", after_base.revision)
            )
            .is_err(),
            "{forbidden} must be refused after follow-up"
        );
    }
    assert_eq!(play.observe(), after_base);
    act(&mut play, "train:finish");

    // Transfer BETWEEN Civic Action steps in a Limited Train after Directorio Terror in Havana!
    let between_path = dir.path().join("train-between-civic-steps.json");
    let mut play2 = Session::create_seeded(&between_path, 5).unwrap();
    for step in [
        "pass",
        "directorio:terror",
        "directorio:terror:havana",
        "directorio:terror:finish",
        "government:train",
        "train:select:havana",
        "train:place:confirm", // 6 -> 4
        "train:followup:civic-action",
        "train:civic:space:havana", // step 1: 4 -> 0, removes Terror marker
    ] {
        act(&mut play2, step);
    }
    assert_eq!(play2.observe().resources[Faction::Government as usize], 0);
    // Transfer BETWEEN Civic Action steps (0 -> 4), then step 2 shifts Passive -> Active Support!
    for step in [
        "transfer",
        "ask:3:4",
        "authorize:4",
        "train:civic:step",
        "train:finish",
    ] {
        act(&mut play2, step);
    }
    let settled2 = play2.observe();
    let havana = settled2.spaces.iter().find(|s| s.id == "havana").unwrap();
    assert_eq!(havana.terror, 0);
    assert_eq!(havana.support, 2);
}
