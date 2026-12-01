use super::*;

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; checks the dispatch through native seat changes"]
fn native_dispatch_follows_the_first_claim_and_last_take_back() {
    use faction_seats::GOVERNMENT;

    const WRITE: &str = "proclamation:write";
    let mut app = super::available_forces::start("dispatch-seats-", "issue-266", "1920x1080");
    let revision = app.revision();
    let controls = |view: &Value| {
        view["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|control| control["name"] == WRITE)
    };
    let opening = app.observe();
    assert_eq!(opening["table"]["proclamations"]["documents"], json!([]));
    app.capture("01-all-human");
    assert!(!controls(&opening));
    assert!(app.key("KeyP")["table"]["proclamation_composer"].is_null());
    app.request(
        json!({"op":"activate","revision":revision,"component":WRITE}),
        false,
    );

    app.key(GOVERNMENT);
    let waiting = app.table();
    app.capture("02-awaiting-claim");
    assert!(!controls(&waiting));
    assert!(app.key("KeyP")["table"]["proclamation_composer"].is_null());
    app.request(
        json!({"op":"activate","revision":revision,"component":WRITE}),
        false,
    );

    let (code, joined) = app.ask(&["join", "government"]);
    assert_eq!((code, &joined["status"]), (0, &json!("joined")));
    let mixed = app.table();
    app.capture("03-first-agent-claim");
    assert!(controls(&mixed));
    assert_eq!(mixed["observation"], opening["observation"]);
    assert_eq!(mixed["table"]["proclamations"]["documents"], json!([]));
    let tab = mixed["table"]["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|control| control["name"] == WRITE)
        .unwrap();
    let [x, y]: [f64; 2] = serde_json::from_value(tab["position"].clone()).unwrap();
    assert!((x - 148.5).abs() <= 1. && (y - 521.7).abs() <= 1.);
    for (component, title) in [("aid", "Aid"), ("us-alliance", "US Alliance")] {
        let hover = app.point(component);
        assert_eq!(hover["table"]["top"]["title"], title);
        let plate = rect_of(&hover["table"]["top"]["bounds"]);
        assert!(plate[3] < 497., "{component} overlaps the selected tab");
        for line in hover["table"]["top_text"].as_array().unwrap() {
            let text = rect_of(&line["bounds"]);
            assert!(text[0] >= plate[0] && text[1] >= plate[1]);
            assert!(text[2] <= plate[2] && text[3] <= plate[3]);
        }
        app.capture(&format!("dispatch-with-{component}"));
    }
    app.activate(WRITE, revision);
    assert_eq!(
        app.table()["table"]["proclamation_composer"]["author"],
        "M26"
    );
    app.key("Escape");

    app.press_by_keyboard(WRITE);
    assert_eq!(
        app.table()["table"]["proclamation_composer"]["author"],
        "M26"
    );
    app.key("Escape");
    let opened = app.key("KeyP");
    assert_eq!(opened["table"]["proclamation_composer"]["author"], "M26");
    type_text(&mut app, revision, "Can we come to terms?");
    let before = app.save_bytes();
    app.key(GOVERNMENT);
    let taken_back = app.table();
    assert!(!controls(&taken_back));
    app.activate("proclamation:publish", revision);
    let refused = app.table();
    assert_eq!(
        refused["table"]["proclamation_composer"]["draft"],
        "Can we come to terms?"
    );
    assert!(refused["table"]["proclamation_composer"]["refusal"].is_string());
    assert_eq!(refused["table"]["proclamations"]["documents"], json!([]));
    assert_eq!(app.save_bytes(), before);
    app.capture("04-last-agent-taken-back");
    app.key("Escape");
    assert!(app.key("KeyP")["table"]["proclamation_composer"].is_null());
    app.request(
        json!({"op":"activate","revision":revision,"component":WRITE}),
        false,
    );
    let _replacement = app.seat_agent(GOVERNMENT, "government");
    let reopened = app.key("KeyP");
    assert_eq!(
        reopened["table"]["proclamation_composer"]["draft"],
        "Can we come to terms?"
    );
    app.activate("proclamation:publish", revision);
    let all_human = app.key(GOVERNMENT);
    assert!(!controls(&all_human));
    app.activate("proclamations", revision);
    let archived = app.table();
    assert_eq!(archived["table"]["proclamations"]["open"], 1);
    assert_eq!(
        archived["table"]["proclamations"]["documents"][0]["text"],
        "Can we come to terms?"
    );
    assert_eq!(archived["observation"], opening["observation"]);
    app.capture("05-archive-after-take-back");
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; drives the native proclamation composer"]
fn native_human_composes_a_proclamation_for_the_selected_faction() {
    let mut app = super::available_forces::start("broadsheet-compose-", "issue-230", "3840x2160");
    let _government = app.seat_agent(faction_seats::GOVERNMENT, "government");
    let pending = app.table()["observation"].clone();
    let revision = pending["revision"].as_u64().unwrap();
    app.activate("proclamation:write", revision);
    let open = app.table();
    assert_eq!(open["table"]["proclamation_composer"]["author"], "M26");
    assert_eq!(open["table"]["proclamation_composer"]["limit"], 400);
    assert_eq!(open["table"]["proclamation_composer"]["spent"], false);
    app.activate("proclamation:author:syndicate", revision);
    let chosen = app.table();
    assert_eq!(
        chosen["table"]["proclamation_composer"]["author"],
        "Syndicate"
    );
    assert_eq!(chosen["observation"], pending);
    app.key("Escape");
    assert_eq!(app.table()["observation"], pending);
    app.choose("pass");
    assert_ne!(app.revision(), revision);
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; checks human publication and the real faction client"]
fn native_human_publication_preserves_the_pending_havana_request() {
    use super::{
        construct::choose_row, construct_transfers::prepare_underfunded_handoff, faction_seats,
    };
    use faction_seats::{DIRECTORIO, SYNDICATE};

    let mut app = super::available_forces::unlaunched("havana-compose-", "issue-230");
    prepare_underfunded_handoff(&app.save);
    app.launch_as_is("3840x2160");
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    choose_row(&mut app, "syndicate:limited-operation");
    choose_row(&mut app, "transfer");
    app.choose("ask:1:2");
    let pending = app.table()["observation"].clone();
    assert_eq!(pending["owner"], "M26");
    assert_eq!(pending["resources"], json!([11, 4, 5, 3]));
    let revision = app.revision();
    let before = app.save_bytes();

    app.press_by_keyboard("proclamation:write");
    app.activate("proclamation:author:syndicate", revision);
    const WORDS: &str = "26July, the doors of the Havana Casino are chained. Two of your Resources will put five in our hands and let the house reopen. In return, when you ask for a contribution on a later card, we will hear you first. Our word is public. Government can read it, and so can Directorio. Give 1 if two is too dear, or give nothing. Either way, when the lights come on, Havana will remember who brought the key.";
    assert_eq!(WORDS.chars().count(), 400);
    type_text(&mut app, revision, WORDS);
    let full = app.table()["table"]["proclamation_composer"].clone();
    assert_eq!(full["draft"], WORDS);
    assert_eq!(full["count"], 400);
    assert_eq!(
        part(&full, "plate")["bounds"],
        json!([760., 378., 3080., 1778.])
    );
    assert_eq!(
        part(&full, "field")["bounds"],
        json!([1092., 926., 2943., 1464.])
    );
    let height = part(&full, "draft")["text_size"][1].as_f64().unwrap();
    assert!(
        (400. ..=505.).contains(&height),
        "wrapped draft height {height}"
    );
    app.capture("400-character-syndicate-broadsheet");

    // One additional keystroke is visible, then the normal Publish button refuses.
    type_text(&mut app, revision, "!");
    app.activate("proclamation:publish", revision);
    let refused = app.table()["table"]["proclamation_composer"].clone();
    assert_eq!(refused["draft"], format!("{WORDS}!"));
    assert_eq!(refused["count"], 401);
    assert!(refused["refusal"].as_str().unwrap().contains("400"));
    assert!(!refused["spent"].as_bool().unwrap());
    assert_eq!(app.save_bytes(), before);
    app.capture("401-character-refusal-retains-draft");

    app.key("Backspace");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    app.activate("proclamation:publish", revision);
    let refused = app.table()["table"]["proclamation_composer"].clone();
    assert_eq!(refused["draft"], WORDS);
    assert!(
        refused["refusal"]
            .as_str()
            .unwrap()
            .contains("another seat")
    );
    assert_eq!(app.save_bytes(), before);
    app.capture("held-faction-refusal-retains-draft");

    app.key(SYNDICATE);
    let (code, ended) = app.ask(&["observe", &syndicate]);
    assert_eq!((code, &ended["status"]), (0, &json!("closed")));
    // The original words were edited and corrected by the native field, then published
    // by keyboard from its explicit control.
    app.key("Tab");
    app.key("Tab");
    app.request(
        json!({
            "op":"key", "key":"Enter", "focused":"proclamation:publish", "revision":revision
        }),
        true,
    );
    let published = app.observe();
    assert!(published["table"]["proclamation_composer"].is_null());
    assert_eq!(published["observation"], pending);
    let reader = &published["table"]["proclamations"];
    assert_eq!(reader["open"], Value::Null);
    assert_eq!(reader["unread"], 0);
    assert_eq!(reader["documents"][0]["read"], true);
    assert_eq!(
        std::fs::read(unfolded_record_replacement::previous_path(&app.save)).unwrap(),
        before
    );
    let (code, seen) = app.ask(&["observe", &directorio]);
    assert_eq!(code, 0, "{seen}");
    assert_eq!(
        seen["view"]["proclamations"]["published"],
        json!([{"author":"Syndicate", "card":18, "text":WORDS}])
    );
    std::fs::write(
        app.root.join("directorio-refreshed.json"),
        serde_json::to_vec_pretty(&seen).unwrap(),
    )
    .unwrap();

    // A second takeover cannot restore the author allowance. Attempting another native
    // publication leaves the new draft and the first record intact.
    let _replacement = app.seat_agent(SYNDICATE, "syndicate");
    app.key(SYNDICATE);
    app.activate("proclamation:write", revision);
    app.activate("proclamation:author:syndicate", revision);
    assert_eq!(app.table()["table"]["proclamation_composer"]["spent"], true);
    type_text(&mut app, revision, "Keep  this record.\n");
    let saved = app.save_bytes();
    app.activate("proclamation:publish", revision);
    let duplicate = app.table()["table"]["proclamation_composer"].clone();
    assert_eq!(duplicate["draft"], "Keep  this record.\n");
    assert!(
        duplicate["refusal"]
            .as_str()
            .unwrap()
            .contains("already published")
    );
    assert_eq!(app.save_bytes(), saved);
    app.capture("spent-faction-retains-new-draft");

    app.activate("proclamation:compose:return", revision);
    assert_eq!(app.table()["observation"], pending);
    app.choose("authorize:2");
    let funded = app.table()["observation"].clone();
    assert!(funded["transfer"].is_null());
    assert_eq!(funded["resources"], json!([11, 2, 5, 5]));
    let havana = funded["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == "havana")
        .unwrap();
    assert!(havana["pieces"].as_array().unwrap().iter().any(|piece| {
        piece["faction"] == "Syndicate" && piece["kind"] == "Casino" && piece["state"] == "Closed"
    }));
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["table"]["proclamations"], *reader);
    app.quit();
}

fn part<'a>(view: &'a Value, name: &str) -> &'a Value {
    view["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == name)
        .unwrap()
}

/// Types `text` in one connection of its own, a driver this harness does not settle:
/// the next read sends its request (#314).
pub(super) fn type_text(app: &mut Native, revision: u64, text: &str) {
    app.outside(super::Again::OtherDriver);
    let requests = text.chars().map(|character| {
        let key = match character {
            ' ' => "Space".into(),
            '\n' => "Enter".into(),
            printable => printable.to_string(),
        };
        json!({"op":"key", "key":key, "focused":"proclamation:field", "revision":revision})
            .to_string()
    });
    let output = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
        .args(["seat", "--brief", app.socket.to_str().unwrap()])
        .args(requests)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "typing failed: {}\n{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
}
