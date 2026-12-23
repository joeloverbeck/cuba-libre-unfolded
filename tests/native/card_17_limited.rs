//! Card 17's Limited Operations at 3840 × 2160, through the rendered controls (#530
//! review X9, #523 review J9, #525 review K9): the longer Back and authorization texts
//! fit where they are drawn, the keyboard reaches Back, the transfer modal and the
//! giver's reply, and the ended panels after an Event are captured.
//!
//! The game logic these show is checked by the integration tests
//! (`card_17_assault`, `card_17_directorio_rally`, `card_17_construct`,
//! `back_after_transfer`); these natives check rendering and rendered input only.
use super::*;
use super::{available_forces::unlaunched, construct::choose_row};

/// A save at `actions` from seed 5's opening, launched at 4K.
fn launched(prefix: &str, actions: &[&str]) -> NativeRun {
    let mut app = unlaunched(prefix, "issue-521");
    let mut session = cuba_libre_unfolded::save::Session::create_seeded(&app.save, 5).unwrap();
    submit_setup(&mut session, actions);
    drop(session);
    app.launch_size("3840x2160");
    app.settle();
    app
}

/// Pins `action`'s row, unless it is pinned, and then commits it, both by Tab and
/// Enter (Enter on a pinned row unpins it).
fn by_keyboard(app: &mut Native, action: &str) -> Value {
    if app.table()["table"]["choice"]["pinned"] != action {
        app.press_by_keyboard(&format!("option:{action}"));
    }
    let revision = app.revision();
    app.press_by_keyboard(&format!("{revision}:{action}"))
}

/// Pins `action`'s row by the keyboard and checks its briefing is drawn on the lines
/// it was broken into.
fn pinned_fits(app: &mut Native, action: &str, capture: &str) -> Value {
    let pinned = app.press_by_keyboard(&format!("option:{action}"));
    assert_eq!(
        pinned["table"]["choice"]["pinned"], action,
        "{}",
        pinned["table"]["choice"]
    );
    assert_briefing_lines_fit(&pinned);
    app.capture(capture);
    pinned
}

/// The transfer modal's text parts, each drawn inside the viewport and none over
/// another (a text too long for its place would spill onto the next).
fn assert_transfer_text_fits(view: &Value) {
    let [width, height] = [
        view["table"]["viewport"][0].as_f64().unwrap(),
        view["table"]["viewport"][1].as_f64().unwrap(),
    ];
    let texts: Vec<(&str, [f64; 4])> = transfer_parts(view)
        .iter()
        .filter(|p| p["text"].as_str().is_some_and(|t| !t.is_empty()))
        .map(|p| (p["part"].as_str().unwrap(), rect_of(&p["bounds"])))
        .collect();
    assert!(!texts.is_empty(), "the modal draws text");
    for (name, [x0, y0, x1, y1]) in &texts {
        assert!(
            *x0 >= 0. && *y0 >= 0. && *x1 <= width && *y1 <= height,
            "{name} leaves the window: {:?}",
            [x0, y0, x1, y1]
        );
    }
    for (i, (a, ra)) in texts.iter().enumerate() {
        for (b, rb) in &texts[i + 1..] {
            let overlap_x = ra[0].max(rb[0]) < ra[2].min(rb[2]) - 0.5;
            let overlap_y = ra[1].max(rb[1]) < ra[3].min(rb[3]) - 0.5;
            assert!(
                !(overlap_x && overlap_y),
                "{a} {ra:?} is drawn over {b} {rb:?}"
            );
        }
    }
}

/// Opens the transfer modal by the keyboard and asks `giver` for `amount` (1 or 2).
fn ask_by_keyboard(app: &mut Native, giver: &str, amount: u8) -> Value {
    by_keyboard(app, "transfer");
    app.press_by_keyboard(&format!("transfer:tab:{giver}"));
    app.press_by_keyboard("transfer:direction:ask");
    let set = app.press_by_keyboard(&format!("transfer:quick:{amount}"));
    assert_transfer_text_fits(&set);
    let commit = set["table"]["transfer"]["state"]["commit"]
        .as_str()
        .unwrap_or_else(|| panic!("{}", set["table"]["transfer"]["state"]))
        .to_owned();
    app.press_by_keyboard(&commit)
}

