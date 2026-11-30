//! Syndicate's 2nd Eligible action on card 20 (#344): Construct without a Special
//! Activity ends the card, and Pass hands the 2nd Eligible role to Government. The
//! decision is reached through checked decisions of the played Havana tie (one
//! Directorio and one Syndicate Guerrilla returned); every later step is played at the
//! 4K table or by a held Syndicate client.
use super::construct::choose_row;
use super::faction_seats::{GOVERNMENT, SYNDICATE};
use super::*;
use cuba_libre_unfolded::save::Session;
use std::fs;

const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";
/// The six Cities and Provinces Government or Syndicate controls on the played board.
const CONSTRUCT_SPACES: [&str; 6] = [
    "havana",
    "camaguey-city",
    "santiago",
    "pinar-del-rio",
    "la-habana",
    "las-villas",
];

/// The played Havana tie through The Twelve's return, at Syndicate's decision.
fn reach_syndicate_decision(path: &std::path::Path) {
    super::card_advance::reach_the_twelve(path);
    let mut session = Session::open(path, None).unwrap();
    submit_setup(&mut session, &["event:shaded", SPLIT]);
}

fn strip_title(view: &Value) -> Option<String> {
    view["table"]["seat_cards"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == "seat-strip-title")
        .map(|part| part["text"].as_str().unwrap().to_owned())
}

fn selectable(view: &Value) -> Vec<String> {
    view["table"]["map_targets"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["state"] == "selectable")
        .map(|t| t["space"].as_str().unwrap().to_owned())
        .collect()
}

