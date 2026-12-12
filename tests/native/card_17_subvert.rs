//! #548: Directorio's Subvert through the native table and the faction seat.
use super::{construct::choose_row, faction_seats::DIRECTORIO, *};

/// Plays 26July's opening Pass and opens Directorio's `operation` headlessly, as the
/// prepared lead-up the native routes start from.
fn opened(app: &Native, operation: &str) {
    let mut play = cuba_libre_unfolded::save::Session::create_seeded(&app.save, SEED).unwrap();
    for action in ["pass", operation] {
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

fn space<'a>(view: &'a Value, id: &str) -> &'a Value {
    view["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == id)
        .unwrap()
}

fn offered(view: &Value) -> Vec<String> {
    view["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|choice| choice["supported"] == true)
        .map(|choice| {
            choice["id"]
                .as_str()
                .unwrap()
                .split_once(':')
                .unwrap()
                .1
                .to_owned()
        })
        .collect()
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_subvert_before_rally_reopens_the_target_and_owed_space() {
    let mut app = available_forces::unlaunched("subvert-rally-", "issue-548");
    opened(&app, "directorio:rally");
    app.launch_size("3840x2160");
    app.settle();
    choose_row(&mut app, "subvert");
    let selection = app.settled_table();
    assert_eq!(selection["observation"]["subvert_open"], true);
    assert_eq!(
        choice_part(&selection, "subvert-map-line")["text"],
        "Choose a Directorio-Controlled Province on the map to Subvert."
    );
    let targets: Vec<String> = offered(&selection)
        .into_iter()
        .filter(|action| action.starts_with("subvert:") && action != "subvert:cancel")
        .collect();
    assert_eq!(targets, ["subvert:camaguey-province"]);
    let revision = app.revision();
    app.activate("space:camaguey-province", revision);
    let preview = app.activate("popover:row:subvert:camaguey-province", revision);
    assert_eq!(preview["table"]["popover"]["space"], "camaguey-province");
    app.capture("camaguey-subvert-preview");
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], selection["observation"]);
    let result = app.pick("camaguey-province", "subvert:camaguey-province");
    assert_eq!(result["observation"]["subvert_open"], false);
    assert_eq!(result["observation"]["special_activity"], "Subvert");
    assert_eq!(
        result["observation"]["resources"][Faction::Directorio as usize],
        6
    );
    assert_eq!(space(&result, "camaguey-province")["support"], 0);
    assert_eq!(result["observation"]["owner"], "Directorio");
    let actions = offered(&result);
    assert!(!actions.iter().any(|action| action == "paid-rally:finish"));
    assert!(!actions.iter().any(|action| action == "subvert"));
    app.capture("camaguey-subvert-rally-owed");
    app.pick("matanzas", "paid-rally:matanzas:place:1");
    choose_row(&mut app, "paid-rally:finish");
    let government = app.settled_table();
    assert_eq!(government["observation"]["owner"], "Government");
    assert_eq!(
        government["observation"]["eligibility"]["directorio_box"],
        "OperationWithSpecialActivity"
    );
    assert!(
        government["observation"]["next"]["options"]
            .as_array()
            .unwrap()
            .iter()
            .any(|option| option == "Event")
    );
    app.capture("rally-subvert-government-offer");
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_subverts_la_habana_after_moving_both_guerrillas() {
    let mut app = available_forces::unlaunched("subvert-march-", "issue-548");
    opened(&app, "directorio:march");
    app.launch_size("3840x2160");
    app.settle();
    let player = app.seat_agent(DIRECTORIO, "directorio");
    for action in [
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:2:0",
        "march:resolve-plan",
        "subvert",
    ] {
        app.decide(&player, action, "applied");
    }
    let selection = app.settle_for_agents();
    assert_eq!(selection["observation"]["subvert_open"], true);
    let targets: Vec<String> = offered(&selection)
        .into_iter()
        .filter(|action| action.starts_with("subvert:") && action != "subvert:cancel")
        .collect();
    assert_eq!(targets, ["subvert:la-habana", "subvert:camaguey-province"]);
    app.decide(&player, "subvert:la-habana", "applied");
    let continued = app.settle_for_agents();
    assert_eq!(continued["observation"]["special_activity"], "Subvert");
    assert_eq!(
        continued["observation"]["resources"][Faction::Directorio as usize],
        5
    );
    assert_eq!(space(&continued, "la-habana")["support"], 0);
    assert!(
        continued["table"]["counts"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |count| count["name"] == "count:la-habana Directorio Guerrilla Underground"
                    && count["text"] == "2"
            )
    );
    app.capture("march-subvert-la-habana");
    app.quit();

    app.launch_size("3840x2160");
    let reopened = app.settled_table();
    assert_eq!(reopened["observation"], continued["observation"]);
    let player = app.seat_agent(DIRECTORIO, "directorio");
    app.decide(&player, "subvert", "refused");
    app.decide(&player, "march:finish", "applied");
    let offer = app.settle_for_agents();
    assert_eq!(offer["observation"]["owner"], "Government");
    assert_eq!(
        offer["observation"]["eligibility"]["directorio_box"],
        "OperationWithSpecialActivity"
    );
    app.capture("march-subvert-government-offer");
}
