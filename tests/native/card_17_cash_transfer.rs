//! #560: Cash owners at the table on *Alberto Bayo* (card 17): the human moves the Cash of
//! the deciding faction and of one that does not decide, with the pointer and with the
//! keyboard, and answers Syndicate's Finish, while agents take other seats. The rules, the
//! refusals, the saves and every pair of holders are `card_17_cash_transfer`'s integration
//! tests.
use super::*;
use super::{
    construct::choose_row,
    faction_seats::{DIRECTORIO, SYNDICATE},
    map_keys::{press, tab_to},
};
use cuba_libre_unfolded::save::Session;

/// The settled table, with any Edition that opened put away.
fn past_edition(app: &mut Native) -> Value {
    let view = app.settle_for_agents();
    if view["table"]["newspaper"]["open"].is_null() {
        view
    } else {
        app.key("Escape")
    }
}

/// Havana's one Cash holder: its faction and kind.
fn holder(view: &Value) -> (String, String) {
    let spaces = view["observation"]["spaces"].as_array().unwrap();
    let havana = spaces.iter().find(|s| s["id"] == "havana").unwrap();
    let cash = havana["cash"].as_array().unwrap();
    assert_eq!(cash.len(), 1, "{cash:?}");
    let word = |field: &str| cash[0][field].as_str().unwrap().to_owned();
    (word("faction"), word("kind"))
}

/// Asserts that the drawn option rows follow one another without overlap, above the
/// panel's foot, and that each label ends inside its row.
fn assert_rows_clear(view: &Value, rows: &[&str], foot: &str) {
    let bounds = |name: &str| rect_of(&choice_part(view, name)["bounds"]);
    let mut above = f64::MIN;
    for row in rows {
        let [left, top, right, bottom] = bounds(&format!("option:{row}"));
        let [words_left, words_top, words_right, words_bottom] =
            bounds(&format!("option:{row}-label"));
        assert!(top >= above, "`{row}` starts at {top}, above {above}");
        assert!(
            words_left >= left
                && words_right <= right
                && words_top >= top
                && words_bottom <= bottom,
            "`{row}`'s label leaves its row"
        );
        above = bottom;
    }
    let [_, top, ..] = bounds(foot);
    assert!(top >= above, "`{foot}` starts at {top}, above {above}");
}

