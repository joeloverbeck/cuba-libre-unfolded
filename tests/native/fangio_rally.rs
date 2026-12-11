//! #434–#437: Play Directorio's ordinary paid Rally, Cash custody, R 2.3.6 Launder inspection,
//! and end-to-end 4K verification on Fangio (card 21) at 3840×2160.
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
//! 3. Paid no-effect (`place:0`), and after giving away the last Resource an unpaid Finish
//!    refused with nothing changed, then Back (#563), even when Cash is held on the map.
//! 4. Accepted shaded Fangio Camagüey Province route (`cash_available == 2`: both Directorio's
//!    Havana Cash and Government's Havana Cash): recruits 2 in Camagüey Province, closes Rally
//!    into pending Launder, inspects both own-faction and other-faction briefings via pointer and
//!    keyboard, checks refusals, reopens pending Launder, confirms **Finish without laundering**
//!    via keyboard, verifies both Havana Cash wads preserved, card 22 Eligibility adjusted once,
//!    closed proclamations, held seat state, reopen, and `.previous` pre-decline recovery.
use super::construct::choose_row;
use super::faction_seats::{DIRECTORIO, GOVERNMENT, SYNDICATE, seat};
use super::map_keys::{press, tab_to};
use super::space_reason::hover;
use super::*;
use cuba_libre_unfolded::save::Session;

