//! #547: Infiltrate through the native table and the faction seat.
use super::{construct::choose_row, *};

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

fn assert_march_panel(view: &Value, actions: &[&str]) {
    let parts = view["table"]["choice_parts"].as_array().unwrap();
    let instruction = choice_part(view, "march-map-line");
    for action in actions {
        let choice = view["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|choice| choice["id"].as_str().unwrap().split_once(':').unwrap().1 == *action)
            .unwrap();
        let label = choice_part(view, &format!("option:{action}-label"));
        let words = |text: &str| {
            let words = text.split_whitespace().map(str::to_owned);
            words.collect::<Vec<_>>()
        };
        let mut drawn = words(label["text"].as_str().unwrap());
        let mut offered = words(choice["label"].as_str().unwrap());
        if action.starts_with("march:undo:") {
            // A planned group's line names its route, and draws its pieces with their count (#816).
            let part = |part: &str| choice_part(view, &format!("option:{action}-{part}"));
            drawn.extend(words(part("destination")["text"].as_str().unwrap()));
            let label = choice["label"].as_str().unwrap();
            let [_, route, pieces] = label.split(" · ").collect::<Vec<_>>()[..] else {
                panic!("not a planned group: {label}")
            };
            offered = words(route);
            assert_eq!(
                words(part("count:1")["text"].as_str().unwrap()),
                words(pieces)[..1]
            );
            assert_eq!(part("remove")["text"], "×");
        }
        assert_eq!(drawn, offered, "drawn March label for {action}");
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
    let mut bottom = choice_part(view, "march-map-line")["bounds"][3]
        .as_f64()
        .unwrap();
    for action in actions {
        let name = format!("option:{action}");
        let row = choice_part(view, &name);
        assert_caption_fits(choice_part(view, &format!("{name}-label")), row);
        if action.starts_with("march:undo:") {
            for part in ["remove", "count:1", "destination"] {
                assert_caption_fits(choice_part(view, &format!("{name}-{part}")), row);
            }
        }
        let top = row["bounds"][1].as_f64().unwrap();
        // A plan's lines stand edge to edge, and the layout sets each on whole pixels.
        let rounding = f64::from(u8::from(action.starts_with("march:undo:")));
        assert!(
            bottom <= top + rounding,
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
        "march:undo:0",
        "transfer",
        "remove",
        "march:finish",
        "infiltrate",
        "march:resolve-plan",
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
            "march:undo:0",
            "march:undo:1",
            "march:finish",
            "transfer",
            "remove",
            "infiltrate",
            "march:resolve-plan",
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
