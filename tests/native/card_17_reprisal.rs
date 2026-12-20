//! #555: Government's Reprisal Special Activity on card 17 through the mouse, the keyboard
//! and a faction seat at 3840x2160.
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
/// Assault; inside Garrison the map tags name each space's reason; the mouse chooses
/// Santiago, sees the relocation's tags, inspects Sierra Maestra's Guerrilla row, changes space and leaves Reprisal unused; a
/// reopen keeps it open; the keyboard alone then chooses Santiago and moves 1 Underground
/// 26July Guerrilla to Sierra Maestra. A reopen with the Garrison still owed keeps Back
/// closed, and Finish hands the Event to Syndicate.
#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_reprisal_in_garrison_by_mouse_and_keyboard_reopens_and_hands_off() {
    let mut app = available_forces::unlaunched("government-reprisal-garrison-", "issue-555");
    prepare(&app, &["pass", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    let menu = app.settled_table();
    assert_eq!(menu["observation"]["owner"], "Government");
    let menu_rev = menu["observation"]["revision"].as_u64().unwrap();
    let pinned = app.activate("option:government:reprisal", menu_rev);
    assert_eq!(pinned["table"]["choice"]["pinned"], "government:reprisal");
    assert_briefing_lines_fit(&pinned);
    assert_eq!(pinned["table"]["briefing"]["rule"], "R 4.1, 4.2.3");
    assert!(
        tag_text(&pinned["table"]["briefing"]).contains("Garrison, Sweep or Assault"),
        "{}",
        pinned["table"]["briefing"]
    );

    choose_row(&mut app, "government:garrison");
    choose_row(&mut app, "reprisal");
    let selecting = app.settled_table();
    assert_eq!(
        selecting["observation"]["reprisal"]["phase"],
        "SelectingSpace"
    );
    assert_eq!(
        choice_part(&selecting, "choice-heading")["text"],
        "Government · Reprisal"
    );
    app.capture("reprisal-selecting");

    space_reason::hover(
        &mut app,
        "santiago",
        "selectable",
        Some("Reprisal here"),
        "reprisal-santiago-tag",
    );
    space_reason::hover(
        &mut app,
        "camaguey-province",
        "not-involved",
        Some("Not Government-controlled"),
        "reprisal-camaguey-province-tag",
    );
    space_reason::hover(
        &mut app,
        "ec-oriente-sierra",
        "not-involved",
        Some("Economic center"),
        "reprisal-ec-tag",
    );

    // The mouse chooses Santiago, whose Guerrillas make the relocation required.
    let rev = selecting["observation"]["revision"].as_u64().unwrap();
    let santiago = app.activate("space:santiago", rev);
    let row = popover_row(&santiago, "Reprisal in Santiago de Cuba");
    assert_eq!(row["chosen"], true, "{santiago}");
    assert_eq!(row["button"], "Reprisal here · choose the Guerrilla");
    app.capture("reprisal-santiago-popover");
    let chosen = app.activate("popover:commit", rev);
    assert_eq!(chosen["observation"]["reprisal"]["phase"], "Relocating");
    assert_eq!(chosen["observation"]["reprisal"]["space"], "santiago");
    assert!(
        choice_part(&chosen, "reprisal-map-line")["text"]
            .as_str()
            .is_some_and(|text| text.starts_with("Reprisal in Santiago de Cuba")),
        "{chosen}"
    );
    space_reason::hover(
        &mut app,
        "sierra-maestra",
        "selectable",
        Some("Relocate here"),
        "reprisal-sierra-relocate-tag",
    );
    space_reason::hover(
        &mut app,
        "havana",
        "not-involved",
        Some("Not adjacent"),
        "reprisal-havana-not-adjacent-tag",
    );
    app.capture("reprisal-relocating");
    // The mouse opens the destination and inspects its Guerrilla row and preview.
    let rev = chosen["observation"]["revision"].as_u64().unwrap();
    let sierra = app.activate("space:sierra-maestra", rev);
    let row = popover_row(&sierra, "Move 1 26July Underground Guerrilla here");
    assert_eq!(row["chosen"], true, "{sierra}");
    assert_eq!(row["button"], "Move 1 26July Underground Guerrilla here");
    app.capture("reprisal-sierra-popover-mouse");
    app.request(json!({"op":"key","revision":rev,"key":"Escape"}), true);
    app.settle();
    choose_row(&mut app, "reprisal:change-space");
    assert_eq!(
        app.settled_table()["observation"]["reprisal"]["phase"],
        "SelectingSpace"
    );
    choose_row(&mut app, "reprisal:cancel");
    let cancelled = app.settled_table();
    assert!(cancelled["observation"]["reprisal"].is_null());
    assert!(offers(&cancelled, ":back-to-choice"));

    // Same-build reopen while Reprisal is open.
    choose_row(&mut app, "reprisal");
    let reopened_from = app.settled_table();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(
        app.settled_table()["observation"],
        reopened_from["observation"]
    );

    // The keyboard alone: choose Santiago, then move 1 Underground 26July Guerrilla to
    // Sierra Maestra.
    app.point("area:propaganda");
    tab_to(&mut app, "space:santiago");
    let open = press(&mut app, "Enter", "space:santiago");
    assert_eq!(open["table"]["popover"]["space"], "santiago", "{open}");
    tab_to(&mut app, "popover:commit");
    let relocating = press(&mut app, "Enter", "popover:commit");
    assert_eq!(relocating["observation"]["reprisal"]["phase"], "Relocating");
    app.point("area:propaganda");
    tab_to(&mut app, "space:sierra-maestra");
    let open = press(&mut app, "Enter", "space:sierra-maestra");
    assert_eq!(
        open["table"]["popover"]["space"], "sierra-maestra",
        "{open}"
    );
    let relocation = "reprisal:move:sierra-maestra:26july:underground";
    tab_to(&mut app, &format!("popover:row:{relocation}"));
    let chosen = press(&mut app, "Enter", &format!("popover:row:{relocation}"));
    assert_eq!(
        popover_row(&chosen, "Move 1 26July Underground Guerrilla here")["chosen"],
        true
    );
    tab_to(&mut app, "popover:commit");
    app.capture("reprisal-sierra-popover-focused-button");
    let moved = press(&mut app, "Enter", "popover:commit");
    assert_eq!(moved["observation"]["reprisal"]["phase"], "Used");
    let santiago = space(&moved, "santiago");
    assert_eq!(santiago["terror"], 1);
    assert_eq!(count_piece(santiago, "M26", "Guerrilla", "Underground"), 1);
    assert_eq!(
        count_piece(
            space(&moved, "sierra-maestra"),
            "M26",
            "Guerrilla",
            "Underground"
        ),
        1
    );
    // An early Reprisal commits the Garrison: Back closes and its DONE line shows.
    assert!(!offers(&moved, ":back-to-choice"));
    // The drawn line wraps in the panel, so compare its words.
    let done = choice_part(&moved, "reprisal-done")["text"]
        .as_str()
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(
        done,
        "Reprisal · Santiago de Cuba · Terror marker · 26July Underground Guerrilla → Sierra Maestra"
    );
    app.capture("reprisal-committed-in-garrison");

    // Same-build reopen after the early Reprisal, the Garrison still owed.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], moved["observation"]);

    choose_row(&mut app, "garrison:commit-moves");
    choose_row(&mut app, "garrison:finish");
    let handed = app.settled_table();
    assert_eq!(handed["observation"]["owner"], "Syndicate");
    assert_eq!(
        handed["observation"]["eligibility"]["government_box"],
        "OperationWithSpecialActivity"
    );
    assert!(offers(&handed, ":event:unshaded"));
    app.capture("reprisal-syndicate-event-handoff");
    app.quit();
}

/// A faction seat on Government, 2nd Eligible after 26July's shaded Event and
/// Directorio's Pass: Reprisal in Santiago moves 1 of its Active 26July Guerrillas to
/// Sierra Maestra, Assault removes the one left, Finish. The edition prints the Reprisal
/// article and card 17 is settled.
#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_assault_with_reprisal_after_the_shaded_event_prints_edition() {
    let mut app = available_forces::unlaunched("government-reprisal-seat-", "issue-555");
    prepare(&app, &["event:shaded", "resolve-shaded", "directorio:pass"]);
    app.launch_size("3840x2160");
    app.settle();

    let player = app.seat_agent(GOVERNMENT, "government");
    for step in [
        "government:assault",
        "reprisal",
        "reprisal:space:santiago",
        "reprisal:move:sierra-maestra:26july:active",
        "assault:santiago:26july",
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
    assert_eq!(
        count_piece(space(&report, "santiago"), "M26", "Guerrilla", "Active"),
        0
    );
    assert_eq!(
        count_piece(
            space(&report, "sierra-maestra"),
            "M26",
            "Guerrilla",
            "Active"
        ),
        1
    );

    let edition = &report["table"]["newspaper"]["open"]["report"];
    let article = edition["articles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["title"] == "Reprisal")
        .unwrap_or_else(|| panic!("missing Reprisal article in {edition}"));
    assert_eq!(
        article["lines"][0],
        "Government's Reprisal in Santiago de Cuba placed a Terror marker and moved 1 Active 26July Guerrilla to Sierra Maestra."
    );
    // The ended panel draws the Reprisal before the Assault space paid after it (#656).
    let done = report["table"]["result_lists"]
        .as_array()
        .unwrap()
        .iter()
        .find(|list| list["part"] == "results-label:done")
        .unwrap_or_else(|| panic!("{}", report["table"]["result_lists"]));
    let items = done["items"].as_array().unwrap();
    assert_eq!(
        items[0],
        "Reprisal · Santiago de Cuba · Terror marker · 26July Active Guerrilla → Sierra Maestra",
        "{items:?}"
    );
    assert!(
        items[1]
            .as_str()
            .is_some_and(|item| item.starts_with("Santiago")),
        "{items:?}"
    );
    assert_eq!(
        choice_part(&report, "reprisal-done")["line_kind"],
        "done-result"
    );
    app.capture("reprisal-seat-edition");
    app.quit();
}
