//! A removed holder's Cash (#348, R 4.5.2) at the 4K table. The position is Syndicate's
//! played card 20 Construct with Profit: the Havana tie route returning one Directorio
//! and one Syndicate Guerrilla, Las Villas paid, then Profit's Cash under Syndicate's
//! Guerrilla in Havana, prepared by the checked decisions the table makes (#346 plays
//! them natively). Every later step is played at the table or by a held client.
use super::faction_seats::{GOVERNMENT, SYNDICATE};
use super::syndicate_card_20::{popover_rows, wads};
use super::*;
use cuba_libre_unfolded::save::Session;

const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";
const HOLDER: &str = "remove:havana:underground:1";

/// Review W1's route: the return of Syndicate's Cash holder goes through the removal
/// preview. The piece popover lists Profit mode's holder rows for every other
/// Guerrilla or cube in Havana and the row that removes the Cash, warns that no
/// Syndicate Guerrilla stays, and offers Remove only on a chosen row. The pointer
/// commits a transfer to Government's Troops: the wad leaves the returned Guerrilla
/// and fades in above the Troop that splits from its group. A restart shows it at
/// rest. From the saved position before it, the keyboard reaches the same rows, and a
/// held Syndicate client is refused without a destination and then removes the Cash.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; the forced Cash transfer at 4K"]
fn native_a_returned_holder_s_cash_moves_where_syndicate_chooses() {
    let mut app = super::available_forces::unlaunched("cash-transfer-", "issue-348");
    super::card_advance::reach_the_twelve(&app.save);
    let mut session = Session::open(&app.save, None).unwrap();
    submit_setup(
        &mut session,
        &[
            "event:shaded",
            SPLIT,
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
        ],
    );
    drop(session);
    app.launch_size("3840x2160");
    let placed = app.settle();
    assert_eq!(
        wads(&placed)
            .into_iter()
            .map(|(space, owner, kind, cash, ..)| (space, owner, kind, cash))
            .collect::<Vec<_>>(),
        [("havana".into(), "Syndicate".into(), "Guerrilla".into(), 1)]
    );
    // A voluntary Cash transfer is listed for inspection only.
    let voluntary = placed["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"].as_str().unwrap().ends_with(":cash-transfer"))
        .expect("the voluntary transfer is listed");
    assert_eq!(voluntary["supported"], false);
    assert!(
        voluntary["explanation"]
            .as_str()
            .unwrap()
            .contains("“Voluntary Cash transfers”")
    );
    choice_part(&placed, "option:cash-transfer");

    super::construct::choose_row(&mut app, "remove");
    let at = app.revision();
    // The holder stands as its own group of 1 on the group's slot (#345).
    app.activate("piece:havana Syndicate Guerrilla Underground holder 1", at);
    let open = app.settle();
    let card = &open["table"]["popover"]["card"];
    assert_eq!(card["title"], "Syndicate Guerrilla · Underground");
    assert_eq!(
        popover_rows(&open)
            .into_iter()
            .map(|(head, kind, _)| (head, kind))
            .collect::<Vec<_>>(),
        [
            ("Holds Cash", "choose who receives it"),
            ("Government Troops", "Government owns it"),
            ("Government Police", "Government owns it"),
            ("Directorio Guerrilla · Underground", "Directorio owns it"),
            ("Remove the Cash to Available", "nobody owns it"),
        ]
        .map(|(h, k)| (h.to_owned(), k.to_owned()))
    );
    let lead = card["rows"][0]["lines"].to_string();
    assert!(
        lead.contains(
            "No Syndicate Guerrilla stays in Havana: a transfer gives the Cash to another faction."
        ),
        "{lead}"
    );
    // Nothing commits until a row is chosen.
    assert!(
        card["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["button"].is_null())
    );
    app.capture("holder-popover");

    let troops = format!("{HOLDER}:cash:government:troops");
    app.activate(&format!("popover:row:{troops}"), at);
    let chosen = app.settle();
    let row = chosen["table"]["popover"]["card"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["chosen"] == true)
        .expect("a chosen row")
        .clone();
    assert_eq!(row["choice"], format!("{at}:{troops}"));
    assert_eq!(row["button"], "Remove 1 Guerrilla");
    assert!(
        row["lines"].to_string().contains(
            "Havana: 1 Cash goes under Government's Troops. Government owns it (R 4.5.2)."
        ),
        "{}",
        row["lines"]
    );
    app.capture("holder-troops-chosen");
    let before = app.save_bytes();

    // The pointer's Remove: the Syndicate wad departs and the Troop splits from its
    // group before its wad fades in.
    app.request(
        json!({"op":"activate","revision":at,"component":"popover:commit"}),
        true,
    );
    let midway = app.request(json!({"op":"settle","steps":12}), true);
    let motions: Vec<(String, String, String)> = wads(&midway)
        .into_iter()
        .map(|(_, owner, kind, _, _, motion)| (owner, kind, motion))
        .collect();
    assert!(
        motions.contains(&("Syndicate".into(), "Guerrilla".into(), "departing".into())),
        "{motions:?}"
    );
    assert!(
        motions.contains(&("Government".into(), "Troops".into(), "arriving".into())),
        "{motions:?}"
    );
    app.capture("transfer-midway");
    let moved = app.settle();
    assert_eq!(
        wads(&moved),
        [(
            "havana".into(),
            "Government".into(),
            "Troops".into(),
            1,
            1.0,
            "resting".into()
        )]
    );
    assert_eq!(moved["observation"]["cash_available"], 3);
    assert_eq!(moved["observation"]["revision"], at + 1);
    app.capture("transfer-settled");

    // A same-build restart after the transfer resumes exactly, the wad at rest.
    let moved_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settle();
    assert_eq!(reopened["observation"], moved["observation"]);
    assert_eq!(app.save_bytes(), moved_bytes);
    assert_eq!(wads(&reopened), wads(&moved));
    app.quit();

    // From the saved position before the transfer: the keyboard reaches the piece,
    // its destination rows and Cancel, which decides nothing.
    std::fs::write(&app.save, &before).unwrap();
    app.launch_size("3840x2160");
    let at = app.revision();
    app.press_by_keyboard("own-piece:havana:underground");
    let directorio = format!("{HOLDER}:cash:directorio:underground");
    let keyed = app.press_by_keyboard(&format!("popover:row:{directorio}"));
    let chosen: Vec<(String, String, bool)> = popover_rows(&keyed);
    assert!(
        chosen.contains(&(
            "Directorio Guerrilla · Underground".into(),
            "Directorio owns it".into(),
            true
        )),
        "{chosen:?}"
    );
    app.press_by_keyboard("popover:cancel");
    assert_eq!(app.revision(), at);
    assert_eq!(app.save_bytes(), before);

    // Held clients: a wrong seat, no destination, an absent receiver and a stale
    // identity change nothing; the held Syndicate removes the Cash to Available.
    let government = app.seat_agent(GOVERNMENT, "government");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let wrong = app.decide(&government, &format!("{HOLDER}:cash:available"), "refused");
    assert!(
        wrong.to_string().contains("current decision owner"),
        "{wrong}"
    );
    let plain = app.decide(&syndicate, HOLDER, "refused");
    assert!(plain.to_string().contains("R 4.5.2"), "{plain}");
    app.decide(
        &syndicate,
        &format!("{HOLDER}:cash:26july:underground"),
        "refused",
    );
    let stale = (at - 1).to_string();
    let (code, refused) = app.ask(&[
        "choose",
        &syndicate,
        &stale,
        &format!("{stale}:{HOLDER}:cash:available"),
    ]);
    assert_eq!(code, 1, "{refused}");
    assert_eq!(app.save_bytes(), before);
    app.decide(&syndicate, &format!("{HOLDER}:cash:available"), "applied");
    let removed = app.settle();
    assert!(wads(&removed).is_empty());
    assert_eq!(removed["observation"]["cash_available"], 4);
    let (_, told) = app.ask(&["observe", &syndicate]);
    assert_eq!(told["view"]["state"]["cash_available"], 4);
    assert_eq!(told["view"]["state"]["cash"], json!([]));
    app.capture("removed-to-available");
    app.quit();
}
