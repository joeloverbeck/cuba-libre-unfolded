//! #434: Play Directorio's ordinary paid Rally on Fangio (card 21) at 3840×2160.
//!
//! Exercises both Fangio Event starting positions at the 4K native table seam (pointer and
//! keyboard Tab/Enter):
//! 1. Accepted unshaded Fangio (Havana shifted to Passive Support; Government holds 1 Cash in
//!    Havana): opens paid Rally, checks map space reasons, opens Havana's popover and commits
//!    single recruitment (4 → 3 Resources, 1 → 2 local, 10 → 9 Available), verifies already-paid
//!    reason, confirms Finish Rally is visibly unsupported due to R 2.3.6 Launder, and reopens
//!    mid-Rally cleanly.
//! 2. Established two-Casino no-Cash shaded Fangio route (`cash_available == 4`): verifies
//!    Havana excluded at Active Support, navigates by keyboard (Tab/Enter) to open Camagüey
//!    Province's popover and recruit 2, reopens mid-Rally, recruits 1 in Matanzas, commits
//!    Finish Rally to settle card 21 directly with card 19's boxless Rally ended panel and
//!    `CARD 21 · RECORDED ACTIONS` history rows, checks closed proclamations, `decision.faction: null`,
//!    `at-table` held seat state, stale/duplicate/wrong-seat refusals, reopen, and exact `.previous`
//!    pre-Finish recovery.
//! 3. Paid no-effect (`place:0`) and deliberate zero-payment Finish after giving away the last
//!    Resource (even when Cash is held on the map).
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

    // Finish Rally is visibly unsupported due to R 2.3.6 Launder (Government holds Cash in Havana).
    let paid_rev = unshaded.revision();
    unshaded.activate("option:paid-rally:finish", paid_rev);
    let gated = unshaded.table();
    assert_eq!(
        choice_part(&gated, "pill:paid-rally:finish-label")["text"],
        "UNAVAILABLE"
    );
    let briefing_text = tag_text(&gated["table"]["briefing"]);
    assert!(
        briefing_text.contains("2.3.6") && briefing_text.contains("Launder"),
        "{briefing_text}"
    );
    unshaded.capture("fangio-unshaded-rally-launder-gated");

    // Reopen mid-Rally on the same build restores exact position.
    unshaded.quit();
    unshaded.launch_size("3840x2160");
    assert_eq!(unshaded.settle()["observation"], after_havana_obs);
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
