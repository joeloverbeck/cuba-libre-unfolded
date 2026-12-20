//! #547: Infiltrate through the native table and the faction seat.
use super::{
    construct::choose_row,
    faction_seats::M26,
    map_keys::{press, tab_to},
    *,
};

/// Hovers one space per distinct tag reason in `view`'s open selection, so each is
/// checked to fit its one-line row, and returns each reason with the space hovered
/// (#548's retrospective: "Needs an Underground 26July Guerrilla here or adjacent."
/// wrapped). The in-process discovery check does not reach every selection, such as
/// Infiltrate opened after a March move.
fn hover_each_reason(
    app: &mut Native,
    view: &Value,
    prefix: &str,
) -> std::collections::BTreeMap<String, String> {
    let mut reasons = std::collections::BTreeMap::new();
    for entry in view["observation"]["space_reasons"].as_array().unwrap() {
        let reason = entry["reason"].as_str().unwrap().to_owned();
        reasons
            .entry(reason)
            .or_insert(entry["space"].as_str().unwrap().to_owned());
    }
    for (reason, space) in &reasons {
        let state = view["table"]["map_targets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|target| target["space"] == space.as_str())
            .unwrap()["state"]
            .as_str()
            .unwrap()
            .to_owned();
        let name = format!("{prefix}-{space}");
        space_reason::hover(app, space, &state, Some(reason), &name);
    }
    reasons
}

fn funded_open_operation(app: &Native, operation: &str) {
    let mut play = cuba_libre_unfolded::save::Session::create_seeded(&app.save, SEED).unwrap();
    for action in [operation, "transfer", "ask:3:1", "authorize:1"] {
        let seen = play.observe();
        let choice = seen
            .choices
            .iter()
            .find(|choice| choice.action() == action)
            .unwrap();
        play.submit(choice.owner, seen.revision, &choice.id)
            .unwrap();
    }
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_infiltrate_before_rally_reopens_the_target_and_owed_space() {
    let mut app = available_forces::unlaunched("infiltrate-rally-", "issue-547");
    funded_open_operation(&app, "rally");
    app.launch_size("3840x2160");
    app.settle();
    choose_row(&mut app, "infiltrate");
    let selection = app.settled_table();
    assert_eq!(selection["observation"]["infiltrate_open"], true);
    let reasons = hover_each_reason(&mut app, &selection, "infiltrate-tag");
    assert!(
        reasons.contains_key("No Underground 26July nearby"),
        "{reasons:?}"
    );
    let actions = selection["observation"]["choices"].as_array().unwrap();
    assert!(actions.iter().any(|choice| {
        choice["id"]
            .as_str()
            .unwrap()
            .ends_with(":infiltrate:santiago:replace")
    }));
    assert!(!actions.iter().any(|choice| {
        choice["id"]
            .as_str()
            .unwrap()
            .ends_with(":infiltrate:las-villas:remove")
    }));
    let revision = app.revision();
    app.activate("space:santiago", revision);
    app.activate("popover:row:infiltrate:santiago:replace", revision);
    app.capture("santiago-infiltrate-preview");
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], selection["observation"]);
    let result = app.pick("santiago", "infiltrate:santiago:replace");
    assert_eq!(result["observation"]["infiltrate_open"], false);
    let counts = result["table"]["counts"].as_array().unwrap();
    assert!(counts.iter().any(
        |count| count["name"] == "count:santiago M26 Guerrilla Underground" && count["text"] == "3"
    ));
    assert!(
        !counts
            .iter()
            .any(|count| count["name"] == "count:santiago Government Police Ordinary")
    );
    assert_eq!(result["observation"]["owner"], "M26");
    let owed = result["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|choice| {
            choice["id"]
                .as_str()
                .unwrap()
                .ends_with(":paid-rally:finish")
        })
        .unwrap();
    assert_eq!(owed["supported"], false);
    app.capture("santiago-infiltrate-rally-owed");
    app.pick("oriente", "paid-rally:oriente:place:1");
    choose_row(&mut app, "paid-rally:finish");
    let directorio = app.settled_table();
    assert_eq!(directorio["observation"]["owner"], "Directorio");
    assert_eq!(
        directorio["observation"]["eligibility"]["m26_box"],
        "OperationWithSpecialActivity"
    );
    assert!(
        directorio["observation"]["next"]["options"]
            .as_array()
            .unwrap()
            .iter()
            .any(|option| option == "Event")
    );
    app.capture("rally-infiltrate-directorio-offer");
    choose_row(&mut app, "event:shaded");
    assert_eq!(app.table()["observation"]["executing"], "Directorio");
    app.quit();
}