fn casinos(view: &Value, space: &str) -> (u64, u64) {
    let here = view["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == space)
        .unwrap();
    let count = |state: &str| {
        here["pieces"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["kind"] == "Casino" && p["state"] == state)
            .map(|p| p["count"].as_u64().unwrap())
            .sum()
    };
    (count("Open"), count("Closed"))
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Syndicate's card 20 Construct and Pass at 4K"]
fn native_syndicate_constructs_or_passes_on_card_20_and_the_seats_follow() {
    let mut app = super::available_forces::unlaunched("syndicate-card-20-", "issue-344");
    reach_syndicate_decision(&app.save);
    let decision_bytes = app.save_bytes();
    fs::write(app.root.join("syndicate-decision.json"), &decision_bytes).unwrap();
    app.launch_size("3840x2160");
    let decision = app.settle();
    let at = decision["observation"]["revision"].as_u64().unwrap();
    assert_eq!(decision["observation"]["current_card"], 20);
    assert_eq!(decision["observation"]["owner"], "Syndicate");
    assert_eq!(decision["observation"]["resources"][3], 16);
    assert_eq!(
        choice_part(&decision, "choice-heading")["text"],
        "Syndicate · 2nd Eligible"
    );
    let supported: Vec<&str> = decision["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["supported"] == true)
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert_eq!(
        supported,
        [
            "syndicate:pass",
            "syndicate:construct",
            "syndicate:construct-profit"
        ]
    );
    // Muscle is pinned for inspection and cannot commit.
    app.activate("option:syndicate:muscle", at);
    let muscle = app.observe();
    assert_eq!(
        choice_part(&muscle, "choice-commit-label")["text"],
        "Inspection only"
    );
    assert_eq!(muscle["observation"], decision["observation"]);
    app.capture("syndicate-decision");

    // Construct, by pointer: the six spaces are highlighted and the others explained.
    choose_row(&mut app, "syndicate:construct");
    let open = app.settle();
    assert_eq!(open["observation"]["executing"], "Syndicate");
    assert_eq!(
        choice_part(&open, "choice-heading")["text"],
        "Syndicate · Construct"
    );
    assert_eq!(
        choice_part(&open, "choice-subtitle")["text"],
        "2nd Eligible · Operation without a Special Activity (R 2.3.4)\n16 Resources · Construct costs 5 per space (R 3.3.5)"
    );
    let mut highlighted = selectable(&open);
    highlighted.sort();
    let mut expected = CONSTRUCT_SPACES.map(str::to_owned).to_vec();
    expected.sort();
    assert_eq!(highlighted, expected);
    super::space_reason::hover(
        &mut app,
        "matanzas",
        "not-involved",
        Some("Needs Government or Syndicate Control (R 3.3.5)."),
        "construct-matanzas-refused",
    );
    let at = app.revision();
    app.activate("space:las-villas", at);
    let preview = app.settle();
    let row = &preview["table"]["popover"]["card"]["rows"][0];
    assert_eq!(row["choice"], format!("{at}:construct:las-villas:place"));
    assert_eq!(row["button"], "Pay 5 · Place 1 closed Casino");
    let lines = row["lines"].to_string();
    assert!(lines.contains("Syndicate Resources 16 → 11."), "{lines}");
    assert!(
        lines.contains("a closed Casino counts for neither Control nor Syndicate's open Casinos"),
        "{lines}"
    );
    assert_eq!(preview["observation"], open["observation"]);
    // The settled 4K capture compared with the selected shared Construct frame.
    app.capture("las-villas-construct-preview");
    fs::write(
        app.root.join("las-villas-construct-preview.json"),
        serde_json::to_vec_pretty(&preview["table"]).unwrap(),
    )
    .unwrap();
    app.activate("popover:commit", at);
    let paid = app.settle();
    assert_eq!(paid["observation"]["resources"][3], 11);
    assert_eq!(casinos(&paid, "las-villas"), (0, 1));
    assert!(
        choice_part(&paid, "construct-record:las-villas")["text"]
            .as_str()
            .unwrap()
            .contains("Las Villas · paid 5 Resources")
    );
    assert!(!selectable(&paid).contains(&"las-villas".to_owned()));
    app.capture("las-villas-paid");

    // A same-build restart mid-Construct resumes exactly.
    let paid_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    let resumed = app.settle();
    assert_eq!(resumed["observation"], paid["observation"]);
    assert_eq!(app.save_bytes(), paid_bytes);

    // Held clients: a wrong seat, a duplicate and a stale identity change nothing,
    // and the held Syndicate pays by its revision-bound choice.
    let government = app.seat_agent(GOVERNMENT, "government");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let wrong = app.decide(&government, "construct:havana:place", "refused");
    assert!(
        wrong.to_string().contains("current decision owner"),
        "{wrong}"
    );
    let again = app.decide(&syndicate, "construct:las-villas:place", "refused");
    assert!(again.to_string().contains("already paid"), "{again}");
    let stale_revision = (at).to_string();
    let (code, stale) = app.ask(&[
        "choose",
        &syndicate,
        &stale_revision,
        &format!("{at}:construct:havana:place"),
    ]);
    assert_eq!(code, 1, "{stale}");
    assert!(stale.to_string().contains("Stale"), "{stale}");
    assert_eq!(app.save_bytes(), paid_bytes);
    assert_eq!(
        strip_title(&app.observe()).as_deref(),
        Some("Syndicate: Thinking")
    );
    app.decide(&syndicate, "construct:havana:place", "applied");
    let (_, told) = app.ask(&["observe", &syndicate]);
    assert_eq!(told["view"]["decision"]["stands"], "open");
    assert_eq!(
        told["view"]["state"]["construct_paid"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let pre_finish = app.save_bytes();
    app.decide(&syndicate, "end-construct", "applied");
    let mut ended = app.settle();
    if !ended["table"]["newspaper"]["open"].is_null() {
        // The edition starts where the human's own part of the action ended.
        assert_eq!(
            ended["table"]["newspaper"]["open"]["report"]["headline"],
            "Syndicate ends Construct: Havana"
        );
        app.capture("construct-edition");
        ended = app.key("Escape");
    }
    let after = ended["observation"].clone();
    assert_eq!(after["current_card"], 20);
    assert_eq!(after["preview_card"], 21);
    assert_eq!(after["cards"]["preview"]["title"], "Fangio");
    assert_eq!(after["eligible"], json!([true, false, true, false]));
    assert_eq!(
        after["eligibility"]["syndicate_box"],
        "OperationWithSpecialActivity"
    );
    assert_eq!(after["choices"], json!([]));
    assert_eq!(after["resources"][3], 6);
    assert_eq!(casinos(&ended, "havana"), (1, 1));
    assert_eq!(ended["table"]["eligibility"]["track"]["adjusted"], true);
    assert_eq!(
        choice_part(&ended, "execution-heading")["text"],
        "Syndicate · Construct"
    );
    // The endpoint's seat states: every client is told the card ended, and the held
    // Syndicate seat shows that the build ends here.
    for (player, faction) in [(&government, "Government"), (&syndicate, "Syndicate")] {
        let (_, told) = app.ask(&["observe", player]);
        let decision = &told["view"]["decision"];
        assert_eq!(decision["stands"], "build-ends", "{faction}");
        assert_eq!(decision["yours"], false, "{faction}");
        assert_eq!(
            decision["note"],
            "Card 20 has ended: Eligibility is adjusted for card 21 and Fangio is in preview. This build stops before the card turn, and no faction can act.",
            "{faction}"
        );
        assert!(told["view"]["choices"].as_array().unwrap().is_empty());
    }
    let (_, told) = app.ask(&["observe", &syndicate]);
    let report = told["view"]["results"].as_array().unwrap().last().unwrap();
    assert_eq!(report["recorded"], "Operation with Special Activity");
    assert_eq!(report["role"], "2nd Eligible");
    assert_eq!(report["complete"], true);
    let seats = ended["table"]["seat_cards"].to_string();
    assert!(seats.contains("Build ends here"), "{seats}");
    app.capture("card-20-complete");
    let terminal = app.save_bytes();
    // A repeated Finish is stale; a restart shows the same result.
    let revision = app.revision();
    app.request(
        json!({"op":"activate","revision":revision - 1,"choice":format!("{}:end-construct", revision - 1)}),
        false,
    );
    assert_eq!(app.save_bytes(), terminal);
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], after);
    assert_eq!(app.save_bytes(), terminal);
    app.quit();
    let recovered = app.root.join("recovered.json");
    let recovery = Session::open(&recovered, Some(&app.save)).unwrap();
    assert_eq!(fs::read(&recovered).unwrap(), pre_finish);
    drop(recovery);

    // Pass, by keyboard, from the same decision: Government becomes 2nd Eligible.
    app.save = app.root.join("pass.json");
    fs::write(&app.save, &decision_bytes).unwrap();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], decision["observation"]);
    let at = decision["observation"]["revision"].as_u64().unwrap();
    app.press_by_keyboard("option:syndicate:pass");
    let pinned = app.observe();
    assert_eq!(pinned["table"]["choice"]["pinned"], "syndicate:pass");
    let pass_preview = pinned["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == format!("{at}:syndicate:pass").as_str())
        .unwrap()["preview"]
        .clone();
    assert_eq!(pass_preview["resources"][0]["to"], 17);
    assert_eq!(pass_preview["next"]["faction"], "Government");
    // The pinned Pass's commit is named by its choice.
    app.press_by_keyboard(&format!("{at}:syndicate:pass"));
    let mut passed = app.settle();
    if !passed["table"]["newspaper"]["open"].is_null() {
        passed = app.key("Escape");
    }
    let view = &passed["observation"];
    assert_eq!(view["revision"], at + 1);
    assert_eq!(view["resources"][3], 17);
    assert_eq!(view["owner"], "Government");
    assert_eq!(view["eligibility"]["second"], "Government");
    assert_eq!(view["passed"], json!([false, false, false, true]));
    assert!(
        view["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["supported"] == false && c["owner"] == "Government")
    );
    assert_eq!(
        choice_part(&passed, "choice-heading")["text"],
        "Government · 2nd Eligible"
    );
    // Syndicate's Pass leaves Government's balance as it was.
    let government_resources = &decision["observation"]["resources"][0];
    assert_eq!(view["resources"][0], *government_resources);
    assert_eq!(
        choice_part(&passed, "choice-subtitle")["text"],
        format!(
            "Syndicate Passed · +1 (16 → 17) (R 2.3.3)\nGovernment has {government_resources} Resources"
        )
    );
    let track = &passed["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], false);
    assert_eq!(track["occupied"], "eligibility:pass");
    assert_eq!(track["occupant"], "Syndicate");
    let roles: Vec<(&str, Option<&str>)> = track["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["faction"].as_str().unwrap(), row["role"].as_str()))
        .collect();
    assert_eq!(
        roles,
        [
            ("M26", None),
            ("Directorio", None),
            ("Syndicate", None),
            ("Government", Some("2nd"))
        ]
    );
    // The endpoint's seat states after the Pass: Government's held seat is where the
    // build ends.
    let government = app.seat_agent(GOVERNMENT, "government");
    let (_, told) = app.ask(&["observe", &government]);
    assert_eq!(told["view"]["decision"]["stands"], "build-ends");
    assert_eq!(
        told["view"]["decision"]["note"],
        "You are 2nd Eligible after Syndicate's Pass. Inspect the action options. This build stops at your decision."
    );
    let shown = app.settle();
    assert_eq!(
        strip_title(&shown).as_deref(),
        Some("Government: Build ends here")
    );
    // Each of Government's options carries the inspection pill, Pass included.
    for option in [
        "government:pass",
        "government:operation",
        "government:operation-special",
    ] {
        let pill = shown["table"]["choice_parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["part"] == format!("pill:{option}").as_str());
        assert!(pill, "{option}");
    }
    app.capture("government-second-after-pass");
    let passed_bytes = app.save_bytes();
    let refused = app.decide(&government, "government:pass", "refused");
    assert!(refused.to_string().contains("inspection only"), "{refused}");
    assert_eq!(app.save_bytes(), passed_bytes);
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], *view);
    app.quit();
}
