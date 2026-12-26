use super::{faction_seats, *};
use cuba_libre_unfolded::save::Session;
use faction_seats::{SYNDICATE, holding, seat};
use std::fs;
use std::time::{Duration, Instant};
use unfolded_record_replacement::previous_path;

const RETURN: &str = "proclamation:return";

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan"]
fn native_rechecks_a_givers_held_choice_after_reading() {
    for take_back in [false, true] {
        let prefix = if take_back {
            "proclamation-reclaimed-"
        } else {
            "proclamation-held-"
        };
        let mut app = pending_giver(prefix);
        let giver = app.seat_agent(SYNDICATE, "syndicate");
        let before = app.settled_table();
        assert!(holding(&before).is_empty());
        let position = before["observation"].clone();
        assert_eq!(position["resources"], json!([1, 4, 5, 15]));
        let revision = app.revision();
        let revision_arg = revision.to_string();
        let id = format!("{revision}:authorize:2");

        let mut offered = app.player(
            "same-frame-publication",
            &[
                "publish",
                &giver,
                &revision_arg,
                "17",
                "We offer two Resources.",
            ],
        );
        // Observe does not drive a frame. Wait until publication is the first
        // request queued for the table, then let the second client reach the same
        // inbox before running one frame.
        let deadline = Instant::now() + Duration::from_secs(10);
        while app.observe()["pending"] != json!(["faction seats"]) {
            assert!(
                Instant::now() < deadline,
                "publication did not reach the table"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        let mut selected = app.player("same-frame-choice", &["choose", &giver, &revision_arg, &id]);
        std::thread::sleep(Duration::from_millis(200));
        let held = app.request(json!({"op":"advance","steps":1}), true);
        assert_eq!(held["observation"], position);
        assert_eq!(held["table"]["proclamations"]["open"], 1);
        assert_eq!(seat(&held, "Syndicate")["holds_choice"], true);
        assert_eq!(holding(&app.settled_table()), ["a proclamation"]);
        let (code, publication) = app.answered(&mut offered);
        assert_eq!((code, &publication["status"]), (0, &json!("published")));
        let (code, submission) = app.answered(&mut selected);
        assert_eq!((code, &submission["status"]), (0, &json!("held")));
        app.capture("giver-choice-held-by-publication");

        if take_back {
            // Seat custody is still available during reading. Reclaiming it ends
            // the held identity and withdraws its queued authorization.
            app.activate("seat:syndicate:take-back", revision);
            let reclaimed = app.table();
            assert_eq!(reclaimed["table"]["proclamations"]["open"], 1);
            assert_eq!(seat(&reclaimed, "Syndicate")["holds_choice"], false);
            assert_eq!(reclaimed["observation"], position);
            app.key("Escape");
            let restored = app.settled_table();
            assert_eq!(restored["observation"], position);
            assert_eq!(restored["table"]["transfer"]["state"]["shown"], true);
            let (_, ended) = app.ask(&["choose", &giver, &revision_arg, &id]);
            assert_eq!(ended["status"], "closed", "{ended}");
            assert_eq!(app.settled_table()["observation"], position);
            app.capture("reclaimed-giver-choice-still-pending");
        } else {
            // A missing main record makes the shared replacement refuse. The
            // published words and held choice must survive the failed click.
            let saved = app.save_bytes();
            let previous = fs::read(previous_path(&app.save)).unwrap();
            let preserved = app
                .root
                .join("preserved-during-failed-acknowledgement.json");
            fs::rename(&app.save, &preserved).unwrap();
            app.activate(RETURN, revision);
            fs::rename(&preserved, &app.save).unwrap();
            let failed = app.table();
            assert_eq!(failed["observation"], position);
            let reader = &failed["table"]["proclamations"];
            assert_eq!(reader["open"], 1);
            assert_eq!(reader["unread"], 1);
            assert_eq!(reader["documents"][0]["read"], false);
            assert!(reader["save_error"].is_string(), "{reader}");
            assert_eq!(seat(&failed, "Syndicate")["holds_choice"], true);
            assert_eq!(holding(&failed), ["a proclamation"]);
            assert_eq!(app.save_bytes(), saved);
            assert_eq!(fs::read(previous_path(&app.save)).unwrap(), previous);
            app.capture("failed-acknowledgement-keeps-choice-held");

            app.key("Escape");
            let applied = app.settled_table();
            assert!(applied["table"]["proclamations"]["save_error"].is_null());
            assert_eq!(applied["table"]["proclamations"]["unread"], 0);
            assert_eq!(applied["observation"]["revision"], revision + 1);
            assert_eq!(applied["observation"]["resources"], json!([1, 6, 5, 13]));
            assert_eq!(seat(&applied, "Syndicate")["holds_choice"], false);
            let (_, repeated) = app.ask(&["choose", &giver, &revision_arg, &id]);
            assert_eq!(repeated["status"], "refused", "{repeated}");
            assert_eq!(app.settled_table()["observation"], applied["observation"]);
            app.capture("held-authorization-applied-once");
        }
        app.quit();
    }
}

fn pending_giver(prefix: &str) -> NativeRun {
    pending_giver_in(prefix, "issue-231")
}

fn pending_giver_in(prefix: &str, issue: &str) -> NativeRun {
    let mut app = super::available_forces::unlaunched(prefix, issue);
    let mut seed = Session::create_seeded(&app.save, 2).unwrap();
    for action in ["terror", "kidnap", "kidnap:roll", "terror:santiago"] {
        let view = seed.observe();
        seed.submit(
            view.owner,
            view.revision,
            &format!("{}:{action}", view.revision),
        )
        .unwrap();
    }
    drop(seed);

    app.launch_size("3840x2160");
    app.choose("transfer");
    app.choose("ask:3:2");
    app
}
