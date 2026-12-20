use super::*;
use cuba_libre_unfolded::save::Session;
use std::fs;
use unfolded_record_replacement::previous_path;

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained Assault frames"]
fn native_funded_santiago_assault_carries_each_event_and_restarts() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-130"));
    fs::create_dir_all(&evidence).unwrap();
    let evidence = evidence.canonicalize().unwrap();

    for (text, returned, left_underground) in [("shaded", 2, 0), ("unshaded", 1, 1)] {
        let root = tempfile::Builder::new()
            .prefix(&format!("santiago-{text}-"))
            .tempdir_in(&evidence)
            .unwrap()
            .keep();
        let socket = tempfile::tempdir().unwrap();
        let mut app = Native {
            cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
            save: root.join("task.json"),
            socket: socket.path().join("seat.sock"),
            root,
            step: 0,
            session: Default::default(),
            settled: None,
        };
        eprintln!("{text} Assault evidence: {}", app.root.display());
        fund_santiago(&app.save, 1);
        let random = Session::open(&app.save, None)
            .unwrap()
            .game()
            .random_state();
        app.launch_size("3840x2160");
        let handoff = app.observe()["observation"].clone();
        assert_eq!(handoff["owner"], "Directorio");
        assert_eq!(handoff["kidnap"]["die"], 5);
        assert_eq!(handoff["resources"][0], 2);

        pin(&mut app, &format!("event:{text}"));
        app.choose(&format!("event:{text}"));
        if text == "shaded" {
            pin(&mut app, "resolve-shaded");
            app.choose("resolve-shaded");
        } else {
            for action in ["rally:beneficiary:26july", "rally:sierra-maestra:place:0"] {
                pin(&mut app, action);
                app.choose(action);
            }
        }
        app.choose("advance-card");
        pin(&mut app, "government:assault");
        app.choose("government:assault");
        let prompt = app.table();
        assert_eq!(
            choice_part(&prompt, "choice-heading")["text"],
            "Government · Assault"
        );
        let pending = prompt["observation"].clone();
        assert_eq!(pending["executing"], "Government");
        assert_eq!(pending["resources"], handoff["resources"]);

        // Santiago is chosen on the map (#169): its popover previews the plan.
        const ATTACK: &str = "assault:santiago:26july";
        let before = fs::read(&app.save).unwrap();
        if text == "shaded" {
            app.quit();
            app.launch_size("3840x2160");
            assert_eq!(app.observe()["observation"], pending);
        }
        let revision = pending["revision"].as_u64().unwrap();
        app.activate("space:santiago", revision);
        let opened = app.table();
        assert_eq!(opened["observation"], pending, "a look decides nothing");
        let preview = popover_text(&opened);
        for required in [
            "2 Troops + 1 Police = 3",
            "Government Resources 2 → 0",
            &format!("{returned} Active, {left_underground} Underground"),
        ] {
            assert!(
                preview.contains(required),
                "{required} absent from {preview}"
            );
        }
        app.capture("santiago-payment-preview");
        app.choose(ATTACK);
        let paid = app.table();
        let after = &paid["observation"];
        assert_eq!(after["resources"][0], 0);
        for index in 1..4 {
            assert_eq!(after["resources"][index], pending["resources"][index]);
        }
        assert_eq!(after["executing"], "Government");
        assert_eq!(after["owner"], "Government");
        assert_eq!(after["standings"], pending["standings"]);
        assert_eq!(
            after["available_piece_count"].as_u64().unwrap(),
            pending["available_piece_count"].as_u64().unwrap() + returned
        );
        let space = after["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|space| space["id"] == "santiago")
            .unwrap();
        let enemy = space["pieces"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|piece| piece["faction"] == "M26")
            .collect::<Vec<_>>();
        assert_eq!(enemy.len(), left_underground);
        if left_underground > 0 {
            assert_eq!(enemy[0]["state"], "Underground");
            assert_eq!(enemy[0]["count"], 1);
        }
        let payment_revision = pending["revision"].as_u64().unwrap();
        let paid_revision = after["revision"].as_u64().unwrap();
        assert_eq!(paid_revision, payment_revision + 1);
        let paid_bytes = fs::read(&app.save).unwrap();
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), before);
        app.capture("santiago-paid");

        app.quit();
        app.launch_size("3840x2160");
        assert_eq!(app.observe()["observation"], *after);
        for revision in [payment_revision, paid_revision] {
            app.request(
                json!({"op":"activate", "revision":revision, "choice":format!("{revision}:{ATTACK}")}),
                false,
            );
        }
        assert_eq!(app.observe()["observation"], *after);
        assert_eq!(fs::read(&app.save).unwrap(), paid_bytes);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), before);
        pin(&mut app, "end-assault");
        app.choose("end-assault");
        let syndicate = app.table();
        let next = &syndicate["observation"];
        assert_eq!(next["owner"], "Syndicate");
        assert_eq!(next["next"]["role"], "2nd Eligible");
        assert_eq!(
            next["next"]["options"],
            json!(["Pass", "Limited Operation"])
        );
        assert_eq!(next["eligibility"]["government_box"], "OperationOnly");
        assert_eq!(next["resources"], after["resources"]);
        assert_eq!(next["spaces"], after["spaces"]);
        assert_eq!(next["current_card"], 18);
        assert_eq!(next["preview_card"], 19);
        assert_eq!(next["draw_count"], 33);
        assert_eq!(
            choice_part(&syndicate, "choice-heading")["text"],
            "Syndicate's decision"
        );
        let actions = syndicate["table"]["eligibility"]["track"]["actions"]
            .as_array()
            .unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0]["faction"], "Government");
        assert_eq!(actions[0]["label"], "Assault");
        assert_eq!(actions[0]["category"], "Operation Only");
        assert_eq!(
            Session::open(&app.save, None)
                .unwrap()
                .game()
                .random_state(),
            random
        );
        pin(&mut app, "syndicate:limited-operation");
        app.capture("syndicate-second-decision");
        app.quit();
    }
}

