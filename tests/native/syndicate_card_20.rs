//! Syndicate's 2nd Eligible action on card 20 (#344): Construct without a Special
//! Activity ends the card, and Pass hands the 2nd Eligible role to Government. The
//! decision is reached through checked decisions of the played Havana tie (one
//! Directorio and one Syndicate Guerrilla returned); every later step is played at the
//! 4K table or by a held Syndicate client.
use super::construct::choose_row;
use super::*;
use cuba_libre_unfolded::save::Session;

const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";

/// The played Havana tie through The Twelve's return, at Syndicate's decision.
fn reach_syndicate_decision(path: &std::path::Path) {
    super::card_advance::reach_the_twelve(path);
    let mut session = Session::open(path, None).unwrap();
    submit_setup(&mut session, &["event:shaded", SPLIT]);
}

/// The observation's revision in a seat reply.
fn revision_of(view: &Value) -> u64 {
    view["observation"]["revision"].as_u64().unwrap()
}

/// The open surface `surface` of `table.layers`: its plate, its other drawn parts and its
/// text lines are on one global layer (#354), so no other tag, popover or panel can draw
/// between them.
fn assert_one_layer(view: &Value, surface: &str) {
    let layers = &view["table"]["layers"];
    let entry = layers
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["surface"] == surface)
        .unwrap_or_else(|| panic!("{surface} is not open: {layers}"));
    assert_eq!(
        entry["layers"].as_array().unwrap().len(),
        1,
        "{surface} draws its parts on several layers: {entry}"
    );
    assert!(entry["texts"].as_u64().unwrap() > 0, "{entry}");
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; an open space popover keeps the score tooltips closed at 4K"]
fn native_an_open_space_popover_keeps_every_score_tooltip_closed() {
    let mut app = super::available_forces::unlaunched("tooltip-clash-", "issue-354");
    reach_syndicate_decision(&app.save);
    app.launch_size("3840x2160");
    let decision = app.settled_table();
    assert_eq!(decision["observation"]["current_card"], 20);

    // Every other hover tag draws its plate and text on one layer too.
    for (component, surface) in [
        ("option:syndicate:construct", "briefing"),
        ("eligibility:action:0", "eligibility"),
        ("resources", "top"),
        ("card:current", "card"),
        ("pile:played", "pile"),
        ("space:santiago", "status"),
    ] {
        let shown = app.point(component);
        assert_one_layer(&shown, surface);
    }

    // Construct, then La Habana's popover, as the #349 playtest left it.
    let at = revision_of(&choose_row(&mut app, "syndicate:construct"));
    let open = app.activate("space:la-habana", at);
    assert_eq!(open["table"]["popover"]["space"], "la-habana");
    assert_one_layer(&open, "popover");
    let popover = open["table"]["popover"].clone();
    let observation = open["observation"].clone();

    // Each faction's score, its emblem and its margin, opens no tooltip while the
    // popover is open, however long the pointer rests there.
    for (index, faction) in ["Government", "M26", "Directorio", "Syndicate"]
        .into_iter()
        .enumerate()
    {
        for target in [format!("standing:{index}"), format!("margin:{index}")] {
            app.point(&target);
            let rested = app.advance(60);
            assert!(
                rested["table"]["victory"].is_null(),
                "{faction}'s tooltip opened over the popover: {}",
                rested["table"]["victory"]
            );
            assert_eq!(rested["table"]["victory_count"], 0);
            assert!(
                rested["table"]["hover"].is_null(),
                "{}",
                rested["table"]["hover"]
            );
            assert_eq!(
                rested["table"]["popover"], popover,
                "{target} moved the popover"
            );
            assert_eq!(rested["observation"], observation);
            if index == 0 && target.starts_with("standing:") {
                app.capture("popover-wins-over-government");
            }
        }
    }

    // Closing the popover gives the scores their tooltips back, each after the dwell.
    app.request(json!({"op":"key","revision":at,"key":"Escape"}), true);
    let closed = app.settled_table();
    assert!(
        closed["table"]["popover"].is_null(),
        "{}",
        closed["table"]["popover"]
    );
    for (index, faction) in ["Government", "M26", "Directorio", "Syndicate"]
        .into_iter()
        .enumerate()
    {
        for target in [format!("standing:{index}"), format!("margin:{index}")] {
            let shown = app.point(&target);
            assert_eq!(shown["table"]["victory"]["faction"], faction, "{target}");
            assert_eq!(shown["table"]["victory_count"], 1);
            assert_eq!(shown["table"]["hover"], faction);
            assert_one_layer(&shown, "victory");
            if index == 0 && target.starts_with("standing:") {
                app.capture("tooltip-after-the-popover-closed");
            }
        }
    }
    // With Syndicate's tooltip open under the pointer, a popover opened by the keyboard
    // on its space closes it.
    app.press_by_keyboard("space:la-habana");
    let reopened = app.advance(60);
    assert_eq!(reopened["table"]["popover"]["space"], "la-habana");
    assert!(
        reopened["table"]["victory"].is_null(),
        "{}",
        reopened["table"]["victory"]
    );
    assert!(reopened["table"]["hover"].is_null());
    app.quit();
}