fn dr_guerrillas_in(obs: &Value, space_id: &str) -> u64 {
    obs["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == space_id)
        .unwrap()["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["faction"] == "Directorio" && p["kind"] == "Guerrilla")
        .map(|p| p["count"].as_u64().unwrap())
        .sum()
}

fn dr_available_guerrillas(obs: &Value) -> u64 {
    obs["available"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["faction"] == "Directorio" && p["kind"] == "Guerrilla")
        .map(|p| p["count"].as_u64().unwrap())
        .sum()
}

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
    setup_unshaded_fangio_handoff(path, Session::KIDNAP_ROLLS_1);
}

pub(super) fn setup_unshaded_fangio_handoff(path: &Path, seed: u64) {
    let mut session = Session::create_seeded(path, seed).unwrap();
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

pub(super) fn setup_two_casino_no_cash_shaded_handoff(path: &Path) {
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
    assert_eq!(dr_guerrillas_in(&after_havana_obs, "havana"), 2);
    assert_eq!(dr_available_guerrillas(&after_havana_obs), 9);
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
    assert_eq!(
        unshaded_done["observation"]["eligibility"]["eligible"],
        json!([false, true, false, true])
    );
    assert_eq!(
        unshaded_done["observation"]["cards"]["preview"]["title"],
        "Raúl"
    );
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
    // Refined C Sequence of Play chronological action record on card 21 Rally.
    let track = &settled["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], true);
    assert_eq!(track["ineligible"], json!(["Government", "Directorio"]));
    let actions = track["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2, "{actions:?}");
    assert_eq!(actions[0]["faction"], "Government");
    assert_eq!(actions[0]["label"], "Fangio");
    assert_eq!(actions[0]["sublabel"], "Shaded Event");
    assert_eq!(actions[1]["faction"], "Directorio");
    assert_eq!(actions[1]["label"], "Rally");
    let elig_parts = settled["table"]["eligibility"]["parts"].as_array().unwrap();
    assert!(
        elig_parts.iter().any(|p| {
            p["part"] == "eligibility-label:recorded" && p["text"] == "CARD 21 · ACTION RECORD"
        }),
        "{elig_parts:?}"
    );
    assert!(
        elig_parts
            .iter()
            .any(|p| { p["part"] == "eligibility-action:0:label" && p["text"] == "Fangio" }),
        "{elig_parts:?}"
    );
    assert!(
        elig_parts
            .iter()
            .any(|p| { p["part"] == "eligibility-action:1:label" && p["text"] == "Rally" }),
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
    assert_eq!(dr_view["decision"]["stands"], "card");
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

    // 3. Paid no-effect (`place:0`), and an unpaid Finish refused after giving away the
    //    last Resource, then Back (#563).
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

    // After giving away all 4 Resources (with Cash on the map) spaces wait for a transfer,
    // and Finish before a paid space is refused with nothing changed (R 2.3.4, 3.1, 4.1;
    // developer clarification, #563). The transfer committed nothing, so Directorio may
    // go back to its action choice.
    let mut zero = available_forces::unlaunched("fangio-rally-unpaid-", "issue-434");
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
        "blocked",
        Some("Needs 1 Directorio Resource."),
        "fangio-rally-unpaid-unpayable-hover",
    );
    let saved = std::fs::read(&zero.save).unwrap();
    let revision = zero.revision();
    zero.activate("option:paid-rally:finish", revision);
    let pinned = zero.table();
    let finish = pinned["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == format!("{revision}:paid-rally:finish"))
        .unwrap()
        .clone();
    assert_eq!(finish["supported"], false, "{finish}");
    assert!(
        finish["explanation"]
            .as_str()
            .unwrap()
            .contains("Pay for a space on the map before finishing Rally"),
        "{finish}"
    );
    zero.capture("fangio-rally-unpaid-finish-refused");
    assert_eq!(std::fs::read(&zero.save).unwrap(), saved);
    let back = choose_row(&mut zero, "back-to-choice");
    assert_eq!(back["observation"]["resources"][2], 0);
    assert_eq!(back["observation"]["owner"], "Directorio");
    zero.capture("fangio-rally-unpaid-back");
    zero.quit();
}

fn setup_accepted_shaded_fangio_handoff(path: &Path) {
    setup_shaded_fangio_cash_handoff(path, Session::KIDNAP_ROLLS_1);
}

pub(super) fn setup_shaded_fangio_cash_handoff(path: &Path, seed: u64) {
    let mut session = Session::create_seeded(path, seed).unwrap();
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

fn setup_played_havana_cash_exchange_rally(path: &Path) {
    let mut session = Session::create_seeded(path, Session::KIDNAP_ROLLS_1).unwrap();
    // Replace the split removal with `syndicate-underground-2` so both Underground
    // Directorio Guerrillas stay in Havana; Profit places Cash on one, and unshaded
    // Fangio opens Havana to Rally.
    let tie_before_mix = &CARD_20_HAVANA_TIE[..CARD_20_HAVANA_TIE.len() - 1];
    submit_setup(&mut session, tie_before_mix);
    submit_setup(
        &mut session,
        &[
            "the-twelve:remove:havana:syndicate-underground-2",
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:directorio:underground",
            "profit:commit",
            "end-construct",
            "advance-card",
            "event:unshaded",
            "fangio:shift:havana",
            "directorio:rally",
        ],
    );
}

/// #435: Carry and return Cash during Directorio's Rally at 3840×2160 (pointer + keyboard):
/// 1. Accepted shaded *Fangio* position: voluntary removal of Directorio's Havana Cash
///    holder through `CardKind::HolderReturn`, transferring to Syndicate's Guerrilla
///    by pointer (with reopen) and returning to Cash Available by keyboard (Tab/Enter),
///    plus `EVID-9` `option:cash-transfer` visibility check.
/// 2. Played Havana Base exchange with a Directorio Cash holder: `CardKind::PaidRally`
///    → `CardKind::HolderReturn` Cash destination step (with reopen) → keyboard destination
///    choice returning to `CardKind::PaidRally` payment preview → Cancel check → atomic
///    commit (`Pay 1 · Exchange for 1 Base`) moving Cash to Government Police, DONE items
///    (`rally-record:havana`, `rally-cash:havana:1`), and same-build reopen.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Directorio Rally Cash removal and Base exchange at 4K"]
fn native_directorio_rally_cash_removal_and_base_exchange_at_4k() {
    use super::syndicate_card_20::{popover_rows, wads};

    // 1. Accepted shaded Fangio: voluntary removal of Directorio's Havana Cash holder.
    let mut rem = available_forces::unlaunched("fangio-rally-cash-removal-", "issue-435");
    setup_accepted_shaded_fangio_handoff(&rem.save);
    rem.launch_size("3840x2160");
    let handoff = rem.settle();
    assert_eq!(handoff["observation"]["cash_available"], 2);

    choose_row(&mut rem, "directorio:rally");
    choice_part(&rem.table(), "option:cash-transfer");
    choose_row(&mut rem, "remove");
    choice_part(&rem.table(), "option:cash-transfer");

    let rem_rev = rem.revision();
    rem.activate(
        "piece:havana Directorio Guerrilla Underground holder 1",
        rem_rev,
    );
    let open = rem.settled_table();
    assert_eq!(open["table"]["popover"]["kind"], "holder-return");
    assert_eq!(
        popover_rows(&open)
            .into_iter()
            .map(|(head, kind, _)| (head, kind))
            .collect::<Vec<_>>(),
        [
            (
                "Return the Guerrilla holding Cash to Available",
                "choose who receives its Cash"
            ),
            ("Government Troops", "Government owns it"),
            ("Government Troops · holding Cash", "Government owns it"),
            ("Government Police", "Government owns it"),
            ("Syndicate Guerrilla · Underground", "Syndicate owns it"),
            ("Remove the Cash to Available", "nobody owns it"),
        ]
        .map(|(h, k)| (h.to_owned(), k.to_owned()))
    );
    rem.capture("fangio-rally-havana-holder-popover");

    let to_syn = "remove:havana:underground:1:holder:1:cash:syndicate:underground";
    rem.activate(&format!("popover:row:{to_syn}"), rem_rev);
    let chosen = rem.settled_table();
    assert_eq!(chosen["table"]["popover"]["kind"], "holder-return");
    rem.capture("fangio-rally-havana-holder-syndicate-chosen");

    let before_removal_bytes = rem.save_bytes();
    rem.activate("popover:commit", rem_rev);
    let moved = rem.settled_table();
    assert_eq!(moved["observation"]["cash_available"], 2);
    assert_eq!(
        wads(&moved)
            .into_iter()
            .map(|(space, owner, kind, cash, _, motion)| (space, owner, kind, cash, motion))
            .collect::<Vec<_>>(),
        [
            (
                "havana".into(),
                "Government".into(),
                "Troops".into(),
                1,
                "resting".into()
            ),
            (
                "havana".into(),
                "Syndicate".into(),
                "Guerrilla".into(),
                1,
                "resting".into()
            ),
        ]
    );
    rem.capture("fangio-rally-havana-holder-to-syndicate");
    let moved_obs = moved["observation"].clone();
    rem.quit();

    // Same-build reopen after transfer preserves exact observation & resting wads.
    rem.launch_size("3840x2160");
    let reopened = rem.settle();
    assert_eq!(reopened["observation"], moved_obs);
    assert_eq!(wads(&reopened), wads(&moved));
    rem.quit();

    // From pre-removal save: drive keyboard Tab/Enter to return Cash to Available (2 -> 3).
    std::fs::write(&rem.save, &before_removal_bytes).unwrap();
    rem.launch_size("3840x2160");
    rem.settle();
    rem.press_by_keyboard("own-piece:havana:underground");
    let to_avail = "remove:havana:underground:1:holder:1:cash:available";
    rem.press_by_keyboard(&format!("popover:row:{to_avail}"));
    rem.press_by_keyboard("popover:commit");
    let after_avail = rem.settled_table();
    assert_eq!(after_avail["observation"]["cash_available"], 3);
    assert_eq!(
        wads(&after_avail)
            .into_iter()
            .map(|(space, owner, kind, cash, _, motion)| (space, owner, kind, cash, motion))
            .collect::<Vec<_>>(),
        [(
            "havana".into(),
            "Government".into(),
            "Troops".into(),
            1,
            "resting".into()
        )]
    );
    rem.quit();

    // 2. Played Havana Base exchange with Directorio Cash holder:
    //    PaidRally -> HolderReturn -> reopen -> keyboard pick Police -> PaidRally payment preview
    //    -> Cancel check -> atomic commit -> DONE items & reopen!
    let mut exch = available_forces::unlaunched("fangio-rally-cash-exchange-", "issue-435");
    setup_played_havana_cash_exchange_rally(&exch.save);
    exch.launch_size("3840x2160");
    let exch_open = exch.settle();
    assert_eq!(exch_open["observation"]["cash_available"], 3);
    choice_part(&exch_open, "option:cash-transfer");

    // Open Havana's PaidRally popover, pick Exchange row, capture, and click Choose Cash destination!
    let rev0 = exch.revision();
    exch.activate("space:havana", rev0);
    exch.activate("popover:row:exchange", rev0);
    let exch_row = exch.settled_table();
    assert_eq!(exch_row["table"]["popover"]["kind"], "paid-rally");
    assert_eq!(
        exch_row["table"]["popover"]["card"]["rows"][0]["button"],
        "Choose Cash destination"
    );
    exch.capture("fangio-rally-exchange-open");

    exch.activate("popover:commit", rev0);
    let dest_step = exch.settled_table();
    assert_eq!(dest_step["table"]["popover"]["kind"], "holder-return");
    assert_eq!(
        dest_step["table"]["popover"]["card"]["title"],
        "Havana · Cash destination"
    );
    choice_part(&dest_step, "option:cash-transfer");
    exch.capture("fangio-rally-exchange-holder-return");

    // Same-build reopen while awaiting Cash destination preserves exact pending exchange.
    let awaiting_obs = dest_step["observation"].clone();
    exch.quit();
    exch.launch_size("3840x2160");
    let awaiting_reopened = exch.settle();
    assert_eq!(awaiting_reopened["observation"], awaiting_obs);

    // Keyboard Tab/Enter: open space:havana, select Government Police, confirm destination ->
    // transitions seamlessly back to PaidRally payment preview!
    tab_to(&mut exch, "space:havana");
    press(&mut exch, "Enter", "space:havana");
    tab_to(
        &mut exch,
        "popover:row:paid-rally:exchange:cash:1:government:police",
    );
    press(
        &mut exch,
        "Enter",
        "popover:row:paid-rally:exchange:cash:1:government:police",
    );
    tab_to(&mut exch, "popover:commit");
    press(&mut exch, "Enter", "popover:commit");
    let preview = exch.settled_table();
    assert_eq!(preview["table"]["popover"]["kind"], "paid-rally");
    assert_eq!(
        preview["table"]["popover"]["card"]["rows"][0]["button"],
        "Pay 1  ·  Exchange for 1 Base"
    );
    exch.capture("fangio-rally-exchange-payment-preview");

    // Save ready-to-commit bytes, verify Cancel discards pending exchange cleanly without mutation!
    let ready_bytes = exch.save_bytes();
    let ready_rev = exch.revision();
    exch.activate("popover:cancel", ready_rev);
    let cancelled = exch.settled_table();
    assert!(cancelled["observation"]["paid_rally"]["pending_exchange"].is_null());
    assert_eq!(cancelled["observation"]["resources"][2], 4);
    assert_eq!(cancelled["observation"]["cash_available"], 3);
    exch.quit();

    // Restore ready-to-commit save, reopen Havana popover, and commit atomically!
    std::fs::write(&exch.save, &ready_bytes).unwrap();
    exch.launch_size("3840x2160");
    exch.settle();
    let commit_rev = exch.revision();
    exch.activate("space:havana", commit_rev);
    exch.activate("popover:commit", commit_rev);
    let committed = exch.settled_table();
    assert_eq!(committed["observation"]["resources"][2], 3);
    assert_eq!(committed["observation"]["cash_available"], 3);
    let done_list = committed["table"]["result_lists"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["part"] == "results-label:done")
        .unwrap();
    assert_eq!(
        done_list["items"],
        json!([
            "Havana · paid 1 Resource · replaced 2 Underground and 0 Active with a Base",
            "Havana: 1 Cash goes under Government's Police, Government owns it",
        ])
    );
    choice_part(&committed, "rally-record:havana");
    choice_part(&committed, "rally-cash:havana:1");
    assert_eq!(
        wads(&committed)
            .into_iter()
            .map(|(space, owner, kind, cash, _, motion)| (space, owner, kind, cash, motion))
            .collect::<Vec<_>>(),
        [(
            "havana".into(),
            "Government".into(),
            "Police".into(),
            1,
            "resting".into()
        )]
    );
    exch.capture("fangio-rally-exchange-committed");

    // Same-build reopen after commit reproduces exact observation, DONE list, and resting wad.
    let committed_obs = committed["observation"].clone();
    exch.quit();
    exch.launch_size("3840x2160");
    let final_reopened = exch.settle();
    assert_eq!(final_reopened["observation"], committed_obs);
    assert_eq!(wads(&final_reopened), wads(&committed));
    exch.quit();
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
    // The briefing is headed by the option's rule (#508); its words follow without it.
    assert_eq!(own_tag["table"]["briefing"]["rule"], "R 2.3.6, 4.5.2");
    let own_text = tag_text(&own_tag["table"]["briefing"]);
    assert!(
        own_text.contains("Limited Operation")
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
    assert_eq!(dr_reply["view"]["decision"]["stands"], "card");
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

fn setup_own_only_shaded_fangio_handoff(path: &Path) {
    let mut session = Session::create_seeded(path, Session::KIDNAP_ROLLS_1).unwrap();
    submit_setup(&mut session, CARD_20_HAVANA_TIE);
    submit_setup(
        &mut session,
        &[
            "syndicate:construct",
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
            "event:shaded",
            "fangio:shaded:open:las-villas",
            "fangio:shaded:cash:havana:directorio:underground",
            "fangio:shaded:commit",
        ],
    );
}

/// #437: Cross-feature #435 -> #436 verification at 3840×2160 (pointer + Tab/Enter):
/// 1. Live played shaded *Fangio* sequence where Directorio voluntarily removes its Havana
///    Cash-holding Guerrilla (crowded 5-destination / 6-row `HolderReturn` popover) and transfers Cash to
///    Syndicate's Havana Guerrilla, recruits 2 in Camagüey Province, and finishes Rally ->
///    pending Launder reflects the new custody (no `launder:own`, `"Launder · other factions' Cash"`
///    naming Government and Syndicate). Exercises mixed human/agent seats (`Directorio` deciding,
///    `Syndicate` at-table, `Government`/`26July` human), foreign/stale/inspection refusals,
///    agent disconnect & reconnect, same-build reopen while pending, keyboard `seat-strip:take-back`
///    cancelling a held agent choice without double-firing, keyboard Finish without laundering,
///    *Raúl* preview card inspection over the settled table, and reopen while ended.
/// 2. Live played own-only shaded *Fangio* sequence where returning sole Havana Cash to
///    Available (`3 -> 4`) before Finish Rally settles card 21 directly with no Launder step.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; #435->#436 Cash custody into Launder, mixed seats, takeover, reconnect and Raúl preview at 4K"]
fn native_fangio_rally_cash_custody_launder_mixed_seats_and_recovery_at_4k() {
    use super::syndicate_card_20::{popover_rows, wads};

    // Part 1: Accepted shaded Fangio -> transfer Directorio's Cash to Syndicate -> Camagüey
    // place:2 -> Finish Rally -> other-factions-only Launder -> mixed seats, reconnect, reopen,
    // takeover without double-firing, settle, Raúl preview, and ended reopen.
    let mut app = available_forces::unlaunched("fangio-437-custody-launder-", "issue-437");
    setup_accepted_shaded_fangio_handoff(&app.save);
    app.launch_size("3840x2160");
    let handoff = app.settle();
    assert_eq!(handoff["observation"]["current_card"], 21);
    assert_eq!(handoff["observation"]["preview_card"], 22);
    assert_eq!(handoff["observation"]["resources"][2], 4);
    assert_eq!(handoff["observation"]["cash_available"], 2);
    assert_eq!(dr_available_guerrillas(&handoff["observation"]), 10);
    assert_eq!(dr_guerrillas_in(&handoff["observation"], "havana"), 1);
    assert_eq!(
        dr_guerrillas_in(&handoff["observation"], "camaguey-province"),
        4
    );

    // Open Rally; Havana stays excluded at Active Support.
    choose_row(&mut app, "directorio:rally");
    hover(
        &mut app,
        "havana",
        "not-involved",
        Some("Active Support blocks Rally."),
        "fangio-437-havana-blocked",
    );

    // Voluntary removal of Directorio's Havana Cash holder -> transfer to Syndicate Guerrilla.
    choose_row(&mut app, "remove");
    let rem_rev = app.revision();
    app.activate(
        "piece:havana Directorio Guerrilla Underground holder 1",
        rem_rev,
    );
    let holder_pop = app.settled_table();
    assert_eq!(holder_pop["table"]["popover"]["kind"], "holder-return");
    assert_eq!(popover_rows(&holder_pop).len(), 6);
    app.activate(
        "popover:row:remove:havana:underground:1:holder:1:cash:syndicate:underground",
        rem_rev,
    );
    app.activate("popover:commit", rem_rev);
    let _ = app.settled_table();
    choose_row(&mut app, "done-removal");

    // Recruit 2 in Camagüey Province via pointer (3 Resources, 6 local, 9 Available).
    let rally_rev = app.revision();
    app.activate("space:camaguey-province", rally_rev);
    app.activate("popover:quantity:2", rally_rev);
    app.activate("popover:commit", rally_rev);
    let after_cam = app.table();
    assert_eq!(after_cam["observation"]["resources"][2], 3);
    assert_eq!(
        dr_guerrillas_in(&after_cam["observation"], "camaguey-province"),
        6
    );
    assert_eq!(dr_available_guerrillas(&after_cam["observation"]), 9);

    // Finish Rally opens pending Launder reflecting ONLY other-faction Cash (Government + Syndicate).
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
    assert!(
        pending_obs["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| !c["id"]
                .as_str()
                .unwrap()
                .ends_with(":paid-rally:launder:own")),
        "Directorio no longer holds Cash: launder:own must be absent"
    );
    assert_eq!(
        choice_part(&pending, "option:paid-rally:launder:other-label")["text"],
        "Launder · other factions' Cash"
    );

    // Inspect multi-faction other-Cash briefing by pointer and capture 4K PNG.
    app.activate("option:paid-rally:launder:other", pending_rev);
    let other_tag = app.table();
    let other_text = tag_text(&other_tag["table"]["briefing"]);
    assert!(
        other_text.contains("Government holds 1 Cash in Havana")
            && other_text.contains("Syndicate holds 1 Cash in Havana")
            && other_text.contains("Limited Operation")
            && other_text.contains("Construct")
            && other_text.contains("3.3.5"),
        "{other_text}"
    );
    app.capture("fangio-437-other-factions-launder-briefing");

    // Inspect Finish without laundering briefing via keyboard (Tab/Enter) and capture 4K PNG.
    tab_to(&mut app, "option:paid-rally:decline-launder");
    press(&mut app, "Enter", "option:paid-rally:decline-launder");
    app.capture("fangio-437-decline-launder-briefing");
    app.key("Escape");

    // Mixed-seat ownership while pending Launder is open: Directorio & Syndicate agent-held,
    // Government & 26July human. Verify visible seat states, seat strip, and disabled human commits.
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let mixed = app.settle_for_agents();
    assert_eq!(seat(&mixed, "Directorio")["state"], "thinking");
    assert_eq!(seat(&mixed, "Syndicate")["state"], "at-table");
    assert_eq!(seat(&mixed, "Government")["state"], "human");
    assert_eq!(seat(&mixed, "M26")["state"], "human");
    assert!(
        mixed["table"]["seat_cards"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["part"] == "seat-strip-title"),
        "expected seat-strip-title while agent holds Directorio: {}",
        mixed["table"]["seat_cards"]["parts"]
    );
    app.offers_nothing();
    app.capture("fangio-437-mixed-seat-pending-launder");

    // Foreign, stale, and inspection-only refusals while pending Launder is open mutate nothing.
    let pending_bytes = app.save_bytes();
    app.decide(&syndicate, "paid-rally:decline-launder", "refused");
    app.decide(&directorio, "paid-rally:launder:other", "refused");
    app.decide(&directorio, "paid-rally:finish", "refused");
    let stale_rev = (pending_rev - 1).to_string();
    let (code, stale) = app.ask(&[
        "choose",
        &directorio,
        &stale_rev,
        &format!("{stale_rev}:paid-rally:decline-launder"),
    ]);
    assert_ne!(
        code, 0,
        "stale pending Launder choice must be refused: {stale}"
    );
    assert_eq!(stale["status"], "refused");
    assert_eq!(app.save_bytes(), pending_bytes);

    // Agent disconnect & reconnect on the pending Launder decision recovers exact custody & choices.
    let (code, left) = app.ask(&["leave", &directorio]);
    assert_eq!((code, &left["status"]), (0, &json!("left")), "{left}");
    let after_leave = app.settle_for_agents();
    assert_eq!(seat(&after_leave, "Directorio")["state"], "awaiting");
    let (code, rejoined) = app.ask(&["join", "directorio"]);
    assert_eq!(
        (code, &rejoined["status"]),
        (0, &json!("joined")),
        "{rejoined}"
    );
    let dr_view = &rejoined["view"];
    assert_eq!(dr_view["revision"], pending_rev);
    assert_eq!(dr_view["decision"]["faction"], "Directorio");
    assert_eq!(dr_view["decision"]["yours"], true);
    assert_eq!(dr_view["state"]["cash"].as_array().unwrap().len(), 2);
    let cam_control = dr_view["state"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "camaguey-province")
        .unwrap()["control"]
        .as_str();
    assert_eq!(cam_control, Some("Directorio"));
    let dr_choices: Vec<&str> = dr_view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert!(
        dr_choices.contains(&format!("{pending_rev}:paid-rally:decline-launder").as_str())
            && dr_choices.contains(&format!("{pending_rev}:paid-rally:launder:other").as_str())
            && dr_choices.contains(&format!("{pending_rev}:cash-transfer").as_str())
            && !dr_choices
                .iter()
                .any(|c| c.ends_with(":paid-rally:launder:own")),
        "{dr_choices:?}"
    );

    // Same-build reopen while pending Launder is open reproduces exact observation & resting wads.
    let expected_wads = wads(&mixed);
    app.quit();
    app.launch_size("3840x2160");
    let reopened_pending = app.settle();
    assert_eq!(reopened_pending["observation"], pending_obs);
    assert_eq!(wads(&reopened_pending), expected_wads);

    // Human takeover via keyboard `seat-strip:take-back` while an agent's Finish-without-laundering
    // choice is held behind a pinned briefing: cancels the held choice without double-firing!
    let directorio2 = app.seat_agent(DIRECTORIO, "directorio");
    let _ = app.settle_for_agents();
    app.activate("option:paid-rally:launder:other", pending_rev);
    app.decide(&directorio2, "paid-rally:decline-launder", "held");
    let _ = app.settled_table();
    tab_to(&mut app, "seat-strip:take-back");
    press(&mut app, "Enter", "seat-strip:take-back");
    let after_takeback = app.settled_table();
    assert_eq!(seat(&after_takeback, "Directorio")["state"], "human");
    assert_eq!(after_takeback["observation"]["revision"], pending_rev);
    let (_, closed) = app.ask(&["observe", &directorio2]);
    assert_eq!(closed["status"], "closed");
    assert!(
        closed["reason"]
            .as_str()
            .unwrap()
            .contains("was not applied"),
        "{closed}"
    );
    app.key("Escape");

    // Human completes Finish without laundering via keyboard Tab/Enter -> fires exactly once!
    tab_to(&mut app, "option:paid-rally:decline-launder");
    press(&mut app, "Enter", "option:paid-rally:decline-launder");
    let decline_choice = format!("{pending_rev}:paid-rally:decline-launder");
    tab_to(&mut app, &decline_choice);
    press(&mut app, "Enter", &decline_choice);
    let settled = app.table();
    let settled_obs = settled["observation"].clone();
    assert_eq!(settled_obs["revision"], pending_rev + 1);
    assert!(settled["table"]["newspaper"]["open"].is_null());
    assert_eq!(
        choice_part(&settled, "execution-heading")["text"],
        "Directorio · Rally finished"
    );
    assert_eq!(settled_obs["cash_available"], 2);
    assert_eq!(
        settled_obs["eligibility"]["eligible"],
        json!([false, true, false, true])
    );
    assert!(settled_obs["eligibility"]["directorio_box"].is_null());
    assert_eq!(
        wads(&settled)
            .into_iter()
            .map(|(space, owner, kind, cash, _, motion)| (space, owner, kind, cash, motion))
            .collect::<Vec<_>>(),
        [
            (
                "havana".into(),
                "Government".into(),
                "Troops".into(),
                1,
                "resting".into()
            ),
            (
                "havana".into(),
                "Syndicate".into(),
                "Guerrilla".into(),
                1,
                "resting".into()
            ),
        ]
    );
    app.capture("fangio-437-settled-after-takeover");

    // Inspect Raúl preview card tag over the settled card 21 table and capture 4K PNG.
    let settled_rev = settled_obs["revision"].as_u64().unwrap();
    app.activate("card:preview", settled_rev);
    let preview_card = app.table();
    let shown = &preview_card["table"]["card"]["shown"];
    assert_eq!(shown["pinned"], true, "{shown}");
    assert_eq!(shown["card"], "card:preview", "{shown}");
    assert_eq!(shown["number"], 22, "{shown}");
    assert_eq!(shown["title"], "22 · Raúl", "{shown}");
    app.capture("fangio-437-settled-raul-preview");
    app.key("Escape");

    // Stale, repeated, and foreign refusals after settlement leave save intact.
    let settled_dr = app.seat_agent(DIRECTORIO, "directorio");
    let settled_gov = app.seat_agent(GOVERNMENT, "government");
    let settled_bytes = app.save_bytes();
    let (code, stale_end) = app.ask(&[
        "choose",
        &settled_dr,
        &pending_rev.to_string(),
        &decline_choice,
    ]);
    assert_ne!(
        code, 0,
        "stale decline after settle must refuse: {stale_end}"
    );
    assert_eq!(stale_end["status"], "refused");
    app.decide(&settled_dr, "paid-rally:decline-launder", "refused");
    app.decide(&settled_gov, "advance-card", "refused");
    assert_eq!(app.save_bytes(), settled_bytes);

    // Same-build reopen after settlement reproduces exact observation & transferred resting wads.
    let settled_wads = wads(&settled);
    app.quit();
    app.launch_size("3840x2160");
    let reopened_settled = app.settle();
    assert_eq!(reopened_settled["observation"], settled_obs);
    assert_eq!(wads(&reopened_settled), settled_wads);
    app.quit();

    // Part 2: Played own-only shaded Fangio -> return sole Havana Cash to Available (3 -> 4) ->
    // pay Camagüey Province -> Finish Rally settles card 21 directly with NO Launder decision!
    let mut direct = available_forces::unlaunched("fangio-437-return-available-", "issue-437");
    setup_own_only_shaded_fangio_handoff(&direct.save);
    direct.launch_size("3840x2160");
    let start = direct.settle();
    assert_eq!(start["observation"]["cash_available"], 3);
    choose_row(&mut direct, "directorio:rally");
    choose_row(&mut direct, "remove");
    direct.press_by_keyboard("own-piece:havana:underground");
    direct.press_by_keyboard("popover:row:remove:havana:underground:1:holder:1:cash:available");
    direct.press_by_keyboard("popover:commit");
    let _ = direct.settled_table();
    choose_row(&mut direct, "done-removal");
    assert_eq!(direct.table()["observation"]["cash_available"], 4);
    assert!(wads(&direct.table()).is_empty());

    let cam_rev = direct.revision();
    direct.activate("space:camaguey-province", cam_rev);
    direct.activate("popover:quantity:2", cam_rev);
    direct.activate("popover:commit", cam_rev);
    choose_row(&mut direct, "paid-rally:finish");
    let direct_settled = direct.table();
    assert_eq!(
        direct_settled["observation"]["paid_rally"]["launder_pending"],
        false
    );
    assert_eq!(direct_settled["observation"]["cash_available"], 4);
    assert_eq!(
        direct_settled["observation"]["eligibility"]["eligible"],
        json!([false, true, false, true])
    );
    assert_eq!(
        choice_part(&direct_settled, "execution-heading")["text"],
        "Directorio · Rally finished"
    );
    assert!(wads(&direct_settled).is_empty());
    let direct_obs = direct_settled["observation"].clone();
    direct.quit();
    direct.launch_size("3840x2160");
    assert_eq!(direct.settle()["observation"], direct_obs);
    direct.quit();
}
