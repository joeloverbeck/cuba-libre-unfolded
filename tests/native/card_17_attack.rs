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