/// The giver authorizes `amount` by the keyboard; the modal's texts fit first.
fn authorize_by_keyboard(app: &mut Native, amount: u8, capture: &str) -> Value {
    let asked = app.table();
    assert!(
        asked["table"]["transfer"]["state"]["shown"] == true,
        "{}",
        asked["table"]["transfer"]
    );
    assert_transfer_text_fits(&asked);
    app.capture(capture);
    let set = app.press_by_keyboard(&format!("transfer:quick:{amount}"));
    assert_transfer_text_fits(&set);
    let commit = set["table"]["transfer"]["state"]["commit"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        commit.ends_with(&format!(":authorize:{amount}")),
        "{commit}"
    );
    app.press_by_keyboard(&commit)
}

fn resources(view: &Value) -> Value {
    view["observation"]["resources"].clone()
}

/// X9: Government's Limited Assault after Terror in Santiago and Directorio's Pass
/// (6, 0, 6, 14). By the keyboard Government opens it, reads Back's briefing (with
/// "Resource transfers already made stay"), asks Directorio for 2, Directorio
/// authorizes 2 from the modal, and Government goes back to its action choice and
/// Passes: 8 + 3 = 11 (R 2.3.3), Directorio 4.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Limited Assault's Back and authorization texts by keyboard at 4K"]
fn native_card_17_limited_assault_back_and_transfer_texts_fit_by_keyboard_at_4k() {
    let mut app = launched(
        "card-17-limited-assault-keys-",
        &[
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:santiago",
            "end-terror",
            "directorio:pass",
        ],
    );
    assert_eq!(resources(&app.table()), json!([6, 0, 6, 14]));
    pinned_fits(&mut app, "government:assault", "limited-assault-row");
    let open = by_keyboard(&mut app, "government:assault");
    assert_eq!(open["observation"]["executing"], "Government");
    let back = pinned_fits(&mut app, "back-to-choice", "limited-assault-back-briefing");
    assert!(
        note_words(&back, "briefing-value:OPTION").contains("Resource transfers already made stay"),
        "Back's briefing names the transfers"
    );

    ask_by_keyboard(&mut app, "directorio", 2);
    assert_eq!(app.table()["observation"]["owner"], "Directorio");
    authorize_by_keyboard(&mut app, 2, "limited-assault-authorize");
    let funded = app.table();
    assert_eq!(resources(&funded), json!([8, 0, 4, 14]));
    assert_eq!(funded["observation"]["owner"], "Government");

    let returned = by_keyboard(&mut app, "back-to-choice");
    assert_eq!(returned["observation"]["executing"], Value::Null);
    assert_eq!(resources(&returned), json!([8, 0, 4, 14]));
    app.capture("limited-assault-back-notice");
    let passed = by_keyboard(&mut app, "government:pass");
    assert_eq!(resources(&passed), json!([11, 0, 4, 14]));
    app.quit();
}

