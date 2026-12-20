//! #551: Government's Garrison on card 17 through both native controllers at 3840x2160.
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

fn count_piece(space: &Value, faction: &str, kind: &str, state: &str) -> u64 {
    space["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["faction"] == faction && g["kind"] == kind && g["state"] == state)
        .map(|g| g["count"].as_u64().unwrap())
        .sum()
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_limited_garrison_multi_origin_moves_activates_assaults_reopens_and_settles() {
    let mut app = available_forces::unlaunched("government-garrison-limited-", "issue-551");
    prepare(
        &app,
        &[
            "march",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:finish",
            "directorio:pass",
        ],
    );
    app.launch_size("3840x2160");
    app.settle();

    let menu = app.settled_table();
    assert_eq!(menu["observation"]["owner"], "Government");
    assert!(
        menu["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| {
                c["id"]
                    .as_str()
                    .is_some_and(|id| id.ends_with(":government:garrison"))
                    && c["label"] == "Garrison · Limited Operation"
                    && c["supported"] == true
            })
    );

    choose_row(&mut app, "government:garrison");
    let open = app.settled_table();
    assert_eq!(open["observation"]["garrison"]["phase"], "planning-origin");
    app.capture("garrison-limited-open");

    // Inspect Havana origin popover (verifies concise Garrison button wording, never Train).
    let rev = open["observation"]["revision"].as_u64().unwrap();
    let hav_pop = app.activate("space:havana", rev);
    assert_eq!(
        hav_pop["table"]["popover"]["card"]["rows"][0]["button"],
        "Move cubes from here"
    );
    app.capture("garrison-origin-popover");

    // Select Havana -> inspect Oriente–Sierra Maestra EC destination popover before committing
    // to verify button and single-line subtitle fit at 3840x2160.
    let origin_picked = app.pick("havana", "garrison:origin:havana");
    let dest_rev = origin_picked["observation"]["revision"].as_u64().unwrap();
    let ec_pop = app.activate("space:ec-oriente-sierra", dest_rev);
    assert_eq!(
        ec_pop["table"]["popover"]["card"]["rows"][0]["button"],
        "Garrison here · choose cubes"
    );
    app.capture("garrison-destination-popover");
    let dest_view = app.pick(
        "ec-oriente-sierra",
        "garrison:destination:ec-oriente-sierra",
    );
    assert_eq!(
        dest_view["observation"]["garrison"]["phase"],
        "planning-quantity"
    );
    choose_row(&mut app, "garrison:quantity:troops:add");
    app.point("choice-commit");
    app.capture("garrison-quantity-panel");
    choose_row(&mut app, "garrison:plan-move");
    let after_plan_one = app.settled_table();
    assert_eq!(
        after_plan_one["observation"]["garrison"]["moves"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Reopen same-build save mid-planning before payment.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(
        app.settled_table()["observation"],
        after_plan_one["observation"]
    );

    // Add 2nd origin (Santiago -> same single destination EC, 1 Police).
    app.pick("santiago", "garrison:origin:santiago");
    app.pick(
        "ec-oriente-sierra",
        "garrison:destination:ec-oriente-sierra",
    );
    choose_row(&mut app, "garrison:quantity:police:add");
    choose_row(&mut app, "garrison:plan-move");
    let two_planned = app.settled_table();
    assert_eq!(
        two_planned["observation"]["garrison"]["moves"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    app.capture("garrison-two-planned-moves");

    // Commit moves: pays 2 Resources once (6 -> 4), moves cubes simultaneously, drops
    // Santiago Control, and opens EC Activation for Oriente–Sierra Maestra EC.
    choose_row(&mut app, "garrison:commit-moves");
    let activating = app.settled_table();
    assert_eq!(
        activating["observation"]["resources"][Faction::Government as usize],
        4
    );
    assert_eq!(activating["observation"]["garrison"]["phase"], "activating");
    assert_eq!(
        count_piece(
            space(&activating, "ec-oriente-sierra"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        1
    );
    assert_eq!(
        count_piece(
            space(&activating, "ec-oriente-sierra"),
            "Government",
            "Police",
            "Ordinary"
        ),
        1
    );
    app.capture("garrison-after-commit-activating");

    // Activate 1 M26 Underground Guerrilla in Oriente–Sierra Maestra EC.
    let optional_assault = app.pick(
        "ec-oriente-sierra",
        "garrison:activate:ec-oriente-sierra:m26=1",
    );
    assert_eq!(
        optional_assault["observation"]["garrison"]["phase"],
        "optional-assault"
    );
    assert_eq!(
        count_piece(
            space(&optional_assault, "ec-oriente-sierra"),
            "M26",
            "Guerrilla",
            "Active"
        ),
        1
    );
    app.capture("garrison-after-activate-optional-assault");

    // Execute optional free Assault in Oriente–Sierra Maestra EC (0 added Resources).
    let after_assault = app.pick(
        "ec-oriente-sierra",
        "garrison:assault:ec-oriente-sierra:m26=1",
    );
    assert_eq!(
        after_assault["observation"]["resources"][Faction::Government as usize],
        4
    );
    assert_eq!(
        count_piece(
            space(&after_assault, "ec-oriente-sierra"),
            "M26",
            "Guerrilla",
            "Active"
        ),
        0
    );
    app.capture("garrison-after-free-assault");

    // Finish Garrison -> records LimitedOperation and settles card 17.
    choose_row(&mut app, "garrison:finish");
    let settled = app.settled_table();
    assert_eq!(
        settled["observation"]["eligibility"]["government_box"],
        "LimitedOperation"
    );
    assert!(settled["observation"]["eligibility"]["next_card"].is_array());
    assert!(
        settled["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"]
                .as_str()
                .is_some_and(|id| id.ends_with(":advance-card")))
    );
    app.capture("garrison-limited-settled");
    app.quit();
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_first_eligible_garrison_moves_and_hands_to_syndicate() {
    let mut app = available_forces::unlaunched("government-garrison-seat-", "issue-551");
    prepare(&app, &["pass", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    let player = app.seat_agent(GOVERNMENT, "government");
    for step in [
        "government:garrison",
        "garrison:origin:havana",
        "garrison:destination:ec-las-villas-camaguey",
        "garrison:quantity:troops:add",
        "garrison:quantity:police:add",
        "garrison:plan-move",
        "garrison:origin:las-villas",
        "garrison:destination:camaguey-city",
        "garrison:quantity:troops:add",
        "garrison:quantity:troops:add",
        "garrison:quantity:troops:add",
        "garrison:plan-move",
        "garrison:commit-moves",
        "garrison:finish",
    ] {
        app.decide(&player, step, "applied");
    }

    let report = app.settle_for_agents();
    assert_eq!(
        report["observation"]["resources"][Faction::Government as usize],
        4
    );
    assert_eq!(report["observation"]["owner"], "Syndicate");
    assert_eq!(
        report["observation"]["eligibility"]["government_box"],
        "OperationOnly"
    );
    assert_eq!(
        count_piece(
            space(&report, "ec-las-villas-camaguey"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        1
    );
    assert_eq!(
        count_piece(
            space(&report, "ec-las-villas-camaguey"),
            "Government",
            "Police",
            "Ordinary"
        ),
        1
    );
    assert_eq!(
        count_piece(
            space(&report, "las-villas"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        0
    );
    assert_eq!(
        count_piece(
            space(&report, "camaguey-city"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        4
    );
    let edition = &report["table"]["newspaper"]["open"]["report"];
    let titles: Vec<&str> = edition["articles"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|a| a["title"].as_str())
        .collect();
    assert!(
        titles.contains(&"Garrison movement"),
        "missing Garrison movement in {titles:?}"
    );
    app.capture("garrison-seat-edition");
    app.quit();
}
