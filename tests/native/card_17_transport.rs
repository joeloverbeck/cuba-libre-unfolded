//! #553: Government's Transport Special Activity on card 17 through both native controllers at 3840x2160.
use super::{construct::choose_row, faction_seats::GOVERNMENT, space_reason, *};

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
fn native_transport_before_assault_map_flow_control_flip_reopen_and_event_handoff() {
    let mut app = available_forces::unlaunched("government-transport-assault-", "issue-553");
    prepare(&app, &["pass", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    let menu = app.settled_table();
    assert_eq!(menu["observation"]["owner"], "Government");
    let menu_rev = menu["observation"]["revision"].as_u64().unwrap();
    let pinned = app.activate("option:government:transport", menu_rev);
    assert_eq!(pinned["table"]["choice"]["pinned"], "government:transport");
    assert_briefing_lines_fit(&pinned);
    assert_eq!(pinned["table"]["briefing"]["rule"], "R 4.1, 4.2.1");
    assert!(
        tag_text(&pinned["table"]["briefing"]).contains("Train, Garrison, Sweep or Assault"),
        "{}",
        pinned["table"]["briefing"]
    );

    // Open Assault and enter Transport before paying for Assault.
    choose_row(&mut app, "government:assault");
    choose_row(&mut app, "transport");
    let selecting_origin = app.settled_table();
    assert_eq!(
        selecting_origin["observation"]["transport"]["phase"],
        "SelectingOrigin"
    );
    app.capture("transport-selecting-origin");

    // 4K hover tag reasons: qualifying origins (3-Troop and 1-Troop Cities) and non-City/Base Province.
    space_reason::hover(
        &mut app,
        "havana",
        "selectable",
        Some("Transport · up to 3 Troops"),
        "transport-origin-havana-tag",
    );
    space_reason::hover(
        &mut app,
        "las-villas",
        "not-involved",
        Some("Not a City or Base"),
        "transport-origin-las-villas-tag",
    );
    space_reason::hover(
        &mut app,
        "camaguey-city",
        "selectable",
        Some("Transport · up to 1 Troop"),
        "transport-origin-camaguey-tag",
    );

    // Inspect Havana origin popover and select Havana as origin.
    let orig_rev = selecting_origin["observation"]["revision"]
        .as_u64()
        .unwrap();
    let hav_pop = app.activate("space:havana", orig_rev);
    assert_eq!(
        hav_pop["table"]["popover"]["card"]["rows"][0]["button"],
        "Move Troops from here"
    );
    app.capture("transport-origin-popover");
    let selecting_dest = app.pick("havana", "transport:origin:havana");
    assert_eq!(
        selecting_dest["observation"]["transport"]["phase"],
        "SelectingDestination"
    );
    assert_eq!(
        selecting_dest["observation"]["transport"]["origin"],
        "havana"
    );

    // Reopen same-build save in SelectingDestination.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(
        app.settled_table()["observation"],
        selecting_dest["observation"]
    );

    // 4K hover tag reasons in SelectingDestination.
    space_reason::hover(
        &mut app,
        "havana",
        "not-involved",
        Some("Transport origin"),
        "transport-dest-origin-tag",
    );
    space_reason::hover(
        &mut app,
        "ec-las-villas-camaguey",
        "selectable",
        Some("Transport here"),
        "transport-dest-ec-tag",
    );

    // Inspect longest-named destination popover (EC with 3 Troop choices) at 4K.
    let dest_rev = selecting_dest["observation"]["revision"].as_u64().unwrap();
    let ec_pop = app.activate("space:ec-las-villas-camaguey", dest_rev);
    let ec_rows = ec_pop["table"]["popover"]["card"]["rows"]
        .as_array()
        .unwrap();
    assert_eq!(ec_rows.len(), 3);
    app.capture("transport-dest-ec-popover");

    // Dismiss popover, exercise Change origin + Back to Operation, verify Back stays open.
    app.request(json!({"op":"key","revision":dest_rev,"key":"Escape"}), true);
    app.settle();
    choose_row(&mut app, "transport:change-origin");
    assert_eq!(
        app.settled_table()["observation"]["transport"]["phase"],
        "SelectingOrigin"
    );
    choose_row(&mut app, "transport:cancel");
    let cancelled = app.settled_table();
    assert!(cancelled["observation"]["transport"].is_null());
    assert!(
        cancelled["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"]
                .as_str()
                .is_some_and(|id| id.ends_with(":back-to-choice")))
    );

    // Reopen Transport -> Havana -> Sierra Maestra popover, select 2 Troops and capture before commit.
    choose_row(&mut app, "transport");
    app.pick("havana", "transport:origin:havana");
    let sm_rev = app.settled_table()["observation"]["revision"]
        .as_u64()
        .unwrap();
    app.activate("space:sierra-maestra", sm_rev);
    let sm_pop = app.activate("popover:row:transport:move:sierra-maestra:2", sm_rev);
    assert_eq!(
        sm_pop["table"]["popover"]["card"]["rows"][1]["button"],
        "Transport 2 Troops"
    );
    app.capture("transport-dest-sierra-popover");

    let after_transport = app.activate("popover:commit", sm_rev);
    assert_eq!(after_transport["observation"]["transport"]["phase"], "Used");
    assert_eq!(
        count_piece(
            space(&after_transport, "havana"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        4
    );
    assert_eq!(
        count_piece(
            space(&after_transport, "sierra-maestra"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        2
    );
    assert_eq!(
        app.point("space:sierra-maestra")["table"]["status"]["control"],
        "Government"
    );
    // Early Transport closes Back and shows DONE transport record above Finish Assault.
    assert!(
        !after_transport["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"]
                .as_str()
                .is_some_and(|id| id.ends_with(":back-to-choice")))
    );
    let finish_top = rect_of(&choice_part(&after_transport, "option:end-assault")["bounds"])[1];
    let tr_done = choice_part(&after_transport, "transport-done");
    assert!(rect_of(&tr_done["bounds"])[3] < finish_top, "{tr_done}");
    app.capture("transport-committed-in-assault");

    // Reopen same-build save after early Transport with Assault still owed.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(
        app.settled_table()["observation"],
        after_transport["observation"]
    );

    // Assault Sierra Maestra (removes M26 Base) and Finish Assault -> Syndicate gets Event!
    app.pick("sierra-maestra", "assault:sierra-maestra:26july");
    choose_row(&mut app, "end-assault");
    let handed = app.settled_table();
    assert_eq!(handed["observation"]["owner"], "Syndicate");
    assert_eq!(
        handed["observation"]["eligibility"]["government_box"],
        "OperationWithSpecialActivity"
    );
    for action in [":event:unshaded", ":event:shaded", ":syndicate:pass"] {
        assert!(
            handed["observation"]["choices"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| {
                    c["id"].as_str().is_some_and(|id| id.ends_with(action))
                        && c["supported"] == true
                }),
            "missing supported {action} for Syndicate"
        );
    }
    app.capture("transport-syndicate-event-handoff");
    app.quit();
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_mid_sweep_transport_reopens_activating_and_prints_edition() {
    let mut app = available_forces::unlaunched("government-transport-seat-", "issue-553");
    prepare(&app, &["pass", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    let player = app.seat_agent(GOVERNMENT, "government");
    // Oerjan BGG #1849404: Sweep [Havana, Oriente], Activate Havana (2U DR -> Done),
    // Transport 3T Havana -> Oriente (re-enters Activating!), Activate Oriente (1U M26), Finish.
    for step in [
        "government:sweep",
        "sweep:dest:add:havana",
        "sweep:dest:add:oriente",
        "sweep:commit",
        "sweep:activate:havana:directorio=2",
        "transport",
        "transport:origin:havana",
        "transport:move:oriente:3",
        "sweep:activate:oriente:m26=1",
        "sweep:finish",
    ] {
        app.decide(&player, step, "applied");
    }

    let report = app.settle_for_agents();
    assert_eq!(report["observation"]["owner"], "Syndicate");
    assert_eq!(
        report["observation"]["eligibility"]["government_box"],
        "OperationWithSpecialActivity"
    );
    assert_eq!(
        count_piece(space(&report, "oriente"), "M26", "Guerrilla", "Active"),
        1
    );
    assert_eq!(
        count_piece(space(&report, "oriente"), "M26", "Guerrilla", "Underground"),
        0
    );
    assert_eq!(
        count_piece(
            space(&report, "oriente"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        3
    );

    let edition = &report["table"]["newspaper"]["open"]["report"];
    let titles: Vec<&str> = edition["articles"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|a| a["title"].as_str())
        .collect();
    assert!(
        titles.contains(&"Transport"),
        "missing Transport article in {titles:?}"
    );
    assert!(
        titles.contains(&"Activation in Havana"),
        "missing Activation in Havana in {titles:?}"
    );
    assert!(
        titles.contains(&"Activation in Oriente"),
        "missing Activation in Oriente in {titles:?}"
    );
    app.capture("transport-seat-edition");

    let report_rev = report["observation"]["revision"].as_u64().unwrap();
    let dismissed = app.activate("edition", report_rev);
    assert!(dismissed["table"]["newspaper"]["open"].is_null());
    assert_eq!(
        app.point("space:oriente")["table"]["status"]["control"],
        "Government"
    );
    app.quit();
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_train_followup_done_transport_from_new_base_to_ec() {
    let mut app = available_forces::unlaunched("government-transport-train-base-", "issue-553");
    prepare(&app, &["pass", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    // Open Train -> pay Las Villas (0 cubes) -> Base exchange (2 Troops -> 1 Govt Base, 1 Troop left).
    choose_row(&mut app, "government:train");
    app.pick("las-villas", "train:select:las-villas");
    choose_row(&mut app, "train:followup:base");
    app.pick("las-villas", "train:base:space:las-villas");
    choose_row(&mut app, "train:base:mix:2t");

    // In FollowUpDone, Transport must be offered alongside Finish Train (and mentioned in instructions).
    let follow_up_done = app.settled_table();
    assert_eq!(
        follow_up_done["observation"]["train"]["phase"],
        "follow-up-done"
    );
    assert!(
        follow_up_done["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| {
                c["id"]
                    .as_str()
                    .is_some_and(|id| id.ends_with(":transport"))
                    && c["supported"] == true
            })
    );
    let _ = choice_part(&follow_up_done, "option:transport");
    assert!(
        choice_part(&follow_up_done, "train-map-line")["text"]
            .as_str()
            .is_some_and(|t| t.contains("Use Transport")),
        "{}",
        choice_part(&follow_up_done, "train-map-line")
    );
    app.capture("train-followup-done-transport-offered");

    // Open Transport: Las Villas (now a Government Base Province with 1 Troop) qualifies as origin!
    choose_row(&mut app, "transport");
    space_reason::hover(
        &mut app,
        "las-villas",
        "selectable",
        Some("Transport · up to 1 Troop"),
        "transport-train-las-villas-base-tag",
    );
    app.pick("las-villas", "transport:origin:las-villas");

    // Destination EC popover caps at 1 Troop and leaves the EC uncontrolled on commit.
    let dest_rev = app.settled_table()["observation"]["revision"]
        .as_u64()
        .unwrap();
    let ec_pop = app.activate("space:ec-las-villas-camaguey", dest_rev);
    let ec_rows = ec_pop["table"]["popover"]["card"]["rows"]
        .as_array()
        .unwrap();
    assert_eq!(ec_rows.len(), 1);
    assert_eq!(ec_rows[0]["button"], "Transport 1 Troop");

    let after_transport = app.activate("popover:commit", dest_rev);
    assert_eq!(after_transport["observation"]["transport"]["phase"], "Used");
    assert_eq!(
        count_piece(
            space(&after_transport, "ec-las-villas-camaguey"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        1
    );
    assert_eq!(
        count_piece(
            space(&after_transport, "las-villas"),
            "Government",
            "Troops",
            "Ordinary"
        ),
        0
    );
    assert_eq!(
        count_piece(
            space(&after_transport, "las-villas"),
            "Government",
            "Base",
            "Ordinary"
        ),
        1
    );
    assert!(
        !after_transport["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"]
                .as_str()
                .is_some_and(|id| id.ends_with(":transport")))
    );
    let finish_top = rect_of(&choice_part(&after_transport, "option:train:finish")["bounds"])[1];
    let tr_done = choice_part(&after_transport, "transport-done");
    assert!(rect_of(&tr_done["bounds"])[3] < finish_top, "{tr_done}");
    assert!(
        app.point("space:ec-las-villas-camaguey")["table"]["status"]["control"].is_null(),
        "Economic Center must stay uncontrolled"
    );
    app.capture("train-followup-done-after-transport");

    // Finish Train -> records OperationWithSpecialActivity and opens Event to Syndicate.
    choose_row(&mut app, "train:finish");
    let handed = app.settled_table();
    assert_eq!(handed["observation"]["owner"], "Syndicate");
    assert_eq!(
        handed["observation"]["eligibility"]["government_box"],
        "OperationWithSpecialActivity"
    );
    for action in [":event:unshaded", ":event:shaded"] {
        assert!(
            handed["observation"]["choices"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| {
                    c["id"].as_str().is_some_and(|id| id.ends_with(action))
                        && c["supported"] == true
                }),
            "missing supported {action} for Syndicate"
        );
    }
    app.quit();
}
