//! #402: Government's mid-Event side decisions during either text of *Fangio* (card 21)
//! at 3840×2160: voluntary removal (R 1.4.1), Resource transfers with giver authority
//! (R 1.5.1), R 4.5.2 Cash-holder removal for a Government Troop holding Cash, refusal
//! of an obsolete shaded selection without partial Event effect, same-build restart and
//! faction-seat reconnect, and inspection-only voluntary Cash transfer visibility.
//!
//! Played routes from card 20 Construct with Profit (Cash under Government's Troops in
//! Havana carried forward onto card 21).
use super::construct::choose_row;
use super::faction_seats::{DIRECTORIO, GOVERNMENT, SYNDICATE};
use super::syndicate_card_20::popover_rows;
use super::*;
use cuba_libre_unfolded::save::Session;

/// Played route: card 20 Havana tie -> Construct with Profit placing 1 Cash under
/// Government's Troops in Havana -> finish Construct -> advance to card 21 (*Fangio*).
fn reach_fangio_with_government_cash(path: &Path) {
    let mut session = Session::create_seeded(path, Session::KIDNAP_ROLLS_1).unwrap();
    submit_setup(
        &mut session,
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:pass",
            "syndicate:pass",
            "advance-card",
            "m26:event",
            "manifesto:decline",
            "manifesto:place:camaguey-province:guerrilla-base",
            "manifesto:place:havana:guerrilla-guerrilla",
            "manifesto:decline",
            "directorio:rally",
            "paid-rally:camaguey-province:place:2",
            "paid-rally:finish",
            "advance-card",
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:government:troops",
            "profit:commit",
            "end-construct",
            "advance-card",
        ],
    );
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Fangio side decisions, Cash-holder removal and obsolete selection at 4K"]
fn native_fangio_side_decisions_and_cash_holder_removal() {
    // ── Part 1: Shaded Fangio side decisions, giver seats + reconnect, Government Cash-
    //    holder removal (R 4.5.2), obsolete selection refusal & tag fit, restart, commit.
    let mut app = available_forces::unlaunched("fangio-side-", "issue-402");
    reach_fangio_with_government_cash(&app.save);
    app.launch_size("3840x2160");
    let opening = app.settle();
    assert_eq!(opening["observation"]["current_card"], 21);
    assert_eq!(opening["observation"]["owner"], "Government");
    assert_eq!(opening["observation"]["cash_available"], 3);
    // Carried Cash already shows inspection-only `cash-transfer` at card 21 opening.
    choice_part(&opening, "option:cash-transfer");

    // Open shaded Fangio by pointer.
    choose_row(&mut app, "event:shaded");
    let open = app.settled_table();
    let rev = open["observation"]["revision"].as_u64().unwrap();
    let govt0 = open["observation"]["resources"][0].as_u64().unwrap();
    let dr0 = open["observation"]["resources"][2].as_u64().unwrap();
    let syn0 = open["observation"]["resources"][3].as_u64().unwrap();

    // Inspection-only voluntary Cash transfer is visible on the table panel with R 4.5.2.
    choice_part(&open, "option:transfer");
    choice_part(&open, "option:remove");
    choice_part(&open, "option:cash-transfer");
    app.activate("option:cash-transfer", rev);
    let briefing = app.table();
    assert_eq!(briefing["table"]["briefing"]["option"], "cash-transfer");
    let briefing_text = briefing["table"]["briefing"].to_string();
    assert!(
        briefing_text.contains("R 4.5.2")
            && briefing_text.contains("R 1.5.1")
            && briefing_text.contains("Voluntary Cash transfers"),
        "{briefing_text}"
    );
    app.capture("fangio-side-cash-transfer-briefing");
    app.key("Escape");

    // Select Las Villas Open Casino and Havana's Government Troop Cash holder.
    app.activate("space:las-villas", rev);
    app.activate("popover:row:fangio:shaded:open:las-villas", rev);
    let after_lv = app.activate("popover:commit", rev);
    let rev = after_lv["observation"]["revision"].as_u64().unwrap();

    app.activate("space:havana", rev);
    app.activate(
        "popover:row:fangio:shaded:cash:havana:government:troops:1",
        rev,
    );
    let ready = app.activate("popover:commit", rev);
    let ready_rev = ready["observation"]["revision"].as_u64().unwrap();
    assert!(
        ready["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == format!("{ready_rev}:fangio:shaded:commit")
                && c["supported"] == true)
    );

    // Hand Directorio and Syndicate to real faction seats to exercise giver authority
    // (authorize & decline) plus client disconnect/reconnect during open shaded Fangio.
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");

    // Open transfer modal by pointer and ask Directorio for 2 Resources.
    choose_row(&mut app, "transfer");
    let modal = app.table();
    assert_eq!(modal["table"]["transfer"]["state"]["shown"], true);
    let at = modal["observation"]["revision"].as_u64().unwrap();
    app.activate("transfer:tab:directorio", at);
    app.activate("transfer:direction:ask", at);
    app.activate("transfer:quick:2", at);
    let asked = app.choose("ask:2:2");
    assert_eq!(asked["observation"]["owner"], "Directorio");
    assert_eq!(asked["observation"]["executing"], "Government");
    let ask_rev = asked["observation"]["revision"].as_u64().unwrap();

    // Disconnect and reconnect Directorio: must recover exact decision owner, revision,
    // balances, choices, board spaces, Cash state, and pending Fangio selections!
    let (_, before_leave) = app.ask(&["observe", &directorio]);
    let (code, left) = app.ask(&["leave", &directorio]);
    assert_eq!((code, &left["status"]), (0, &json!("left")), "{left}");
    let (code, rejoined) = app.ask(&["join", "directorio"]);
    assert_eq!(
        (code, &rejoined["status"]),
        (0, &json!("joined")),
        "{rejoined}"
    );
    let directorio = rejoined["player"].as_str().unwrap().to_owned();
    let dr_view = &rejoined["view"];
    assert_eq!(dr_view["revision"], ask_rev);
    assert_eq!(dr_view["decision"]["yours"], true);
    assert_eq!(dr_view["decision"]["faction"], "Directorio");
    assert!(
        dr_view["decision"]["note"]
            .as_str()
            .unwrap()
            .contains("Fangio Event remains open"),
        "{}",
        dr_view["decision"]["note"]
    );
    assert_eq!(
        dr_view["state"]["resources"],
        asked["observation"]["resources"]
    );
    assert_eq!(
        dr_view["state"]["spaces"],
        before_leave["view"]["state"]["spaces"]
    );
    assert_eq!(
        dr_view["state"]["spaces"].as_array().unwrap().len(),
        asked["observation"]["spaces"].as_array().unwrap().len()
    );
    assert_eq!(
        dr_view["state"]["cash"],
        json!([{
            "space": "havana",
            "owner": "Government",
            "kind": "Troops",
            "state": "Ordinary",
            "holder": 1,
            "cash": 1
        }])
    );
    assert_eq!(
        dr_view["state"]["cash_available"],
        asked["observation"]["cash_available"]
    );
    assert_eq!(
        dr_view["state"]["fangio_shaded"],
        asked["observation"]["fangio_shaded"]
    );
    assert!(
        dr_view["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == format!("{ask_rev}:authorize:1") && c["supported"] == true)
    );

    // Directorio authorizes 1 Resource via its real seat; dismiss Edition and verify
    // balances and preserved shaded Fangio selections.
    app.decide(&directorio, "authorize:1", "applied");
    let _ = app.settled_table();
    let after_auth = app.key("Escape");
    assert_eq!(after_auth["observation"]["owner"], "Government");
    assert_eq!(after_auth["observation"]["resources"][0], govt0 + 1);
    assert_eq!(after_auth["observation"]["resources"][2], dr0 - 1);
    assert_eq!(
        after_auth["observation"]["fangio_shaded"]["selections"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // Ask Syndicate for 1 Resource; Syndicate declines via its real seat -> balances
    // unchanged and shaded Fangio restored cleanly.
    choose_row(&mut app, "transfer");
    let at = app.revision();
    app.activate("transfer:tab:syndicate", at);
    app.activate("transfer:direction:ask", at);
    app.activate("transfer:quick:1", at);
    let asked_syn = app.choose("ask:3:1");
    assert_eq!(asked_syn["observation"]["owner"], "Syndicate");
    app.decide(&syndicate, "decline", "applied");
    let _ = app.settled_table();
    let after_decline = app.key("Escape");
    assert_eq!(after_decline["observation"]["owner"], "Government");
    assert_eq!(after_decline["observation"]["resources"][3], syn0);

    // Release agent seats back to human before pointer removal.
    let (code, _) = app.ask(&["leave", &directorio]);
    assert_eq!(code, 0);
    let (code, _) = app.ask(&["leave", &syndicate]);
    assert_eq!(code, 0);
    app.key(DIRECTORIO);
    app.key(SYNDICATE);

    // Enter voluntary removal by pointer and remove the selected Government Troop
    // holding Cash in Havana, transferring its Cash to Government Police (R 4.5.2).
    choose_row(&mut app, "remove");
    let in_removal = app.settled_table();
    assert_eq!(
        choice_part(&in_removal, "choice-heading")["text"],
        "Government · Voluntary removal"
    );
    choice_part(&in_removal, "option:cash-transfer");
    let rem_rev = in_removal["observation"]["revision"].as_u64().unwrap();
    app.activate("piece:havana Government Troops Ordinary holder 1", rem_rev);
    let holder_open = app.settled_table();
    let card = &holder_open["table"]["popover"]["card"];
    assert_eq!(card["title"], "Government Troop");
    let rows = popover_rows(&holder_open);
    assert!(
        rows.iter().any(|(h, k, _)| {
            h == "Return the Troop holding Cash to Available" && k == "choose who receives its Cash"
        }) && rows
            .iter()
            .any(|(h, k, _)| h == "Government Police" && k == "Government owns it")
            && rows
                .iter()
                .any(|(h, k, _)| h == "Remove the Cash to Available" && k == "nobody owns it"),
        "{rows:?}"
    );
    app.capture("fangio-side-govt-holder-popover");

    let to_police = "remove:havana:troops:1:holder:1:cash:government:police";
    app.activate(&format!("popover:row:{to_police}"), rem_rev);
    let chosen = app.settled_table();
    let chosen_row = chosen["table"]["popover"]["card"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["chosen"] == true)
        .unwrap();
    assert_eq!(chosen_row["button"], "Remove 1 Troop");
    app.activate("popover:commit", rem_rev);
    let _ = app.settled_table();
    choose_row(&mut app, "done-removal");
    let obsolete = app.settled_table();

    // Obsolete Havana selection refuses commit without partial Event effect (Las Villas
    // stays closed!), shows `fangio-obsolete` note and single-line `Selected · holder gone`
    // space status tag inside `reason_bounds`.
    assert_eq!(
        obsolete["observation"]["fangio_shaded"]["obsolete"],
        json!(["havana"])
    );
    let obs_rev = obsolete["observation"]["revision"].as_u64().unwrap();
    let commit = obsolete["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == format!("{obs_rev}:fangio:shaded:commit"))
        .unwrap();
    assert_eq!(commit["supported"], false);
    choice_part(&obsolete, "fangio-obsolete");
    // Submitting `fangio:shaded:commit` while Havana is obsolete (both current and stale
    // revisions) is refused without mutating state, save, or Las Villas's closed Casino.
    let saved_obs = obsolete["observation"].clone();
    let before_refuse_bytes = app.save_bytes();
    for at in [ready_rev, obs_rev] {
        app.request(
            json!({"op":"activate","revision":at,"choice":format!("{at}:fangio:shaded:commit")}),
            false,
        );
    }
    let after_refuse = app.table();
    assert_eq!(after_refuse["observation"], saved_obs);
    assert_eq!(app.save_bytes(), before_refuse_bytes);
    let las_villas_closed = after_refuse["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "las-villas")
        .unwrap()["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["kind"] == "Casino" && p["state"] == "Closed" && p["count"] == 1);
    assert!(
        las_villas_closed,
        "Las Villas Casino must remain closed on refused obsolete commit"
    );
    app.capture("fangio-side-obsolete-panel");

    space_reason::hover(
        &mut app,
        "havana",
        "selectable",
        Some("Selected · holder gone"),
        "fangio-side-obsolete-tag",
    );
    app.point("area:propaganda");

    // Same-build restart preserves obsolete state, refusal, balances and Police Cash.
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settle();
    assert_eq!(reopened["observation"], saved_obs);

    // Unselect obsolete Havana via keyboard (Tab/Enter on the panel row and its commit),
    // replace with Police Cash holder (stacking 2 Cash on Government Police), and commit
    // shaded Fangio cleanly.
    let rev = reopened["observation"]["revision"].as_u64().unwrap();
    app.press_by_keyboard("option:fangio:shaded:unselect:havana");
    app.press_by_keyboard(&format!("{rev}:fangio:shaded:unselect:havana"));
    let after_unselect = app.settled_table();
    let rev = after_unselect["observation"]["revision"].as_u64().unwrap();
    assert!(
        after_unselect["observation"]["fangio_shaded"]["obsolete"]
            .as_array()
            .is_none_or(Vec::is_empty)
    );

    app.activate("space:havana", rev);
    app.activate(
        "popover:row:fangio:shaded:cash:havana:government:police:1",
        rev,
    );
    let ready_again = app.activate("popover:commit", rev);
    let rev = ready_again["observation"]["revision"].as_u64().unwrap();
    app.activate("option:fangio:shaded:commit", rev);
    let handoff = app.choose("fangio:shaded:commit");
    assert_eq!(handoff["observation"]["owner"], "Directorio");
    assert_eq!(handoff["observation"]["cash_available"], 2);
    assert_eq!(handoff["observation"]["resources"][0], govt0 + 1);
    assert_eq!(handoff["observation"]["resources"][2], dr0 - 1);
    choice_part(&handoff, "option:cash-transfer");
    app.capture("fangio-side-directorio-handoff-cash");

    // Both Directorio (deciding) and Government (Cash owner holding 2 stacked Cash!)
    // see inspection-only `cash-transfer` in their real faction-seat views at handoff.
    let dr_end = app.seat_agent(DIRECTORIO, "directorio");
    let gov_end = app.seat_agent(GOVERNMENT, "government");
    for (label, session_id) in [("Directorio", &dr_end), ("Government", &gov_end)] {
        let (_, seen) = app.ask(&["observe", session_id]);
        let offer = seen["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"].as_str().unwrap().ends_with(":cash-transfer"))
            .unwrap_or_else(|| panic!("{label} missing cash-transfer at handoff: {seen}"));
        assert_eq!(offer["supported"], false);
        let explanation = offer["explanation"].as_str().unwrap();
        assert!(
            explanation.contains("R 4.5.2")
                && explanation.contains("R 1.5.1")
                && explanation.contains("Voluntary Cash transfers"),
            "{label}: {explanation}"
        );
    }
    app.quit();

    // ── Part 2: Unshaded Fangio mid-Event side decisions (keyboard reach + transfer +
    //    removal) preserving all committed side effects on commit & Directorio handoff.
    let mut unshaded = available_forces::unlaunched("fangio-unshaded-side-", "issue-402");
    reach_fangio_with_government_cash(&unshaded.save);
    unshaded.launch_size("3840x2160");
    let u0 = unshaded.settle();
    let u_govt0 = u0["observation"]["resources"][0].as_u64().unwrap();
    let u_dr0 = u0["observation"]["resources"][2].as_u64().unwrap();
    choose_row(&mut unshaded, "event:unshaded");
    let u_open = unshaded.settled_table();
    choice_part(&u_open, "option:transfer");
    choice_part(&u_open, "option:remove");
    choice_part(&u_open, "option:cash-transfer");

    // Keyboard reach: Tab to `option:transfer` and open it, give 1 Resource to Directorio.
    let mut focused = String::new();
    for _ in 0..24 {
        let step = unshaded.key("Tab");
        focused = step["table"]["focus_mark"]
            .as_array()
            .and_then(|marks| marks.first())
            .and_then(|m| m["control"].as_str())
            .unwrap_or("")
            .to_owned();
        if focused == "option:transfer" {
            break;
        }
    }
    assert_eq!(
        focused, "option:transfer",
        "keyboard must reach option:transfer"
    );
    unshaded.press_by_keyboard("option:transfer");
    let modal = unshaded.choose("transfer");
    let at = modal["observation"]["revision"].as_u64().unwrap();
    unshaded.activate("transfer:tab:directorio", at);
    unshaded.activate("transfer:direction:give", at);
    unshaded.activate("transfer:quick:1", at);
    let after_give = unshaded.choose("give:2:1");
    assert_eq!(after_give["observation"]["owner"], "Government");
    assert_eq!(after_give["observation"]["resources"][0], u_govt0 - 1);
    assert_eq!(after_give["observation"]["resources"][2], u_dr0 + 1);

    // Enter removal mode via keyboard (Tab/Enter on `option:remove` and its commit),
    // return 1 non-holder Government Troop in Havana via pointer piece popover, leave
    // removal, and commit unshaded Fangio in Camagüey City.
    unshaded.press_by_keyboard("option:remove");
    let rem_open_rev = unshaded.revision();
    unshaded.press_by_keyboard(&format!("{rem_open_rev}:remove"));
    let u_rem = unshaded.revision();
    unshaded.activate("piece:havana Government Troops Ordinary", u_rem);
    unshaded.activate("popover:row:remove:havana:troops:1", u_rem);
    unshaded.activate("popover:commit", u_rem);
    let _ = unshaded.settled_table();
    choose_row(&mut unshaded, "done-removal");
    let rev = unshaded.revision();
    unshaded.activate("space:camaguey-city", rev);
    let done = unshaded.activate("popover:commit", rev);
    assert_eq!(done["observation"]["owner"], "Directorio");
    assert_eq!(done["observation"]["resources"][0], u_govt0 - 1);
    assert_eq!(done["observation"]["resources"][2], u_dr0 + 1);
    choice_part(&done, "option:cash-transfer");
    unshaded.quit();
}
