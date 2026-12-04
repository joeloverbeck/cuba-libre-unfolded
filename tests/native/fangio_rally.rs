//! #434 & #436: Play Directorio's ordinary paid Rally and R 2.3.6 Launder inspection on Fangio
//! (card 21) at 3840×2160.
//!
//! Exercises both Fangio Event starting positions at the 4K native table seam (pointer and
//! keyboard Tab/Enter):
//! 1. Accepted unshaded Fangio (Havana shifted to Passive Support; Government holds 1 Cash in
//!    Havana): opens paid Rally, checks map space reasons, opens Havana's popover and commits
//!    single recruitment (4 → 3 Resources, 1 → 2 local, 10 → 9 Available), verifies already-paid
//!    reason, confirms Finish Rally previews R 2.3.6 Launder, reopens mid-Rally cleanly, and
//!    opens other-faction-only pending Launder (`Launder · Government Cash`).
//! 2. Established two-Casino no-Cash shaded Fangio route (`cash_available == 4`): verifies
//!    Havana excluded at Active Support, navigates by keyboard (Tab/Enter) to open Camagüey
//!    Province's popover and recruit 2, reopens mid-Rally, recruits 1 in Matanzas, commits
//!    Finish Rally to settle card 21 directly with card 19's boxless Rally ended panel and
//!    `CARD 21 · RECORDED ACTIONS` history rows, checks closed proclamations, `decision.faction: null`,
//!    `at-table` held seat state, stale/duplicate/wrong-seat refusals, reopen, and exact `.previous`
//!    pre-Finish recovery.
//! 3. Paid no-effect (`place:0`) and deliberate zero-payment Finish after giving away the last
//!    Resource (even when Cash is held on the map).
//! 4. Accepted shaded Fangio Camagüey Province route (`cash_available == 2`: both Directorio's
//!    Havana Cash and Government's Havana Cash): recruits 2 in Camagüey Province, closes Rally
//!    into pending Launder, inspects both own-faction and other-faction briefings via pointer and
//!    keyboard, checks refusals, reopens pending Launder, confirms **Finish without laundering**
//!    via keyboard, verifies both Havana Cash wads preserved, card 22 Eligibility adjusted once,
//!    closed proclamations, held seat state, reopen, and `.previous` pre-decline recovery.
use super::construct::choose_row;
use super::faction_seats::{DIRECTORIO, GOVERNMENT};
use super::map_keys::{press, tab_to};
use super::space_reason::hover;
use super::*;
use cuba_libre_unfolded::save::Session;

const CARD_20_HAVANA_TIE: &[&str] = &[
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
];

fn setup_accepted_unshaded_fangio_handoff(path: &Path) {
    let mut session = Session::create_seeded(path, Session::KIDNAP_ROLLS_1).unwrap();
    submit_setup(&mut session, CARD_20_HAVANA_TIE);
    submit_setup(
        &mut session,
        &[
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:government:troops",
            "profit:commit",
            "end-construct",
            "advance-card",
            "event:unshaded",
            "fangio:shift:havana",
        ],
    );
}

