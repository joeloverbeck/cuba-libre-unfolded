//! #552: Government's Sweep on card 17 through both native controllers at 3840x2160.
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
fn native_limited_sweep_forest_multi_origin_control_flip_reopen_and_settlement() {
    let mut app = available_forces::unlaunched("government-sweep-limited-", "issue-552");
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
                    .is_some_and(|id| id.ends_with(":government:sweep"))
                    && c["label"] == "Sweep · Limited Operation"
                    && c["supported"] == true
            })
    );

    let menu_rev = menu["observation"]["revision"].as_u64().unwrap();
    let pinned = app.activate("option:government:sweep", menu_rev);
    assert_eq!(pinned["table"]["choice"]["pinned"], "government:sweep");
    assert_briefing_lines_fit(&pinned);
    assert_eq!(pinned["table"]["briefing"]["rule"], "R 2.3.5, 3.2.3");
    assert!(
        tag_text(&pinned["table"]["briefing"]).contains("Police stay and count"),
        "{}",
        pinned["table"]["briefing"]
    );

    app.choose("government:sweep");
    let open = app.settled_table();
    assert_eq!(open["observation"]["sweep"]["phase"], "planning");
    app.capture("sweep-limited-open");

    // Inspect Forest Camagüey Province destination popover at 3840x2160 before committing.
    let rev = open["observation"]["revision"].as_u64().unwrap();
    let cam_pop = app.activate("space:camaguey-province", rev);
    assert_eq!(
        cam_pop["table"]["popover"]["card"]["rows"][0]["button"],
        "Select for Sweep"
    );
    app.capture("sweep-destination-popover");

    // Select Camagüey Province as the single Limited Sweep destination.
    let selected = app.pick("camaguey-province", "sweep:dest:add:camaguey-province");
    assert_eq!(
        selected["observation"]["sweep"]["destinations"],
        serde_json::json!(["camaguey-province"])
    );

    // Click selected Camagüey Province -> "Move adjacent Troops here" -> Camagüey City (1T, leaving 2P).
    let sel_rev = selected["observation"]["revision"].as_u64().unwrap();
    let sel_pop = app.activate("space:camaguey-province", sel_rev);
    assert_eq!(
        sel_pop["table"]["popover"]["card"]["rows"][0]["button"],
        "Move adjacent Troops here"
    );
    app.capture("sweep-selected-destination-popover");
    app.pick("camaguey-province", "sweep:move:camaguey-province");
    app.pick("camaguey-city", "sweep:origin:camaguey-city");
    choose_row(&mut app, "sweep:quantity:troops:add");
    app.point("choice-commit");
    app.capture("sweep-quantity-panel");
    choose_row(&mut app, "sweep:plan-move");
    let after_one_move = app.settled_table();
    assert_eq!(
        after_one_move["observation"]["sweep"]["moves"]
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
        after_one_move["observation"]
    );

    // Add 2nd adjacent origin (Las Villas -> Camagüey Province, 1T).
    app.pick("camaguey-province", "sweep:move:camaguey-province");
    app.pick("las-villas", "sweep:origin:las-villas");
    choose_row(&mut app, "sweep:quantity:troops:add");
    choose_row(&mut app, "sweep:plan-move");
    let two_planned = app.settled_table();
    assert_eq!(
        two_planned["observation"]["sweep"]["moves"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    app.capture("sweep-two-planned-moves");

    // Commit Sweep: pays 2 Resources (6 -> 4), moves 1T from Camagüey City + 1T from Las Villas,
    // flips Camagüey Province Control DR -> Government, and enters Forest Activation (floor(2/2) = 1).
    choose_row(&mut app, "sweep:commit");
    let activating = app.settled_table();
    assert_eq!(
        activating["observation"]["resources"][Faction::Government as usize],
        4
    );
    assert_eq!(activating["observation"]["sweep"]["phase"], "activating");
    assert_eq!(
        count_piece(
            space(&activating, "camaguey-province"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        2
    );
    assert_eq!(
        count_piece(
            space(&activating, "camaguey-city"),
            "Government",
            "Police",
            "Ordinary"
        ),
        2
    );
    assert_eq!(
        app.point("space:camaguey-province")["table"]["status"]["control"],
        "Government"
    );
    app.capture("sweep-after-commit-activating");

    // Reopen same-build save mid-Activation.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(
        app.settled_table()["observation"],
        activating["observation"]
    );

    // Inspect Activation popover and flip Directorio's Underground Guerrilla Active.
    let act_rev = activating["observation"]["revision"].as_u64().unwrap();
    let act_pop = app.activate("space:camaguey-province", act_rev);
    assert_eq!(
        act_pop["table"]["popover"]["card"]["rows"][0]["button"],
        "Activate here"
    );
    app.capture("sweep-activate-popover");

    let done = app.pick(
        "camaguey-province",
        "sweep:activate:camaguey-province:directorio=1",
    );
    assert_eq!(done["observation"]["sweep"]["phase"], "done");
    assert_eq!(
        count_piece(
            space(&done, "camaguey-province"),
            "Directorio",
            "Guerrilla",
            "Active"
        ),
        1
    );
    assert_eq!(
        count_piece(
            space(&done, "camaguey-province"),
            "Directorio",
            "Guerrilla",
            "Underground"
        ),
        0
    );
    let finish_top = rect_of(&choice_part(&done, "option:sweep:finish")["bounds"])[1];
    for name in [
        "results-label:done",
        "sweep-paid",
        "sweep-move:0",
        "sweep-move:1",
        "sweep-activate:camaguey-province",
    ] {
        let line = choice_part(&done, name);
        assert!(rect_of(&line["bounds"])[3] < finish_top, "{line}");
    }
    app.capture("sweep-after-activate-done");

    // Finish Limited Sweep -> records LimitedOperation and settles card 17.
    choose_row(&mut app, "sweep:finish");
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
    app.capture("sweep-limited-settled");
    app.quit();
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_first_eligible_sweep_and_syndicate_handoff() {
    let mut app = available_forces::unlaunched("government-sweep-seat-", "issue-552");
    prepare(&app, &["pass", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    let player = app.seat_agent(GOVERNMENT, "government");
    for step in [
        "government:sweep",
        "sweep:dest:add:santiago",
        "sweep:dest:add:sierra-maestra",
        "sweep:move:sierra-maestra",
        "sweep:origin:santiago",
        "sweep:quantity:troops:add",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "sweep:commit",
        "sweep:activate:santiago:m26=1",
        "sweep:finish",
    ] {
        app.decide(&player, step, "applied");
    }

    let report = app.settle_for_agents();
    assert_eq!(
        report["observation"]["resources"][Faction::Government as usize],
        2
    );
    assert_eq!(report["observation"]["owner"], "Syndicate");
    assert_eq!(
        report["observation"]["eligibility"]["government_box"],
        "OperationOnly"
    );
    assert_eq!(
        count_piece(space(&report, "santiago"), "M26", "Guerrilla", "Active"),
        1
    );
    assert_eq!(
        count_piece(
            space(&report, "santiago"),
            "M26",
            "Guerrilla",
            "Underground"
        ),
        1
    );
    let edition = &report["table"]["newspaper"]["open"]["report"];
    let titles: Vec<&str> = edition["articles"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|a| a["title"].as_str())
        .collect();
    assert!(
        titles.contains(&"Sweep movement"),
        "missing Sweep movement in {titles:?}"
    );
    assert!(
        titles.contains(&"Activation in Santiago de Cuba"),
        "missing Activation in Santiago de Cuba in {titles:?}"
    );
    app.capture("sweep-seat-edition");

    let report_rev = report["observation"]["revision"].as_u64().unwrap();
    let dismissed = app.activate("edition", report_rev);
    assert!(dismissed["table"]["newspaper"]["open"].is_null());
    assert_eq!(
        app.point("space:santiago")["table"]["status"]["control"],
        "26July"
    );
    assert_eq!(
        app.point("space:sierra-maestra")["table"]["status"]["control"],
        "Government"
    );
    app.quit();
}
