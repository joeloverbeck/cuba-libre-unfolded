use super::*;
use cuba_libre_unfolded::save::Session;
use std::fs;
use unfolded_record_replacement::previous_path;

/// Both texts of the Alberto Bayo Event, played to card end by `finish_event`.
const TEXTS: [&str; 2] = ["shaded", "unshaded"];

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained card tags and table"]
fn native_card_advance_reopens_both_event_results_and_commits_once() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-128"));
    fs::create_dir_all(&evidence).unwrap();
    let evidence = evidence.canonicalize().unwrap();
    for text in TEXTS {
        let root = tempfile::Builder::new()
            .prefix(&format!("{text}-"))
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
        eprintln!("{text} card advance evidence: {}", app.root.display());
        finish_event(&app.save, text);
        let saved = fs::read(&app.save).unwrap();
        let prior = fs::read(previous_path(&app.save)).unwrap();
        let random = Session::open(&app.save, None)
            .unwrap()
            .game()
            .random_state();
        assert_missing_or_changed_face_is_recoverable(&app, &saved, &prior, "card-19.png");

        app.launch_size("3840x2160");
        let end = app.observe()["observation"].clone();
        assert_eq!(end["kidnap"]["die"], 5);
        assert_eq!(end["resources"][0], 1);
        let revision = end["revision"].as_u64().unwrap();
        assert_eq!(end["current_card"], 17);
        assert_eq!(end["preview_card"], 18);
        assert_eq!(end["draw_count"], 34);
        // The piles at rest on card 17 (#143): 18 played with it, 34 in the deck.
        let resting = app.request(json!({"op":"settle"}), true);
        let resting = if resting["table"].is_null() {
            app.observe()
        } else {
            resting
        };
        card_piles::assert_piles(&resting, 18, 34, 17, 18);
        app.capture("card-17-result");
        card_piles::assert_piles_drawn(&app, "card-17-result", &resting);
        // Both cards read through their tags (#139).
        for (slot, number) in [("card:current", 17), ("card:preview", 18)] {
            app.activate(slot, revision);
            let tag = app.table();
            assert_card_tag_placed(&tag, slot);
            assert_eq!(tag["table"]["card"]["shown"]["number"], number);
            app.capture(&format!("card-17-tag-{number}"));
            close_card_tag(&mut app);
        }
        app.quit();

        app.launch_size("3840x2160");
        assert_eq!(app.observe()["observation"], end);
        // A restart before the advance shows the same piles.
        app.request(json!({"op":"settle"}), true);
        let restarted = app.table();
        card_piles::assert_piles(&restarted, 18, 34, 17, 18);
        assert_eq!(restarted["table"]["piles"], resting["table"]["piles"]);
        let opening = app.choose("advance-card");
        // The advance shows the new resting state: 19 and 33.
        card_piles::assert_piles(&opening, 19, 33, 18, 19);
        let after = &opening["observation"];
        assert_eq!(after["revision"], revision + 1);
        assert_eq!(after["current_card"], 18);
        assert_eq!(after["preview_card"], 19);
        assert_eq!(after["draw_count"], 33);
        assert_eq!(
            after["played_cards"].as_array().unwrap().last().unwrap(),
            17
        );
        assert!(after.get("draw_deck").is_none());
        assert_eq!(after["capabilities"], json!([]));
        assert_eq!(after["owner"], "Government");
        assert_eq!(after["eligibility"]["first"], "Government");
        assert_eq!(after["eligibility"]["second"], "Syndicate");
        assert_eq!(
            choice_part(&opening, "choice-heading")["text"],
            "Government's decision"
        );
        assert_eq!(after["eligible"], json!([true, false, false, true]));
        assert_eq!(
            after["eligibility"]["event_restriction"],
            if text == "shaded" {
                json!({"faction": "M26", "through_card": 18})
            } else {
                Value::Null
            }
        );
        for key in [
            "spaces",
            "available",
            "resources",
            "resolved",
            "kidnap",
            "standings",
        ] {
            assert_eq!(after[key], end[key], "{key}");
        }
        assert_eq!(
            Session::open(&app.save, None)
                .unwrap()
                .game()
                .random_state(),
            random
        );
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
        app.capture("card-18-government-opening");
        card_piles::assert_piles_drawn(&app, "card-18-government-opening", &opening);
        app.activate("option:government:assault", revision + 1);
        let briefing = app.table();
        let briefing_text = tag_text(&briefing["table"]["briefing"]);
        assert!(
            briefing_text.contains("2 Resources per space"),
            "{briefing_text}"
        );
        assert!(
            briefing_text.contains("1 Resource and needs a Resource transfer"),
            "{briefing_text}"
        );
        assert!(
            briefing_text.contains("Finish needs at least one paid space"),
            "{briefing_text}"
        );
        app.capture("card-18-assault-briefing");
        for (slot, number) in [("card:current", 18), ("card:preview", 19)] {
            app.activate(slot, revision + 1);
            let tag = app.table();
            assert_card_tag_placed(&tag, slot);
            assert_eq!(tag["table"]["card"]["shown"]["number"], number);
            app.capture(&format!("card-18-tag-{number}"));
            close_card_tag(&mut app);
        }
        app.quit();

        let advanced = fs::read(&app.save).unwrap();
        app.launch_size("3840x2160");
        assert_eq!(app.observe()["observation"], *after);
        for request in [
            json!({"op":"activate","revision":revision,"choice":format!("{revision}:advance-card")}),
            json!({"op":"activate","revision":revision+1,"choice":format!("{}:advance-card", revision+1)}),
        ] {
            app.request(request, false);
        }
        assert_eq!(app.observe()["observation"], *after);
        assert_eq!(fs::read(&app.save).unwrap(), advanced);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
        // A restart after the advance shows the saved cards at rest.
        app.request(json!({"op":"settle"}), true);
        let resumed = app.table();
        card_piles::assert_piles(&resumed, 19, 33, 18, 19);
        assert_eq!(resumed["table"]["piles"], opening["table"]["piles"]);
        app.capture("card-18-restarted");
        card_piles::assert_piles_drawn(&app, "card-18-restarted", &resumed);
        {
            let action = "government:assault";
            let current = app.table()["observation"]["revision"].as_u64().unwrap();
            app.activate(&format!("option:{action}"), current);
            app.choose(action);
        }
        // Government has 1 Resource and a space costs 2: Santiago is blocked on the
        // map (#169). Its popover gives the reason and offers no button, and the
        // payment itself is refused with nothing changed.
        let pending = app.table()["observation"].clone();
        let payment_revision = pending["revision"].as_u64().unwrap();
        let active = fs::read(&app.save).unwrap();
        let previous = fs::read(previous_path(&app.save)).unwrap();
        app.activate("space:santiago", payment_revision);
        let blocked = app.table();
        let row = &blocked["table"]["popover"]["card"]["rows"][0];
        assert_eq!(row["mark"], "not-yet", "{row}");
        assert!(row["button"].is_null(), "{row}");
        assert!(
            row["lines"][0][1]
                .as_str()
                .unwrap()
                .contains("1 Resource and cannot pay 2 Resources"),
            "{row}"
        );
        app.request(
            json!({"op":"activate","revision":payment_revision,
                "choice":format!("{payment_revision}:assault:santiago:26july")}),
            false,
        );
        let refused = app.observe();
        assert_eq!(refused["observation"], pending);
        assert_eq!(fs::read(&app.save).unwrap(), active);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), previous);
        app.capture("unfunded-assault-payment-refused");
        // Close Santiago's popover, which would win over Finish Assault's briefing.
        let current = app.table()["observation"]["revision"].as_u64().unwrap();
        app.request(json!({"op":"key","revision":current,"key":"Escape"}), true);
        app.request(json!({"op":"settle"}), true);

        // Finish before a paid space is refused with nothing changed (R 2.3.4, 3.1, 4.1;
        // developer clarification, #563); before its first effect Government may go back.
        let action = "end-assault";
        let current = app.table()["observation"]["revision"].as_u64().unwrap();
        app.activate(&format!("option:{action}"), current);
        let view = app.table();
        let end = view["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == format!("{current}:{action}"))
            .unwrap()
            .clone();
        assert_eq!(end["supported"], false, "{end}");
        assert!(
            end["explanation"]
                .as_str()
                .unwrap()
                .contains("Pay for a space on the map before finishing Assault"),
            "{end}"
        );
        app.capture("unpaid-assault-finish-refused");
        assert_eq!(fs::read(&app.save).unwrap(), active);
        let current = app.table()["observation"]["revision"].as_u64().unwrap();
        app.activate("option:back-to-choice", current);
        app.choose("back-to-choice");
        let back = app.table()["observation"].clone();
        assert_eq!(back["current_card"], 18);
        assert_eq!(back["resources"], after["resources"]);
        assert_eq!(back["spaces"], after["spaces"]);
        assert_eq!(back["available"], after["available"]);
        assert_eq!(back["owner"], "Government");
        app.capture("unpaid-assault-back");
        app.quit();
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained Pass and handoff"]
fn native_government_pass_credits_once_and_hands_first_choice_to_syndicate() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-129"));
    fs::create_dir_all(&evidence).unwrap();
    let evidence = evidence.canonicalize().unwrap();
    for text in TEXTS {
        let root = tempfile::Builder::new()
            .prefix(&format!("{text}-"))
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
        eprintln!("{text} Government Pass evidence: {}", app.root.display());
        finish_event(&app.save, text);

        app.launch_size("3840x2160");
        app.choose("advance-card");
        let opening = app.table()["observation"].clone();
        let revision = opening["revision"].as_u64().unwrap();
        let from = opening["resources"][0].as_u64().unwrap();
        assert_eq!(opening["kidnap"]["die"], 5);
        assert_eq!(from, 1);
        let to = from + 3; // R 2.3.3: both worked saves are below the R 1.8 cap.
        let balances = json!([
            to,
            opening["resources"][1],
            opening["resources"][2],
            opening["resources"][3]
        ]);
        let advanced = fs::read(&app.save).unwrap();
        let previous = fs::read(previous_path(&app.save)).unwrap();
        let random = Session::open(&app.save, None)
            .unwrap()
            .game()
            .random_state();
        app.quit();

        app.launch_size("3840x2160");
        assert_eq!(app.observe()["observation"], opening);
        app.capture("government-opening");
        if from == 1 {
            app.activate("option:government:assault", revision);
            let refusal = tag_text(&app.table()["table"]["briefing"]);
            assert!(refusal.contains("2 Resources per space"), "{refusal}");
            assert!(
                refusal.contains("1 Resource and needs a Resource transfer"),
                "{refusal}"
            );
            assert!(
                refusal.contains("needs a Resource transfer to pay for"),
                "{refusal}"
            );
            app.activate("option:government:transport", revision);
            let briefing = tag_text(&app.table()["table"]["briefing"]);
            assert!(
                briefing.contains("Operation in at least one space (R 4.1)"),
                "{briefing}"
            );
            assert!(
                briefing.contains("cannot pay 2 Resources for an Operation"),
                "{briefing}"
            );
            app.capture("government-special-activity-briefing");
        }
        app.activate("option:government:pass", revision);
        let preview = app.table();
        let briefing = tag_text(&preview["table"]["briefing"]);
        assert!(briefing.contains("Pass gains 3 Resources"), "{briefing}");
        assert!(briefing.contains(&format!("{from} → {to}")), "{briefing}");
        let notes = preview_notes(&preview, "government:pass");
        assert!(
            notes.contains("Syndicate now decides as 1st Eligible"),
            "{notes}"
        );
        assert!(!notes.contains("Available"), "{notes}");
        assert_eq!(preview["observation"], opening);
        assert_eq!(fs::read(&app.save).unwrap(), advanced);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), previous);
        app.capture("government-pass-preview");

        let pass = format!("{revision}:government:pass");
        app.request(
            json!({"op":"activate","revision":revision-1,"choice":pass}),
            false,
        );
        assert_eq!(app.observe()["observation"], opening);
        app.choose("government:pass");
        let handoff = app.table();
        let after = &handoff["observation"];
        assert_eq!(after["resources"], balances);
        assert_eq!(after["revision"], revision + 1);
        assert_eq!(after["owner"], "Syndicate");
        assert_eq!(after["eligibility"]["first"], "Syndicate");
        assert_eq!(after["eligibility"]["second"], Value::Null);
        assert_eq!(after["eligibility"]["government_box"], "Pass");
        assert_eq!(after["eligible"], opening["eligible"]);
        assert_eq!(
            after["recorded_resources"],
            json!([{"faction":"Government","from":from,"to":to}])
        );
        for key in [
            "current_card",
            "preview_card",
            "draw_count",
            "played_cards",
            "kidnap",
            "spaces",
            "available",
        ] {
            assert_eq!(after[key], opening[key], "{key}");
        }
        assert_eq!(
            choice_part(&handoff, "choice-heading")["text"],
            "Syndicate's decision"
        );
        let subtitle = choice_part(&handoff, "choice-subtitle")["text"]
            .as_str()
            .unwrap();
        assert!(subtitle.contains("1st Eligible on card 18"), "{subtitle}");
        // Government's Pass is the subtitle's rule note (#360, #359's Exception 1).
        let note = choice_part(&handoff, "choice-subtitle-note");
        assert_eq!(
            note["text"],
            format!("Government Passed · +3 Resources ({from} → {to})")
        );
        assert_eq!(note["line_kind"], "rule-note");
        let track = &handoff["table"]["eligibility"]["track"];
        let actions = track["actions"].as_array().unwrap();
        assert_eq!(actions.len(), 1, "{actions:?}");
        assert_eq!(actions[0]["faction"], "Government");
        assert_eq!(actions[0]["label"], "Pass");
        assert_eq!(actions[0]["category"], "Pass");
        assert!(
            track["rows"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["role"] != "2nd")
        );
        for action in [
            "pass",
            "event",
            "rally",
            "march",
            "terror",
            "construct",
            "profit",
            "muscle",
            "bribe",
        ] {
            let name = format!("option:syndicate:{action}");
            assert_eq!(choice_part(&handoff, &name)["part"], name);
        }
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), advanced);
        assert_eq!(
            Session::open(&app.save, None)
                .unwrap()
                .game()
                .random_state(),
            random
        );
        let committed = fs::read(&app.save).unwrap();
        app.capture("syndicate-opening");
        app.point("eligibility:action:0");
        let result = app.table();
        let tag = &result["table"]["eligibility"]["tag"];
        assert!(tag["body"].as_str().unwrap().contains("Government Passed"));
        app.capture("government-pass-record");
        app.activate("option:syndicate:terror", revision + 1);
        let briefing = tag_text(&app.table()["table"]["briefing"]);
        assert!(
            briefing.contains("No space has an Underground Syndicate Guerrilla"),
            "{briefing}"
        );
        assert!(briefing.contains("inspection only"), "{briefing}");
        app.capture("syndicate-terror-briefing");
        app.activate("option:syndicate:construct", revision + 1);
        let inspection = app.table();
        let briefing = tag_text(&inspection["table"]["briefing"]);
        assert!(
            briefing.contains("next Eligible faction in card order"),
            "{briefing}"
        );
        assert!(briefing.contains("5 Resources"), "{briefing}");
        app.capture("syndicate-construct-briefing");
        assert_eq!(inspection["observation"], *after);
        assert_eq!(fs::read(&app.save).unwrap(), committed);
        app.quit();

        app.launch_size("3840x2160");
        assert_eq!(app.observe()["observation"], *after);
        for request in [
            json!({"op":"activate","revision":revision,"choice":pass}),
            json!({"op":"activate","revision":revision+1,"choice":format!("{}:government:pass", revision+1)}),
        ] {
            app.request(request, false);
        }
        assert_eq!(app.observe()["observation"], *after);
        assert_eq!(fs::read(&app.save).unwrap(), committed);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), advanced);
        app.capture("syndicate-restarted");
        app.quit();
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained Pass preview and result"]
fn native_syndicate_pass_finishes_card_18_and_replays_after_both_handoffs() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-216"));
    fs::create_dir_all(&evidence).unwrap();
    let evidence = evidence.canonicalize().unwrap();
    let mut assault_handoff = None;
    for (assault, agent) in [(false, false), (true, true), (true, false)] {
        let name = match (assault, agent) {
            (true, true) => "after-assault-",
            (true, false) => "after-assault-human-",
            _ => "after-pass-",
        };
        let root = tempfile::Builder::new()
            .prefix(name)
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
        eprintln!("Syndicate Pass evidence: {}", app.root.display());
        match (assault, agent) {
            (false, _) => {
                finish_event(&app.save, "unshaded");
                app.launch_as_is("3840x2160");
                app.choose("advance-card");
                let revision = app.revision();
                app.activate("option:government:pass", revision);
                app.choose("government:pass");
            }
            (true, true) => {
                super::assault::fund_santiago(&app.save, 4);
                app.launch_as_is("3840x2160");
                for action in ["event:shaded", "resolve-shaded"] {
                    let revision = app.revision();
                    app.activate(&format!("option:{action}"), revision);
                    app.choose(action);
                }
                app.choose("advance-card");
                let revision = app.revision();
                app.activate("option:government:assault", revision);
                app.choose("government:assault");
                app.choose("assault:havana:syndicate");
                let revision = app.revision();
                app.activate("option:end-assault", revision);
                app.choose("end-assault");
                assault_handoff = Some((
                    fs::read(&app.save).unwrap(),
                    fs::read(previous_path(&app.save)).unwrap(),
                ));
            }
            (true, false) => {
                // The real client route already played this same Government Assault.
                let (save, prior) = assault_handoff.as_ref().expect("played Assault handoff");
                fs::write(&app.save, save).unwrap();
                fs::write(previous_path(&app.save), prior).unwrap();
                app.launch_as_is("3840x2160");
            }
        }
        let before = app.table()["observation"].clone();
        let revision = before["revision"].as_u64().unwrap();
        let pass_id = format!("{revision}:syndicate:pass");
        let saved = fs::read(&app.save).unwrap();
        let role = if assault {
            "2nd Eligible"
        } else {
            "1st Eligible"
        };
        assert_eq!(before["next"]["role"], role);
        assert_eq!(before["resources"][3], 15);
        if assault && !agent {
            app.point("eligibility:action:0");
            let observed = app.table();
            let parts = observed["table"]["eligibility"]["parts"]
                .as_array()
                .unwrap();
            let part = |name| parts.iter().find(|p| p["part"] == name).unwrap();
            let body = part("eligibility-tag-body");
            assert!(
                body["text"]
                    .as_str()
                    .unwrap()
                    .contains("Executing Assault without a Special Activity"),
                "{body}"
            );
            let [l, t, r, b] = rect_of(&body["bounds"]);
            let tag = part("eligibility-tag");
            let [tl, tt, tr, tb] = rect_of(&tag["bounds"]);
            assert!(l > tl && t > tt && r < tr && b < tb, "{body} in {tag}");
            app.capture("government-action");

            app.activate("option:syndicate:limited-operation", revision);
            let observed = app.table();
            assert_briefing_lines_fit(&observed);
            let options = choice_part(&observed, "briefing-value:2ND ELIGIBLE");
            assert_eq!(
                options["text"],
                "Government recorded Operation Only.\nSyndicate may Pass or take a Limited Operation."
            );
            app.capture("construct-briefing");
            fs::write(
                app.root.join("assault-handoff-copy-bounds.json"),
                serde_json::to_vec_pretty(&json!([tag, body, options])).unwrap(),
            )
            .unwrap();
        }
        app.activate("option:syndicate:pass", revision);
        let inspected = app.table();
        let briefing = tag_text(&inspected["table"]["briefing"]);
        assert!(
            briefing.contains("Syndicate Resources 15 → 16"),
            "{briefing}"
        );
        // Card 19's Eligibility is listed ON COMMIT, one item per faction (#360).
        assert!(
            briefing.contains("Syndicate · Eligible for card 19 · Passed"),
            "{briefing}"
        );
        assert_eq!(inspected["observation"], before);
        assert_eq!(fs::read(&app.save).unwrap(), saved);
        app.capture("syndicate-pass-preview");
        if agent {
            let player = app.seat_agent(super::faction_seats::SYNDICATE, "syndicate");
            let (code, told) = app.ask(&["observe", &player]);
            assert_eq!(code, 0, "{told}");
            assert_eq!(told["view"]["decision"]["yours"], true);
            let pass = told["view"]["choices"]
                .as_array()
                .unwrap()
                .iter()
                .find(|choice| choice["id"] == pass_id)
                .unwrap();
            assert_eq!(pass["supported"], true);
            assert_eq!(pass["preview"]["resources"][0]["to"], 16);
            app.offers_nothing();
            app.key("Escape");
            app.decide(&player, "syndicate:pass", "applied");
            let (code, told) = app.ask(&["observe", &player]);
            assert_eq!(code, 0, "{told}");
            assert_eq!(told["view"]["decision"]["stands"], "card");
            assert_eq!(told["view"]["decision"]["yours"], false);
            let report = told["view"]["results"].as_array().unwrap().last().unwrap();
            assert_eq!(report["headline"], "Syndicate Passes");
            assert_eq!(report["role"], role);
            assert_eq!(report["complete"], true);
            assert_eq!(report["summary"], "Syndicate receives 1 Resource, 15 → 16.");
            let edition = app.table();
            assert_eq!(edition["table"]["newspaper"]["open"]["report"], *report);
            fs::write(
                app.root.join("faction-client-after-pass.json"),
                serde_json::to_vec_pretty(&told).unwrap(),
            )
            .unwrap();
            app.capture("syndicate-pass-edition");
            app.key("Escape");
            app.decide(&player, "syndicate:pass", "refused");
        } else {
            let committed = app.press_by_keyboard(&pass_id);
            assert!(committed["table"]["newspaper"]["open"].is_null());
        }
        let table = app.table();
        let after = &table["observation"];
        assert_eq!(after["revision"], revision + 1);
        assert_eq!(after["resources"][3], 16);
        assert_eq!(after["standings"][3]["score"], if assault { 2 } else { 3 });
        assert_eq!(after["eligible"], json!([!assault, true, true, true]));
        assert!(after["eligibility"]["event_restriction"].is_null());
        assert_card_advance_is_the_only_choice(after);
        assert_eq!(after["capabilities"], json!([]));
        assert_eq!(after["cards"]["current"]["status"], "Unexecuted");
        assert_eq!(
            choice_part(&table, "execution-heading")["text"],
            "Syndicate · passed"
        );
        // #365: Syndicate's Pass income, the standing it moved and its box under
        // DONE, its note after. Its score is its open Casinos (3, or 2 once the
        // Assault closed Havana's), and its margin the lesser of open Casinos − 7
        // and Resources − 30 (R 7.2): the Resource term binds, so 15 → 16 Resources
        // moves it −15 → −14 (W4).
        let open = if assault { 2 } else { 3 };
        let done = done_items(&table);
        assert_eq!(
            done[..3],
            [
                "Syndicate Resources 15 → 16".to_owned(),
                format!("Syndicate {open} → {open} (margin -15 → -14)"),
                "Recorded Pass (R 2.3.3)".to_owned()
            ]
        );
        assert_eq!(
            note_words(&table, "ended-note:pact"),
            "Pact Capability inactive."
        );
        let result = choice_part(&table, "resources-record:syndicate");
        assert_eq!(result["line_kind"], "done-result");
        let [_, top, _, bottom] = rect_of(&result["bounds"]);
        assert!(bottom - top < 40., "{result}");
        if assault && !agent {
            fs::write(
                app.root.join("pass-result-copy-bounds.json"),
                serde_json::to_vec_pretty(result).unwrap(),
            )
            .unwrap();
        }
        let track = &table["table"]["eligibility"]["track"];
        assert_eq!(track["adjusted"], true);
        let rows = track["rows"].as_array().unwrap();
        let statuses: Vec<_> = rows
            .iter()
            .map(|row| {
                (
                    row["faction"].as_str().unwrap(),
                    row["eligible"].as_bool().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            statuses,
            [
                ("M26", true),
                ("Directorio", true),
                ("Syndicate", true),
                ("Government", !assault)
            ]
        );
        for key in [
            "current_card",
            "preview_card",
            "draw_count",
            "deck",
            "played_pile",
            "spaces",
            "available",
        ] {
            assert_eq!(after[key], before[key], "{key}");
        }
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
        let committed = fs::read(&app.save).unwrap();
        app.capture("syndicate-pass-complete");
        app.quit();

        app.launch_size("3840x2160");
        assert_eq!(app.observe()["observation"], *after);
        for (at, id) in [
            (revision, pass_id),
            (revision + 1, format!("{}:syndicate:pass", revision + 1)),
        ] {
            app.request(json!({"op":"activate","revision":at,"choice":id}), false);
        }
        assert_eq!(app.observe()["observation"], *after);
        assert_eq!(fs::read(&app.save).unwrap(), committed);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
        app.capture("syndicate-pass-restarted");
        app.quit();
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the card 19 table and tags"]
fn native_manifesto_advance_lands_the_cards_and_reopens_the_same_decision() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-239"));
    fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("manifesto-advance-")
        .tempdir_in(evidence.canonicalize().unwrap())
        .unwrap()
        .keep();
    let prepared = root.join("prepared.json");
    finish_event(&prepared, "shaded");
    let mut session = Session::open(&prepared, None).unwrap();
    for action in ["advance-card", "government:pass"] {
        let seen = session.observe();
        session
            .submit(
                seen.owner,
                seen.revision,
                &format!("{}:{action}", seen.revision),
            )
            .unwrap();
    }
    let seen = session.observe();
    session
        .publish_as_human(
            cuba_libre_unfolded::Faction::Syndicate,
            seen.revision,
            18,
            "We will wait for the next card.",
        )
        .unwrap();
    session
        .submit(
            seen.owner,
            seen.revision,
            &format!("{}:syndicate:pass", seen.revision),
        )
        .unwrap();
    drop(session);

    let saved = fs::read(&prepared).unwrap();
    let prior = fs::read(previous_path(&prepared)).unwrap();
    let mut app = advance_run(&root, "keyboard", &saved, &prior);
    assert_missing_or_changed_face_is_recoverable(&app, &saved, &prior, "card-20.png");
    app.launch_size("3840x2160");
    let ending = app.observe();
    let revision = ending["observation"]["revision"].as_u64().unwrap();
    card_piles::assert_piles(&ending, 19, 33, 18, 19);
    assert_card_advance_is_the_only_choice(&ending["observation"]);
    let label = choice_part(&ending, "advance-card-label");
    assert_eq!(label["text"], "Advance to Sierra Maestra Manifesto");
    let [_, top, _, bottom] = rect_of(&label["bounds"]);
    assert!(bottom - top < 40., "{label}");
    app.capture("card-18-advance-control");
    app.quit();

    let mut pointer = advance_run(&root, "pointer", &saved, &prior);
    pointer.launch_size("3840x2160");
    commit_advance(&mut pointer, revision);
    pointer.request(json!({"op":"settle"}), true);
    let clicked = pointer.table();
    card_piles::assert_piles(&clicked, 20, 32, 19, 20);
    pointer.quit();

    app.launch_size("3840x2160");
    let advanced = app.press_by_keyboard(&format!("{revision}:advance-card"));
    assert_eq!(advanced["observation"]["revision"], revision + 1);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    let landed = app.table();
    assert_eq!(landed["observation"], clicked["observation"]);
    card_piles::assert_piles(&landed, 20, 32, 19, 20);
    assert_eq!(landed["observation"]["owner"], "M26");
    assert_eq!(
        landed["observation"]["eligible"],
        json!([true, true, true, true])
    );
    assert_eq!(
        landed["table"]["notice"],
        "Sierra Maestra Manifesto is current. 26July is 1st Eligible. Saved."
    );
    assert!(
        choice_part(&landed, "choice-subtitle")["text"]
            .as_str()
            .unwrap()
            .contains("1st Eligible on card 19")
    );
    assert_eq!(
        choice_part(&landed, "section:event")["text"],
        "EVENT · CARD 19, SIERRA MAESTRA MANIFESTO"
    );
    app.capture("manifesto-landed");
    card_piles::assert_piles_drawn(&app, "manifesto-landed", &landed);

    for (slot, number, title, kind, status) in [
        (
            "card:current",
            19,
            "19 · Sierra Maestra Manifesto",
            "Single",
            "Event open to 26July as 1st Eligible",
        ),
        (
            "card:preview",
            20,
            "20 · The Twelve",
            "DualUse",
            "Event not yet open: this card is played after card 19",
        ),
    ] {
        app.activate(slot, revision + 1);
        let tagged = app.table();
        assert_card_tag_placed(&tagged, slot);
        let shown = &tagged["table"]["card"]["shown"];
        assert_eq!(shown["number"], number);
        assert_eq!(shown["title"], title);
        let card = if number == 19 { "current" } else { "preview" };
        assert_eq!(tagged["observation"]["cards"][card]["kind"], kind);
        assert_eq!(
            tagged["observation"]["cards"][card]["words"]["status"],
            status
        );
        app.capture(&format!("card-19-tag-{number}"));
        close_card_tag(&mut app);
    }
    let played = landed["observation"]["played_pile"]["cards"]
        .as_array()
        .unwrap();
    assert_eq!(played[0]["title"], "Sierra Maestra Manifesto");
    assert_eq!(played[1]["title"], "Pact of Caracas");
    assert_eq!(landed["observation"]["deck"]["face_down"], 31);

    app.point("pile:played");
    let shown = app.table();
    let played = &shown["table"]["pile_tag"]["shown"];
    assert_eq!(played["ledger"][0][1], "20 · current card on top");
    let columns = played["columns"].as_array().unwrap();
    assert_eq!(
        columns
            .iter()
            .map(|c| c.as_array().unwrap().len())
            .collect::<Vec<_>>(),
        [10, 10]
    );
    assert_eq!(columns[0][0], "19 · Sierra Maestra Manifesto · current");
    assert_eq!(columns[0][1], "18 · Pact of Caracas");
    app.capture("manifesto-played-history");

    app.point("pile:deck");
    let shown = app.table();
    let deck = &shown["table"]["pile_tag"]["shown"];
    assert_eq!(deck["ledger"][0][1], "32 · counts the preview");
    assert_eq!(deck["ledger"][1][1], "31");
    app.capture("manifesto-draw-deck");

    let saved_after = app.save_bytes();
    for action in ["m26:event", "pass", "terror"] {
        app.activate(&format!("option:{action}"), revision + 1);
        let inspect = app.table();
        assert_eq!(inspect["table"]["choice"]["pinned"], action);
        assert_eq!(inspect["observation"], landed["observation"]);
        assert_briefing_lines_fit(&inspect);
        app.capture(&format!("manifesto-option-{}", action.replace(':', "-")));
        assert_eq!(
            inspect["table"]["controls"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["name"] == format!("{}:m26:event", revision + 1)),
            action == "m26:event"
        );
        assert_eq!(app.save_bytes(), saved_after);
    }
    app.key("Escape");
    app.key("KeyR");
    let read = app.table();
    let history = &read["table"]["proclamations"];
    assert_eq!(history["documents"][0]["card"], 18);
    assert_eq!(
        history["documents"][0]["text"],
        "We will wait for the next card."
    );
    assert_eq!(history["unread"], 0);
    app.capture("manifesto-carried-proclamation");
    app.key("Escape");

    app.quit();
    app.launch_size("3840x2160");
    let resumed = app.observe();
    assert_eq!(resumed["observation"], landed["observation"]);
    card_piles::assert_piles(&resumed, 20, 32, 19, 20);
    assert!(resumed["table"]["piles"]["advance"].is_null());
    assert_eq!(
        resumed["table"]["proclamations"]["documents"],
        history["documents"]
    );
    app.capture("manifesto-resumed-at-rest");
    app.activate("option:m26:event", revision + 1);
    app.choose("m26:event");
    let pending = app.table();
    assert_eq!(pending["observation"]["owner"], "M26");
    assert_eq!(pending["observation"]["executing"], "M26");
    assert_eq!(pending["observation"]["event_executor"], "M26");
    assert_eq!(pending["observation"]["manifesto"]["declines"], json!([]));
    app.capture("manifesto-executed-by-pointer");
    app.quit();
}

fn preview_notes(reply: &Value, action: &str) -> String {
    let view = &reply["observation"];
    let id = format!("{}:{action}", view["revision"]);
    view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|choice| choice["id"] == id)
        .unwrap()["preview"]["notes"]
        .to_string()
}

/// Plays the Alberto Bayo Event's `text` to card end from the opening save at `path`,
/// or from a new save there with seed 2. Seed 2 rolls the Kidnap die 5, which leaves
/// Government 1 Resource (R 4.3.3), too few to pay for an Assault space on card 18.
pub(super) fn finish_event(path: &Path, text: &str) {
    let mut session = if path.exists() {
        Session::open(path, None)
    } else {
        Session::create_seeded(path, 2)
    }
    .unwrap();
    let resolution = if text == "shaded" {
        "resolve-shaded"
    } else {
        "rally:beneficiary:directorio"
    };
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        &format!("event:{text}"),
        resolution,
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

pub(super) fn assert_card_advance_is_the_only_choice(view: &Value) {
    let choices = view["choices"].as_array().unwrap();
    assert_eq!(choices.len(), 1, "{choices:?}");
    assert_eq!(
        choices[0]["id"],
        format!("{}:advance-card", view["revision"])
    );
    assert_eq!(choices[0]["supported"], true);
}

fn assert_missing_or_changed_face_is_recoverable(
    app: &Native,
    saved: &[u8],
    prior: &[u8],
    face: &str,
) {
    let wrong_cards = tempfile::tempdir().unwrap();
    for name in [
        "card-17.png",
        "card-18.png",
        "card-19.png",
        "card-20.png",
        "card-21.png",
        "card-22.png",
        "card-23.png",
        "cuba-libre-card-back.png",
    ] {
        if name != face {
            fs::copy(app.cards.join(name), wrong_cards.path().join(name)).unwrap();
        }
    }
    let fresh = app.root.join("never-created.json");
    for problem in ["missing", "changed"] {
        if problem == "changed" {
            let mut bytes = fs::read(app.cards.join(face)).unwrap();
            bytes[100] ^= 1;
            fs::write(wrong_cards.path().join(face), bytes).unwrap();
        }
        for (save, kind) in [(&app.save, "existing"), (&fresh, "fresh")] {
            let output = probe_card_admission(wrong_cards.path(), save);
            fs::write(
                app.root.join(format!("{problem}-{face}-{kind}.stderr")),
                &output.stderr,
            )
            .unwrap();
            let reason = String::from_utf8_lossy(&output.stderr);
            assert!(!output.status.success(), "{problem} {face} was accepted");
            assert!(
                reason.contains(face) && reason.contains("--cards"),
                "{reason}"
            );
        }
        assert_eq!(fs::read(&app.save).unwrap(), saved);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), prior);
        assert!(!fresh.exists());
        assert!(!previous_path(&fresh).exists());
    }
}

/// A launch probe owns a separate socket, including while the table under test serves.
fn probe_card_admission(cards: &Path, save: &Path) -> std::process::Output {
    let probe = tempfile::tempdir().unwrap();
    let socket = probe.path().join("seat.sock");
    let output = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
        .arg("--cards")
        .arg(cards)
        .arg("--save")
        .arg(save)
        .arg("--agent-seat")
        .arg("--socket")
        .arg(&socket)
        .output()
        .unwrap();
    if output.status.success() {
        let _ = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
            .arg("seat")
            .arg(&socket)
            .arg(r#"{"op":"quit"}"#)
            .output();
    }
    output
}

/// One run of the card advance regression: its own copy of the save as it stood on
/// card 17 with its recovery record, launched at the owner's display size.
fn advance_run(root: &Path, name: &str, saved: &[u8], prior: &[u8]) -> NativeRun {
    let socket = tempfile::tempdir().unwrap();
    let app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        save: root.join(format!("{name}.json")),
        socket: socket.path().join("seat.sock"),
        root: root.join(name),
        step: 0,
        session: Default::default(),
        settled: None,
    };
    fs::create_dir_all(&app.root).unwrap();
    fs::write(&app.save, saved).unwrap();
    fs::write(previous_path(&app.save), prior).unwrap();
    NativeRun {
        app,
        _socket: socket,
    }
}