fn pin(app: &mut Native, action: &str) {
    let revision = app.table()["observation"]["revision"].as_u64().unwrap();
    app.activate(&format!("option:{action}"), revision);
}

pub(super) fn fund_santiago(path: &Path, amount: u8) {
    // A new save with seed 2, whose shared Kidnap die rolls 5. Every decision uses
    // the same checked and durable Session submission as the native seat.
    let mut session = Session::create_seeded(path, 2).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "transfer",
        &format!("give:0:{amount}"),
        "end-terror",
    ] {
        let view = session.observe();
        session
            .submit(
                view.owner,
                view.revision,
                &format!("{}:{action}", view.revision),
            )
            .unwrap();
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained 4K frames"]
fn native_havana_and_santiago_assault_in_either_order_restarts_and_finishes() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-131"));
    fs::create_dir_all(&evidence).unwrap();
    let evidence = evidence.canonicalize().unwrap();

    let mut opening_checkpoint = None;
    for [first, second] in [["havana", "santiago"], ["santiago", "havana"]] {
        let root = tempfile::Builder::new()
            .prefix(&format!("{first}-first-"))
            .tempdir_in(&evidence)
            .unwrap()
            .keep();
        let socket = tempfile::tempdir().unwrap();
        let mut app = Native {
            cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
            save: root.join("task.json"),
            socket: socket.path().join("seat.sock"),
            root,
            step: 0,
            session: Default::default(),
            settled: None,
        };
        eprintln!("{first} first Assault evidence: {}", app.root.display());
        if let Some((saved, previous, opening)) = &opening_checkpoint {
            fs::write(&app.save, saved).unwrap();
            fs::write(previous_path(&app.save), previous).unwrap();
            app.launch_size("3840x2160");
            assert_eq!(&app.observe()["observation"], opening);
        } else {
            fund_santiago(&app.save, 4);
            app.launch_size("3840x2160");
            pin(&mut app, "event:shaded");
            app.choose("event:shaded");
            pin(&mut app, "transfer");
            app.choose("transfer");
            app.choose("give:0:1");
            pin(&mut app, "resolve-shaded");
            app.choose("resolve-shaded");
            app.choose("advance-card");
            pin(&mut app, "government:assault");
            app.choose("government:assault");
            let opening = app.table()["observation"].clone();
            assert_eq!(opening["resources"][0], 6);
            opening_checkpoint = Some((
                fs::read(&app.save).unwrap(),
                fs::read(previous_path(&app.save)).unwrap(),
                opening,
            ));
            app.capture("assault-opened");
        }

        for (index, space) in [first, second].into_iter().enumerate() {
            let map = app.table();
            if index == 1 {
                // The space paid first is not involved: no plan is offered there.
                assert_eq!(target_state(&map, first), "not-involved");
                assert!(
                    map["observation"]["choices"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|c| c["site"]["space"] != first)
                );
            }
            assert_eq!(target_state(&map, space), "selectable");
            let target = if space == "havana" {
                "syndicate"
            } else {
                "26july"
            };
            let action = format!("assault:{space}:{target}");
            let at = map["observation"]["revision"].as_u64().unwrap();
            app.activate(&format!("space:{space}"), at);
            let pinned = app.table();
            let before = &pinned["observation"];
            let revision = before["revision"].as_u64().unwrap();
            let id = format!("{revision}:{action}");
            let choice = before["choices"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["id"] == id)
                .unwrap();
            let preview = &choice["preview"];
            let balances = [6, 4, 2];
            assert_eq!(preview["resources"][0]["from"], balances[index]);
            assert_eq!(preview["resources"][0]["to"], balances[index + 1]);
            let briefing = popover_text(&pinned);
            if space == "havana" {
                assert!(briefing.contains("6 Troops + 4 Police = 10"));
                // Assault closes the open Casino in place (R 1.4.5). Since #362 the
                // popover states it as the authority's ON COMMIT item, and the effect
                // sentence is drawn only for a plan that changes no piece.
                assert!(
                    briefing.contains("Havana: 1 Syndicate Casino open → closed"),
                    "{briefing}"
                );
                assert!(briefing.contains("Syndicate 3 → 2"), "{briefing}");
                assert_eq!(
                    preview["flips"],
                    json!([{"space":"havana","faction":"Syndicate",
                    "kind":"Casino","from":"Open","to":"Closed","count":1}])
                );
                assert_eq!(preview["removed"], json!([]));
                let effect = preview["assault"]["effect"].to_string();
                assert!(effect.contains("Close 1 Casino in place"), "{effect}");
                assert!(!effect.contains("to Available"), "{effect}");
            } else {
                assert!(briefing.contains("2 Troops + 1 Police = 3"));
                assert!(
                    preview["assault"]["effect"]
                        .to_string()
                        .contains("Return 2 26July Active Guerrillas to Available Forces")
                );
                assert_eq!(
                    preview["removed"],
                    json!([{"space":"santiago","faction":"M26",
                    "kind":"Guerrilla","state":"Active","count":2}])
                );
            }
            app.capture(&format!("{space}-payment-preview"));

            app.choose(&action);
            let settled = app.table();
            let after = &settled["observation"];
            assert_eq!(after["resources"][0], balances[index + 1]);
            assert_eq!(after["executing"], "Government");
            assert_eq!(after["current_card"], 18);
            assert_eq!(after["preview_card"], 19);
            assert_eq!(after["draw_count"], 33);
            let altered = after["spaces"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["id"] == space)
                .unwrap();
            let pieces = altered["pieces"].as_array().unwrap();
            if space == "havana" {
                assert_eq!(after["map_piece_count"], before["map_piece_count"]);
                assert_eq!(after["available"], before["available"]);
                let casino = pieces.iter().find(|p| p["kind"] == "Casino").unwrap();
                assert_eq!(casino["count"], 1);
                assert_eq!(casino["state"], "Closed");
                let directorio = pieces
                    .iter()
                    .find(|p| p["faction"] == "Directorio")
                    .unwrap();
                assert_eq!(directorio["count"], 2);
                assert_eq!(directorio["state"], "Underground");
                assert_eq!(after["standings"][3]["score"], 2);
                assert_eq!(after["standings"][3]["margin"], -15);
                assert_eq!(
                    after["standings"][3]["extra"],
                    before["standings"][3]["extra"]
                );
            } else {
                assert!(pieces.iter().all(|p| p["faction"] != "M26"));
                assert_eq!(
                    after["available_piece_count"].as_u64().unwrap(),
                    before["available_piece_count"].as_u64().unwrap() + 2
                );
            }
            app.capture(&format!("{space}-paid"));

            if index == 0 {
                let active = fs::read(&app.save).unwrap();
                let previous = fs::read(previous_path(&app.save)).unwrap();
                app.quit();
                app.launch_size("3840x2160");
                assert_eq!(app.observe()["observation"], *after);
                for rejected in [revision, revision + 1] {
                    app.request(
                        json!({"op":"activate", "revision":rejected,
                        "choice":format!("{rejected}:{action}")}),
                        false,
                    );
                }
                assert_eq!(fs::read(&app.save).unwrap(), active);
                assert_eq!(fs::read(previous_path(&app.save)).unwrap(), previous);
                assert_eq!(app.observe()["observation"], *after);
            }
        }
        let before_finish = app.table()["observation"].clone();
        assert_eq!(before_finish["resources"][0], 2);
        // Every other space stays choosable: its plan that removes nothing is offered.
        assert!(
            before_finish["choices"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["site"]["space"] == "matanzas" && c["supported"] == true)
        );
        pin(&mut app, "end-assault");
        app.choose("end-assault");
        let handoff = app.table()["observation"].clone();
        assert_eq!(handoff["owner"], "Syndicate");
        assert_eq!(handoff["next"]["role"], "2nd Eligible");
        assert_eq!(
            handoff["next"]["options"],
            json!(["Pass", "Limited Operation"])
        );
        assert_eq!(handoff["eligibility"]["government_box"], "OperationOnly");
        assert_eq!(handoff["resources"], before_finish["resources"]);
        assert_eq!(handoff["spaces"], before_finish["spaces"]);
        app.capture("syndicate-second-decision");
        app.quit();
    }
}

