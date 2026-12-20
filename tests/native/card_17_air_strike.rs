//! #554: Government's Air Strike Special Activity on card 17 through the mouse, the
//! keyboard and a faction seat at 3840x2160.
use super::{
    construct::choose_row,
    faction_seats::GOVERNMENT,
    map_keys::{press, tab_to},
    space_reason, *,
};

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

fn offers(view: &Value, suffix: &str) -> bool {
    view["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["supported"] == true && c["id"].as_str().is_some_and(|id| id.ends_with(suffix)))
}

/// Garrison after two Passes. The menu row's briefing points into Garrison, Sweep or
/// Assault; inside Garrison the map tags name each space's reason; the mouse inspects
/// Sierra Maestra's Base and leaves Air Strike unused; a reopen keeps it open; the keyboard
/// alone then closes Pinar del Río's Casino, ending Syndicate Control there. A reopen with
/// the Garrison still owed keeps Back closed, and Finish hands the Event to Syndicate.
#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_air_strike_in_garrison_by_mouse_and_keyboard_reopens_and_hands_off() {
    let mut app = available_forces::unlaunched("government-air-strike-garrison-", "issue-554");
    prepare(&app, &["pass", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    let menu = app.settled_table();
    assert_eq!(menu["observation"]["owner"], "Government");
    let menu_rev = menu["observation"]["revision"].as_u64().unwrap();
    let pinned = app.activate("option:government:air-strike", menu_rev);
    assert_eq!(pinned["table"]["choice"]["pinned"], "government:air-strike");
    assert_briefing_lines_fit(&pinned);
    assert_eq!(pinned["table"]["briefing"]["rule"], "R 4.1, 4.2.2");
    assert!(
        tag_text(&pinned["table"]["briefing"]).contains("Garrison, Sweep or Assault"),
        "{}",
        pinned["table"]["briefing"]
    );

    choose_row(&mut app, "government:garrison");
    choose_row(&mut app, "air-strike");
    let selecting = app.settled_table();
    assert_eq!(selecting["observation"]["air_strike"]["phase"], "Selecting");
    assert_eq!(
        choice_part(&selecting, "choice-heading")["text"],
        "Government · Air Strike"
    );
    app.capture("air-strike-selecting");

    space_reason::hover(
        &mut app,
        "sierra-maestra",
        "selectable",
        Some("Air Strike here"),
        "air-strike-sierra-tag",
    );
    space_reason::hover(
        &mut app,
        "havana",
        "not-involved",
        Some("City: no Air Strike"),
        "air-strike-havana-tag",
    );
    space_reason::hover(
        &mut app,
        "oriente",
        "not-involved",
        Some("No exposed piece"),
        "air-strike-oriente-tag",
    );

    // The mouse inspects Sierra Maestra's lone Base, then Back to Operation leaves it unused.
    let rev = selecting["observation"]["revision"].as_u64().unwrap();
    let sierra = app.activate("space:sierra-maestra", rev);
    let row = popover_row(&sierra, "Remove 26July Base");
    assert_eq!(row["chosen"], true, "{sierra}");
    assert_eq!(row["button"], "Remove 26July Base");
    app.capture("air-strike-sierra-popover");
    app.request(json!({"op":"key","revision":rev,"key":"Escape"}), true);
    app.settle();
    choose_row(&mut app, "air-strike:cancel");
    let cancelled = app.settled_table();
    assert!(cancelled["observation"]["air_strike"].is_null());
    assert!(offers(&cancelled, ":back-to-choice"));

    // Same-build reopen while Air Strike is open.
    choose_row(&mut app, "air-strike");
    let reopened_from = app.settled_table();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(
        app.settled_table()["observation"],
        reopened_from["observation"]
    );

    // The keyboard alone: reach Pinar del Río, open its popover, choose the Casino, commit.
    app.point("area:propaganda");
    tab_to(&mut app, "space:pinar-del-rio");
    let open = press(&mut app, "Enter", "space:pinar-del-rio");
    assert_eq!(open["table"]["popover"]["space"], "pinar-del-rio", "{open}");
    let strike = "air-strike:strike:pinar-del-rio:syndicate:casino";
    tab_to(&mut app, &format!("popover:row:{strike}"));
    let chosen = press(&mut app, "Enter", &format!("popover:row:{strike}"));
    assert_eq!(
        popover_row(&chosen, "Close Syndicate Casino")["chosen"],
        true
    );
    tab_to(&mut app, "popover:commit");
    app.capture("air-strike-pinar-popover-focused-button");
    let struck = press(&mut app, "Enter", "popover:commit");
    assert_eq!(struck["observation"]["air_strike"]["phase"], "Used");
    let pinar = space(&struck, "pinar-del-rio");
    assert_eq!(count_piece(pinar, "Syndicate", "Casino", "Open"), 0);
    assert_eq!(count_piece(pinar, "Syndicate", "Casino", "Closed"), 1);
    assert_eq!(
        app.point("space:pinar-del-rio")["table"]["status"]["control"],
        "Uncontrolled"
    );
    // An early Air Strike commits the Garrison: Back closes and its DONE line shows.
    assert!(!offers(&struck, ":back-to-choice"));
    let done = choice_part(&struck, "air-strike-done");
    assert!(
        done["text"]
            .as_str()
            .is_some_and(|text| text.contains("Pinar del Río")),
        "{done}"
    );
    app.capture("air-strike-committed-in-garrison");

    // Same-build reopen after the early Air Strike, the Garrison still owed.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], struck["observation"]);

    choose_row(&mut app, "garrison:commit-moves");
    choose_row(&mut app, "garrison:finish");
    let handed = app.settled_table();
    assert_eq!(handed["observation"]["owner"], "Syndicate");
    assert_eq!(
        handed["observation"]["eligibility"]["government_box"],
        "OperationWithSpecialActivity"
    );
    assert!(offers(&handed, ":event:unshaded"));
    app.capture("air-strike-syndicate-event-handoff");
    app.quit();
}

/// A faction seat on Government, 2nd Eligible after 26July's shaded Event and
/// Directorio's Pass: Assault Santiago, Air Strike Oriente's now-Active 26July Guerrilla,
/// Finish. The edition prints the Air Strike article and card 17 is settled.
#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_assault_with_air_strike_after_the_shaded_event_prints_edition() {
    let mut app = available_forces::unlaunched("government-air-strike-seat-", "issue-554");
    prepare(&app, &["event:shaded", "resolve-shaded", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    let player = app.seat_agent(GOVERNMENT, "government");
    for step in [
        "government:assault",
        "assault:santiago:26july",
        "air-strike",
        "air-strike:strike:oriente:26july:guerrilla",
        "end-assault",
    ] {
        app.decide(&player, step, "applied");
    }

    let report = app.settle_for_agents();
    assert_eq!(
        report["observation"]["eligibility"]["government_box"],
        "OperationWithSpecialActivity"
    );
    assert!(offers(&report, ":advance-card"));
    let oriente = space(&report, "oriente");
    assert_eq!(count_piece(oriente, "M26", "Guerrilla", "Active"), 0);
    assert_eq!(count_piece(oriente, "M26", "Guerrilla", "Underground"), 0);

    let edition = &report["table"]["newspaper"]["open"]["report"];
    let article = edition["articles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["title"] == "Air Strike")
        .unwrap_or_else(|| panic!("missing Air Strike article in {edition}"));
    assert_eq!(
        article["lines"][0],
        "Government's Air Strike removed 1 Active 26July Guerrilla in Oriente."
    );
    // The ended panel draws the Air Strike after the Assault space paid before it (#656).
    let done = report["table"]["result_lists"]
        .as_array()
        .unwrap()
        .iter()
        .find(|list| list["part"] == "results-label:done")
        .unwrap_or_else(|| panic!("{}", report["table"]["result_lists"]));
    let items = done["items"].as_array().unwrap();
    assert!(
        items[0]
            .as_str()
            .is_some_and(|item| item.starts_with("Santiago")),
        "{items:?}"
    );
    assert_eq!(
        items[1], "Air Strike · Oriente · 26July Active Guerrilla removed",
        "{items:?}"
    );
    assert_eq!(
        choice_part(&report, "air-strike-done")["line_kind"],
        "done-result"
    );
    app.capture("air-strike-seat-edition");
    app.quit();
}
