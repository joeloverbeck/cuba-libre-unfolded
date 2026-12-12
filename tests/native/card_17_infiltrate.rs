//! #547: Infiltrate through the native table and the faction seat.
use super::{construct::choose_row, faction_seats::M26, *};

fn funded_open_operation(app: &Native, operation: &str) {
    let mut play = cuba_libre_unfolded::save::Session::create_seeded(&app.save, SEED).unwrap();
    for action in [operation, "transfer", "ask:3:1", "authorize:1"] {
        let seen = play.observe();
        let choice = seen
            .choices
            .iter()
            .find(|choice| choice.action() == action)
            .unwrap();
        play.submit(choice.owner, seen.revision, &choice.id)
            .unwrap();
    }
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_infiltrate_before_rally_reopens_the_target_and_owed_space() {
    let mut app = available_forces::unlaunched("infiltrate-rally-", "issue-547");
    funded_open_operation(&app, "rally");
    app.launch_size("3840x2160");
    app.settle();
    choose_row(&mut app, "infiltrate");
    let selection = app.settled_table();
    assert_eq!(selection["observation"]["infiltrate_open"], true);
    let actions = selection["observation"]["choices"].as_array().unwrap();
    assert!(actions.iter().any(|choice| {
        choice["id"]
            .as_str()
            .unwrap()
            .ends_with(":infiltrate:santiago:replace")
    }));
    assert!(!actions.iter().any(|choice| {
        choice["id"]
            .as_str()
            .unwrap()
            .ends_with(":infiltrate:las-villas:remove")
    }));
    let revision = app.revision();
    app.activate("space:santiago", revision);
    app.activate("popover:row:infiltrate:santiago:replace", revision);
    app.capture("santiago-infiltrate-preview");
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], selection["observation"]);
    let result = app.pick("santiago", "infiltrate:santiago:replace");
    assert_eq!(result["observation"]["infiltrate_open"], false);
    let counts = result["table"]["counts"].as_array().unwrap();
    assert!(counts.iter().any(
        |count| count["name"] == "count:santiago M26 Guerrilla Underground" && count["text"] == "3"
    ));
    assert!(
        !counts
            .iter()
            .any(|count| count["name"] == "count:santiago Government Police Ordinary")
    );
    assert_eq!(result["observation"]["owner"], "M26");
    let owed = result["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|choice| {
            choice["id"]
                .as_str()
                .unwrap()
                .ends_with(":paid-rally:finish")
        })
        .unwrap();
    assert_eq!(owed["supported"], false);
    app.capture("santiago-infiltrate-rally-owed");
    app.pick("oriente", "paid-rally:oriente:place:1");
    choose_row(&mut app, "paid-rally:finish");
    let directorio = app.settled_table();
    assert_eq!(directorio["observation"]["owner"], "Directorio");
    assert_eq!(
        directorio["observation"]["eligibility"]["m26_box"],
        "OperationWithSpecialActivity"
    );
    assert!(
        directorio["observation"]["next"]["options"]
            .as_array()
            .unwrap()
            .iter()
            .any(|option| option == "Event")
    );
    app.capture("rally-infiltrate-directorio-offer");
    choose_row(&mut app, "event:shaded");
    assert_eq!(app.table()["observation"]["executing"], "Directorio");
}

fn assert_march_panel(view: &Value, actions: &[&str]) {
    let parts = view["table"]["choice_parts"].as_array().unwrap();
    let instruction = choice_part(view, "march instruction");
    for action in actions {
        let choice = view["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|choice| choice["id"].as_str().unwrap().split_once(':').unwrap().1 == *action)
            .unwrap();
        let label = choice_part(view, &format!("option:{action}-label"));
        assert_eq!(
            label["text"], choice["label"],
            "drawn March label for {action}"
        );
        assert!(
            label["bounds"][1].as_f64().unwrap() >= instruction["bounds"][3].as_f64().unwrap(),
            "March instruction overlaps {action}"
        );
    }
    assert!(
        parts
            .iter()
            .all(|part| !part["part"].as_str().unwrap().starts_with("section:")),
        "an active March has no opening menu headings"
    );
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_infiltrates_after_march_opens_las_villas() {
    let mut app = available_forces::unlaunched("infiltrate-march-", "issue-547");
    funded_open_operation(&app, "march");
    app.launch_size("3840x2160");
    let opening = app.settled_table();
    assert_march_panel(
        &opening,
        &[
            "transfer",
            "remove",
            "march:finish",
            "infiltrate",
            "back-to-choice",
        ],
    );
    app.capture("march-opening-panel");
    let player = app.seat_agent(M26, "26july");
    for action in [
        "march:origin:oriente",
        "march:destination:camaguey-province",
        "march:group:1:0",
        "march:resolve-plan",
        "infiltrate",
        "infiltrate:las-villas:remove",
    ] {
        app.decide(&player, action, "applied");
        let settled = app.settle_for_agents();
        if action == "march:group:1:0" {
            assert_march_panel(
                &settled,
                &[
                    "march:finish",
                    "march:resolve-plan",
                    "infiltrate",
                    "march:undo:0",
                ],
            );
        }
    }
    let continued = app.table();
    assert_eq!(continued["observation"]["special_activity"], "Infiltrate");
    assert!(
        continued["table"]["counts"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |count| count["name"] == "count:las-villas Government Troops Ordinary"
                    && count["text"] == "2"
            )
    );
    app.capture("march-infiltrate-las-villas");
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settled_table();
    assert_eq!(reopened["observation"], continued["observation"]);
    let player = app.seat_agent(M26, "26july");
    app.decide(&player, "march:finish", "applied");
    let offer = app.settle_for_agents();
    assert_eq!(offer["observation"]["owner"], "Directorio");
    assert_eq!(
        offer["observation"]["eligibility"]["m26_box"],
        "OperationWithSpecialActivity"
    );
    assert!(
        offer["observation"]["next"]["options"]
            .as_array()
            .unwrap()
            .iter()
            .any(|option| option == "Limited Operation")
    );
    app.capture("march-infiltrate-directorio-offer");
}
