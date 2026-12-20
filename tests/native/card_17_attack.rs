//! Play the prepared opening on the native table and through the faction socket.
use super::*;
use super::{
    construct::choose_row,
    faction_seats::M26,
    map_keys::{press, tab_to},
};

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_santiago_attack_and_ambush_handoff() {
    for ambush in [false, true] {
        let mut app =
            available_forces::unlaunched(if ambush { "ambush-" } else { "attack-" }, "issue-543");
        app.launch_size("3840x2160");
        app.settle();
        let opening = app.revision();
        app.activate("option:attack", opening);
        app.capture("opening-attack-briefing");
        app.choose("attack");
        if !ambush {
            for (space, state, reason) in [
                ("santiago", "blocked", "Attack costs 1 Resource"),
                ("havana", "not-involved", "No 26July Guerrilla"),
                ("oriente", "not-involved", "No enemy piece"),
            ] {
                super::space_reason::hover(
                    &mut app,
                    space,
                    state,
                    Some(reason),
                    &format!("before-payment-{space}"),
                );
            }
        }
        choose_row(&mut app, "transfer");
        app.choose("ask:0:1");
        app.choose("authorize:1");
        if ambush {
            let at = app.revision();
            app.activate("space:santiago", at);
            app.activate("popover:commit", at);
        } else {
            super::space_reason::hover(
                &mut app,
                "santiago",
                "selectable",
                Some("Attack · 1 Resource"),
                "funded-santiago",
            );
            tab_to(&mut app, "space:santiago");
            press(&mut app, "Enter", "space:santiago");
            app.capture("pay-for-santiago");
            tab_to(&mut app, "popover:commit");
            press(&mut app, "Enter", "popover:commit");
        }
        let paid = app.table();
        assert_eq!(paid["observation"]["resources"], json!([5, 0, 5, 15]));
        for space in ["santiago", "oriente"] {
            let inspection = app.point(&format!("space:{space}"));
            assert_eq!(inspection["table"]["status"]["space"], space);
            assert!(inspection["table"]["status"]["reason"].is_null());
            assert!(inspection["table"]["map_targets"].is_null());
            assert_eq!(inspection["observation"], paid["observation"]);
        }
        if ambush {
            let player = app.seat_agent(M26, "26july");
            app.settle_for_agents();
            let (code, before) = app.ask(&["observe", &player]);
            assert_eq!(code, 0);
            let (code, left) = app.ask(&["leave", &player]);
            assert_eq!((code, &left["status"]), (0, &json!("left")));
            let (code, joined) = app.ask(&["join", "26july"]);
            assert_eq!((code, &joined["status"]), (0, &json!("joined")));
            for field in ["revision", "decision", "state"] {
                assert_eq!(joined["view"][field], before["view"][field], "{field}");
            }
            let player = joined["player"].as_str().unwrap();
            app.decide(player, "attack:ambush", "applied");
            app.settle_for_agents();
            app.decide(player, "attack:police", "applied");
            app.settle_for_agents();
            app.decide(player, "attack:troop", "applied");
            app.settle_for_agents();
            app.decide(player, "attack:finish", "applied");
            app.settle_for_agents();
        } else {
            choose_row(&mut app, "attack:roll");
            let landed = app.table();
            assert_eq!(landed["table"]["die"]["face"], 1);
            assert_eq!(landed["table"]["die"]["landed"], true);
            assert!(
                landed["table"]["choice_parts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|part| part["text"] == "Continue Attack")
            );
            let rolled = landed["observation"].clone();
            assert_eq!(rolled["attack"]["Resolved"]["face"], 1);
            app.capture("committed-face");
            app.quit();
            app.launch_size("3840x2160");
            assert_eq!(app.settle()["observation"], rolled);
            let at = app.revision();
            app.activate("kidnap-die:continue", at);
            choose_row(&mut app, "attack:troop");
            choose_row(&mut app, "attack:troop");
            choose_row(&mut app, "attack:finish");
        }
        let handoff = app.settled_table();
        assert_eq!(handoff["observation"]["owner"], "Directorio");
        let choices = handoff["observation"]["choices"].as_array().unwrap();
        for action in ["event:unshaded", "event:shaded"] {
            assert_eq!(
                choices
                    .iter()
                    .any(|c| c["id"].as_str().unwrap().ends_with(action) && c["supported"] == true),
                ambush
            );
        }
        let counts = handoff["table"]["counts"].as_array().unwrap();
        let visible = |name: &str| {
            counts
                .iter()
                .find(|c| c["name"] == name)
                .and_then(|c| c["text"].as_str())
        };
        assert_eq!(
            visible("count:santiago M26 Guerrilla Active"),
            Some(if ambush { "1" } else { "2" })
        );
        assert_eq!(
            visible("count:santiago M26 Guerrilla Underground"),
            Some(if ambush { "2" } else { "1" })
        );
        assert_eq!(
            visible("count:santiago Government Troops Ordinary"),
            ambush.then_some("1")
        );
        assert_eq!(
            visible("count:santiago Government Police Ordinary"),
            (!ambush).then_some("1")
        );
        if ambush {
            let report = &handoff["table"]["newspaper"]["open"]["report"];
            assert_eq!(report["action"], "attack");
            assert_eq!(report["articles"][0]["title"], "Ambush in Santiago de Cuba");
            assert!(
                report["articles"][0]["lines"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("Succeeded without rolling."))
            );
            let titles: Vec<_> = report["articles"]
                .as_array()
                .unwrap()
                .iter()
                .map(|article| article["title"].as_str().unwrap())
                .collect();
            assert!(titles.windows(3).any(|titles| titles
                == [
                    "Target removed",
                    "Target removed",
                    "Captured goods in Santiago de Cuba"
                ]));
            assert_eq!(handoff["table"]["die"], Value::Null);
            assert!(
                handoff["table"]["choice_parts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| p["text"]
                        .as_str()
                        .is_some_and(|s| s.contains("Ambush opened the Event")))
            );
            app.capture("ambush-newspaper");
            let at = app.revision();
            app.activate("edition", at);
        }
        app.capture("directorio-handoff");
        app.quit();
    }
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_havana_attack_and_ambush_handoff() {
    for ambush in [false, true] {
        let prefix = if ambush {
            "havana-ambush-"
        } else {
            "havana-attack-"
        };
        let mut app = available_forces::unlaunched(prefix, "issue-544");
        app.launch_size("3840x2160");
        app.settle();
        choose_row(&mut app, "pass");
        choose_row(&mut app, "directorio:attack");
        if ambush {
            let at = app.revision();
            app.activate("space:havana", at);
            assert_eq!(
                app.table()["table"]["popover"]["card"]["subtitle"],
                "City · Directorio Attack · 5 Resources"
            );
            app.capture("pay-for-havana-pointer");
            app.activate("popover:commit", at);
        } else {
            tab_to(&mut app, "space:havana");
            press(&mut app, "Enter", "space:havana");
            assert_eq!(
                app.table()["table"]["popover"]["card"]["subtitle"],
                "City · Directorio Attack · 5 Resources"
            );
            app.capture("pay-for-havana-keyboard");
            tab_to(&mut app, "popover:commit");
            press(&mut app, "Enter", "popover:commit");
        }
        let paid = app.settled_table();
        assert_eq!(paid["observation"]["owner"], "Directorio");
        assert_eq!(paid["observation"]["resources"], json!([6, 1, 4, 15]));
        app.capture("havana-ordinary-or-ambush");

        if ambush {
            let player = app.seat_agent(super::faction_seats::DIRECTORIO, "directorio");
            app.settle_for_agents();
            let (code, before) = app.ask(&["observe", &player]);
            assert_eq!(code, 0);
            let (_, left) = app.ask(&["leave", &player]);
            assert_eq!(left["status"], "left");
            let (_, joined) = app.ask(&["join", "directorio"]);
            assert_eq!(joined["status"], "joined");
            for field in ["revision", "decision", "state"] {
                assert_eq!(joined["view"][field], before["view"][field]);
            }
            let player = joined["player"].as_str().unwrap();
            app.decide(player, "attack:ambush", "applied");
            app.settle_for_agents();
            app.capture("havana-ambush-targets");
            for action in ["attack:police", "attack:troop", "attack:finish"] {
                app.decide(player, action, "applied");
                app.settle_for_agents();
            }
        } else {
            choose_row(&mut app, "attack:roll");
            let landed = app.table();
            assert_eq!(landed["table"]["die"]["face"], 1);
            let rolled = landed["observation"].clone();
            let die = landed["table"]["die"]["text"].as_array().unwrap();
            assert!(die.iter().any(|part| {
                part["part"] == "kidnap-result title" && part["text"] == "Directorio rolls 1"
            }));
            assert!(die.iter().any(|part| {
                part["part"] == "panel title" && part["text"] == "Directorio · Attack · Havana"
            }));
            app.capture("havana-committed-roll");
            app.quit();
            app.launch_size("3840x2160");
            assert_eq!(app.settle()["observation"], rolled);
            let at = app.revision();
            app.activate("kidnap-die:continue", at);
            for action in ["attack:troop", "attack:police", "attack:finish"] {
                choose_row(&mut app, action);
            }
        }
        let done = app.settled_table();
        assert_eq!(done["observation"]["owner"], "Government");
        let choices = done["observation"]["choices"].as_array().unwrap();
        assert_eq!(
            choices
                .iter()
                .any(|c| c["id"].as_str().unwrap().ends_with("event:shaded")
                    && c["supported"] == true),
            ambush
        );
        let counts = done["table"]["counts"].as_array().unwrap();
        for (name, value) in [
            ("count:havana Government Troops Ordinary", "5"),
            ("count:havana Government Police Ordinary", "3"),
            ("count:havana Syndicate Casino Open", "1"),
            (
                "count:havana Directorio Guerrilla Active",
                if ambush { "1" } else { "2" },
            ),
            (
                "count:havana Directorio Guerrilla Underground",
                if ambush { "2" } else { "1" },
            ),
        ] {
            assert!(
                counts
                    .iter()
                    .any(|count| count["name"] == name && count["text"] == value),
                "{name} should show {value}"
            );
        }
        app.capture("havana-resolved-government-offer");
        app.quit();
    }
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_camaguey_limited_attack_after_rally() {
    let mut app = available_forces::unlaunched("camaguey-attack-", "issue-544");
    // Make the Limited offer using the checked decisions from the prepared opening.
    let mut play = cuba_libre_unfolded::save::Session::create_seeded(&app.save, 19).unwrap();
    for action in [
        "rally",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "paid-rally:camaguey-province:place:1",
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
    choose_row(&mut app, "directorio:attack");
    let open = app.settled_table();
    let choices = open["observation"]["choices"].as_array().unwrap();
    for action in ["attack:havana", "attack:camaguey-province"] {
        assert!(
            choices
                .iter()
                .any(|c| { c["id"].as_str().unwrap().ends_with(action) && c["supported"] == true })
        );
    }
    choose_row(&mut app, "back-to-choice");
    assert_eq!(app.table()["observation"]["attack"], Value::Null);
    assert_eq!(app.table()["observation"]["resources"][2], 5);
    choose_row(&mut app, "directorio:attack");
    let before_pay = app.revision();
    app.activate("space:camaguey-province", before_pay);
    app.capture("limited-attack-camaguey-payment");
    app.activate("popover:commit", before_pay);
    let paid = app.settled_table();
    assert_eq!(paid["observation"]["resources"][2], 4);
    assert!(paid["table"]["map_targets"].is_null());
    assert!(
        !paid["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| { c["id"].as_str().unwrap().ends_with("attack:ambush") })
    );
    app.capture("limited-attack-paid-no-ambush");

    let player = app.seat_agent(super::faction_seats::DIRECTORIO, "directorio");
    app.offers_nothing();
    let saved = app.save_bytes();
    let (code, stale) = app.ask(&[
        "choose",
        &player,
        &before_pay.to_string(),
        &format!("{before_pay}:attack:havana"),
    ]);
    assert_eq!((code, &stale["status"]), (1, &json!("refused")), "{stale}");
    assert_eq!(app.save_bytes(), saved);
    app.decide(&player, "attack:roll", "applied");
    let landed = app.settle_for_agents();
    assert_eq!(landed["table"]["die"]["face"], 1);
    let at = app.revision();
    app.activate("kidnap-die:continue", at);
    let saved = app.save_bytes();
    app.decide(&player, "attack:finish", "refused");
    assert_eq!(app.save_bytes(), saved);
    app.capture("limited-attack-guerrilla-target");
    app.decide(&player, "attack:guerrilla", "applied");
    app.settle_for_agents();
    app.decide(&player, "attack:finish", "applied");
    let done = app.settle_for_agents();
    assert!(done["observation"]["eligibility"]["next_card"].is_array());
    assert_eq!(
        done["observation"]["eligibility"]["directorio_box"],
        "LimitedOperation"
    );
    app.capture("limited-attack-settlement");
    if !done["table"]["newspaper"]["open"].is_null() {
        app.key("Escape");
    }
    let panel = app.settled_table();
    assert!(panel["table"]["newspaper"]["open"].is_null());
    let parts = panel["table"]["choice_parts"].as_array().unwrap();
    assert!(parts.iter().any(|part| {
        part["part"] == "execution-heading" && part["text"] == "Directorio · Limited Attack ended"
    }));
    assert!(parts.iter().any(|part| {
        part["part"] == "execution-subtitle"
            && part["text"]
                .as_str()
                .is_some_and(|text| text.contains("Eligibility adjusted"))
    }));
    assert!(parts.iter().any(|part| {
        part["part"] == "eligibility-record:directorio"
            && part["text"] == "Directorio · Ineligible for card 18 · executed Attack"
    }));
    app.capture("limited-attack-ended-panel");
    app.quit();
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_limited_attack_after_santiago_attack() {
    let mut app = available_forces::unlaunched("two-attacks-", "issue-544");
    let mut play = cuba_libre_unfolded::save::Session::create_seeded(&app.save, 19).unwrap();
    for action in [
        "attack",
        "transfer",
        "ask:0:1",
        "authorize:1",
        "attack:santiago",
        "attack:ambush",
        "attack:troop",
        "attack:police",
        "attack:finish",
    ] {
        let view = play.observe();
        let choice = view.choices.iter().find(|c| c.action() == action).unwrap();
        play.submit(choice.owner, view.revision, &choice.id)
            .unwrap();
    }
    drop(play);
    app.launch_size("3840x2160");
    let opening = app.settled_table();
    for (action, operation) in [
        ("limited-operation", "Rally"),
        ("march", "March"),
        ("attack", "Attack"),
        ("terror", "Terror"),
    ] {
        let label = format!("option:directorio:{action}-label");
        assert_eq!(
            choice_part(&opening, &label)["text"],
            format!("{operation} · Limited Operation")
        );
    }
    choice_part(&opening, "section:event");
    choose_row(&mut app, "directorio:attack");
    check_attack_panel(&app.settled_table(), &["back-to-choice"]);
    app.capture("santiago-havana-attack-selecting-panel");
    choose_row(&mut app, "back-to-choice");
    assert!(app.settled_table()["observation"]["attack"].is_null());
    choose_row(&mut app, "directorio:attack");
    let before_pay = app.revision();
    app.activate("space:havana", before_pay);
    app.activate("popover:commit", before_pay);
    check_attack_panel(&app.settled_table(), &["attack:roll"]);
    app.capture("santiago-havana-attack-paid-panel");
    choose_row(&mut app, "attack:roll");
    let landed = app.settled_table();
    assert_eq!(landed["table"]["die"]["face"], 1);
    let rolled = app.revision();
    app.activate("kidnap-die:continue", rolled);
    check_attack_panel(&app.settled_table(), &["attack:troop", "attack:police"]);
    app.capture("santiago-havana-attack-removals-panel");
    choose_row(&mut app, "attack:troop");
    check_attack_panel(&app.settled_table(), &["attack:police"]);
    choose_row(&mut app, "attack:police");
    check_attack_panel(&app.settled_table(), &["attack:finish"]);
    app.capture("santiago-havana-attack-finish-panel");
    choose_row(&mut app, "attack:finish");
    let finished = app.settled_table();
    if !finished["table"]["newspaper"]["open"].is_null() {
        app.key("Escape");
    }
    let panel = app.settled_table();
    assert!(panel["table"]["newspaper"]["open"].is_null());
    app.capture("santiago-havana-attack-ended-panel");
    let parts = panel["table"]["choice_parts"].as_array().unwrap();
    for (faction, name) in [("26july", "26July"), ("directorio", "Directorio")] {
        let row = parts
            .iter()
            .find(|part| part["part"] == format!("eligibility-record:{faction}"))
            .unwrap();
        assert_eq!(
            row["text"],
            format!("{name} · Ineligible for card 18 · executed Attack")
        );
    }
    app.quit();
}

fn check_attack_panel(view: &Value, actions: &[&str]) {
    let parts = view["table"]["choice_parts"].as_array().unwrap();
    assert!(
        parts.iter().all(|part| {
            part["part"] != "section:event" && part["part"] != "section:operations"
        }),
        "active Attack should have no menu section headings"
    );
    let instruction = choice_part(view, "attack instruction");
    let mut bottom = rect_of(&instruction["bounds"])[3];
    for action in actions {
        let row = choice_part(view, &format!("option:{action}"));
        let [_, top, _, row_bottom] = rect_of(&row["bounds"]);
        assert!(
            top >= bottom,
            "{action} at {top} overlaps the preceding content ending at {bottom}"
        );
        bottom = row_bottom;
    }
}