fn setup_two_casino_no_cash_shaded_handoff(path: &Path) {
    let mut session = Session::create_seeded(path, Session::KIDNAP_ROLLS_1).unwrap();
    submit_setup(&mut session, CARD_20_HAVANA_TIE);
    submit_setup(
        &mut session,
        &[
            "syndicate:construct-profit",
            "profit",
            "profit:side:close",
            "profit:close:la-habana:casino:1",
            "profit:commit",
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
            "event:shaded",
            "fangio:shaded:open:la-habana",
            "fangio:shaded:open:las-villas",
            "fangio:shaded:commit",
        ],
    );
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Directorio ordinary paid Rally on card 21 Fangio at 4K"]
fn native_directorio_paid_rally_on_fangio_settles_and_recovers() {
    // 1. Accepted unshaded Fangio: Havana shifted to Passive Support -> selectable for single
    //    recruitment; Government holds 1 Cash in Havana -> Finish visibly gated by R 2.3.6 Launder.
    let mut unshaded = available_forces::unlaunched("fangio-rally-unshaded-", "issue-434");
    setup_accepted_unshaded_fangio_handoff(&unshaded.save);
    unshaded.launch_size("3840x2160");
    let handoff = unshaded.settle();
    assert_eq!(handoff["observation"]["current_card"], 21);
    assert_eq!(handoff["observation"]["owner"], "Directorio");
    assert_eq!(handoff["observation"]["resources"][2], 4);
    assert_eq!(handoff["observation"]["cash_available"], 3);

    // Open paid Rally by pointer.
    choose_row(&mut unshaded, "directorio:rally");
    let open = unshaded.table();
    assert_eq!(
        choice_part(&open, "choice-heading")["text"],
        "Directorio · Rally"
    );
    hover(
        &mut unshaded,
        "havana",
        "selectable",
        Some("Rally costs 1 Resource (R 3.3.1)."),
        "fangio-unshaded-rally-havana-hover",
    );
    hover(
        &mut unshaded,
        "ec-pinar-la-habana",
        "not-involved",
        Some("No Rally in economic centers."),
        "fangio-unshaded-rally-ec-hover",
    );
    hover(
        &mut unshaded,
        "sierra-maestra",
        "not-involved",
        Some("Active Opposition blocks Rally."),
        "fangio-unshaded-rally-ao-hover",
    );

    // Open Havana's paid Rally popover and recruit 1 Underground Guerrilla.
    let open_rev = unshaded.revision();
    unshaded.activate("space:havana", open_rev);
    let pop = unshaded.table();
    assert_eq!(pop["table"]["popover"]["kind"], "paid-rally");
    assert_eq!(pop["table"]["popover"]["space"], "havana");
    unshaded.capture("fangio-unshaded-rally-havana-popover");
    unshaded.activate("popover:commit", open_rev);
    let after_havana = unshaded.table();
    let after_havana_obs = after_havana["observation"].clone();
    assert_eq!(after_havana_obs["resources"][2], 3);
    hover(
        &mut unshaded,
        "havana",
        "not-involved",
        Some("Rally paid here (R 3.1)."),
        "fangio-unshaded-rally-havana-paid-hover",
    );

    // Finish Rally previews R 2.3.6 Launder (Government holds 1 Cash in Havana) and is supported.
    let paid_rev = unshaded.revision();
    unshaded.activate("option:paid-rally:finish", paid_rev);
    let finish_tag = unshaded.table();
    let briefing_text = tag_text(&finish_tag["table"]["briefing"]);
    assert!(
        briefing_text.contains("2.3.6") && briefing_text.contains("Launder"),
        "{briefing_text}"
    );
    unshaded.capture("fangio-unshaded-rally-launder-finish-preview");

    // Reopen mid-Rally on the same build restores exact position.
    unshaded.quit();
    unshaded.launch_size("3840x2160");
    assert_eq!(unshaded.settle()["observation"], after_havana_obs);
    // Committing Finish Rally opens pending Launder with Government's Cash only.
    choose_row(&mut unshaded, "paid-rally:finish");
    let unshaded_launder = unshaded.table();
    assert_eq!(
        choice_part(&unshaded_launder, "choice-heading")["text"],
        "Directorio · Launder"
    );
    assert_eq!(
        unshaded_launder["observation"]["paid_rally"]["launder_pending"],
        true
    );
    assert!(unshaded_launder["table"]["map_targets"].is_null());
    assert_eq!(
        choice_part(&unshaded_launder, "option:paid-rally:launder:other-label")["text"],
        "Launder · Government Cash"
    );
    choose_row(&mut unshaded, "paid-rally:decline-launder");
    let unshaded_done = unshaded.table();
    assert_eq!(
        choice_part(&unshaded_done, "execution-heading")["text"],
        "Directorio · Rally finished"
    );
    assert_eq!(unshaded_done["observation"]["cash_available"], 3);
    unshaded.quit();

    // 2. Established no-Cash two-Casino shaded Fangio route: complete end-to-end paid Rally,
    //    keyboard Tab/Enter Camagüey recruitment, reopen mid-Rally, Finish, verify settled 4K
    //    panel + Sequence of Play history + held seat + reopen + exact `.previous` recovery!
    let mut shaded = available_forces::unlaunched("fangio-rally-nocash-", "issue-434");
    setup_two_casino_no_cash_shaded_handoff(&shaded.save);
    shaded.launch_size("3840x2160");
    let shaded_handoff = shaded.settle();
    assert_eq!(shaded_handoff["observation"]["cash_available"], 4);

    // Open paid Rally via keyboard (Tab to option:directorio:rally, Enter to pin, Tab to its commit, Enter).
    let rally_choice = format!("{}:directorio:rally", shaded.revision());
    tab_to(&mut shaded, "option:directorio:rally");
    press(&mut shaded, "Enter", "option:directorio:rally");
    tab_to(&mut shaded, &rally_choice);
    press(&mut shaded, "Enter", &rally_choice);

    // Havana stays Active Support -> excluded from Rally.
    hover(
        &mut shaded,
        "havana",
        "not-involved",
        Some("Active Support blocks Rally."),
        "fangio-shaded-rally-havana-blocked",
    );

    // Navigate by keyboard to Camagüey Province, open popover, pick quantity 2, capture, and commit!
    tab_to(&mut shaded, "space:camaguey-province");
    press(&mut shaded, "Enter", "space:camaguey-province");
    tab_to(&mut shaded, "popover:quantity:2");
    press(&mut shaded, "Enter", "popover:quantity:2");
    shaded.capture("fangio-shaded-rally-camaguey-popover");
    tab_to(&mut shaded, "popover:commit");
    press(&mut shaded, "Enter", "popover:commit");
    let after_cam = shaded.table();
    let after_cam_obs = after_cam["observation"].clone();
    assert_eq!(after_cam_obs["resources"][2], 3);
    assert_eq!(
        choice_part(&after_cam, "rally-record:camaguey-province")["text"],
        "Camagüey Province · paid 1 Resource · placed 2 Underground Guerrillas"
    );

    // Reopen mid-Rally on the same build restores DONE list and exact observation.
    shaded.quit();
    shaded.launch_size("3840x2160");
    let mid_reopened = shaded.settle();
    assert_eq!(mid_reopened["observation"], after_cam_obs);
    assert_eq!(
        choice_part(&mid_reopened, "rally-record:camaguey-province")["text"],
        "Camagüey Province · paid 1 Resource · placed 2 Underground Guerrillas"
    );

    // Pay Matanzas by pointer (single recruitment: 3 -> 2 Resources).
    let mat_rev = shaded.revision();
    shaded.activate("space:matanzas", mat_rev);
    shaded.activate("popover:commit", mat_rev);
    let pre_finish_obs = shaded.table()["observation"].clone();
    let pre_finish_rev = pre_finish_obs["revision"].as_u64().unwrap();
    let pre_finish_bytes = shaded.save_bytes();
    assert_eq!(pre_finish_obs["resources"][2], 2);

    // Preview and commit Finish Rally.
    shaded.activate("option:paid-rally:finish", pre_finish_rev);
    let finish_preview = shaded.table();
    let preview_items: Vec<&str> = finish_preview["table"]["briefing"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|e| e["items"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        preview_items,
        [
            "Government · Ineligible for card 22 · executed the Event",
            "26July · Eligible for card 22 · took no Operation or Event",
            "Directorio · Ineligible for card 22 · executed Rally",
            "Syndicate · Eligible for card 22 · took no Operation or Event",
        ]
    );
    shaded.choose("paid-rally:finish");
    let settled = shaded.table();
    let settled_obs = settled["observation"].clone();
    let settled_rev = settled_obs["revision"].as_u64().unwrap();
    assert_eq!(settled_rev, pre_finish_rev + 1);
    assert_eq!(settled_obs["current_card"], 21);
    assert_eq!(settled_obs["preview_card"], 22);
    assert!(settled_obs["eligibility"]["directorio_box"].is_null());
    assert_eq!(
        settled_obs["eligibility"]["eligible"],
        json!([false, true, false, true])
    );
    assert_eq!(
        choice_part(&settled, "execution-heading")["text"],
        "Directorio · Rally finished"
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
            "Camagüey Province · paid 1 Resource · placed 2 Underground Guerrillas",
            "Matanzas · paid 1 Resource · placed 1 Underground Guerrilla",
            "Government · Ineligible for card 22 · executed the Event",
            "26July · Eligible for card 22 · took no Operation or Event",
            "Directorio · Ineligible for card 22 · executed Rally",
            "Syndicate · Eligible for card 22 · took no Operation or Event",
        ])
    );
    // Card 19's Sequence of Play read-only history treatment on card 21 Rally.
    let track = &settled["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], true);
    assert!(track["occupied"].is_null());
    assert_eq!(track["ineligible"], json!(["Government", "Directorio"]));
    let elig_parts = settled["table"]["eligibility"]["parts"].as_array().unwrap();
    assert!(
        elig_parts.iter().any(|p| {
            p["part"] == "eligibility-label:recorded" && p["text"] == "CARD 21 · RECORDED ACTIONS"
        }),
        "{elig_parts:?}"
    );
    assert!(
        elig_parts.iter().any(|p| {
            p["part"] == "eligibility-card-21:event" && p["text"] == "GOVERNMENT · FANGIO EVENT"
        }),
        "{elig_parts:?}"
    );
    assert!(
        elig_parts.iter().any(|p| {
            p["part"] == "eligibility-card-21:rally" && p["text"] == "DIRECTORIO · RALLY"
        }),
        "{elig_parts:?}"
    );
    // Settled card 21 closes proclamations (no Draft dispatch control).
    assert!(
        settled["table"]["main_view"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|part| part["part"] != "proclamation-write")
    );
    shaded.capture("fangio-shaded-rally-settled");

    // Held faction seats after settled card 21 Rally: `decision.faction: null`, `at-table`,
    // `can_publish: false`, and stale/duplicate/wrong-seat submissions refused without mutation.
    let directorio = shaded.seat_agent(DIRECTORIO, "directorio");
    let government = shaded.seat_agent(GOVERNMENT, "government");
    let after_seats = shaded.table();
    assert_eq!(
        after_seats["table"]["faction_seats"]["factions"][2]["state"],
        "at-table"
    );
    let (_, dr_view_reply) = shaded.ask(&["observe", &directorio]);
    let dr_view = &dr_view_reply["view"];
    assert_eq!(dr_view["decision"]["stands"], "build-ends");
    assert!(
        dr_view["decision"]["faction"].is_null(),
        "{}",
        dr_view["decision"]
    );
    assert_eq!(dr_view["decision"]["yours"], false);
    assert_eq!(dr_view["proclamations"]["can_publish"], false);
    assert_eq!(dr_view["state"]["preview_card"]["title"], "Raúl");
    let settled_bytes = shaded.save_bytes();
    let (code, stale) = shaded.ask(&[
        "choose",
        &directorio,
        &pre_finish_rev.to_string(),
        &format!("{pre_finish_rev}:paid-rally:finish"),
    ]);
    assert_ne!(code, 0, "stale Finish must be refused: {stale}");
    assert_eq!(stale["status"], "refused");
    shaded.decide(&directorio, "paid-rally:finish", "refused");
    shaded.decide(&government, "advance-card", "refused");
    assert_eq!(shaded.save_bytes(), settled_bytes);

    // Same-build reopen restores the exact settled position AND `.previous` recovers the exact
    // pre-Finish save!
    shaded.quit();
    shaded.launch_size("3840x2160");
    let settled_reopened = shaded.settle();
    assert_eq!(settled_reopened["observation"], settled_obs);
    assert_eq!(
        choice_part(&settled_reopened, "execution-heading")["text"],
        "Directorio · Rally finished"
    );
    shaded.quit();

    let recovered_path = shaded.save.with_file_name("recovered-pre-finish.json");
    let recovered = Session::open(&recovered_path, Some(&shaded.save))
        .expect("recover .previous pre-Finish save");
    assert_eq!(std::fs::read(&recovered_path).unwrap(), pre_finish_bytes);
    assert_eq!(
        serde_json::to_value(recovered.observe()).unwrap(),
        pre_finish_obs
    );

    // 3. Paid no-effect (`place:0`) and zero-payment Finish after giving away last Resource.
    let mut no_effect = available_forces::unlaunched("fangio-rally-noeffect-", "issue-434");
    setup_two_casino_no_cash_shaded_handoff(&no_effect.save);
    no_effect.launch_size("3840x2160");
    no_effect.settle();
    choose_row(&mut no_effect, "directorio:rally");
    let rev = no_effect.revision();
    no_effect.activate("space:camaguey-province", rev);
    no_effect.activate("popover:quantity:0", rev);
    no_effect.activate("popover:commit", rev);
    assert_eq!(no_effect.table()["observation"]["resources"][2], 3);
    choose_row(&mut no_effect, "paid-rally:finish");
    let ne_settled = no_effect.table();
    assert_eq!(
        choice_part(&ne_settled, "ended-note:rally-none:camaguey-province")["text"],
        "Camagüey Province: Rally placed no Guerrillas."
    );
    no_effect.quit();

    // Zero-payment Finish after giving away all 4 Resources (with Cash on the map!):
    // spaces become unpayable and Finish still settles card 21 with 0 Pass income and no Launder gate.
    let mut zero = available_forces::unlaunched("fangio-rally-zero-", "issue-434");
    setup_accepted_unshaded_fangio_handoff(&zero.save);
    {
        let mut session = Session::open(&zero.save, None).unwrap();
        submit_setup(&mut session, &["directorio:rally", "transfer", "give:0:4"]);
    }
    zero.launch_size("3840x2160");
    let broke = zero.settle();
    assert_eq!(broke["observation"]["resources"][2], 0);
    hover(
        &mut zero,
        "havana",
        "unpayable",
        Some("Needs 1 Directorio Resource."),
        "fangio-rally-zero-unpayable-hover",
    );
    choose_row(&mut zero, "paid-rally:finish");
    let zero_settled = zero.table();
    assert_eq!(zero_settled["observation"]["resources"][2], 0);
    assert_eq!(
        choice_part(&zero_settled, "ended-note:none-paid")["text"],
        "No spaces paid."
    );
    zero.quit();
}

fn setup_accepted_shaded_fangio_handoff(path: &Path) {
    let mut session = Session::create_seeded(path, Session::KIDNAP_ROLLS_1).unwrap();
    submit_setup(&mut session, CARD_20_HAVANA_TIE);
    submit_setup(
        &mut session,
        &[
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:government:troops",
            "profit:commit",
            "end-construct",
            "advance-card",
            "event:shaded",
            "fangio:shaded:open:las-villas",
            "fangio:shaded:cash:havana:directorio:underground",
            "fangio:shaded:commit",
        ],
    );
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Directorio paid Camagüey Rally Launder inspection and Finish without laundering at 4K"]
fn native_directorio_rally_launder_inspects_reopens_and_finishes_without_laundering() {
    // Accepted shaded Fangio position: Las Villas Casino open, Directorio Havana Guerrilla holds
    // 1 Cash, Government Havana Troops holds 1 Cash (cash_available == 2).
    let mut app = available_forces::unlaunched("fangio-rally-launder-", "issue-436");
    setup_accepted_shaded_fangio_handoff(&app.save);
    app.launch_size("3840x2160");
    let handoff = app.settle();
    assert_eq!(handoff["observation"]["current_card"], 21);
    assert_eq!(handoff["observation"]["owner"], "Directorio");
    assert_eq!(handoff["observation"]["resources"][2], 4);
    assert_eq!(handoff["observation"]["cash_available"], 2);
    assert_eq!(handoff["table"]["wads"].as_array().unwrap().len(), 2);

    // Open paid Rally by pointer; Havana stays excluded (Active Support).
    choose_row(&mut app, "directorio:rally");
    hover(
        &mut app,
        "havana",
        "not-involved",
        Some("Active Support blocks Rally."),
        "fangio-shaded-launder-havana-blocked",
    );

    // Pay Camagüey Province: recruit 2 Underground Guerrillas (4 -> 3 Resources, 4 -> 6 local,
    // 10 -> 8 Available, Directorio retains Control).
    let open_rev = app.revision();
    app.activate("space:camaguey-province", open_rev);
    app.activate("popover:quantity:2", open_rev);
    app.activate("popover:commit", open_rev);
    let after_cam = app.table();
    assert_eq!(after_cam["observation"]["resources"][2], 3);
    assert_eq!(
        choice_part(&after_cam, "rally-record:camaguey-province")["text"],
        "Camagüey Province · paid 1 Resource · placed 2 Underground Guerrillas"
    );

    // Pin and confirm Finish Rally -> closes payment step and enters pending Launder.
    choose_row(&mut app, "paid-rally:finish");
    let pending = app.table();
    let pending_obs = pending["observation"].clone();
    let pending_rev = pending_obs["revision"].as_u64().unwrap();
    assert_eq!(pending_obs["paid_rally"]["launder_pending"], true);
    assert!(pending_obs["executing"].is_null());
    assert!(pending_obs["eligibility"]["next_card"].is_null());
    assert!(pending["table"]["map_targets"].is_null());
    assert_eq!(
        choice_part(&pending, "choice-heading")["text"],
        "Directorio · Launder"
    );
    assert_eq!(
        choice_part(&pending, "rally-launder-line")["text"],
        "Rally payments closed · inspect Launder (R 2.3.6) or finish without it."
    );
    assert_eq!(
        choice_part(&pending, "rally-record:camaguey-province")["text"],
        "Camagüey Province · paid 1 Resource · placed 2 Underground Guerrillas"
    );
    assert_eq!(
        choice_part(&pending, "option:paid-rally:decline-launder-label")["text"],
        "Finish without laundering"
    );
    assert_eq!(
        choice_part(&pending, "pill:paid-rally:launder:own-label")["text"],
        "INSPECT"
    );
    assert_eq!(
        choice_part(&pending, "pill:paid-rally:launder:other-label")["text"],
        "INSPECT"
    );

    // Inspect own-faction Cash Launder option by pointer; disabled commit refuses without mutation.
    app.activate("option:paid-rally:launder:own", pending_rev);
    let own_tag = app.table();
    let own_text = tag_text(&own_tag["table"]["briefing"]);
    assert!(
        own_text.contains("2.3.6")
            && own_text.contains("Limited Operation")
            && own_text.contains("Construct")
            && own_text.contains("Havana"),
        "{own_text}"
    );
    app.capture("fangio-shaded-launder-own-briefing");
    let before_refusal = app.save_bytes();
    app.activate("choice-commit", pending_rev);
    let refused = app.table();
    assert_eq!(refused["table"]["slip"]["shown"], true);
    assert_eq!(refused["table"]["slip"]["kind"], "refusal");
    assert_eq!(refused["observation"], pending_obs);
    assert_eq!(app.save_bytes(), before_refusal);

    // Inspect other-faction Cash Launder option by keyboard (Tab/Enter) and capture 4K PNG.
    tab_to(&mut app, "option:paid-rally:launder:other");
    press(&mut app, "Enter", "option:paid-rally:launder:other");
    let other_tag = app.table();
    let other_text = tag_text(&other_tag["table"]["briefing"]);
    assert!(
        other_text.contains("Government")
            && other_text.contains("Limited Operation")
            && other_text.contains("Construct")
            && other_text.contains("3.3.5"),
        "{other_text}"
    );
    app.capture("fangio-shaded-launder-other-briefing");

    // Reopen pending Launder on the same build restores exact observation and panel heading.
    let pre_decline_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    let reopened_pending = app.settle();
    assert_eq!(reopened_pending["observation"], pending_obs);
    assert_eq!(
        choice_part(&reopened_pending, "choice-heading")["text"],
        "Directorio · Launder"
    );

    // Pin and confirm Finish without laundering via keyboard (Tab/Enter).
    tab_to(&mut app, "option:paid-rally:decline-launder");
    press(&mut app, "Enter", "option:paid-rally:decline-launder");
    let decline_tag = app.table();
    let decline_items: Vec<&str> = decline_tag["table"]["briefing"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|e| e["items"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        decline_items,
        [
            "Government · Ineligible for card 22 · executed the Event",
            "26July · Eligible for card 22 · took no Operation or Event",
            "Directorio · Ineligible for card 22 · executed Rally",
            "Syndicate · Eligible for card 22 · took no Operation or Event",
        ]
    );
    app.capture("fangio-shaded-launder-decline-briefing");
    let decline_choice = format!("{pending_rev}:paid-rally:decline-launder");
    tab_to(&mut app, &decline_choice);
    press(&mut app, "Enter", &decline_choice);

    // Settled card 21: both Havana Cash wads preserved, Eligibility adjusted once, Raúl previewed,
    // proclamations closed, and `CARD 21 · RECORDED ACTIONS` history rows shown.
    let settled = app.table();
    let settled_obs = settled["observation"].clone();
    assert_eq!(settled_obs["revision"], pending_rev + 1);
    assert_eq!(settled_obs["current_card"], 21);
    assert_eq!(settled_obs["preview_card"], 22);
    assert_eq!(settled_obs["resources"][2], 3);
    assert_eq!(settled_obs["cash_available"], 2);
    assert_eq!(settled_obs["paid_rally"]["launder_pending"], false);
    assert!(settled_obs["eligibility"]["directorio_box"].is_null());
    assert_eq!(
        settled_obs["eligibility"]["eligible"],
        json!([false, true, false, true])
    );
    let wads = settled["table"]["wads"].as_array().unwrap();
    assert_eq!(wads.len(), 2);
    assert!(wads.iter().all(|w| w["motion"] == "resting"));
    assert_eq!(
        choice_part(&settled, "execution-heading")["text"],
        "Directorio · Rally finished"
    );
    assert!(
        settled["table"]["main_view"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|part| part["part"] != "proclamation-write")
    );
    app.capture("fangio-shaded-launder-settled");

    // Held faction seats: settled card 21 clears decision.faction, keeps Directorio at-table,
    // closes proclamations, and refuses stale/repeated decline without mutating save.
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let government = app.seat_agent(GOVERNMENT, "government");
    let (_, dr_reply) = app.ask(&["observe", &directorio]);
    assert_eq!(dr_reply["view"]["decision"]["stands"], "build-ends");
    assert!(dr_reply["view"]["decision"]["faction"].is_null());
    assert_eq!(dr_reply["view"]["proclamations"]["can_publish"], false);
    let settled_bytes = app.save_bytes();
    let (code, stale) = app.ask(&[
        "choose",
        &directorio,
        &pending_rev.to_string(),
        &decline_choice,
    ]);
    assert_ne!(code, 0, "stale decline must be refused: {stale}");
    assert_eq!(stale["status"], "refused");
    app.decide(&directorio, "paid-rally:decline-launder", "refused");
    app.decide(&government, "paid-rally:launder:other", "refused");
    assert_eq!(app.save_bytes(), settled_bytes);

    // Same-build reopen after settlement and exact `.previous` recovery to pending Launder.
    app.quit();
    app.launch_size("3840x2160");
    let reopened_settled = app.settle();
    assert_eq!(reopened_settled["observation"], settled_obs);
    app.quit();

    let recovered_path = app.save.with_file_name("recovered-pending-launder.json");
    let recovered = Session::open(&recovered_path, Some(&app.save))
        .expect("recover .previous pending-Launder save");
    assert_eq!(std::fs::read(&recovered_path).unwrap(), pre_decline_bytes);
    assert_eq!(
        serde_json::to_value(recovered.observe()).unwrap(),
        pending_obs
    );
}
