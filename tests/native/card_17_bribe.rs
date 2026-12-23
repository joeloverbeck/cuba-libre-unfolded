//! #559: Syndicate's Bribe inside its Rally on *Alberto Bayo* (card 17), chosen on the map
//! with pointer and keyboard at 3840 × 2160. The rules, the refusals, the saves and
//! Construct's Bribe are `card_17_bribe`'s integration tests.
use super::*;
use super::{
    construct::choose_row,
    faction_seats::GOVERNMENT,
    map_keys::{press, tab_to},
};
use cuba_libre_unfolded::save::Session;

/// A panel part's text on one line.
fn panel_words(view: &Value, name: &str) -> String {
    choice_part(view, name)["text"]
        .as_str()
        .unwrap()
        .replace('\n', " ")
}

/// The settled table, with any Edition that opened put away.
fn past_edition(app: &mut Native) -> Value {
    let view = app.settled_table();
    if view["table"]["newspaper"]["open"].is_null() {
        view
    } else {
        app.key("Escape")
    }
}

/// After three Passes the human opens Syndicate's one Rally row and places a Guerrilla in
/// Havana, whose Bribe popover then has six rows, inside the map when all are refused. In
/// Bribe mode Santiago de Cuba's popover offers each piece with what happens to it: a 26July
/// Guerrilla is removed by pointer, which leaves the commit waiting for a second piece, and
/// the other is Activated by keyboard. The panel states the cost and both pieces before the
/// commit, Government's seat cannot commit it, and the ended Rally lists Bribe under DONE.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained card-17 Bribe frames"]
fn native_card_17_bribe_removes_one_guerrilla_and_activates_another_at_4k() {
    const REMOVE: &str = "bribe:remove:santiago:26july-underground";
    const FLIP: &str = "bribe:flip:santiago:26july-underground";
    let mut app = available_forces::unlaunched("bribe-", "issue-559");
    let mut session = Session::create_seeded(&app.save, SEED).unwrap();
    for action in ["pass", "directorio:pass", "government:pass"] {
        let view = session.observe();
        let id = format!("{}:{action}", view.revision);
        session.submit(view.owner, view.revision, &id).unwrap();
    }
    drop(session);
    app.launch_size("3840x2160");
    app.settle();
    let at = app.revision();
    app.activate("option:syndicate:bribe", at);
    app.capture("bribe-before-an-operation");
    choose_row(&mut app, "syndicate:rally");
    let open = app.settled_table();
    assert!(
        panel_words(&open, "rally-map-line").ends_with("You may also use Profit, Muscle or Bribe."),
        "{open}"
    );
    let at = app.revision();
    app.activate("space:havana", at);
    app.activate("popover:commit", at);
    app.settled_table();

    choose_row(&mut app, "bribe");
    let mode = app.settled_table();
    assert_eq!(
        panel_words(&mode, "bribe-map-line"),
        "Bribe mode · choose a piece on the map"
    );
    app.capture("choose-a-piece");
    let at = app.revision();
    let crowded = app.activate("space:havana", at);
    assert_eq!(crowded["table"]["popover"]["space"], "havana");
    app.capture("havana-popover");
    app.key("Escape");

    let at = app.revision();
    app.activate("space:santiago", at);
    app.activate(&format!("popover:row:{REMOVE}"), at);
    app.capture("santiago-popover");
    app.activate("popover:commit", at);
    let one = app.settled_table();
    let commit = |view: &Value| -> bool {
        view["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|choice| choice["id"].as_str().unwrap().ends_with(":bribe:commit"))
            .unwrap()["supported"]
            .as_bool()
            .unwrap()
    };
    assert!(!commit(&one));
    assert!(
        panel_words(&one, "bribe-unselected").contains("26July has another Guerrilla"),
        "{one}"
    );
    app.capture("one-piece");

    tab_to(&mut app, "space:santiago");
    press(&mut app, "Enter", "space:santiago");
    let row = format!("popover:row:{FLIP}");
    tab_to(&mut app, &row);
    press(&mut app, "Enter", &row);
    app.capture("second-piece-popover");
    tab_to(&mut app, "popover:commit");
    press(&mut app, "Enter", "popover:commit");
    let two = app.settled_table();
    assert!(commit(&two));
    for (part, text) in [
        ("bribe-outcome:1", "Syndicate Resources 14 → 11"),
        (
            "bribe-outcome:2",
            "Santiago de Cuba: 1 26July Guerrilla Underground → Active",
        ),
        (
            "bribe-outcome:3",
            "Santiago de Cuba: 1 Underground 26July Guerrilla returns to Available",
        ),
    ] {
        assert_eq!(panel_words(&two, part), text);
    }
    app.capture("two-pieces");
    // With 2 pieces chosen elsewhere, each of Havana's six rows is refused with its reason
    // and remedy: the tallest Bribe popover, and all of it on the map.
    let at = app.revision();
    let refused = app.activate("space:havana", at);
    let popover = &refused["table"]["popover"];
    let rows = popover["card"]["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 6);
    assert!(rows.iter().all(|row| row["mark"] == "not-yet"), "{rows:?}");
    let [left, top, right, bottom] = rect_of(&popover["bounds"]);
    let [map_left, map_top, map_right, map_bottom] = rect_of(&refused["table"]["map_viewport"]);
    assert!(
        left >= map_left && top >= map_top && right <= map_right && bottom <= map_bottom,
        "{popover}"
    );
    app.capture("havana-refused-popover");
    app.key("Escape");

    let government = app.seat_agent(GOVERNMENT, "government");
    let before = app.save_bytes();
    app.decide(&government, "bribe:commit", "refused");
    assert_eq!(app.save_bytes(), before);
    choose_row(&mut app, "bribe:commit");
    let bribed = past_edition(&mut app);
    assert_eq!(bribed["observation"]["special_activity"], "Bribe");
    let record = "Bribe in Santiago de Cuba · paid 3 Resources";
    assert_eq!(panel_words(&bribed, "bribe-record"), record);
    app.capture("committed");

    choose_row(&mut app, "paid-rally:finish");
    let ended = past_edition(&mut app);
    assert_eq!(
        ended["observation"]["eligibility"]["syndicate_box"],
        "OperationWithSpecialActivity"
    );
    assert_eq!(panel_words(&ended, "bribe-record"), record);
    app.capture("settled");
    app.quit();
}