/// Commits the advance and returns the reply, without waiting for the cards.
fn commit_advance(app: &mut Native, revision: u64) -> Value {
    let done = app.request(
        json!({"op":"activate","revision":revision,"choice":format!("{revision}:advance-card")}),
        true,
    );
    assert_eq!(done["status"], "activated", "{done}");
    done
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; play Raúl's no-Cash Rally at 4K"]
fn native_raul_paid_rally_without_cash_reopens_and_hands_off() {
    use super::{
        construct::choose_row,
        map_keys::{press, tab_to},
        space_reason::hover,
    };

    let mut app = available_forces::unlaunched("raul-rally-", "issue-453");
    super::fangio_rally::setup_two_casino_no_cash_shaded_handoff(&app.save);
    {
        let mut session = Session::open(&app.save, None).unwrap();
        submit_setup(&mut session, &["directorio:pass"]);
    }

    app.launch_size("3840x2160");
    let settled = app.settle();
    let at = settled["observation"]["revision"].as_u64().unwrap();
    commit_advance(&mut app, at);
    let landed = app.settle();
    card_piles::assert_piles(&landed, 23, 29, 22, 23);
    choose_row(&mut app, "rally");
    let unfunded = app.table();
    assert_eq!(unfunded["observation"]["cash_available"], 4);
    assert_eq!(unfunded["observation"]["executing"], "M26");
    assert_eq!(unfunded["observation"]["resources"][1], 0);
    hover(
        &mut app,
        "sierra-maestra",
        "blocked",
        Some("Needs 1 26July Resource."),
        "raul-rally-unaffordable",
    );
    hover(
        &mut app,
        "la-habana",
        "not-involved",
        Some("Passive Support blocks Rally."),
        "raul-rally-support-exclusion",
    );

    choose_row(&mut app, "transfer");
    app.choose("ask:0:3");
    app.choose("wait");
    let withdrawn = app.choose("back-to-choice");
    assert!(withdrawn["observation"]["paid_rally"].is_null());
    assert_eq!(
        withdrawn["observation"]["resources"],
        unfunded["observation"]["resources"]
    );

    choose_row(&mut app, "rally");
    choose_row(&mut app, "transfer");
    app.choose("ask:0:3");
    let funded = app.choose("authorize:3");
    assert_eq!(funded["observation"]["resources"][1], 3);

    let mut recovery = available_forces::unlaunched("raul-rally-recovery-", "issue-453");
    fs::write(&recovery.save, app.save_bytes()).unwrap();

    let player = app.seat_agent("F2", "26july");
    let (_, reply) = app.ask(&["observe", &player]);
    let seat = &reply["view"];
    assert_eq!(seat["decision"]["faction"], "M26");
    assert_eq!(
        seat["state"]["space_reasons"],
        funded["observation"]["space_reasons"]
    );
    assert!(seat["choices"].as_array().unwrap().iter().any(|choice| {
        choice["id"]
            .as_str()
            .unwrap()
            .ends_with(":paid-rally:sierra-maestra:place:4")
            && choice["supported"] == true
    }));
    app.key("F2");

    tab_to(&mut app, "space:sierra-maestra");
    let opened = press(&mut app, "Enter", "space:sierra-maestra");
    assert_eq!(opened["table"]["popover"]["kind"], "paid-rally");
    tab_to(&mut app, "popover:quantity:4");
    let previewed = press(&mut app, "Enter", "popover:quantity:4");
    let pop = &previewed["table"]["popover"]["card"];
    assert!(
        pop["subtitle"]
            .as_str()
            .unwrap()
            .starts_with("26July Rally")
    );
    assert_eq!(pop["rally"]["preview"]["resources"], json!([3, 2]));
    assert_eq!(pop["rally"]["preview"]["here"], json!([0, 4]));
    app.capture("raul-rally-sierra-maestra-preview");
    tab_to(&mut app, "popover:commit");
    let paid = press(&mut app, "Enter", "popover:commit");
    assert_eq!(paid["observation"]["resources"][1], 2);
    choose_row(&mut app, "transfer");
    app.choose("ask:0:1");
    app.choose("wait");
    let at = app.revision();
    let withdraw = format!("{at}:paid-rally:withdraw");
    tab_to(&mut app, &withdraw);
    let continued = press(&mut app, "Enter", &withdraw);
    assert!(continued["observation"]["transfer"].is_null());
    assert_eq!(
        continued["observation"]["resources"],
        paid["observation"]["resources"]
    );
    assert_eq!(
        continued["observation"]["paid_rally"],
        paid["observation"]["paid_rally"]
    );
    let pending = continued["observation"].clone();
    hover(
        &mut app,
        "sierra-maestra",
        "not-involved",
        Some("Rally paid here (R 3.1)."),
        "raul-rally-space-paid",
    );
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], pending);
    let at = app.revision();
    app.activate("space:santiago", at);
    let exchange = app.activate("popover:row:exchange", at);
    let exchange_preview = &exchange["table"]["popover"]["card"]["rally"]["preview"];
    assert_eq!(exchange_preview["resources"], json!([2, 1]));
    assert_eq!(exchange_preview["here"], json!([2, 0]));
    assert_eq!(exchange_preview["bases_here"], json!([0, 1]));
    app.capture("raul-rally-santiago-exchange");
    let exchanged = app.activate("popover:commit", at);
    assert_eq!(exchanged["observation"]["resources"][1], 1);
    let at = app.revision();
    app.activate("space:matanzas", at);
    let exhausted = app.activate("popover:commit", at);
    assert_eq!(exhausted["observation"]["resources"][1], 0);
    assert!(
        exhausted["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|choice| { choice["supported"] != true || choice["site"].is_null() })
    );
    hover(
        &mut app,
        "santiago",
        "not-involved",
        Some("Rally paid here (R 3.1)."),
        "raul-rally-exhausted-paid",
    );
    hover(
        &mut app,
        "la-habana",
        "not-involved",
        Some("Passive Support blocks Rally."),
        "raul-rally-exhausted-excluded",
    );
    choose_row(&mut app, "paid-rally:finish");
    let handoff = app.table();
    let after = &handoff["observation"];
    assert_eq!(after["owner"], "Syndicate");
    assert_eq!(after["eligibility"]["m26_box"], "OperationOnly");
    assert_eq!(
        after["next"]["options"],
        json!(["Pass", "Limited Operation"])
    );
    assert!(after["eligibility"]["next_card"].is_null());
    assert_eq!(
        choice_part(&handoff, "choice-heading")["text"],
        "Syndicate · 2nd Eligible"
    );
    app.capture("raul-rally-syndicate-handoff");
    let syndicate = app.seat_agent("F4", "syndicate");
    let (_, reply) = app.ask(&["observe", &syndicate]);
    let view = &reply["view"];
    assert_eq!(view["decision"]["faction"], "Syndicate");
    assert!(
        view["decision"]["note"]
            .as_str()
            .unwrap()
            .contains("2nd Eligible")
    );
    let report = view["results"].as_array().unwrap().last().unwrap();
    assert_eq!(report["recorded"], "Operation Only");
    assert_eq!(
        report["spaces"],
        json!(["Sierra Maestra", "Santiago de Cuba", "Matanzas"])
    );
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(&app.settle()["observation"], after);
    app.quit();

    // The same played position also offers recovery at the Sierra Maestra Base.
    recovery.launch_size("3840x2160");
    let before = recovery.settle();
    let at = before["observation"]["revision"].as_u64().unwrap();
    recovery.activate("space:sierra-maestra", at);
    let recover = recovery.activate("popover:row:recover", at);
    let pop = &recover["table"]["popover"]["card"]["rally"];
    assert_eq!(pop["selected_action"], "paid-rally:sierra-maestra:flip:0");
    assert_eq!(pop["preview"]["resources"], json!([3, 2]));
    recovery.capture("raul-rally-sierra-maestra-recovery");
    let recovered = recovery.activate("popover:commit", at);
    assert_eq!(recovered["observation"]["resources"][1], 2);
    assert_eq!(
        recovered["observation"]["spaces"],
        before["observation"]["spaces"]
    );
    recovery.quit();
}

