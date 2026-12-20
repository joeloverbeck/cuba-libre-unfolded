//! #550: Government's Train on card 17 through both native controllers at 3840x2160.
use super::{construct::choose_row, faction_seats::GOVERNMENT, *};

fn prepare(app: &Native, actions: &[&str]) {
    let mut play = cuba_libre_unfolded::save::Session::create_seeded(&app.save, SEED).unwrap();
    for action in actions {
        let view = play.observe();
        let choice = view.choices.iter().find(|c| c.action() == *action).unwrap();
        play.submit(choice.owner, view.revision, &choice.id)
            .unwrap();
    }
}

fn space<'a>(view: &'a Value, id: &str) -> &'a Value {
    view["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == id)
        .unwrap()
}

fn count_piece(space: &Value, faction: &str, kind: &str) -> u64 {
    space["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["faction"] == faction && g["kind"] == kind)
        .map(|g| g["count"].as_u64().unwrap())
        .sum()
}

fn available(view: &Value, faction: &str, kind: &str) -> u64 {
    view["observation"]["available"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["faction"] == faction && g["kind"] == kind)
        .map(|g| g["count"].as_u64().unwrap())
        .sum()
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_government_train_places_cubes_reopens_runs_civic_action_and_hands_to_syndicate() {
    let mut app = available_forces::unlaunched("government-train-", "issue-550");
    prepare(&app, &["pass", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    choose_row(&mut app, "government:train");
    let open = app.settled_table();
    assert_eq!(open["observation"]["owner"], "Government");
    assert_eq!(open["observation"]["train"]["phase"], "selecting-space");
    app.capture("train-open");

    // Inspect Las Villas (0-cube follow-up-eligible Province) and La Habana (veiled no-effect
    // Province) popovers to verify Train button wording (never Assault).
    let rev = open["observation"]["revision"].as_u64().unwrap();
    let lv_popover = app.activate("space:las-villas", rev);
    assert_eq!(
        lv_popover["table"]["popover"]["card"]["rows"][0]["button"],
        "Pay 2 · Train in Las Villas (0 cubes)"
    );
    app.capture("train-popover-las-villas");
    let lh_popover = app.activate("space:la-habana", rev);
    assert_eq!(
        lh_popover["table"]["popover"]["card"]["rows"][0]["button"],
        "Pay 2 · Train in La Habana (no effect)"
    );
    app.capture("train-popover-la-habana");

    // Pick Camagüey City on the map -> opens cube placement stepper.
    let placing = app.pick("camaguey-city", "train:select:camaguey-city");
    assert_eq!(placing["observation"]["train"]["phase"], "placing-cubes");
    assert_eq!(
        placing["observation"]["train"]["placing"]["space"],
        "camaguey-city"
    );
    app.point("choice-commit");
    app.capture("train-placing-cubes");

    // Place 2 Troops and 2 Police (4 cubes, the R 3.2.1 maximum), pin confirm to check
    // single-line row and commit button fit, then confirm (6 -> 4 Resources).
    for step in [
        "train:place:troops:add",
        "train:place:troops:add",
        "train:place:police:add",
        "train:place:police:add",
    ] {
        choose_row(&mut app, step);
    }
    let rev = app.revision();
    app.activate("option:train:place:confirm", rev);
    app.capture("train-placing-confirm-pinned");
    app.choose("train:place:confirm");
    let after_place = app.settled_table();
    assert_eq!(
        after_place["observation"]["resources"][Faction::Government as usize],
        4
    );
    assert_eq!(
        count_piece(space(&after_place, "camaguey-city"), "Government", "Troops"),
        3
    );
    assert_eq!(
        count_piece(space(&after_place, "camaguey-city"), "Government", "Police"),
        4
    );
    assert_eq!(available(&after_place, "Government", "Troops"), 1);
    assert_eq!(available(&after_place, "Government", "Police"), 6);
    app.capture("train-after-place");

    // Reopen same-build save mid-Train and verify exact restoration.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(
        app.settled_table()["observation"],
        after_place["observation"]
    );

    // Choose Civic Action follow-up on Camagüey City (4 -> 0 Resources, Passive -> Active Support).
    choose_row(&mut app, "train:followup:civic-action");
    let after_civic = app.pick("camaguey-city", "train:civic:space:camaguey-city");
    assert_eq!(
        after_civic["observation"]["resources"][Faction::Government as usize],
        0
    );
    assert_eq!(space(&after_civic, "camaguey-city")["support"], 2);
    let govt_standing = after_civic["observation"]["standings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["faction"] == "Government")
        .unwrap();
    assert_eq!(govt_standing["score"], 17);
    assert_eq!(govt_standing["margin"], -1);
    app.point("choice-commit");
    app.capture("train-after-civic-action");

    // Finish Train -> hands 2nd Eligible to Syndicate with Operation Only recorded.
    choose_row(&mut app, "train:finish");
    let handoff = app.settled_table();
    assert_eq!(handoff["observation"]["owner"], "Syndicate");
    assert_eq!(
        handoff["observation"]["eligibility"]["government_box"],
        "OperationOnly"
    );
    app.capture("train-syndicate-offer");
    app.quit();
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_government_train_base_exchange_and_limited_civic_action() {
    // Part 1: 1st Eligible agent-held Government executes multi-space Train + Las Villas Base exchange.
    let mut app = available_forces::unlaunched("government-train-seat-", "issue-550");
    prepare(&app, &["pass", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();
    let player = app.seat_agent(GOVERNMENT, "government");
    for step in [
        "government:train",
        "train:select:camaguey-city",
        "train:place:troops:add",
        "train:place:confirm",
        "train:select:las-villas",
        "train:followup:base",
        "train:base:space:las-villas",
        "train:base:mix:2t",
        "train:finish",
    ] {
        app.decide(&player, step, "applied");
    }
    let report = app.settle_for_agents();
    assert_eq!(
        report["observation"]["resources"][Faction::Government as usize],
        2
    );
    assert_eq!(
        count_piece(space(&report, "las-villas"), "Government", "Base"),
        1
    );
    // Las Villas starts with 3 Troops; replacing 2 with a Government Base leaves 1.
    assert_eq!(
        count_piece(space(&report, "las-villas"), "Government", "Troops"),
        1
    );
    assert_eq!(available(&report, "Government", "Base"), 1);
    let edition = &report["table"]["newspaper"]["open"]["report"];
    let titles: Vec<&str> = edition["articles"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|a| a["title"].as_str())
        .collect();
    for expected in [
        "Train in Camagüey City",
        "Train in Las Villas",
        "Government Base in Las Villas",
    ] {
        assert!(
            titles.contains(&expected),
            "missing {expected} in {titles:?}"
        );
    }
    app.capture("train-seat-base-edition");
    app.quit();

    // Part 2: 2nd Eligible Limited Train after Directorio's Terror in Havana (removes Terror marker).
    let mut limited = available_forces::unlaunched("government-train-limited-", "issue-550");
    prepare(
        &limited,
        &[
            "pass",
            "directorio:terror",
            "directorio:terror:havana",
            "directorio:terror:finish",
        ],
    );
    limited.launch_size("3840x2160");
    limited.settle();
    let offer = limited.settled_table();
    assert!(
        offer["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| {
                c["id"]
                    .as_str()
                    .is_some_and(|id| id.ends_with(":government:train"))
                    && c["label"] == "Train · Limited Operation"
            })
    );
    choose_row(&mut limited, "government:train");
    let open = limited.settled_table();
    assert_eq!(open["observation"]["train"]["phase"], "selecting-space");

    limited.pick("havana", "train:select:havana");
    limited.point("choice-commit");
    choose_row(&mut limited, "train:place:confirm");
    let after_one = limited.settled_table();
    assert_eq!(
        after_one["observation"]["resources"][Faction::Government as usize],
        4
    );
    // Limited Train forbids selecting a 2nd space.
    assert!(
        after_one["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| !c["id"].as_str().unwrap_or("").contains(":train:select:"))
    );

    // Civic Action removes Havana's Terror marker first (R 6.3.2), returning it to marker supply.
    choose_row(&mut limited, "train:followup:civic-action");
    let after_terror_removed = limited.pick("havana", "train:civic:space:havana");
    assert_eq!(
        after_terror_removed["observation"]["resources"][Faction::Government as usize],
        0
    );
    assert_eq!(space(&after_terror_removed, "havana")["terror"], 0);
    assert_eq!(space(&after_terror_removed, "havana")["support"], 1);
    assert_eq!(
        after_terror_removed["observation"]["marker_supply"]["available"],
        20
    );

    limited.point("choice-commit");
    choose_row(&mut limited, "train:finish");
    let settled = limited.settled_table();
    assert_eq!(
        settled["observation"]["eligibility"]["government_box"],
        "LimitedOperation"
    );
    assert!(
        settled["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"].as_str().unwrap_or("").ends_with(":advance-card"))
    );
    limited.capture("train-limited-settled");
    limited.quit();
}