/// After three Passes, Syndicate's Rally in Havana and its Profit put 1 Cash under its new
/// Guerrilla. The human's Syndicate, deciding, transfers it to Government's Police with the
/// pointer. An agent then takes Syndicate, and while it decides the human's Government
/// moves the Cash to its Troops by keyboard, and back and forth with the pointer;
/// Syndicate's turn goes on. Its Finish asks Government: the panel lists the transfers and
/// Keep the Cash. The question survives a restart; the keyboard gives the Cash to
/// Directorio, whose waiting seat wakes to its own question and keeps it, and card 17
/// settles.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained card-17 Cash transfer frames"]
fn native_card_17_cash_owners_transfer_and_answer_finish_at_4k() {
    const SYNDICATE_TO_POLICE: &str =
        "cash-transfer:havana:syndicate:underground:1:to:government:police";
    const POLICE_TO_TROOPS: &str = "cash-transfer:havana:government:police:1:to:government:troops";
    const POLICE_TO_DIRECTORIO: &str =
        "cash-transfer:havana:government:police:1:to:directorio:underground";
    const TROOPS_TO_POLICE: &str = "cash-transfer:havana:government:troops:1:to:government:police";
    const TROOPS_TO_DIRECTORIO: &str =
        "cash-transfer:havana:government:troops:1:to:directorio:underground";
    const POLICE_TO_SYNDICATE: &str =
        "cash-transfer:havana:government:police:1:to:syndicate:underground";
    const TROOPS_TO_SYNDICATE: &str =
        "cash-transfer:havana:government:troops:1:to:syndicate:underground";
    let mut app = available_forces::unlaunched("cash-owner-", "issue-560");
    let mut session = Session::create_seeded(&app.save, SEED).unwrap();
    for action in [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
    ] {
        let view = session.observe();
        let id = format!("{}:{action}", view.revision);
        session.submit(view.owner, view.revision, &id).unwrap();
    }
    drop(session);
    app.launch_size("3840x2160");
    app.settle();
    // The deciding faction's own Cash, with the pointer.
    choose_row(&mut app, SYNDICATE_TO_POLICE);
    past_edition(&mut app);
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let placed = past_edition(&mut app);
    assert_eq!(placed["observation"]["owner"], "Syndicate");
    assert_eq!(holder(&placed), ("Government".into(), "Police".into()));
    let seats = placed["table"]["seat_cards"]["parts"].as_array().unwrap();
    let hint = seats.iter().find(|p| p["part"] == "seat-strip-hint");
    assert_eq!(
        hint.unwrap()["text"],
        "Syndicate's seat decides. You may transfer your own Cash."
    );
    app.capture("another-decides");

    // Government's rows answer the keyboard while Syndicate's agent decides.
    let row = format!("option:{POLICE_TO_TROOPS}");
    tab_to(&mut app, &row);
    let pinned = press(&mut app, "Enter", &row);
    assert_eq!(pinned["table"]["choice"]["pinned"], POLICE_TO_TROOPS);
    assert_eq!(
        choice_part(&pinned, "choice-commit-label")["text"],
        "Transfer the Cash"
    );
    assert_rows_clear(
        &pinned,
        &[POLICE_TO_TROOPS, POLICE_TO_DIRECTORIO, POLICE_TO_SYNDICATE],
        "choice-commit",
    );
    app.capture("transfer-pinned");
    let commit = format!(
        "{}:{POLICE_TO_TROOPS}",
        pinned["observation"]["revision"].as_u64().unwrap()
    );
    tab_to(&mut app, &commit);
    press(&mut app, "Enter", &commit);
    let moved = past_edition(&mut app);
    assert_eq!(holder(&moved), ("Government".into(), "Troops".into()));
    assert_eq!(moved["observation"]["owner"], "Syndicate");
    assert_eq!(moved["observation"]["resources"], json!([9, 1, 6, 14]));
    // The panel breaks the record's line where its column is full.
    let record = choice_part(&moved, "profit-record")["text"].as_str();
    assert_eq!(
        record.unwrap().replace('\n', " "),
        "Profit · Havana: placed 1 Cash under Syndicate's Guerrilla, since moved"
    );
    app.capture("transferred");
    // They answer the pointer too.
    choose_row(&mut app, TROOPS_TO_POLICE);
    assert_eq!(
        holder(&past_edition(&mut app)),
        ("Government".into(), "Police".into())
    );
    choose_row(&mut app, POLICE_TO_TROOPS);
    past_edition(&mut app);

    // Finish asks Government, and a restart keeps the question.
    app.decide(&syndicate, "paid-rally:finish", "applied");
    let asked = past_edition(&mut app);
    assert_eq!(asked["observation"]["cash_ask"], "Government");
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settle();
    assert_eq!(reopened["observation"], asked["observation"]);
    assert_eq!(
        choice_part(&reopened, "choice-heading")["text"],
        "Government · Cash"
    );
    let rows = [
        TROOPS_TO_POLICE,
        TROOPS_TO_DIRECTORIO,
        TROOPS_TO_SYNDICATE,
        "keep-cash",
    ];
    assert_rows_clear(&reopened, &rows, "choice-commit");
    app.capture("finish-asks-government");

    // The keyboard gives the Cash to Directorio, whose agent wakes to its own question.
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let mut wait = app.player("directorio-wait", &["wait", &directorio]);
    app.until_waiting("Directorio");
    let row = format!("option:{TROOPS_TO_DIRECTORIO}");
    tab_to(&mut app, &row);
    let pinned = press(&mut app, "Enter", &row);
    let revision = pinned["observation"]["revision"].as_u64().unwrap();
    let commit = format!("{revision}:{TROOPS_TO_DIRECTORIO}");
    tab_to(&mut app, &commit);
    press(&mut app, "Enter", &commit);
    let (code, woke) = app.answered(&mut wait);
    assert_eq!((code, &woke["status"]), (0, &json!("decision")), "{woke}");
    assert_eq!(woke["view"]["state"]["cash_ask"], "Directorio");
    let next = past_edition(&mut app);
    assert_eq!(holder(&next), ("Directorio".into(), "Guerrilla".into()));
    app.capture("finish-asks-directorio");
    app.decide(&directorio, "keep-cash", "applied");
    let settled = past_edition(&mut app);
    assert_only_advance(&settled["observation"]);
    assert_eq!(
        settled["observation"]["eligibility"]["syndicate_box"],
        "OperationWithSpecialActivity"
    );
    app.capture("settled");
    app.quit();
}
