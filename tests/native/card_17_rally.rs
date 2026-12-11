//! #522: 26July's paid Rally at the card-17 opening, played through the development
//! seat and real faction sockets at 3840 × 2160.
use super::*;
use super::{
    construct::choose_row,
    faction_seats::{DIRECTORIO, SYNDICATE},
    map_keys::{press, tab_to},
    space_reason::hover,
};

/// From the untouched opening: Rally chosen with the pointer commits nothing; a
/// request to Syndicate wakes its socket seat and is withdrawn by going back; a second
/// request is authorized by Syndicate's socket; 26July pays Sierra Maestra for four
/// Guerrillas with the keyboard; Finish wakes Directorio's socket seat as 2nd Eligible
/// with Pass or a Limited Operation; the three Passes settle the card at the build
/// boundary. Same-build reopens with the request open, after the payment and after
/// settlement resume exactly.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; play 26July's funded card-17 Rally at 4K"]
fn native_card_17_funded_sierra_maestra_rally_hands_off_and_settles_at_4k() {
    let mut app = available_forces::unlaunched("card-17-rally-", "issue-522");
    app.launch_size("3840x2160");
    let opening = app.settle();
    assert_eq!(opening["observation"]["resources"], json!([6, 0, 5, 15]));
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let directorio = app.seat_agent(DIRECTORIO, "directorio");

    // Rally is playable; choosing it commits nothing.
    let at = app.revision();
    let pinned = app.activate("option:rally", at);
    assert_eq!(pinned["table"]["choice"]["pinned"], "rally");
    app.capture("card-17-rally-row");
    let chosen = app.choose("rally");
    let open = &chosen["observation"];
    assert_eq!(open["executing"], "M26");
    assert_eq!(open["resources"], opening["observation"]["resources"]);
    assert!(
        open["eligibility"]["card_actions"]
            .as_array()
            .is_none_or(Vec::is_empty),
        "{}",
        open["eligibility"]
    );
    assert_eq!(
        choice_part(&chosen, "choice-heading")["text"],
        "26July · Rally"
    );
    for (row, label) in [
        ("transfer", "Resource transfer"),
        ("remove", "Remove own pieces"),
        ("paid-rally:finish", "Finish Rally"),
    ] {
        assert_eq!(
            choice_part(&chosen, &format!("option:{row}-label"))["text"],
            label
        );
    }
    hover(
        &mut app,
        "sierra-maestra",
        "blocked",
        Some("Needs 1 26July Resource."),
        "card-17-rally-unaffordable",
    );
    // Its popover says what the payment needs and names the transfer remedy (#563).
    let revision = app.table()["observation"]["revision"].as_u64().unwrap();
    app.activate("space:sierra-maestra", revision);
    let blocked = app.table();
    let rally = &blocked["table"]["popover"]["card"]["rally"];
    assert!(rally["refusal"].is_null(), "{rally}");
    let row = &blocked["table"]["popover"]["card"]["rows"][0];
    assert_eq!(row["remedies"], json!(["Request a Resource transfer"]));
    assert_eq!(row["mark"], "not-yet");
    app.capture("card-17-rally-unaffordable-popover");
    app.key("Escape");
    hover(
        &mut app,
        "la-habana",
        "not-involved",
        Some("Passive Support blocks Rally."),
        "card-17-rally-support-excluded",
    );

    // A pending request wakes the giver's seat; going back withdraws it.
    let mut syndicate_wait = app.player("syn-wait", &["wait", &syndicate]);
    app.until_waiting("Syndicate");
    choose_row(&mut app, "transfer");
    let requested = app.choose("ask:3:1");
    assert_eq!(requested["observation"]["owner"], "Syndicate");
    let (code, woke) = app.answered(&mut syndicate_wait);
    assert_eq!((code, &woke["status"]), (0, &json!("decision")), "{woke}");
    assert_eq!(woke["view"]["decision"]["faction"], "Syndicate");
    app.decide(&directorio, "authorize:1", "refused");
    let pending = app.table()["observation"].clone();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], pending);
    // The giver's modal opens on the request; Wait sets it aside so 26July's panel
    // offers the withdrawal.
    app.choose("wait");
    let withdrawn = app.choose("back-to-choice");
    assert!(withdrawn["observation"]["paid_rally"].is_null());
    assert!(withdrawn["observation"]["transfer"].is_null());
    assert_eq!(
        withdrawn["observation"]["resources"],
        opening["observation"]["resources"]
    );

    // Syndicate's socket, seated again after the reopen, authorizes the second request.
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    choose_row(&mut app, "rally");
    choose_row(&mut app, "transfer");
    app.choose("ask:3:1");
    app.decide(&syndicate, "authorize:1", "applied");
    let funded = app.settle_for_agents();
    assert_eq!(funded["observation"]["resources"], json!([6, 1, 5, 14]));
    assert_eq!(funded["observation"]["owner"], "M26");

    // Sierra Maestra by keyboard: four Underground Guerrillas for 1 Resource.
    tab_to(&mut app, "space:sierra-maestra");
    let popover = press(&mut app, "Enter", "space:sierra-maestra");
    assert_eq!(popover["table"]["popover"]["kind"], "paid-rally");
    tab_to(&mut app, "popover:quantity:4");
    let previewed = press(&mut app, "Enter", "popover:quantity:4");
    let pop = &previewed["table"]["popover"]["card"];
    assert!(
        pop["subtitle"]
            .as_str()
            .unwrap()
            .starts_with("26July Rally")
    );
    assert_eq!(pop["rally"]["preview"]["resources"], json!([1, 0]));
    app.capture("card-17-rally-sierra-maestra-preview");
    tab_to(&mut app, "popover:commit");
    let paid = press(&mut app, "Enter", "popover:commit");
    assert_eq!(paid["observation"]["resources"], json!([6, 0, 5, 14]));
    let available = paid["observation"]["available"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["faction"] == "M26" && g["kind"] == "Guerrilla")
        .unwrap()["count"]
        .clone();
    assert_eq!(available, 8);
    hover(
        &mut app,
        "sierra-maestra",
        "not-involved",
        Some("Rally paid here (R 3.1)."),
        "card-17-rally-space-paid",
    );
    let after_payment = app.table()["observation"].clone();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], after_payment);

    // Finish: Operation Only, Directorio's seat wakes as 2nd Eligible.
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let mut directorio_wait = app.player("dir-wait", &["wait", &directorio]);
    app.until_waiting("Directorio");
    choose_row(&mut app, "paid-rally:finish");
    let handoff = app.table();
    let after = &handoff["observation"];
    assert_eq!(after["resources"], json!([6, 0, 5, 14]));
    assert_eq!(after["owner"], "Directorio");
    assert_eq!(after["eligibility"]["m26_box"], "OperationOnly");
    assert_eq!(
        after["next"]["options"],
        json!(["Pass", "Limited Operation"])
    );
    assert_eq!(
        choice_part(&handoff, "choice-heading")["text"],
        "Directorio · 2nd Eligible"
    );
    app.capture("card-17-rally-directorio-handoff");
    let (code, woke) = app.answered(&mut directorio_wait);
    assert_eq!((code, &woke["status"]), (0, &json!("decision")), "{woke}");
    let view = &woke["view"];
    assert_eq!(view["decision"]["faction"], "Directorio");
    let report = view["results"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|r| r["faction"] == "M26")
        .unwrap();
    assert_eq!(report["recorded"], "Operation Only");
    assert_eq!(report["spaces"], json!(["Sierra Maestra"]));
    let ids: Vec<(&str, bool)> = view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["id"].as_str().unwrap(), c["supported"].as_bool().unwrap()))
        .collect();
    assert!(
        ids.iter()
            .any(|(id, ok)| id.ends_with(":directorio:pass") && *ok)
    );
    assert!(!ids.iter().any(|(id, ok)| id.contains(":event:") && *ok));

    // The three Passes settle the card once at the build boundary.
    // Each agent's Pass opens its Edition for the human, who closes it.
    app.decide(&directorio, "directorio:pass", "applied");
    let edition = app.settle_for_agents();
    assert_eq!(
        edition["table"]["newspaper"]["open"]["report"]["headline"],
        "Directorio Passes"
    );
    let at = app.revision();
    app.activate("edition", at);
    choose_row(&mut app, "government:pass");
    app.decide(&syndicate, "syndicate:pass", "applied");
    let edition = app.settle_for_agents();
    assert_eq!(
        edition["table"]["newspaper"]["open"]["report"]["headline"],
        "Syndicate Passes"
    );
    app.capture("card-17-rally-settled-edition");
    let at = app.revision();
    let settled = app.activate("edition", at);
    assert!(settled["table"]["newspaper"]["open"].is_null());
    let end = &settled["observation"];
    assert_eq!(end["resources"], json!([9, 0, 6, 15]));
    let eligible: Vec<bool> = end["eligibility"]["next_card"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["eligible"].as_bool().unwrap())
        .collect();
    assert_eq!(eligible, [true, false, true, true]);
    assert!(end["choices"].as_array().unwrap().is_empty());
    assert_eq!(
        note_words(&settled, "ended-note:no-event"),
        "Card 17 settled without an Event after 26July's Rally and three Passes."
    );
    assert_eq!(
        note_words(&settled, "ended-note:boundary"),
        "Pact of Caracas opens with Directorio as 1st Eligible. This build stops here."
    );
    app.capture("card-17-rally-settled");
    let end = end.clone();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], end);
    app.quit();
}