/// Card 17's Assault in two roles (#524): Government 1st Eligible after 26July and
/// Directorio Pass pays Havana (6 → 4), closes the Casino and hands Syndicate its 2nd
/// Eligible decision; Government 2nd Eligible after 26July's Terror in Santiago pays
/// for one space as a Limited Assault, removes the Activated Guerrilla and settles the
/// card. Each route is chosen on the map, restarted after its payment and finished.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained card-17 Assault frames"]
fn native_card_17_havana_and_limited_santiago_assaults_hand_off_and_settle_at_4k() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-524"));
    fs::create_dir_all(&evidence).unwrap();
    let evidence = evidence.canonicalize().unwrap();

    let first: &[&str] = &["pass", "directorio:pass"];
    let limited: &[&str] = &[
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:santiago",
        "end-terror",
        "directorio:pass",
    ];
    for (name, lead, space, target, label) in [
        (
            "havana-1st",
            first,
            "havana",
            "syndicate",
            "Assault · Operation",
        ),
        (
            "santiago-limited",
            limited,
            "santiago",
            "26july",
            "Assault · Limited Operation",
        ),
    ] {
        let root = tempfile::Builder::new()
            .prefix(&format!("{name}-"))
            .tempdir_in(&evidence)
            .unwrap()
            .keep();
        let socket = tempfile::tempdir().unwrap();
        let mut app = Native {
            cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
            save: root.join("task.json"),
            socket: socket.path().join("seat.sock"),
            root,
            step: 0,
            session: Default::default(),
            settled: None,
        };
        eprintln!("card 17 {name} Assault evidence: {}", app.root.display());
        // Seed 5, through the same checked submission as the seat; a transfer's
        // authorization is the giver's decision.
        let mut session = Session::create_seeded(&app.save, 5).unwrap();
        for action in lead {
            let view = session.observe();
            let id = format!("{}:{action}", view.revision);
            let owner = view
                .choices
                .iter()
                .find(|c| c.id == id)
                .map_or(view.owner, |c| c.owner);
            session.submit(owner, view.revision, &id).unwrap();
        }
        drop(session);
        app.launch_size("3840x2160");
        let menu = app.table();
        assert_eq!(menu["observation"]["owner"], "Government");
        assert_eq!(menu["observation"]["resources"][0], 6);
        assert_eq!(menu["observation"]["current_card"], 17);
        let open = menu["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"].as_str().unwrap().ends_with(":government:assault"))
            .unwrap();
        assert_eq!(open["label"], label);
        assert_eq!(open["supported"], true);
        pin(&mut app, "government:assault");
        app.capture("assault-option");
        app.choose("government:assault");
        let prompt = app.table();
        // A Limited Assault is named so, as a Limited Construct is (repair C of #521).
        let heading = if space == "havana" {
            "Government · Assault"
        } else {
            "Government · Limited Assault"
        };
        assert_eq!(choice_part(&prompt, "choice-heading")["text"], heading);
        // The panel names the role Government holds on the track.
        let role = if space == "havana" {
            "1st Eligible"
        } else {
            "2nd Eligible"
        };
        let subtitle = choice_part(&prompt, "choice-subtitle")["text"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(
            subtitle.starts_with(&format!("{role} on card 17 · Government has 6 Resources")),
            "{subtitle}"
        );
        assert_eq!(target_state(&prompt, space), "selectable");
        app.capture("assault-opened");

        let revision = prompt["observation"]["revision"].as_u64().unwrap();
        app.activate(&format!("space:{space}"), revision);
        let pinned = app.table();
        assert_eq!(
            pinned["observation"], prompt["observation"],
            "a look decides nothing"
        );
        let briefing = popover_text(&pinned);
        if space == "havana" {
            assert!(briefing.contains("6 Troops + 4 Police = 10"), "{briefing}");
            assert!(
                briefing.contains("Havana: 1 Syndicate Casino open → closed"),
                "{briefing}"
            );
        } else {
            assert!(briefing.contains("2 Troops + 1 Police = 3"), "{briefing}");
            assert!(briefing.contains("1 Active, 1 Underground"), "{briefing}");
        }
        assert!(
            briefing.contains("Government Resources 6 → 4"),
            "{briefing}"
        );
        app.capture("payment-preview");
        app.choose(&format!("assault:{space}:{target}"));
        let paid = app.table()["observation"].clone();
        assert_eq!(paid["resources"][0], 4);
        assert_eq!(paid["executing"], "Government");
        let offered_spaces = paid["choices"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| !c["site"].is_null())
            .count();
        if space == "santiago" {
            // A Limited Assault offers no second space and can no longer go back.
            assert_eq!(offered_spaces, 0);
            assert!(
                paid["choices"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|c| !c["id"].as_str().unwrap().ends_with(":back-to-choice"))
            );
            let santiago = paid["spaces"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["id"] == "santiago")
                .unwrap();
            let m26: Vec<_> = santiago["pieces"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|p| p["faction"] == "M26")
                .collect();
            assert_eq!(m26.len(), 1);
            assert_eq!(m26[0]["state"], "Underground");
            assert_eq!(m26[0]["count"], 1);
        } else {
            assert!(offered_spaces > 0);
        }
        app.capture("paid");

        app.quit();
        app.launch_size("3840x2160");
        assert_eq!(app.observe()["observation"], paid);
        pin(&mut app, "end-assault");
        app.capture("finish-briefing");
        app.choose("end-assault");
        let finished = app.table();
        let after = &finished["observation"];
        assert_eq!(after["resources"], paid["resources"]);
        assert_eq!(after["spaces"], paid["spaces"]);
        let actions = finished["table"]["eligibility"]["track"]["actions"]
            .as_array()
            .unwrap();
        let assault = actions.last().unwrap();
        assert_eq!(assault["faction"], "Government");
        if space == "havana" {
            assert_eq!(after["owner"], "Syndicate");
            assert_eq!(after["next"]["role"], "2nd Eligible");
            assert_eq!(
                after["next"]["options"],
                json!(["Pass", "Limited Operation"])
            );
            assert_eq!(assault["category"], "Operation Only");
        } else {
            assert!(after["next"].is_null(), "{}", after["next"]);
            assert_eq!(assault["category"], "Limited Operation");
            // The settled card shows Government's Assault, not 26July's Terror.
            assert_eq!(
                choice_part(&finished, "execution-heading")["text"],
                "Government · Limited Assault ended"
            );
        }
        assert_eq!(after["current_card"], 17);
        app.capture("finished");
        app.quit();
    }
}
