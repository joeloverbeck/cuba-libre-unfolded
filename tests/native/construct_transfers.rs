use super::{construct::choose_row, faction_seats, *};
use std::fs;
use unfolded_record_replacement::previous_path;

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; drives held seats and same-build reopening"]
fn native_public_proclamations_preserve_the_givers_decision() {
    use cuba_libre_unfolded::save::Session;
    use faction_seats::{DIRECTORIO, GOVERNMENT, M26, SYNDICATE, seat};
    use std::time::{Duration, Instant};

    let mut app = super::available_forces::unlaunched("held-publication-", "issue-229");
    let mut seed = Session::create_seeded(&app.save, 2).unwrap();
    for action in ["terror", "kidnap", "kidnap:roll", "terror:santiago"] {
        let seen = seed.observe();
        seed.submit(
            seen.owner,
            seen.revision,
            &format!("{}:{action}", seen.revision),
        )
        .unwrap();
    }
    drop(seed);
    app.launch_size("3840x2160");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let mut giver = app.player("giver-17", &["wait", &syndicate]);
    let mut idle = app.player("idle-17", &["wait", &directorio]);
    app.until_waiting("Syndicate");
    app.until_waiting("Directorio");
    app.choose("transfer");
    app.choose("ask:3:2");
    let (code, wake) = app.answered(&mut giver);
    assert_eq!((code, &wake["status"]), (0, &json!("decision")));
    let government = app.seat_agent(GOVERNMENT, "government");
    let m26 = app.seat_agent(M26, "26july");
    let all_agent = app.key("KeyP");
    assert!(all_agent["table"]["proclamation_composer"].is_null());
    assert!(
        all_agent["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .all(|control| control["name"] != "proclamation:write")
    );
    let before = wake["view"].clone();
    assert_eq!(before["decision"]["yours"], true);
    assert_eq!(before["decision"]["faction"], "Syndicate");
    assert_eq!(before["state"]["resources"], json!([1, 4, 5, 15]));
    let revision = before["revision"].as_u64().unwrap();
    let revision_arg = revision.to_string();
    let pending = app.table()["observation"].clone();
    let saved = app.save_bytes();
    let previous = previous_path(&app.save);
    let kept = fs::read(&previous).unwrap();
    app.capture("card-17-giver-before-publication");

    // 400 Unicode scalar values, with combining marks and UTF-8 beyond one byte.
    // The fixture includes command-like text and whitespace that must survive.
    let opening = "--  Havana, mañana.\n\nWe offer two Resources.\n";
    let wording = format!(
        "{opening}{}! ",
        "e\u{301}".repeat((398 - opening.chars().count()) / 2)
    );
    let wording = format!("{wording}{}", " ".repeat(400 - wording.chars().count()));
    assert_eq!(wording.chars().count(), 400);
    assert!(wording.len() > 400);
    for (id, at, card, text, expected) in [
        (
            &syndicate[..],
            revision,
            17,
            &format!("{wording}x")[..],
            "400",
        ),
        (&syndicate, revision - 1, 17, &wording, "Stale"),
        (&syndicate, revision, 18, &wording, "Stale"),
        ("unseated", revision, 17, &wording, "holds a seat"),
    ] {
        refused_publication(&mut app, id, at, card, text, expected);
        assert_eq!(app.save_bytes(), saved);
        assert_eq!(fs::read(&previous).unwrap(), kept);
    }

    // Refuse the write while another writer holds the ordinary save lock.
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(unfolded_record_replacement::lock_path(&app.save))
        .unwrap();
    lock.try_lock().unwrap();
    let blocked = refused_publication(&mut app, &syndicate, revision, 17, &wording, "save is busy");
    assert_eq!(blocked["view"]["proclamations"]["published"], json!([]));
    assert_eq!(blocked["view"]["proclamations"]["can_publish"], true);
    assert_eq!(app.save_bytes(), saved);
    assert_eq!(fs::read(&previous).unwrap(), kept);
    assert_eq!(app.table()["observation"], pending);
    app.capture("save-busy-before-publication");
    lock.unlock().unwrap();

    // Discard the original command's output as soon as persistence proves it wrote.
    let lost = app.player(
        "giver-17",
        &["publish", &syndicate, &revision_arg, "17", &wording],
    );
    let end = Instant::now() + Duration::from_secs(30);
    while app.save_bytes() == saved {
        app.settle_for_agents();
        assert!(Instant::now() < end, "publication never reached the save");
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(lost);
    let written = app.save_bytes();
    assert_eq!(fs::read(&previous).unwrap(), saved);
    let repeated = refused_publication(
        &mut app,
        &syndicate,
        revision,
        17,
        &wording,
        "already published",
    );
    assert_eq!(app.save_bytes(), written);
    let words = json!([{"card": 17, "author": "Syndicate", "text": wording}]);
    assert_eq!(repeated["view"]["proclamations"]["can_publish"], false);
    for field in ["revision", "decision", "choices", "state", "results"] {
        assert_eq!(repeated["view"][field], before[field], "{field}");
    }
    assert_eq!(app.table()["observation"], pending);
    app.capture("card-17-giver-after-publication");
    for player in [&government, &m26, &directorio, &syndicate] {
        let (code, refreshed) = app.ask(&["observe", player]);
        assert_eq!(code, 0);
        assert_eq!(refreshed["view"]["proclamations"]["published"], words);
        let faction = refreshed["view"]["faction"].as_str().unwrap();
        let public_view = &refreshed["view"]["proclamations"];
        fs::write(
            app.root.join(format!("card-17-public-{faction}.json")),
            serde_json::to_vec_pretty(public_view).unwrap(),
        )
        .unwrap();
    }
    assert!(idle.ended().is_none(), "publication woke the idle seat");
    assert_eq!(seat(&app.settled_table(), "Directorio")["waits"], true);

    assert_eq!(app.settled_table()["table"]["proclamations"]["open"], 1);
    app.key("Escape");
    let acknowledged = app.save_bytes();
    assert_ne!(acknowledged, written);
    assert_eq!(fs::read(&previous).unwrap(), written);
    app.key(SYNDICATE);
    let (code, ended) = app.ask(&["publish", &syndicate, &revision_arg, "17", "Again"]);
    assert_eq!((code, &ended["status"]), (0, &json!("closed")));
    let successor = app.seat_agent(SYNDICATE, "syndicate");
    assert_ne!(successor, syndicate);
    refused_publication(
        &mut app,
        &successor,
        revision,
        17,
        "Again",
        "already published",
    );
    assert_eq!(app.save_bytes(), acknowledged);
    app.key(M26);
    app.key(GOVERNMENT);
    // The game follows the checked amount, even though the published offer said two.
    app.decide(&successor, "authorize:0", "applied");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([1, 4, 5, 15])
    );
    app.choose("end-terror");
    let (code, next) = app.answered(&mut idle);
    assert_eq!((code, &next["status"]), (0, &json!("decision")));
    assert_eq!(next["view"]["decision"]["faction"], "Directorio");
    assert_eq!(next["view"]["proclamations"]["published"], words);
    client_applies(&mut app, &directorio, "event:shaded");
    client_applies(&mut app, &directorio, "resolve-shaded");
    let (code, silent) = app.ask(&["observe", &directorio]);
    assert_eq!(code, 0);
    assert_eq!(silent["view"]["proclamations"]["published"], words);
    // The committed Event earns the ordinary edition. The received speech
    // had already been read, and the silent Event still earns its edition.
    assert!(!app.settled_table()["table"]["newspaper"]["open"].is_null());
    app.key("Escape");
    app.key(DIRECTORIO);
    let closed = app.revision();
    refused_publication(&mut app, &successor, closed, 17, "Again", "card is closed");
    app.choose("advance-card");
    let opened = app.revision();
    let (_, new_card) = app.ask(&["observe", &successor]);
    assert_eq!(new_card["view"]["state"]["current_card"]["number"], 18);
    assert_eq!(new_card["view"]["proclamations"]["published"], words);
    assert_eq!(new_card["view"]["proclamations"]["can_publish"], true);
    refused_publication(&mut app, &successor, opened, 17, "Old card", "Stale");
    // Government needs the human's Syndicate to answer its earlier request.
    app.key(SYNDICATE);
    close_havana_with_assault(&mut app);
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let syndicate_revision = app.revision();
    let renewed = published(
        &mut app,
        &syndicate,
        syndicate_revision,
        18,
        "We seek to reopen Havana.",
    );
    assert_eq!(renewed["view"]["decision"]["yours"], true);
    assert_eq!(
        renewed["view"]["proclamations"]["published"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(app.settled_table()["table"]["proclamations"]["open"], 2);
    app.key("Escape");
    app.key(SYNDICATE);

    let m26 = app.seat_agent(M26, "26july");
    let mut giver = app.player("giver-18", &["wait", &m26]);
    app.until_waiting("M26");
    choose_row(&mut app, "syndicate:limited-operation");
    choose_row(&mut app, "transfer");
    app.choose("ask:1:2");
    let (code, wake) = app.answered(&mut giver);
    assert_eq!((code, &wake["status"]), (0, &json!("decision")));
    let before = &wake["view"];
    assert_eq!(before["decision"]["faction"], "M26");
    assert_eq!(before["decision"]["yours"], true);
    assert_eq!(before["state"]["resources"], json!([11, 4, 5, 3]));
    assert_eq!(havana_casino(before)["state"], "Closed");
    let revision = before["revision"].as_u64().unwrap();
    let pending = app.table()["observation"].clone();
    app.capture("havana-closed-with-giver-decision");
    let offered = published(
        &mut app,
        &m26,
        revision,
        18,
        "Havana may count on us for two Resources.",
    );
    let offered_view = &offered["view"];
    for field in ["revision", "decision", "choices", "state", "results"] {
        assert_eq!(offered_view[field], before[field], "{field}");
    }
    assert_eq!(
        offered_view["proclamations"]["published"][2]["author"],
        "M26"
    );
    assert_eq!(app.table()["observation"], pending);
    assert_eq!(app.settled_table()["table"]["proclamations"]["open"], 3);
    app.key("Escape");
    let saved = app.save_bytes();
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.save_bytes(), saved);
    assert_eq!(app.observe()["observation"], pending);
    let resumed = app.seat_agent(M26, "26july");
    let (code, after) = app.ask(&["observe", &resumed]);
    assert_eq!(code, 0);
    for field in [
        "revision",
        "decision",
        "choices",
        "state",
        "results",
        "proclamations",
    ] {
        assert_eq!(after["view"][field], offered_view[field], "{field}");
    }
    app.capture("havana-closed-with-restored-giver-decision");
    let authorized = app.decide(&resumed, "authorize:2", "applied");
    assert_eq!(
        authorized["view"]["state"]["resources"],
        json!([11, 2, 5, 5])
    );
    assert_eq!(havana_casino(&authorized["view"])["state"], "Closed");
    app.press_by_keyboard("space:havana");
    app.press_by_keyboard("popover:commit");
    let paid = app.table();
    assert_eq!(paid["observation"]["resources"], json!([11, 2, 5, 0]));
    // The five-Resource payment is a separate choice from authorization.
    let (_, seen) = app.ask(&["observe", &resumed]);
    assert_eq!(havana_casino(&seen["view"])["state"], "Open");
    app.capture("havana-reopened-by-the-construct-payment");
    for (name, answer) in [
        ("card-17-silent-seat-decision", next),
        ("card-17-silent-seat-resolves-event", silent),
        ("card-17-retry", repeated),
        ("card-18-giver-publication", offered),
        ("card-18-giver-reopened", after),
    ] {
        fs::write(
            app.root.join(format!("{name}.json")),
            serde_json::to_vec_pretty(&answer).unwrap(),
        )
        .unwrap();
    }
    app.quit();
}

pub(super) fn published(
    app: &mut Native,
    player: &str,
    revision: u64,
    card: u8,
    text: &str,
) -> Value {
    let (code, answer) = app.ask(&[
        "publish",
        player,
        &revision.to_string(),
        &card.to_string(),
        text,
    ]);
    assert_eq!(
        (code, &answer["status"]),
        (0, &json!("published")),
        "{answer}"
    );
    answer
}

fn refused_publication(
    app: &mut Native,
    player: &str,
    revision: u64,
    card: u8,
    text: &str,
    reason: &str,
) -> Value {
    let (code, answer) = app.ask(&[
        "publish",
        player,
        &revision.to_string(),
        &card.to_string(),
        text,
    ]);
    assert_eq!(
        (code, &answer["status"]),
        (1, &json!("refused")),
        "{answer}"
    );
    assert!(
        answer["error"].as_str().unwrap().contains(reason),
        "{answer}"
    );
    answer
}

pub(super) fn havana_casino(view: &Value) -> &Value {
    let havana = view["state"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == "havana")
        .unwrap();
    havana["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["kind"] == "Casino")
        .unwrap()
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect retained transfer and Construct evidence"]
fn native_construct_transfer_resumes_at_the_giver_and_finishes_after_spending() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-220"));
    fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("construct-transfer-")
        .tempdir_in(evidence.canonicalize().unwrap())
        .unwrap()
        .keep();
    let socket = tempfile::tempdir().unwrap();
    let mut app = NativeRun {
        app: Native {
            cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
            save: root.join("task.json"),
            socket: socket.path().join("seat.sock"),
            root,
            step: 0,
            settled: None,
        },
        _socket: socket,
    };
    eprintln!("Construct transfer evidence: {}", app.root.display());
    underfunded_handoff(&mut app);
    let handoff = app.save_bytes();

    choose_row(&mut app, "syndicate:limited-operation");
    super::space_reason::hover(
        &mut app,
        "havana",
        "blocked",
        Some("A Resource transfer opens it"),
        "construct-havana-blocked",
    );
    choose_row(&mut app, "transfer");
    let revision = app.revision();
    app.activate("transfer:tab:26july", revision);
    app.activate("transfer:direction:ask", revision);
    app.type_amount("2");
    let before = app.table();
    assert_eq!(
        before["table"]["transfer"]["state"]["commit"],
        format!("{revision}:ask:1:2")
    );
    app.capture("syndicate-asks-26july");
    app.choose("ask:1:2");
    let asked = app.table();
    assert_eq!(asked["observation"]["owner"], "M26");
    assert_eq!(asked["observation"]["executing"], "Syndicate");
    assert_eq!(asked["observation"]["resources"], json!([11, 4, 5, 3]));
    app.capture("giver-previews-two");
    app.choose("authorize:2");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([11, 2, 5, 5])
    );
    app.press_by_keyboard("space:havana");
    app.press_by_keyboard("popover:commit");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([11, 2, 5, 0])
    );
    choose_row(&mut app, "end-construct");
    app.capture("construct-paid-with-two-authorized");
    app.quit();

    app.save = app.root.join("three-resources.json");
    fs::write(&app.save, handoff).unwrap();
    app.launch_size("3840x2160");
    assert_eq!(
        app.observe()["observation"]["resources"],
        json!([11, 4, 5, 3])
    );

    let syndicate = app.seat_agent(faction_seats::SYNDICATE, "syndicate");
    client_applies(&mut app, &syndicate, "syndicate:limited-operation");
    client_applies(&mut app, &syndicate, "transfer");
    client_applies(&mut app, &syndicate, "ask:1:2");
    let interrupted = app.table()["table"]["newspaper"]["open"].clone();
    let report = &interrupted["report"];
    assert_eq!(report["action"], "construct");
    assert_eq!(report["faction"], "Syndicate");
    assert_eq!(report["complete"], false);
    assert!(
        report["summary"]
            .as_str()
            .unwrap()
            .contains("asks 26July for 2 Resources")
    );
    assert_eq!(report["articles"], json!([]));
    fs::write(
        app.root.join("interrupted-edition.json"),
        serde_json::to_vec_pretty(&interrupted).unwrap(),
    )
    .unwrap();
    app.capture("edition-interrupts-at-giver");
    app.key("Escape");
    app.choose("wait");
    let pending = app.table()["observation"].clone();
    let pending_bytes = app.save_bytes();
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], pending);
    assert_eq!(app.save_bytes(), pending_bytes);
    assert_eq!(app.observe()["table"]["transfer"]["state"]["pending"], true);
    app.choose("reopen");
    app.type_amount("3");
    let preview = app.table();
    assert_eq!(
        preview["table"]["transfer"]["state"]["label"],
        "26July authorizes 3"
    );
    assert_eq!(preview["observation"]["resources"], json!([11, 4, 5, 3]));
    app.capture("giver-previews-three");
    app.choose("wait");
    let giver = app.seat_agent(faction_seats::M26, "26july");
    let (code, observed) = app.ask(&["observe", &giver]);
    assert_eq!(code, 0, "{observed}");
    assert_eq!(observed["view"]["decision"]["faction"], "M26");
    let terms = &observed["view"]["state"]["transfer_terms"][0];
    assert_eq!(terms["giver"], "M26");
    assert_eq!(terms["recipient"], "Syndicate");
    assert_eq!(terms["limit"], 4);
    app.decide(&giver, "authorize:5", "refused");
    let stale = app.revision().to_string();
    let choice = format!("{stale}:authorize:3");
    let applied = client_applies(&mut app, &giver, "authorize:3");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([11, 1, 5, 6])
    );
    assert_eq!(app.table()["observation"]["owner"], "Syndicate");
    let authorized_bytes = app.save_bytes();
    let (code, refused) = app.ask(&["choose", &giver, &stale, &choice]);
    assert_eq!(code, 1, "{refused}");
    assert!(
        refused["error"].as_str().unwrap().contains("Stale"),
        "{refused}"
    );
    assert_eq!(app.save_bytes(), authorized_bytes);
    fs::write(
        app.root.join("giver-reply.json"),
        serde_json::to_vec_pretty(&applied).unwrap(),
    )
    .unwrap();

    choose_row(&mut app, "transfer");
    let revision = app.revision();
    app.activate("transfer:tab:26july", revision);
    app.activate("transfer:direction:give", revision);
    // Before its first Operation effect a transfer commits nothing, so no reserve keeps
    // the 5 for the space: Syndicate may give all 6 it holds, and only a 7th is refused
    // (R 1.5.1; #530).
    app.type_amount("7");
    let blocked = app.table();
    let state = &blocked["table"]["transfer"]["state"];
    assert_eq!(state["limit"], 6);
    assert_eq!(state["commit"], Value::Null);
    let refusal = state["refusal"].as_str().unwrap();
    assert!(
        refusal.contains("Syndicate has 6 Resources") && !refusal.contains("Pay first"),
        "{refusal}"
    );
    assert_eq!(blocked["observation"]["resources"], json!([11, 1, 5, 6]));
    app.capture("outgoing-transfer-limited-to-the-balance");
    app.key("Escape");

    let payment = app.press_by_keyboard("space:havana");
    let plan = &payment["table"]["popover"]["card"]["rows"][0];
    assert!(
        plan["lines"]
            .to_string()
            .contains("Syndicate Resources 6 → 1")
    );
    app.capture("havana-payment-preview");
    app.press_by_keyboard("popover:commit");
    let paid = app.table()["observation"].clone();
    assert_eq!(paid["resources"], json!([11, 1, 5, 1]));
    assert_eq!(paid["construct_paid"][0]["space"], "havana");
    assert_eq!(paid["construct_paid"][0]["plan"], "Open");
    assert_eq!(paid["standings"][3]["score"], 3);
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], paid);
    choose_row(&mut app, "transfer");
    app.choose("give:1:1");
    let before_finish = app.table()["observation"].clone();
    assert_eq!(before_finish["resources"], json!([11, 2, 5, 0]));
    let previous = app.save_bytes();
    fs::write(app.root.join("before-finish.json"), &previous).unwrap();
    let syndicate = app.seat_agent(faction_seats::SYNDICATE, "syndicate");
    client_applies(&mut app, &syndicate, "end-construct");
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), previous);
    let (code, told) = app.ask(&["observe", &syndicate]);
    assert_eq!(code, 0, "{told}");
    let report = told["view"]["results"].as_array().unwrap().last().unwrap();
    assert_eq!(report["faction"], "Syndicate");
    assert_eq!(report["recorded"], "Limited Operation");
    assert_eq!(report["complete"], true);
    let articles = report["articles"].as_array().unwrap();
    assert_eq!(articles[0]["title"], "26July gives Syndicate 3 Resources");
    assert_eq!(articles[0]["lines"][1], "26July 4 → 1, Syndicate 3 → 6.");
    assert_eq!(articles[1]["title"], "Construct in Havana");
    assert_eq!(
        articles[1]["lines"][0],
        "Syndicate pays 5 Resources, 6 → 1."
    );
    assert_eq!(articles[2]["title"], "Syndicate gives 26July 1 Resource");
    assert_eq!(articles[2]["lines"][0], "Syndicate 1 → 0, 26July 1 → 2.");
    fs::write(
        app.root.join("faction-client-after-finish.json"),
        serde_json::to_vec_pretty(&told).unwrap(),
    )
    .unwrap();
    let finished = app.table();
    assert_eq!(
        finished["observation"]["eligible"],
        json!([false, true, true, false])
    );
    assert_eq!(finished["observation"]["resources"], json!([11, 2, 5, 0]));
    assert_eq!(
        finished["table"]["newspaper"]["open"]["report"]["complete"],
        true
    );
    app.capture("construct-finish-edition");
    let terminal = app.save_bytes();
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], finished["observation"]);
    assert_eq!(app.save_bytes(), terminal);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), previous);
    app.quit();

    let source = launch_recovered(&mut app, "recovered.json");
    assert_eq!(app.save_bytes(), previous);
    assert_eq!(app.observe()["observation"], before_finish);
    choose_row(&mut app, "end-construct");
    assert_eq!(app.save_bytes(), terminal);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), previous);
    assert_eq!(fs::read(source).unwrap(), terminal);
    app.quit();
}

