//! #523: Directorio's paid Rally on *Alberto Bayo* (card 17), played through the
//! development seat and a real faction socket at 3840 × 2160.
use super::*;
use super::{
    construct::choose_row,
    faction_seats::{DIRECTORIO, GOVERNMENT},
    map_keys::{press, tab_to},
    space_reason::hover,
};
use std::fs;
use unfolded_record_replacement::previous_path;

fn guerrillas_in(view: &Value, space: &str, faction: &str) -> u64 {
    view["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == space)
        .unwrap()["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["faction"] == faction && p["kind"] == "Guerrilla")
        .map(|p| p["count"].as_u64().unwrap())
        .sum()
}

/// After 26July Passes, Directorio Rallies as 1st Eligible by pointer in Camagüey
/// Province and Matanzas (5 → 3), the save reopens mid-Rally, and **Finish Rally**
/// records Operation Only and wakes Government's socket seat as 2nd Eligible with Pass
/// or a Limited Operation.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; play Directorio's 1st Eligible card-17 Rally at 4K"]
fn native_card_17_directorio_first_eligible_rally_hands_government_the_decision_at_4k() {
    let mut app = available_forces::unlaunched("card-17-dir-rally-", "issue-523");
    app.launch_size("3840x2160");
    app.settle();
    app.choose("pass");
    let menu = app.table();
    assert_eq!(menu["observation"]["owner"], "Directorio");
    assert_eq!(menu["observation"]["resources"], json!([6, 1, 5, 15]));
    let at = app.revision();
    app.activate("option:directorio:rally", at);
    app.capture("card-17-dir-rally-row");
    let open = app.choose("directorio:rally");
    assert_eq!(open["observation"]["executing"], "Directorio");
    assert_eq!(
        choice_part(&open, "choice-heading")["text"],
        "Directorio · Rally"
    );
    hover(
        &mut app,
        "camaguey-province",
        "selectable",
        Some("Rally costs 1 Resource (R 3.3.1)."),
        "card-17-dir-rally-camaguey",
    );
    hover(
        &mut app,
        "sierra-maestra",
        "not-involved",
        Some("Active Opposition blocks Rally."),
        "card-17-dir-rally-active-excluded",
    );
    for space in ["camaguey-province", "matanzas"] {
        let rev = app.revision();
        app.activate(&format!("space:{space}"), rev);
        let pop = app.table();
        assert_eq!(pop["table"]["popover"]["kind"], "paid-rally");
        if space == "matanzas" {
            app.capture("card-17-dir-rally-matanzas-popover");
        }
        app.activate("popover:commit", rev);
    }
    let paid = app.table()["observation"].clone();
    assert_eq!(paid["resources"], json!([6, 1, 3, 15]));
    assert_eq!(guerrillas_in(&paid, "matanzas", "Directorio"), 1);
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], paid);

    let government = app.seat_agent(GOVERNMENT, "government");
    let mut government_wait = app.player("gov-wait", &["wait", &government]);
    app.until_waiting("Government");
    choose_row(&mut app, "paid-rally:finish");
    let handoff = app.table();
    let after = &handoff["observation"];
    assert_eq!(after["owner"], "Government");
    assert_eq!(after["eligibility"]["directorio_box"], "OperationOnly");
    assert_eq!(after["operation"], "Rally ended: Operation Only recorded");
    assert_eq!(
        after["next"]["options"],
        json!(["Pass", "Limited Operation"])
    );
    app.capture("card-17-dir-rally-government-handoff");
    let (code, woke) = app.answered(&mut government_wait);
    assert_eq!((code, &woke["status"]), (0, &json!("decision")), "{woke}");
    assert_eq!(woke["view"]["decision"]["faction"], "Government");
    let report = woke["view"]["results"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|r| r["faction"] == "Directorio")
        .unwrap();
    assert_eq!(report["recorded"], "Operation Only");
    app.quit();
}