fn assert_march_panel(view: &Value, actions: &[&str]) {
    let parts = view["table"]["choice_parts"].as_array().unwrap();
    let instruction = choice_part(view, "march instruction");
    for action in actions {
        let choice = view["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|choice| choice["id"].as_str().unwrap().split_once(':').unwrap().1 == *action)
            .unwrap();
        let label = choice_part(view, &format!("option:{action}-label"));
        assert_eq!(
            label["text"]
                .as_str()
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>(),
            choice["label"]
                .as_str()
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>(),
            "drawn March label for {action}"
        );
        assert!(
            label["bounds"][1].as_f64().unwrap() >= instruction["bounds"][3].as_f64().unwrap(),
            "March instruction overlaps {action}"
        );
    }
    assert!(
        parts
            .iter()
            .all(|part| !part["part"].as_str().unwrap().starts_with("section:")),
        "an active March has no opening menu headings"
    );
}

fn assert_caption_fits(caption: &Value, control: &Value) {
    let ink: [f64; 4] = serde_json::from_value(caption["ink"].clone())
        .unwrap_or_else(|_| panic!("missing glyph bounds: {caption}"));
    let bounds: [f64; 4] = serde_json::from_value(control["bounds"].clone()).unwrap();
    assert!(
        ink[0] >= bounds[0] && ink[1] >= bounds[1] && ink[2] <= bounds[2] && ink[3] <= bounds[3],
        "caption {} ink {ink:?} exceeds {} bounds {bounds:?}",
        caption["text"],
        control["part"]
    );
}

fn assert_human_march_panel(view: &Value, actions: &[&str]) {
    assert_march_panel(view, actions);
    let mut bottom = choice_part(view, "march instruction")["bounds"][3]
        .as_f64()
        .unwrap();
    for action in actions {
        let name = format!("option:{action}");
        let row = choice_part(view, &name);
        assert_caption_fits(choice_part(view, &format!("{name}-label")), row);
        let top = row["bounds"][1].as_f64().unwrap();
        assert!(
            bottom <= top,
            "{action} at {top} overlaps the preceding content ending at {bottom}"
        );
        bottom = row["bounds"][3].as_f64().unwrap();
    }
    let commit = choice_part(view, "choice-commit");
    let top = commit["bounds"][1].as_f64().unwrap();
    assert!(
        bottom <= top,
        "the March confirmation at {top} overlaps the last option ending at {bottom}"
    );
    assert_caption_fits(choice_part(view, "choice-commit-label"), commit);
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_human_march_captions_fit_through_infiltrate() {
    const OPEN: &[&str] = &[
        "transfer",
        "remove",
        "march:finish",
        "infiltrate",
        "back-to-choice",
    ];
    const SELECTING: &[&str] = &[
        "transfer",
        "remove",
        "march:cancel-selection",
        "back-to-choice",
    ];
    const PLANNED: &[&str] = &[
        "transfer",
        "remove",
        "march:finish",
        "infiltrate",
        "march:resolve-plan",
        "march:undo:0",
        "back-to-choice",
    ];
    let mut app = available_forces::unlaunched("human-march-captions-", "retro-547");
    funded_open_operation(&app, "march");
    app.launch_size("3840x2160");
    assert_human_march_panel(&app.settled_table(), OPEN);
    let destination = app.pick("oriente", "march:origin:oriente");
    assert_human_march_panel(&destination, SELECTING);
    let quantity = app.pick("camaguey-province", "march:destination:camaguey-province");
    assert_human_march_panel(&quantity, SELECTING);

    let revision = app.revision();
    app.activate("space:camaguey-province", revision);
    let group = app.activate("popover:row:march:group:1:0", revision);
    let parts = group["table"]["popover"]["parts"].as_array().unwrap();
    let part = |name| {
        parts
            .iter()
            .find(|part| part["part"] == name)
            .unwrap_or_else(|| panic!("missing popover part {name}"))
    };
    let caption = part("popover-commit-label");
    assert_caption_fits(caption, part("popover-commit"));
    assert_eq!(caption["text"], "Plan move");
    app.capture("march-group-caption");

    let planned = app.activate("popover:commit", revision);
    assert_human_march_panel(&planned, PLANNED);
    let revision = app.revision();
    let pinned = app.activate("option:march:undo:0", revision);
    assert_human_march_panel(&pinned, PLANNED);
    assert_eq!(
        choice_part(&pinned, "choice-commit-label")["text"],
        "Remove plan"
    );
    app.capture("march-planned-caption");
    app.key("Escape");

    app.pick("santiago", "march:origin:santiago");
    app.pick("sierra-maestra", "march:destination:sierra-maestra");
    let two_plans = app.pick("sierra-maestra", "march:group:2:0");
    assert_human_march_panel(
        &two_plans,
        &[
            "march:finish",
            "transfer",
            "remove",
            "infiltrate",
            "march:resolve-plan",
            "march:undo:0",
            "march:undo:1",
            "back-to-choice",
        ],
    );
    let single_plan = choose_row(&mut app, "march:undo:1");
    assert_human_march_panel(&single_plan, PLANNED);

    let revision = app.revision();
    let confirmed_move = app.activate("option:march:resolve-plan", revision);
    assert_human_march_panel(&confirmed_move, PLANNED);
    let moved = app.choose("march:resolve-plan");
    assert_human_march_panel(
        &moved,
        &["transfer", "remove", "march:finish", "infiltrate"],
    );
    choose_row(&mut app, "infiltrate");
    let infiltrated = app.pick("las-villas", "infiltrate:las-villas:remove");
    assert_human_march_panel(&infiltrated, &["transfer", "remove", "march:finish"]);
    assert_eq!(infiltrated["observation"]["special_activity"], "Infiltrate");
    let finished = choose_row(&mut app, "march:finish");
    assert_eq!(finished["observation"]["owner"], "Directorio");
    assert!(
        finished["observation"]["next"]["options"]
            .as_array()
            .unwrap()
            .iter()
            .any(|option| option == "Event")
    );
    app.quit();
}

#[test]
#[ignore = "requires admitted card faces and Vulkan"]
fn native_faction_seat_infiltrates_after_march_opens_las_villas() {
    let mut app = available_forces::unlaunched("infiltrate-march-", "issue-547");
    funded_open_operation(&app, "march");
    app.launch_size("3840x2160");
    let opening = app.settled_table();
    assert_march_panel(
        &opening,
        &[
            "transfer",
            "remove",
            "march:finish",
            "infiltrate",
            "back-to-choice",
        ],
    );
    app.capture("march-opening-panel");
    let mut player = app.seat_agent(M26, "26july");
    for action in [
        "march:origin:oriente",
        "march:destination:camaguey-province",
        "march:group:1:0",
        "march:resolve-plan",
        "infiltrate",
        "infiltrate:las-villas:remove",
    ] {
        app.decide(&player, action, "applied");
        let settled = app.settle_for_agents();
        if action == "infiltrate" {
            // Opened after a March move, which the in-process check does not reach.
            let reasons = hover_each_reason(&mut app, &settled, "march-infiltrate-tag");
            assert!(
                reasons.contains_key("No Underground 26July nearby"),
                "{reasons:?}"
            );
        }
        if action == "march:group:1:0" {
            assert_march_panel(
                &settled,
                &[
                    "march:finish",
                    "march:resolve-plan",
                    "infiltrate",
                    "march:undo:0",
                ],
            );
            let revision = app.revision();
            let human = app.activate("seat-strip:take-back", revision);
            let row = choice_part(&human, "option:march:undo:0");
            let label = choice_part(&human, "option:march:undo:0-label");
            let back = choice_part(&human, "option:back-to-choice");
            let bottom = row["bounds"][3].as_f64().unwrap();
            assert!(
                label["ink"][2].as_f64().unwrap() <= row["bounds"][2].as_f64().unwrap()
                    && label["ink"][3].as_f64().unwrap() <= bottom,
                "the full Remove plan label must fit in its row"
            );
            assert!(
                bottom < back["bounds"][1].as_f64().unwrap(),
                "Back to the action choice must start below the plan row"
            );
            tab_to(&mut app, "option:march:undo:0");
            press(&mut app, "Enter", "option:march:undo:0");
            let pinned = app.settled_table();
            assert_eq!(
                choice_part(&pinned, "choice-commit-label")["text"],
                "Remove plan"
            );
            app.capture("march-planned-group");
            app.key("Escape");
            player = app.seat_agent(M26, "26july");
        }
    }
    let continued = app.table();
    assert_eq!(continued["observation"]["special_activity"], "Infiltrate");
    assert!(
        continued["table"]["counts"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |count| count["name"] == "count:las-villas Government Troops Ordinary"
                    && count["text"] == "2"
            )
    );
    app.capture("march-infiltrate-las-villas");
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settled_table();
    assert_eq!(reopened["observation"], continued["observation"]);
    let player = app.seat_agent(M26, "26july");
    app.decide(&player, "march:finish", "applied");
    let offer = app.settle_for_agents();
    assert_eq!(offer["observation"]["owner"], "Directorio");
    assert_eq!(
        offer["observation"]["eligibility"]["m26_box"],
        "OperationWithSpecialActivity"
    );
    assert!(
        offer["observation"]["next"]["options"]
            .as_array()
            .unwrap()
            .iter()
            .any(|option| option == "Limited Operation")
    );
    app.capture("march-infiltrate-directorio-offer");
    app.quit();
}