fn client_applies(app: &mut Native, player: &str, action: &str) -> Value {
    let before = app.revision();
    let (code, reply) = app.ask(&[
        "choose",
        player,
        &before.to_string(),
        &format!("{before}:{action}"),
    ]);
    assert_eq!(code, 0, "{action}: {reply}");
    // A submission may arrive while the table still has a frame to settle.
    assert!(
        matches!(reply["status"].as_str(), Some("applied" | "held")),
        "{action}: {reply}"
    );
    assert_eq!(
        app.settled_table()["observation"]["revision"],
        before + 1,
        "{action}"
    );
    reply
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; exercise withdrawal from the pending native panel"]
fn native_syndicate_withdraws_its_pending_limited_construct_request() {
    for given in [false, true] {
        let mut app = super::available_forces::unlaunched("withdraw-construct-", "issue-215");
        underfunded_handoff(&mut app);
        choose_row(&mut app, "syndicate:limited-operation");
        // 26July's short authorization moves at once and stays through the
        // withdrawal (R 1.5.1; #530).
        let balances = if given {
            choose_row(&mut app, "transfer");
            app.choose("ask:1:2");
            app.choose("authorize:1");
            json!([11, 3, 5, 4])
        } else {
            json!([11, 4, 5, 3])
        };

        let directorio = given.then(|| app.seat_agent(faction_seats::DIRECTORIO, "directorio"));
        choose_row(&mut app, "transfer");
        app.choose("ask:2:5");
        if directorio.is_none() {
            app.choose("wait");
        }
        let pending = app.table();
        assert_eq!(pending["table"]["transfer"]["state"]["pending"], true);
        assert_eq!(pending["observation"]["owner"], "Directorio");
        assert_eq!(pending["observation"]["resources"], balances);
        let pending_revision = app.revision();
        if let Some(player) = &directorio {
            let (code, seen) = app.ask(&["observe", player]);
            assert_eq!(code, 0, "{seen}");
            let choices = seen["view"]["choices"].to_string();
            assert!(choices.contains(&format!("{pending_revision}:authorize:2")));
            assert!(!choices.contains("back-to-choice"));
        }
        let withdraw = format!("{pending_revision}:back-to-choice");
        assert_eq!(
            choice_part(&pending, "option:back-to-choice-label")["text"],
            "Syndicate withdraws · back to action choice"
        );
        assert!(
            pending["table"]["controls"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["name"] == withdraw),
            "Syndicate needs a native withdrawal control"
        );
        app.capture(if given {
            "given-pending-withdrawal"
        } else {
            "pending-withdrawal"
        });
        if given {
            app.press_by_keyboard(&withdraw);
        } else {
            app.request(
                json!({"op":"activate", "choice":withdraw, "revision":pending_revision}),
                true,
            );
            app.settle();
        }
        let withdrew = app.table();
        assert_eq!(withdrew["observation"]["owner"], "Syndicate");
        assert!(withdrew["observation"]["executing"].is_null());
        assert!(withdrew["observation"]["transfer"].is_null());
        assert_eq!(withdrew["observation"]["resources"], balances);
        let saved = app.save_bytes();
        if let Some(player) = &directorio {
            let (code, reply) = app.ask(&[
                "choose",
                player,
                &pending_revision.to_string(),
                &format!("{pending_revision}:authorize:2"),
            ]);
            assert_eq!(code, 1, "{reply}");
            assert!(reply["error"].as_str().unwrap().contains("Stale"));
        }
        assert_eq!(app.save_bytes(), saved);
        app.capture("syndicate-choice-restored");
        choose_row(&mut app, "syndicate:limited-operation");
        choose_row(&mut app, "transfer");
        // 26July may be asked for all it holds: 4, or 3 after its Resource transfer.
        let m26 = if given { 3 } else { 4 };
        app.choose(&format!("ask:1:{m26}"));
        assert_eq!(
            app.table()["observation"]["transfer_terms"][0]["limit"],
            m26
        );
        app.quit();
    }
}

pub(super) fn underfunded_handoff(app: &mut Native) {
    super::assault::fund_santiago(&app.save, 0);
    app.launch_size("3840x2160");
    for action in ["event:shaded", "resolve-shaded"] {
        choose_row(app, action);
    }
    app.choose("advance-card");
    close_havana_with_assault(app);
}

/// The same start as the live Havana negotiation, for tests of the composer.
pub(super) fn prepare_underfunded_handoff(save: &Path) {
    super::assault::fund_santiago(save, 0);
    let mut session = cuba_libre_unfolded::save::Session::open(save, None).unwrap();
    submit_setup(
        &mut session,
        &[
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:assault",
            "transfer",
            "ask:3:12",
            "authorize:12",
            "assault:havana:syndicate",
            "end-assault",
        ],
    );
}

fn close_havana_with_assault(app: &mut Native) {
    choose_row(app, "government:assault");
    choose_row(app, "transfer");
    app.choose("ask:3:12");
    app.choose("authorize:12");
    app.choose("assault:havana:syndicate");
    choose_row(app, "end-assault");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([11, 4, 5, 3])
    );
}

