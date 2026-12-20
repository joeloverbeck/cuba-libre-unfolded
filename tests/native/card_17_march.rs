//! #546: March through the native map and the faction seat.
use super::{
    construct::choose_row,
    faction_seats::{DIRECTORIO, M26},
    map_keys::{press, tab_to},
    *,
};

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_limited_march_plans_on_the_map_and_finishes_from_the_faction_seat() {
    let mut app = available_forces::unlaunched("limited-march-", "issue-546");
    let mut play = cuba_libre_unfolded::save::Session::create_seeded(&app.save, 19).unwrap();
    for action in [
        "rally",
        "transfer",
        "ask:0:1",
        "authorize:1",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
    ] {
        let view = play.observe();
        let choice = view.choices.iter().find(|c| c.action() == action).unwrap();
        play.submit(choice.owner, view.revision, &choice.id)
            .unwrap();
    }
    drop(play);
    app.launch_size("3840x2160");
    app.settle();
    choose_row(&mut app, "directorio:march");

    let revision = app.revision();
    app.activate("space:havana", revision);
    app.activate("popover:commit", revision);

    tab_to(&mut app, "space:la-habana");
    press(&mut app, "Enter", "space:la-habana");
    tab_to(&mut app, "popover:commit");
    press(&mut app, "Enter", "popover:commit");

    let revision = app.revision();
    app.activate("space:la-habana", revision);
    app.activate("popover:row:march:group:2:0", revision);
    let quantity = app.settled_table();
    let plan = quantity["table"]["popover"]["card"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["chosen"] == true)
        .unwrap();
    assert_eq!(plan["head"], "Plan · Havana → La Habana · 2 Underground");
    assert_eq!(plan["button"], "Plan move");
    app.capture("march-quantity-and-activation");
    app.activate("popover:commit", revision);

    let plan = app.settled_table();
    assert_eq!(plan["observation"]["resources"][2], 5);
    let finish = plan["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"].as_str().unwrap().ends_with(":march:finish"))
        .unwrap();
    assert_eq!(finish["preview"]["resources"][0]["to"], 4);
    assert!(finish["preview"]["removed"].as_array().unwrap().is_empty());
    let effects = finish["preview"]["on_commit"].as_array().unwrap();
    assert!(
        effects
            .iter()
            .any(|effect| effect == "Havana → La Habana · 2 Underground")
    );
    assert!(
        effects
            .iter()
            .all(|effect| !effect.as_str().unwrap().contains("Guerrillas placed"))
    );
    assert!(
        effects
            .iter()
            .any(|effect| effect.as_str().unwrap().contains("executed March"))
    );
    let revision = app.revision();
    app.activate("option:march:finish", revision);
    app.capture("limited-march-before-commit");

    app.quit();
    app.launch_size("3840x2160");
    app.settle();
    assert_eq!(app.table()["observation"], plan["observation"]);
    let player = app.seat_agent(DIRECTORIO, "directorio");
    app.offers_nothing();
    app.decide(&player, "march:finish", "applied");
    let settled = app.settle_for_agents();
    assert_eq!(settled["observation"]["resources"][2], 4);
    assert_eq!(
        settled["observation"]["eligibility"]["directorio_box"],
        "LimitedOperation"
    );
    assert!(
        settled["table"]["counts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|count| {
                count["name"] == "count:la-habana Directorio Guerrilla Underground"
                    && count["text"] == "2"
            })
    );
    assert_eq!(
        choice_part(&settled, "execution-heading")["text"],
        "Directorio · Limited March ended"
    );
    app.capture("limited-march-settled");
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settled_table();
    assert_eq!(reopened["observation"], settled["observation"]);
    assert_eq!(
        choice_part(&reopened, "execution-heading")["text"],
        "Directorio · Limited March ended"
    );
    if !reopened["table"]["newspaper"]["open"].is_null() {
        app.key("Escape");
    }
    let pact = app.choose("advance-card");
    assert_eq!(pact["observation"]["current_card"], 18);
    assert_eq!(pact["observation"]["owner"], "Government");
    assert_eq!(pact["observation"]["resources"][2], 4);
    assert!(
        pact["observation"]["operation"]
            .as_str()
            .unwrap()
            .contains("Government is 1st Eligible on card 18")
    );
    app.capture("march-pact-government-opening");
    app.quit();
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_26july_faction_seat_can_plan_and_finish_free_march() {
    let mut app = available_forces::unlaunched("free-march-", "issue-546");
    app.launch_size("3840x2160");
    app.settle();
    let player = app.seat_agent(M26, "26july");
    for action in [
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
    ] {
        app.decide(&player, action, "applied");
        app.settle_for_agents();
    }
    let done = app.table();
    assert_eq!(done["observation"]["owner"], "Directorio");
    assert_eq!(
        done["observation"]["operation"],
        "26July finished March: Operation Only recorded"
    );
    assert_eq!(done["observation"]["next"]["role"], "2nd Eligible");

    assert_eq!(done["observation"]["resources"][1], 0);
    assert!(
        done["table"]["counts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|count| {
                count["name"] == "count:ec-oriente-sierra M26 Guerrilla Underground"
                    && count["text"] == "1"
            })
    );
    app.capture("free-march-to-economic-center");
    app.quit();
}
