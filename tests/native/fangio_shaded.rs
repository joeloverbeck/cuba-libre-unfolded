//! #401: Fangio's shaded Event (card 21) and Directorio's 2nd Eligible handoff at 4K.
//!
//! Played route from card 20 Construct with Profit (Las Villas closed Casino + Havana
//! Syndicate Cash carried forward): exercises a closed-only Casino space popover,
//! Havana's holder rows (including existing Cash stack), editing/replacing/removing
//! selections by pointer and keyboard without board mutation, restart with a pending
//! selection and after commit, combined ON COMMIT list, faction-seat observations,
//! Directorio's 2nd Eligible handoff panel, Editions and refusals.
use super::faction_seats::{DIRECTORIO, GOVERNMENT};
use super::syndicate_card_20::popover_rows;
use super::*;
use cuba_libre_unfolded::save::Session;

fn reach_fangio_with_profit_cash(path: &Path) {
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
            "profit:place:havana:syndicate:underground",
            "profit:commit",
            "end-construct",
            "advance-card",
        ],
    );
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Fangio shaded Event mixed pair and Directorio handoff at 4K"]
fn native_fangio_shaded_edits_commits_and_hands_off_to_directorio() {
    let mut app = available_forces::unlaunched("fangio-shaded-", "issue-401");
    reach_fangio_with_profit_cash(&app.save);
    app.launch_size("3840x2160");
    let opening = app.settle();
    let rev0 = opening["observation"]["revision"].as_u64().unwrap();
    assert_eq!(opening["observation"]["current_card"], 21);
    assert_eq!(opening["observation"]["owner"], "Government");
    assert_eq!(opening["observation"]["cash_available"], 3);
    let resources_before = opening["observation"]["resources"].clone();
    let spaces_before = opening["observation"]["spaces"].clone();

    // Open shaded Fangio by pointer.
    app.activate("option:event:shaded", rev0);
    let open = app.choose("event:shaded");
    let rev = open["observation"]["revision"].as_u64().unwrap();
    assert_eq!(open["observation"]["executing"], "Government");
    assert_eq!(open["observation"]["fangio_shaded"]["max_effects"], 2);
    assert_eq!(
        open["observation"]["fangio_shaded"]["reach"],
        json!(["havana", "las-villas"])
    );
    let selectable: Vec<&str> = open["table"]["map_targets"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["state"] == "selectable")
        .map(|t| t["space"].as_str().unwrap())
        .collect();
    assert_eq!(selectable, ["havana", "las-villas"]);

    // Verify shaded Fangio space-tag reasons fit strictly on one line inside reason_bounds.
    space_reason::hover(
        &mut app,
        "las-villas",
        "selectable",
        Some("Open Casino or place Cash"),
        "fangio-shaded-las-villas-open-or-cash",
    );
    space_reason::hover(
        &mut app,
        "havana",
        "selectable",
        Some("Place 1 Cash here"),
        "fangio-shaded-havana-cash",
    );
    space_reason::hover(
        &mut app,
        "pinar-del-rio",
        "not-involved",
        Some("No closed Casino or piece"),
        "fangio-shaded-pinar-refused",
    );
    space_reason::hover(
        &mut app,
        "oriente",
        "not-involved",
        Some("No Casino here (Card 21)"),
        "fangio-shaded-oriente-no-casino",
    );
    app.point("area:propaganda");

    // Closed-only Casino space popover (Las Villas): lists both opening its closed
    // Casino for free and placing Cash under Government's Troops.
    app.activate("space:las-villas", rev);
    let lv_pop = app.table();
    let lv_rows = popover_rows(&lv_pop);
    assert_eq!(
        lv_rows,
        [
            (
                "Open 1 closed Casino".into(),
                "Free · 0 Resources".into(),
                true
            ),
            (
                "Government Troops".into(),
                "Government owns it".into(),
                false
            ),
        ]
    );
    app.capture("fangio-las-villas-popover");

    // Pick Cash in Las Villas first, then replace it with Open, then remove it in the
    // panel: none of these edits mutate board pieces, Cash or Resources.
    app.activate(
        "popover:row:fangio:shaded:cash:las-villas:government:troops",
        rev,
    );
    let after_lv_cash = app.activate("popover:commit", rev);
    let rev = after_lv_cash["observation"]["revision"].as_u64().unwrap();
    assert_eq!(after_lv_cash["observation"]["spaces"], spaces_before);
    assert_eq!(after_lv_cash["observation"]["cash_available"], 3);
    space_reason::hover(
        &mut app,
        "las-villas",
        "selectable",
        Some("Selected · 1 Cash"),
        "fangio-shaded-las-villas-selected-cash",
    );
    app.point("area:propaganda");

    app.activate("space:las-villas", rev);
    app.activate("popover:row:fangio:shaded:open:las-villas", rev);
    let after_lv_open = app.activate("popover:commit", rev);
    let rev = after_lv_open["observation"]["revision"].as_u64().unwrap();
    assert_eq!(
        after_lv_open["observation"]["fangio_shaded"]["selections"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    space_reason::hover(
        &mut app,
        "las-villas",
        "selectable",
        Some("Selected · Open Casino"),
        "fangio-shaded-las-villas-selected-open",
    );
    app.point("area:propaganda");

    // Remove Las Villas from the selection in the execution panel by pointer.
    app.activate("option:fangio:shaded:unselect:las-villas", rev);
    let after_remove = app.choose("fangio:shaded:unselect:las-villas");
    assert_eq!(
        after_remove["observation"]["fangio_shaded"]["selections"],
        json!([])
    );

    // Keyboard reach: Tab to closed-only Las Villas, open its popover, pick Open 1
    // closed Casino and confirm via keyboard; then remove it via keyboard in the panel
    // (`option:fangio:shaded:unselect:las-villas`) and re-select via keyboard.
    let kb_open = app.press_by_keyboard("space:las-villas");
    assert_eq!(kb_open["table"]["popover"]["card"]["space"], "las-villas");
    app.press_by_keyboard("popover:row:fangio:shaded:open:las-villas");
    let after_kb = app.press_by_keyboard("popover:commit");
    assert_eq!(
        after_kb["observation"]["fangio_shaded"]["selections"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    app.press_by_keyboard("option:fangio:shaded:unselect:las-villas");
    let at = app.revision();
    app.press_by_keyboard(&format!("{at}:fangio:shaded:unselect:las-villas"));
    let kb_removed = app.settled_table();
    assert_eq!(
        kb_removed["observation"]["fangio_shaded"]["selections"],
        json!([])
    );
    app.press_by_keyboard("space:las-villas");
    app.press_by_keyboard("popover:row:fangio:shaded:open:las-villas");
    let after_kb = app.press_by_keyboard("popover:commit");
    let rev = after_kb["observation"]["revision"].as_u64().unwrap();
    assert_eq!(
        after_kb["observation"]["fangio_shaded"]["selections"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Havana popover: names each holder's piece, faction owner and existing Cash stack.
    app.activate("space:havana", rev);
    let havana_pop = app.table();
    let h_rows = popover_rows(&havana_pop);
    assert!(
        h_rows.iter().any(|(head, kind, _)| {
            head == "Directorio Guerrilla · Underground" && kind == "Directorio owns it"
        }),
        "{h_rows:?}"
    );
    assert!(
        h_rows.iter().any(|(head, kind, _)| {
            head == "Syndicate Guerrilla · Underground · holding Cash"
                && kind == "Syndicate owns it"
        }),
        "{h_rows:?}"
    );
    app.capture("fangio-havana-popover");

    // Pick Directorio's Guerrilla in Havana to complete the mixed pair.
    app.activate(
        "popover:row:fangio:shaded:cash:havana:directorio:underground",
        rev,
    );
    let ready = app.activate("popover:commit", rev);
    let pending_rev = ready["observation"]["revision"].as_u64().unwrap();
    assert_eq!(ready["observation"]["spaces"], spaces_before);
    assert_eq!(ready["observation"]["resources"], resources_before);
    assert_eq!(ready["observation"]["cash_available"], 3);

    // Execution panel lists the combined ON COMMIT items.
    let on_commit_items: Vec<&str> = ready["table"]["result_lists"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|list| list["kind"] == "on-commit-result")
        .flat_map(|list| list["items"].as_array().unwrap().iter())
        .map(|item| item.as_str().unwrap())
        .collect();
    assert!(
        on_commit_items.contains(&"Las Villas: 1 Syndicate Casino closed → open"),
        "{on_commit_items:?}"
    );
    assert!(
        on_commit_items.contains(&"Directorio holds 1 Cash in Havana"),
        "{on_commit_items:?}"
    );
    assert!(
        on_commit_items.contains(&"Cash Available 3 → 2"),
        "{on_commit_items:?}"
    );
    assert!(
        on_commit_items.contains(&"Records Event (R 2.3.4)"),
        "{on_commit_items:?}"
    );
    assert!(
        on_commit_items.contains(&"Government becomes Ineligible for card 22"),
        "{on_commit_items:?}"
    );
    app.capture("fangio-shaded-panel-on-commit");

    // Restart with the edited selection: exact replay restores it without committing.
    let pending_obs = ready["observation"].clone();
    app.quit();
    app.launch_size("3840x2160");
    let reopened_pending = app.settle();
    assert_eq!(reopened_pending["observation"], pending_obs);

    // Compare faction-seat observations and refuse wrong-seat & stale submissions.
    let government = app.seat_agent(GOVERNMENT, "government");
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let (_, govt_seen) = app.ask(&["observe", &government]);
    assert_eq!(govt_seen["view"]["decision"]["stands"], "open");
    assert_eq!(govt_seen["view"]["decision"]["yours"], true);
    assert_eq!(
        govt_seen["view"]["state"]["fangio_shaded"]["selections"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let pending_bytes = app.save_bytes();
    app.decide(&directorio, "fangio:shaded:commit", "refused");
    let stale_rev = (pending_rev - 1).to_string();
    let stale_id = format!("{stale_rev}:fangio:shaded:commit");
    let (code, stale_reply) = app.ask(&["choose", &government, &stale_rev, &stale_id]);
    assert_eq!(code, 1);
    assert_eq!(stale_reply["status"], "refused");
    assert_eq!(app.save_bytes(), pending_bytes);

    // Commit once through Government's held seat: the shaded Fangio Edition opens for
    // the human player before dismissal.
    app.decide(&government, "fangio:shaded:commit", "applied");
    let edition = app.settled_table();
    let open_edition = &edition["table"]["newspaper"]["open"];
    assert!(
        !open_edition.is_null(),
        "shaded Fangio Edition must open after held Government commits: {}",
        edition["table"]["newspaper"]
    );
    let report = &open_edition["report"];
    assert_eq!(report["card"], 21);
    assert_eq!(report["faction"], "Government");
    assert_eq!(report["action"], "event-shaded");
    assert_eq!(report["recorded"], "Event");
    let fangio_article = report["articles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["title"] == "Fangio")
        .unwrap_or_else(|| panic!("missing Fangio article in {report}"));
    let lines: Vec<&str> = fangio_article["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l.as_str().unwrap())
        .collect();
    assert!(
        lines
            .iter()
            .any(|l| l.contains("Las Villas: 1 closed Casino opened"))
            && lines
                .iter()
                .any(|l| l
                    .contains("Havana: 1 Cash under Directorio's Guerrilla, Directorio owns it")),
        "{lines:?}"
    );
    app.capture("fangio-shaded-edition");
    let handoff = app.key("Escape");
    assert!(handoff["table"]["newspaper"]["open"].is_null());
    let committed_obs = handoff["observation"].clone();
    assert_eq!(committed_obs["owner"], "Directorio");
    assert!(committed_obs["executing"].is_null());
    assert_eq!(committed_obs["resources"], resources_before);
    assert_eq!(committed_obs["cash_available"], 2);
    assert_eq!(committed_obs["eligibility"]["government_box"], "Event");
    assert_eq!(
        choice_part(&handoff, "choice-heading")["text"],
        "Directorio · 2nd Eligible"
    );
    let record_text = choice_part(&handoff, "fangio-record")["text"]
        .as_str()
        .unwrap();
    assert!(record_text.contains("Las Villas"), "{record_text}");
    let record_text_2 = choice_part(&handoff, "fangio-record:2")["text"]
        .as_str()
        .unwrap();
    assert!(
        record_text_2.contains("Havana") && record_text_2.contains("Directorio"),
        "{record_text_2}"
    );

    // Sequence of Play clears Government's 1st role and shows Directorio 2nd.
    let roles: Vec<(&str, Option<&str>)> = handoff["table"]["eligibility"]["track"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["faction"].as_str().unwrap(), row["role"].as_str()))
        .collect();
    assert_eq!(
        roles,
        [
            ("M26", None),
            ("Syndicate", None),
            ("Government", None),
            ("Directorio", Some("2nd")),
        ]
    );
    app.capture("fangio-directorio-handoff");

    // Directorio's faction-seat view sees the actual results, Cash ownership,
    // executable Pass, and inspection-only Operation with optional Special Activity.
    let (_, dr_seen) = app.ask(&["observe", &directorio]);
    let dr_view = &dr_seen["view"];
    assert_eq!(dr_view["decision"]["stands"], "open");
    assert_eq!(dr_view["decision"]["faction"], "Directorio");
    assert_eq!(dr_view["decision"]["yours"], true);
    assert_eq!(dr_view["proclamations"]["can_publish"], true);
    assert_eq!(dr_view["state"]["cash_available"], 2);
    assert_eq!(dr_view["state"]["fangio_shaded"]["committed"], true);
    let dr_cash = dr_view["state"]["cash"].as_array().unwrap();
    assert_eq!(dr_cash.len(), 2);
    assert!(dr_cash.iter().any(|c| c["owner"] == "Directorio"));
    assert!(dr_cash.iter().any(|c| c["owner"] == "Syndicate"));
    let last_report = dr_view["results"].as_array().unwrap().last().unwrap();
    assert_eq!(last_report["faction"], "Government");
    assert_eq!(last_report["action"], "event-shaded");
    assert_eq!(last_report["complete"], true);

    // Repeated commit and inspection-only Directorio action are refused without mutation.
    let done_bytes = app.save_bytes();
    app.decide(&government, "fangio:shaded:commit", "refused");
    app.decide(&directorio, "directorio:march", "refused");
    assert_eq!(app.save_bytes(), done_bytes);

    // Restart after commit restores the exact Directorio handoff and Directorio's real
    // seat brief returned on join reflects updated Cash and standings.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], committed_obs);
    app.key(DIRECTORIO);
    let (code, joined) = app.ask(&["join", "directorio"]);
    assert_eq!((code, &joined["status"]), (0, &json!("joined")), "{joined}");
    let dr_brief = &joined["brief"];
    assert_eq!(dr_brief["faction"], "Directorio");
    assert_eq!(dr_brief["revision"], committed_obs["revision"]);
    assert_eq!(dr_brief["cash"]["available"], 2);
    let brief_cash = dr_brief["cash"]["held"].as_array().unwrap();
    assert_eq!(brief_cash.len(), 2);
    assert!(brief_cash.iter().any(|c| c["owner"] == "Directorio"));
    assert!(brief_cash.iter().any(|c| c["owner"] == "Syndicate"));
    let syn_rival = dr_brief["rivals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["standing"]["faction"] == "Syndicate")
        .unwrap();
    assert_eq!(syn_rival["standing"], committed_obs["standings"][3]);
    app.quit();
}

/// #433: Pass as Directorio after either Government Fangio Event at 3840×2160.
///
/// Exercises:
/// 1. Human Directorio after unshaded Fangio (Havana shift): pins Pass to preview +1
///    Resource (4 → 5) and all four card 22 Eligibility adjustments, commits Pass with
///    no Edition emitted, verifies the ended panel (Pass record, 4 Eligibility items,
///    retained Fangio context, Raúl preview), occupied PASS box hover tag, readable Raúl
///    card tag, and same-build reopen.
/// 2. Agent-held Directorio after shaded Fangio (Las Villas open + Directorio Havana
///    Cash): verifies held view (`stands: open`, `yours: true`), wrong-seat / inspection-
///    only refusals, commits Pass through the faction seat, verifies Pass Edition opens
///    and dismisses to the settled ended panel with shaded Fangio context, verifies
///    settled `card` view and repeat or stale refusals, and reopens cleanly.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Directorio Pass settling card 21 from both Fangio Events at 4K"]
fn native_directorio_passes_on_fangio_and_settles_card_21() {
    // Route 1: Human Directorio Passes after unshaded Fangio (Havana shift).
    let mut app = available_forces::unlaunched("fangio-pass-unshaded-", "issue-433");
    reach_fangio_with_profit_cash(&app.save);
    {
        let mut session = Session::open(&app.save, None).unwrap();
        submit_setup(&mut session, &["event:unshaded", "fangio:shift:havana"]);
    }
    app.launch_size("3840x2160");
    let handoff = app.settle();
    let handoff_rev = handoff["observation"]["revision"].as_u64().unwrap();
    assert_eq!(handoff["observation"]["current_card"], 21);
    assert_eq!(handoff["observation"]["preview_card"], 22);
    assert_eq!(handoff["observation"]["owner"], "Directorio");
    assert_eq!(handoff["observation"]["resources"][2], 4);

    // Pin Pass and verify the preview briefing (Resource gain + card 22 Eligibility).
    app.activate("option:directorio:pass", handoff_rev);
    let preview = app.table();
    let pass_text = tag_text(&preview["table"]["briefing"]);
    for expected in [
        "Directorio Resources 4 → 5",
        "Records Pass (R 2.3.3)",
        "Government · Ineligible for card 22 · executed the Event",
        "26July · Eligible for card 22 · took no Operation or Event",
        "Directorio · Eligible for card 22 · Passed",
        "Syndicate · Eligible for card 22 · took no Operation or Event",
    ] {
        assert!(
            pass_text.contains(expected),
            "missing `{expected}` in {pass_text}"
        );
    }
    app.capture("fangio-unshaded-pass-preview");

    // Human confirms Pass: no Edition opens, card 21 settles with Raúl still in preview.
    let settled = app.choose("directorio:pass");
    let settled_obs = settled["observation"].clone();
    let settled_rev = settled_obs["revision"].as_u64().unwrap();
    assert_eq!(settled_rev, handoff_rev + 1);
    assert!(settled["table"]["newspaper"]["open"].is_null());
    assert_eq!(settled_obs["current_card"], 21);
    assert_eq!(settled_obs["preview_card"], 22);
    assert_eq!(settled_obs["resources"][2], 5);
    assert_eq!(settled_obs["eligibility"]["directorio_box"], "Pass");
    assert_eq!(
        settled_obs["eligibility"]["eligible"],
        json!([false, true, true, true])
    );
    super::card_advance::assert_card_advance_is_the_only_choice(&settled_obs);

    // Ended panel displays Directorio's Pass, 4 Eligibility adjustments, Raúl subtitle,
    // and Government's earlier unshaded Fangio shift as context.
    assert_eq!(
        choice_part(&settled, "execution-heading")["text"],
        "Directorio · passed"
    );
    assert!(
        choice_part(&settled, "execution-subtitle")["text"]
            .as_str()
            .unwrap()
            .contains("Raúl remains the preview"),
        "{}",
        choice_part(&settled, "execution-subtitle")
    );
    let done_list = settled["table"]["result_lists"]
        .as_array()
        .unwrap()
        .iter()
        .find(|list| list["kind"] == "done-result")
        .expect("DONE list on ended panel");
    assert_eq!(
        done_list["items"],
        json!([
            "Directorio Resources 4 → 5",
            "Recorded Pass (R 2.3.3)",
            "Government · Ineligible for card 22 · executed the Event",
            "26July · Eligible for card 22 · took no Operation or Event",
            "Directorio · Eligible for card 22 · Passed",
            "Syndicate · Eligible for card 22 · took no Operation or Event",
        ])
    );
    assert!(
        choice_part(&settled, "fangio-record")["text"]
            .as_str()
            .unwrap()
            .contains("Government · Fangio · Havana"),
        "{}",
        choice_part(&settled, "fangio-record")
    );

    // Sequence of Play shows adjusted card 22 Eligibility and both completed actions.
    let track = &settled["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], true);
    assert_eq!(track["ineligible"], json!(["Government"]));
    let actions = track["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2, "{actions:?}");
    assert_eq!(actions[0]["faction"], "Government");
    assert_eq!(actions[0]["label"], "Fangio");
    assert_eq!(actions[0]["sublabel"], "Unshaded Event");
    assert_eq!(actions[1]["faction"], "Directorio");
    assert_eq!(actions[1]["label"], "Pass");
    app.capture("fangio-unshaded-pass-settled");

    // Hovering Directorio's Pass row reports its income and card 22 adjustment.
    app.point("eligibility:action:1");
    let hovered_box = app.table();
    let tag = &hovered_box["table"]["eligibility"]["tag"];
    assert_eq!(tag["category"], "Pass");
    assert!(
        tag["body"]
            .as_str()
            .unwrap()
            .contains("Directorio Passed as 2nd Eligible (+1 Resource, 4 → 5)")
            && tag["body"]
                .as_str()
                .unwrap()
                .contains("Eligibility adjusted for card 22 (R 2.3.7)"),
        "{tag}"
    );

    // Raúl remains readable in preview.
    app.activate("card:preview", settled_rev);
    let preview_card = app.table();
    let shown_card = &preview_card["table"]["card"]["shown"];
    assert_eq!(shown_card["pinned"], true, "{shown_card}");
    assert_eq!(shown_card["card"], "card:preview", "{shown_card}");
    assert_eq!(shown_card["number"], 22, "{shown_card}");
    assert_eq!(shown_card["title"], "22 · Raúl", "{shown_card}");

    // Same-build reopen restores the exact settled position once.
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settle();
    assert_eq!(reopened["observation"], settled_obs);
    assert_eq!(
        choice_part(&reopened, "execution-heading")["text"],
        "Directorio · passed"
    );
    app.quit();

    // Route 2: Agent-held Directorio Passes after shaded Fangio (Edition emitted).
    let mut shaded = available_forces::unlaunched("fangio-pass-shaded-", "issue-433");
    reach_fangio_with_profit_cash(&shaded.save);
    {
        let mut session = Session::open(&shaded.save, None).unwrap();
        submit_setup(
            &mut session,
            &[
                "event:shaded",
                "fangio:shaded:open:las-villas",
                "fangio:shaded:cash:havana:directorio:underground",
                "fangio:shaded:commit",
            ],
        );
    }
    shaded.launch_size("3840x2160");
    let shaded_handoff = shaded.settle();
    let shaded_rev = shaded_handoff["observation"]["revision"].as_u64().unwrap();
    assert_eq!(shaded_handoff["observation"]["owner"], "Directorio");
    assert_eq!(shaded_handoff["observation"]["cash_available"], 2);

    let government = shaded.seat_agent(GOVERNMENT, "government");
    let directorio = shaded.seat_agent(DIRECTORIO, "directorio");

    let (_, dr_before) = shaded.ask(&["observe", &directorio]);
    assert_eq!(dr_before["view"]["decision"]["stands"], "open");
    assert_eq!(dr_before["view"]["decision"]["yours"], true);

    // Wrong-seat and inspection-only submissions are refused without mutating the save.
    let before_bytes = shaded.save_bytes();
    shaded.decide(&government, "directorio:pass", "refused");
    shaded.decide(&directorio, "directorio:march", "refused");
    shaded.decide(&directorio, "cash-transfer", "refused");
    assert_eq!(shaded.save_bytes(), before_bytes);

    // Agent Directorio commits Pass: Edition opens for the human player.
    shaded.decide(&directorio, "directorio:pass", "applied");
    let edition_frame = shaded.settled_table();
    let open_edition = &edition_frame["table"]["newspaper"]["open"];
    assert!(
        !open_edition.is_null(),
        "Directorio Pass Edition must open after agent commits: {}",
        edition_frame["table"]["newspaper"]
    );
    let report = &open_edition["report"];
    assert_eq!(report["card"], 21);
    assert_eq!(report["faction"], "Directorio");
    assert_eq!(report["action"], "pass");
    assert_eq!(report["recorded"], "Pass");
    assert_eq!(report["summary"], "Directorio receives 1 Resource, 4 → 5.");
    shaded.capture("fangio-shaded-pass-edition");

    // Dismissing the Edition reveals the settled card 21 panel with shaded Fangio context.
    let shaded_settled = shaded.key("Escape");
    assert!(shaded_settled["table"]["newspaper"]["open"].is_null());
    let shaded_obs = shaded_settled["observation"].clone();
    assert_eq!(shaded_obs["revision"], shaded_rev + 1);
    assert_eq!(shaded_obs["resources"][2], 5);
    assert_eq!(shaded_obs["cash_available"], 2);
    assert_eq!(shaded_obs["eligibility"]["directorio_box"], "Pass");
    assert_eq!(
        shaded_obs["eligibility"]["eligible"],
        json!([false, true, true, true])
    );
    assert_eq!(
        choice_part(&shaded_settled, "execution-heading")["text"],
        "Directorio · passed"
    );
    assert!(
        choice_part(&shaded_settled, "fangio-record")["text"]
            .as_str()
            .unwrap()
            .contains("Las Villas"),
        "{}",
        choice_part(&shaded_settled, "fangio-record")
    );
    assert!(
        choice_part(&shaded_settled, "fangio-record:2")["text"]
            .as_str()
            .unwrap()
            .contains("Havana"),
        "{}",
        choice_part(&shaded_settled, "fangio-record:2")
    );
    shaded.capture("fangio-shaded-pass-settled");

    // Settled card 21 closes proclamations (no Draft dispatch button), clears decision.faction,
    // and keeps Directorio's held seat at "at-table" rather than "build-ends" (#433 spec review).
    assert!(
        shaded_settled["table"]["main_view"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|part| part["part"] != "proclamation-write"),
        "Draft dispatch must not be drawn on settled card 21"
    );
    let seat_factions = shaded_settled["table"]["faction_seats"]["factions"]
        .as_array()
        .unwrap();
    assert_eq!(seat_factions[2]["state"], "at-table", "{seat_factions:?}");
    let (_, dr_after) = shaded.ask(&["observe", &directorio]);
    let dr_view = &dr_after["view"];
    assert_eq!(dr_view["decision"]["stands"], "card");
    assert!(
        dr_view["decision"]["faction"].is_null(),
        "{}",
        dr_view["decision"]
    );
    assert_eq!(dr_view["decision"]["yours"], false);
    assert_eq!(dr_view["proclamations"]["can_publish"], false);
    assert_eq!(dr_view["state"]["preview_card"]["number"], 22);
    assert_eq!(dr_view["state"]["preview_card"]["title"], "Raúl");
    assert_eq!(
        dr_view["state"]["eligibility"]["eligible"],
        json!([false, true, true, true])
    );
    assert_eq!(dr_view["state"]["eligibility"]["directorio_box"], "Pass");
    assert_eq!(dr_view["choices"], json!([]));
    let settled_bytes = shaded.save_bytes();
    let (code, stale) = shaded.ask(&[
        "choose",
        &directorio,
        &shaded_rev.to_string(),
        &format!("{shaded_rev}:directorio:pass"),
    ]);
    assert_ne!(code, 0, "stale Pass must be refused: {stale}");
    assert_eq!(stale["status"], "refused", "{stale}");
    shaded.decide(&directorio, "directorio:pass", "refused");
    assert_eq!(shaded.save_bytes(), settled_bytes);

    // Same-build reopen restores the settled shaded-Fangio Pass position.
    shaded.quit();
    shaded.launch_size("3840x2160");
    assert_eq!(shaded.settle()["observation"], shaded_obs);
    shaded.quit();
}
