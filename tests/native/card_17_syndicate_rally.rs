//! #556: Syndicate's paid Rally on *Alberto Bayo* (card 17), with Profit and as a
//! Limited Rally, played through the development seat and a real faction socket at
//! 3840 × 2160.
use super::*;
use super::{
    construct::choose_row,
    faction_seats::{GOVERNMENT, SYNDICATE},
    map_keys::{press, tab_to},
};
use cuba_libre_unfolded::save::Session;

/// Plays `lead` from the prepared opening (seed 5) through the checked submission the
/// seat uses; a transfer's authorization is its giver's decision.
fn prepare(save: &std::path::Path, lead: &[&str]) {
    let mut session = Session::create_seeded(save, SEED).unwrap();
    for action in lead {
        let view = session.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(view.owner, |c| c.owner);
        session.submit(owner, view.revision, &id).unwrap();
    }
}

fn offers(view: &Value, action: &str) -> bool {
    view["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["supported"] == true && c["id"].as_str().unwrap().ends_with(action))
}

/// The table after Finish, with the Edition that may have opened put away.
fn settled(app: &mut Native) -> Value {
    let view = app.settled_table();
    if view["table"]["newspaper"]["open"].is_null() {
        view
    } else {
        app.key("Escape")
    }
}

/// After three Passes the human plays Syndicate's Rally with Profit on the map: Havana
/// by pointer and La Habana by keyboard (15 → 13), then Profit mode pauses Rally and
/// puts Cash under the Guerrilla Rally placed in La Habana. The panel lists both paid
/// spaces and the Profit under DONE, a restart resumes the Rally exactly, and Finish
/// draws the ended panel with Operation + Special Activity.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained Syndicate Rally frames"]
fn native_card_17_syndicate_rally_with_profit_settles_at_4k() {
    let mut app = available_forces::unlaunched("syndicate-rally-", "issue-556");
    prepare(&app.save, &["pass", "directorio:pass", "government:pass"]);
    app.launch_size("3840x2160");
    let menu = app.settle();
    assert!(offers(&menu, ":syndicate:rally"));
    let at = app.revision();
    app.activate("option:syndicate:rally", at);
    app.capture("rally-option");
    app.choose("syndicate:rally");
    let open = app.settled_table();
    assert_eq!(
        choice_part(&open, "choice-heading")["text"],
        "Syndicate · Rally"
    );

    let at = app.revision();
    let popover = app.activate("space:havana", at);
    assert_eq!(popover["table"]["popover"]["kind"], "paid-rally");
    app.capture("havana-rally-popover");
    app.activate("popover:commit", at);
    tab_to(&mut app, "space:la-habana");
    press(&mut app, "Enter", "space:la-habana");
    tab_to(&mut app, "popover:commit");
    press(&mut app, "Enter", "popover:commit");
    let paid = app.settled_table();
    assert_eq!(paid["observation"]["resources"][3], 13);

    choose_row(&mut app, "profit");
    let mode = app.settled_table();
    assert_eq!(
        mode["observation"]["profit"]["reach"],
        json!(["havana", "la-habana"])
    );
    assert_eq!(
        choice_part(&mode, "profit-sides")["text"]
            .as_str()
            .unwrap()
            .replace('\n', " "),
        "Profit takes one side or the other, not both (R 4.5.1). Rally resumes when Profit is done."
    );
    app.capture("profit-mode");
    app.pick("la-habana", "profit:place:la-habana:syndicate:underground");
    app.capture("profit-selected");
    app.settled_table();
    choose_row(&mut app, "profit:commit");
    let placed = settled(&mut app);
    assert_eq!(placed["observation"]["cash_available"], 3);
    for part in [
        "rally-record:havana",
        "rally-record:la-habana",
        "profit-record",
    ] {
        choice_part(&placed, part);
    }
    app.capture("profit-placed");

    let saved = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], placed["observation"]);
    assert_eq!(app.save_bytes(), saved);

    choose_row(&mut app, "paid-rally:finish");
    let ended = settled(&mut app);
    assert_eq!(
        ended["observation"]["eligibility"]["syndicate_box"],
        "OperationWithSpecialActivity"
    );
    assert_only_advance(&ended["observation"]);
    assert_eq!(
        choice_part(&ended, "execution-heading")["text"],
        "Syndicate · Rally finished"
    );
    choice_part(&ended, "profit-record");
    app.capture("settled");
    app.quit();
}

/// After 26July's Rally, Syndicate's socket seat wakes with Limited Rally beside Limited
/// Construct and plays it in La Habana (15 → 14). Government's seat and a second space
/// are refused, and Finish settles the card as a Limited Operation.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; play Syndicate's card-17 Limited Rally at 4K"]
fn native_card_17_syndicate_limited_rally_is_played_by_its_seat_at_4k() {
    let mut app = available_forces::unlaunched("syndicate-limited-rally-", "issue-556");
    prepare(
        &app.save,
        &[
            "rally",
            "transfer",
            "ask:2:1",
            "authorize:1",
            "paid-rally:sierra-maestra:place:1",
            "paid-rally:finish",
            "directorio:pass",
        ],
    );
    app.launch_size("3840x2160");
    app.settle();
    let government = app.seat_agent(GOVERNMENT, "government");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let mut wait = app.player("syndicate-wait", &["wait", &syndicate]);
    app.until_waiting("Syndicate");
    app.decide(&government, "government:pass", "applied");
    let (code, woke) = app.answered(&mut wait);
    assert_eq!((code, &woke["status"]), (0, &json!("decision")), "{woke}");
    for action in [":syndicate:limited-rally", ":syndicate:limited-operation"] {
        assert!(
            woke["view"]["choices"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["supported"] == true && c["id"].as_str().unwrap().ends_with(action)),
            "{action}"
        );
    }
    // The Edition of Government's Pass holds the agents while the human reads it.
    let edition = app.settle_for_agents();
    assert!(!edition["table"]["newspaper"]["open"].is_null());
    app.key("Escape");

    app.decide(&syndicate, "syndicate:limited-rally", "applied");
    let open = app.settle_for_agents();
    assert_eq!(
        choice_part(&open, "choice-heading")["text"],
        "Syndicate · Limited Rally"
    );
    let before = app.save_bytes();
    app.decide(&government, "paid-rally:la-habana:place:1", "refused");
    assert_eq!(app.save_bytes(), before);
    app.decide(&syndicate, "paid-rally:la-habana:place:1", "applied");
    let paid = app.settle_for_agents();
    assert_eq!(paid["observation"]["resources"][3], 14);
    app.decide(&syndicate, "paid-rally:havana:place:1", "refused");
    app.capture("limited-paid");
    app.decide(&syndicate, "paid-rally:finish", "applied");
    app.settle_for_agents();
    let ended = settled(&mut app);
    assert_eq!(
        ended["observation"]["eligibility"]["syndicate_box"],
        "LimitedOperation"
    );
    assert_eq!(
        choice_part(&ended, "execution-heading")["text"],
        "Syndicate · Limited Rally finished"
    );
    app.capture("limited-settled");
    app.quit();
}
