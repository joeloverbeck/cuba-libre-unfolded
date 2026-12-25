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

/// The drawn text of the Sequence of Play's part `name`.
pub(super) fn eligibility_text(view: &Value, name: &str) -> String {
    view["table"]["eligibility"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == name)
        .and_then(|part| part["text"].as_str())
        .unwrap_or_else(|| panic!("no {name}"))
        .to_owned()
}

fn strip_title(view: &Value) -> Option<String> {
    view["table"]["seat_cards"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == "seat-strip-title")
        .map(|part| part["text"].as_str().unwrap().to_owned())
}

/// The open briefing's value texts as drawn, each line ended by a newline.
fn briefing_values(view: &Value) -> String {
    (view["table"]["choice_parts"].as_array().unwrap().iter())
        .filter(|p| p["part"].as_str().unwrap().starts_with("briefing-value:"))
        .map(|p| format!("{}\n", p["text"].as_str().unwrap()))
        .collect()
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
    let muscle = app.table();
    assert_eq!(
        choice_part(&muscle, "choice-commit-label")["text"],
        "Inspection only"
    );
    assert_eq!(muscle["observation"], decision["observation"]);
    app.capture("syndicate-decision");

    // Both Construct briefings, pinned for inspection (#356): each value is drawn on
    // the lines it was broken into by drawn width, and the line holding
    // "Government- or" goes on with "Syndicate-", breaking after the compound's
    // hyphen (corrections item 11), or with the whole "Syndicate-controlled" where it
    // fits. The title ends before its option's own rule reference
    // (`assert_briefing_lines_fit`; the unit test `no_title_crosses_its_rule_reference`
    // holds the same of every played briefing's measured title lines). Since #508 the
    // references are "R 3.3.5" and "R 3.3.5, 4.5.1", not the wider "Card 20 · R 2.3.4",
    // so both titles stand on one line; the unit test
    // `a_title_as_wide_as_the_tag_wraps_beside_its_reference` and
    // `the_fangio_commit_title_wraps_beside_its_rule` hold that a wrapped title leaves no
    // word alone on a line (#355).
    for (option, name, title, rule) in [
        (
            "syndicate:construct",
            "construct-briefing",
            "Construct · Operation",
            "R 3.3.5",
        ),
        (
            "syndicate:construct-profit",
            "construct-profit-briefing",
            "Construct · with Profit",
            "R 3.3.5, 4.5.1",
        ),
    ] {
        let pinned = app.activate(&format!("option:{option}"), at);
        assert_eq!(pinned["observation"], decision["observation"]);
        assert_briefing_lines_fit(&pinned);
        let drawn = choice_part(&pinned, "briefing-title")["text"]
            .as_str()
            .unwrap();
        let lines: Vec<&str> = drawn.lines().collect();
        assert_eq!(lines, [title], "{drawn:?}");
        assert_eq!(choice_part(&pinned, "briefing-rule-ref")["text"], rule);
        let values = briefing_values(&pinned);
        assert!(
            values.contains("Government- or Syndicate-\ncontrolled City or Province")
                || values.contains("Government- or Syndicate-controlled"),
            "{values}"
        );
        assert!(
            !values.contains("(R\n") && !values.contains(" R\n"),
            "{values}"
        );
        if option == "syndicate:construct" {
            // The owner's photograph showed this first line ending "Government- or".
            assert!(
                (values.lines())
                    .any(|line| line == "Pay 5 Resources per distinct Government- or Syndicate-"),
                "{values}"
            );
        }
        app.capture(name);
    }

    // Construct, by pointer: the six spaces are highlighted and the others explained.
    let open = choose_row(&mut app, "syndicate:construct");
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
    let preview = app.settled_table();
    let row = &preview["table"]["popover"]["card"]["rows"][0];
    assert_eq!(row["choice"], format!("{at}:construct:las-villas:place"));
    assert_eq!(row["button"], "Pay 5 · Place 1 closed Casino");
    let lines = row["lines"].to_string();
    assert!(lines.contains("Syndicate Resources 16 → 11"), "{lines}");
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
    let paid = app.settled_table();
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

    // Syndicate's transfer modal names the Operation it executes, not the Event 26July
    // executed on this card (#368); Cancel moves nothing.
    choose_row(&mut app, "transfer");
    assert_eq!(
        transfer_part(&app.table(), "header-note"),
        "Open while Syndicate executes Construct  ·  R 1.5.1"
    );
    app.capture("construct-transfer-modal");
    app.choose("back");
    let cancelled = app.table();
    assert_eq!(
        cancelled["observation"]["resources"],
        paid["observation"]["resources"]
    );
    assert_eq!(cancelled["observation"]["transfer"], Value::Null);
    // The held clients below meet Construct at the cancelled transfer's revision.
    let paid_bytes = app.save_bytes();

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
        strip_title(&app.table()).as_deref(),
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
    let mut ended = app.settled_table();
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
    super::card_advance::assert_card_advance_is_the_only_choice(&after);
    assert_eq!(after["resources"][3], 6);
    assert_eq!(casinos(&ended, "havana"), (1, 1));
    // Refined C Sequence of Play lists 26July's The Twelve Event then Syndicate's Construct.
    let track = &ended["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], true);
    let actions = track["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2, "{actions:?}");
    assert_eq!(actions[0]["faction"], "M26");
    assert_eq!(actions[0]["label"], "The Twelve");
    assert_eq!(actions[1]["faction"], "Syndicate");
    assert_eq!(actions[1]["label"], "Construct");
    assert_eq!(actions[1]["category"], "Operation + Special Activity");
    assert_eq!(
        eligibility_text(&ended, "eligibility-label:recorded"),
        "CARD 20 · ACTION RECORD"
    );
    assert_eq!(
        choice_part(&ended, "execution-heading")["text"],
        "Syndicate · Construct"
    );
    // The endpoint's seat states: every client is told the human turns the card.
    for (player, faction) in [(&government, "Government"), (&syndicate, "Syndicate")] {
        let (_, told) = app.ask(&["observe", player]);
        let decision = &told["view"]["decision"];
        assert_eq!(decision["stands"], "card", "{faction}");
        assert_eq!(decision["yours"], false, "{faction}");
        assert_eq!(
            decision["note"],
            "The human turns the card. Until then no faction has a choice to make.",
            "{faction}"
        );
        assert!(told["view"]["choices"].as_array().unwrap().is_empty());
    }
    let (_, told) = app.ask(&["observe", &syndicate]);
    let report = told["view"]["results"].as_array().unwrap().last().unwrap();
    assert_eq!(
        report["recorded"],
        "Operation + Special Activity (local policy)"
    );
    assert_eq!(report["role"], "2nd Eligible");
    assert_eq!(report["complete"], true);
    let seats = ended["table"]["seat_cards"].to_string();
    assert!(seats.contains("Agent at the table"), "{seats}");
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
    let pinned = app.press_by_keyboard("option:syndicate:pass");
    assert_eq!(pinned["table"]["choice"]["pinned"], "syndicate:pass");
    // #360: the Pass briefing lists its commit under ON COMMIT, in the authority's
    // items, and its rule notes after them.
    let commit = pinned["table"]["result_lists"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["part"] == "briefing-results-label:on-commit")
        .unwrap_or_else(|| panic!("{}", pinned["table"]["result_lists"]))
        .clone();
    assert_eq!(
        commit["items"],
        // At 16 Resources Syndicate's margin is its Resources against more than 30
        // (R 7.2), so the Pass moves it too.
        json!([
            "Syndicate Resources 16 → 17",
            "Syndicate 3 → 3 (margin -14 → -13)",
            "Records Pass (R 2.3.3)",
            "Syndicate stays Eligible for card 21"
        ])
    );
    assert_eq!(
        choice_part(&pinned, "briefing-rules")["line_kind"],
        "rule-note"
    );
    assert_briefing_lines_fit(&pinned);
    app.capture("syndicate-pass-briefing");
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
    let mut passed = app.press_by_keyboard(&format!("{at}:syndicate:pass"));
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
    // Syndicate's Pass and The Twelve's return record earlier actions: rule notes
    // under the subtitle and at the map line's place (#360, #359's Exception 1).
    assert_eq!(
        choice_part(&passed, "choice-subtitle")["text"],
        format!("Government has {government_resources} Resources")
    );
    let note = choice_part(&passed, "choice-subtitle-note");
    assert_eq!(note["text"], "Syndicate Passed · +1 (16 → 17) (R 2.3.3)");
    assert_eq!(note["line_kind"], "rule-note");
    let record = choice_part(&passed, "twelve-record");
    assert_eq!(record["line_kind"], "rule-note");
    assert_eq!(passed["table"]["result_lists"], json!([]));
    matches_layout(&passed, "twelve");
    app.capture("government-decides-after-pass");
    let track = &passed["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], false);
    let actions = track["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2, "{actions:?}");
    assert_eq!(actions[0]["faction"], "M26");
    assert_eq!(actions[0]["label"], "The Twelve");
    assert_eq!(actions[1]["faction"], "Syndicate");
    assert_eq!(actions[1]["label"], "Pass");
    assert_eq!(
        eligibility_text(&passed, "eligibility-label:recorded"),
        "CARD 20 · ACTION RECORD"
    );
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
    // The seat's command ran in its own client, which the table answers between
    // frames: `ask` settled the table it leaves, and that reply is read here.
    let shown = app.settled_table();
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

pub(super) fn popover_rows(view: &Value) -> Vec<(String, String, bool)> {
    view["table"]["popover"]["card"]["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("no popover: {}", view["table"]["popover"]))
        .iter()
        .map(|row| {
            (
                row["head"].as_str().unwrap().to_owned(),
                row["kind"].as_str().unwrap().to_owned(),
                row["chosen"] == true,
            )
        })
        .collect()
}

pub(super) fn wads(view: &Value) -> Vec<(String, String, String, u64, f64, String)> {
    view["table"]["wads"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            (
                w["space"].as_str().unwrap().to_owned(),
                w["owner"].as_str().unwrap().to_owned(),
                w["kind"].as_str().unwrap().to_owned(),
                w["cash"].as_u64().unwrap(),
                w["opacity"].as_f64().unwrap(),
                w["motion"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// #357, D · Ruled headings: after paying Santiago de Cuba and Pinar del Río in
/// Construct with Profit (the #349 photographs' position), the panel shows the
/// instruction, then DONE with a ticked item for each paid space beside a solid rule
/// in Syndicate's colour, then the rows 16 reference px (27 px at 3840×2160) below the
/// last item. The panel matches the frame "AC-B panel · Construct, DONE (#357)" within
/// 2 px, and the seat reports each line's kind and the list's items.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Construct's DONE list at 4K"]
fn native_construct_lists_paid_spaces_under_done() {
    let mut app = super::available_forces::unlaunched("construct-done-", "issue-357");
    reach_syndicate_decision(&app.save);
    app.launch_size("3840x2160");
    choose_row(&mut app, "syndicate:construct-profit");
    let mut paid = Value::Null;
    for space in ["santiago", "pinar-del-rio"] {
        let at = app.revision();
        app.activate(&format!("space:{space}"), at);
        paid = app.activate("popover:commit", at);
    }
    assert_eq!(paid["observation"]["resources"][3], 6);

    // The seat: each line's kind, and the list with the authority's items in order.
    let items = [
        "Santiago de Cuba · paid 5 Resources · placed 1 closed Casino",
        "Pinar del Río · paid 5 Resources · placed 1 closed Casino",
    ];
    assert_eq!(
        paid["table"]["result_lists"],
        json!([{
            "part": "results-label:done",
            "kind": "done-result",
            "heading": "DONE",
            "items": items,
        }])
    );
    let line = choice_part(&paid, "construct-map-line");
    assert_eq!(
        line["text"],
        "Choose another space or finish Construct. You may also use Profit."
    );
    assert_eq!(line["line_kind"], "instruction");
    assert_eq!(choice_part(&paid, "results-label:done")["text"], "DONE");
    for (space, words) in ["santiago", "pinar-del-rio"].into_iter().zip(items) {
        let item = choice_part(&paid, &format!("construct-record:{space}"));
        assert_eq!(item["text"], words);
        assert_eq!(item["line_kind"], "done-result");
    }

    // The panel against the layout record, within 2 px at 3840×2160.
    let layout: Value = serde_json::from_str(include_str!(
        "../../art/atlas/atlas-action-choice.layout.json"
    ))
    .unwrap();
    let ratio = 3840. / layout["frame"][0].as_f64().unwrap();
    let part = |name: &str| rect_of(&choice_part(&paid, name)["bounds"]);
    let mut measured = vec![];
    for (group, edges) in [("parts", &[0, 1, 2, 3][..]), ("text", &[0, 1][..])] {
        for (name, r) in layout["construct"][group].as_object().unwrap() {
            let r: Vec<f64> = r
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap() * ratio)
                .collect();
            let expected = [r[0], r[1], r[0] + r[2], r[1] + r[3]];
            let native = part(name);
            measured.push(json!({"part": name, "native": native, "layout": expected}));
            for &edge in edges {
                assert!(
                    (native[edge] - expected[edge]).abs() <= 2.,
                    "{name} edge {edge}: native {native:?} differs from layout {expected:?} by more than 2 px"
                );
            }
        }
    }
    fs::write(
        app.root.join("construct-done-bounds.json"),
        serde_json::to_vec_pretty(&measured).unwrap(),
    )
    .unwrap();
    // Each item is one drawn line, and the rows start 16 reference px below the last.
    let line = layout["construct"]["item_line"].as_f64().unwrap() * ratio;
    for space in ["santiago", "pinar-del-rio"] {
        let [_, top, _, bottom] = part(&format!("construct-record:{space}"));
        assert!(
            ((bottom - top) - line).abs() <= 2.,
            "{space}: {}",
            bottom - top
        );
    }
    let gap = part("option:profit")[1] - part("construct-record:pinar-del-rio")[3];
    assert!((gap - 16. * 2.7 * ratio).abs() <= 2., "gap {gap} px");
    app.capture("construct-done");
    // The rule is drawn solid in Syndicate's colour: one unbroken run down its middle.
    let rule = part("results-rule:done");
    assert_eq!(rule_runs(&app, "construct-done", rule, [65, 117, 87]), 1);
    app.quit();
}

/// Activates `component` at `revision` and returns the reply of the request that
/// settled it, which carries the whole table (#314).
fn activated(app: &mut Native, component: &str, revision: u64) -> Value {
    app.request(
        json!({"op":"activate","revision":revision,"component":component}),
        true,
    );
    app.settle()
}

/// The observation's revision in a seat reply.
fn revision_of(view: &Value) -> u64 {
    view["observation"]["revision"].as_u64().unwrap()
}

/// Compares the parts of `view` with the layout record's `section` at 3840×2160,
/// within 2 px: images and stretched plates on all four edges,
/// text on left and top, right-aligned text on top and right. Returns the measured
/// bounds for the evidence file.
pub(super) fn matches_layout(view: &Value, section: &str) -> Vec<Value> {
    let layout: Value = serde_json::from_str(include_str!(
        "../../art/atlas/atlas-action-choice.layout.json"
    ))
    .unwrap();
    let ratio = 3840. / layout["frame"][0].as_f64().unwrap();
    let mut measured = vec![];
    for (group, edges) in [
        ("parts", &[0, 1, 2, 3][..]),
        // The tag's plate grows with its content: the frames show the content they
        // hold, so the bottom is compared too (#358 review, item 6).
        ("stretched", &[0, 1, 2, 3][..]),
        ("text", &[0, 1][..]),
        ("right_text", &[1, 2][..]),
    ] {
        let Some(parts) = layout[section][group].as_object() else {
            continue;
        };
        for (name, r) in parts {
            let r: Vec<f64> = r
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap() * ratio)
                .collect();
            let expected = [r[0], r[1], r[0] + r[2], r[1] + r[3]];
            let native = rect_of(&choice_part(view, name)["bounds"]);
            measured.push(json!({"part": name, "native": native, "layout": expected}));
            for &edge in edges {
                assert!(
                    (native[edge] - expected[edge]).abs() <= 2.,
                    "{section} {name} edge {edge}: native {native:?} differs from layout {expected:?} by more than 2 px"
                );
            }
        }
    }
    measured
}

/// The runs of `faction`'s colour down the middle of a rule at `bounds` in the
/// capture `name`: one for a solid rule, one per dash for a dashed one.
fn rule_runs(app: &Native, name: &str, bounds: [f64; 4], faction: [u8; 3]) -> usize {
    let capture = image::open(app.root.join(format!("{name}.png")))
        .unwrap()
        .to_rgba8();
    let x = ((bounds[0] + bounds[2]) / 2.) as u32;
    let near = |p: &image::Rgba<u8>| (0..3).all(|i| p[i].abs_diff(faction[i]) <= 12);
    let mut runs = 0;
    let mut inside = false;
    for y in bounds[1].ceil() as u32..bounds[3].floor() as u32 {
        let now = near(capture.get_pixel(x, y));
        runs += usize::from(now && !inside);
        inside = now;
    }
    runs
}

/// #358, D · Ruled headings in Profit mode and its briefings, at the #349
/// photographs' position (played: the Havana tie, The Twelve's return, then Santiago
/// de Cuba and Pinar del Río paid in Construct with Profit). With Havana's Syndicate
/// Guerrilla selected on the Place Cash side, the panel shows the instruction, DONE
/// with the two paid spaces, ON COMMIT with "Syndicate holds 1 Cash in Havana" and
/// "Cash Available 4 → 3" beside a dashed rule in Syndicate's colour, the rule note,
/// then the rows 16 reference px below. Both commit briefings, Profit · Place 1 Cash
/// and Profit · Close 3 Casinos (+9), list each effect under ON COMMIT. Panel and the
/// Close briefing match the frames of `atlas-action-choice.figcraft` within 2 px.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Profit's ON COMMIT lists at 4K"]
fn native_profit_mode_and_its_briefings_list_the_outcome_on_commit() {
    const SYNDICATE_RGB: [u8; 3] = [65, 117, 87];
    let mut app = super::available_forces::unlaunched("profit-on-commit-", "issue-358");
    reach_syndicate_decision(&app.save);
    app.launch_size("3840x2160");
    choose_row(&mut app, "syndicate:construct-profit");
    for space in ["santiago", "pinar-del-rio"] {
        let at = app.revision();
        app.activate(&format!("space:{space}"), at);
        app.activate("popover:commit", at);
    }
    let at = revision_of(&choose_row(&mut app, "profit"));
    app.activate("space:havana", at);
    app.activate("popover:row:profit:place:havana:syndicate:underground", at);
    let panel = activated(&mut app, "popover:commit", at);
    assert_eq!(panel["observation"]["resources"][3], 6);

    // The seat: each line's kind, and DONE then ON COMMIT with the authority's items.
    let done = [
        "Santiago de Cuba · paid 5 Resources · placed 1 closed Casino",
        "Pinar del Río · paid 5 Resources · placed 1 closed Casino",
    ];
    // ON COMMIT is the Profit commit's whole list: the outcome, then that Profit is
    // then used (R 4.1, 4.5.1; the final review's S2).
    let place = [
        "Syndicate holds 1 Cash in Havana",
        "Cash Available 4 → 3",
        "Profit is then used for this action (R 4.1, 4.5.1)",
    ];
    assert_eq!(
        panel["table"]["result_lists"],
        json!([
            {"part": "results-label:done", "kind": "done-result", "heading": "DONE", "items": done},
            {"part": "results-label:on-commit", "kind": "on-commit-result", "heading": "ON COMMIT", "items": place},
        ])
    );
    for (name, kind) in [
        ("profit-map-line", "instruction"),
        ("construct-record:santiago", "done-result"),
        ("profit-outcome:1", "on-commit-result"),
        ("profit-outcome:2", "on-commit-result"),
        ("profit-outcome:3", "on-commit-result"),
        ("profit-sides", "rule-note"),
    ] {
        assert_eq!(choice_part(&panel, name)["line_kind"], kind, "{name}");
    }
    assert_eq!(
        choice_part(&panel, "profit-sides")["text"]
            .as_str()
            .unwrap()
            .replace('\n', " "),
        "Profit takes one side or the other, not both (R 4.5.1). Construct resumes when Profit is done."
    );
    let mut measured = matches_layout(&panel, "profit");
    let part = |view: &Value, name: &str| rect_of(&choice_part(view, name)["bounds"]);
    let gap = part(&panel, "option:profit:side:place")[1] - part(&panel, "profit-sides")[3];
    assert!((gap - 16. * 2.7 * 0.625).abs() <= 2., "gap {gap} px");
    app.capture("profit-on-commit-panel");
    // The rules in Syndicate's colour: DONE's solid, ON COMMIT's one run per dash.
    let solid = rule_runs(
        &app,
        "profit-on-commit-panel",
        part(&panel, "results-rule:done"),
        SYNDICATE_RGB,
    );
    assert_eq!(solid, 1);
    let dashes = rule_runs(
        &app,
        "profit-on-commit-panel",
        part(&panel, "results-rule:on-commit"),
        SYNDICATE_RGB,
    );
    // 147 frame units (three items) of a 18.9-unit period: seven dashes and a part
    // of an eighth.
    assert!((7..=8).contains(&dashes), "{dashes} dashes");

    // The Place commit's briefing, pinned: its effects and then that Profit is used.
    let used = "Profit is then used for this action (R 4.1, 4.5.1)";
    // The captures above ran frames: a hover dwell may have started, so settle first.
    let at = revision_of(&app.settle());
    let pinned = activated(&mut app, "option:profit:commit", at);
    let briefing = |view: &Value| -> Vec<String> {
        view["table"]["result_lists"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["part"] == "briefing-results-label:on-commit")
            .unwrap_or_else(|| panic!("{}", view["table"]["result_lists"]))["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i.as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(briefing(&pinned), [place[0], place[1], used]);
    assert_eq!(
        choice_part(&pinned, "briefing-results-label:on-commit")["text"],
        "ON COMMIT"
    );
    assert_eq!(
        choice_part(&pinned, "briefing-result:1")["line_kind"],
        "on-commit-result"
    );
    app.capture("profit-place-briefing");

    // The Close side with La Habana's, Pinar del Río's and Havana's Casinos.
    let mut at = revision_of(&choose_row(&mut app, "profit:side:close"));
    for space in ["la-habana", "pinar-del-rio", "havana"] {
        let tagged = activated(
            &mut app,
            &format!("profit-tag:profit:close:{space}:casino:1"),
            at,
        );
        at = revision_of(&tagged);
    }
    let close = activated(&mut app, "option:profit:commit", at);
    // The owner's #363 playtest: here the lists push the rows past the commit's
    // authored place, so the panel grows and the commit sits 16 reference px below
    // the last option row instead of over it.
    let (last_name, last_row) = close["table"]["choice_parts"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| {
            let name = p["part"].as_str()?;
            (name.starts_with("option:") && !name.ends_with("-label") && !name.ends_with("-value"))
                .then(|| (name.to_owned(), rect_of(&p["bounds"])[3]))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    // The row the owner saw hidden under the commit is the last one.
    assert_eq!(last_name, "option:profit:leave");
    let below = part(&close, "choice-commit")[1] - last_row;
    assert!(
        (below - 16. * 2.7 * 0.625).abs() <= 2.,
        "commit {below} px below the last row"
    );
    let items = [
        "Syndicate Resources 6 → 15",
        "Open Casinos 3 → 0",
        "Pinar del Río: Syndicate Control → none",
        "La Habana: Syndicate Control → none",
        "Syndicate margin -24 → -15",
        used,
    ];
    assert_eq!(briefing(&close), items);
    assert_eq!(
        close["table"]["briefing"]["title"],
        "Profit · Close 3 Casinos (+9)"
    );
    for n in 1..=6 {
        let text = choice_part(&close, &format!("briefing-result:{n}"))["text"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(!text.contains(".."), "{text}");
    }
    measured.extend(matches_layout(&close, "profit_briefing"));
    app.capture("profit-close-briefing");
    let dashes = rule_runs(
        &app,
        "profit-close-briefing",
        part(&close, "briefing-results-rule:on-commit"),
        SYNDICATE_RGB,
    );
    // 324 frame units: seventeen periods and a part of an eighteenth.
    assert!((17..=18).contains(&dashes), "{dashes} dashes");
    fs::write(
        app.root.join("profit-on-commit-bounds.json"),
        serde_json::to_vec_pretty(&measured).unwrap(),
    )
    .unwrap();
    app.quit();
}

/// Construct with Profit (#346), from Syndicate's played card 20 decision: Las Villas
/// is paid (16 → 11), then B+ Profit mode places Syndicate's Cash under its Guerrilla
/// in Havana, the only space where it can. Pointer and keyboard reach the same space,
/// rows and controls. A held Syndicate client sees the same choices and refusals.
/// Restarts in Profit mode and after the commit resume exactly, the reopened wad at
/// rest (review A1), and the card ends with the Construct's Eligibility.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Profit mode, its popover and Cash at 4K"]
fn native_construct_with_profit_places_cash_in_havana() {
    let mut app = super::available_forces::unlaunched("construct-profit-", "issue-346");
    reach_syndicate_decision(&app.save);
    app.launch_size("3840x2160");
    let decision = app.settle();
    assert_eq!(decision["observation"]["resources"][3], 16);
    choose_row(&mut app, "syndicate:construct-profit");
    let open = app.settled_table();
    assert_eq!(
        choice_part(&open, "choice-subtitle")["text"],
        "2nd Eligible · Operation with a Special Activity (R 2.3.4)\n16 Resources · Construct costs 5 per space (R 3.3.5)"
    );
    let at = app.revision();
    app.activate("space:las-villas", at);
    app.activate("popover:commit", at);
    let paid = app.settled_table();
    assert_eq!(paid["observation"]["resources"][3], 11);

    // "Use Profit" opens Profit mode: Construct pauses, the map marks Havana and tags
    // the open-Casino spaces that cannot hold Cash with the reason.
    choose_row(&mut app, "profit");
    let mode = app.settled_table();
    assert_eq!(mode["observation"]["profit"]["mode"], true);
    assert_eq!(selectable(&mode), ["havana"]);
    let callouts: Vec<&str> = mode["table"]["profit_callouts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["visible"] == true)
        .map(|c| c["text"].as_str().unwrap())
        .collect();
    assert_eq!(
        callouts,
        [
            "La Habana: no Guerrilla or cube",
            "Pinar del Río: no Guerrilla or cube"
        ]
    );
    assert!(
        mode["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["id"].as_str().unwrap().contains(":profit:"))
    );
    assert_eq!(
        choice_part(&mode, "profit-map-line")["text"],
        "Profit mode · choose on the map · Place Cash"
    );
    // The switch states each side's reach; Place Cash is the side chosen (#347).
    assert_eq!(
        choice_part(&mode, "option:profit:side:place-label")["text"],
        "Place Cash · 1 space"
    );
    assert_eq!(
        choice_part(&mode, "option:profit:side:close-label")["text"],
        "Close · up to +9"
    );
    // Review W2: a settled reply reports the callouts where the next frame draws them.
    // A settle would only repeat the settled reply (#314); one more step draws a frame.
    let again = app.advance(1);
    assert_eq!(
        mode["table"]["profit_callouts"], again["table"]["profit_callouts"],
        "the settled callouts moved"
    );
    app.capture("profit-mode");

    // Havana's popover: one row per group, naming who would own the Cash.
    let at = app.revision();
    app.activate("space:havana", at);
    let havana = app.settled_table();
    let mut rows = popover_rows(&havana);
    rows.sort();
    assert_eq!(
        rows.iter()
            .map(|(head, kind, _)| (head.as_str(), kind.as_str()))
            .collect::<Vec<_>>(),
        [
            ("Directorio Guerrilla · Underground", "Directorio owns it"),
            ("Government Police", "Government owns it"),
            ("Government Troops", "Government owns it"),
            ("Syndicate Guerrilla · Underground", "Syndicate owns it"),
        ]
    );
    assert_eq!(
        havana["table"]["popover"]["card"]["subtitle"],
        "Profit · who holds the Cash"
    );
    let syndicate_row = "profit:place:havana:syndicate:underground";
    app.activate(&format!("popover:row:{syndicate_row}"), at);
    let chosen = app.settled_table();
    let row = chosen["table"]["popover"]["card"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["choice"] == format!("{at}:{syndicate_row}").as_str())
        .unwrap()
        .clone();
    assert_eq!(row["chosen"], true);
    assert_eq!(row["button"], "Choose · Syndicate Guerrilla · Underground");
    app.capture("profit-havana-popover");
    app.activate("popover:commit", at);
    let selected = app.settled_table();
    assert_eq!(
        selected["observation"]["profit"]["placements"][0]["faction"],
        "Syndicate"
    );
    // The outcome is one ON COMMIT item per effect (#358).
    assert_eq!(
        choice_part(&selected, "profit-outcome:1")["text"],
        "Syndicate holds 1 Cash in Havana"
    );
    assert_eq!(
        choice_part(&selected, "profit-outcome:2")["text"],
        "Cash Available 4 → 3"
    );
    assert_eq!(selected["observation"]["cash_available"], 4);
    app.capture("profit-selected");

    // Review P2: the selection's × row removes it, by pointer and by keyboard.
    app.settle();
    choose_row(&mut app, "profit:unselect:havana");
    let removed = app.settled_table();
    assert_eq!(removed["observation"]["profit"]["placements"], json!([]));
    assert_eq!(removed["observation"]["profit"]["mode"], true);
    let at = app.revision();
    app.activate("space:havana", at);
    app.activate(&format!("popover:row:{syndicate_row}"), at);
    app.activate("popover:commit", at);
    app.press_by_keyboard("option:profit:unselect:havana");
    let at = app.revision();
    app.press_by_keyboard(&format!("{at}:profit:unselect:havana"));
    let removed = app.settled_table();
    assert_eq!(removed["observation"]["profit"]["placements"], json!([]));
    let at = app.revision();
    app.activate("space:havana", at);
    app.activate(&format!("popover:row:{syndicate_row}"), at);
    app.activate("popover:commit", at);
    let selected = app.settled_table();
    assert_eq!(
        selected["observation"]["profit"]["placements"][0]["faction"],
        "Syndicate"
    );

    // A same-build restart in Profit mode resumes the selection exactly.
    let selected_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    let resumed = app.settle();
    assert_eq!(resumed["observation"], selected["observation"]);
    assert_eq!(app.save_bytes(), selected_bytes);

    // Leaving by keyboard places nothing and returns to Construct; the same space,
    // row and commit are then reached by keyboard.
    app.press_by_keyboard("option:profit:leave");
    let at = app.revision();
    app.press_by_keyboard(&format!("{at}:profit:leave"));
    let left = app.settled_table();
    assert!(left["observation"]["profit"]["mode"] == false);
    assert_eq!(left["observation"]["cash_available"], 4);
    app.press_by_keyboard("option:profit");
    let at = app.revision();
    app.press_by_keyboard(&format!("{at}:profit"));
    let at = app.revision();
    app.press_by_keyboard("space:havana");
    app.press_by_keyboard(&format!("popover:row:{syndicate_row}"));
    app.press_by_keyboard("popover:commit");
    let keyed = app.settled_table();
    assert_eq!(keyed["observation"]["revision"], at + 1);
    assert_eq!(
        keyed["observation"]["profit"]["placements"],
        selected["observation"]["profit"]["placements"]
    );

    // Held clients: a wrong seat, a stale identity and an absent piece change nothing;
    // the held Syndicate commits Profit by its revision-bound choice.
    let government = app.seat_agent(GOVERNMENT, "government");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let before = app.save_bytes();
    let wrong = app.decide(&government, "profit:commit", "refused");
    assert!(
        wrong.to_string().contains("current decision owner"),
        "{wrong}"
    );
    let absent = app.decide(
        &syndicate,
        "profit:place:havana:26july:underground",
        "refused",
    );
    assert!(absent.to_string().contains("Stale or unknown"), "{absent}");
    let at = app.revision();
    let stale = (at - 1).to_string();
    let (code, refused) = app.ask(&[
        "choose",
        &syndicate,
        &stale,
        &format!("{stale}:profit:commit"),
    ]);
    assert_eq!(code, 1, "{refused}");
    assert_eq!(app.save_bytes(), before);
    let (_, told) = app.ask(&["observe", &syndicate]);
    let offered: Vec<&str> = told["view"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert!(offered.contains(&"profit:commit"), "{offered:?}");
    app.decide(&syndicate, "profit:commit", "applied");
    let mut placed = app.settled_table();
    if !placed["table"]["newspaper"]["open"].is_null() {
        // The edition states the committed Cash and its owner.
        let edition = placed["table"]["newspaper"]["open"].to_string();
        assert!(
            edition.contains("Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it."),
            "{edition}"
        );
        app.capture("profit-edition");
        placed = app.key("Escape");
    }
    assert_eq!(placed["observation"]["cash_available"], 3);
    assert_eq!(
        wads(&placed)
            .into_iter()
            .map(|(space, owner, kind, cash, ..)| (space, owner, kind, cash))
            .collect::<Vec<_>>(),
        [(
            "havana".to_owned(),
            "Syndicate".to_owned(),
            "Guerrilla".to_owned(),
            1
        )]
    );
    let (_, told) = app.ask(&["observe", &syndicate]);
    assert_eq!(told["view"]["state"]["cash_available"], 3);
    assert_eq!(told["view"]["state"]["cash"][0]["owner"], "Syndicate");
    assert_eq!(told["view"]["state"]["cash"][0]["space"], "havana");
    let report = told["view"]["results"].as_array().unwrap().last().unwrap();
    assert!(
        report
            .to_string()
            .contains("Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it."),
        "{report}"
    );
    // The record is the last DONE item (#357), broken to the item column if it is
    // wider.
    assert_eq!(
        choice_part(&placed, "profit-record")["text"]
            .as_str()
            .unwrap()
            .replace('\n', " "),
        "Profit · Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it"
    );
    app.capture("profit-placed");

    // A restart after the commit shows the wad at rest above its holder (review A1).
    let placed_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settle();
    assert_eq!(reopened["observation"], placed["observation"]);
    assert_eq!(app.save_bytes(), placed_bytes);
    assert_eq!(
        wads(&reopened)
            .into_iter()
            .map(|(.., opacity, motion)| (opacity, motion))
            .collect::<Vec<_>>(),
        [(1.0, "resting".to_owned())]
    );
    app.capture("profit-reopened");

    // Finish ends card 20 with Construct's Eligibility; Syndicate's action is drawn in
    // the Operation + Special Activity box.
    choose_row(&mut app, "end-construct");
    let mut ended = app.settled_table();
    if !ended["table"]["newspaper"]["open"].is_null() {
        ended = app.key("Escape");
    }
    let after = &ended["observation"];
    assert_eq!(after["eligible"], json!([true, false, true, false]));
    super::card_advance::assert_card_advance_is_the_only_choice(after);
    // The finished Construct's record names Profit; no Operation is open (#756).
    assert!(after["special_activity"].is_null());
    assert_eq!(
        after["eligibility"]["card_actions"][1]["kind"],
        json!({"OperationWithSpecialActivity":
            {"operation": "Construct", "special_activity": "Profit"}})
    );
    let track = &ended["table"]["eligibility"]["track"];
    let actions = track["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2, "{actions:?}");
    assert_eq!(actions[1]["faction"], "Syndicate");
    assert_eq!(actions[1]["label"], "Construct with Profit");
    assert_eq!(actions[1]["category"], "Operation + Special Activity");
    app.capture("profit-card-20-complete");
    app.quit();
}

/// The +3 tags of Profit's Close side drawn now, by seat name: whether each is selected
/// and visible.
fn tags(view: &Value) -> Vec<(String, String, bool, bool)> {
    view["table"]["profit_tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["name"].as_str().unwrap().to_owned(),
                t["text"].as_str().unwrap().to_owned(),
                t["selected"] == true,
                t["visible"] == true,
            )
        })
        .collect()
}

/// Profit's Close side (#347), from Syndicate's played card 20 decision after Las
/// Villas (16 → 11): the switch clears the Place selection, each open Casino carries a
/// +3 tag on the map, toggled by pointer and keyboard, and the panel states the
/// outcome. Closing La Habana's Casino gives +3 (11 → 14) and takes Syndicate's
/// Control there, so Construct then refuses La Habana with the reason. A held
/// Syndicate client sees the same choices and refusals; restarts in Close mode and
/// after the commit resume exactly.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Profit's Close side and its +3 tags at 4K"]
fn native_construct_with_profit_closes_la_habana_for_resources() {
    const LA_HABANA: &str = "profit:close:la-habana:casino:1";
    const HAVANA: &str = "profit:close:havana:casino:1";
    let mut app = super::available_forces::unlaunched("construct-profit-close-", "issue-347");
    reach_syndicate_decision(&app.save);
    app.launch_size("3840x2160");
    app.settle();
    choose_row(&mut app, "syndicate:construct-profit");
    let at = app.revision();
    app.activate("space:las-villas", at);
    app.activate("popover:commit", at);
    let at = revision_of(&choose_row(&mut app, "profit"));
    app.activate("space:havana", at);
    app.activate("popover:row:profit:place:havana:syndicate:underground", at);
    app.activate("popover:commit", at);
    assert_eq!(
        app.settled_table()["observation"]["profit"]["placements"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // The switch: Close clears the Place selection and draws a +3 tag per open Casino.
    choose_row(&mut app, "profit:side:close");
    let close = app.settled_table();
    let profit = &close["observation"]["profit"];
    assert_eq!(profit["side"], "close");
    assert_eq!(profit["placements"], json!([]));
    assert_eq!(
        choice_part(&close, "profit-map-line")["text"],
        "Profit mode · choose on the map · Close for Resources"
    );
    assert_eq!(close["table"]["profit_callouts"], json!([]));
    let drawn = tags(&close);
    assert_eq!(
        drawn
            .iter()
            .map(|(name, text, selected, visible)| (
                name.as_str(),
                text.as_str(),
                *selected,
                *visible
            ))
            .collect::<Vec<_>>(),
        [
            (
                "profit-tag:profit:close:havana:casino:1",
                "Havana · Casino +3",
                false,
                true
            ),
            (
                "profit-tag:profit:close:la-habana:casino:1",
                "La Habana · Casino +3",
                false,
                true
            ),
            (
                "profit-tag:profit:close:pinar-del-rio:casino:1",
                "Pinar del Río · Casino +3",
                false,
                true
            ),
        ]
    );
    // The tags stay where they are drawn a frame later.
    let again = app.advance(1);
    assert_eq!(
        close["table"]["profit_tags"], again["table"]["profit_tags"],
        "the settled tags moved"
    );
    app.capture("profit-close-mode");

    // A click on La Habana's tag selects it; the panel lists it and the outcome.
    let at = app.revision();
    app.activate(&format!("profit-tag:{LA_HABANA}"), at);
    let selected = app.settled_table();
    assert_eq!(selected["observation"]["revision"], at + 1);
    assert!(
        tags(&selected)
            .iter()
            .any(|(name, _, chosen, _)| name == &format!("profit-tag:{LA_HABANA}") && *chosen)
    );
    assert_eq!(
        choice_part(&selected, &format!("option:{LA_HABANA}-label"))["text"],
        "La Habana · close the Casino · +3 ×"
    );
    // One ON COMMIT item per effect, in the authority's words (#358).
    for (n, item) in [
        "Syndicate Resources 11 → 14",
        "Open Casinos 3 → 2",
        "La Habana: Syndicate Control → none",
        "Syndicate margin -19 → -16",
    ]
    .into_iter()
    .enumerate()
    {
        let part = choice_part(&selected, &format!("profit-outcome:{}", n + 1));
        assert_eq!(part["text"], item);
        assert_eq!(part["line_kind"], "on-commit-result");
    }
    assert_eq!(
        choice_part(&selected, "profit-sides")["text"]
            .as_str()
            .unwrap()
            .replace('\n', " "),
        "Profit takes one side or the other, not both (R 4.5.1). Construct resumes when Profit is done."
    );
    app.capture("profit-close-selected");

    // By keyboard, Havana's tag toggles on and off again.
    app.press_by_keyboard(&format!("profit-tag:{HAVANA}"));
    let toggled = app.settled_table();
    assert_eq!(
        toggled["observation"]["profit"]["closings"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    app.press_by_keyboard(&format!("profit-tag:{HAVANA}"));
    let back = app.settled_table();
    assert_eq!(
        back["observation"]["profit"]["closings"],
        selected["observation"]["profit"]["closings"]
    );

    // A same-build restart in Close mode resumes the selection exactly.
    let bytes = app.save_bytes();
    let before = back["observation"].clone();
    app.quit();
    app.launch_size("3840x2160");
    let resumed = app.settle();
    assert_eq!(resumed["observation"], before);
    assert_eq!(app.save_bytes(), bytes);
    assert_eq!(tags(&resumed).len(), 3);

    // Held clients: a wrong seat and an absent Casino change nothing; the held
    // Syndicate commits.
    let government = app.seat_agent(GOVERNMENT, "government");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let wrong = app.decide(&government, "profit:commit", "refused");
    assert!(
        wrong.to_string().contains("current decision owner"),
        "{wrong}"
    );
    let absent = app.decide(&syndicate, "profit:close:la-habana:casino:2", "refused");
    assert!(absent.to_string().contains("Stale or unknown"), "{absent}");
    assert_eq!(app.save_bytes(), bytes);
    let (_, told) = app.ask(&["observe", &syndicate]);
    let commit = told["view"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"].as_str().unwrap().ends_with(":profit:commit"))
        .unwrap()
        .clone();
    assert_eq!(commit["label"], "Profit · Close 1 Casino (+3)");
    app.decide(&syndicate, "profit:commit", "applied");
    let mut closed = app.settled_table();
    if !closed["table"]["newspaper"]["open"].is_null() {
        let edition = closed["table"]["newspaper"]["open"].to_string();
        assert!(
            edition.contains("La Habana: 1 open Casino closed."),
            "{edition}"
        );
        app.capture("profit-close-edition");
        closed = app.key("Escape");
    }
    assert_eq!(closed["observation"]["resources"][3], 14);
    assert_eq!(casinos(&closed, "la-habana"), (0, 1));
    assert_eq!(
        choice_part(&closed, "profit-record")["text"],
        "Profit · La Habana: 1 open Casino closed"
    );
    assert_eq!(tags(&closed), vec![]);
    app.capture("profit-closed");
    // Construct resumes and refuses La Habana, with the reason shown at the table.
    super::space_reason::hover(
        &mut app,
        "la-habana",
        "not-involved",
        Some("Needs Government or Syndicate Control (R 3.3.5)."),
        "profit-closed-la-habana-refused",
    );
    let closed = app.settled_table();

    let bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settle();
    assert_eq!(reopened["observation"], closed["observation"]);
    assert_eq!(app.save_bytes(), bytes);

    choose_row(&mut app, "end-construct");
    let mut ended = app.settled_table();
    if !ended["table"]["newspaper"]["open"].is_null() {
        ended = app.key("Escape");
    }
    assert_eq!(
        ended["observation"]["eligible"],
        json!([true, false, true, false])
    );
    super::card_advance::assert_card_advance_is_the_only_choice(&ended["observation"]);
    // The finished Construct's record names Profit; no Operation is open (#756).
    assert!(ended["observation"]["special_activity"].is_null());
    assert_eq!(
        ended["observation"]["eligibility"]["card_actions"][1]["kind"],
        json!({"OperationWithSpecialActivity":
            {"operation": "Construct", "special_activity": "Profit"}})
    );
    let track = &ended["table"]["eligibility"]["track"];
    let actions = track["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2, "{actions:?}");
    assert_eq!(actions[1]["faction"], "Syndicate");
    assert_eq!(actions[1]["label"], "Construct with Profit");
    assert_eq!(actions[1]["category"], "Operation + Special Activity");
    // The held Syndicate client is told the human turns the card; nobody owns a decision.
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let (_, told) = app.ask(&["observe", &syndicate]);
    assert_eq!(told["view"]["decision"]["stands"], "card");
    assert_eq!(told["view"]["decision"]["yours"], false);
    assert!(told["view"]["choices"].as_array().unwrap().is_empty());
    app.capture("profit-close-card-20-complete");
    app.quit();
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

/// The open popover against a section of its layout record
/// (`art/atlas/atlas-popover.layout.json`) at 3840 × 2160 (the reference × 1.6875):
/// each recorded part within 2 px, relative to the card or to the chosen row, on the
/// edges its group names. Returns the measured parts for the evidence.
pub(super) fn matches_popover_record(view: &Value, section: &str) -> Vec<Value> {
    let record: Value =
        serde_json::from_str(include_str!("../../art/atlas/atlas-popover.layout.json")).unwrap();
    let s = (3840f64 / 1920.).min(2160. / 1280.);
    let popover = &view["table"]["popover"];
    let parts = popover["parts"].as_array().unwrap();
    let bounds = |name: &str| {
        let found: Vec<_> = parts.iter().filter(|p| p["part"] == name).collect();
        assert_eq!(found.len(), 1, "one {name}: {parts:?}");
        rect_of(&found[0]["bounds"])
    };
    let card = rect_of(&popover["bounds"]);
    let row = bounds("popover-row-chosen");
    let mut measured = vec![];
    for (origin, at) in [("card", card), ("row", row)] {
        for (group, edges) in [
            ("parts", &[0, 1, 2, 3][..]),
            ("stretched", &[0, 1, 2][..]),
            ("text", &[0, 1][..]),
            ("column", &[0, 2][..]),
            ("column_text", &[0][..]),
        ] {
            let Some(recorded) = record[section][origin][group].as_object() else {
                continue;
            };
            for (name, r) in recorded {
                let r: Vec<f64> = r
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_f64().unwrap() * s)
                    .collect();
                let expected = [
                    at[0] + r[0],
                    at[1] + r[1],
                    at[0] + r[0] + r[2],
                    at[1] + r[1] + r[3],
                ];
                let native = if name == "popover-card" {
                    card
                } else {
                    bounds(name)
                };
                measured.push(
                    json!({"part": name, "native": native, "layout": expected, "edges": edges}),
                );
                for &edge in edges {
                    assert!(
                        (native[edge] - expected[edge]).abs() <= 2.,
                        "{section} {name} edge {edge}: native {native:?} differs from layout {expected:?} by more than 2 px"
                    );
                }
            }
        }
    }
    measured
}

/// #362, D · Ruled headings in a space popover, at the #349 photographs' position
/// (played: the Havana tie, The Twelve's return, then Construct). La Habana's chosen
/// row lists the authority's items under ON COMMIT beside the dashed rule in
/// Syndicate's colour, above **Pay 5 · Place 1 closed Casino**, with the Control
/// explanation as a grey italic rule note. The popover matches the frame "A-P8 La
/// Habana Construct, ON COMMIT (#362)" of `atlas-popover.figcraft` within 2 px.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; a space popover's ON COMMIT list at 4K"]
fn native_la_habana_s_construct_popover_lists_its_results_on_commit() {
    const SYNDICATE_RGB: [u8; 3] = [65, 117, 87];
    let mut app = super::available_forces::unlaunched("popover-on-commit-", "issue-362");
    reach_syndicate_decision(&app.save);
    app.launch_size("3840x2160");
    let at = revision_of(&choose_row(&mut app, "syndicate:construct"));
    let open = app.activate("space:la-habana", at);
    let popover = &open["table"]["popover"];
    assert_eq!(popover["space"], "la-habana", "{popover}");

    // The seat: the authority's items, and each drawn line's kind.
    let items = [
        "Syndicate Resources 16 → 11",
        "La Habana: 1 closed Syndicate Casino placed",
        "Syndicate Casinos Available 7 → 6",
        "Syndicate 3 → 3 (margin -14 → -19)",
    ];
    let listed = open["table"]["result_lists"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["part"] == "popover-results-label:on-commit")
        .unwrap_or_else(|| panic!("{}", open["table"]["result_lists"]))
        .clone();
    assert_eq!(
        listed,
        json!({"part": "popover-results-label:on-commit", "kind": "on-commit-result", "heading": "ON COMMIT", "items": items})
    );
    let parts = popover["parts"].as_array().unwrap();
    let part = |name: &str| {
        parts
            .iter()
            .find(|p| p["part"] == name)
            .unwrap_or_else(|| panic!("no {name}: {parts:?}"))
            .clone()
    };
    for (n, item) in items.iter().enumerate() {
        let drawn = part(&format!("popover-result:on-commit:{n}"));
        assert_eq!(drawn["line_kind"], "on-commit-result");
        assert_eq!(drawn["text"].as_str().unwrap().replace('\n', " "), *item);
    }
    let note = part("popover-note:0");
    assert_eq!(note["line_kind"], "rule-note");
    assert_eq!(
        note["text"],
        "Control stays as it is: a closed Casino counts for neither Control nor Syndicate's open Casinos until it opens (R 1.4.4, 1.7)."
    );
    assert_eq!(part("popover-results-label:on-commit")["text"], "ON COMMIT");
    // The list, then the note, then the button.
    let bounds = |name: &str| rect_of(&part(name)["bounds"]);
    assert!(
        bounds("popover-results-label:on-commit")[3] <= bounds("popover-result:on-commit:0")[1]
    );
    assert!(bounds("popover-result:on-commit:3")[3] <= bounds("popover-note:0")[1]);
    let last_note = parts
        .iter()
        .filter(|p| p["part"].as_str().unwrap().starts_with("popover-note:"))
        .map(|p| rect_of(&p["bounds"])[3])
        .fold(0., f64::max);
    assert!(last_note <= bounds("popover-commit")[1]);
    let chosen = popover["card"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["chosen"] == true)
        .unwrap()
        .clone();
    assert_eq!(chosen["button"], "Pay 5 · Place 1 closed Casino");
    app.capture("la-habana-construct-popover");
    fs::write(
        app.root.join("la-habana-construct-popover.json"),
        serde_json::to_vec_pretty(popover).unwrap(),
    )
    .unwrap();

    // The frame: each recorded part within 2 px at 3840 × 2160.
    let measured = matches_popover_record(&open, "construct");
    let s = (3840f64 / 1920.).min(2160. / 1280.);
    assert!(measured.len() > 10, "{measured:?}");
    // ON COMMIT's rule in Syndicate's colour: one run per dash of a 7-reference-px
    // period.
    let rule = bounds("popover-results-rule:on-commit");
    let dashes = rule_runs(&app, "la-habana-construct-popover", rule, SYNDICATE_RGB);
    let periods = (rule[3] - rule[1]) / (7. * s);
    assert!(
        (dashes as f64 - periods).abs() <= 1.,
        "{dashes} dashes in {periods} periods"
    );
    fs::write(
        app.root.join("popover-on-commit-bounds.json"),
        serde_json::to_vec_pretty(&measured).unwrap(),
    )
    .unwrap();
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; an open space popover keeps the score tooltips closed at 4K"]
fn native_an_open_space_popover_keeps_every_score_tooltip_closed() {
    let mut app = super::available_forces::unlaunched("tooltip-clash-", "issue-354");
    reach_syndicate_decision(&app.save);
    app.launch_size("3840x2160");
    let decision = app.settle();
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
    let closed = app.settle();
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