pub(super) fn launch_recovered(app: &mut Native, destination: &str) -> PathBuf {
    let source = app.save.clone();
    app.save = app.root.join(destination);
    assert!(!app.save.exists());
    let output = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
        .args([
            "--cards",
            app.cards.to_str().unwrap(),
            "--save",
            app.save.to_str().unwrap(),
            "--recover-from",
            source.to_str().unwrap(),
            "--agent-seat",
            "--seat-size",
            "3840x2160",
            "--socket",
            app.socket.to_str().unwrap(),
            "--player-socket",
            app.player_socket().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    fs::write(app.save.with_extension("launch.jsonl"), output.stdout).unwrap();
    source
}

/// Plays a checked Cash-free history through cards 17–21 to *Raúl* (card 22)'s opening,
/// 26July 1st Eligible. After 26July's Rally Syndicate holds 3 Resources at its 2nd
/// Eligible decision, with closed Casinos in Las Villas and Camagüey City and open
/// Casinos in Havana, La Habana and Pinar del Río (the history #480's native used).
fn setup_no_cash_raul_opening(save: &Path) {
    let mut session =
        cuba_libre_unfolded::save::Session::create_seeded(save, 6_976_242_631_109_477_033).unwrap();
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
            "syndicate:construct",
            "construct:las-villas:place",
            "construct:camaguey-city:place",
            "transfer",
            "give:1:3",
            "end-construct",
            "advance-card",
            "event:unshaded",
            "fangio:shift:havana",
            "directorio:pass",
            "advance-card",
        ],
    );
}