#[test]
#[ignore = "requires private card faces and a Vulkan renderer"]
fn native_raul_cash_rally_reopens_launder_and_hands_off() {
    use super::{
        construct::choose_row,
        faction_seats::{DIRECTORIO, GOVERNMENT, M26, SYNDICATE, seat},
        map_keys::{press, tab_to},
    };

    let mut app = available_forces::unlaunched("raul-cash-rally-", "issue-454");
    super::fangio_rally::setup_shaded_fangio_cash_handoff(&app.save, 6_976_242_631_109_477_033);
    {
        let mut session = Session::open(&app.save, None).unwrap();
        submit_setup(
            &mut session,
            &[
                "directorio:rally",
                "paid-rally:camaguey-province:place:2",
                "paid-rally:finish",
                "paid-rally:decline-launder",
            ],
        );
    }

    app.launch_size("3840x2160");
    let at = app.revision();
    commit_advance(&mut app, at);
    let landed = app.settle();
    card_piles::assert_piles(&landed, 23, 29, 22, 23);
    let mut agent_rally_app = available_forces::unlaunched("raul-cash-rally-edition-", "issue-455");
    fs::write(&agent_rally_app.save, app.save_bytes()).unwrap();
    choose_row(&mut app, "rally");
    let before = app.table();
    assert_eq!(before["observation"]["resources"][1], 3);
    let havana_cash = |reply: &Value| {
        reply["observation"]["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|space| space["id"] == "havana")
            .unwrap()["cash"]
            .clone()
    };
    assert_eq!(havana_cash(&before)[0]["faction"], "Government");
    assert_eq!(havana_cash(&before)[1]["faction"], "Directorio");

    let m26 = app.seat_agent(M26, "26july");
    let government = app.seat_agent(GOVERNMENT, "government");
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let inspect_seats = |app: &mut Native, m26: &str, pending_launder: bool| {
        let at = app.revision();
        let view = app.table();
        assert_eq!(
            choice_part(&view, "pill:cash-transfer-label")["text"],
            "INSPECT"
        );
        let bytes = app.save_bytes();
        let previous = fs::read(previous_path(&app.save)).unwrap();
        for (seat_id, cash_transfer) in [
            (m26, true),
            (&government, true),
            (&directorio, true),
            (&syndicate, false),
        ] {
            let (_, reply) = app.ask(&["observe", seat_id]);
            let view = &reply["view"];
            assert_eq!(view["decision"]["faction"], "M26");
            let inspected = |action| {
                view["choices"].as_array().unwrap().iter().any(|choice| {
                    choice["id"] == format!("{at}:{action}") && choice["supported"] == false
                })
            };
            assert_eq!(inspected("cash-transfer"), cash_transfer);
            assert_eq!(
                inspected("paid-rally:launder:other"),
                pending_launder && seat_id == m26
            );
            assert!(!inspected("paid-rally:launder:own"));
            if cash_transfer {
                app.decide(seat_id, "cash-transfer", "refused");
            }
        }
        assert_eq!(app.save_bytes(), bytes);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), previous);
    };
    inspect_seats(&mut app, &m26, false);
    app.decide(&m26, "remove", "applied");
    assert!(!app.table()["observation"]["removal"].is_null());
    inspect_seats(&mut app, &m26, false);
    app.decide(&m26, "done-removal", "applied");
    let at = app.revision();
    app.activate("seat:26july:take-back", at);

    let at = app.revision();
    app.activate("space:sierra-maestra", at);
    let preview = app.activate("popover:quantity:4", at);
    let rally = &preview["table"]["popover"]["card"]["rally"]["preview"];
    assert_eq!(rally["resources"], json!([3, 2]));
    assert_eq!(rally["available"], json!([12, 8]));
    assert_eq!(rally["here"], json!([0, 4]));
    app.capture("raul-cash-rally-payment");
    let paid = app.activate("popover:commit", at);
    assert_eq!(havana_cash(&paid), havana_cash(&before));
    assert_eq!(
        choice_part(&paid, "rally-record:sierra-maestra")["text"],
        "Sierra Maestra · paid 1 Resource · placed 4 Underground Guerrillas"
    );

    choose_row(&mut app, "paid-rally:finish");
    let pending = app.table();
    let pending_obs = &pending["observation"];
    let at = pending_obs["revision"].as_u64().unwrap();
    assert_eq!(pending_obs["paid_rally"]["launder_pending"], true);
    assert_eq!(
        choice_part(&pending, "choice-heading")["text"],
        "26July · Launder"
    );
    for action in ["cash-transfer", "paid-rally:launder:other"] {
        assert_eq!(
            choice_part(&pending, &format!("pill:{action}-label"))["text"],
            "INSPECT"
        );
        app.activate(&format!("option:{action}"), at);
        let pinned = app.table();
        let text = tag_text(&pinned["table"]["briefing"]);
        let expected = if action == "cash-transfer" {
            ["Cash owner", "R 4.5.2", "inspection only"]
        } else {
            [
                "Government holds 1 Cash in Havana",
                "Directorio holds 1 Cash in Havana",
                "enable 26July",
            ]
        };
        assert!(expected.iter().all(|words| text.contains(words)), "{text}");
        app.capture(&format!("raul-inspect-{}", action.replace(':', "-")));
        let bytes = app.save_bytes();
        app.activate("choice-commit", at);
        assert_eq!(app.table()["table"]["slip"]["kind"], "refusal");
        assert_eq!(app.save_bytes(), bytes);
    }
    assert_eq!(&app.table()["observation"], pending_obs);

    let m26 = app.seat_agent(M26, "26july");
    let held = app.table();
    let held_line = choice_part(&held, "rally-launder-line")["text"]
        .as_str()
        .unwrap();
    assert!(
        held_line
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("26July decides Launder"),
        "{held_line}"
    );
    inspect_seats(&mut app, &m26, true);
    let bytes = app.save_bytes();
    app.decide(&m26, "paid-rally:launder:other", "refused");
    app.decide(&syndicate, "paid-rally:decline-launder", "refused");
    assert_eq!(app.save_bytes(), bytes);

    // Mixed human/agent seats while pending Launder is open: 26July thinking, Syndicate
    // at-table, Government and Directorio human.
    app.key(GOVERNMENT);
    app.key(DIRECTORIO);
    let mixed = app.settle_for_agents();
    assert_eq!(seat(&mixed, "M26")["state"], "thinking");
    assert_eq!(seat(&mixed, "Syndicate")["state"], "at-table");
    assert_eq!(seat(&mixed, "Government")["state"], "human");
    assert_eq!(seat(&mixed, "Directorio")["state"], "human");
    assert!(
        mixed["table"]["seat_cards"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["part"] == "seat-strip-title"),
        "expected seat-strip-title while agent holds 26July: {}",
        mixed["table"]["seat_cards"]["parts"]
    );
    app.offers_nothing();

    // Agent disconnect (`leave`) & reconnect (`join`) while pending Launder recovers exact
    // custody, choices, and accurate Rally seat brief.
    let (code, left) = app.ask(&["leave", &m26]);
    assert_eq!((code, &left["status"]), (0, &json!("left")), "{left}");
    let after_leave = app.settle_for_agents();
    assert_eq!(seat(&after_leave, "M26")["state"], "awaiting");
    let (code, rejoined) = app.ask(&["join", "26july"]);
    assert_eq!(
        (code, &rejoined["status"]),
        (0, &json!("joined")),
        "{rejoined}"
    );
    let m26_view = &rejoined["view"];
    assert_eq!(m26_view["revision"], at);
    assert_eq!(m26_view["decision"]["faction"], "M26");
    assert_eq!(m26_view["decision"]["yours"], true);
    assert_eq!(m26_view["state"]["cash"].as_array().unwrap().len(), 2);
    let m26_choices: Vec<&str> = m26_view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert!(
        m26_choices.contains(&format!("{at}:paid-rally:decline-launder").as_str())
            && m26_choices.contains(&format!("{at}:paid-rally:launder:other").as_str())
            && m26_choices.contains(&format!("{at}:cash-transfer").as_str())
            && !m26_choices
                .iter()
                .any(|c| c.ends_with(":paid-rally:launder:own")),
        "{m26_choices:?}"
    );
    let m26_rally_purpose = rejoined["brief"]["operations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|op| op["name"] == "Rally")
        .unwrap()["purpose"]
        .as_str()
        .unwrap();
    assert!(
        !m26_rally_purpose.contains("no Cash"),
        "{m26_rally_purpose}"
    );

    // Same-build reopen while pending Launder is open.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(&app.settle()["observation"], pending_obs);
    let m26_reopened = app.seat_agent(M26, "26july");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let _ = app.settle_for_agents();

    // Human takeover via keyboard `seat-strip:take-back` while an agent's decline-launder
    // choice is held behind a pinned briefing cancels the held choice without double-firing.
    app.activate("option:paid-rally:launder:other", at);
    app.decide(&m26_reopened, "paid-rally:decline-launder", "held");
    let _ = app.settled_table();
    app.capture("raul-launder-held-before-takeover");
    tab_to(&mut app, "seat-strip:take-back");
    press(&mut app, "Enter", "seat-strip:take-back");
    let after_takeback = app.settled_table();
    assert_eq!(seat(&after_takeback, "M26")["state"], "human");
    assert_eq!(after_takeback["observation"]["revision"], at);
    let (_, closed) = app.ask(&["observe", &m26_reopened]);
    assert_eq!(closed["status"], "closed");
    assert!(
        closed["reason"]
            .as_str()
            .unwrap()
            .contains("was not applied"),
        "{closed}"
    );
    app.key("Escape");

    // Human confirms Finish without laundering via keyboard -> fires once with no Edition.
    tab_to(&mut app, "option:paid-rally:decline-launder");
    let preview = press(&mut app, "Enter", "option:paid-rally:decline-launder");
    let text = tag_text(&preview["table"]["briefing"]);
    assert!(text.contains("Raúl remains open"), "{text}");
    app.capture("raul-finish-without-laundering");
    let decline = format!("{at}:paid-rally:decline-launder");
    tab_to(&mut app, &decline);
    press(&mut app, "Enter", &decline);
    let handoff = app.settle_for_agents();
    let handoff_obs = handoff["observation"].clone();
    assert_eq!(handoff_obs["revision"], at + 1);
    assert!(handoff["table"]["newspaper"]["open"].is_null());
    assert_eq!(handoff_obs["current_card"], 22);
    assert_eq!(handoff_obs["eligibility"]["m26_box"], "OperationOnly");
    assert!(handoff_obs["eligibility"]["next_card"].is_null());
    assert_eq!(havana_cash(&handoff), havana_cash(&before));
    app.capture("raul-cash-rally-syndicate-handoff");

    let (_, reply) = app.ask(&["observe", &syndicate]);
    let view = &reply["view"];
    assert_eq!(view["decision"]["faction"], "Syndicate");
    assert!(
        view["decision"]["note"]
            .as_str()
            .unwrap()
            .contains("2nd Eligible")
    );
    assert_eq!(
        handoff_obs["next"]["options"],
        json!(["Pass", "Limited Operation"])
    );
    let report = view["results"].as_array().unwrap().last().unwrap();
    assert_eq!(report["recorded"], "Operation Only");
    assert_eq!(report["spaces"], json!(["Sierra Maestra"]));
    assert_syndicate_handoff_reconnect_and_take_back(
        &mut app,
        &syndicate,
        "2nd Eligible",
        true,
        &view["choices"],
        &handoff_obs,
    );

    // Same-build reopen after declining Launder preserves Cash, single payment, and handoff.
    app.quit();
    app.launch_size("3840x2160");
    let reopened_handoff = app.settle();
    assert_eq!(reopened_handoff["observation"], handoff_obs);
    assert_eq!(havana_cash(&reopened_handoff), havana_cash(&before));
    app.quit();

    // Agent-held 26July commits Cash-bearing paid Rally + decline Launder -> factual Edition
    // opens for the human over Syndicate's 2nd Eligible decision.
    agent_rally_app.launch_size("3840x2160");
    let _ = agent_rally_app.settle();
    let agent_m26 = agent_rally_app.seat_agent(M26, "26july");
    for action in [
        "rally",
        "paid-rally:sierra-maestra:place:4",
        "paid-rally:finish",
        "paid-rally:decline-launder",
    ] {
        agent_rally_app.decide(&agent_m26, action, "applied");
    }
    let edition = agent_rally_app.settle_for_agents();
    let open_edition = &edition["table"]["newspaper"]["open"];
    assert!(
        !open_edition.is_null(),
        "Edition must open for human after agent-held 26July completes paid Rally"
    );
    let ed_report = &open_edition["report"];
    assert_eq!(ed_report["faction"], "M26");
    assert_eq!(ed_report["complete"], true);
    assert_eq!(ed_report["recorded"], "Operation Only");
    assert_eq!(ed_report["spaces"], json!(["Sierra Maestra"]));
    assert_eq!(edition["observation"]["owner"], "Syndicate");
    assert_eq!(edition["observation"]["next"]["role"], "2nd Eligible");
    agent_rally_app.capture("raul-cash-rally-edition");
    let ed_rev = edition["observation"]["revision"].as_u64().unwrap();
    let dismissed = agent_rally_app.activate("edition", ed_rev);
    assert!(dismissed["table"]["newspaper"]["open"].is_null());
    assert_eq!(
        choice_part(&dismissed, "choice-heading")["text"],
        "Syndicate · 2nd Eligible"
    );
    agent_rally_app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; advance from settled Fangio and Pass on Raúl at 4K"]
fn native_raul_advance_and_pass_with_held_factions() {
    use super::{
        construct::choose_row,
        construct_transfers::published,
        faction_seats::{DIRECTORIO, M26, SYNDICATE, seat},
        map_keys::{press, tab_to},
        space_reason::hover,
    };

    let mut app = available_forces::unlaunched("raul-advance-", "issue-452");
    // Replay the retained #437 unshaded route to its checked Directorio Pass.
    super::fangio_rally::setup_unshaded_fangio_handoff(&app.save, 6_976_242_631_109_477_033);
    {
        let mut session = Session::open(&app.save, None).unwrap();
        submit_setup(&mut session, &["directorio:pass"]);
    }

    let havana = |obs: &Value| {
        obs["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "havana")
            .unwrap()
            .clone()
    };

    app.launch_size("3840x2160");
    let settled = app.settle();
    card_piles::assert_piles(&settled, 22, 30, 21, 22);
    let before = settled["observation"].clone();
    assert_eq!(havana(&before)["support"], 1);
    assert_eq!(havana(&before)["cash"].as_array().unwrap().len(), 1);
    assert_eq!(havana(&before)["cash"][0]["faction"], "Government");
    assert_card_advance_is_the_only_choice(&before);
    let bytes = app.save_bytes();
    let previous = fs::read(previous_path(&app.save)).unwrap();
    assert_missing_or_changed_face_is_recoverable(&app, &bytes, &previous, "card-23.png");
    app.quit();

    // Seat Directorio (refuses advance-card) and 26July waiting across human Advance ->
    // verify 26July wakes with status == "decision" on open Raúl.
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], before);
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let m26_before = app.seat_agent(M26, "26july");
    let mut m26_wait = app.player("m26-wait", &["wait", &m26_before]);
    app.until_waiting("M26");
    app.decide(&directorio, "advance-card", "refused");
    assert_eq!(app.save_bytes(), bytes);
    let revision = before["revision"].as_u64().unwrap();
    assert_eq!(
        choice_part(&app.table(), "advance-card-label")["text"],
        "Advance to Raúl"
    );
    app.capture("fangio-settled-before-raul-advance");
    commit_advance(&mut app, revision);
    let landed = app.settle();
    let (code, awake) = app.answered(&mut m26_wait);
    assert_eq!((code, &awake["status"]), (0, &json!("decision")), "{awake}");
    assert_eq!(awake["view"]["revision"], revision + 1);
    assert_eq!(awake["view"]["decision"]["faction"], "M26");
    assert_eq!(awake["view"]["decision"]["yours"], true);
    assert_eq!(awake["view"]["state"]["current_card"]["number"], 22);
    assert_eq!(awake["view"]["state"]["preview_card"]["number"], 23);

    card_piles::assert_piles(&landed, 23, 29, 22, 23);
    let opened = landed["observation"].clone();
    assert_eq!(opened["revision"], revision + 1);
    assert_eq!(opened["owner"], "M26");
    assert_eq!(havana(&opened)["support"], 1);
    assert_eq!(havana(&opened)["cash"].as_array().unwrap().len(), 1);
    assert_eq!(havana(&opened)["cash"][0]["faction"], "Government");
    assert_eq!(
        opened["eligibility"]["eligible"],
        json!([false, true, true, true])
    );
    assert_eq!(opened["cards"]["preview"]["title"], "Radio Rebelde");
    assert_eq!(
        opened["cards"]["preview"]["order"],
        json!(["M26", "Syndicate", "Directorio", "Government"])
    );
    for action in ["terror", "terror:kidnap"] {
        assert_eq!(
            choice_part(&landed, &format!("pill:{action}-label"))["text"],
            "INSPECT"
        );
    }
    for field in [
        "spaces",
        "available",
        "standings",
        "resources",
        "cash_available",
    ] {
        assert_eq!(opened[field], before[field], "{field}");
    }
    app.capture("raul-open-with-radio-rebelde-preview");
    card_piles::assert_piles_drawn(&app, "raul-open-with-radio-rebelde-preview", &landed);
    app.quit();

    // Reopen on open Raúl; exercise 26July disconnect (`leave`), reconnect (`join`), and
    // keyboard takeover (`seat-strip:take-back`) cancelling a held Pass without double-firing.
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], opened);
    let opened_at = opened["revision"].as_u64().unwrap();
    let m26 = app.seat_agent(M26, "26july");
    let seated_open = app.settle_for_agents();
    assert_eq!(seat(&seated_open, "M26")["state"], "thinking");
    app.offers_nothing();
    let (code, left) = app.ask(&["leave", &m26]);
    assert_eq!((code, &left["status"]), (0, &json!("left")), "{left}");
    let after_leave = app.settle_for_agents();
    assert_eq!(seat(&after_leave, "M26")["state"], "awaiting");
    let (code, rejoined) = app.ask(&["join", "26july"]);
    assert_eq!(
        (code, &rejoined["status"]),
        (0, &json!("joined")),
        "{rejoined}"
    );
    assert_eq!(rejoined["view"]["revision"], opened_at);
    assert_eq!(rejoined["view"]["decision"]["faction"], "M26");
    assert_eq!(rejoined["view"]["decision"]["yours"], true);
    let m26_rally_purpose = rejoined["brief"]["operations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|op| op["name"] == "Rally")
        .unwrap()["purpose"]
        .as_str()
        .unwrap();
    assert!(
        !m26_rally_purpose.contains("no Cash"),
        "{m26_rally_purpose}"
    );
    let m26_again = rejoined["player"].as_str().unwrap().to_owned();
    app.activate("option:event:unshaded", opened_at);
    app.decide(&m26_again, "pass", "held");
    let _ = app.settled_table();
    tab_to(&mut app, "seat-strip:take-back");
    press(&mut app, "Enter", "seat-strip:take-back");
    let after_takeback = app.settled_table();
    assert_eq!(seat(&after_takeback, "M26")["state"], "human");
    assert_eq!(after_takeback["observation"]["revision"], opened_at);
    let (_, closed) = app.ask(&["observe", &m26_again]);
    assert_eq!(closed["status"], "closed");
    assert!(
        closed["reason"]
            .as_str()
            .unwrap()
            .contains("was not applied"),
        "{closed}"
    );
    app.key("Escape");

    // Preserve open unshaded Raúl checkpoint for unshaded Havana Passive Support hover and
    // agent-held 26July Pass -> newspaper Edition check.
    let mut agent_pass_app = available_forces::unlaunched("raul-pass-edition-", "issue-455");
    fs::write(&agent_pass_app.save, app.save_bytes()).unwrap();

    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    app.decide(&syndicate, "pass", "refused");
    for (action, text) in [("event:unshaded", "unshaded"), ("event:shaded", "shaded")] {
        app.activate(&format!("option:{action}"), opened_at);
        assert_eq!(
            choice_part(&app.table(), "briefing-title")["text"],
            format!("Event · {text}")
        );
    }
    let preview = app.activate("option:pass", opened_at);
    assert_eq!(
        preview["table"]["briefing"]["entries"][0]["items"],
        json!([
            "26July Resources 3 → 4",
            "Records Pass (R 2.3.3)",
            "26July stays Eligible for card 23"
        ])
    );
    app.capture("raul-26july-pass-preview");
    let pass_id = format!("{opened_at}:pass");
    available_forces::focus(&mut app, &pass_id);
    let pressed = app.request(
        json!({"op":"key","revision":opened_at,"key":"Enter","focused":pass_id}),
        true,
    );
    assert_eq!(pressed["status"], "pressed");
    let passed = app.settle();
    let after = passed["observation"].clone();
    assert!(passed["table"]["newspaper"]["open"].is_null());
    assert_eq!(
        passed["table"]["notice"],
        "26July passed: +1 Resource (3 → 4) and stays Eligible. Syndicate is 1st Eligible. Saved."
    );
    assert_eq!(after["revision"], opened_at + 1);
    assert_eq!(after["current_card"], 22);
    assert_eq!(after["resources"][1], 4);
    assert_eq!(after["owner"], "Syndicate");
    assert_eq!(after["spaces"], opened["spaces"]);
    assert_eq!(after["eligibility"]["m26_box"], "Pass");
    assert_eq!(after["next"]["role"], "1st Eligible");
    assert_eq!(
        choice_part(&passed, "choice-heading")["text"],
        "Syndicate · 1st Eligible"
    );
    let (_, reply) = app.ask(&["observe", &syndicate]);
    let syndicate_view = &reply["view"];
    assert_eq!(syndicate_view["decision"]["faction"], "Syndicate");
    assert_eq!(syndicate_view["state"]["m26_action_recorded"], true);
    assert_eq!(
        syndicate_view["results"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()["summary"],
        "26July receives 1 Resource, 3 → 4."
    );
    assert!(
        syndicate_view["decision"]["note"]
            .as_str()
            .unwrap()
            .contains("1st Eligible")
    );

    // Publish and read a public proclamation on card 22 alongside Syndicate's 1st Eligible handoff.
    let after_at = after["revision"].as_u64().unwrap();
    let proc_text = "Syndicate inspects its 1st Eligible choice on Raúl.";
    let speech = published(&mut app, &syndicate, after_at, 22, proc_text);
    assert_eq!(speech["view"]["proclamations"]["can_publish"], false);
    let open_proc = app.settle_for_agents();
    assert_eq!(open_proc["table"]["proclamations"]["open"], 1);
    assert_eq!(
        open_proc["table"]["proclamations"]["documents"][0]["text"],
        proc_text
    );
    app.capture("raul-pass-proclamation");
    app.activate("proclamation:return", after_at);
    let passed_bytes = app.save_bytes();
    let (dup_code, dup_ans) = app.ask(&[
        "publish",
        &syndicate,
        &after_at.to_string(),
        "22",
        "Duplicate post on Raúl.",
    ]);
    assert_ne!(dup_code, 0, "second card 22 proclamation must be refused");
    assert_eq!(dup_ans["status"], "refused");
    app.decide(&syndicate, "event:shaded", "refused");
    assert_eq!(app.save_bytes(), passed_bytes);
    app.capture("raul-syndicate-first-eligible");
    for (action, title) in [
        ("event:shaded", "Event · shaded"),
        ("syndicate:construct", "Construct · Operation"),
    ] {
        let inspected = app.activate(&format!("option:{action}"), after_at);
        assert_eq!(choice_part(&inspected, "briefing-title")["text"], title);
    }
    assert_eq!(app.save_bytes(), passed_bytes);
    assert_syndicate_handoff_reconnect_and_take_back(
        &mut app,
        &syndicate,
        "1st Eligible",
        false,
        &syndicate_view["choices"],
        &after,
    );

    // Same-build reopen after Pass preserves single 3 -> 4 income, proclamation, and handoff.
    app.quit();
    app.launch_size("3840x2160");
    let reopened_pass = app.settle();
    assert_eq!(reopened_pass["observation"], after);
    assert_eq!(reopened_pass["observation"]["resources"][1], 4);
    assert_eq!(
        reopened_pass["table"]["proclamations"]["documents"],
        json!([{"number": 1, "card": 22, "author": "Syndicate", "text": proc_text, "read": true}])
    );
    app.quit();

    // Unshaded Havana Passive Support hover tag + agent-held 26July Pass -> factual Edition.
    agent_pass_app.launch_size("3840x2160");
    let _ = agent_pass_app.settle();
    choose_row(&mut agent_pass_app, "rally");
    hover(
        &mut agent_pass_app,
        "havana",
        "not-involved",
        Some("Passive Support blocks Rally."),
        "raul-unshaded-havana-support-exclusion",
    );
    choose_row(&mut agent_pass_app, "back-to-choice");
    let agent_m26 = agent_pass_app.seat_agent(M26, "26july");
    agent_pass_app.decide(&agent_m26, "pass", "applied");
    let edition = agent_pass_app.settle_for_agents();
    let open_edition = &edition["table"]["newspaper"]["open"];
    assert!(
        !open_edition.is_null(),
        "Edition must open for human after agent-held 26July commits Pass"
    );
    let ed_report = &open_edition["report"];
    assert_eq!(ed_report["faction"], "M26");
    assert_eq!(ed_report["complete"], true);
    assert_eq!(ed_report["recorded"], "Pass");
    assert_eq!(ed_report["summary"], "26July receives 1 Resource, 3 → 4.");
    assert_eq!(edition["observation"]["owner"], "Syndicate");
    assert_eq!(edition["observation"]["next"]["role"], "1st Eligible");
    agent_pass_app.capture("raul-pass-edition");
    let ed_rev = edition["observation"]["revision"].as_u64().unwrap();
    let dismissed = agent_pass_app.activate("edition", ed_rev);
    assert!(dismissed["table"]["newspaper"]["open"].is_null());
    assert_eq!(
        choice_part(&dismissed, "choice-heading")["text"],
        "Syndicate · 1st Eligible"
    );
    agent_pass_app.quit();
}

/// Exercises User Story 25 at Syndicate's Raúl handoff: Syndicate disconnects
/// (`leave`) and reconnects (`join`) with exact handoff revision, owner, and choices under a
/// single controller, then the human returns control to human via keyboard
/// `seat:syndicate:take-back` so Syndicate's seat state updates to `"human"` and the former
/// agent session is closed and cannot act. When `open` is true (2nd Eligible after 26July Rally,
/// where Syndicate can Pass), seat state is `"thinking"` and `seat-strip:take-back` is shown;
/// when false (1st Eligible after 26July Pass, inspection-only), seat state is `"build-ends"`
/// and `seat-strip:take-back` is omitted.
fn assert_syndicate_handoff_reconnect_and_take_back(
    app: &mut Native,
    syndicate: &str,
    expected_role: &str,
    open: bool,
    expected_choices: &Value,
    expected_obs: &Value,
) {
    use super::{
        faction_seats::seat,
        map_keys::{press, tab_to},
    };

    let expected_state = if open { "thinking" } else { "build-ends" };
    let expected_stands = if open { "open" } else { "build-ends" };
    let handoff_rev = expected_obs["revision"].as_u64().unwrap();
    let saved_bytes = app.save_bytes();

    let before = app.table();
    assert_eq!(seat(&before, "Syndicate")["state"], expected_state);
    let controls = before["table"]["controls"].as_array().unwrap();
    assert!(
        controls
            .iter()
            .any(|c| c["name"] == "seat:syndicate:take-back"),
        "expected seat:syndicate:take-back at handoff"
    );
    assert_eq!(
        controls.iter().any(|c| c["name"] == "seat-strip:take-back"),
        open,
        "seat-strip:take-back presence must match open={open}"
    );

    let (code, left) = app.ask(&["leave", syndicate]);
    assert_eq!((code, &left["status"]), (0, &json!("left")), "{left}");
    let (old_code, old_obs) = app.ask(&["observe", syndicate]);
    assert_eq!(
        (old_code, &old_obs["status"]),
        (1, &json!("refused")),
        "left session must not observe: {old_obs}"
    );
    let (code, rejoined) = app.ask(&["join", "syndicate"]);
    assert_eq!(
        (code, &rejoined["status"]),
        (0, &json!("joined")),
        "{rejoined}"
    );
    let syndicate_again = rejoined["player"].as_str().unwrap().to_owned();
    assert_ne!(syndicate_again, syndicate);
    let rejoined_view = &rejoined["view"];
    assert_eq!(rejoined_view["revision"], handoff_rev);
    assert_eq!(rejoined_view["decision"]["faction"], "Syndicate");
    assert_eq!(rejoined_view["decision"]["stands"], expected_stands);
    assert!(
        rejoined_view["decision"]["note"]
            .as_str()
            .unwrap()
            .contains(expected_role),
        "{}",
        rejoined_view["decision"]["note"]
    );
    assert_eq!(rejoined_view["factions"][3]["played_by"], "agent");
    assert_eq!(&rejoined_view["choices"], expected_choices);
    assert!(
        !rejoined_view["choices"].as_array().unwrap().is_empty(),
        "expected Syndicate choices at handoff"
    );

    let (dup_code, dup_join) = app.ask(&["join", "syndicate"]);
    assert_eq!(
        (dup_code, &dup_join["status"]),
        (1, &json!("refused")),
        "second Syndicate join must be refused: {dup_join}"
    );
    assert!(
        dup_join["error"]
            .as_str()
            .unwrap()
            .contains("already plays Syndicate"),
        "{dup_join}"
    );

    let after_rejoin = app.settle_for_agents();
    assert_eq!(seat(&after_rejoin, "Syndicate")["state"], expected_state);
    tab_to(app, "seat:syndicate:take-back");
    let after_takeback = press(app, "Enter", "seat:syndicate:take-back");
    assert_eq!(seat(&after_takeback, "Syndicate")["state"], "human");
    assert_eq!(&after_takeback["observation"], expected_obs);

    let rev_str = handoff_rev.to_string();
    let (obs_code, closed_obs) = app.ask(&["observe", &syndicate_again]);
    assert_eq!(
        (obs_code, &closed_obs["status"]),
        (0, &json!("closed")),
        "taken-back session must be closed: {closed_obs}"
    );
    assert!(
        closed_obs["reason"]
            .as_str()
            .unwrap()
            .contains("The human plays Syndicate now"),
        "{closed_obs}"
    );
    let choice_id = expected_choices[0]["id"].as_str().unwrap();
    let (choose_code, closed_choose) = app.ask(&["choose", &syndicate_again, &rev_str, choice_id]);
    assert_eq!(
        (choose_code, &closed_choose["status"]),
        (0, &json!("closed")),
        "taken-back session must not choose: {closed_choose}"
    );
    let (pub_code, closed_pub) = app.ask(&[
        "publish",
        &syndicate_again,
        &rev_str,
        "22",
        "Closed Syndicate session must not publish.",
    ]);
    assert_eq!(
        (pub_code, &closed_pub["status"]),
        (0, &json!("closed")),
        "taken-back session must not publish: {closed_pub}"
    );
    let (rejoin_code, rejoin_refused) = app.ask(&["join", "syndicate"]);
    assert_eq!(
        (rejoin_code, &rejoin_refused["status"]),
        (1, &json!("refused")),
        "join must be refused once human took back Syndicate: {rejoin_refused}"
    );
    assert!(
        rejoin_refused["error"]
            .as_str()
            .unwrap()
            .contains("The human plays Syndicate"),
        "{rejoin_refused}"
    );
    assert_eq!(app.save_bytes(), saved_bytes);
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; Syndicate Pass on Raúl in both Fangio histories at 4K"]
fn native_raul_syndicate_pass_resolves_both_fangio_histories_at_4k() {
    use super::{
        faction_seats::{DIRECTORIO, SYNDICATE, seat},
        map_keys::{press, tab_to},
    };

    // Route 1: Directorio Passed on unshaded Fangio (with Government Cash in Havana), 26July
    // paid Rally in Sierra Maestra + Finish without laundering -> Syndicate 2nd Eligible Pass
    // hands off to Directorio (skipping Ineligible Government), with dual boxes on the track.
    let mut handoff_app = available_forces::unlaunched("raul-syn-pass-handoff-", "issue-478");
    super::fangio_rally::setup_unshaded_fangio_handoff(
        &handoff_app.save,
        6_976_242_631_109_477_033,
    );
    {
        let mut session = Session::open(&handoff_app.save, None).unwrap();
        submit_setup(
            &mut session,
            &[
                "directorio:pass",
                "advance-card",
                "rally",
                "paid-rally:sierra-maestra:place:4",
                "paid-rally:finish",
                "paid-rally:decline-launder",
            ],
        );
    }

    handoff_app.launch_size("3840x2160");
    let before = handoff_app.settle();
    let before_obs = before["observation"].clone();
    let before_rev = before_obs["revision"].as_u64().unwrap();
    let syn_before = before_obs["resources"][3].as_u64().unwrap();
    assert_eq!(before_obs["current_card"], 22);
    assert_eq!(before_obs["preview_card"], 23);
    assert_eq!(before_obs["owner"], "Syndicate");
    assert_eq!(
        choice_part(&before, "choice-heading")["text"],
        "Syndicate · 2nd Eligible"
    );

    // Pin Syndicate Pass to inspect its preview before committing.
    let pinned = handoff_app.activate("option:syndicate:pass", before_rev);
    let briefing_text = tag_text(&pinned["table"]["briefing"]);
    assert!(
        briefing_text.contains(&format!(
            "Syndicate Resources {syn_before} → {}",
            syn_before + 1
        )),
        "{briefing_text}"
    );
    assert!(
        briefing_text.contains("Records Pass (R 2.3.3)"),
        "{briefing_text}"
    );
    assert!(
        briefing_text.contains("Syndicate stays Eligible for card 23"),
        "{briefing_text}"
    );
    assert!(
        briefing_text.contains("Directorio becomes 2nd Eligible"),
        "{briefing_text}"
    );
    handoff_app.capture("raul-syndicate-pass-briefing-handoff");
    handoff_app.key("Escape");

    // Seat Syndicate and Directorio; refuse wrong-seat and stale submissions without mutation.
    let before_bytes = handoff_app.save_bytes();
    let syndicate = handoff_app.seat_agent(SYNDICATE, "syndicate");
    let directorio = handoff_app.seat_agent(DIRECTORIO, "directorio");
    let _ = handoff_app.settle_for_agents();
    handoff_app.decide(&directorio, "syndicate:pass", "refused");
    let stale_rev = (before_rev - 1).to_string();
    let (_, stale_ans) = handoff_app.ask(&[
        "choose",
        &syndicate,
        &stale_rev,
        &format!("{stale_rev}:syndicate:pass"),
    ]);
    assert_eq!(stale_ans["status"], "refused");
    assert_eq!(handoff_app.save_bytes(), before_bytes);

    // Agent-held Syndicate commits Pass -> factual Edition opens for the human.
    handoff_app.decide(&syndicate, "syndicate:pass", "applied");
    let edition = handoff_app.settle_for_agents();
    let open_ed = &edition["table"]["newspaper"]["open"];
    assert!(
        !open_ed.is_null(),
        "Edition must open after agent-held Syndicate Pass"
    );
    assert_eq!(open_ed["report"]["faction"], "Syndicate");
    assert_eq!(open_ed["report"]["recorded"], "Pass");
    assert_eq!(open_ed["report"]["complete"], true);
    handoff_app.capture("raul-syndicate-pass-edition");

    let dir_table = handoff_app.key("Escape");
    assert!(dir_table["table"]["newspaper"]["open"].is_null());
    let dir_obs = dir_table["observation"].clone();
    assert_eq!(dir_obs["current_card"], 22);
    assert_eq!(dir_obs["preview_card"], 23);
    assert_eq!(dir_obs["owner"], "Directorio");
    assert_eq!(dir_obs["resources"][3], syn_before + 1);
    assert_eq!(dir_obs["eligibility"]["m26_box"], "OperationOnly");
    assert_eq!(dir_obs["eligibility"]["syndicate_box"], "Pass");
    assert_eq!(dir_obs["eligibility"]["second"], "Directorio");
    assert!(dir_obs["eligibility"]["next_card"].is_null());
    assert_eq!(
        dir_obs["cards"]["current"]["status"],
        json!({"Closed": {"executed": "M26", "second": "Directorio"}})
    );
    assert_eq!(
        choice_part(&dir_table, "choice-heading")["text"],
        "Directorio · 2nd Eligible"
    );
    assert!(
        choice_part(&dir_table, "choice-subtitle-note")["text"]
            .as_str()
            .unwrap()
            .contains("Syndicate Passed"),
        "{}",
        choice_part(&dir_table, "choice-subtitle-note")
    );
    let track = &dir_table["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], false);
    let actions = track["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2, "{actions:?}");
    assert_eq!(actions[0]["faction"], "M26");
    assert_eq!(actions[0]["label"], "Rally");
    assert_eq!(actions[0]["category"], "Operation Only");
    assert_eq!(actions[1]["faction"], "Syndicate");
    assert_eq!(actions[1]["label"], "Pass");
    assert_eq!(actions[1]["category"], "Pass");
    assert_eq!(track["rows"][0]["acted"], true);
    assert!(track["rows"][0]["role"].is_null());
    assert_eq!(track["rows"][1]["acted"], true);
    assert!(track["rows"][1]["role"].is_null());
    assert_eq!(track["rows"][2]["eligible"], false);
    assert_eq!(track["rows"][3]["role"], "2nd");
    handoff_app.capture("raul-directorio-handoff-4k");

    // Hover both completed action rows to verify detail tags name Directorio as 2nd Eligible.
    let pass_hover = handoff_app.point("eligibility:action:1");
    let pass_tag = &pass_hover["table"]["eligibility"]["tag"];
    assert_eq!(pass_tag["category"], "Pass");
    assert!(
        pass_tag["body"]
            .as_str()
            .unwrap()
            .contains("Syndicate Passed as 2nd Eligible")
            && pass_tag["body"]
                .as_str()
                .unwrap()
                .contains("Directorio became 2nd Eligible"),
        "{pass_tag}"
    );
    handoff_app.capture("raul-directorio-handoff-eligibility-pass");
    let op_hover = handoff_app.point("eligibility:action:0");
    let op_tag = &op_hover["table"]["eligibility"]["tag"];
    assert_eq!(op_tag["category"], "Operation Only");
    assert!(
        op_tag["body"]
            .as_str()
            .unwrap()
            .contains("Each Pass carried those choices forward"),
        "{op_tag}"
    );

    // Directorio's inspection-only choices, stale Directorio revision, and wrong-seat submissions
    // are refused without mutating save; proclamation composer stays open at the open handoff.
    let dir_bytes = handoff_app.save_bytes();
    assert!(
        dir_table["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "proclamation:write"),
        "proclamation:write must stay open at Directorio's open handoff"
    );
    let (_, dir_reply) = handoff_app.ask(&["observe", &directorio]);
    let dir_view = &dir_reply["view"];
    assert_eq!(dir_view["decision"]["stands"], "build-ends");
    assert_eq!(dir_view["decision"]["faction"], "Directorio");
    assert_eq!(dir_view["proclamations"]["can_publish"], true);
    assert_eq!(
        dir_view["state"]["current_card"]["status"],
        json!({"Closed": {"executed": "M26", "second": "Directorio"}})
    );
    assert_eq!(seat(&dir_table, "Directorio")["state"], "build-ends");
    assert_eq!(seat(&dir_table, "Syndicate")["state"], "at-table");
    handoff_app.decide(&directorio, "directorio:pass", "refused");
    handoff_app.decide(&directorio, "directorio:limited-operation", "refused");
    let before_rev_str = before_rev.to_string();
    let (_, stale_dir) = handoff_app.ask(&[
        "choose",
        &directorio,
        &before_rev_str,
        &format!("{before_rev_str}:directorio:pass"),
    ]);
    assert_eq!(stale_dir["status"], "refused", "{stale_dir}");
    handoff_app.decide(&syndicate, "syndicate:pass", "refused");
    assert_eq!(handoff_app.save_bytes(), dir_bytes);

    // Directorio publishes a public proclamation at its open handoff (no game-state change),
    // then leaves, rejoins recovering the handoff, and is taken back by the human via keyboard.
    let dir_rev_str = dir_obs["revision"].as_u64().unwrap().to_string();
    let (pub_code, dir_pub) = handoff_app.ask(&[
        "publish",
        &directorio,
        &dir_rev_str,
        "22",
        "Directorio holds its 2nd Eligible turn on Raúl.",
    ]);
    assert_eq!(
        (pub_code, &dir_pub["status"]),
        (0, &json!("published")),
        "{dir_pub}"
    );
    assert_eq!(dir_pub["view"]["proclamations"]["can_publish"], false);
    let after_pub = handoff_app.settle_for_agents();
    assert_eq!(after_pub["observation"], dir_obs);
    let _ = handoff_app.key("Escape"); // dismiss Directorio's proclamation sheet
    let after_pub_bytes = handoff_app.save_bytes();

    let (code, dir_left) = handoff_app.ask(&["leave", &directorio]);
    assert_eq!(
        (code, &dir_left["status"]),
        (0, &json!("left")),
        "{dir_left}"
    );
    let (code, dir_rejoined) = handoff_app.ask(&["join", "directorio"]);
    assert_eq!(
        (code, &dir_rejoined["status"]),
        (0, &json!("joined")),
        "{dir_rejoined}"
    );
    let directorio_again = dir_rejoined["player"].as_str().unwrap().to_owned();
    assert_ne!(directorio_again, directorio);
    assert_eq!(dir_rejoined["view"]["revision"], dir_obs["revision"]);
    assert_eq!(dir_rejoined["view"]["decision"]["faction"], "Directorio");
    assert_eq!(dir_rejoined["view"]["decision"]["stands"], "build-ends");
    assert_eq!(dir_rejoined["view"]["proclamations"]["can_publish"], false);
    let (dup_code, dup_dir) = handoff_app.ask(&["join", "directorio"]);
    assert_eq!(
        (dup_code, &dup_dir["status"]),
        (1, &json!("refused")),
        "{dup_dir}"
    );
    let after_dir_rejoin = handoff_app.settle_for_agents();
    assert_eq!(seat(&after_dir_rejoin, "Directorio")["state"], "build-ends");

    tab_to(&mut handoff_app, "seat:directorio:take-back");
    let after_dir_takeback = press(&mut handoff_app, "Enter", "seat:directorio:take-back");
    assert_eq!(seat(&after_dir_takeback, "Directorio")["state"], "human");
    assert_eq!(after_dir_takeback["observation"], dir_obs);
    let (_, closed_dir_obs) = handoff_app.ask(&["observe", &directorio_again]);
    assert_eq!(closed_dir_obs["status"], "closed", "{closed_dir_obs}");
    let (_, closed_dir_pub) = handoff_app.ask(&[
        "publish",
        &directorio_again,
        &dir_rev_str,
        "22",
        "Closed Directorio session must not publish.",
    ]);
    assert_eq!(closed_dir_pub["status"], "closed", "{closed_dir_pub}");
    let (refused_code, refused_rejoin) = handoff_app.ask(&["join", "directorio"]);
    assert_eq!(
        (refused_code, &refused_rejoin["status"]),
        (1, &json!("refused")),
        "{refused_rejoin}"
    );
    assert_eq!(handoff_app.save_bytes(), after_pub_bytes);

    // Reopen same-build save and confirm Directorio handoff & income restore identically.
    handoff_app.quit();
    handoff_app.launch_size("3840x2160");
    let reopened_handoff = handoff_app.settle();
    assert_eq!(reopened_handoff["observation"], dir_obs);
    handoff_app.quit();

    // Route 2: Directorio rallied on shaded Fangio, 26July no-effect paid Rally -> human Syndicate
    // commits Pass by keyboard -> Raúl settles once with only 26July Ineligible for card 23.
    let mut settle_app = available_forces::unlaunched("raul-syn-pass-settle-", "issue-478");
    super::fangio_rally::setup_shaded_fangio_cash_handoff(
        &settle_app.save,
        6_976_242_631_109_477_033,
    );
    {
        let mut session = Session::open(&settle_app.save, None).unwrap();
        submit_setup(
            &mut session,
            &[
                "directorio:rally",
                "paid-rally:camaguey-province:place:2",
                "paid-rally:finish",
                "paid-rally:decline-launder",
                "advance-card",
                "rally",
            ],
        );
        // Rally needs a paid space (#563): 26July pays Sierra Maestra and places nothing.
        if session.observe().resources[1] == 0 {
            submit_setup(&mut session, &["transfer", "ask:0:1", "authorize:1"]);
        }
        submit_setup(
            &mut session,
            &["paid-rally:sierra-maestra:place:0", "paid-rally:finish"],
        );
        if session
            .observe()
            .choices
            .iter()
            .any(|c| c.action() == "paid-rally:decline-launder")
        {
            submit_setup(&mut session, &["paid-rally:decline-launder"]);
        }
    }

    settle_app.launch_size("3840x2160");
    let pre_settle = settle_app.settle();
    let pre_obs = pre_settle["observation"].clone();
    let pre_rev = pre_obs["revision"].as_u64().unwrap();
    let syn_pre = pre_obs["resources"][3].as_u64().unwrap();
    assert_eq!(pre_obs["owner"], "Syndicate");
    assert_eq!(
        pre_obs["eligibility"]["eligible"],
        json!([false, true, false, true])
    );

    // Pin Syndicate Pass by keyboard and inspect settlement ON COMMIT list.
    tab_to(&mut settle_app, "option:syndicate:pass");
    let settle_preview = press(&mut settle_app, "Enter", "option:syndicate:pass");
    let settle_briefing = tag_text(&settle_preview["table"]["briefing"]);
    assert!(
        settle_briefing.contains("26July · Ineligible for card 23 · executed Rally"),
        "{settle_briefing}"
    );
    assert!(
        settle_briefing.contains("Syndicate · Eligible for card 23 · Passed"),
        "{settle_briefing}"
    );
    settle_app.capture("raul-syndicate-pass-briefing-settle");

    // Confirm Pass by keyboard -> settles once, no Edition, no advance-card button.
    let pass_id = format!("{pre_rev}:syndicate:pass");
    tab_to(&mut settle_app, &pass_id);
    let settled = press(&mut settle_app, "Enter", &pass_id);
    let settled_obs = settled["observation"].clone();
    assert!(settled["table"]["newspaper"]["open"].is_null());
    assert_eq!(settled_obs["current_card"], 22);
    assert_eq!(settled_obs["preview_card"], 23);
    assert_eq!(settled_obs["resources"][3], syn_pre + 1);
    assert_eq!(settled_obs["eligibility"]["m26_box"], "OperationOnly");
    assert_eq!(settled_obs["eligibility"]["syndicate_box"], "Pass");
    assert_eq!(
        settled_obs["eligibility"]["eligible"],
        json!([true, false, true, true])
    );
    assert!(!settled_obs["eligibility"]["next_card"].is_null());
    assert!(settled_obs["next"].is_null());
    assert!(settled_obs["choices"].as_array().unwrap().is_empty());
    assert!(
        !settled["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"]
                .as_str()
                .is_some_and(|n| n.ends_with(":advance-card"))),
        "card 22 must not offer advance-card"
    );
    let ended_parts = settled["table"]["choice_parts"].as_array().unwrap();
    assert!(
        ended_parts
            .iter()
            .any(|p| p["part"] == "execution-heading" && p["text"] == "Syndicate · passed"),
        "{ended_parts:?}"
    );
    assert!(
        ended_parts.iter().any(|p| p["part"] == "execution-subtitle"
            && p["text"]
                .as_str()
                .is_some_and(|t| t.contains("Card 22 complete") && t.contains("Radio Rebelde"))),
        "{ended_parts:?}"
    );
    assert!(
        !ended_parts.iter().any(|p| p["text"]
            .as_str()
            .is_some_and(|t| t.contains("Pact Capability"))),
        "card 18 Pact note must not appear on card 22: {ended_parts:?}"
    );
    let settled_track = &settled["table"]["eligibility"]["track"];
    assert_eq!(settled_track["adjusted"], true);
    assert_eq!(settled_track["ineligible"], json!(["M26"]));
    let settled_actions = settled_track["actions"].as_array().unwrap();
    assert_eq!(settled_actions.len(), 2, "{settled_actions:?}");
    assert_eq!(settled_actions[0]["faction"], "M26");
    assert_eq!(settled_actions[0]["label"], "Rally");
    assert_eq!(settled_actions[1]["faction"], "Syndicate");
    assert_eq!(settled_actions[1]["label"], "Pass");

    let settled_hover = settle_app.point("eligibility:action:1");
    assert!(
        settled_hover["table"]["eligibility"]["tag"]["body"]
            .as_str()
            .unwrap()
            .contains("Eligibility adjusted for card 23 (R 2.3.7)"),
        "{}",
        settled_hover["table"]["eligibility"]["tag"]
    );
    settle_app.capture("raul-settled-pass-4k");

    // Agent view at settled Raúl reports BuildEnds, null faction, can_publish == false,
    // Unexecuted EventStatus, held/unclaimed Syndicate seat states (at-table / awaiting,
    // never build-ends), proclamation composer closed, and refuses publish/repeat Pass/
    // advance-card; leave + rejoin and keyboard human take-back preserve settled state.
    assert_eq!(settled_obs["cards"]["current"]["status"], "Unexecuted");
    let settled_bytes = settle_app.save_bytes();
    let syn_settled = settle_app.seat_agent(SYNDICATE, "syndicate");
    let syn_held_table = settle_app.settle_for_agents();
    assert_eq!(seat(&syn_held_table, "Syndicate")["state"], "at-table");
    assert!(
        syn_held_table["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["name"] != "proclamation:write"),
        "proclamation:write must close once Raúl settles"
    );
    let (_, syn_reply) = settle_app.ask(&["observe", &syn_settled]);
    let syn_view = &syn_reply["view"];
    assert_eq!(syn_view["decision"]["stands"], "build-ends");
    assert!(syn_view["decision"]["faction"].is_null());
    assert_eq!(syn_view["proclamations"]["can_publish"], false);
    assert_eq!(syn_view["state"]["current_card"]["status"], "Unexecuted");
    let settled_rev_str = settled_obs["revision"].as_u64().unwrap().to_string();
    let (pub_code, refused_pub) = settle_app.ask(&[
        "publish",
        &syn_settled,
        &settled_rev_str,
        "22",
        "Settled Raúl must refuse proclamation.",
    ]);
    assert_eq!(
        (pub_code, &refused_pub["status"]),
        (1, &json!("refused")),
        "{refused_pub}"
    );
    settle_app.decide(&syn_settled, "syndicate:pass", "refused");
    settle_app.decide(&syn_settled, "advance-card", "refused");
    let (code, left) = settle_app.ask(&["leave", &syn_settled]);
    assert_eq!((code, &left["status"]), (0, &json!("left")), "{left}");
    let syn_left_table = settle_app.settle_for_agents();
    assert_eq!(seat(&syn_left_table, "Syndicate")["state"], "awaiting");
    let (code, syn_rejoined) = settle_app.ask(&["join", "syndicate"]);
    assert_eq!(
        (code, &syn_rejoined["status"]),
        (0, &json!("joined")),
        "{syn_rejoined}"
    );
    let syn_settled_again = syn_rejoined["player"].as_str().unwrap().to_owned();
    assert_ne!(syn_settled_again, syn_settled);
    assert_eq!(syn_rejoined["view"]["decision"]["stands"], "build-ends");
    assert!(syn_rejoined["view"]["decision"]["faction"].is_null());
    assert_eq!(syn_rejoined["view"]["proclamations"]["can_publish"], false);
    let syn_rejoined_table = settle_app.settle_for_agents();
    assert_eq!(seat(&syn_rejoined_table, "Syndicate")["state"], "at-table");
    tab_to(&mut settle_app, "seat:syndicate:take-back");
    let syn_taken_back = press(&mut settle_app, "Enter", "seat:syndicate:take-back");
    assert_eq!(seat(&syn_taken_back, "Syndicate")["state"], "human");
    let (_, closed_syn) = settle_app.ask(&["observe", &syn_settled_again]);
    assert_eq!(closed_syn["status"], "closed", "{closed_syn}");
    assert_eq!(settle_app.save_bytes(), settled_bytes);

    // Same-build reopen restores exact settled state and single Pass income.
    settle_app.quit();
    settle_app.launch_size("3840x2160");
    let reopened_settled = settle_app.settle();
    assert_eq!(reopened_settled["observation"], settled_obs);
    settle_app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; play Syndicate Limited Construct on Raúl at 4K"]
fn native_raul_limited_construct_pays_reopens_and_settles_at_4k() {
    use super::{
        construct::choose_row,
        faction_seats::{SYNDICATE, seat},
    };

    // Route 1: Played Cash-free unshaded Fangio (Directorio Passed) with a closed Casino
    // in Government-controlled Las Villas -> 26July paid Rally -> Syndicate 2nd Eligible
    // Limited Construct by keyboard and pointer, reopen after payment, and settle.
    let mut app = available_forces::unlaunched("raul-limited-construct-", "issue-479");
    {
        let mut session = Session::create_seeded(&app.save, 6_976_242_631_109_477_033).unwrap();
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
                "end-construct",
                "advance-card",
                "event:unshaded",
                "fangio:shift:havana",
                "directorio:pass",
                "advance-card",
                "rally",
                "paid-rally:sierra-maestra:place:2",
                "paid-rally:finish",
            ],
        );
    }

    app.launch_size("3840x2160");
    let handoff = app.settle();
    let handoff_obs = handoff["observation"].clone();
    let syn_before = handoff_obs["resources"][3].as_u64().unwrap();
    assert_eq!(handoff_obs["current_card"], 22);
    assert_eq!(handoff_obs["preview_card"], 23);
    assert_eq!(handoff_obs["cash_available"], 4);
    assert_eq!(handoff_obs["owner"], "Syndicate");

    // Pin Construct · Limited Operation before opening to verify its card 23 (Radio Rebelde)
    // Ineligibility briefing at 4K.
    let handoff_rev = handoff_obs["revision"].as_u64().unwrap();
    let limited_pin = app.activate("option:syndicate:limited-operation", handoff_rev);
    let limited_briefing = tag_text(&limited_pin["table"]["briefing"]);
    assert!(
        limited_briefing.contains("Ineligible for card 23, Radio Rebelde (R 2.3.7)"),
        "{limited_briefing}"
    );
    app.capture("raul-limited-construct-briefing-4k");
    app.key("Escape");

    // Open Limited Construct, check heading/subtitle, and verify Back before committed effect.
    choose_row(&mut app, "syndicate:limited-operation");
    let open = app.table();
    assert_eq!(
        choice_part(&open, "choice-heading")["text"],
        "Syndicate · Limited Construct"
    );
    assert_eq!(
        choice_part(&open, "choice-subtitle")["text"],
        format!("{syn_before} Resources · 5 Resources for one space")
    );
    choose_row(&mut app, "back-to-choice");
    let back = app.table();
    assert_eq!(
        choice_part(&back, "choice-heading")["text"],
        "Syndicate · 2nd Eligible"
    );

    // Reopen Limited Construct and open Las Villas by keyboard to inspect both legal plans.
    choose_row(&mut app, "syndicate:limited-operation");
    let before_pay_bytes = app.save_bytes();
    let kb_popover = app.press_by_keyboard("space:las-villas");
    let rows = kb_popover["table"]["popover"]["card"]["rows"]
        .as_array()
        .unwrap();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0]["button"], "Pay 5 · Open 1 closed Casino");
    assert_eq!(rows[1]["head"], "Place 1 closed Casino");
    let open_rev = app.revision();
    let place_row = app.activate("popover:row:construct:las-villas:place", open_rev);
    assert_eq!(
        place_row["table"]["popover"]["card"]["rows"][1]["button"],
        "Pay 5 · Place 1 closed Casino"
    );
    let place_lines: Vec<&str> = place_row["table"]["popover"]["card"]["rows"][1]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| l[1].as_str())
        .collect();
    assert!(
        place_lines.contains(&"Limited Operation: no further space can be paid (R 2.3.5)."),
        "{place_lines:?}"
    );
    assert!(
        place_lines
            .iter()
            .all(|l| !l.starts_with("Then unavailable: Place 1 closed Casino")),
        "Limited Construct popover must summarize one-space limit instead of repeating Place lines: {place_lines:?}"
    );
    assert_eq!(app.save_bytes(), before_pay_bytes);
    app.capture("raul-construct-las-villas-popover-4k");
    app.key("Escape");

    // Open Las Villas by pointer and commit Open 1 closed Casino.
    let ptr_popover = app.activate("space:las-villas", open_rev);
    assert_eq!(
        ptr_popover["table"]["popover"]["card"]["rows"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let paid = app.activate("popover:commit", open_rev);
    let paid_obs = paid["observation"].clone();
    assert_eq!(paid_obs["resources"][3], syn_before - 5);
    assert_eq!(paid_obs["construct_paid"].as_array().unwrap().len(), 1);
    assert_eq!(paid_obs["construct_paid"][0]["space"], "las-villas");
    assert_eq!(
        choice_part(&paid, "construct-map-line")["text"],
        "One space paid. Finish to record the Limited Operation."
    );
    app.capture("raul-construct-paid-4k");

    // Reopen same-build save after payment and confirm paid space & Finish without repaying.
    app.quit();
    app.launch_size("3840x2160");
    let reopened_paid = app.settle();
    assert_eq!(reopened_paid["observation"], paid_obs);

    // Pin Finish Construct to verify ON COMMIT list, then commit via held Syndicate seat.
    let paid_rev = paid_obs["revision"].as_u64().unwrap();
    let finish_pin = app.activate("option:end-construct", paid_rev);
    let finish_briefing = tag_text(&finish_pin["table"]["briefing"]);
    assert!(
        finish_briefing.contains("Las Villas · paid 5 Resources · opened 1 closed Casino"),
        "{finish_briefing}"
    );
    assert!(
        finish_briefing.contains("Records Limited Operation"),
        "{finish_briefing}"
    );
    assert!(
        finish_briefing.contains("Syndicate · Ineligible for card 23 · executed Construct"),
        "{finish_briefing}"
    );
    app.key("Escape");

    let paid_bytes = app.save_bytes();
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let held_paid = app.settle_for_agents();
    assert!(
        held_paid["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "proclamation:write"),
        "proclamation:write must stay open during paid Limited Construct"
    );
    app.decide(&syndicate, "construct:havana:place", "refused");
    app.decide(&syndicate, "back-to-choice", "refused");
    assert_eq!(app.save_bytes(), paid_bytes);

    // Leave and rejoin while paid Limited Construct is open, then commit Finish via rejoined seat.
    let (code, syn_left) = app.ask(&["leave", &syndicate]);
    assert_eq!(
        (code, &syn_left["status"]),
        (0, &json!("left")),
        "{syn_left}"
    );
    let (code, syn_rejoined) = app.ask(&["join", "syndicate"]);
    assert_eq!(
        (code, &syn_rejoined["status"]),
        (0, &json!("joined")),
        "{syn_rejoined}"
    );
    let syndicate = syn_rejoined["player"].as_str().unwrap().to_owned();
    assert_eq!(
        syn_rejoined["view"]["state"]["construct_paid"][0]["space"],
        "las-villas"
    );
    assert_eq!(syn_rejoined["view"]["proclamations"]["can_publish"], true);
    let _ = app.settle_for_agents();

    app.decide(&syndicate, "end-construct", "applied");
    let edition = app.settle_for_agents();
    let open_ed = &edition["table"]["newspaper"]["open"];
    assert!(
        !open_ed.is_null(),
        "Edition must open after held Syndicate Finish"
    );
    assert_eq!(open_ed["report"]["faction"], "Syndicate");
    assert_eq!(open_ed["report"]["recorded"], "Limited Operation");
    assert_eq!(open_ed["report"]["continues"], true);
    assert_eq!(open_ed["report"]["complete"], true);
    let eligibility_lines = open_ed["report"]["notes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["title"] == "Eligibility")
        .expect("Eligibility note in Edition")["lines"]
        .as_array()
        .unwrap();
    assert!(
        eligibility_lines
            .iter()
            .any(|l| l == "Syndicate recorded Limited Operation."),
        "{eligibility_lines:?}"
    );
    assert!(
        eligibility_lines
            .iter()
            .all(|l| !l.as_str().unwrap_or("").contains("Limited Operation box")),
        "{eligibility_lines:?}"
    );

    let settled = app.key("Escape");
    let settled_obs = settled["observation"].clone();
    assert_eq!(settled_obs["current_card"], 22);
    assert_eq!(settled_obs["preview_card"], 23);
    assert_eq!(settled_obs["resources"][3], syn_before - 5);
    assert_eq!(settled_obs["eligibility"]["m26_box"], "OperationOnly");
    assert_eq!(
        settled_obs["eligibility"]["syndicate_box"],
        "LimitedOperation"
    );
    assert_eq!(
        settled_obs["eligibility"]["eligible"],
        json!([true, false, true, false])
    );
    assert_eq!(settled_obs["cards"]["current"]["status"], "Unexecuted");
    assert!(settled_obs["choices"].as_array().unwrap().is_empty());
    let ended_parts = settled["table"]["choice_parts"].as_array().unwrap();
    assert!(
        ended_parts
            .iter()
            .any(|p| p["part"] == "execution-heading"
                && p["text"] == "Syndicate · Limited Construct"),
        "{ended_parts:?}"
    );
    assert!(
        ended_parts.iter().any(|p| p["part"] == "execution-subtitle"
            && p["text"]
                .as_str()
                .is_some_and(|t| t.contains("Card 22 complete") && t.contains("Radio Rebelde"))),
        "{ended_parts:?}"
    );
    assert_eq!(seat(&settled, "Syndicate")["state"], "at-table");
    assert!(
        settled["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["name"] != "proclamation:write"),
        "proclamation:write must close once Limited Construct settles Raúl"
    );
    app.capture("raul-settled-construct-4k");

    let settled_bytes = app.save_bytes();
    let (_, syn_reply) = app.ask(&["observe", &syndicate]);
    assert_eq!(syn_reply["view"]["decision"]["stands"], "build-ends");
    assert!(syn_reply["view"]["decision"]["faction"].is_null());
    assert_eq!(syn_reply["view"]["proclamations"]["can_publish"], false);
    let settled_rev_str = settled_obs["revision"].as_u64().unwrap().to_string();
    let (pub_code, refused_pub) = app.ask(&[
        "publish",
        &syndicate,
        &settled_rev_str,
        "22",
        "Settled Construct must refuse proclamation.",
    ]);
    assert_eq!(
        (pub_code, &refused_pub["status"]),
        (1, &json!("refused")),
        "{refused_pub}"
    );
    let (code, _) = app.ask(&["leave", &syndicate]);
    assert_eq!(code, 0);
    let after_leave = app.settle_for_agents();
    assert_eq!(seat(&after_leave, "Syndicate")["state"], "awaiting");
    let (code, syn_rejoined) = app.ask(&["join", "syndicate"]);
    assert_eq!(
        (code, &syn_rejoined["status"]),
        (0, &json!("joined")),
        "{syn_rejoined}"
    );
    let syn_settled_again = syn_rejoined["player"].as_str().unwrap().to_owned();
    assert_eq!(syn_rejoined["view"]["proclamations"]["can_publish"], false);
    let after_rejoin = app.settle_for_agents();
    assert_eq!(seat(&after_rejoin, "Syndicate")["state"], "at-table");
    super::map_keys::tab_to(&mut app, "seat:syndicate:take-back");
    let taken_back = super::map_keys::press(&mut app, "Enter", "seat:syndicate:take-back");
    assert_eq!(seat(&taken_back, "Syndicate")["state"], "human");
    let (_, closed_syn) = app.ask(&["observe", &syn_settled_again]);
    assert_eq!(closed_syn["status"], "closed", "{closed_syn}");
    assert_eq!(app.save_bytes(), settled_bytes);

    // Reopen settled Raúl and confirm exact restoration.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], settled_obs);
    app.quit();

    // Route 2: Cash-bearing Raúl route (arrival after 26July Finish without laundering with
    // both Syndicate own-faction Cash and Directorio other-faction Cash in Havana) opens
    // pending R 2.3.6 Launder, inspects own/other Launder and cash-transfer briefings,
    // reopens pending Launder, refuses invalid/wrong-seat submissions, and commits
    // Finish without laundering while preserving Cash custody, Casino, payment and card 23
    // Eligibility across same-build reopen.
    let mut cash_app = available_forces::unlaunched("raul-construct-cash-launder-", "issue-481");
    {
        let mut session =
            Session::create_seeded(&cash_app.save, 6_976_242_631_109_477_033).unwrap();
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
                "syndicate:construct-profit",
                "construct:las-villas:place",
                "profit",
                "profit:place:havana:syndicate:underground",
                "profit:commit",
                "end-construct",
                "advance-card",
                "event:shaded",
                "fangio:shaded:open:las-villas",
                "fangio:shaded:cash:havana:directorio:underground",
                "fangio:shaded:commit",
                "directorio:rally",
                "paid-rally:camaguey-province:place:2",
                "paid-rally:finish",
                "paid-rally:decline-launder",
                "advance-card",
                "rally",
                "paid-rally:sierra-maestra:place:4",
                "paid-rally:finish",
                "paid-rally:decline-launder",
                "syndicate:limited-operation",
                "construct:havana:place",
            ],
        );
    }
    cash_app.launch_size("3840x2160");
    let cash_paid = cash_app.settle();
    let cash_paid_obs = cash_paid["observation"].clone();
    let cash_syn_after_pay = cash_paid_obs["resources"][3].as_u64().unwrap();
    let cash_havana_before = cash_paid_obs["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "havana")
        .unwrap()["cash"]
        .clone();
    assert_eq!(cash_havana_before.as_array().unwrap().len(), 2);
    assert_eq!(
        choice_part(&cash_paid, "construct-map-line")["text"],
        "One space paid. Finish to inspect Launder (R 2.3.6)."
    );

    // Finish Construct opens pending Launder before settlement.
    choose_row(&mut cash_app, "end-construct");
    let pending = cash_app.table();
    let pending_obs = pending["observation"].clone();
    let pending_rev = pending_obs["revision"].as_u64().unwrap();
    assert_eq!(pending_obs["construct_launder_pending"], true);
    assert!(pending_obs["executing"].is_null());
    assert!(pending_obs["eligibility"]["syndicate_box"].is_null());
    assert!(pending_obs["eligibility"]["next_card"].is_null());
    assert!(pending["table"]["map_targets"].is_null());
    assert_eq!(pending_obs["construct_paid"].as_array().unwrap().len(), 1);
    assert_eq!(pending_obs["construct_paid"][0]["space"], "havana");
    assert_eq!(
        choice_part(&pending, "choice-heading")["text"],
        "Syndicate · Launder"
    );
    assert_eq!(
        choice_part(&pending, "construct-launder-line")["text"],
        "Construct payments closed · inspect Launder (R 2.3.6) or finish without it."
    );
    assert_eq!(
        choice_part(&pending, "construct-record:havana")["text"],
        "Havana · paid 5 Resources · placed 1 closed Casino"
    );
    assert_eq!(
        choice_part(&pending, "option:construct:decline-launder-label")["text"],
        "Finish without laundering"
    );
    for inspect in [
        "construct:launder:own",
        "construct:launder:other",
        "cash-transfer",
    ] {
        assert_eq!(
            choice_part(&pending, &format!("pill:{inspect}-label"))["text"],
            "INSPECT"
        );
    }

    // Inspect own-faction Launder by pointer and refuse disabled commit without mutation.
    let pending_bytes = cash_app.save_bytes();
    cash_app.activate("option:construct:launder:own", pending_rev);
    let own_tag = cash_app.table();
    // The briefing is headed by the option's rule (#508); its words follow without it.
    assert_eq!(own_tag["table"]["briefing"]["rule"], "R 2.3.6, 4.5.2");
    let own_text = tag_text(&own_tag["table"]["briefing"]);
    assert!(
        own_text.contains("Syndicate holds 1 Cash in Havana")
            && own_text.contains("except Construct")
            && own_text.contains("3.3.5"),
        "{own_text}"
    );
    cash_app.capture("raul-construct-launder-own-briefing-4k");
    cash_app.activate("choice-commit", pending_rev);
    assert_eq!(cash_app.table()["table"]["slip"]["kind"], "refusal");
    assert_eq!(cash_app.save_bytes(), pending_bytes);

    // Inspect other-faction Launder by keyboard and capture 4K briefing.
    super::map_keys::tab_to(&mut cash_app, "option:construct:launder:other");
    super::map_keys::press(&mut cash_app, "Enter", "option:construct:launder:other");
    let other_tag = cash_app.table();
    let other_text = tag_text(&other_tag["table"]["briefing"]);
    assert!(
        other_text.contains("Directorio holds 1 Cash in Havana")
            && other_text.contains("enable Syndicate")
            && other_text.contains("3.3.5"),
        "{other_text}"
    );
    cash_app.capture("raul-construct-launder-other-briefing-4k");

    // Inspect standalone voluntary Cash transfer and refuse disabled commit.
    super::map_keys::tab_to(&mut cash_app, "option:cash-transfer");
    let transfer_tag = super::map_keys::press(&mut cash_app, "Enter", "option:cash-transfer");
    let transfer_text = tag_text(&transfer_tag["table"]["briefing"]);
    assert!(
        transfer_text.contains("R 4.5.2") && transfer_text.contains("inspection only"),
        "{transfer_text}"
    );
    cash_app.activate("choice-commit", pending_rev);
    assert_eq!(cash_app.table()["table"]["slip"]["kind"], "refusal");
    assert_eq!(cash_app.save_bytes(), pending_bytes);
    cash_app.key("Escape");

    // Same-build reopen at pending Launder restores exact observation and panel.
    cash_app.quit();
    cash_app.launch_size("3840x2160");
    let reopened_pending = cash_app.settle();
    assert_eq!(reopened_pending["observation"], pending_obs);
    assert_eq!(
        choice_part(&reopened_pending, "choice-heading")["text"],
        "Syndicate · Launder"
    );

    // Held-seat refusals (unsupported, second space, Back, duplicate Finish, wrong seat)
    // and Cash-owning seat visibility (`cash-transfer`).
    let syn_cash = cash_app.seat_agent(SYNDICATE, "syndicate");
    let dr_cash = cash_app.seat_agent(super::faction_seats::DIRECTORIO, "directorio");
    let held_pending = cash_app.settle_for_agents();
    assert!(
        held_pending["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "proclamation:write"),
        "proclamation:write must stay open during pending Construct Launder"
    );
    let held_line = choice_part(&held_pending, "construct-launder-line")["text"]
        .as_str()
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        held_line.contains("Syndicate decides Launder"),
        "{held_line}"
    );
    let (_, dr_reply) = cash_app.ask(&["observe", &dr_cash]);
    assert_eq!(
        dr_reply["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [format!("{pending_rev}:cash-transfer")]
    );
    let pre_refusal_bytes = cash_app.save_bytes();
    for bad in [
        "construct:launder:own",
        "construct:launder:other",
        "cash-transfer",
        "construct:las-villas:place",
        "back-to-choice",
        "end-construct",
    ] {
        cash_app.decide(&syn_cash, bad, "refused");
    }
    cash_app.decide(&dr_cash, "construct:decline-launder", "refused");
    assert_eq!(cash_app.save_bytes(), pre_refusal_bytes);

    // Leave + rejoin Syndicate at pending Launder, then take back via keyboard seat control.
    let (code, left_cash) = cash_app.ask(&["leave", &syn_cash]);
    assert_eq!(
        (code, &left_cash["status"]),
        (0, &json!("left")),
        "{left_cash}"
    );
    let (code, rejoined_cash) = cash_app.ask(&["join", "syndicate"]);
    assert_eq!(
        (code, &rejoined_cash["status"]),
        (0, &json!("joined")),
        "{rejoined_cash}"
    );
    let syn_cash_again = rejoined_cash["player"].as_str().unwrap().to_owned();
    assert_ne!(syn_cash_again, syn_cash);
    assert_eq!(
        rejoined_cash["view"]["state"]["construct_launder_pending"],
        true
    );
    assert_eq!(rejoined_cash["view"]["proclamations"]["can_publish"], true);
    let _ = cash_app.settle_for_agents();
    super::map_keys::tab_to(&mut cash_app, "seat:syndicate:take-back");
    let after_tb = super::map_keys::press(&mut cash_app, "Enter", "seat:syndicate:take-back");
    assert_eq!(seat(&after_tb, "Syndicate")["state"], "human");
    let (_, closed_cash_syn) = cash_app.ask(&["observe", &syn_cash_again]);
    assert_eq!(closed_cash_syn["status"], "closed", "{closed_cash_syn}");
    assert_eq!(cash_app.save_bytes(), pre_refusal_bytes);

    // Commit Finish without laundering via keyboard.
    super::map_keys::tab_to(&mut cash_app, "option:construct:decline-launder");
    let decline_pin =
        super::map_keys::press(&mut cash_app, "Enter", "option:construct:decline-launder");
    let decline_text = tag_text(&decline_pin["table"]["briefing"]);
    assert!(
        decline_text.contains("Havana · paid 5 Resources · placed 1 closed Casino")
            && decline_text.contains("Records Limited Operation")
            && decline_text.contains("Underground Syndicate Guerrilla in Havana (1 Cash)")
            && decline_text.contains("Underground Directorio Guerrilla in Havana (1 Cash)")
            && decline_text.contains("R 4.5.2")
            && decline_text.contains("R 2.3.7"),
        "{decline_text}"
    );
    cash_app.capture("raul-construct-decline-launder-briefing-4k");
    let decline_choice = format!("{pending_rev}:construct:decline-launder");
    super::map_keys::tab_to(&mut cash_app, &decline_choice);
    let cash_settled = super::map_keys::press(&mut cash_app, "Enter", &decline_choice);
    let cash_settled_obs = cash_settled["observation"].clone();
    assert_eq!(cash_settled_obs["current_card"], 22);
    assert_eq!(cash_settled_obs["preview_card"], 23);
    assert_eq!(cash_settled_obs["resources"][3], cash_syn_after_pay);
    assert_eq!(cash_settled_obs["cash_available"], 2);
    assert!(cash_settled_obs["choices"].as_array().unwrap().is_empty());
    assert_eq!(
        cash_settled_obs["eligibility"]["syndicate_box"],
        "LimitedOperation"
    );
    assert_eq!(
        cash_settled_obs["eligibility"]["eligible"],
        json!([true, false, true, false])
    );
    assert_eq!(
        cash_settled_obs["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "havana")
            .unwrap()["cash"],
        cash_havana_before
    );
    assert_eq!(cash_settled["table"]["wads"].as_array().unwrap().len(), 2);
    // Directorio is still agent-held (mixed seats), so verify proclamation composer closed
    // and Directorio publish refused on settled Cash-bearing Raúl without save mutation.
    assert!(
        cash_settled["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["name"] != "proclamation:write"),
        "proclamation:write must close once Cash-bearing Construct settles Raúl"
    );
    let cash_settled_bytes = cash_app.save_bytes();
    let (_, dr_settled_reply) = cash_app.ask(&["observe", &dr_cash]);
    assert_eq!(
        dr_settled_reply["view"]["proclamations"]["can_publish"],
        false
    );
    let cash_settled_rev = cash_settled_obs["revision"].as_u64().unwrap().to_string();
    let (pub_code, dr_refused_pub) = cash_app.ask(&[
        "publish",
        &dr_cash,
        &cash_settled_rev,
        "22",
        "Settled Cash-bearing Raúl must refuse proclamation.",
    ]);
    assert_eq!(
        (pub_code, &dr_refused_pub["status"]),
        (1, &json!("refused")),
        "{dr_refused_pub}"
    );
    assert_eq!(cash_app.save_bytes(), cash_settled_bytes);
    cash_app.capture("raul-construct-cash-settled-4k");

    // Reopen settled Cash-bearing result on the same build.
    cash_app.quit();
    cash_app.launch_size("3840x2160");
    assert_eq!(cash_app.settle()["observation"], cash_settled_obs);
    cash_app.quit();
}

/// Steps the seat's clock until the advance is `seconds` old, to the nearest step,
/// and returns what the table shows then. The table is still unsettled.
pub(super) fn advance_to(app: &mut Native, seconds: f64) -> Value {
    let elapsed = app.observe()["table"]["piles"]["advance"]["elapsed"]
        .as_f64()
        .expect("a card is in the air");
    let steps = ((seconds - elapsed) * 60.).round() as u32;
    assert!(steps > 0, "the advance is already {elapsed} s old");
    let held = app.request(json!({"op":"settle","steps":steps}), true);
    assert_eq!(held["status"], "unsettled", "{held}");
    let view = app.observe();
    let now = view["table"]["piles"]["advance"]["elapsed"]
        .as_f64()
        .unwrap();
    assert!((now - seconds).abs() < 0.009, "{now} s, not {seconds} s");
    assert_eq!(view["table"]["settled"], false);
    assert_eq!(view["table"]["pending"], json!(["card advance"]));
    view
}

/// The piles as the tray draws them and the numbers over them, while a card is in
/// the air: each pile's cards and what lies on top. The count discs are not shown then.
fn assert_cards_shown(view: &Value, played: (u64, Value), deck: (u64, Value), faces: u64) {
    let piles = &view["table"]["piles"];
    let drawn = piles["piles"].as_array().unwrap();
    assert_eq!(drawn.len(), 2, "{piles}");
    for (pile, (cards, top)) in drawn.iter().zip([played, deck]) {
        assert_eq!(pile["cards"], cards, "{pile}");
        assert_eq!(pile["top"], top, "{pile}");
    }
    assert_eq!(piles["faces"], faces, "{piles}");
    assert_eq!(piles["pips"], json!([true, false, false, false]));
    // No count disc is shown while a card is in the air: the cards pass where the discs
    // lie, and looked as if they cut through them (the owner, 2026-11-23, #146).
    let parts = card_piles::parts(view);
    for part in [
        "played-count-disc",
        "played-count",
        "deck-count-disc",
        "deck-count",
    ] {
        assert!(
            !parts.contains_key(part),
            "{part} is shown while a card is in the air"
        );
    }
    assert_eq!(piles["discs"], json!([]), "{piles}");
    assert_eq!(parts["propaganda-caption"].0, "1 of 4 played");
}

/// Where two rectangles overlap, 4 px in from the overlap's edges, if they do.
fn overlap(a: [f64; 4], b: [f64; 4]) -> Option<[f64; 4]> {
    let both = [
        a[0].max(b[0]) + 4.,
        a[1].max(b[1]) + 4.,
        a[2].min(b[2]) - 4.,
        a[3].min(b[3]) - 4.,
    ];
    (both[2] > both[0] && both[3] > both[1]).then_some(both)
}

/// How many 6 px blocks of `region` in a capture differ from the card face drawn at
/// `card` by more than a letter's ink would leave unnoticed: 40 levels in the mean of
/// the block. The face drawn alone stays well within that.
fn inked_blocks(
    capture: &image::RgbImage,
    region: [f64; 4],
    card: [f64; 4],
    face: &image::RgbImage,
) -> usize {
    let (width, height) = (card[2] - card[0], card[3] - card[1]);
    let half = (3. * f64::from(face.width()) / width).max(1.) as u32;
    let mut inked = 0;
    let mut worst: f64 = 0.;
    let mut y = region[1] + 3.;
    while y <= region[3] - 3. {
        let mut x = region[0] + 3.;
        while x <= region[2] - 3. {
            let shown = card_piles::block(capture, [x, y], 3);
            let printed = card_piles::block(
                face,
                [
                    (x - card[0]) / width * f64::from(face.width()),
                    (y - card[1]) / height * f64::from(face.height()),
                ],
                half,
            );
            let apart = shown
                .iter()
                .zip(printed)
                .map(|(s, p)| (s - p).abs())
                .sum::<f64>()
                / 3.;
            worst = worst.max(apart);
            if apart > 40. {
                inked += 1;
            }
            x += 6.;
        }
        y += 6.;
    }
    eprintln!("region {region:?}: {inked} inked blocks, the worst {worst:.1} levels apart");
    inked
}

/// The card advance is saved once and then shown (#145; ADR 0001; R 2.3.8). From the
/// save as it stands on card 17, with 18 cards played and 34 in the deck:
///
/// - the commit writes the save before a card has moved, and nothing writes it again;
/// - the preview, card 18, lifts off the deck and crosses to the played pile while
///   the deck shows the original back; the deck lies at 33 cards from the moment it
///   leaves, and at 32 under the card that then turns over, and the played pile at 19
///   from the moment it lands; neither count disc is shown until the cards are at rest;
/// - card 19 then turns over where it lies, its back showing until it is on edge;
/// - settled, the piles are 19 with card 18 and 33 with card 19, in every run;
/// - a click, Space and Enter each land that state at once and do nothing else;
/// - a restart during the motion shows the cards at rest with the advance made once,
///   and the recovery record is the exact save from before it;
/// - a missing or altered card back refuses launch, naming the file, and changes
///   neither the save nor its recovery record.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained frames of the four steps"]
fn native_card_advance_moves_the_cards_and_lands_saved() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-145"));
    fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("card-advance-")
        .tempdir_in(evidence.canonicalize().unwrap())
        .unwrap()
        .keep();
    eprintln!("card advance evidence: {}", root.display());
    // The position: the shaded Event played to card end.
    let source = root.join("card-17.json");
    finish_event(&source, "shaded");
    let saved = fs::read(&source).unwrap();
    let prior = fs::read(previous_path(&source)).unwrap();
    let back = image::open(
        PathBuf::from(std::env::var_os("CUBA_TEST_CARDS").unwrap())
            .join("cuba-libre-card-back.png"),
    )
    .unwrap()
    .to_rgb8();

    let mut app = advance_run(&root, "shown", &saved, &prior);
    assert_missing_or_changed_back_refuses(&app, &saved, &prior);

    // Step 1: at rest on card 17.
    app.launch_size("3840x2160");
    app.request(json!({"op":"settle"}), true);
    let before = app.table();
    let revision = before["observation"]["revision"].as_u64().unwrap();
    card_piles::assert_piles(&before, 18, 34, 17, 18);
    assert_eq!(before["table"]["piles"]["advance"], Value::Null);
    app.capture("1-rest-card-17");
    card_piles::assert_piles_drawn(&app, "1-rest-card-17", &before);
    let faces: Vec<[f64; 4]> = before["table"]["piles"]["piles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pile| rect_of(&pile["face"]))
        .collect();
    let (played_face, deck_face) = (faces[0], faces[1]);

    // The commit: saved before anything has moved.
    commit_advance(&mut app, revision);
    let advanced = fs::read(&app.save).unwrap();
    assert_ne!(advanced, saved, "the advance is saved as it is applied");
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    let committed = Session::open(&app.save, None).unwrap().observe();
    assert_eq!(committed.revision, revision + 1);
    assert_eq!((committed.current_card, committed.preview_card), (18, 19));
    let leaving = app.observe();
    let after = leaving["observation"].clone();
    assert_eq!(after, serde_json::to_value(&committed).unwrap());
    let flying = &leaving["table"]["piles"]["advance"];
    assert_eq!(flying["card"], 18, "{flying}");
    assert_eq!(flying["step"], "crossing", "{flying}");
    assert_eq!(flying["showing"], "face", "{flying}");
    let started = flying["elapsed"].as_f64().unwrap();
    assert!(started < 0.1, "the motion starts at the commit: {flying}");
    // Still over the deck: it has moved less than a tenth of the way in that time.
    let at = rect_of(&flying["bounds"]);
    assert!(
        at[0] <= deck_face[0] + 1. && at[0] > deck_face[0] - 36. && at[2] > deck_face[2] - 36.,
        "{at:?}"
    );
    assert_eq!(leaving["table"]["pending"], json!(["card advance"]));
    // The deck is a card thinner as the card leaves it; the played pile waits.
    assert_cards_shown(&leaving, (18, json!(17)), (33, json!("back")), 1);
    // A seat that connects now finds the same moment, not a new start: every request
    // here is its own connection, and only the seat's steps move the clock.
    let again = app.observe();
    assert_eq!(again["table"]["piles"], leaving["table"]["piles"]);
    // Anything but the landing is refused while the card is in the air.
    let tab = app.request(json!({"op":"key","revision":revision+1,"key":"Tab"}), false);
    assert!(
        tab["error"]
            .as_str()
            .unwrap()
            .starts_with("The table is busy (card advance)"),
        "{tab}"
    );
    let choice = format!("{}:government:pass", revision + 1);
    let early = app.request(
        json!({"op":"activate","revision":revision+1,"choice":choice}),
        false,
    );
    assert!(
        early["error"].as_str().unwrap().contains("card advance"),
        "{early}"
    );

    // Step 2, halfway: the card is between the piles and 30 mm up, which the tray's
    // view shows 73.6 px toward the top of the screen and 0.76% larger (#145's
    // worked view: 4 m above the cards, the lens 2 m in front of their near edge).
    let crossing = advance_to(&mut app, 0.4);
    let flying = &crossing["table"]["piles"]["advance"];
    assert_eq!(flying["card"], 18, "{flying}");
    assert_eq!(flying["step"], "crossing", "{flying}");
    let at = rect_of(&flying["bounds"]);
    let middle = (played_face[0] + deck_face[2]) / 2.;
    assert!(((at[0] + at[2]) / 2. - middle).abs() < 3., "{at:?}");
    let rise = (played_face[1] + played_face[3]) / 2. - (at[1] + at[3]) / 2.;
    assert!((rise - 73.6).abs() < 3., "the card shows {rise} px up");
    assert!((at[2] - at[0] - 300. * 1.0076).abs() < 2.5, "{at:?}");
    assert_cards_shown(&crossing, (18, json!(17)), (33, json!("back")), 1);
    app.capture("2-crossing-halfway");
    // The card in the air is above the table, so it draws over the labels it passes,
    // as the advance sheet draws it: where it covers "CURRENT CARD" and "PREVIEW" the
    // frame shows card 18's face and no letter (#137's review).
    let shot = image::open(app.root.join("2-crossing-halfway.png"))
        .unwrap()
        .to_rgb8();
    let face_18 = image::open(app.cards.join("card-18.png"))
        .unwrap()
        .to_rgb8();
    let parts = card_piles::parts(&crossing);
    let mut covered = 0;
    for label in ["played-label", "deck-label"] {
        let under = overlap(parts[label].1, at);
        if let Some(under) = under {
            covered += 1;
            let inked = inked_blocks(&shot, under, at, &face_18);
            assert_eq!(
                inked, 0,
                "{label} shows over the card in the air ({under:?})"
            );
        }
    }
    assert_eq!(covered, 2, "the card at halfway covers both labels: {at:?}");
    // Step 2, nearly there: the card is clear of the deck, which shows the back.
    let arriving = advance_to(&mut app, 0.7);
    app.capture("2-crossing-arriving");
    let shot = image::open(app.root.join("2-crossing-arriving.png"))
        .unwrap()
        .to_rgb8();
    let own = card_piles::face_distance(&shot, deck_face, &back);
    assert!(own < 8., "the deck is {own} levels from the card back");
    assert_eq!(arriving["table"]["piles"]["advance"]["card"], 18);

    // Step 3: card 18 has landed and counts; card 19 turns over, back first.
    let turning = advance_to(&mut app, 1.0);
    let flying = &turning["table"]["piles"]["advance"];
    assert_eq!(flying["card"], 19, "{flying}");
    assert_eq!(flying["step"], "turning", "{flying}");
    assert_eq!(flying["showing"], "back", "{flying}");
    assert_cards_shown(&turning, (19, json!(18)), (32, json!("back")), 1);
    // It turns where it lies: its middle is the deck's, and it is narrower than a
    // card lying flat.
    let at = rect_of(&flying["bounds"]);
    assert!(
        ((at[0] + at[2]) / 2. - (deck_face[0] + deck_face[2]) / 2.).abs() < 4.,
        "{at:?}"
    );
    assert!(at[2] - at[0] < 290., "{at:?}");
    let tray = rect_of(&turning["table"]["piles"]["tray"]);
    app.capture("3-turning-back");
    let shot = image::open(app.root.join("3-turning-back.png"))
        .unwrap()
        .to_rgb8();
    let own = card_piles::face_distance(&shot, played_face, &{
        image::open(app.cards.join("card-18.png"))
            .unwrap()
            .to_rgb8()
    });
    assert!(own < 8., "the played pile is {own} levels from card 18");
    // On its edge, and then past it with the face showing; never outside the tray.
    let upright = advance_to(&mut app, 0.8 + 0.35);
    let at = rect_of(&upright["table"]["piles"]["advance"]["bounds"]);
    assert!(
        at[1] > tray[1] + 8. && at[3] < tray[3],
        "{at:?} in {tray:?}"
    );
    app.capture("3-turning-on-edge");
    let facing = advance_to(&mut app, 1.3);
    let flying = &facing["table"]["piles"]["advance"];
    assert_eq!(flying["card"], 19, "{flying}");
    assert_eq!(flying["showing"], "face", "{flying}");
    app.capture("3-turning-face");

    // Step 4: at rest on card 18. Nothing was saved after the commit.
    app.request(json!({"op":"settle"}), true);
    let rest = app.table();
    card_piles::assert_piles(&rest, 19, 33, 18, 19);
    assert_eq!(rest["table"]["piles"]["advance"], Value::Null);
    assert_eq!(rest["observation"], after);
    app.capture("4-rest-card-18");
    card_piles::assert_piles_drawn(&app, "4-rest-card-18", &rest);
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    app.quit();

    // A click, Space and Enter each land the same state at once and act on nothing.
    // The owner's click lands the cards wherever it falls: on the card area, on a
    // space of the map, which it does not pick, and on a decision's control, which it
    // does not pin.
    for (by, at) in [
        ("click", 0.3),
        ("map", 0.5),
        ("decision", 1.2),
        ("space", 1.1),
        ("enter", 0.3),
    ] {
        let mut app = advance_run(&root, &format!("skip-{by}"), &saved, &prior);
        app.launch_size("3840x2160");
        app.request(json!({"op":"settle"}), true);
        commit_advance(&mut app, revision);
        let held = advance_to(&mut app, at);
        assert!(held["table"]["piles"]["advance"].is_object());
        app.capture("in-the-air");
        let click = |component: &str| {
            (
                json!({"op":"activate","revision":revision+1,"component":component}),
                "activated",
            )
        };
        let (skip, status) = match by {
            "click" => click("area:cards"),
            "map" => click("space:havana"),
            "decision" => click("option:government:pass"),
            "space" => (
                json!({"op":"key","revision":revision+1,"key":"Space","focused":"card-advance"}),
                "pressed",
            ),
            _ => (
                json!({"op":"key","revision":revision+1,"key":"Enter","focused":"card-advance"}),
                "pressed",
            ),
        };
        let skipped = app.request(skip, true);
        assert_eq!(skipped["status"], status, "{by}: {skipped}");
        // At once: the reply's own table has the cards down, before any settling.
        let landed = app.observe();
        assert_eq!(landed["table"]["piles"]["advance"], Value::Null, "{by}");
        assert_eq!(
            landed["table"]["piles"]["piles"], rest["table"]["piles"]["piles"],
            "{by}"
        );
        // And nothing else: no space picked, no option pinned, no tag opened or closed.
        for what in ["choice", "popover", "briefing", "card", "pile_tag"] {
            assert_eq!(
                landed["table"][what], held["table"][what],
                "{by} changed table.{what}"
            );
        }
        assert_eq!(landed["observation"], after, "{by}");
        app.request(json!({"op":"settle"}), true);
        let landed = app.table();
        card_piles::assert_piles(&landed, 19, 33, 18, 19);
        assert_eq!(landed["table"]["piles"], rest["table"]["piles"], "{by}");
        assert_eq!(landed["observation"], after, "{by}: a skip decides nothing");
        assert_eq!(landed["table"]["choice"]["pinned"], Value::Null, "{by}");
        assert_eq!(landed["table"]["card"]["shown"], Value::Null, "{by}");
        assert_eq!(fs::read(&app.save).unwrap(), advanced, "{by}");
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved, "{by}");
        app.capture("landed");
        card_piles::assert_piles_drawn(&app, "landed", &landed);
        app.quit();
    }

    // A card's tag follows the cards as the pile tags do (#137's review): the model is
    // on card 18 from the commit, while the table shows card 17 current and the
    // deck's back until card 19 has turned. A tag pinned before the advance closes for
    // the motion and is back, still pinned, once the cards have landed, on the card
    // that then lies there.
    let mut app = advance_run(&root, "card-tags", &saved, &prior);
    app.launch_size("3840x2160");
    app.request(json!({"op":"settle"}), true);
    app.activate("card:preview", revision);
    app.point("area:propaganda");
    let pinned = app.table();
    let tag = &pinned["table"]["card"]["shown"];
    assert_eq!(
        (tag["card"].clone(), tag["pinned"].clone()),
        (json!("card:preview"), json!(true)),
        "{tag}"
    );
    assert_eq!(tag["number"], 18, "{tag}");
    commit_advance(&mut app, revision);
    assert_eq!(app.observe()["table"]["card"]["shown"], Value::Null);
    for at in [0.4, 1.0, 1.3] {
        let held = advance_to(&mut app, at);
        assert_eq!(held["table"]["card"]["shown"], Value::Null, "at {at} s");
    }
    app.capture("no-card-tag-in-the-air");
    app.request(json!({"op":"settle"}), true);
    let landed = app.table();
    card_piles::assert_piles(&landed, 19, 33, 18, 19);
    let tag = &landed["table"]["card"]["shown"];
    assert_eq!(
        (tag["card"].clone(), tag["pinned"].clone()),
        (json!("card:preview"), json!(true)),
        "{tag}"
    );
    assert_eq!(tag["number"], 19, "{tag}");
    assert_eq!(tag["title"], "19 · Sierra Maestra Manifesto", "{tag}");
    app.capture("card-tag-landed");
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    app.quit();

    // A pile's tag states the model's piles, which are a card ahead of the piles on
    // the table while a card is in the air. An open tag closes for the motion and is
    // back as the cards land, with the numbers their discs and the pips then read.
    let mut app = advance_run(&root, "pile-tags", &saved, &prior);
    app.launch_size("3840x2160");
    app.request(json!({"op":"settle"}), true);
    app.point("pile:deck");
    let open = app.table();
    let tag = &open["table"]["pile_tag"]["shown"];
    assert_eq!(tag["pile"], "pile:deck", "{tag}");
    assert_eq!(
        tag["ledger"][0][1],
        open["observation"]["deck"]["words"]["cards"]
    );
    assert!(
        tag["ledger"][0][1].as_str().unwrap().starts_with("34"),
        "{tag}"
    );
    // The keyboard commits the advance while the pointer stays on the deck's disc.
    let advance = format!("{revision}:advance-card");
    app.request(json!({"op":"key","revision":revision,"key":"Tab"}), true);
    app.request(json!({"op":"settle"}), true);
    assert_eq!(app.table()["table"]["choice"]["focus"], advance);
    let pressed = app.request(
        json!({"op":"key","revision":revision,"key":"Enter","focused":advance}),
        true,
    );
    assert_eq!(pressed["status"], "pressed", "{pressed}");
    let flying = app.observe();
    assert_eq!(flying["observation"], after);
    assert_eq!(flying["table"]["piles"]["advance"]["card"], 18);
    assert_eq!(flying["table"]["pile_tag"]["shown"], Value::Null);
    let held = advance_to(&mut app, 0.5);
    assert_eq!(held["table"]["pile_tag"]["shown"], Value::Null);
    app.capture("no-tag-in-the-air");
    // Landed by Space: the deck's tag is back in the reply, counting 33.
    app.request(
        json!({"op":"key","revision":revision+1,"key":"Space","focused":"card-advance"}),
        true,
    );
    let landed = app.observe();
    let tag = &landed["table"]["pile_tag"]["shown"];
    assert_eq!(tag["pile"], "pile:deck", "{tag}");
    assert_eq!(tag["ledger"][0][1], after["deck"]["words"]["cards"]);
    assert!(
        tag["ledger"][0][1].as_str().unwrap().starts_with("33"),
        "{tag}"
    );
    app.request(json!({"op":"settle"}), true);
    let landed = app.table();
    card_piles::assert_piles(&landed, 19, 33, 18, 19);
    assert_eq!(landed["observation"], after);
    app.capture("deck-tag-landed");
    // And the played pile's: 19 cards and one of four Propaganda cards played.
    app.point("pile:played");
    let shown = app.table();
    let tag = &shown["table"]["pile_tag"]["shown"];
    assert_eq!(tag["pile"], "pile:played", "{tag}");
    assert!(
        tag["ledger"][0][1].as_str().unwrap().starts_with("19"),
        "{tag}"
    );
    assert_eq!(tag["ledger"][1][1], "1 of 4 played", "{tag}");
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    app.quit();

    // A restart while the card is in the air: the cards at rest, one advance, and
    // the exact save from before it as the recovery record.
    let mut app = advance_run(&root, "restart", &saved, &prior);
    app.launch_size("3840x2160");
    app.request(json!({"op":"settle"}), true);
    commit_advance(&mut app, revision);
    advance_to(&mut app, 0.35);
    app.capture("in-the-air");
    app.quit();
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    app.launch_size("3840x2160");
    let resumed = app.observe();
    assert_eq!(resumed["observation"], after);
    assert_eq!(resumed["table"]["piles"]["advance"], Value::Null);
    assert!(
        !resumed["table"]["pending"]
            .as_array()
            .unwrap()
            .contains(&json!("card advance")),
        "{}",
        resumed["table"]["pending"]
    );
    app.request(json!({"op":"settle"}), true);
    let resumed = app.table();
    card_piles::assert_piles(&resumed, 19, 33, 18, 19);
    assert_eq!(resumed["table"]["piles"], rest["table"]["piles"]);
    assert!(
        resumed["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|choice| !choice["id"].as_str().unwrap().ends_with(":advance-card")),
        "no second advance is offered"
    );
    for request in [
        json!({"op":"activate","revision":revision,"choice":format!("{revision}:advance-card")}),
        json!({"op":"activate","revision":revision+1,"choice":format!("{}:advance-card", revision+1)}),
    ] {
        app.request(request, false);
    }
    assert_eq!(app.observe()["observation"], after);
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    app.capture("resumed-at-rest");
    card_piles::assert_piles_drawn(&app, "resumed-at-rest", &resumed);
    app.quit();
}

/// A card directory with every face but no card back, and then with a back one bit
/// off, refuses launch. The refusal names the file and how to supply it; no save is
/// created, and an existing save and its recovery record keep their bytes.
fn assert_missing_or_changed_back_refuses(app: &Native, saved: &[u8], prior: &[u8]) {
    const BACK: &str = "cuba-libre-card-back.png";
    let wrong_cards = tempfile::tempdir().unwrap();
    for name in [
        "card-17.png",
        "card-18.png",
        "card-19.png",
        "card-20.png",
        "card-21.png",
        "card-22.png",
        "card-23.png",
    ] {
        fs::copy(app.cards.join(name), wrong_cards.path().join(name)).unwrap();
    }
    let fresh = app.root.join("never-created.json");
    for problem in ["missing", "changed"] {
        if problem == "changed" {
            let mut bytes = fs::read(app.cards.join(BACK)).unwrap();
            bytes[100] ^= 1;
            fs::write(wrong_cards.path().join(BACK), bytes).unwrap();
        }
        for save in [&app.save, &fresh] {
            let output = probe_card_admission(wrong_cards.path(), save);
            fs::write(
                app.root.join(format!("{problem}-back.stderr")),
                &output.stderr,
            )
            .unwrap();
            let reason = String::from_utf8_lossy(&output.stderr);
            assert!(
                !output.status.success(),
                "a {problem} card back was accepted"
            );
            assert!(
                reason.contains(BACK) && reason.contains("--cards") && reason.contains("c905d7a7"),
                "{reason}"
            );
        }
        assert_eq!(fs::read(&app.save).unwrap(), saved);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), prior);
        assert!(!fresh.exists() && !previous_path(&fresh).exists());
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the Manifesto handoffs, editions and next menu"]
fn native_manifesto_declines_wake_held_syndicate_and_resume_in_order() {
    use super::faction_seats::{M26, SYNDICATE};
    use cuba_libre_unfolded::Faction;

    let mut app = super::available_forces::unlaunched("manifesto-declines-", "issue-240");
    finish_event(&app.save, "shaded");
    let mut session = Session::open(&app.save, None).unwrap();
    for action in [
        "advance-card",
        "government:pass",
        "syndicate:construct",
        "construct:camaguey-city:place",
        "end-construct",
    ] {
        let seen = session.observe();
        session
            .submit(
                seen.owner,
                seen.revision,
                &format!("{}:{action}", seen.revision),
            )
            .unwrap();
        if action == "advance-card" {
            session
                .publish_as_human(
                    Faction::M26,
                    seen.revision + 1,
                    18,
                    "We will wait for the next card.",
                )
                .unwrap();
        }
    }
    drop(session);
    app.launch_size("3840x2160");
    app.choose("advance-card");
    let m26 = app.seat_agent(M26, "26july");
    let before = app.table()["observation"].clone();
    let at = before["revision"].as_u64().unwrap().to_string();
    let (code, fresh) = app.ask(&["observe", &m26]);
    assert_eq!(
        (code, &fresh["view"]["proclamations"]["can_publish"]),
        (0, &json!(true))
    );
    assert_eq!(fresh["view"]["proclamations"]["published"][0]["card"], 18);
    let (code, published) = app.ask(&["publish", &m26, &at, "19", "The Manifesto is before us."]);
    assert_eq!(
        (code, &published["status"]),
        (0, &json!("published")),
        "{published}"
    );
    assert_eq!(published["view"]["proclamations"]["can_publish"], false);
    assert_eq!(app.table()["observation"], before);
    let words = published["view"]["proclamations"]["published"].clone();
    assert_eq!(words[1]["card"], 19);
    assert_eq!(words[1]["author"], "M26");
    assert_eq!(app.table()["table"]["proclamations"]["open"], 2);
    app.capture("manifesto-publication-on-card-19");
    app.key("Escape");

    app.decide(&m26, "m26:event", "applied");
    let m26_turn = app.table();
    assert_eq!(m26_turn["observation"]["owner"], "M26");
    assert_eq!(m26_turn["observation"]["event_executor"], "M26");
    assert_eq!(
        choice_part(&m26_turn, "choice-heading")["text"],
        "Sierra Maestra Manifesto"
    );
    assert_eq!(
        choice_part(&m26_turn, "choice-subtitle")["text"],
        "26July executes the Event.\n26July decides whether to place."
    );
    assert!(m26_turn["table"]["newspaper"]["open"].is_null());
    app.offers_nothing();
    app.capture("manifesto-26july-decision");
    app.decide(&m26, "manifesto:decline", "applied");

    let directorio_turn = app.table();
    assert_eq!(directorio_turn["observation"]["owner"], "Directorio");
    let first_edition = &directorio_turn["table"]["newspaper"]["open"]["report"];
    assert_eq!(first_edition["faction"], "M26");
    assert_eq!(first_edition["complete"], false);
    assert_eq!(
        manifesto_articles(first_edition),
        ["26July declined placement."]
    );
    app.capture("manifesto-edition-for-directorio");
    app.key("Escape");
    let revision = app.revision();
    let saved = app.save_bytes();
    for action in ["transfer", "remove"] {
        app.activate(&format!("option:{action}"), revision);
        let pinned = app.table();
        assert_eq!(pinned["table"]["choice"]["pinned"], action);
        assert_eq!(
            choice_part(&pinned, "choice-commit-label")["text"],
            "26July's seat chooses"
        );
        let controls = pinned["table"]["controls"].as_array().unwrap();
        assert!(
            controls.iter().any(|control| {
                control["name"] == "choice-commit" && control["choice"] == false
            })
        );
        assert!(
            !controls
                .iter()
                .any(|control| control["name"] == format!("{revision}:{action}"))
        );
        app.activate("choice-commit", revision);
        let mut focus = app.table();
        for _ in 0..48 {
            if focus["table"]["choice"]["focus"] == "choice-commit" {
                break;
            }
            focus = app.key("Tab");
        }
        assert_eq!(focus["table"]["choice"]["focus"], "choice-commit");
        app.request(
            json!({"op":"key","revision":revision,"key":"Enter","focused":"choice-commit"}),
            true,
        );
        let after = app.observe();
        assert_eq!(
            after["table"]["notice"],
            "Only 26July's seat can choose this option."
        );
        assert_eq!(after["observation"], pinned["observation"]);
        assert_eq!(app.save_bytes(), saved);
        app.capture(&format!("manifesto-held-{action}-inspection"));
    }
    app.key("Escape");
    let pending = app.table()["observation"].clone();
    let pending_bytes = app.save_bytes();
    let previous_bytes = fs::read(previous_path(&app.save)).unwrap();
    app.quit();

    app.launch_size("3840x2160");
    let returned = app.observe();
    assert_eq!(returned["observation"], pending);
    assert_eq!(app.save_bytes(), pending_bytes);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), previous_bytes);
    assert!(returned["table"]["newspaper"]["open"].is_null());
    let documents = returned["table"]["proclamations"]["documents"]
        .as_array()
        .unwrap();
    assert_eq!(documents.len(), 2);
    for (document, published) in documents.iter().zip(words.as_array().unwrap()) {
        for key in ["card", "author", "text"] {
            assert_eq!(document[key], published[key]);
        }
        assert_eq!(document["read"], true);
    }
    app.capture("manifesto-restarted-for-directorio");

    let m26 = app.seat_agent(M26, "26july");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let prior_revision = app.revision();
    let (code, spent) = app.ask(&["observe", &m26]);
    assert_eq!(code, 0);
    assert_eq!(spent["view"]["proclamations"]["published"], words);
    assert_eq!(spent["view"]["proclamations"]["can_publish"], false);
    let (code, refused) = app.ask(&["publish", &m26, &prior_revision.to_string(), "19", "Again."]);
    assert_eq!((code, &refused["status"]), (1, &json!("refused")));
    assert!(
        refused["error"]
            .as_str()
            .unwrap()
            .contains("already published")
    );
    assert_eq!(app.save_bytes(), pending_bytes);

    assert_eq!(spent["view"]["state"]["event_executor"], "M26");
    let mut waiting = app.player("syndicate-wait", &["wait", &syndicate]);
    app.until_waiting("Syndicate");
    assert!(waiting.ended().is_none());
    assert_eq!(returned["observation"]["eligible"][3], false);
    app.activate("space:camaguey-province", prior_revision);
    let inspect = app.table();
    assert!(
        inspect["table"]["popover"]["card"]["subtitle"]
            .as_str()
            .unwrap()
            .contains("Directorio has 1 Underground Guerrilla")
    );
    app.capture("manifesto-placement-inspection");
    assert_eq!(app.save_bytes(), pending_bytes);
    assert!(waiting.ended().is_none());
    app.key("Escape");
    app.activate("option:manifesto:decline", prior_revision);
    let preview = app.table();
    assert_eq!(
        choice_part(&preview, "choice-subtitle")["text"],
        "26July executes the Event.\nDirectorio decides whether to place."
    );
    assert!(
        tag_text(&preview["table"]["briefing"]).contains(
            "Directorio places no pieces and spends no Resources. Syndicate decides next."
        )
    );
    assert_briefing_lines_fit(&preview);
    app.capture("manifesto-directorio-decline-preview");
    app.choose("manifesto:decline");

    let (code, awake) = app.answered(&mut waiting);
    assert_eq!((code, &awake["status"]), (0, &json!("decision")));
    let seen = &awake["view"];
    assert_eq!(seen["decision"]["faction"], "Syndicate");
    assert_eq!(seen["decision"]["yours"], true);
    assert_eq!(seen["state"]["eligibility"]["eligible"][3], false);
    assert_eq!(seen["state"]["event_executor"], "M26");
    assert_eq!(
        seen["state"]["manifesto"]["declines"],
        json!(["M26", "Directorio"])
    );
    let at = seen["revision"].as_u64().unwrap().to_string();
    let id = format!("{at}:manifesto:decline");
    let decline = seen["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == id)
        .unwrap();
    assert_eq!(decline["supported"], true);
    assert_eq!(
        decline["explanation"],
        "Syndicate places no pieces and spends no Resources. Government decides next."
    );
    app.offers_nothing();
    app.capture("manifesto-syndicate-woke-ineligible");
    let committed = app.save_bytes();
    let prior = fs::read(previous_path(&app.save)).unwrap();
    let (code, wrong_seat) = app.ask(&["choose", &m26, &at, &id]);
    assert_eq!((code, &wrong_seat["status"]), (1, &json!("refused")));
    assert!(
        wrong_seat["error"]
            .as_str()
            .unwrap()
            .contains("decision owner")
    );
    let (code, stale) = app.ask(&[
        "choose",
        &syndicate,
        &prior_revision.to_string(),
        &format!("{prior_revision}:manifesto:decline"),
    ]);
    assert_eq!((code, &stale["status"]), (1, &json!("refused")));
    assert!(
        stale["error"]
            .as_str()
            .unwrap()
            .contains("Stale: the match is at revision")
    );
    assert_eq!(app.save_bytes(), committed);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), prior);
    app.decide(&syndicate, "manifesto:decline", "applied");

    let government_turn = app.table();
    assert_eq!(government_turn["observation"]["owner"], "Government");
    let middle_edition = &government_turn["table"]["newspaper"]["open"]["report"];
    assert_eq!(middle_edition["faction"], "M26");
    assert_eq!(middle_edition["complete"], false);
    assert_eq!(
        manifesto_articles(middle_edition),
        [
            "Directorio declined placement.",
            "Syndicate declined placement.",
        ]
    );
    app.capture("manifesto-edition-for-government");
    app.key("Escape");
    let at = app.revision();
    app.activate("option:manifesto:decline", at);
    let preview = app.table();
    assert_eq!(
        choice_part(&preview, "choice-subtitle")["text"],
        "26July executes the Event.\nGovernment decides whether to place."
    );
    // The decline that ends the Event lists what it records (cleanup R1): 26July's
    // Event box and its Eligibility for card 20; the rest is a rule note.
    let told = tag_text(&preview["table"]["briefing"]);
    for words in [
        "Records Event (R 2.3.4)",
        "26July stays Eligible for card 20",
        "Government places no pieces and spends no Resources.",
        "The Event ends. Directorio has the 2nd Eligible choices.",
    ] {
        assert!(told.contains(words), "{words}: {told}");
    }
    assert_briefing_lines_fit(&preview);
    app.capture("manifesto-government-decline-preview");
    app.choose("manifesto:decline");

    let finish = app.table();
    let last_edition = &finish["table"]["newspaper"]["open"]["report"];
    assert_eq!(last_edition["complete"], true);
    assert_eq!(last_edition["faction"], "M26");
    assert_eq!(last_edition["recorded"], "Event");
    assert_eq!(
        manifesto_articles(last_edition),
        ["Government declined placement."]
    );
    app.capture("manifesto-edition-at-completion");
    app.key("Escape");
    let final_view = app.table();
    assert_manifesto_result(
        &final_view,
        [
            "26July · declined placement",
            "Directorio · declined placement",
            "Syndicate · declined placement",
            "Government · declined placement",
        ],
    );
    assert_eq!(
        choice_part(&final_view, "option:directorio:pass-label")["text"],
        "Pass"
    );
    assert_eq!(
        choice_part(&final_view, "option:directorio:operation-label")["text"],
        "Operation with optional Special Activity"
    );
    let label = choice_part(&final_view, "option:directorio:operation-label");
    let status = choice_part(&final_view, "pill:directorio:operation-label");
    let [_, top, right, bottom] = rect_of(&label["bounds"]);
    let [left, ..] = rect_of(&status["bounds"]);
    assert!(
        right < left && bottom - top < 40.,
        "{label} beside {status}"
    );
    app.capture("manifesto-directorio-second-eligible-menu");
    let observation = &final_view["observation"];
    assert_eq!(
        observation["next"]["options"],
        json!([
            "Pass (+1 if executed later)",
            "Operation (with or without a Special Activity)"
        ])
    );
    assert_eq!(observation["owner"], "Directorio");
    assert_eq!(observation["eligible"], before["eligible"]);
    assert_eq!(observation["eligibility"]["m26_next_card"], true);
    assert_eq!(observation["executing"], Value::Null);
    for same in [
        "available",
        "spaces",
        "resources",
        "standings",
        "piles",
        "passed",
    ] {
        assert_eq!(observation[same], before[same], "{same}");
    }
    let at = observation["revision"].as_u64().unwrap();
    let saved = app.save_bytes();
    for (action, title, rule, effect) in [
        (
            "directorio:pass",
            "Pass",
            "R 1.8, 2.3.3",
            "stay Eligible and gain 1 Resource",
        ),
        (
            "directorio:operation",
            "Operation",
            "R 2.3.4",
            "may include a Special Activity",
        ),
    ] {
        app.activate(&format!("option:{action}"), at);
        let inspected = app.table();
        let offered = inspected["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == format!("{at}:{action}"))
            .unwrap();
        assert_eq!(offered["supported"], false);
        assert_eq!(choice_part(&inspected, "briefing-title")["text"], title);
        assert_eq!(choice_part(&inspected, "briefing-rule-ref")["text"], rule);
        let body = choice_part(&inspected, "briefing-value:OPTION")["text"]
            .as_str()
            .unwrap();
        assert!(!body.contains(rule));
        assert_eq!(body.lines().count(), 2, "{body}");
        let briefing = tag_text(&inspected["table"]["briefing"]);
        assert!(briefing.contains(effect), "{briefing}");
        assert!(briefing.contains("outside this continuation"), "{briefing}");
        assert_briefing_lines_fit(&inspected);
        app.capture(&format!("manifesto-next-{}", action.replace(':', "-")));
        assert_eq!(app.save_bytes(), saved);
    }
    let (_, final_client) = app.ask(&["observe", &syndicate]);
    let report = final_client["view"]["results"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    assert_eq!(
        manifesto_articles(report),
        [
            "26July declined placement.",
            "Directorio declined placement.",
            "Syndicate declined placement.",
            "Government declined placement.",
        ]
    );
    assert_eq!(final_client["view"]["proclamations"]["published"], words);
    fs::write(app.root.join("manifesto-faction-client-evidence.json"), serde_json::to_vec_pretty(&json!({
        "awake": awake, "wrong_seat": wrong_seat, "stale": stale, "spent": spent, "complete": final_client,
    })).unwrap()).unwrap();
    app.quit();
}

fn manifesto_articles(report: &Value) -> Vec<&str> {
    report["articles"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|article| {
            article["lines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|line| line.as_str().unwrap())
        })
        .collect()
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the Manifesto placement and largest legal menu at 4K"]
fn native_manifesto_placements_use_the_map_and_held_faction() {
    use super::faction_seats::SYNDICATE;

    let mut app = super::available_forces::unlaunched("manifesto-placement-", "issue-241");
    finish_event(&app.save, "shaded");
    let mut session = Session::open(&app.save, None).unwrap();
    for action in [
        "advance-card",
        "government:pass",
        "syndicate:construct",
        "construct:camaguey-city:place",
        "end-construct",
        "advance-card",
    ] {
        let seen = session.observe();
        session
            .submit(
                seen.owner,
                seen.revision,
                &format!("{}:{action}", seen.revision),
            )
            .unwrap();
    }
    drop(session);
    app.launch_size("3840x2160");
    let revision = app.revision();
    app.activate("option:m26:event", revision);
    app.choose("m26:event");
    let owner = app.table();
    let revision = owner["observation"]["revision"].as_u64().unwrap();
    let before = app.save_bytes();
    let mixed = "manifesto:place:santiago:guerrilla-base";
    app.activate("space:santiago", revision);
    app.activate(&format!("popover:row:{mixed}"), revision);
    let inspection = app.table();
    let popover = &inspection["table"]["popover"];
    assert!(
        popover["card"]["subtitle"]
            .as_str()
            .unwrap()
            .contains("26July has 2 Active Guerrillas")
    );
    let row = popover_row(&inspection, "1 Guerrilla + 1 Base");
    let text = row["lines"].to_string();
    for fact in [
        "Santiago de Cuba: 1 Underground 26July Guerrilla placed",
        "Santiago de Cuba: 1 26July Base placed",
        "26July Guerrillas Available 12 → 11",
        "26July Bases Available 3 → 2",
        "Santiago de Cuba: Government Control → 26July Control",
        "26July 8 → 9",
    ] {
        assert!(text.contains(fact), "{fact}: {text}");
    }
    assert_eq!(row["button"], "Place these pieces");
    assert!(text.contains("0 Resources · Card 19, R 1.4, 5.1"), "{text}");
    assert!(!text.contains("return to Available"), "{text}");
    assert_eq!(
        choice_part(&inspection, "manifesto-map-line")["text"],
        "Choose a highlighted space to inspect its legal mixes."
    );
    assert_eq!(app.save_bytes(), before);
    assert_eq!(inspection["observation"], owner["observation"]);
    app.capture("manifesto-mixed-preview");
    app.activate("popover:commit", revision);
    let placed = app.table();
    assert_eq!(placed["observation"]["owner"], "Directorio");
    assert_eq!(placed["observation"]["standings"][1]["score"], 9);
    assert_eq!(
        placed["observation"]["manifesto"]["placements"][0],
        json!({
            "space":"santiago", "faction":"M26",
            "pieces":[
                {"faction":"M26","kind":"Guerrilla","state":"Underground","count":1},
                {"faction":"M26","kind":"Base","state":"Ordinary","count":1}
            ]
        })
    );
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), before);
    // The Event is the human's, so the factual report is available without an edition.
    assert!(placed["table"]["newspaper"]["open"].is_null());
    let session = Session::open(&app.save, None).unwrap();
    let reports = session.reports();
    let report = reports.last().unwrap();
    assert_eq!(report.faction, cuba_libre_unfolded::Faction::M26);
    assert_eq!(
        report.articles[0].lines,
        ["26July placed 1 Underground Guerrilla + 1 Base in Santiago de Cuba."]
    );
    drop(session);
    app.capture("manifesto-mixed-committed");
    app.key("Escape");
    let after_mixed = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.save_bytes(), after_mixed);
    assert_eq!(app.observe()["observation"], placed["observation"]);
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let mut waiting = app.player("syndicate-placement", &["wait", &syndicate]);
    app.until_waiting("Syndicate");
    let revision = app.revision();
    app.activate("option:manifesto:decline", revision);
    app.choose("manifesto:decline");

    let (code, awake) = app.answered(&mut waiting);
    assert_eq!((code, &awake["status"]), (0, &json!("decision")));
    let seen = &awake["view"];
    assert_eq!(seen["decision"]["faction"], "Syndicate");
    assert_eq!(seen["state"]["eligibility"]["eligible"][3], false);
    let at = seen["revision"].as_u64().unwrap();
    let casino_placement = "manifesto:place:camaguey-city:guerrilla-guerrilla";
    let choices = seen["choices"].as_array().unwrap();
    let offered = choices
        .iter()
        .find(|choice| choice["id"] == format!("{at}:{casino_placement}"))
        .unwrap();
    assert!(
        offered["explanation"]
            .as_str()
            .unwrap()
            .contains("Syndicate has 1 closed Casino.")
    );
    assert_eq!(
        offered["preview"]["placement_available_forces"][0]["from"],
        6
    );
    assert_eq!(offered["preview"]["placement_available_forces"][0]["to"], 4);
    assert_eq!(offered["preview"]["control"], json!([]));
    assert_eq!(offered["preview"]["standings"], json!([]));
    let human = app.table();
    assert!(
        human["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| { c["id"] == offered["id"] && c["preview"] == offered["preview"] })
    );
    app.activate("space:camaguey-city", at);
    let inspection = app.table();
    assert!(
        inspection["table"]["popover"]["card"]["subtitle"]
            .as_str()
            .unwrap()
            .contains("Syndicate has 1 closed Casino")
    );
    assert!(popover_row(&inspection, "2 Guerrillas")["button"].is_null());
    app.offers_nothing();
    app.capture("manifesto-casino-only-preview-held-seat");
    app.key("Escape");
    let before = app.save_bytes();
    let old = (at - 1).to_string();
    let (code, stale) = app.ask(&[
        "choose",
        &syndicate,
        &old,
        &format!("{old}:{casino_placement}"),
    ]);
    assert_eq!((code, &stale["status"]), (1, &json!("refused")));
    assert_eq!(app.save_bytes(), before);
    app.decide(&syndicate, casino_placement, "applied");
    let government = app.table();
    assert_eq!(government["observation"]["owner"], "Government");
    assert_eq!(government["observation"]["standings"][3]["score"], 3);
    assert_eq!(
        government["observation"]["manifesto"]["declines"],
        json!(["Directorio"])
    );
    let city = government["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "camaguey-city")
        .unwrap();
    assert!(city["pieces"].as_array().unwrap().contains(&json!({
        "faction":"Syndicate","kind":"Casino","state":"Closed","count":1
    })));
    assert!(city["pieces"].as_array().unwrap().contains(&json!({
        "faction":"Syndicate","kind":"Guerrilla","state":"Underground","count":2
    })));
    let saved = Session::open(&app.save, None).unwrap();
    assert_eq!(
        saved
            .observe()
            .spaces
            .iter()
            .find(|s| s.id == "camaguey-city")
            .unwrap()
            .control(),
        Some(cuba_libre_unfolded::Faction::Government)
    );
    app.capture("manifesto-casino-only-committed");
    app.key("Escape");
    let before = app.save_bytes();

    let key = |app: &mut Native, key: &str, focused: Option<&str>| {
        let revision = app.table()["observation"]["revision"].as_u64().unwrap();
        let mut request = json!({"op":"key","revision":revision,"key":key});
        if let Some(focused) = focused {
            request["focused"] = json!(focused);
        }
        app.request(request, true);
        app.request(json!({"op":"settle"}), true);
        app.table()
    };
    let tab_to = |app: &mut Native, wanted: &str| {
        for _ in 0..20 {
            let seen = key(app, "Tab", None);
            if seen["table"]["choice"]["focus"] == wanted {
                return;
            }
        }
        panic!("Tab did not reach {wanted}");
    };
    tab_to(&mut app, "space:camaguey-city");
    key(&mut app, "Enter", Some("space:camaguey-city"));
    let row = "popover:row:manifesto:place:camaguey-city:troops-base";
    tab_to(&mut app, row);
    let full = key(&mut app, "Enter", Some(row));
    let popover = &full["table"]["popover"];
    assert_eq!(popover["space"], "camaguey-city");
    let status = &full["table"]["status"];
    assert_eq!(status["reason"], "Placement available here.");
    let reason = full["table"]["status_text"]
        .as_array()
        .unwrap()
        .iter()
        .find(|line| line["reason"] == true)
        .unwrap();
    let [_, row_top, _, row_bottom] = rect_of(&status["reason_bounds"]);
    let [_, reason_top, _, reason_bottom] = rect_of(&reason["bounds"]);
    assert!(
        reason_top >= row_top && reason_bottom <= row_bottom,
        "{reason}"
    );
    assert_eq!(
        popover["card"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["head"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "2 Troops",
            "1 Troop + 1 Police cube",
            "1 Troop + 1 Base",
            "2 Police cubes",
            "1 Police cube + 1 Base",
            "2 Bases",
        ]
    );
    let row = popover_row(&full, "1 Troop + 1 Base");
    assert_eq!(row["chosen"], true);
    let text = row["lines"].to_string();
    for fact in [
        "1 Government Troop placed",
        "1 Government Base placed",
        "Government Troops Available 3 → 2",
        "Government Bases Available 2 → 1",
        "Control and standings stay as shown.",
    ] {
        assert!(text.contains(fact), "{fact}: {text}");
    }
    let [left, top, right, bottom] = rect_of(&popover["bounds"]);
    let [map_left, map_top, map_right, map_bottom] = rect_of(&full["table"]["map_viewport"]);
    assert!(
        left >= map_left && top >= map_top && right <= map_right && bottom <= map_bottom,
        "{popover}"
    );
    assert_eq!(app.save_bytes(), before);
    app.capture("manifesto-largest-menu");
    tab_to(&mut app, "popover:commit");
    let done = key(&mut app, "Enter", Some("popover:commit"));
    assert_eq!(done["observation"]["owner"], "Directorio");
    assert_eq!(done["observation"]["next"]["role"], "2nd Eligible");
    assert_eq!(
        done["observation"]["manifesto"]["placements"][2]["space"],
        "camaguey-city"
    );
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), before);
    let saved = Session::open(&app.save, None).unwrap();
    let government = cuba_libre_unfolded::Faction::Government;
    let city = saved
        .observe()
        .spaces
        .into_iter()
        .find(|s| s.id == "camaguey-city")
        .unwrap();
    assert_eq!(city.control(), Some(government));
    assert!(city.pieces.iter().any(|p| p.faction == government
        && p.kind == cuba_libre_unfolded::Kind::Troops
        && p.count == 2));
    assert!(city.pieces.iter().any(|p| p.faction == government
        && p.kind == cuba_libre_unfolded::Kind::Base
        && p.count == 1));
    app.capture("manifesto-keyboard-committed");
    app.quit();
}

/// The committed outcomes are above Directorio's options, in printed order, and
/// each of the exercised outcomes fits on one line at 4K. They record 26July's ended
/// Event, not Directorio's action, so they are rule notes (#360, #359's Exception 1),
/// at the layout record's places within 2 px.
pub(super) fn assert_manifesto_result(view: &Value, expected: [&str; 4]) {
    assert_eq!(view["table"]["viewport"], json!([3840.0, 2160.0]));
    assert!(view["table"]["newspaper"]["open"].is_null());
    assert_eq!(
        choice_part(view, "choice-heading")["text"],
        "Directorio · 2nd Eligible"
    );
    let subtitle = choice_part(view, "choice-subtitle");
    assert_eq!(
        subtitle["text"],
        "26July stays Eligible after executing the Event."
    );
    let pass = rect_of(&choice_part(view, "option:directorio:pass")["bounds"]);
    let operation = rect_of(&choice_part(view, "option:directorio:operation")["bounds"]);
    let commit = rect_of(&choice_part(view, "choice-commit")["bounds"]);
    let mut previous_bottom = rect_of(&subtitle["bounds"])[3];
    for (faction, words) in ["26july", "directorio", "syndicate", "government"]
        .into_iter()
        .zip(expected)
    {
        let line = choice_part(view, &format!("manifesto-record:{faction}"));
        assert_eq!(line["text"], words);
        assert_eq!(line["line_kind"], "rule-note");
        let [left, top, right, bottom] = rect_of(&line["bounds"]);
        assert!(left >= pass[0] && right <= pass[2], "{line}");
        // The seat rounds the two bounds independently.
        assert!(top + 1. >= previous_bottom && bottom > top, "{line}");
        assert!(bottom - top <= 33., "unexpected wrap: {line}");
        previous_bottom = bottom;
    }
    assert!(pass[1] >= previous_bottom && operation[1] >= pass[3]);
    assert!(commit[1] >= operation[3]);
    assert_eq!(view["table"]["result_lists"], json!([]));
    super::syndicate_card_20::matches_layout(view, "manifesto");
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan for a 4K capture of four detailed Manifesto outcomes"]
fn native_manifesto_records_four_placements_and_restores_the_result() {
    let mut app = available_forces::unlaunched("manifesto-four-placements-", "issue-238");
    finish_event(&app.save, "shaded");
    let mut session = Session::open(&app.save, None).unwrap();
    // Government's three cubes still control Santiago de Cuba. Construct leaves
    // a closed Casino there, making Santiago a legal choice for Syndicate.
    for action in [
        "advance-card",
        "government:pass",
        "syndicate:construct",
        "construct:santiago:place",
        "end-construct",
        "advance-card",
    ] {
        let seen = session.observe();
        session
            .submit(
                seen.owner,
                seen.revision,
                &format!("{}:{action}", seen.revision),
            )
            .unwrap();
    }
    drop(session);
    app.launch_size("3840x2160");
    let revision = app.revision();
    app.activate("option:m26:event", revision);
    app.choose("m26:event");
    for (space, mix) in [
        ("santiago", "guerrilla-base"),
        ("camaguey-province", "guerrilla-base"),
        ("santiago", "guerrilla-guerrilla"),
        ("santiago", "troops-police"),
    ] {
        app.pick(space, &format!("manifesto:place:{space}:{mix}"));
    }
    let expected = [
        "26July · 1 Underground Guerrilla + 1 Base · Santiago de Cuba",
        "Directorio · 1 Underground Guerrilla + 1 Base · Camagüey Province",
        "Syndicate · 2 Underground Guerrillas · Santiago de Cuba",
        "Government · 1 Troop + 1 Police cube · Santiago de Cuba",
    ];
    let finished = app.table();
    app.capture("manifesto-four-placements");
    assert_manifesto_result(&finished, expected);
    let saved = app.save_bytes();
    app.quit();

    app.launch_size("3840x2160");
    let returned = app.observe();
    assert_eq!(returned["observation"], finished["observation"]);
    assert_eq!(app.save_bytes(), saved);
    app.capture("manifesto-four-placements-restarted");
    assert_manifesto_result(&returned, expected);
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; play the Havana tie and advance to The Twelve"]
fn native_the_twelve_opens_on_the_played_havana_board_for_a_held_seat() {
    use super::construct::choose_row;
    use super::construct_transfers::published;

    let mut app = available_forces::unlaunched("the-twelve-", "issue-299");
    reach_manifesto_after_two_passes(&app.save);
    app.launch_size("3840x2160");
    choose_row(&mut app, "m26:event");
    choose_row(&mut app, "manifesto:decline");
    let progress = app.pick(
        "camaguey-province",
        "manifesto:place:camaguey-province:guerrilla-base",
    );
    // Corrections item 13 and the final review's G1 and W3: while the Manifesto is in
    // progress, Directorio's placement is DONE and 26July's decline, which changes
    // nothing, a rule note, at the frame "AC-B panel · Manifesto in progress, DONE
    // (final review)" within 2 px.
    assert_eq!(
        progress["table"]["result_lists"],
        json!([{
            "part": "results-label:done",
            "kind": "done-result",
            "heading": "DONE",
            "items": ["Camagüey Province · Directorio placed 1 Underground Guerrilla + 1 Base"],
        }])
    );
    assert_eq!(
        choice_part(&progress, "manifesto-declined:26july")["line_kind"],
        "rule-note"
    );
    assert_eq!(
        choice_part(&progress, "manifesto-declined:26july")["text"],
        "26July declined its placement."
    );
    super::syndicate_card_20::matches_layout(&progress, "manifesto_progress");
    app.capture("manifesto-in-progress");
    app.pick("havana", "manifesto:place:havana:guerrilla-guerrilla");
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "directorio:rally");
    let revision = app.revision();
    app.activate("space:camaguey-province", revision);
    app.activate("popover:quantity:2", revision);
    app.activate("popover:commit", revision);
    let player = app.seat_agent("F2", "26july");
    let syndicate = app.seat_agent("F4", "syndicate");
    let directorio = app.seat_agent("F3", "directorio");
    let paid = app.revision();
    published(&mut app, &player, paid, 19, "We await the next card.");
    app.activate("proclamation:return", paid);
    app.decide(&directorio, "paid-rally:finish", "applied");
    assert_eq!(
        app.table()["table"]["newspaper"]["open"]["report"]["faction"],
        "Directorio"
    );
    app.key("Escape");
    let (_, waiting) = app.ask(&["observe", &player]);
    let waiting = &waiting["view"];
    assert_eq!(waiting["decision"]["stands"], "card");
    assert_eq!(waiting["choices"], json!([]));
    assert_eq!(waiting["proclamations"]["can_publish"], false);

    let finished = app.table();
    card_piles::assert_piles(&finished, 20, 32, 19, 20);
    let before = &finished["observation"];
    assert_card_advance_is_the_only_choice(before);
    let saved = app.save_bytes();
    let prior = fs::read(previous_path(&app.save)).unwrap();
    assert_missing_or_changed_face_is_recoverable(&app, &saved, &prior, "card-21.png");
    let revision = before["revision"].as_u64().unwrap();
    commit_advance(&mut app, revision);
    let landed = app.settle();
    card_piles::assert_piles(&landed, 21, 31, 20, 21);
    assert!(landed["table"]["newspaper"]["open"].is_null());
    let hint = landed["table"]["seat_cards"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == "seat-strip-hint")
        .unwrap();
    // 26July's agent now has the shaded Event to choose (#300).
    assert_eq!(
        hint["text"],
        "Hover an option for its briefing. Only 26July's seat can choose."
    );
    let after = &landed["observation"];
    assert_eq!(after["revision"], revision + 1);
    for field in ["spaces", "available", "resources", "standings"] {
        assert_eq!(after[field], before[field], "{field}");
    }
    assert_eq!(after["eligible"], json!([true, true, false, true]));
    assert_eq!(after["owner"], "M26");
    assert_eq!(after["action"], "Open");
    assert!(after.get("draw_deck").is_none());
    for space in ["havana", "camaguey-province"] {
        let pieces = after["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == space)
            .unwrap()["pieces"]
            .as_array()
            .unwrap();
        let guerrillas = pieces
            .iter()
            .filter(|piece| piece["kind"] == "Guerrilla")
            .map(|piece| piece["count"].as_u64().unwrap())
            .sum::<u64>();
        assert_eq!(guerrillas, 4, "{space}");
    }
    app.capture("the-twelve-landed");
    card_piles::assert_piles_drawn(&app, "the-twelve-landed", &landed);
    for (action, words) in [
        ("event:unshaded", "Marches for free"),
        ("event:shaded", "rounded up"),
    ] {
        app.activate(&format!("option:{action}"), revision + 1);
        let inspected = app.table();
        assert!(tag_text(&inspected["table"]["briefing"]).contains(words));
        app.capture(action.replace(':', "-").as_str());
    }

    let (_, seen) = app.ask(&["observe", &player]);
    let held = &seen["view"];
    assert_eq!(held["decision"]["faction"], "M26");
    assert_eq!(held["decision"]["stands"], "open");
    assert_eq!(held["results"], waiting["results"]);
    assert_eq!(held["factions"], waiting["factions"]);
    assert_eq!(held["proclamations"]["can_publish"], true);
    assert_eq!(held["state"]["current_card"]["title"], "The Twelve");
    assert_eq!(held["state"]["preview_card"]["title"], "Fangio");
    assert!(held["state"].get("draw_deck").is_none());
    let offers = held["choices"].as_array().unwrap();
    // Only the shaded Event is played on card 20 (#300); the rest stay inspection only.
    for offer in offers {
        let shaded = offer["id"] == format!("{}:event:shaded", revision + 1);
        assert_eq!(offer["supported"], shaded, "{offer}");
    }
    let reason = |action: &str| {
        offers
            .iter()
            .find(|choice| choice["id"] == format!("{}:{action}", revision + 1))
            .unwrap()["explanation"]
            .as_str()
            .unwrap()
    };
    for action in ["terror:kidnap", "attack:ambush", "march:infiltrate"] {
        assert!(reason(action).contains("Unavailable here."));
    }
    assert!(reason("terror").contains("No Terror space has an Underground 26July Guerrilla."));
    assert!(reason("rally:infiltrate").contains("Rally can place or turn a Guerrilla Underground"));
    let (_, witness) = app.ask(&["observe", &syndicate]);
    assert_eq!(witness["view"]["choices"], json!([]));
    assert_eq!(witness["view"]["decision"]["note"], "26July decides.");
    let advanced = app.save_bytes();
    // A held seat cannot submit for another faction.
    app.decide(&syndicate, "event:shaded", "refused");
    for at in [revision, revision + 1] {
        app.request(
            json!({"op":"activate","revision":at,"choice":format!("{at}:advance-card")}),
            false,
        );
    }
    assert_eq!(app.save_bytes(), advanced);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    let after_speech = published(&mut app, &player, revision + 1, 20, "We see The Twelve.");
    let documents = &after_speech["view"]["proclamations"];
    assert_eq!(documents["can_publish"], false);
    assert_eq!(
        documents["published"],
        json!([
            {"card":19,"author":"M26","text":"We await the next card."},
            {"card":20,"author":"M26","text":"We see The Twelve."},
        ])
    );
    app.activate("proclamation:return", revision + 1);
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], *after);
    app.quit();
}

fn reach_manifesto_after_two_passes(path: &Path) {
    finish_event(path, "shaded");
    let mut session = Session::open(path, None).unwrap();
    for action in [
        "advance-card",
        "government:pass",
        "syndicate:pass",
        "advance-card",
    ] {
        let seen = session.observe();
        session
            .submit(
                seen.owner,
                seen.revision,
                &format!("{}:{action}", seen.revision),
            )
            .unwrap();
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan for a 4K capture of alternating Manifesto outcomes"]
fn native_manifesto_records_alternating_outcomes_in_printed_order() {
    let mut app = available_forces::unlaunched("manifesto-mixed-", "issue-252");
    reach_manifesto_after_two_passes(&app.save);
    app.launch_size("3840x2160");
    super::construct::choose_row(&mut app, "m26:event");
    super::construct::choose_row(&mut app, "manifesto:decline");
    app.pick("havana", "manifesto:place:havana:base-base");
    super::construct::choose_row(&mut app, "manifesto:decline");
    app.pick("havana", "manifesto:place:havana:troops-police");

    let finished = app.table();
    assert_manifesto_result(
        &finished,
        [
            "26July · declined placement",
            "Directorio · 2 Bases · Havana",
            "Syndicate · declined placement",
            "Government · 1 Troop + 1 Police cube · Havana",
        ],
    );
    assert_eq!(finished["observation"]["event_executor"], "M26");
    assert_eq!(
        finished["observation"]["manifesto"]["declines"],
        json!(["M26", "Syndicate"])
    );
    assert_eq!(
        finished["observation"]["manifesto"]["placements"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    app.capture("manifesto-mixed-outcomes");
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the Manifesto removal, pending giver and returned placement at 4K"]
fn native_manifesto_side_decisions_refresh_the_map_and_resume_the_placement() {
    use super::construct::choose_row;
    use super::faction_seats::{DIRECTORIO, M26};

    let mut app = super::available_forces::unlaunched("manifesto-side-decisions-", "issue-243");
    drop(Session::create_seeded(&app.save, Session::KIDNAP_ROLLS_1).unwrap());
    reach_manifesto_after_two_passes(&app.save);
    app.launch_size("3840x2160");
    choose_row(&mut app, "m26:event");
    let oriente_placement = "manifesto:place:oriente:guerrilla-guerrilla";
    let at = app.revision();
    app.activate("space:oriente", at);
    assert_eq!(
        popover_row(&app.table(), "2 Guerrillas")["choice"],
        format!("{at}:{oriente_placement}")
    );
    app.key("Escape");

    choose_row(&mut app, "remove");
    let mode = app.table();
    assert_removal_map_agrees(&mode);
    let revision = app.revision();
    app.activate(&format!("piece:{}", piece("oriente:active")), revision);
    let preview = app.table();
    let text = popover_text(&preview);
    for fact in [
        "Oriente: 1 Active 26July Guerrilla returns to Available",
        "Oriente: 26July Control → none",
        "Oriente no longer qualifies for 26July's placement.",
    ] {
        assert!(text.contains(fact), "{fact}: {text}");
    }
    assert!(
        !text.contains("Terror") && !text.contains("Kidnap"),
        "{text}"
    );
    let [left, top, right, bottom] = rect_of(&preview["table"]["popover"]["bounds"]);
    let [map_left, map_top, map_right, map_bottom] = rect_of(&preview["table"]["map_viewport"]);
    assert!(left >= map_left && top >= map_top && right <= map_right && bottom <= map_bottom);
    app.capture("manifesto-oriente-removal-preview");
    app.activate("popover:commit", revision);
    choose_row(&mut app, "done-removal");

    let returned = app.table();
    let target = returned["table"]["map_targets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|target| target["space"] == "oriente")
        .unwrap();
    assert_eq!(target["state"], "not-involved");
    assert_eq!(target["choices"], json!([]));
    assert!(
        returned["table"]["highlights"]
            .as_array()
            .unwrap()
            .contains(&json!("atlas-highlight-veil-oriente.png"))
    );
    assert_eq!(
        super::available_forces::drawn_count(&returned, "26july-guerrilla"),
        "13"
    );
    app.capture("manifesto-oriente-placement-closed");

    let m26 = app.seat_agent(M26, "26july");
    let (code, reply) = app.ask(&["observe", &m26]);
    assert_eq!(code, 0, "{reply}");
    let client = &reply["view"];
    assert_eq!(client["decision"]["yours"], true);
    let oriente = client["state"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == "oriente")
        .unwrap();
    assert!(oriente["control"].is_null());
    assert_eq!(oriente["pieces"], json!([]));
    let available_group = client["state"]["available"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["faction"] == "M26" && group["kind"] == "Guerrilla")
        .unwrap();
    assert_eq!(available_group["count"], 13);
    let choices = client["choices"].as_array().unwrap();
    assert!(
        choices
            .iter()
            .any(|choice| choice["site"]["space"] == "santiago")
    );
    assert!(
        !choices
            .iter()
            .any(|choice| choice["site"]["space"] == "oriente")
    );
    let closed = app.save_bytes();
    let (code, stale) = app.ask(&[
        "choose",
        &m26,
        &at.to_string(),
        &format!("{at}:{oriente_placement}"),
    ]);
    assert_eq!((code, &stale["status"]), (1, &json!("refused")), "{stale}");
    assert_eq!(app.save_bytes(), closed);

    app.key("F2");
    app.pick("santiago", "manifesto:place:santiago:guerrilla-base");
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let at = app.revision();
    let (code, wrong) = app.ask(&[
        "choose",
        &directorio,
        &at.to_string(),
        &format!("{at}:transfer"),
    ]);
    assert_eq!((code, &wrong["status"]), (1, &json!("refused")), "{wrong}");
    assert_eq!(app.revision(), at);

    // The existing native panel still lets the human play the side choice
    // owned by 26July while Directorio's placement is the agent's.
    let waiting = app.table();
    let parts = waiting["table"]["seat_cards"]["parts"].as_array().unwrap();
    let hint = parts
        .iter()
        .find(|p| p["part"] == "seat-strip-hint")
        .unwrap();
    assert_eq!(
        hint["text"],
        "Hover an option for its briefing. Directorio decides placement."
    );
    app.capture("manifesto-held-placement-with-human-side-choices");
    choose_row(&mut app, "transfer");
    let selecting = app.table();
    let note = transfer_part(&selecting, "header-note");
    assert!(note.contains("26July executes the Manifesto"), "{note}");
    let limits = transfer_part(&selecting, "limit:balance");
    assert_eq!(
        limits,
        "Limited by the giver’s balance and the recipient’s 49-Resource cap"
    );
    app.capture("manifesto-resource-transfer");
    app.choose("ask:0:2");
    let pending = app.table();
    assert_eq!(pending["observation"]["owner"], "Government");
    assert_eq!(pending["observation"]["resources"], json!([8, 0, 5, 16]));
    assert_eq!(pending["table"]["transfer"]["state"]["limit"], 8);
    assert!(
        transfer_parts(&pending)
            .iter()
            .all(|part| part["part"] != "limit:reserve")
    );
    let (code, returned_after_giver) = app.ask(&["observe", &directorio]);
    assert_eq!(code, 0, "{returned_after_giver}");
    let decision = &returned_after_giver["view"]["decision"];
    assert_eq!(decision["faction"], "Government");
    assert!(
        decision["note"]
            .as_str()
            .unwrap()
            .contains("returns to Directorio's placement decision")
    );
    app.capture("manifesto-government-giver");
    app.choose("wait");
    let aside = app.table();
    let saved = app.save_bytes();
    app.capture("manifesto-government-giver-set-aside");
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], aside["observation"]);
    assert_eq!(app.save_bytes(), saved);
    app.choose("reopen");
    app.choose("authorize:3");
    let placed = app.table();
    assert_eq!(placed["observation"]["owner"], "Directorio");
    assert_eq!(placed["observation"]["resources"], json!([5, 3, 5, 16]));
    assert_eq!(
        placed["observation"]["manifesto"],
        pending["observation"]["manifesto"]
    );
    app.capture("manifesto-transfer-returned-to-directorio");

    let m26 = app.seat_agent(M26, "26july");
    let (code, reply) = app.ask(&["observe", &m26]);
    assert_eq!(code, 0, "{reply}");
    assert_eq!(reply["view"]["decision"]["faction"], "Directorio");
    assert_eq!(reply["view"]["decision"]["yours"], false);
    let side_choices = reply["view"]["choices"].as_array().unwrap();
    assert_eq!(side_choices.len(), 2);
    for action in ["transfer", "remove"] {
        assert!(side_choices.iter().any(|choice| {
            choice["id"]
                .as_str()
                .is_some_and(|id| id.ends_with(&format!(":{action}")))
        }));
    }
    app.decide(&m26, "transfer", "applied");
    app.decide(&m26, "ask:3:1", "applied");
    let requested = app.table();
    assert_eq!(requested["observation"]["owner"], "Syndicate");
    let edition = &requested["table"]["newspaper"]["open"]["report"];
    assert_eq!(edition["faction"], "M26");
    assert_eq!(edition["complete"], false);
    app.capture("manifesto-side-request-edition");
    app.key("Escape");
    app.capture("manifesto-syndicate-giver");
    app.choose("decline");
    let refused = app.table();
    assert_eq!(refused["observation"]["owner"], "Directorio");
    assert_eq!(
        refused["observation"]["resources"],
        placed["observation"]["resources"]
    );
    assert_eq!(
        refused["observation"]["manifesto"],
        placed["observation"]["manifesto"]
    );
    app.capture("manifesto-refusal-returned-to-directorio");
    for _ in 0..3 {
        choose_row(&mut app, "manifesto:decline");
    }
    let final_table = app.table();
    let finished = &final_table["observation"];
    assert_eq!(
        finished["manifesto"]["placements"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        finished["manifesto"]["declines"],
        json!(["Directorio", "Syndicate", "Government"])
    );
    assert_eq!(finished["owner"], "Directorio");
    assert_eq!(finished["resources"], json!([5, 3, 5, 16]));
    let edition = &final_table["table"]["newspaper"]["open"]["report"];
    assert_eq!(edition["faction"], "M26");
    assert_eq!(edition["complete"], true);
    let parts = final_table["table"]["newspaper"]["parts"]
        .as_array()
        .unwrap();
    for (name, text) in [
        ("edition-block-0-title", "No Resources moved"),
        ("edition-block-0-text-0", "Syndicate answered 1 request."),
    ] {
        let part = parts.iter().find(|part| part["part"] == name).unwrap();
        assert_eq!(part["lines"], 1, "{part}");
        assert_eq!(part["text"], text, "{part}");
    }
    app.capture("manifesto-side-completion-edition");
    app.key("Escape");
    let reports = Session::open(&app.save, None).unwrap().reports();
    let report = reports.last().unwrap();
    assert_eq!(report.faction, Faction::M26);
    assert!(report.complete);
    let articles = serde_json::to_value(&report.articles).unwrap().to_string();
    for fact in [
        "Oriente",
        "Government gives 26July 3 Resources",
        "Syndicate answered 1 request.",
    ] {
        assert_eq!(articles.matches(fact).count(), 1, "{fact}: {articles}");
    }
    app.capture("manifesto-side-decisions-finished");
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan for the 4K Rally popover and held seat"]
fn native_paid_rally_previews_and_pays_for_camaguey_on_both_routes() {
    use super::construct::choose_row;
    use super::map_keys::{press, tab_to};
    use super::space_reason::hover;

    const SPACE: &str = "space:camaguey-province";
    const TWO: &str = "paid-rally:camaguey-province:place:2";
    const ZERO: &str = "paid-rally:camaguey-province:place:0";
    let mut app = available_forces::unlaunched("camaguey-rally-", "issue-282");
    reach_manifesto_after_two_passes(&app.save);
    app.launch_size("3840x2160");
    choose_row(&mut app, "m26:event");
    choose_row(&mut app, "manifesto:decline");
    app.pick(
        "camaguey-province",
        "manifesto:place:camaguey-province:guerrilla-base",
    );
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "directorio:rally");
    let before = app.table()["observation"].clone();
    let at = app.revision();
    let checkpoint = app.save_bytes();
    hover(
        &mut app,
        "ec-las-villas-camaguey",
        "not-involved",
        Some("No Rally in economic centers."),
        "rally-economic-center-hover",
    );
    hover(
        &mut app,
        "sierra-maestra",
        "not-involved",
        Some("Active Opposition blocks Rally."),
        "rally-active-opposition-hover",
    );
    hover(
        &mut app,
        "havana",
        "not-involved",
        Some("Active Support blocks Rally."),
        "rally-active-support-hover",
    );
    app.point(SPACE);
    assert!(app.table()["table"]["popover"].is_null());
    app.activate(SPACE, at);
    app.activate("popover:quantity:2", at);
    let two = app.table();
    let two_pay = rally_popover_part(&two, "popover-commit");
    assert_eq!(
        two["table"]["popover"]["card"]["rally"]["preview"]["here"],
        json!([2, 4])
    );
    assert_eq!(
        two["table"]["popover"]["card"]["rally"]["preview"]["available"],
        json!([11, 9])
    );
    assert_eq!(
        two["table"]["popover"]["card"]["rally"]["preview"]["resources"],
        json!([5, 4])
    );
    assert_eq!(
        two["table"]["popover"]["card"]["rows"][0]["choice"],
        format!("{at}:{TWO}")
    );
    assert_rally_popover_geometry(&two);
    app.capture("rally-recruit-two-preview");

    app.activate("popover:quantity:0", at);
    let zero = app.table();
    assert_eq!(
        zero["table"]["popover"]["card"]["rows"][0]["choice"],
        format!("{at}:{ZERO}")
    );
    assert_eq!(rally_popover_part(&zero, "popover-commit"), two_pay);
    app.capture("rally-recruit-zero-preview");
    assert_eq!(app.save_bytes(), checkpoint);
    assert_eq!(zero["observation"], before);
    app.activate("popover:quantity:2", at);
    app.activate("popover:commit", at);
    let two_paid = app.table();
    assert_rally_payment(&two_paid["observation"], 4, 9, 2);
    assert_eq!(two_paid["observation"]["standings"], before["standings"]);
    assert!(two_paid["table"]["popover"].is_null());
    app.capture("rally-recruit-two-committed");
    hover(
        &mut app,
        "camaguey-province",
        "not-involved",
        Some("Rally paid here (R 3.1)."),
        "rally-paid-space-hover",
    );
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], two_paid["observation"]);
    app.quit();

    // A fresh copy reproduces the exact pre-payment state for the independent outcome.
    app.save = app.root.join("zero.json");
    fs::write(&app.save, &checkpoint).unwrap();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], before);
    tab_to(&mut app, SPACE);
    press(&mut app, "Enter", SPACE);
    tab_to(&mut app, "popover:quantity:0");
    press(&mut app, "Enter", "popover:quantity:0");
    let key_preview = app.table();
    assert_eq!(
        key_preview["table"]["popover"]["card"]["rows"][0]["choice"],
        format!("{at}:{ZERO}")
    );
    tab_to(&mut app, "popover:commit");
    press(&mut app, "Enter", "popover:commit");
    let zero_paid = app.table();
    assert_rally_payment(&zero_paid["observation"], 2, 11, 0);
    assert_eq!(zero_paid["observation"]["spaces"], before["spaces"]);
    assert_eq!(zero_paid["observation"]["standings"], before["standings"]);
    app.capture("rally-recruit-zero-committed");
    app.quit();

    app.save = app.root.join("held.json");
    fs::write(&app.save, &checkpoint).unwrap();
    app.launch_size("3840x2160");
    app.activate(SPACE, at);
    app.activate("popover:quantity:0", at);
    let directorio = app.seat_agent("F3", "directorio");
    let held = app.table();
    assert_eq!(
        held["table"]["popover"]["card"]["rows"][0]["choice"],
        format!("{at}:{ZERO}")
    );
    assert!(held["table"]["popover"]["card"]["rows"][0]["button"].is_null());
    let (status, seen) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    assert!(
        seen["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == format!("{at}:{ZERO}"))
    );
    app.key("Escape");
    app.decide(&directorio, ZERO, "applied");
    assert_eq!(app.table()["observation"], zero_paid["observation"]);
    let (status, told) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    assert_eq!(
        told["view"]["state"]["paid_rally"],
        zero_paid["observation"]["paid_rally"]
    );
    assert_eq!(told["view"]["state"]["resources"][2], 4);
    let (status, refused) = app.ask(&[
        "choose",
        &directorio,
        &at.to_string(),
        &format!("{at}:{ZERO}"),
    ]);
    assert_eq!((status, &refused["status"]), (1, &json!("refused")));
    assert_eq!(app.table()["observation"], zero_paid["observation"]);
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], zero_paid["observation"]);
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan for the 4K paid Rally popover"]
fn native_paid_rally_exchanges_and_recovers_in_camaguey() {
    use super::construct::choose_row;
    use super::map_keys::{press, tab_to};

    const SPACE: &str = "space:camaguey-province";
    const EXCHANGE: &str = "paid-rally:camaguey-province:base:2";
    const RECOVER: &str = "paid-rally:camaguey-province:flip:0";
    let mut app = available_forces::unlaunched("camaguey-exchange-", "issue-283");
    reach_manifesto_after_two_passes(&app.save);
    app.launch_size("3840x2160");
    choose_row(&mut app, "m26:event");
    choose_row(&mut app, "manifesto:decline");
    app.pick(
        "camaguey-province",
        "manifesto:place:camaguey-province:guerrilla-base",
    );
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "directorio:rally");
    let before = app.table()["observation"].clone();
    let revision = app.revision();
    let checkpoint = app.save_bytes();

    app.activate(SPACE, revision);
    let recruit_pay = rally_popover_part(&app.table(), "popover-commit");
    tab_to(&mut app, "popover:row:recover");
    press(&mut app, "Enter", "popover:row:recover");
    let recovery = app.table();
    assert_eq!(
        recovery["table"]["popover"]["card"]["rows"][0]["choice"],
        format!("{revision}:{RECOVER}")
    );
    assert_eq!(rally_popover_part(&recovery, "popover-commit"), recruit_pay);
    app.capture("rally-recovery-preview-no-flip");

    app.activate("popover:row:exchange", revision);
    let exchange = app.table();
    let card = &exchange["table"]["popover"]["card"];
    assert_eq!(card["rows"][0]["choice"], format!("{revision}:{EXCHANGE}"));
    let preview = &card["rally"]["preview"];
    assert_eq!(preview["here"], json!([2, 0]));
    assert_eq!(preview["available"], json!([11, 13]));
    assert_eq!(preview["bases_here"], json!([1, 2]));
    assert_eq!(preview["bases_available"], json!([3, 2]));
    assert_eq!(preview["resources"], json!([5, 4]));
    assert!(preview.get("recovery_faces").is_none());
    assert_eq!(rally_popover_part(&exchange, "popover-commit"), recruit_pay);
    assert_rally_popover_geometry(&exchange);
    let [left, top, ..] = rect_of(&exchange["table"]["popover"]["bounds"]);
    let [row_x, row_y, row_right, row_bottom] = rally_popover_part(&exchange, "rally-selected-row");
    for (actual, expected) in [
        (row_x - left, 24.),
        (row_y - top, 268.),
        (row_right - row_x, 812.),
        (row_bottom - row_y, 208.),
    ] {
        assert!(
            (actual - expected).abs() <= 2.,
            "{actual} differs from {expected}"
        );
    }
    assert_eq!(exchange["observation"], before);
    assert_eq!(app.save_bytes(), checkpoint);
    assert_eq!(exchange["table"]["force_travel"], json!([]));
    app.capture("rally-exchange-preview");
    let frame = image::open(app.root.join("rally-exchange-preview.png"))
        .unwrap()
        .to_rgb8();
    let x = left.round() as u32 + 64;
    let top = top.round() as u32;
    // The exchange study places a one-unit divider at y=133, above the shaded row.
    let divider_at = |y| {
        frame
            .get_pixel(x, top + y)
            .0
            .iter()
            .zip([211, 219, 215])
            .all(|(drawn, authored)| drawn.abs_diff(authored) <= 5)
    };
    assert!(
        (264..=268).any(|y| divider_at(y) && divider_at(y + 1)),
        "the exchange preview must draw the divider two display pixels tall near y=266"
    );

    app.request(
        json!({"op":"activate","revision":revision,"component":"popover:commit"}),
        true,
    );
    let moving = app.observe();
    let trips = moving["table"]["force_travel"].as_array().unwrap();
    assert_eq!(trips.len(), 2);
    assert!(trips.iter().any(|trip| {
        trip["from"] == "camaguey-province"
            && trip["to"] == "directorio-guerrilla-count"
            && trip["group"]
                == json!({
                    "faction":"Directorio","kind":"Guerrilla","state":"Underground","count":2
                })
    }));
    assert!(trips.iter().any(|trip| {
        trip["from"] == "directorio-base-count"
            && trip["to"] == "camaguey-province"
            && trip["group"]
                == json!({
                    "faction":"Directorio","kind":"Base","state":"Ordinary","count":1
                })
    }));
    let midflight = app.request(json!({"op":"advance","steps":15}), true);
    let in_transit = midflight["table"]["force_travel"].as_array().unwrap();
    assert_eq!(in_transit.len(), 2);
    for trip in in_transit {
        assert_ne!(trip["position"], trip["start"]);
        assert_ne!(trip["position"], trip["end"]);
    }
    app.capture("rally-exchange-in-flight");
    let settled = app.advance(60);
    assert_eq!(settled["table"]["force_travel"], json!([]));
    let after = &settled["observation"];
    assert_eq!(after["resources"][2], 4);
    assert_eq!(
        after["paid_rally"]["resolutions"],
        json!([{"space":"camaguey-province","action":{"ReplaceWithBase":{"underground":2,"active":0}},"carried_cash":0,"cash_moves":[]}])
    );
    assert_eq!(
        available_forces::drawn_count(&settled, "directorio-guerrilla"),
        "13"
    );
    assert_eq!(
        available_forces::drawn_count(&settled, "directorio-base"),
        "2"
    );
    app.capture("rally-exchange-committed");
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(&app.observe()["observation"], after);
    app.quit();

    app.save = app.root.join("held-exchange.json");
    fs::write(&app.save, &checkpoint).unwrap();
    app.launch_size("3840x2160");
    let directorio = app.seat_agent("F3", "directorio");
    let (status, seen) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    let exchange_id = format!("{revision}:{EXCHANGE}");
    let offer = |seen: &Value| {
        seen["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == exchange_id)
            .unwrap()["preview"]
            .clone()
    };
    assert_eq!(offer(&seen["view"]), offer(&before));
    app.decide(&directorio, EXCHANGE, "applied");
    assert_eq!(&app.table()["observation"], after);
    let (status, told) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    for field in ["paid_rally", "available", "resources", "standings"] {
        assert_eq!(told["view"]["state"][field], after[field], "{field}");
    }
    let camaguey = |view: &Value| {
        view["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "camaguey-province")
            .unwrap()["pieces"]
            .clone()
    };
    assert_eq!(camaguey(&told["view"]["state"]), camaguey(after));
    assert!(
        told["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["site"]["space"] != "camaguey-province")
    );
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(&app.observe()["observation"], after);
    app.quit();

    app.save = app.root.join("recover.json");
    fs::write(&app.save, &checkpoint).unwrap();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], before);
    let directorio = app.seat_agent("F3", "directorio");
    let (status, seen) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    for action in [EXCHANGE, RECOVER] {
        let offers = seen["view"]["choices"].as_array().unwrap();
        let choice = offers
            .iter()
            .find(|c| c["id"] == format!("{revision}:{action}"))
            .unwrap();
        assert_eq!(choice["supported"], true);
        assert_eq!(choice["preview"]["resources"][0]["from"], 5);
        assert_eq!(choice["preview"]["resources"][0]["to"], 4);
    }
    app.decide(&directorio, RECOVER, "applied");
    let recovered = app.table()["observation"].clone();
    assert_eq!(recovered["spaces"], before["spaces"]);
    assert_eq!(recovered["available"], before["available"]);
    assert_eq!(recovered["resources"][2], 4);
    assert_eq!(
        recovered["paid_rally"]["resolutions"],
        json!([{"space":"camaguey-province","action":{"FlipUnderground":0},"carried_cash":0,"cash_moves":[]}])
    );
    let (status, told) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    assert_eq!(told["view"]["state"]["paid_rally"], recovered["paid_rally"]);
    assert!(
        told["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|choice| { choice["site"]["space"] != "camaguey-province" })
    );
    assert!(
        told["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|choice| { choice["supported"] == true && choice["site"]["space"].is_string() })
    );
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], recovered);
    app.quit();
}

fn rally_popover_part(view: &Value, name: &str) -> [f64; 4] {
    let parts = view["table"]["popover"]["parts"].as_array().unwrap();
    let part = parts
        .iter()
        .find(|part| part["part"] == name)
        .unwrap_or_else(|| panic!("{name} missing in {parts:?}"));
    rect_of(&part["bounds"])
}

/// The lines a popover part draws.
fn popover_lines(view: &Value, name: &str) -> Vec<String> {
    let parts = view["table"]["popover"]["parts"].as_array().unwrap();
    let part = parts
        .iter()
        .find(|part| part["part"] == name)
        .unwrap_or_else(|| panic!("{name} missing in {parts:?}"));
    let text = part["text"]
        .as_str()
        .unwrap_or_else(|| panic!("{name} draws no text"));
    text.split('\n').map(str::to_owned).collect()
}

/// A Twelve result or count part draws `words` whole: on one line when `one_line`,
/// otherwise broken at spaces into several lines that read as `words` again.
fn assert_twelve_drawn(view: &Value, name: &str, words: &str, one_line: bool) {
    let lines = popover_lines(view, name);
    if one_line {
        assert_eq!(lines, [words], "{name}");
    } else {
        assert!(lines.len() > 1, "{name}: {lines:?}");
        let read: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
        assert_eq!(read, words.split_whitespace().collect::<Vec<_>>(), "{name}");
    }
}

fn assert_rally_popover_geometry(view: &Value) {
    let [left, top, right, bottom] = rect_of(&view["table"]["popover"]["bounds"]);
    let [x, y, right_pay, bottom_pay] = rally_popover_part(view, "popover-commit");
    // The 1920×1080 FigCraft map frame is shown on the 3840×2160 native viewport.
    for (actual, expected) in [
        (right - left, 860.),
        (bottom - top, 1078.),
        (x - left, 40.),
        (y - top, 958.),
        (right_pay - x, 780.),
        (bottom_pay - y, 88.),
    ] {
        assert!(
            (actual - expected).abs() <= 2.,
            "{actual} differs from {expected}"
        );
    }
}

fn assert_rally_payment(view: &Value, here: u8, available: u8, placed: u8) {
    let province = view["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "camaguey-province")
        .unwrap();
    let guerrillas = |pieces: &Value| {
        pieces
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["faction"] == "Directorio" && p["kind"] == "Guerrilla")
            .unwrap()["count"]
            .clone()
    };
    assert_eq!(guerrillas(&province["pieces"]), here);
    assert_eq!(guerrillas(&view["available"]), available);
    assert_eq!(view["resources"][2], 4);
    assert_eq!(
        view["paid_rally"]["resolutions"],
        json!([{"space":"camaguey-province","action":{"Place":placed},"carried_cash":0,"cash_moves":[]}])
    );
    let choices = view["choices"].as_array().unwrap();
    assert!(
        !choices
            .iter()
            .any(|choice| choice["site"]["space"] == "camaguey-province")
    );
    assert!(
        choices
            .iter()
            .any(|choice| choice["supported"] == true && choice["site"]["space"].is_string())
    );
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan for Rally side decisions at the native table"]
fn native_paid_rally_resumes_funding_and_refreshes_after_base_removal() {
    use super::construct::choose_row;
    use super::construct_transfers::published;
    use super::faction_seats::{DIRECTORIO, GOVERNMENT};

    const SPACE: &str = "camaguey-province";
    const TWO: &str = "paid-rally:camaguey-province:place:2";
    const ONE: &str = "paid-rally:camaguey-province:place:1";

    let mut app = available_forces::unlaunched("rally-side-decisions-", "issue-284");
    drop(Session::create_seeded(&app.save, Session::KIDNAP_ROLLS_1).unwrap());
    reach_manifesto_after_two_passes(&app.save);
    app.launch_size("3840x2160");
    choose_row(&mut app, "m26:event");
    choose_row(&mut app, "transfer");
    app.choose("ask:2:5");
    app.choose("authorize:5");
    choose_row(&mut app, "manifesto:decline");
    app.pick(SPACE, "manifesto:place:camaguey-province:guerrilla-base");
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "directorio:rally");

    let unfunded = app.table()["observation"].clone();
    assert_eq!(unfunded["resources"], json!([8, 5, 0, 16]));
    super::space_reason::hover(
        &mut app,
        SPACE,
        "blocked",
        Some("Needs 1 Directorio Resource."),
        "rally-unaffordable-space",
    );
    let revision = app.revision();
    app.activate(&format!("space:{SPACE}"), revision);
    let popover = app.table()["table"]["popover"]["card"].clone();
    // Government can fund it, so the payment is not yet possible, with that remedy (#563).
    assert_eq!(popover["rows"][0]["mark"], "not-yet");
    assert_eq!(
        popover["rows"][0]["remedies"],
        json!(["Request a Resource transfer"])
    );
    assert!(popover["rows"][0]["button"].is_null());
    app.capture("rally-unaffordable-recruitment");
    app.key("Escape");

    app.activate("option:back-to-choice", revision);
    app.capture("rally-uncommitted-back-to-choice");
    choose_row(&mut app, "transfer");
    let composer = app.table();
    assert!(transfer_part(&composer, "header-note").contains("Directorio executes Rally"));
    app.capture("rally-transfer-composer");
    app.choose("ask:0:1");
    app.choose("wait");
    let waiting = app.table();
    assert_eq!(waiting["table"]["transfer"]["state"]["pending"], true);
    assert_eq!(waiting["observation"]["resources"], unfunded["resources"]);
    app.capture("rally-uncommitted-pending-withdrawal");
    app.choose("back-to-choice");
    assert!(app.table()["observation"]["paid_rally"].is_null());
    choose_row(&mut app, "directorio:rally");

    let government = app.seat_agent(GOVERNMENT, "government");
    let mut waiting = app.player(&government, &["wait", &government]);
    app.until_waiting("Government");
    choose_row(&mut app, "transfer");
    app.choose("ask:0:1");
    let (status, wake) = app.answered(&mut waiting);
    assert_eq!((status, &wake["status"]), (0, &json!("decision")), "{wake}");
    assert_eq!(wake["view"]["decision"]["faction"], "Government");
    let pending = app.table()["observation"].clone();
    assert_eq!(pending["owner"], "Government");
    assert_eq!(pending["resources"], unfunded["resources"]);
    assert_eq!(pending["transfer"]["Authorizing"]["amount"], 1);
    let revision = pending["revision"].as_u64().unwrap();
    published(
        &mut app,
        &government,
        revision,
        19,
        "Government may send two Resources to Directorio.",
    );
    let public = app.table();
    assert_eq!(public["observation"], pending);
    assert_eq!(
        public["table"]["proclamations"]["documents"][0]["author"],
        "Government"
    );
    app.capture("rally-held-giver-with-public-proclamation");
    app.key("Escape");
    app.quit();

    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], pending);
    let government = app.seat_agent(GOVERNMENT, "government");
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let (status, reply) = app.ask(&["observe", &government]);
    assert_eq!(status, 0, "{reply}");
    let giver = &reply["view"];
    assert_eq!(giver["decision"]["yours"], true);
    assert_eq!(giver["state"]["resources"], unfunded["resources"]);
    assert_eq!(
        giver["proclamations"]["published"][0]["author"],
        "Government"
    );
    assert!(
        giver["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|choice| choice["id"] == format!("{revision}:authorize:2"))
    );

    app.decide(&directorio, "authorize:2", "refused");
    assert_eq!(app.table()["observation"], pending);
    app.decide(&government, "authorize:2", "applied");
    let funded = app.table();
    assert_eq!(funded["observation"]["resources"], json!([6, 5, 2, 16]));
    let (status, stale) = app.ask(&[
        "choose",
        &government,
        &revision.to_string(),
        &format!("{revision}:authorize:2"),
    ]);
    assert_eq!(
        (status, &stale["status"]),
        (1, &json!("refused")),
        "{stale}"
    );
    assert_eq!(app.table()["observation"], funded["observation"]);
    app.key("F3");
    let funded_at = app.revision();
    app.activate(&format!("space:{SPACE}"), funded_at);
    app.activate("popover:quantity:2", funded_at);
    let opened = app.table();
    assert_eq!(
        opened["table"]["popover"]["card"]["rally"]["preview"]["resources"],
        json!([2, 1])
    );
    app.capture("rally-funded-two-guerrilla-preview");
    app.key("Escape");

    choose_row(&mut app, "transfer");
    let at = app.revision();
    let selecting = app.table()["observation"].clone();
    let before = app.save_bytes();
    app.activate("transfer:tab:government", at);
    app.activate("transfer:direction:give", at);
    app.type_amount("3");
    let overspend = app.table();
    assert!(
        overspend["table"]["transfer"]["state"]["refusal"]
            .as_str()
            .unwrap()
            .contains("Directorio has 2 Resources")
    );
    assert_eq!(overspend["observation"], selecting);
    assert_eq!(app.save_bytes(), before);
    app.capture("rally-outgoing-overspend-refused");
    app.choose("give:0:1");

    let after_give = app.table()["observation"].clone();
    // A transfer commits no Rally (R 1.5.1; owner's decision of 2026-12-10, #531):
    // Back stays offered, and the removal below commits the Rally instead.
    assert_eq!(after_give["effected"], false);
    assert!(
        after_give["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"].as_str().unwrap().ends_with(":back-to-choice"))
    );
    choose_row(&mut app, "remove");
    assert_removal_map_agrees(&app.table());
    let at = app.revision();
    app.activate(
        &format!("piece:{SPACE} Directorio Guerrilla Underground"),
        at,
    );
    app.activate("popover:quantity:plus", at);
    app.activate("popover:commit", at);
    let at = app.revision();
    app.activate(&format!("piece:{SPACE} Directorio Base Ordinary"), at);
    let preview = app.table();
    assert!(popover_text(&preview).contains("Camagüey Province: Directorio Control → none"));
    app.capture("rally-removal-loses-control");
    app.activate("popover:commit", at);
    choose_row(&mut app, "done-removal");
    let returned = app.table();
    assert_eq!(returned["observation"]["resources"], json!([7, 5, 1, 16]));
    assert_eq!(
        super::available_forces::drawn_count(&returned, "directorio-base"),
        "4"
    );

    choose_row(&mut app, "transfer");
    app.choose("ask:0:1");
    let pending = app.table();
    assert_eq!(pending["observation"]["owner"], "Government");
    assert_eq!(pending["observation"]["effected"], true);
    assert_eq!(pending["table"]["transfer"]["state"]["pending"], true);
    assert_eq!(
        pending["observation"]["resources"],
        returned["observation"]["resources"]
    );
    let old_revision = app.revision();
    app.capture("rally-committed-pending-withdrawal");
    app.choose("paid-rally:withdraw");
    let after_withdrawal = app.table()["observation"].clone();
    assert_eq!(after_withdrawal["resources"], json!([7, 5, 1, 16]));
    assert_eq!(
        after_withdrawal["paid_rally"],
        returned["observation"]["paid_rally"]
    );
    assert!(after_withdrawal["transfer"].is_null());
    let (status, stale) = app.ask(&[
        "choose",
        &government,
        &old_revision.to_string(),
        &format!("{old_revision}:authorize:1"),
    ]);
    assert_eq!(
        (status, &stale["status"]),
        (1, &json!("refused")),
        "{stale}"
    );
    assert!(stale["error"].as_str().unwrap().contains("Stale"));
    assert_eq!(app.table()["observation"], after_withdrawal);
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let (status, refused) = app.ask(&[
        "choose",
        &directorio,
        &funded_at.to_string(),
        &format!("{funded_at}:{TWO}"),
    ]);
    assert_eq!(
        (status, &refused["status"]),
        (1, &json!("refused")),
        "{refused}"
    );
    assert_eq!(app.table()["observation"], after_withdrawal);

    let (status, reply) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0, "{reply}");
    let province = reply["view"]["state"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == SPACE)
        .unwrap();
    assert!(province["control"].is_null());
    assert_eq!(province["pieces"], json!([]));
    let choices = reply["view"]["choices"].as_array().unwrap();
    let revision = app.revision();
    assert!(
        choices
            .iter()
            .any(|choice| choice["id"] == format!("{revision}:{ONE}"))
    );
    assert!(
        choices
            .iter()
            .all(|choice| choice["id"] != format!("{revision}:{TWO}"))
    );
    app.capture("rally-recomputed-after-base-removal");
    app.decide(&directorio, ONE, "applied");
    let recruited = app.table()["observation"].clone();
    assert_eq!(recruited["resources"], json!([7, 5, 0, 16]));
    assert_eq!(
        recruited["paid_rally"]["resolutions"],
        json!([
            {"space": SPACE, "action": {"Place": 1}, "carried_cash": 0, "cash_moves": []}
        ])
    );
    app.capture("rally-recruited-after-transfer-and-removal");

    // The held Directorio seat asks the now-human giver to decide. The edition
    // tells the preceding paid recruitment at that handoff.
    app.key(GOVERNMENT);
    app.decide(&directorio, "transfer", "applied");
    app.decide(&directorio, "ask:0:1", "applied");
    let handoff = app.table();
    let edition = &handoff["table"]["newspaper"]["open"]["report"];
    assert_eq!(edition["faction"], "Directorio");
    assert_eq!(edition["action"], "paid-rally");
    assert!(
        edition["articles"]
            .as_array()
            .unwrap()
            .iter()
            .any(|article| {
                article["title"] == "Directorio Rallies in Camagüey Province"
                    && article["lines"]
                        .as_array()
                        .unwrap()
                        .contains(&json!("Directorio pays 1 Resource, 1 → 0."))
            }),
        "{edition}"
    );
    app.capture("rally-payment-and-request-edition");
    app.key("Escape");
    app.choose("decline");
    let after_decline = app.table()["observation"].clone();
    assert_eq!(after_decline["resources"], recruited["resources"]);
    assert_eq!(after_decline["paid_rally"], recruited["paid_rally"]);
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], after_decline);
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan for card 19 completion at the native table"]
fn native_paid_rally_recruits_in_both_orders_and_finishes_card_19() {
    use super::construct::choose_row;
    use super::faction_seats::seat;
    use super::map_keys::{press, tab_to};
    use super::space_reason::hover;

    const PROVINCE: &str = "camaguey-province";
    const CITY: &str = "camaguey-city";
    let mut app = available_forces::unlaunched("rally-finish-", "issue-285");
    reach_manifesto_after_two_passes(&app.save);
    app.launch_size("3840x2160");
    choose_row(&mut app, "m26:event");
    choose_row(&mut app, "manifesto:decline");
    app.pick(PROVINCE, "manifesto:place:camaguey-province:guerrilla-base");
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "directorio:rally");
    let opening = app.table()["observation"].clone();
    let checkpoint = app.save_bytes();

    for (first, second, held) in [(PROVINCE, CITY, false), (CITY, PROVINCE, true)] {
        if held {
            app.save = app.root.join("city-first.json");
            fs::write(&app.save, &checkpoint).unwrap();
            app.launch_size("3840x2160");
            assert_eq!(app.observe()["observation"], opening);
        }
        let at = app.revision();
        app.activate(&format!("space:{first}"), at);
        if first == PROVINCE {
            app.activate("popover:quantity:1", at);
        }
        app.activate("popover:commit", at);
        let middle = app.table()["observation"].clone();
        assert_eq!(middle["revision"], at + 1);
        assert_eq!(middle["resources"][2], 4);
        assert_eq!(middle["paid_rally"]["resolutions"][0]["space"], first);
        app.quit();
        app.launch_size("3840x2160");
        assert_eq!(app.observe()["observation"], middle);

        let player = if held {
            let directorio = app.seat_agent("F3", "directorio");
            app.offers_nothing();
            let (status, seen) = app.ask(&["observe", &directorio]);
            assert_eq!(status, 0);
            assert_eq!(seen["view"]["state"]["paid_rally"], middle["paid_rally"]);
            assert_eq!(seen["view"]["decision"]["yours"], true);
            let refused = format!("paid-rally:{first}:place:1");
            let saved = app.save_bytes();
            app.decide(&directorio, &refused, "refused");
            assert_eq!(app.save_bytes(), saved);
            app.decide(
                &directorio,
                "paid-rally:camaguey-province:place:1",
                "applied",
            );
            Some(directorio)
        } else {
            let target = format!("space:{second}");
            tab_to(&mut app, &target);
            press(&mut app, "Enter", &target);
            tab_to(&mut app, "popover:commit");
            press(&mut app, "Enter", "popover:commit");
            None
        };
        let two_paid = app.table();
        let paid = &two_paid["observation"];
        assert_eq!(paid["resources"][2], 3);
        assert_eq!(
            paid["paid_rally"]["resolutions"],
            json!([
                {"space":first, "action":{"Place":1}, "carried_cash":0, "cash_moves":[]},
                {"space":second, "action":{"Place":1}, "carried_cash":0, "cash_moves":[]}
            ])
        );
        // #360: each paid space is a DONE item in the authority's words.
        let name = |id: &str| {
            if id == PROVINCE {
                "Camagüey Province"
            } else {
                "Camagüey City"
            }
        };
        let done: Vec<String> = [first, second]
            .iter()
            .map(|id| {
                format!(
                    "{} · paid 1 Resource · placed 1 Underground Guerrilla",
                    name(id)
                )
            })
            .collect();
        assert_eq!(
            two_paid["table"]["result_lists"],
            json!([{
                "part": "results-label:done",
                "kind": "done-result",
                "heading": "DONE",
                "items": done,
            }])
        );
        for (id, words) in [first, second].into_iter().zip(&done) {
            let part = choice_part(&two_paid, &format!("rally-record:{id}"));
            assert_eq!(part["text"], **words);
            assert_eq!(part["line_kind"], "done-result");
        }
        assert_eq!(
            choice_part(&two_paid, "rally-map-line")["line_kind"],
            "instruction"
        );
        let finished = if let Some(ref player) = player {
            let (status, seen) = app.ask(&["observe", player]);
            assert_eq!(status, 0);
            assert_eq!(seen["view"]["state"]["paid_rally"], paid["paid_rally"]);
            assert_eq!(seen["view"]["state"]["resources"][2], 3);
            app.decide(player, "paid-rally:finish", "applied");
            let finished = app.table();
            let edition = &finished["table"]["newspaper"]["open"]["report"];
            assert_eq!(edition["faction"], "Directorio");
            assert_eq!(edition["complete"], true);
            assert!(
                edition["articles"]
                    .to_string()
                    .contains("Camagüey Province"),
                "{edition}"
            );
            app.capture("rally-finish-edition");
            app.key("Escape");
            let (status, seen) = app.ask(&["observe", player]);
            assert_eq!(status, 0);
            assert_eq!(seen["view"]["decision"]["yours"], false);
            assert_eq!(seen["view"]["decision"]["stands"], "card");
            assert_eq!(seen["view"]["decision"]["faction"], "Directorio");
            assert_eq!(seen["view"]["choices"], json!([]));
            assert_eq!(
                seen["view"]["state"]["eligibility"]["eligible"],
                json!([true, true, false, true])
            );
            // The held seat acted through its own client: observe the table it left.
            let finished = app.table();
            assert_eq!(seat(&finished, "Directorio")["state"], "at-table");
            finished
        } else {
            super::syndicate_card_20::matches_layout(&two_paid, "rally");
            app.capture("rally-two-spaces-paid");
            // Finish Rally's briefing lists card 20's Eligibility under ON COMMIT: the
            // Manifesto keeps 26July Eligible, Directorio executed Rally (R 2.3.7). A
            // capture changes no revision.
            let at = two_paid["observation"]["revision"].as_u64().unwrap();
            app.request(
                json!({"op":"activate","revision":at,"component":"option:paid-rally:finish"}),
                true,
            );
            let briefed = app.settle();
            let commit = briefed["table"]["result_lists"]
                .as_array()
                .unwrap()
                .iter()
                .find(|l| l["part"] == "briefing-results-label:on-commit")
                .unwrap_or_else(|| panic!("{}", briefed["table"]["result_lists"]))
                .clone();
            assert_eq!(
                commit["items"],
                json!([
                    "Government · Eligible for card 20 · took no Operation or Event",
                    "26July · Eligible for card 20 · the Manifesto keeps its executor Eligible",
                    "Directorio · Ineligible for card 20 · executed Rally",
                    "Syndicate · Eligible for card 20 · took no Operation or Event",
                ])
            );
            assert_briefing_lines_fit(&briefed);
            app.capture("rally-finish-briefing");
            // Finish is pinned already: the table must be settled before the commit. A
            // capture runs frames and can start a hover dwell, whose reply is then
            // unsettled and gets a settle here (#360's runs found a commit refused
            // "table busy" after a capture); a settled capture reply is reused (#367).
            app.settled_table();
            app.choose("paid-rally:finish")
        };
        let outcome = &finished["observation"];
        let recorded_actions = |view: &Value| {
            view["table"]["eligibility"]["track"]["actions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| {
                    format!(
                        "{} · {}",
                        a["faction"].as_str().unwrap(),
                        a["label"].as_str().unwrap()
                    )
                })
                .collect::<Vec<_>>()
        };
        let recorded = recorded_actions(&finished);
        assert_eq!(
            recorded,
            ["M26 · Sierra Maestra Manifesto", "Directorio · Rally"]
        );
        // Card 19's multi-word title wraps cleanly above its "Event" sublabel with zero
        // vertical overlap and stays inside its action row hitbox.
        let elig_part = |name: &str| {
            finished["table"]["eligibility"]["parts"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["part"] == name)
                .unwrap_or_else(|| panic!("missing {name} in {}", finished["table"]["eligibility"]))
        };
        let label_bounds = rect_of(&elig_part("eligibility-action:0:label")["bounds"]);
        let sub_bounds = rect_of(&elig_part("eligibility-action:0:sublabel")["bounds"]);
        let row_bounds = rect_of(&elig_part("eligibility:action:0")["bounds"]);
        assert!(
            label_bounds[3] <= sub_bounds[1],
            "action label {label_bounds:?} overlaps Event sublabel {sub_bounds:?}"
        );
        assert!(
            sub_bounds[3] <= row_bounds[3],
            "Event sublabel {sub_bounds:?} overflows action row {row_bounds:?}"
        );
        assert_eq!(outcome["manifesto"], opening["manifesto"]);
        assert_eq!(outcome["resources"], paid["resources"]);
        assert_eq!(outcome["current_card"], 19);
        assert_eq!(outcome["preview_card"], 20);
        assert_eq!(outcome["eligible"], json!([true, true, false, true]));
        assert_card_advance_is_the_only_choice(outcome);
        assert!(
            !finished["table"]["seat_cards"]["parts"]
                .as_array()
                .unwrap()
                .iter()
                .any(|part| part["part"] == "seat-strip-title")
        );
        // #365: the Manifesto's record (26July's earlier Event) is one rule note per
        // faction, in the Event's order; card 20's Eligibility is DONE.
        let manifesto = |view: &Value| -> Vec<(String, String)> {
            let mut notes: Vec<(f64, String, String)> = view["table"]["choice_parts"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|p| p["part"].as_str().unwrap().starts_with("manifesto-record:"))
                .map(|p| {
                    assert_eq!(p["line_kind"], "rule-note", "{p}");
                    (
                        rect_of(&p["bounds"])[1],
                        p["part"].as_str().unwrap().to_owned(),
                        p["text"].as_str().unwrap().to_owned(),
                    )
                })
                .collect();
            notes.sort_by(|a, b| a.0.total_cmp(&b.0));
            notes
                .into_iter()
                .map(|(_, part, text)| (part, text))
                .collect()
        };
        let records = manifesto(&finished);
        assert_eq!(
            records
                .iter()
                .map(|(part, _)| part.as_str())
                .collect::<Vec<_>>(),
            [
                "manifesto-record:26july",
                "manifesto-record:directorio",
                "manifesto-record:syndicate",
                "manifesto-record:government"
            ]
        );
        let done = done_items(&finished);
        for item in [
            "Government · Eligible for card 20 · took no Operation or Event",
            "26July · Eligible for card 20 · the Manifesto keeps its executor Eligible",
            "Directorio · Ineligible for card 20 · executed Rally",
            "Syndicate · Eligible for card 20 · took no Operation or Event",
        ] {
            assert!(done.iter().any(|d| d == item), "{item}: {done:?}");
        }
        app.capture(&format!("rally-finished-first-{first}"));
        app.quit();
        app.launch_size("3840x2160");
        let reopened = app.observe();
        assert_eq!(reopened["observation"], *outcome);
        assert_eq!(recorded_actions(&reopened), recorded);
        assert_eq!(manifesto(&reopened), records);
        assert_eq!(done_items(&reopened), done);
        app.quit();
    }

    // A 2-Resource gift funds all seven qualifying spaces from the played position.
    app.save = app.root.join("every-rally-space.json");
    fs::write(&app.save, &checkpoint).unwrap();
    app.launch_size("3840x2160");
    choose_row(&mut app, "transfer");
    app.choose("ask:0:2");
    app.choose("authorize:2");
    let directorio = app.seat_agent("F3", "directorio");
    for space in [
        CITY,
        "santiago",
        "la-habana",
        "matanzas",
        "las-villas",
        "oriente",
        PROVINCE,
    ] {
        app.decide(
            &directorio,
            &format!("paid-rally:{space}:place:1"),
            "applied",
        );
    }
    let exhausted = app.table();
    let view = &exhausted["observation"];
    assert_eq!(view["resources"][2], 0);
    assert_eq!(
        view["paid_rally"]["resolutions"].as_array().unwrap().len(),
        7
    );
    assert!(
        view["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|choice| choice["site"].is_null())
    );
    hover(
        &mut app,
        PROVINCE,
        "not-involved",
        Some("Rally paid here (R 3.1)."),
        "last-rally-payment-reason",
    );
    hover(
        &mut app,
        "havana",
        "not-involved",
        Some("Active Support blocks Rally."),
        "rally-excluded-after-last-payment",
    );
    app.quit();
}

/// The played Havana tie on card 20 (#300), reached by the same checked decisions the
/// table makes: the Manifesto's Directorio Base and Guerrilla in Camagüey Province and
/// Syndicate's two Guerrillas in Havana, then two recruited in the province.
pub(super) fn reach_the_twelve(path: &Path) {
    reach_manifesto_after_two_passes(path);
    let mut session = Session::open(path, None).unwrap();
    for action in [
        "m26:event",
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:place:havana:guerrilla-guerrilla",
        "manifesto:decline",
        "directorio:rally",
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
        "advance-card",
    ] {
        let seen = session.observe();
        let id = format!("{}:{action}", seen.revision);
        let owner = seen
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(seen.owner, |c| c.owner);
        session.submit(owner, seen.revision, &id).unwrap();
    }
}

/// Syndicate's options as 2nd Eligible after The Twelve (#344), with Construct with
/// Profit in Profit's place (#346).
const SYNDICATE_CARD_20: [&str; 8] = [
    "syndicate:pass",
    "syndicate:rally",
    "syndicate:march",
    "syndicate:terror",
    "syndicate:construct",
    "syndicate:construct-profit",
    "syndicate:muscle",
    "syndicate:bribe",
];

fn twelve_card(view: &Value) -> &Value {
    &view["table"]["popover"]["card"]
}

/// The chosen mix's ON COMMIT items: its row's on-commit-result lines (spec #353).
fn twelve_items(card: &Value) -> Vec<String> {
    card["rows"][0]["lines"].as_array().map_or(vec![], |lines| {
        lines
            .iter()
            .filter(|line| line[0] == "on-commit-result")
            .map(|line| line[1].as_str().unwrap().to_owned())
            .collect()
    })
}

/// Map A's callouts (#303): each tied target carries "<space>   ·   <count>", the one
/// whose popover is open in the selected style, 37 units high, scaled to the display
/// with a two-pixel tolerance. Havana's is the export's 132 units. The export sizes each
/// box by hand, so Camagüey Province's takes its words' width in the export (397
/// pixels of ink) with Havana's insets (64 pixels around its 200), 461 pixels.
fn assert_twelve_callouts(view: &Value, selected: Option<&str>, scale: f64) {
    let callouts = view["table"]["twelve_callouts"]
        .as_array()
        .unwrap_or_else(|| panic!("no callouts: {}", view["table"]["twelve_callouts"]));
    assert_eq!(callouts.len(), 2, "{callouts:?}");
    for (space, text, width) in [
        ("havana", "Havana   ·   4", 132.),
        ("camaguey-province", "Camagüey Province   ·   4", 230.5),
    ] {
        let callout = callouts
            .iter()
            .find(|c| c["space"] == space)
            .unwrap_or_else(|| panic!("no {space} callout: {callouts:?}"));
        assert_eq!(callout["text"], text);
        assert_eq!(callout["selected"], selected == Some(space), "{callout}");
        let [left, top, right, bottom] = rect_of(&callout["bounds"]);
        let height = 37. * scale;
        let width = width * scale;
        assert!(
            (bottom - top - height).abs() <= 2. && (right - left - width).abs() <= 2.,
            "{callout} is not {width} × {height}"
        );
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; The Twelve's callouts at 1920 × 1280"]
fn native_the_twelve_callouts_settle_at_default_seat_size() {
    let mut app = available_forces::unlaunched("the-twelve-callouts-", "issue-409");
    reach_the_twelve(&app.save);
    app.launch();
    let landed = app.settled_table();
    assert_eq!(landed["observation"]["current_card"], 20);
    let revision = landed["observation"]["revision"].as_u64().unwrap();
    app.activate("option:event:shaded", revision);
    app.request(
        json!({"op":"activate","revision":revision,"choice":format!("{revision}:event:shaded")}),
        true,
    );
    let open = app.request(json!({"op":"settle","steps":16}), true);
    assert_eq!(open["status"], "settled", "{}", open["error"]);
    assert_twelve_callouts(&open, None, 1.);
    for _ in 0..4 {
        let frame = app.advance(1);
        assert_eq!(
            frame["table"]["twelve_callouts"],
            open["table"]["twelve_callouts"]
        );
    }

    let revision = open["observation"]["revision"].as_u64().unwrap();
    let selected = app.activate("space:havana", revision);
    assert_eq!(selected["table"]["popover"]["space"], "havana");
    assert_twelve_callouts(&selected, Some("havana"), 1.);
    for _ in 0..4 {
        let frame = app.advance(1);
        assert_eq!(
            frame["table"]["twelve_callouts"],
            selected["table"]["twelve_callouts"]
        );
    }
    app.quit();
}

/// The callouts of `spaces` as drawn (#303): the selected one ink with paper words, the
/// other paper inside a one-unit ink rule with ink words. An open popover may cover a
/// callout: the table keeps its usual popover place, Map A's being placement context.
fn assert_twelve_callouts_drawn(app: &Native, capture: &str, view: &Value, spaces: &[&str]) {
    let frame = image::open(app.root.join(format!("{capture}.png")))
        .unwrap()
        .to_rgb8();
    let near = |x: f64, y: f64, rgb: [u8; 3]| {
        frame
            .get_pixel(x.round() as u32, y.round() as u32)
            .0
            .iter()
            .zip(rgb)
            .all(|(drawn, authored)| drawn.abs_diff(authored) <= 12)
    };
    const INK: [u8; 3] = [33, 50, 57];
    const PAPER: [u8; 3] = [248, 244, 232];
    let callouts = view["table"]["twelve_callouts"].as_array().unwrap();
    for callout in callouts
        .iter()
        .filter(|c| spaces.iter().any(|s| c["space"] == *s))
    {
        let [left, top, _, bottom] = rect_of(&callout["bounds"]);
        let middle = (top + bottom) / 2.;
        let fill = if callout["selected"] == true {
            INK
        } else {
            PAPER
        };
        // The rule can cross fractional pixels. Sample near the reported left edge.
        assert!(
            (0..4).any(|dx| near(left + f64::from(dx), middle, INK)),
            "{callout}: no ink rule"
        );
        assert!(near(left + 8., middle, fill), "{callout}: fill");
    }
}

/// Design A's drawn frame (#303): frame "Havana A" has a one-unit ink outer rule
/// (`#213239`), two display pixels at 3840 × 2160, inside its edges below the heading
/// band, and the title, quota value, stepper, value and button glyphs fall where the
/// export draws them, ±2.
fn assert_twelve_frame_drawn(app: &Native, capture: &str, [left, top, right, bottom]: [f64; 4]) {
    let frame = image::open(app.root.join(format!("{capture}.png")))
        .unwrap()
        .to_rgb8();
    let (left, top) = (left.round() as u32, top.round() as u32);
    let (right, bottom) = (right.round() as u32, bottom.round() as u32);
    let ink = |x: u32, y: u32| {
        frame
            .get_pixel(x, y)
            .0
            .iter()
            .zip([33, 50, 57])
            .all(|(drawn, authored)| drawn.abs_diff(authored) <= 12)
    };
    let middle = top + 600;
    let mut missing = vec![];
    for (edge, x, y) in [
        ("left", left, middle),
        ("left", left + 1, middle),
        ("right", right - 1, middle),
        ("right", right - 2, middle),
        ("bottom", left + 400, bottom - 1),
        ("bottom", left + 400, bottom - 2),
    ] {
        if !ink(x, y) {
            missing.push(format!("the {edge} outer rule at ({x}, {y})"));
        }
    }
    // Glyph extents, from the export at the owner's display (the split, one of each):
    // each part's pixels whose luma differs from its region's top-left pixel by more
    // than 40, relative to the card, within the two-display-pixel tolerance.
    let luma =
        |p: [u8; 3]| (299 * u32::from(p[0]) + 587 * u32::from(p[1]) + 114 * u32::from(p[2])) / 1000;
    let glyphs = |[x, y, w, h]: [u32; 4]| {
        let ground = luma(frame.get_pixel(left + x, top + y).0);
        let mut found: Option<[u32; 4]> = None;
        for py in y..y + h {
            for px in x..x + w {
                if luma(frame.get_pixel(left + px, top + py).0).abs_diff(ground) > 40 {
                    found = Some(found.map_or([px, py, px + 1, py + 1], |[a, b, c, d]| {
                        [a.min(px), b.min(py), c.max(px + 1), d.max(py + 1)]
                    }));
                }
            }
        }
        found
    };
    for (part, region, exported) in [
        ("title", [30, 100, 600, 100], [44, 139, 304, 189]),
        ("quota value", [650, 295, 260, 80], [726, 320, 879, 350]),
        ("Directorio −", [592, 524, 60, 56], [608, 548, 624, 552]),
        ("Directorio value", [662, 520, 88, 64], [689, 534, 707, 564]),
        ("Directorio +", [760, 524, 60, 56], [775, 541, 792, 558]),
        ("Syndicate value", [662, 654, 88, 64], [689, 668, 707, 698]),
        // Back and Remove stand 110 frame units lower in "Havana A · ON COMMIT (#362)",
        // below the result list of four items (26July's Eligibility since the cleanup).
        ("Back", [44, 1254, 180, 64], [96, 1272, 168, 1298]),
        ("Remove", [252, 1254, 660, 64], [426, 1272, 726, 1298]),
    ] {
        let drawn = glyphs(region);
        let close = drawn.is_some_and(|d| d.iter().zip(exported).all(|(a, b)| a.abs_diff(b) <= 2));
        if !close {
            missing.push(format!("{part}'s glyphs at {drawn:?}, not {exported:?}"));
        }
    }
    assert!(missing.is_empty(), "design A's frame differs: {missing:?}");
}

fn havana_guerrillas(view: &Value) -> Vec<(String, String, u64)> {
    view["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == "havana")
        .unwrap()["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|piece| piece["kind"] == "Guerrilla")
        .map(|piece| {
            (
                piece["faction"].as_str().unwrap().to_owned(),
                piece["state"].as_str().unwrap().to_owned(),
                piece["count"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; The Twelve's Havana tie in design A at 4K"]
fn native_the_twelve_removes_a_chosen_havana_mix_and_hands_play_to_syndicate() {
    use super::construct::choose_row;
    use super::map_keys::{press, tab_to};
    use super::space_reason::hover;

    const HAVANA: &str = "space:havana";
    const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";
    const TWO: &str = "the-twelve:remove:havana:directorio-underground-2";
    const TWO_SYNDICATE: &str = "the-twelve:remove:havana:syndicate-underground-2";
    const DIRECTORIO_MINUS: &str = "popover:group:directorio-underground:minus";
    const DIRECTORIO_PLUS: &str = "popover:group:directorio-underground:plus";
    const SYNDICATE_MINUS: &str = "popover:group:syndicate-underground:minus";
    const SYNDICATE_PLUS: &str = "popover:group:syndicate-underground:plus";

    /// Steps the open popover's quantities by the keyboard and checks the mix reached.
    fn keyed(app: &mut Native, at: u64, steps: &[&str], mix: &str) -> Value {
        for control in steps {
            tab_to(app, control);
            press(app, "Enter", control);
        }
        let seen = app.table();
        assert_eq!(
            twelve_card(&seen)["rows"][0]["choice"],
            format!("{at}:{mix}"),
            "{steps:?}"
        );
        seen
    }

    let mut app = available_forces::unlaunched("the-twelve-tie-", "issue-300");
    reach_the_twelve(&app.save);
    app.launch_size("3840x2160");
    let landed = app.settle();
    assert_eq!(landed["observation"]["current_card"], 20);
    choose_row(&mut app, "event:shaded");
    let open = app.settled_table();
    let at = open["observation"]["revision"].as_u64().unwrap();
    assert_eq!(open["observation"]["owner"], "M26");
    assert_eq!(open["observation"]["executing"], "M26");
    assert_twelve_callouts(&open, None, 2.);
    app.capture("the-twelve-callouts");
    assert_twelve_callouts_drawn(
        &app,
        "the-twelve-callouts",
        &open,
        &["havana", "camaguey-province"],
    );
    assert_eq!(
        // Broken by its measured column (#360), so read as one line.
        choice_part(&open, "twelve-map-line")["text"]
            .as_str()
            .unwrap()
            .replace('\n', " "),
        "Havana and Camagüey Province are tied at 4 Guerrillas. Choose one on the map."
    );
    let targets = &open["observation"]["the_twelve"]["targets"];
    assert_eq!(targets.as_array().unwrap().len(), 2);
    assert_eq!(targets[0]["space"], "havana");
    assert_eq!(targets[1]["space"], "camaguey-province");
    assert!(
        targets
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["guerrillas"] == 4 && t["quota"] == 2)
    );
    for (space, state, reason) in [
        ("havana", "selectable", "Tied for most: 4 · remove 2"),
        (
            "camaguey-province",
            "selectable",
            "Tied for most: 4 · remove 2",
        ),
        ("santiago", "not-involved", "2 Guerrillas · fewer than 4"),
    ] {
        hover(
            &mut app,
            space,
            state,
            Some(reason),
            &format!("twelve-{space}-hover"),
        );
    }
    // The open Event is saved: a restart offers the same decision.
    let opened = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], open["observation"]);
    assert_eq!(app.save_bytes(), opened);

    // Pointer: an empty selection cannot commit; one of each previews the split.
    app.activate(HAVANA, at);
    let empty = app.table();
    let card = twelve_card(&empty);
    assert_eq!(card["kind"], "the-twelve", "{card}");
    assert_eq!(card["twelve"]["quota"], 2);
    assert_eq!(card["twelve"]["tied_with"], json!(["Camagüey Province"]));
    assert_eq!(card["twelve"]["selected"], 0);
    assert!(card["rows"][0]["choice"].is_null());
    app.activate("popover:commit", at);
    let refused = app.table();
    assert_eq!(
        refused["table"]["notice"],
        "Select 2 Guerrillas to return: 0 of 2 selected."
    );
    assert_eq!(refused["observation"], open["observation"]);
    app.activate(DIRECTORIO_PLUS, at);
    app.activate(SYNDICATE_PLUS, at);
    let split = app.table();
    // The refusal described the empty selection: a step puts its slip away, so the
    // complete selection is not shown beside "0 of 2 selected" (#301).
    assert_eq!(split["table"]["slip"]["shown"], false);
    assert_eq!(
        split["table"]["notice"],
        "Select 2 Guerrillas to return: 0 of 2 selected."
    );
    let card = twelve_card(&split);
    assert_eq!(card["rows"][0]["choice"], format!("{at}:{SPLIT}"));
    // The result is the authority's ON COMMIT list (#362), then what stays as a rule
    // note.
    let split_items = [
        "Havana: 1 Underground Directorio Guerrilla returns to Available",
        "Havana: 1 Underground Syndicate Guerrilla returns to Available",
        "Records Event (R 2.3.4)",
        // 26July executed the Event, so it is Ineligible for the next card (R 2.3.7;
        // the cleanup's oracle found it missing).
        "26July becomes Ineligible for card 21",
    ];
    assert_eq!(twelve_items(card), split_items);
    assert_eq!(
        card["twelve"]["stays"],
        "1 of each stays here. Government keeps Control."
    );
    assert_eq!(
        split["table"]["result_lists"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["part"] == "popover-results-label:on-commit")
            .unwrap()["items"],
        json!(split_items)
    );
    // The count and the note each draw on one line (#335); each item on its measured
    // lines, which read as the item.
    for (part, words) in [
        (
            "twelve-count",
            "4 Guerrillas here  ·  Tied with Camagüey Province",
        ),
        (
            "popover-note:0",
            "1 of each stays here. Government keeps Control.",
        ),
    ] {
        assert_twelve_drawn(&split, part, words, true);
    }
    for (n, item) in split_items.iter().enumerate() {
        let lines = popover_lines(&split, &format!("popover-result:on-commit:{n}"));
        let read: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
        assert_eq!(read, item.split_whitespace().collect::<Vec<_>>());
    }
    // The frame "Havana A · ON COMMIT (#362)" of `the-twelve.figcraft`, at 2 window
    // pixels per frame unit, within 2 px: the card, Remove, and the list's heading,
    // rule, marks, items and note (text on its left and top).
    let [left, top, right, bottom] = rect_of(&split["table"]["popover"]["bounds"]);
    for (actual, expected) in [(right - left, 956.), (bottom - top, 1352.)] {
        assert!((actual - expected).abs() <= 2., "{actual} {expected}");
    }
    let remove = rally_popover_part(&split, "popover-commit");
    for (actual, expected) in [
        (remove[0] - left, 248.),
        (remove[1] - top, 1250.),
        (remove[2] - remove[0], 668.),
        (remove[3] - remove[1], 72.),
    ] {
        assert!((actual - expected).abs() <= 2., "{actual} {expected}");
    }
    let mut measured = vec![];
    for (part, frame, edges) in [
        (
            "popover-results-label:on-commit",
            [21., 431., 0., 0.],
            &[0, 1][..],
        ),
        (
            "popover-results-rule:on-commit",
            [21., 454., 2., 132.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-results-mark:on-commit:0",
            [29., 456., 16., 16.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-results-mark:on-commit:1",
            [29., 500., 16., 16.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-results-mark:on-commit:2",
            [29., 544., 16., 16.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-result:on-commit:0",
            [53., 454., 0., 0.],
            &[0, 1][..],
        ),
        (
            "popover-result:on-commit:1",
            [53., 498., 0., 0.],
            &[0, 1][..],
        ),
        (
            "popover-results-mark:on-commit:3",
            [29., 568., 16., 16.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-result:on-commit:2",
            [53., 542., 0., 0.],
            &[0, 1][..],
        ),
        (
            "popover-result:on-commit:3",
            [53., 566., 0., 0.],
            &[0, 1][..],
        ),
        ("popover-note:0", [21., 592., 0., 0.], &[0, 1][..]),
    ] {
        let [x, y, w, h] = frame.map(|v| v * 2.);
        let expected = [left + x, top + y, left + x + w, top + y + h];
        let native = rally_popover_part(&split, part);
        measured.push(json!({"part": part, "native": native, "layout": expected}));
        for &edge in edges {
            assert!(
                (native[edge] - expected[edge]).abs() <= 2.,
                "{part} edge {edge}: {native:?} vs {expected:?}"
            );
        }
    }
    std::fs::write(
        app.root.join("the-twelve-on-commit-bounds.json"),
        serde_json::to_vec_pretty(&measured).unwrap(),
    )
    .unwrap();
    assert_twelve_callouts(&split, Some("havana"), 2.);
    app.capture("the-twelve-havana-split");
    assert_twelve_callouts_drawn(&app, "the-twelve-havana-split", &split, &["havana"]);
    assert_twelve_frame_drawn(&app, "the-twelve-havana-split", [left, top, right, bottom]);
    // The quota is full: no group can rise.
    app.activate(DIRECTORIO_PLUS, at);
    let full = app.table();
    assert_eq!(
        full["table"]["notice"],
        "2 of 2 already selected. Lower another group first."
    );
    assert_eq!(twelve_card(&full)["twelve"]["selected"], 2);
    app.activate("popover:group:syndicate-underground:minus", at);
    app.activate(DIRECTORIO_PLUS, at);
    let two = app.table();
    assert_eq!(
        twelve_card(&two)["rows"][0]["choice"],
        format!("{at}:{TWO}")
    );
    assert_eq!(
        twelve_items(twelve_card(&two))[0],
        "Havana: 2 Underground Directorio Guerrillas return to Available"
    );
    assert_eq!(
        twelve_card(&two)["twelve"]["stays"],
        "2 Syndicate stay here. Government keeps Control."
    );
    app.capture("the-twelve-havana-two-directorio");
    // And the third mix, two Syndicate.
    for control in [
        DIRECTORIO_MINUS,
        DIRECTORIO_MINUS,
        SYNDICATE_PLUS,
        SYNDICATE_PLUS,
    ] {
        app.activate(control, at);
    }
    let two_syndicate = app.table();
    let card = twelve_card(&two_syndicate);
    assert_eq!(card["rows"][0]["choice"], format!("{at}:{TWO_SYNDICATE}"));
    assert_eq!(
        twelve_items(card)[0],
        "Havana: 2 Underground Syndicate Guerrillas return to Available"
    );
    assert_eq!(
        card["twelve"]["stays"],
        "2 Directorio stay here. Government keeps Control."
    );
    // The character budgets broke this after "Government"; it fits the text area
    // and draws on one line (#335).
    assert_twelve_drawn(
        &two_syndicate,
        "popover-note:0",
        "2 Directorio stay here. Government keeps Control.",
        true,
    );
    app.capture("the-twelve-havana-two-syndicate");
    // Back discards the selection and decides nothing.
    app.activate("popover:back", at);
    let back = app.table();
    assert!(back["table"]["popover"].is_null());
    assert_eq!(back["observation"], open["observation"]);
    assert_eq!(app.save_bytes(), opened);

    // The held faction choices offer the same mixes; a wrong seat, an incomplete mix
    // and a mix from a space below the maximum are refused without effect.
    let player = app.seat_agent("F2", "26july");
    let syndicate = app.seat_agent("F4", "syndicate");
    let (_, seen) = app.ask(&["observe", &player]);
    let view = &seen["view"];
    assert_eq!(view["decision"]["stands"], "open");
    assert_eq!(view["decision"]["yours"], true);
    assert_eq!(
        view["state"]["the_twelve"],
        open["observation"]["the_twelve"]
    );
    let offered: Vec<&str> = view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert_eq!(
        offered,
        [
            TWO,
            SPLIT,
            "the-twelve:remove:havana:syndicate-underground-2",
            "the-twelve:remove:camaguey-province:directorio-underground-2",
            // 26July's side decisions while it executes the Event (#302).
            "transfer",
            "remove",
        ]
    );
    app.decide(&syndicate, SPLIT, "refused");
    app.decide(
        &player,
        "the-twelve:remove:havana:directorio-underground-1",
        "refused",
    );
    app.decide(
        &player,
        "the-twelve:remove:santiago:26july-active-1",
        "refused",
    );
    assert_eq!(app.table()["observation"], open["observation"]);
    assert_eq!(app.save_bytes(), opened);
    let back = app.revision();
    app.activate("seat:26july:take-back", back);

    // Keyboard: the same space and all three mixes. The split is previewed again and
    // changed to two Directorio, and Remove commits that selection without Back.
    tab_to(&mut app, HAVANA);
    press(&mut app, "Enter", HAVANA);
    assert_eq!(twelve_card(&app.table())["twelve"]["selected"], 0);
    keyed(&mut app, at, &[DIRECTORIO_PLUS, SYNDICATE_PLUS], SPLIT);
    keyed(
        &mut app,
        at,
        &[DIRECTORIO_MINUS, SYNDICATE_PLUS],
        TWO_SYNDICATE,
    );
    keyed(&mut app, at, &[SYNDICATE_MINUS, DIRECTORIO_PLUS], SPLIT);
    let changed = keyed(&mut app, at, &[SYNDICATE_MINUS, DIRECTORIO_PLUS], TWO);
    assert_eq!(
        twelve_card(&changed)["twelve"]["stays"],
        "2 Syndicate stay here. Government keeps Control."
    );
    tab_to(&mut app, "popover:commit");
    press(&mut app, "Enter", "popover:commit");
    let mut done = app.settled_table();
    if !done["table"]["newspaper"]["open"].is_null() {
        assert_eq!(
            done["table"]["newspaper"]["open"]["report"]["faction"],
            "M26"
        );
        done = app.key("Escape");
    }
    let after = &done["observation"];
    assert_eq!(after["revision"], at + 1);
    assert_eq!(
        havana_guerrillas(&done),
        [("Syndicate".to_owned(), "Underground".to_owned(), 2)]
    );
    assert_eq!(after["owner"], "Syndicate");
    assert_eq!(after["executing"], Value::Null);
    assert_eq!(after["eligible"], json!([true, true, false, true]));
    assert_eq!(after["eligibility"]["m26_box"], "Event");
    assert_eq!(after["next"]["faction"], "Syndicate");
    assert_eq!(after["the_twelve"]["removal"]["space"], "havana");
    let ids: Vec<&str> = after["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert_eq!(ids, SYNDICATE_CARD_20);
    // Pass and Construct without a Special Activity play (#344), and Construct with
    // Profit (#346).
    for c in after["choices"].as_array().unwrap() {
        let id = c["id"].as_str().unwrap().split_once(':').unwrap().1;
        assert_eq!(
            c["supported"],
            matches!(
                id,
                "syndicate:pass" | "syndicate:construct" | "syndicate:construct-profit"
            ),
            "{id}"
        );
    }
    assert_eq!(
        choice_part(&done, "choice-heading")["text"],
        "Syndicate · 2nd Eligible"
    );
    assert_eq!(
        choice_part(&done, "twelve-record")["text"],
        "26July · The Twelve · Havana · 2 Directorio Underground to Available"
    );
    // The drawn Sequence of Play: refined C lists 26July's shaded The Twelve Event as
    // action 0; card 20's cylinders stay until adjustment, 26July drops its 1st ribbon
    // and Syndicate holds the 2nd.
    let track = &done["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], false);
    assert_eq!(track["actions"].as_array().unwrap().len(), 1);
    assert_eq!(track["actions"][0]["faction"], "M26");
    assert_eq!(track["actions"][0]["label"], "The Twelve");
    assert_eq!(track["actions"][0]["sublabel"], "Shaded Event");
    assert_eq!(track["ineligible"], json!(["Directorio"]));
    let rows: Vec<_> = track["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["faction"].as_str().unwrap(),
                row["eligible"].as_bool().unwrap(),
                row["role"].as_str(),
                row["acted"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("M26", true, None, true),
            ("Directorio", false, None, false),
            ("Syndicate", true, Some("2nd"), false),
            ("Government", true, None, false),
        ]
    );
    // Syndicate's agent now holds a decision this build plays (#344).
    let strip = done["table"]["seat_cards"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == "seat-strip-title")
        .unwrap();
    assert_eq!(strip["text"], "Syndicate: Thinking");
    app.capture("the-twelve-syndicate-handoff");
    let (_, told) = app.ask(&["observe", &syndicate]);
    let view = &told["view"];
    assert_eq!(view["decision"]["stands"], "open");
    assert_eq!(view["decision"]["yours"], true);
    let last = view["results"].as_array().unwrap().last().unwrap();
    assert_eq!(last["faction"], "M26");
    assert_eq!(last["action"], "event-shaded");
    assert_eq!(last["articles"][0]["title"], "The Twelve in Havana");
    assert_eq!(
        last["articles"][0]["lines"],
        json!(["Directorio: 2 Underground Guerrillas return to Available Forces."])
    );
    let committed = app.save_bytes();
    // A repeated commit is stale and changes nothing.
    app.request(
        json!({"op":"activate","revision":at,"choice":format!("{at}:{TWO}")}),
        false,
    );
    assert_eq!(app.save_bytes(), committed);
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], *after);
    app.quit();

    // Pointer, from the same open Event: the split is previewed, changed to two
    // Directorio, and Remove commits the changed selection without Back.
    app.save = app.root.join("pointer-commit.json");
    fs::write(&app.save, &opened).unwrap();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], open["observation"]);
    app.activate(HAVANA, at);
    app.activate(DIRECTORIO_PLUS, at);
    app.activate(SYNDICATE_PLUS, at);
    assert_eq!(
        twelve_card(&app.table())["rows"][0]["choice"],
        format!("{at}:{SPLIT}")
    );
    app.activate(SYNDICATE_MINUS, at);
    app.activate(DIRECTORIO_PLUS, at);
    assert_eq!(
        twelve_card(&app.table())["rows"][0]["choice"],
        format!("{at}:{TWO}")
    );
    app.activate("popover:commit", at);
    let mut pointed = app.settled_table();
    if !pointed["table"]["newspaper"]["open"].is_null() {
        pointed = app.key("Escape");
    }
    let by_pointer = &pointed["observation"];
    for field in [
        "revision",
        "spaces",
        "available",
        "standings",
        "the_twelve",
        "owner",
        "eligible",
        "eligibility",
        "choices",
    ] {
        assert_eq!(by_pointer[field], after[field], "{field}");
    }
    app.quit();
}

/// The played board where 26July's Manifesto placement makes Santiago a third space
/// with 4 Guerrillas, prepared through checked decisions of seed 19 (#302).
fn reach_the_twelve_three_way(path: &Path) {
    drop(Session::create_seeded(path, Session::KIDNAP_ROLLS_1).unwrap());
    reach_manifesto_after_two_passes(path);
    let mut session = Session::open(path, None).unwrap();
    for action in [
        "m26:event",
        "manifesto:place:santiago:guerrilla-guerrilla",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:place:havana:guerrilla-guerrilla",
        "manifesto:decline",
        "directorio:rally",
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
        "advance-card",
    ] {
        let seen = session.observe();
        let id = format!("{}:{action}", seen.revision);
        let owner = seen
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(seen.owner, |c| c.owner);
        session.submit(owner, seen.revision, &id).unwrap();
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; The Twelve's side decisions at 4K with held seats"]
fn native_the_twelve_side_decisions_refresh_the_tie_and_resume_the_event() {
    use super::construct::choose_row;
    use super::space_reason::hover;

    const OBSOLETE: &str = "the-twelve:remove:santiago:26july-active-2";
    const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";

    let mut app = available_forces::unlaunched("the-twelve-side-", "issue-302");
    reach_the_twelve_three_way(&app.save);
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"]["current_card"], 20);
    choose_row(&mut app, "event:shaded");
    let open = app.settled_table();
    let at = open["observation"]["revision"].as_u64().unwrap();
    let targets: Vec<&str> = open["observation"]["the_twelve"]["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["space"].as_str().unwrap())
        .collect();
    assert_eq!(targets, ["havana", "santiago", "camaguey-province"]);
    assert_side_rows_below_the_map_line(&open);
    hover(
        &mut app,
        "santiago",
        "selectable",
        Some("Tied for most: 4 · remove 2"),
        "twelve-side-santiago-tied",
    );
    // A selection in Santiago, set aside before the side decision.
    app.activate("space:santiago", at);
    app.activate("popover:group:26july-active:plus", at);
    app.activate("popover:group:26july-active:plus", at);
    let chosen = app.table();
    assert_eq!(
        twelve_card(&chosen)["rows"][0]["choice"],
        format!("{at}:{OBSOLETE}")
    );
    // Design A keeps a three-way tie legible (#301): the count wraps above the quota,
    // and what stays wraps above Back and Remove, each block below the last.
    let card = twelve_card(&chosen);
    assert_eq!(
        card["twelve"]["tied_with"],
        json!(["Havana", "Camagüey Province"])
    );
    // The count is wider than the text area and draws on more than one line (#335).
    // The change of Control is an ON COMMIT item (#362), so what stays names only the
    // remainder.
    assert_twelve_drawn(
        &chosen,
        "twelve-count",
        "4 Guerrillas here  ·  Tied with Havana and Camagüey Province",
        false,
    );
    assert_eq!(card["twelve"]["stays"], "2 26July Underground stay here.");
    assert!(
        twelve_items(card)
            .iter()
            .any(|i| i == "Santiago de Cuba: 26July Control → Government Control"),
        "{:?}",
        twelve_items(card)
    );
    let order = [
        "twelve-title",
        "twelve-count",
        "twelve-quota",
        "twelve-selected",
        "popover-results-label:on-commit",
        "popover-note:0",
        "popover-commit",
    ]
    .map(|part| rally_popover_part(&chosen, part));
    for pair in order.windows(2) {
        assert!(pair[0][3] <= pair[1][1] + 1., "{order:?}");
    }
    let [_, top, _, bottom] = rect_of(&chosen["table"]["popover"]["bounds"]);
    assert!(order[6][3] <= bottom && order[0][1] >= top, "{order:?}");
    app.capture("the-twelve-side-santiago-selection");
    app.key("Escape");

    // 26July returns one of its own Santiago Guerrillas (R 1.4.1).
    choose_row(&mut app, "remove");
    let mode = app.table();
    // Removal mode holds the panel: no map line, and no map choice to commit.
    let parts = mode["table"]["choice_parts"].as_array().unwrap();
    assert!(!parts.iter().any(|p| p["part"] == "twelve-map-line"));
    assert_ne!(
        choice_part(&mode, "choice-commit-label")["text"],
        "Choose a space on the map"
    );
    let revision = app.revision();
    app.activate(&format!("piece:{}", piece("santiago:active")), revision);
    let preview = app.table();
    let text = popover_text(&preview);
    for fact in [
        "This is not the Event's return, which is still owed.",
        "The Event then acts on Havana and Camagüey Province, 4 Guerrillas each: remove 2.",
    ] {
        assert!(text.contains(fact), "{fact}: {text}");
    }
    app.capture("the-twelve-side-removal-preview");
    app.activate("popover:commit", revision);
    choose_row(&mut app, "done-removal");
    let refreshed = app.settled_table();
    let now = refreshed["observation"]["revision"].as_u64().unwrap();
    assert_eq!(refreshed["observation"]["owner"], "M26");
    assert_eq!(refreshed["observation"]["executing"], "M26");
    assert_eq!(
        // Broken by its measured column (#360), so read as one line.
        choice_part(&refreshed, "twelve-map-line")["text"]
            .as_str()
            .unwrap()
            .replace('\n', " "),
        "Havana and Camagüey Province are tied at 4 Guerrillas. Choose one on the map."
    );
    let santiago = refreshed["table"]["map_targets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|target| target["space"] == "santiago")
        .unwrap();
    assert_eq!(santiago["state"], "not-involved");
    hover(
        &mut app,
        "santiago",
        "not-involved",
        Some("3 Guerrillas · fewer than 4"),
        "twelve-side-santiago-dropped",
    );
    assert_side_rows_below_the_map_line(&refreshed);
    app.capture("the-twelve-side-refreshed-tie");
    // The obsolete selection is refused at the table and through the held seat.
    let refreshed_bytes = app.save_bytes();
    let outdated = app.request(
        json!({"op":"activate","revision":at,"choice":format!("{at}:{OBSOLETE}")}),
        false,
    );
    assert_eq!(outdated["status"], "refused", "{outdated}");
    assert!(
        outdated["error"]
            .as_str()
            .unwrap()
            .starts_with("Outdated: the request names revision"),
        "{outdated}"
    );
    // At the current revision the same mix is no longer an offered choice.
    let unknown = app.request(
        json!({"op":"activate","revision":now,"choice":format!("{now}:{OBSOLETE}")}),
        false,
    );
    assert_eq!(unknown["status"], "refused", "{unknown}");
    // The table shows no control for it.
    assert!(
        unknown["error"].as_str().unwrap().ends_with("found 0"),
        "{unknown}"
    );
    assert_eq!(unknown["observation"], refreshed["observation"]);
    assert_eq!(app.save_bytes(), refreshed_bytes);
    let player = app.seat_agent("F2", "26july");
    let government = app.seat_agent("F1", "government");
    let (_, seen) = app.ask(&["observe", &player]);
    assert_eq!(seen["view"]["decision"]["yours"], true);
    let offered: Vec<&str> = seen["view"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert_eq!(
        offered,
        [
            "the-twelve:remove:havana:directorio-underground-2",
            SPLIT,
            "the-twelve:remove:havana:syndicate-underground-2",
            "the-twelve:remove:camaguey-province:directorio-underground-2",
            "transfer",
            "remove",
        ]
    );
    app.decide(
        &player,
        "the-twelve:remove:santiago:26july-active-1",
        "refused",
    );
    assert_eq!(app.save_bytes(), refreshed_bytes);
    assert_eq!(app.revision(), now);

    // A request goes to its giver; only the giver answers, at the current revision.
    app.decide(&player, "transfer", "applied");
    app.decide(&player, "ask:0:2", "applied");
    let asked = app.table();
    assert_eq!(asked["observation"]["owner"], "Government");
    let (_, giver) = app.ask(&["observe", &government]);
    assert_eq!(giver["view"]["decision"]["yours"], true);
    let (_, waiting) = app.ask(&["observe", &player]);
    assert_eq!(waiting["view"]["decision"]["yours"], false);
    assert_eq!(waiting["view"]["decision"]["faction"], "Government");
    app.decide(&player, "authorize:2", "refused");
    let stale = (app.revision() - 1).to_string();
    let (code, refused) = app.ask(&["choose", &government, &stale, &format!("{stale}:decline")]);
    assert_eq!(
        (code, &refused["status"]),
        (1, &json!("refused")),
        "{refused}"
    );
    app.decide(&government, "decline", "applied");
    let declined = app.table();
    assert_eq!(declined["observation"]["owner"], "M26");
    assert_eq!(
        declined["observation"]["resources"],
        refreshed["observation"]["resources"]
    );

    // A request pending across a restart returns to its giver, answered once.
    app.decide(&player, "transfer", "applied");
    app.decide(&player, "ask:3:2", "applied");
    let pending = app.table();
    assert_eq!(pending["observation"]["owner"], "Syndicate");
    app.capture("the-twelve-side-syndicate-giver");
    let saved = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], pending["observation"]);
    assert_eq!(app.save_bytes(), saved);
    let asked_at = app.revision();
    app.choose("authorize:2");
    let funded = app.table();
    assert_eq!(funded["observation"]["owner"], "M26");
    let before = &refreshed["observation"]["resources"];
    let after = &funded["observation"]["resources"];
    assert_eq!(after[3].as_u64().unwrap() + 2, before[3].as_u64().unwrap());
    assert_eq!(after[1].as_u64().unwrap(), before[1].as_u64().unwrap() + 2);
    let funded_bytes = app.save_bytes();
    app.request(
        json!({"op":"activate","revision":asked_at,"choice":format!("{asked_at}:authorize:2")}),
        false,
    );
    assert_eq!(app.save_bytes(), funded_bytes);

    // The human 26July's transfer modal names the Event it executes; Cancel moves nothing.
    choose_row(&mut app, "transfer");
    let selecting = app.table();
    let note = transfer_part(&selecting, "header-note");
    assert_eq!(note, "Open while 26July executes The Twelve  ·  R 1.5.1");
    app.capture("the-twelve-side-transfer-modal");
    app.choose("back");
    assert_eq!(
        app.table()["observation"]["resources"],
        funded["observation"]["resources"]
    );

    // 26July completes the Event from a newly valid space with the full quota.
    let at = app.revision();
    app.activate("space:havana", at);
    app.activate("popover:group:directorio-underground:plus", at);
    app.activate("popover:group:syndicate-underground:plus", at);
    assert_eq!(
        twelve_card(&app.table())["rows"][0]["choice"],
        format!("{at}:{SPLIT}")
    );
    app.activate("popover:commit", at);
    let mut done = app.settled_table();
    if !done["table"]["newspaper"]["open"].is_null() {
        done = app.key("Escape");
    }
    let after = &done["observation"];
    assert_eq!(after["owner"], "Syndicate");
    assert_eq!(after["resources"], funded["observation"]["resources"]);
    assert_eq!(after["transfer"], Value::Null);
    app.capture("the-twelve-side-completed");
    let reports = Session::open(&app.save, None).unwrap().reports();
    let report = reports.last().unwrap();
    assert!(report.complete);
    let articles = serde_json::to_value(&report.articles).unwrap();
    let titles: Vec<&str> = articles
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles.len(), 4, "{articles}");
    assert_eq!(titles[1], "Government gives 26July nothing", "{articles}");
    assert_eq!(
        titles[2], "Syndicate gives 26July 2 Resources",
        "{articles}"
    );
    assert_eq!(titles[3], "The Twelve in Havana", "{articles}");
    assert_eq!(
        articles[0].to_string().matches("Santiago").count(),
        1,
        "{articles}"
    );
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settle()["observation"], *after);
    app.quit();
}

/// 26July's side decision rows start below The Twelve's tie line, however it wraps.
fn assert_side_rows_below_the_map_line(view: &Value) {
    let line = rect_of(&choice_part(view, "twelve-map-line")["bounds"]);
    let transfer = rect_of(&choice_part(view, "option:transfer")["bounds"]);
    let remove = rect_of(&choice_part(view, "option:remove")["bounds"]);
    assert!(line[3] <= transfer[1], "{line:?} {transfer:?}");
    assert!(transfer[3] <= remove[1], "{transfer:?} {remove:?}");
}

/// #399: from card 20's completed Construct with Profit (carrying Cash and a public
/// Proclamation), exercise `card-22.png` (*Raúl*) admission and refusal, advance to
/// card 21 (*Fangio*), compare both card tags and faction-seat facts, inspect both
/// Event texts and why Government acts first, then reopen and reconnect without a
/// repeated advance.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; advance from card 20 Construct to Fangio and inspect Raúl"]
fn native_fangio_opens_from_card_20_construct_with_raul_preview() {
    use super::construct_transfers::published;

    let mut app = available_forces::unlaunched("fangio-advance-", "issue-399");
    let mut session = Session::create_seeded(&app.save, Session::KIDNAP_ROLLS_1).unwrap();
    for action in [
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
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
        "end-construct",
    ] {
        let seen = session.observe();
        session
            .submit(
                seen.owner,
                seen.revision,
                &format!("{}:{action}", seen.revision),
            )
            .unwrap();
        if action == "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1" {
            let at = session.observe().revision;
            session
                .publish_as_human(Faction::M26, at, 20, "Card 20 public proclamation.")
                .unwrap();
        }
    }
    drop(session);

    app.launch_size("3840x2160");
    let finished = app.settle();
    card_piles::assert_piles(&finished, 21, 31, 20, 21);
    let before = finished["observation"].clone();
    assert_card_advance_is_the_only_choice(&before);
    assert_eq!(before["cash_available"], 3);
    // The finished Construct's record names Profit; no Operation is open (#756).
    assert!(before["special_activity"].is_null());
    assert_eq!(
        before["eligibility"]["card_actions"][1]["kind"],
        json!({"OperationWithSpecialActivity":
            {"operation": "Construct", "special_activity": "Profit"}})
    );

    let government = app.seat_agent("F1", "government");
    let directorio = app.seat_agent("F3", "directorio");
    let (_, waiting) = app.ask(&["observe", &government]);
    assert_eq!(waiting["view"]["decision"]["stands"], "card");
    assert_eq!(waiting["view"]["choices"], json!([]));
    assert_eq!(waiting["view"]["proclamations"]["can_publish"], false);

    // Private card 22 (Raúl) admission: missing or altered bytes refuse launch before
    // opening or creating a save, preserving the existing save and its recovery record.
    let saved = app.save_bytes();
    let prior = fs::read(previous_path(&app.save)).unwrap();
    assert_missing_or_changed_face_is_recoverable(&app, &saved, &prior, "card-22.png");

    let revision = before["revision"].as_u64().unwrap();
    commit_advance(&mut app, revision);
    let landed = app.settle();
    card_piles::assert_piles(&landed, 22, 30, 21, 22);
    assert!(landed["table"]["newspaper"]["open"].is_null());

    let after = landed["observation"].clone();
    assert_eq!(after["revision"], revision + 1);
    assert_eq!(after["current_card"], 21);
    assert_eq!(after["preview_card"], 22);
    assert_eq!(after["piles"]["played"], 22);
    assert_eq!(after["piles"]["deck"], 30);
    assert!(after.get("draw_deck").is_none());
    for field in [
        "spaces",
        "available",
        "resources",
        "standings",
        "cash_available",
    ] {
        assert_eq!(after[field], before[field], "{field}");
    }
    // Card 20 transient state is cleared on card 21.
    assert_eq!(after["construct_paid"], json!([]));
    assert!(after["special_activity"].is_null());
    assert!(after["profit"].is_null());
    assert!(after["the_twelve"].is_null());
    assert_eq!(after["eligible"], json!([true, false, true, false]));
    assert_eq!(
        after["eligibility"]["order"],
        json!(["M26", "Syndicate", "Government", "Directorio"])
    );
    assert_eq!(after["eligibility"]["first"], "Government");
    assert_eq!(after["eligibility"]["second"], "Directorio");
    assert_eq!(after["owner"], "Government");

    // Sequence of Play shows printed order with 26July and Syndicate Ineligible and
    // Government 1st / Directorio 2nd.
    let track = &landed["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], false);
    assert_eq!(track["ineligible"], json!(["M26", "Syndicate"]));
    assert_eq!(track["rows"][2]["faction"], "Government");
    assert_eq!(track["rows"][2]["role"], "1st");
    assert_eq!(track["rows"][3]["faction"], "Directorio");
    assert_eq!(track["rows"][3]["role"], "2nd");
    assert_eq!(
        choice_part(&landed, "choice-heading")["text"],
        "Government · Fangio"
    );
    assert!(
        choice_part(&landed, "choice-subtitle")["text"]
            .as_str()
            .unwrap()
            .contains("26July and Syndicate acted on card 20"),
        "{}",
        choice_part(&landed, "choice-subtitle")
    );
    choice_part(&landed, "option:cash-transfer");
    app.capture("fangio-landed");
    card_piles::assert_piles_drawn(&app, "fangio-landed", &landed);

    // Compare both card tags against the rules model and check Raúl's lasting-effect
    // layout clears the hint cleanly.
    app.activate("card:current", revision + 1);
    let current_tag = app.table();
    assert_card_tag_placed(&current_tag, "card:current");
    assert_eq!(
        current_tag["table"]["card"]["shown"]["title"],
        "21 · Fangio"
    );
    assert_eq!(current_tag["table"]["card"]["shown"]["lasting"], "None");
    assert_eq!(
        current_tag["table"]["card"]["shown"]["status"],
        "Event open to Government as 1st Eligible"
    );
    app.capture("fangio-card-tag");
    close_card_tag(&mut app);

    app.activate("card:preview", revision + 1);
    let preview_tag = app.table();
    assert_card_tag_placed(&preview_tag, "card:preview");
    let raul_shown = &preview_tag["table"]["card"]["shown"];
    assert_eq!(raul_shown["title"], "22 · Raúl");
    assert_eq!(raul_shown["rules"], "R 2.3.8 · R 5.2 · R 5.3 · R 5.4");
    let raul_lasting = raul_shown["lasting"].as_str().unwrap();
    assert!(
        raul_lasting.contains("Insurgent Capability")
            && raul_lasting.contains("Government Momentum")
            && raul_lasting.contains("Neither"),
        "{raul_lasting}"
    );
    let card_part = |name: &str| {
        preview_tag["table"]["card"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["part"] == name)
            .unwrap_or_else(|| panic!("missing card part {name}"))
    };
    let rules_bounds = rect_of(&card_part("rules")["bounds"]);
    let hint_bounds = rect_of(&card_part("hint")["bounds"]);
    assert!(
        rules_bounds[3] < hint_bounds[1],
        "Raúl rules {rules_bounds:?} overlaps hint {hint_bounds:?}"
    );
    app.capture("raul-card-tag");
    close_card_tag(&mut app);

    // Inspect both Event texts at the table: each explains the text and why Government
    // acts first despite being 3rd in printed order.
    for (action, words, capture_name) in [
        (
            "event:unshaded",
            "Active Opposition",
            "fangio-event-unshaded",
        ),
        ("event:shaded", "Casinos", "fangio-event-shaded"),
    ] {
        app.activate(&format!("option:{action}"), revision + 1);
        let inspected = app.table();
        let text = tag_text(&inspected["table"]["briefing"]);
        assert!(text.contains(words), "{action}: {text}");
        assert!(
            text.contains("WHY GOVERNMENT IS FIRST")
                && text.contains("26July, Syndicate, Government, Directorio"),
            "{action}: {text}"
        );
        app.capture(capture_name);
    }

    // Compare faction-seat views with card tags and public state.
    let (_, govt_seen) = app.ask(&["observe", &government]);
    let govt_view = &govt_seen["view"];
    assert_eq!(govt_view["decision"]["faction"], "Government");
    assert_eq!(govt_view["state"]["current_card"]["title"], "Fangio");
    assert_eq!(
        govt_view["state"]["current_card"]["words"]["status"],
        current_tag["table"]["card"]["shown"]["status"]
    );
    assert_eq!(govt_view["state"]["preview_card"]["title"], "Raúl");
    assert_eq!(
        govt_view["state"]["preview_card"]["words"]["lasting"],
        raul_shown["lasting"]
    );
    assert_eq!(
        govt_view["state"]["preview_card"]["words"]["rules"],
        raul_shown["rules"]
    );
    assert_eq!(govt_view["state"]["piles"]["played"], 22);
    assert_eq!(govt_view["state"]["piles"]["deck"], 30);
    assert!(govt_view["state"].get("draw_deck").is_none());
    assert_eq!(govt_view["proclamations"]["can_publish"], true);
    assert_eq!(
        govt_view["proclamations"]["published"],
        json!([{"card": 20, "author": "M26", "text": "Card 20 public proclamation."}])
    );
    // 10 Government action options + inspection-only `cash-transfer` (Syndicate Cash carried).
    assert_eq!(govt_view["choices"].as_array().unwrap().len(), 11);
    assert!(
        govt_view["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"].as_str().unwrap().ends_with(":cash-transfer")
                && c["supported"] == false)
    );

    let (_, dr_seen) = app.ask(&["observe", &directorio]);
    assert_eq!(dr_seen["view"]["choices"], json!([]));
    assert_eq!(dr_seen["view"]["state"]["preview_card"]["title"], "Raúl");

    // Repeated or stale advance-card is refused without mutating the save.
    let advanced = app.save_bytes();
    for at in [revision, revision + 1] {
        app.request(
            json!({"op":"activate","revision":at,"choice":format!("{at}:advance-card")}),
            false,
        );
    }
    assert_eq!(app.save_bytes(), advanced);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);

    // Publish a public proclamation on card 21, reopen the same-build save, and
    // reconnect a faction client without a repeated advance.
    let speech = published(
        &mut app,
        &government,
        revision + 1,
        21,
        "Government reviews Fangio.",
    );
    assert_eq!(speech["view"]["proclamations"]["can_publish"], false);
    app.activate("proclamation:return", revision + 1);
    app.quit();

    app.launch_size("3840x2160");
    let reopened = app.settle();
    assert_eq!(reopened["observation"], after);
    assert!(
        reopened["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| !c["id"].as_str().unwrap().ends_with(":advance-card"))
    );
    let reconnected = app.seat_agent("F1", "government");
    let (_, reseen) = app.ask(&["observe", &reconnected]);
    assert_eq!(reseen["view"]["state"]["current_card"]["title"], "Fangio");
    assert_eq!(reseen["view"]["state"]["preview_card"]["title"], "Raúl");
    assert_eq!(reseen["view"]["revision"], revision + 1);
    assert_eq!(
        reseen["view"]["proclamations"]["published"],
        json!([
            {"card": 20, "author": "M26", "text": "Card 20 public proclamation."},
            {"card": 21, "author": "Government", "text": "Government reviews Fangio."}
        ])
    );
    app.quit();
}

/// #400: from card 20's completed Construct with Profit, advance to card 21 (*Fangio*),
/// open unshaded *Fangio*, reopen mid-Event, verify City-only targeting (Provinces and
/// Economic Centers excluded), inspect Havana's popover by pointer and Santiago's
/// one-level remainder popover by keyboard, confirm Havana's shift by keyboard, verify
/// Sequence of Play, Directorio's 2nd Eligible handoff panel, briefings, faction seat,
/// Proclamation, refusals, and reopen/reconnect; then verify a held Government client
/// committing Camagüey City's shift opens a factual Edition for the human player.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; play unshaded Fangio and hand card 21 to Directorio"]
fn native_fangio_unshaded_shifts_a_city_and_hands_play_to_directorio() {
    use super::construct_transfers::published;

    let seed_card_21 = |save: &std::path::Path| {
        let mut session = Session::create_seeded(save, Session::KIDNAP_ROLLS_1).unwrap();
        for action in [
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
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
            "end-construct",
            "advance-card",
        ] {
            let seen = session.observe();
            session
                .submit(
                    seen.owner,
                    seen.revision,
                    &format!("{}:{action}", seen.revision),
                )
                .unwrap();
        }
    };

    let mut app = available_forces::unlaunched("fangio-unshaded-", "issue-400");
    seed_card_21(&app.save);
    app.launch_size("3840x2160");
    let opening = app.settle();
    let opening_rev = opening["observation"]["revision"].as_u64().unwrap();
    assert_eq!(opening["observation"]["current_card"], 21);
    assert_eq!(opening["observation"]["owner"], "Government");
    assert_eq!(opening["observation"]["cash_available"], 3);

    // Open unshaded Fangio by pointer (pin + commit).
    app.activate("option:event:unshaded", opening_rev);
    app.request(
        json!({"op":"activate","revision":opening_rev,"choice":format!("{opening_rev}:event:unshaded")}),
        true,
    );
    let open = app.settle();
    let open_rev = open["observation"]["revision"].as_u64().unwrap();
    assert_eq!(open_rev, opening_rev + 1);
    assert_eq!(
        open["observation"]["spaces"],
        opening["observation"]["spaces"]
    );
    assert_eq!(open["observation"]["executing"], "Government");
    assert_eq!(
        open["observation"]["cards"]["current"]["words"]["status"],
        "Event in progress: Government is executing the unshaded text"
    );

    // Map targets: all 3 Cities selectable; Provinces and ECs excluded.
    let targets = open["table"]["map_targets"].as_array().unwrap();
    let target_state = |id: &str| {
        targets.iter().find(|t| t["space"] == id).unwrap()["state"]
            .as_str()
            .unwrap()
    };
    for city in ["havana", "camaguey-city", "santiago"] {
        assert_eq!(target_state(city), "selectable", "{city}");
    }
    for excluded in [
        "la-habana",
        "oriente",
        "ec-pinar-la-habana",
        "ec-oriente-sierra",
    ] {
        assert_eq!(target_state(excluded), "not-involved", "{excluded}");
    }

    // Same-build reopen while unshaded Fangio is open restores the exact pending Event.
    let open_obs = open["observation"].clone();
    app.quit();
    app.launch_size("3840x2160");
    let reopened_open = app.settle();
    assert_eq!(reopened_open["observation"], open_obs);

    // Check every reachable unshaded Fangio space-tag reason fits strictly on one line
    // inside `reason_bounds` and capture at 3840×2160 (docs/agents/seat.md).
    space_reason::hover(
        &mut app,
        "havana",
        "selectable",
        Some("No 26July · 1 level → Passive Support"),
        "fangio-unshaded-havana-tag",
    );
    space_reason::hover(
        &mut app,
        "santiago",
        "selectable",
        Some("26July · 1 level → Active Opposition"),
        "fangio-unshaded-santiago-tag",
    );
    space_reason::hover(
        &mut app,
        "la-habana",
        "not-involved",
        Some("Province · Fangio shifts a City"),
        "fangio-unshaded-province-tag",
    );
    space_reason::hover(
        &mut app,
        "ec-pinar-la-habana",
        "not-involved",
        Some("Economic Center · not a City"),
        "fangio-unshaded-ec-tag",
    );
    app.point("area:propaganda");

    // Pointer: inspect Havana popover (Pop 6, Active Support -> Passive Support, -6 Total Support).
    app.activate("space:havana", open_rev);
    let havana_pop = app.table();
    assert_eq!(havana_pop["table"]["popover"]["space"], "havana");
    let on_commit = havana_pop["table"]["result_lists"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["kind"] == "on-commit-result")
        .expect("Havana popover ON COMMIT list");
    let items: Vec<&str> = on_commit["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(
        items.contains(&"Havana: Active Support → Passive Support")
            && items.contains(&"Records Event (R 2.3.4)")
            && items.contains(&"Government becomes Ineligible for card 22"),
        "{items:?}"
    );
    app.capture("fangio-unshaded-havana-popover");
    app.request(json!({"op":"key","revision":open_rev,"key":"Escape"}), true);
    app.settle();

    // Keyboard: Tab to Santiago (one-level remainder: Passive Opposition + 26July -> Active Opposition),
    // open its popover with Enter, capture, then close with Escape.
    let press = |app: &mut Native, key: &str, focused: Option<&str>| {
        let rev = app.table()["observation"]["revision"].as_u64().unwrap();
        let mut req = json!({"op":"key","revision":rev,"key":key});
        if let Some(f) = focused {
            req["focused"] = json!(f);
        }
        app.request(req, true);
        app.settle()
    };
    let tab_to = |app: &mut Native, wanted: &str| {
        for _ in 0..30 {
            let seen = press(app, "Tab", None);
            if seen["table"]["choice"]["focus"] == wanted {
                return;
            }
        }
        panic!("Tab did not reach {wanted}");
    };
    tab_to(&mut app, "space:santiago");
    let santiago_pop = press(&mut app, "Enter", Some("space:santiago"));
    assert_eq!(santiago_pop["table"]["popover"]["space"], "santiago");
    let santiago_subtitle = santiago_pop["table"]["popover"]["card"]["subtitle"]
        .as_str()
        .unwrap();
    assert!(
        santiago_subtitle.contains("26July piece present · 1 level")
            && !santiago_subtitle.contains("2 levels"),
        "clamped Santiago subtitle: {santiago_subtitle}"
    );
    let santiago_notes: Vec<&str> = santiago_pop["table"]["popover"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["line_kind"] == "rule-note")
        .filter_map(|p| p["text"].as_str())
        .collect();
    assert!(
        santiago_notes
            .iter()
            .any(|n| n.contains("stopping at Active Opposition")),
        "{santiago_notes:?}"
    );
    app.capture("fangio-unshaded-santiago-popover");
    press(&mut app, "Escape", None);

    // Seat Directorio as an agent and verify wrong-seat & stale submissions are refused
    // without mutating the save.
    let directorio = app.seat_agent("F3", "directorio");
    let open_saved = app.save_bytes();
    let (code, answer) = app.ask(&[
        "choose",
        &directorio,
        &open_rev.to_string(),
        &format!("{open_rev}:fangio:shift:havana"),
    ]);
    assert_ne!(code, 0, "wrong seat Directorio must be refused: {answer}");
    assert_eq!(answer["status"], "refused", "{answer}");
    app.request(
        json!({"op":"activate","revision":opening_rev,"choice":format!("{opening_rev}:event:unshaded")}),
        false,
    );
    assert_eq!(app.save_bytes(), open_saved);

    // Keyboard commit: Tab to Havana, Enter to open popover, Tab to popover:commit, Enter to confirm.
    tab_to(&mut app, "space:havana");
    press(&mut app, "Enter", Some("space:havana"));
    tab_to(&mut app, "popover:commit");
    let handoff = press(&mut app, "Enter", Some("popover:commit"));
    let handoff_rev = handoff["observation"]["revision"].as_u64().unwrap();
    assert_eq!(handoff_rev, open_rev + 1);

    let after = handoff["observation"].clone();
    assert_eq!(after["owner"], "Directorio");
    assert!(after["executing"].is_null());
    assert_eq!(after["eligibility"]["government_box"], "Event");
    assert_eq!(after["cash_available"], 3);
    assert_eq!(
        after["cards"]["current"]["words"]["status"],
        "Event resolved: Government executed the unshaded text"
    );
    let havana_after = after["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "havana")
        .unwrap();
    assert_eq!(havana_after["support"], 1);

    // Sequence of Play: Government no longer holds "1st", Directorio holds "2nd".
    let track = &handoff["table"]["eligibility"]["track"];
    assert!(track["rows"][2]["role"].is_null(), "{track}");
    assert_eq!(track["rows"][3]["faction"], "Directorio");
    assert_eq!(track["rows"][3]["role"], "2nd");

    // Directorio handoff panel shows Havana's shift, standing change, and inspection options.
    assert_eq!(
        choice_part(&handoff, "choice-heading")["text"],
        "Directorio · 2nd Eligible"
    );
    assert!(
        choice_part(&handoff, "fangio-record")["text"]
            .as_str()
            .unwrap()
            .contains("Havana · Active Support → Passive Support"),
        "{}",
        choice_part(&handoff, "fangio-record")
    );
    assert!(
        choice_part(&handoff, "fangio-standing:government")["text"]
            .as_str()
            .unwrap()
            .contains("Government "),
        "{}",
        choice_part(&handoff, "fangio-standing:government")
    );
    app.capture("fangio-unshaded-directorio-handoff");

    // Inspect Directorio's Pass and Operation briefings (neither says WHY GOVERNMENT IS FIRST).
    app.activate("option:directorio:pass", handoff_rev);
    let dr_pass = app.table();
    let pass_text = tag_text(&dr_pass["table"]["briefing"]);
    assert!(
        pass_text.contains("Resource")
            && pass_text.contains("Eligible")
            && !pass_text.contains("WHY GOVERNMENT IS FIRST"),
        "{pass_text}"
    );
    app.capture("fangio-unshaded-directorio-pass");

    app.activate("option:directorio:rally", handoff_rev);
    let dr_rally = app.table();
    // Headed by the option's rule (#508); its words follow without it.
    assert_eq!(dr_rally["table"]["briefing"]["rule"], "R 3.3.1");
    let rally_text = tag_text(&dr_rally["table"]["briefing"]);
    assert!(
        rally_text.contains("Neutral or Passive")
            && !rally_text.contains("WHY GOVERNMENT IS FIRST"),
        "{rally_text}"
    );
    app.capture("fangio-unshaded-directorio-rally");

    app.activate("option:directorio:march", handoff_rev);
    let dr_march = app.table();
    assert_eq!(dr_march["table"]["briefing"]["rule"], "R 3.3.2");
    let march_text = tag_text(&dr_march["table"]["briefing"]);
    assert!(
        march_text.contains("inspection only") && !march_text.contains("WHY GOVERNMENT IS FIRST"),
        "{march_text}"
    );

    // Check Directorio's real held faction seat view.
    let (_, dr_seen) = app.ask(&["observe", &directorio]);
    let dr_view = &dr_seen["view"];
    assert_eq!(dr_view["decision"]["faction"], "Directorio");
    assert_eq!(dr_view["decision"]["stands"], "open");
    assert_eq!(dr_view["decision"]["yours"], true);
    assert_eq!(dr_view["state"]["fangio"]["shift"]["space"], "havana");
    assert_eq!(dr_view["state"]["fangio"]["shift"]["to"], 1);
    assert_eq!(
        dr_view["results"].as_array().unwrap().last().unwrap()["articles"][0]["title"],
        "Fangio in Havana"
    );
    let dr_choices: Vec<&str> = dr_view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert_eq!(
        dr_choices,
        [
            "directorio:pass",
            "directorio:rally",
            "directorio:march",
            "directorio:attack",
            "directorio:terror",
            "directorio:subvert",
            "directorio:ambush",
            "directorio:assassinate",
            "cash-transfer",
        ]
    );

    // Publish a Directorio proclamation on card 21 and verify repeated/stale/wrong-seat
    // submissions are refused without mutating the save.
    let speech = published(
        &mut app,
        &directorio,
        handoff_rev,
        21,
        "Directorio inspects card 21 after Havana shifted.",
    );
    assert_eq!(speech["view"]["proclamations"]["can_publish"], false);
    app.activate("proclamation:return", handoff_rev);
    let handoff_saved = app.save_bytes();
    for (rev, bad) in [
        (open_rev, format!("{open_rev}:fangio:shift:havana")),
        (handoff_rev, format!("{handoff_rev}:fangio:shift:santiago")),
        (handoff_rev, format!("{handoff_rev}:directorio:march")),
    ] {
        let (code, answer) = app.ask(&["choose", &directorio, &rev.to_string(), &bad]);
        assert_ne!(code, 0, "{bad} must be refused: {answer}");
        assert_eq!(answer["status"], "refused", "{bad}: {answer}");
    }
    assert_eq!(app.save_bytes(), handoff_saved);

    // Same-build reopen and reconnect at handoff preserves the single shift, proclamation,
    // and Directorio's real seat brief returned on join.
    app.quit();
    app.launch_size("3840x2160");
    let reopened = app.settle();
    assert_eq!(reopened["observation"], after);
    app.key("F3");
    let (code, joined) = app.ask(&["join", "directorio"]);
    assert_eq!((code, &joined["status"]), (0, &json!("joined")), "{joined}");
    let dr_brief = &joined["brief"];
    assert_eq!(dr_brief["faction"], "Directorio");
    assert_eq!(dr_brief["revision"], handoff_rev);
    assert_eq!(dr_brief["cash"]["available"], 3);
    assert_eq!(dr_brief["cash"]["held"].as_array().unwrap().len(), 1);
    let govt_rival = dr_brief["rivals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["standing"]["faction"] == "Government")
        .unwrap();
    assert_eq!(govt_rival["standing"], after["standings"][0]);
    let dr_again = joined["player"].as_str().unwrap().to_owned();
    let (_, reseen) = app.ask(&["observe", &dr_again]);
    assert_eq!(reseen["view"]["revision"], handoff_rev);
    assert_eq!(reseen["view"]["state"]["fangio"]["shift"]["to"], 1);
    assert_eq!(
        reseen["view"]["proclamations"]["published"],
        json!([{"card": 21, "author": "Directorio", "text": "Directorio inspects card 21 after Havana shifted."}])
    );
    app.quit();

    // Second route: held Government client commits Camagüey City's shift and opens an Edition
    // on the human table.
    let mut seated = available_forces::unlaunched("fangio-unshaded-seat-", "issue-400");
    seed_card_21(&seated.save);
    seated.launch_size("3840x2160");
    let start = seated.settle();
    let r0 = start["observation"]["revision"].as_u64().unwrap();
    let government = seated.seat_agent("F1", "government");
    let (code, answer) = seated.ask(&[
        "choose",
        &government,
        &r0.to_string(),
        &format!("{r0}:event:unshaded"),
    ]);
    assert_eq!(code, 0, "held Government opens unshaded Fangio: {answer}");
    let after_open = seated.settle_for_agents();
    let r1 = after_open["observation"]["revision"].as_u64().unwrap();
    assert_eq!(r1, r0 + 1);
    let (code, answer) = seated.ask(&[
        "choose",
        &government,
        &r1.to_string(),
        &format!("{r1}:fangio:shift:camaguey-city"),
    ]);
    assert_eq!(
        code, 0,
        "held Government commits Camagüey City shift: {answer}"
    );
    let edition = seated.settle_for_agents();
    assert!(
        !edition["table"]["newspaper"]["open"].is_null(),
        "Edition opens for human after held Government completes Fangio"
    );
    assert_eq!(
        edition["table"]["newspaper"]["open"]["report"]["articles"][0]["title"],
        "Fangio in Camagüey City"
    );
    seated.capture("fangio-unshaded-edition");
    seated.quit();
}