/// X9 and J9: Directorio's Limited Rally after Terror in Santiago (6, 0, 5, 14). By the
/// keyboard it opens Limited Rally, reads Back's briefing, asks Syndicate for 1, which
/// Syndicate authorizes from the modal (Directorio 6, Syndicate 13). A removal commits
/// the Rally; the give modal then says "pay for Limited Rally first". Camagüey
/// Province is paid and Finish Rally settles the card. On a second save, Directorio's
/// Rally after 26July's shaded Event finishes in Camagüey Province and the ended panel
/// gives the after-Event box note.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Limited Rally's Back, transfer and ended panels by keyboard at 4K"]
fn native_card_17_limited_rally_back_transfer_and_ended_panels_at_4k() {
    let mut app = launched(
        "card-17-limited-rally-keys-",
        &[
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:santiago",
            "end-terror",
        ],
    );
    assert_eq!(resources(&app.table()), json!([6, 0, 5, 14]));
    by_keyboard(&mut app, "directorio:limited-operation");
    let back = pinned_fits(&mut app, "back-to-choice", "limited-rally-back-briefing");
    assert!(
        note_words(&back, "briefing-value:OPTION").contains("Resource transfers already made stay"),
        "Back's briefing names the transfers"
    );
    ask_by_keyboard(&mut app, "syndicate", 1);
    authorize_by_keyboard(&mut app, 1, "limited-rally-authorize");
    assert_eq!(resources(&app.table()), json!([6, 0, 6, 13]));

    // A removal is the Rally's first effect; the payment's reserve then binds a Resource transfer.
    choose_row(&mut app, "remove");
    let revision = app.revision();
    app.activate(
        "piece:camaguey-province Directorio Guerrilla Underground",
        revision,
    );
    app.activate("popover:commit", revision);
    choose_row(&mut app, "done-removal");
    by_keyboard(&mut app, "transfer");
    app.press_by_keyboard("transfer:tab:government");
    app.press_by_keyboard("transfer:direction:give");
    let give = app.press_by_keyboard("transfer:quick:max");
    assert_transfer_text_fits(&give);
    assert!(
        transfer_part(&give, "limit:reserve").contains("pay for Limited Rally first to give more"),
        "{}",
        transfer_part(&give, "limit:reserve")
    );
    app.capture("limited-rally-pay-first");
    let revision = app.revision();
    app.press_by_keyboard(&format!("{revision}:back"));

    let revision = app.revision();
    app.activate("space:camaguey-province", revision);
    app.activate("popover:commit", revision);
    let settled = by_keyboard(&mut app, "paid-rally:finish");
    assert_eq!(
        settled["observation"]["eligibility"]["directorio_box"],
        "LimitedOperation"
    );
    app.capture("limited-rally-ended");
    app.quit();

    // The Rally after the Event: its ended panel's box note (#523, J9).
    let mut app = launched(
        "card-17-rally-after-event-",
        &["event:shaded", "resolve-shaded"],
    );
    by_keyboard(&mut app, "directorio:rally");
    let revision = app.revision();
    app.activate("space:camaguey-province", revision);
    app.activate("popover:commit", revision);
    let ended = by_keyboard(&mut app, "paid-rally:finish");
    assert_eq!(
        ended["observation"]["eligibility"]["directorio_box"],
        "OperationWithSpecialActivity"
    );
    assert_eq!(
        note_words(&ended, "ended-note:box"),
        "Directorio's Rally after the Event takes the Operation + Special Activity box, without a Special Activity (local policy, #523; R 2.3.4)."
    );
    app.capture("rally-after-event-ended");
    app.quit();
}

/// K9: Syndicate's Limited Construct after Terror and two Passes (9, 0, 6, 14). By the
/// keyboard it opens Limited Construct, reads Back's briefing, asks Government for 2,
/// which Government authorizes from the modal (Government 7, Syndicate 16), and goes
/// back to its action choice, keeping the 2. On a second save, Syndicate's Construct
/// after 26July's shaded Event and two Passes builds in Havana, and the ended panel
/// gives the after-Event box note.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Limited Construct's Back, transfer handoff and ended panel at 4K"]
fn native_card_17_limited_construct_back_transfer_and_ended_panel_at_4k() {
    let mut app = launched(
        "card-17-limited-construct-keys-",
        &[
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:santiago",
            "end-terror",
            "directorio:pass",
            "government:pass",
        ],
    );
    assert_eq!(resources(&app.table()), json!([9, 0, 6, 14]));
    by_keyboard(&mut app, "syndicate:limited-operation");
    pinned_fits(
        &mut app,
        "back-to-choice",
        "limited-construct-back-briefing",
    );
    ask_by_keyboard(&mut app, "government", 2);
    assert_eq!(app.table()["observation"]["owner"], "Government");
    authorize_by_keyboard(&mut app, 2, "limited-construct-authorize");
    assert_eq!(resources(&app.table()), json!([7, 0, 6, 16]));
    let returned = by_keyboard(&mut app, "back-to-choice");
    assert_eq!(returned["observation"]["executing"], Value::Null);
    assert_eq!(resources(&returned), json!([7, 0, 6, 16]));
    app.capture("limited-construct-back-notice");
    app.quit();

    let mut app = launched(
        "card-17-construct-after-event-",
        &[
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            "government:pass",
        ],
    );
    by_keyboard(&mut app, "syndicate:construct");
    let revision = app.revision();
    app.activate("space:havana", revision);
    app.activate("popover:commit", revision);
    let ended = by_keyboard(&mut app, "end-construct");
    assert_eq!(
        ended["observation"]["eligibility"]["syndicate_box"],
        "OperationWithSpecialActivity"
    );
    assert_eq!(
        note_words(&ended, "ended-note:box"),
        "The 2nd Eligible's Construct takes the Operation + Special Activity box, with or without Profit, Muscle or Bribe (local policy; R 2.3.4)."
    );
    app.capture("construct-after-event-ended");
    app.quit();
}