/// #510 review D4 and #530 review X9 (replacing #480's removed 4K checks). On *Raúl*:
/// 26July's Pass briefing and its Rally's Finish briefing (notes and ON COMMIT) are
/// drawn on the lines they were broken into. Syndicate's Limited Construct at 3
/// Resources: Las Villas's hover tag fits; Directorio's authorization of 2 moves at once
/// (Syndicate 5); Las Villas is paid by the keyboard (5 → 0) and its opened Casino is
/// returned through removal mode by the keyboard, Las Villas staying paid.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Raúl's briefings, Las Villas hover and keyboard Casino management at 4K"]
fn native_raul_briefings_hover_and_keyboard_casino_management_at_4k() {
    let mut app = super::available_forces::unlaunched("raul-keys-", "issue-521");
    setup_no_cash_raul_opening(&app.save);
    app.launch_size("3840x2160");
    let opening = app.settle()["observation"].clone();
    assert_eq!(opening["current_card"], 22);
    assert_eq!(opening["owner"], "M26");

    let pass = app.press_by_keyboard("option:pass");
    assert_eq!(pass["table"]["choice"]["pinned"], "pass");
    assert_briefing_lines_fit(&pass);
    app.capture("raul-pass-briefing");
    app.key("Escape");

    choose_row(&mut app, "rally");
    let before = app.table()["observation"]["resources"][1].as_u64().unwrap();
    app.press_by_keyboard("space:sierra-maestra");
    app.press_by_keyboard("popover:quantity:2");
    app.press_by_keyboard("popover:commit");
    assert_eq!(app.table()["observation"]["resources"][1], before - 1);
    let finish = app.press_by_keyboard("option:paid-rally:finish");
    assert_eq!(finish["table"]["choice"]["pinned"], "paid-rally:finish");
    assert_briefing_lines_fit(&finish);
    app.capture("raul-finish-briefing");
    let revision = app.revision();
    app.press_by_keyboard(&format!("{revision}:paid-rally:finish"));
    let handoff = app.table();
    assert_eq!(handoff["observation"]["owner"], "Syndicate");
    assert_eq!(handoff["observation"]["resources"][3], 3);

    choose_row(&mut app, "syndicate:limited-operation");
    let open = app.table();
    let target = open["table"]["map_targets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["space"] == "las-villas")
        .unwrap()["state"]
        .as_str()
        .unwrap()
        .to_owned();
    let reason = open["observation"]["space_reasons"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["space"] == "las-villas")
        .map(|r| r["reason"].as_str().unwrap().to_owned());
    super::space_reason::hover(
        &mut app,
        "las-villas",
        &target,
        reason.as_deref(),
        "raul-construct-las-villas-hover",
    );

    choose_row(&mut app, "transfer");
    app.choose("ask:2:2");
    assert_eq!(app.table()["observation"]["owner"], "Directorio");
    app.choose("authorize:2");
    let funded = app.table();
    assert_eq!(funded["observation"]["owner"], "Syndicate");
    assert_eq!(funded["observation"]["resources"][3], 5);

    app.press_by_keyboard("space:las-villas");
    app.press_by_keyboard("popover:commit");
    let paid = app.table()["observation"].clone();
    assert_eq!(paid["resources"][3], 0);
    assert_eq!(paid["construct_paid"][0]["space"], "las-villas");

    choose_row(&mut app, "remove");
    let rev = app.revision();
    app.press_by_keyboard("own-piece:las-villas:open-casino");
    let popover = app.table();
    assert!(
        popover["table"]["popover"]["card"]["rows"][0]["lines"]
            .to_string()
            .contains("stays a paid space"),
        "{}",
        popover["table"]["popover"]
    );
    app.capture("raul-construct-casino-return-popover");
    app.activate("popover:casino-return", rev);
    choose_row(&mut app, "done-removal");
    let managed = app.table();
    assert_eq!(
        managed["observation"]["construct_paid"][0]["space"],
        "las-villas"
    );
    choose_row(&mut app, "end-construct");
    let settled = app.table();
    assert_eq!(
        settled["observation"]["eligibility"]["syndicate_box"],
        "LimitedOperation"
    );
    app.capture("raul-construct-settled");
    app.quit();
}
