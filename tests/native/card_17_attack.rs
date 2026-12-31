//! Play the prepared opening on the native table and through the faction socket.
use super::construct::choose_row;
use super::*;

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
        "attack:remove:government:troops",
        "attack:remove:government:police",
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
    check_attack_panel(
        &app.settled_table(),
        &[
            "attack:remove:government:troops",
            "attack:remove:government:police",
        ],
    );
    app.capture("santiago-havana-attack-removals-panel");
    choose_row(&mut app, "attack:remove:government:troops");
    check_attack_panel(&app.settled_table(), &["attack:remove:government:police"]);
    choose_row(&mut app, "attack:remove:government:police");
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
    let mut before = rect_of(&instruction["bounds"]);
    let content = before[3];
    for action in actions {
        let option = choice_part(view, &format!("option:{action}"));
        let bounds = rect_of(&option["bounds"]);
        let [left, top, ..] = bounds;
        // An option row stands below the one before it, and an enemy piece may stand beside it.
        assert!(
            top >= content && (top >= before[3] || left >= before[2]),
            "{action} at {bounds:?} overlaps the preceding content at {before:?}"
        );
        before = bounds;
    }
}