/// After 26July's funded Rally in Sierra Maestra, Directorio's socket seat wakes as
/// 2nd Eligible and plays the Limited Rally in Camagüey Province (5 → 4, one
/// Guerrilla). Its second space and stale submissions are refused, and **Finish Rally**
/// settles the card with 26July and Directorio Ineligible; the table shows the Limited
/// Rally panel, the one-space tag and the ended panel, and the settled save reopens
/// exactly. The human then advances by keyboard to Pact of Caracas (one second in,
/// card 19 turns over), which stops at Government's opening decision; Directorio's seat can advance neither before nor
/// after, and a restart resumes card 18's opening (#545).
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; play Directorio's card-17 Limited Rally at 4K"]
fn native_card_17_directorio_limited_rally_settles_and_stops_at_pact_at_4k() {
    let mut app = available_forces::unlaunched("card-17-limited-rally-", "issue-523");
    app.launch_size("3840x2160");
    app.settle();
    choose_row(&mut app, "rally");
    choose_row(&mut app, "transfer");
    app.choose("ask:3:1");
    app.choose("authorize:1");
    tab_to(&mut app, "space:sierra-maestra");
    press(&mut app, "Enter", "space:sierra-maestra");
    tab_to(&mut app, "popover:quantity:4");
    press(&mut app, "Enter", "popover:quantity:4");
    tab_to(&mut app, "popover:commit");
    press(&mut app, "Enter", "popover:commit");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([6, 0, 5, 14])
    );

    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let mut directorio_wait = app.player("dir-wait", &["wait", &directorio]);
    app.until_waiting("Directorio");
    choose_row(&mut app, "paid-rally:finish");
    let (code, woke) = app.answered(&mut directorio_wait);
    assert_eq!((code, &woke["status"]), (0, &json!("decision")), "{woke}");
    let ids: Vec<(&str, bool)> = woke["view"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["id"].as_str().unwrap(), c["supported"].as_bool().unwrap()))
        .collect();
    assert!(
        ids.iter()
            .any(|(id, ok)| id.ends_with(":directorio:limited-operation") && *ok),
        "{ids:?}"
    );
    let at = app.revision();
    app.activate("option:directorio:limited-operation", at);
    app.capture("card-17-limited-rally-row");
    // A pinned briefing would hold the agent's choice: unpin it first.
    app.key("Escape");
    app.settle_for_agents();

    app.decide(&directorio, "directorio:limited-operation", "applied");
    let open = app.settle_for_agents();
    assert_eq!(
        open["observation"]["operation"],
        "Directorio executes Limited Rally"
    );
    app.capture("card-17-limited-rally-open");
    app.decide(
        &directorio,
        "paid-rally:camaguey-province:place:1",
        "applied",
    );
    let paid = app.settle_for_agents();
    assert_eq!(paid["observation"]["resources"], json!([6, 0, 4, 14]));
    app.decide(&directorio, "paid-rally:matanzas:place:1", "refused");
    hover(
        &mut app,
        "matanzas",
        "not-involved",
        Some("Limited Rally: 1 space (R 2.3.5)."),
        "card-17-limited-rally-one-space",
    );
    let paid = app.table()["observation"].clone();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], paid);

    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    app.decide(&directorio, "paid-rally:finish", "applied");
    let settled = app.settle_for_agents();
    let edition_open = !settled["table"]["newspaper"]["open"].is_null();
    if edition_open {
        let at = app.revision();
        app.activate("edition", at);
    }
    let settled = app.table();
    let end = &settled["observation"];
    assert_eq!(end["eligibility"]["directorio_box"], "LimitedOperation");
    let eligible: Vec<bool> = end["eligibility"]["next_card"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["eligible"].as_bool().unwrap())
        .collect();
    assert_eq!(eligible, [true, false, false, true]);
    assert_only_advance(end);
    assert_eq!(
        note_words(&settled, "ended-note:earlier-action"),
        "26July executed Rally (R 2.3.4)."
    );
    assert_eq!(
        note_words(&settled, "ended-note:boundary"),
        "Pact of Caracas opens with Government as 1st Eligible. This build stops at that decision."
    );
    app.capture("card-17-limited-rally-settled");
    let end = end.clone();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], end);

    // #545: Government is 1st Eligible for Pact of Caracas on a board this build has
    // not played on card 18. Directorio's seat cannot turn the card; the human turns it
    // by keyboard, and the build stops at Government's opening decision.
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    app.decide(&directorio, "advance-card", "refused");
    let revision = app.revision();
    let saved = fs::read(&app.save).unwrap();
    let control = format!("{revision}:advance-card");
    tab_to(&mut app, &control);
    app.request(
        json!({"op":"key","revision":revision,"key":"Enter","focused":control}),
        true,
    );
    // One second in, card 18 has landed on the played pile and card 19 turns over.
    let turning = card_advance::advance_to(&mut app, 1.0);
    assert_eq!(turning["observation"]["revision"], revision + 1);
    let flying = &turning["table"]["piles"]["advance"];
    assert_eq!(
        (&flying["card"], &flying["step"]),
        (&json!(19), &json!("turning"))
    );
    app.capture("card-18-turning");
    app.request(json!({"op":"settle"}), true);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    let landed = app.table();
    assert_eq!(landed["table"]["piles"]["advance"], Value::Null);
    card_piles::assert_piles(&landed, 19, 33, 18, 19);
    let opening = &landed["observation"];
    assert_eq!(opening["owner"], "Government");
    assert_eq!(opening["eligibility"]["first"], "Government");
    assert_eq!(opening["eligibility"]["second"], "Syndicate");
    assert_eq!(opening["resources"], end["resources"]);
    assert_eq!(opening["spaces"], end["spaces"]);
    assert!(opening["choices"].as_array().unwrap().is_empty());
    assert!(opening["paid_rally"].is_null());
    assert_eq!(
        opening["operation"],
        "Government is 1st Eligible on card 18. This build stops at that decision."
    );
    assert_eq!(
        landed["table"]["notice"],
        "Pact of Caracas is current. Government is 1st Eligible; this build stops at that decision. Saved."
    );
    // The panel itself says where the build stops, after the notice fades.
    assert!(
        choice_part(&landed, "choice-subtitle")["text"]
            .as_str()
            .unwrap()
            .ends_with("\nThis build stops at this decision"),
        "{}",
        choice_part(&landed, "choice-subtitle")
    );
    assert_eq!(
        choice_part(&landed, "choice-commit-label")["text"],
        "This build stops here"
    );
    app.capture("card-18-stops-at-government");
    card_piles::assert_piles_drawn(&app, "card-18-stops-at-government", &landed);
    // The faction seat is told where the build stops and cannot act or advance again.
    let mut observed = app.player("dir-observe", &["observe", &directorio]);
    let (_, told) = app.answered(&mut observed);
    assert_eq!(told["view"]["decision"]["stands"], "build-ends");
    assert_eq!(told["view"]["decision"]["faction"], "Government");
    assert!(
        told["view"]["decision"]["note"]
            .as_str()
            .unwrap()
            .starts_with("Government is 1st Eligible on Pact of Caracas. This build stops here")
    );
    app.decide(&directorio, "advance-card", "refused");
    let opening = opening.clone();
    app.quit();
    // A restart resumes card 18's opening without turning another card.
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], opening);
    app.quit();
}
