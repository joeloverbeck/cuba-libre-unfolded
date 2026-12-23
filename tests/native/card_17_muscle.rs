//! #558: Syndicate's Muscle inside its Construct on *Alberto Bayo* (card 17), chosen on
//! the map with pointer and keyboard at 3840 × 2160. The rules, the refusals, the saves
//! and Rally's Muscle are `card_17_muscle`'s integration tests.
use super::*;
use super::{
    construct::choose_row,
    faction_seats::GOVERNMENT,
    map_keys::{press, tab_to},
};
use cuba_libre_unfolded::save::Session;

/// The text of the panel part `name`, on one line.
pub(super) fn words(view: &Value, name: &str) -> String {
    choice_part(view, name)["text"]
        .as_str()
        .unwrap()
        .replace('\n', " ")
}

/// The table once any Edition that opened is put away.
pub(super) fn settled(app: &mut Native) -> Value {
    let view = app.settled_table();
    if view["table"]["newspaper"]["open"].is_null() {
        view
    } else {
        app.key("Escape")
    }
}

/// After three Passes the human opens Syndicate's one Construct row, whose instruction
/// names Profit, Muscle and Bribe. In Muscle mode Havana is chosen and Camagüey City gives 1
/// Police by pointer, and Santiago de Cuba gives 1 by keyboard. The panel states both
/// origins and Havana's 4 → 6 before the commit, Government's seat cannot commit it, and
/// the ended Construct lists the Muscle under DONE.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained card-17 Muscle frames"]
fn native_card_17_muscle_takes_police_from_two_cities_at_4k() {
    let mut app = available_forces::unlaunched("muscle-", "issue-558");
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
    app.activate("option:syndicate:muscle", at);
    app.capture("muscle-before-an-operation");
    choose_row(&mut app, "syndicate:construct");
    let open = app.settled_table();
    assert!(
        words(&open, "construct-map-line").ends_with("You may also use Profit, Muscle or Bribe."),
        "{open}"
    );
    app.capture("construct-open");
    let at = app.revision();
    app.activate("space:havana", at);
    app.activate("popover:commit", at);
    app.settled_table();

    choose_row(&mut app, "muscle");
    app.settled_table();
    app.capture("choose-destination");
    let at = app.revision();
    let popover = app.activate("space:havana", at);
    assert_eq!(popover["table"]["popover"]["space"], "havana");
    app.capture("destination-popover");
    app.activate("popover:commit", at);
    let to = app.settled_table();
    assert_eq!(
        words(&to, "muscle-map-line"),
        "Muscle mode · choose 1 or 2 Police on the map · to Havana"
    );

    let at = app.revision();
    app.activate("space:camaguey-city", at);
    app.activate("popover:row:muscle:take:camaguey-city:1", at);
    app.capture("origin-popover");
    app.activate("popover:commit", at);
    app.settled_table();
    tab_to(&mut app, "space:santiago");
    press(&mut app, "Enter", "space:santiago");
    tab_to(&mut app, "popover:commit");
    press(&mut app, "Enter", "popover:commit");
    let selected = app.settled_table();
    assert_eq!(
        selected["observation"]["muscle"]["from"],
        json!([{"space": "camaguey-city", "count": 1}, {"space": "santiago", "count": 1}])
    );
    assert_eq!(
        words(&selected, "muscle-outcome:1"),
        "Muscle moves 1 Police from Camagüey City (2 → 1)"
    );
    assert_eq!(
        words(&selected, "muscle-outcome:2"),
        "Muscle moves 1 Police from Santiago de Cuba (1 → 0)"
    );
    assert_eq!(
        words(&selected, "muscle-outcome:3"),
        "Havana: Government Police 4 → 6"
    );
    app.capture("two-origins");

    let government = app.seat_agent(GOVERNMENT, "government");
    let before = app.save_bytes();
    app.decide(&government, "muscle:commit", "refused");
    assert_eq!(app.save_bytes(), before);
    choose_row(&mut app, "muscle:commit");
    let moved = settled(&mut app);
    assert_eq!(moved["observation"]["special_activity"], "Muscle");
    let record =
        "Muscle · 1 Police from Camagüey City and 1 Police from Santiago de Cuba to Havana";
    assert_eq!(words(&moved, "muscle-record"), record);
    app.capture("committed");

    choose_row(&mut app, "end-construct");
    let ended = settled(&mut app);
    assert_eq!(
        ended["observation"]["eligibility"]["syndicate_box"],
        "OperationWithSpecialActivity"
    );
    assert_eq!(words(&ended, "muscle-record"), record);
    app.capture("settled");
    app.quit();
}
