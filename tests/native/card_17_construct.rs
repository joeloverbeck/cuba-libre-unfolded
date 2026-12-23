use super::construct::choose_row;
use super::faction_seats::GOVERNMENT;
use super::*;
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

fn choices(view: &Value) -> &Vec<Value> {
    view["observation"]["choices"].as_array().unwrap()
}

fn offers(view: &Value, action: &str) -> bool {
    choices(view)
        .iter()
        .any(|c| c["id"].as_str().unwrap().ends_with(&format!(":{action}")))
}

fn casinos(view: &Value, space: &str) -> (u64, u64) {
    let pieces = view["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == space)
        .unwrap()["pieces"]
        .as_array()
        .unwrap()
        .clone();
    let count = |state: &str| {
        pieces
            .iter()
            .filter(|p| p["kind"] == "Casino" && p["state"] == state)
            .map(|p| p["count"].as_u64().unwrap())
            .sum()
    };
    (count("Open"), count("Closed"))
}

/// Card 17's Construct (#525) in two roles, chosen on the map at 3840 × 2160:
/// - 1st Eligible after 26July, Directorio and Government Pass, Syndicate takes
///   Construct and uses Profit: it pays Havana (15 → 10), Profit mode marks Havana alone,
///   Cash goes under a Government Police cube, which Government may then transfer, a
///   restart resumes the commit, and Finish settles the card, once Government keeps the
///   Cash, with Operation + Special Activity and no Launder. A held Government client is
///   refused.
/// - After Government's Havana Assault closes the Casino, Syndicate's Limited Construct
///   reopens it (15 → 10), offers no second space and settles the card.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained card-17 Construct frames"]
fn native_card_17_construct_with_profit_and_limited_construct_settle_at_4k() {
    // 1st Eligible Construct, using Profit.
    let mut app = super::available_forces::unlaunched("profit-1st-", "issue-525");
    prepare(&app.save, &["pass", "directorio:pass", "government:pass"]);
    app.launch_size("3840x2160");
    let menu = app.settle();
    assert_eq!(menu["observation"]["owner"], "Syndicate");
    assert_eq!(menu["observation"]["resources"], json!([9, 1, 6, 15]));
    let construct = choices(&menu)
        .iter()
        .find(|c| c["id"].as_str().unwrap().ends_with(":syndicate:construct"))
        .unwrap();
    assert_eq!(construct["label"], "Construct · Operation");
    assert_eq!(construct["supported"], true);
    let revision = app.revision();
    app.activate("option:syndicate:construct", revision);
    app.capture("construct-option");
    app.choose("syndicate:construct");
    let open = app.settled_table();
    assert_eq!(
        choice_part(&open, "choice-heading")["text"],
        "Syndicate · Construct"
    );
    assert_eq!(open["observation"]["executing"], "Syndicate");
    app.capture("construct-opened");

    let at = app.revision();
    app.activate("space:havana", at);
    app.capture("havana-construct-popover");
    app.activate("popover:commit", at);
    let paid = app.settled_table();
    assert_eq!(paid["observation"]["resources"][3], 10);
    assert_eq!(casinos(&paid, "havana"), (1, 1));

    choose_row(&mut app, "profit");
    let mode = app.settled_table();
    assert_eq!(mode["observation"]["profit"]["mode"], true);
    assert_eq!(mode["observation"]["profit"]["reach"], json!(["havana"]));
    app.capture("profit-mode");
    let police = choices(&mode)
        .iter()
        .find(|c| c["label"] == "Government Police" && c["site"]["space"] == "havana")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .split_once(':')
        .unwrap()
        .1
        .to_owned();
    let at = app.revision();
    app.activate("space:havana", at);
    app.activate(&format!("popover:row:{police}"), at);
    app.capture("profit-havana-popover");
    app.activate("popover:commit", at);
    let selected = app.settled_table();
    assert_eq!(
        choice_part(&selected, "profit-outcome:1")["text"],
        "Government holds 1 Cash in Havana"
    );

    // A held Government client cannot commit Syndicate's Profit.
    let government = app.seat_agent(GOVERNMENT, "government");
    let before = app.save_bytes();
    let wrong = app.decide(&government, "profit:commit", "refused");
    assert!(
        wrong.to_string().contains("current decision owner"),
        "{wrong}"
    );
    assert_eq!(app.save_bytes(), before);

    choose_row(&mut app, "profit:commit");
    let mut placed = app.settled_table();
    if !placed["table"]["newspaper"]["open"].is_null() {
        placed = app.key("Escape");
    }
    assert_eq!(placed["observation"]["cash_available"], 3);
    let to_troops = "cash-transfer:havana:government:police:1:to:government:troops";
    assert!(offers(&placed, to_troops), "Government may transfer it");
    app.capture("profit-placed");

    let placed_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settle();
    assert_eq!(reopened["observation"], placed["observation"]);
    assert_eq!(app.save_bytes(), placed_bytes);

    let revision = app.revision();
    app.activate("option:end-construct", revision);
    app.capture("finish-briefing");
    app.choose("end-construct");
    // Government, which holds the Cash, is asked before the card settles (#560).
    assert_eq!(app.settled_table()["observation"]["cash_ask"], "Government");
    choose_row(&mut app, "keep-cash");
    let mut settled = app.settled_table();
    if !settled["table"]["newspaper"]["open"].is_null() {
        settled = app.key("Escape");
    }
    let after = &settled["observation"];
    assert_eq!(after["current_card"], 17);
    assert_eq!(
        after["eligibility"]["syndicate_box"],
        "OperationWithSpecialActivity"
    );
    assert_eq!(after["cash_available"], 3);
    assert_only_advance(&settled["observation"]);
    assert_eq!(
        choice_part(&settled, "execution-heading")["text"],
        "Syndicate · Construct"
    );
    let actions = settled["table"]["eligibility"]["track"]["actions"]
        .as_array()
        .unwrap();
    assert_eq!(actions.last().unwrap()["faction"], "Syndicate");
    app.capture("settled");
    app.quit();
    drop(app);

    // Limited Construct after Government's Havana Assault.
    let mut app = super::available_forces::unlaunched("limited-", "issue-525");
    prepare(
        &app.save,
        &[
            "pass",
            "directorio:pass",
            "government:assault",
            "assault:havana:syndicate",
            "end-assault",
        ],
    );
    app.launch_size("3840x2160");
    let menu = app.settle();
    assert_eq!(menu["observation"]["owner"], "Syndicate");
    assert_eq!(casinos(&menu, "havana"), (0, 1));
    let revision = app.revision();
    app.activate("option:syndicate:limited-operation", revision);
    app.capture("limited-option");
    app.choose("syndicate:limited-operation");
    let open = app.settled_table();
    assert_eq!(
        choice_part(&open, "choice-heading")["text"],
        "Syndicate · Limited Construct"
    );
    assert!(offers(&open, "back-to-choice"));
    let at = app.revision();
    app.activate("space:havana", at);
    app.activate("popover:row:construct:havana:open", at);
    app.capture("havana-reopen-popover");
    app.activate("popover:commit", at);
    let paid = app.settled_table();
    assert_eq!(paid["observation"]["resources"][3], 10);
    assert_eq!(casinos(&paid, "havana"), (1, 0));
    assert!(
        choices(&paid)
            .iter()
            .all(|c| !c["id"].as_str().unwrap().contains(":construct:")),
        "one space only"
    );
    assert!(!offers(&paid, "back-to-choice"));
    app.capture("limited-paid");
    choose_row(&mut app, "end-construct");
    let mut settled = app.settled_table();
    if !settled["table"]["newspaper"]["open"].is_null() {
        settled = app.key("Escape");
    }
    assert_eq!(
        settled["observation"]["eligibility"]["syndicate_box"],
        "LimitedOperation"
    );
    assert_only_advance(&settled["observation"]);
    assert_eq!(
        choice_part(&settled, "execution-heading")["text"],
        "Syndicate · Limited Construct"
    );
    app.capture("limited-settled");
    app.quit();
}
