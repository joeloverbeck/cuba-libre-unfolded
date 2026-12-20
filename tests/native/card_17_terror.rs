//! #549, the prepared Directorio Terror routes through both native controllers.
use super::{construct::choose_row, faction_seats::DIRECTORIO, *};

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

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_directorio_terror_reopens_havana_and_reaches_governments_limited_offer() {
    let mut app = available_forces::unlaunched("directorio-terror-", "issue-549");
    prepare(&app, &["pass"]);
    app.launch_size("3840x2160");
    app.settle();
    choose_row(&mut app, "directorio:terror");
    let view = app.settled_table();
    assert_eq!(view["observation"]["owner"], "Directorio");
    let assassinate = view["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| {
            row["id"]
                .as_str()
                .is_some_and(|id| id.ends_with(":directorio:assassinate"))
        })
        .unwrap();
    assert_eq!(assassinate["supported"], false);
    assert!(
        assassinate["explanation"]
            .as_str()
            .unwrap()
            .contains("No qualifying Terror space")
    );
    app.capture("directorio-terror-open");
    let paid = app.pick("havana", "directorio:terror:havana");
    assert_eq!(space(&paid, "havana")["support"], 1);
    assert_eq!(space(&paid, "havana")["terror"], 1);
    assert_eq!(
        paid["observation"]["resources"][Faction::Directorio as usize],
        4
    );
    app.capture("directorio-terror-havana");
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], paid["observation"]);
    let both = app.pick("camaguey-province", "directorio:terror:camaguey-province");
    assert_eq!(space(&both, "camaguey-province")["support"], 0);
    assert_eq!(space(&both, "camaguey-province")["terror"], 1);
    assert_eq!(
        both["observation"]["resources"][Faction::Directorio as usize],
        3
    );
    app.capture("directorio-terror-both");
    choose_row(&mut app, "directorio:terror:finish");
    let offer = app.settled_table();
    assert_eq!(offer["observation"]["owner"], "Government");
    assert_eq!(
        offer["observation"]["eligibility"]["directorio_box"],
        "OperationOnly"
    );
    app.capture("directorio-terror-government-offer");
    app.quit();
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_directorio_terror_after_the_event_settles() {
    let mut app = available_forces::unlaunched("directorio-terror-seat-", "issue-549");
    prepare(&app, &["event:shaded", "resolve-shaded"]);
    app.launch_size("3840x2160");
    app.settle();
    let player = app.seat_agent(DIRECTORIO, "directorio");
    app.decide(&player, "directorio:terror", "applied");
    app.decide(&player, "directorio:assassinate", "refused");
    app.decide(&player, "directorio:terror:camaguey-province", "applied");
    app.decide(&player, "directorio:terror:havana", "applied");
    app.decide(&player, "directorio:terror:finish", "applied");
    let report = app.settle_for_agents();
    assert_eq!(
        report["observation"]["resources"][Faction::Directorio as usize],
        3
    );
    assert_eq!(space(&report, "havana")["support"], 1);
    assert_eq!(space(&report, "camaguey-province")["support"], 0);
    let actions = report["observation"]["eligibility"]["card_actions"]
        .as_array()
        .unwrap();
    assert_eq!(actions.len(), 2);
    let edition = &report["table"]["newspaper"]["open"]["report"];
    assert!(
        edition["articles"]
            .as_array()
            .unwrap()
            .iter()
            .any(|article| article["title"] == "Terror in Camagüey Province"),
        "{edition}"
    );
    app.capture("directorio-terror-seat-edition");
    app.quit();
}
