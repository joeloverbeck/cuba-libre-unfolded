//! #203: agent sessions play handed-over factions at the windowless table, over its socket
//! and with the real client, while the human's side is driven through the development
//! seat. A session runs no model here. Kidnap's die is a 1 (`Session::KIDNAP_ROLLS_1`).
use super::{available_forces::start, *};
use std::{
    process::{Child, Stdio},
    time::{Duration, Instant},
};

/// Handing Government, 26July, Directorio and Syndicate over, and taking them back. The
/// controls on their cards are `seat_controls`'s.
pub(super) const GOVERNMENT: &str = "F1";
pub(super) const M26: &str = "F2";
pub(super) const DIRECTORIO: &str = "F3";
pub(super) const SYNDICATE: &str = "F4";

/// Keys that could be a generator's state or the face-down order.
fn assert_hidden(answer: &Value) {
    let text = answer.to_string();
    for hidden in ["random", "draw_deck", "seed", "played_cards"] {
        assert!(!text.contains(&format!("\"{hidden}")), "{hidden} is told");
    }
}

/// A session's command in progress.
pub(super) struct Asked(pub(super) Child);
impl Drop for Asked {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Asked {
    /// Its exit status and answer, when it has ended.
    pub(super) fn ended(&mut self) -> Option<(i32, Value)> {
        let status = self.0.try_wait().unwrap()?;
        let mut out = String::new();
        std::io::Read::read_to_string(self.0.stdout.as_mut().unwrap(), &mut out).unwrap();
        let answer = serde_json::from_str(&out).unwrap_or(Value::Null);
        assert_hidden(&answer);
        Some((status.code().unwrap_or(-1), answer))
    }
}

impl Native {
    pub(super) fn player_socket(&self) -> PathBuf {
        self.socket.with_file_name("players.sock")
    }
    /// Starts a session's command. `session` stands for its tool's own identifier.
    pub(super) fn player(&self, session: &str, args: &[&str]) -> Asked {
        Asked(
            Command::new(env!("CARGO_BIN_EXE_cuba-player"))
                .arg("--socket")
                .arg(self.player_socket())
                .args(args)
                .env_remove("CLAUDE_CODE_SESSION_ID")
                .env("CODEX_THREAD_ID", session)
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        )
    }
    /// Settles the table after a request of this harness, under the #314 guard: a
    /// settle straight after a settled reply panics (#367). After a session's command,
    /// which the app takes up only while frames run, use [`Native::settle_for_agents`].
    #[track_caller]
    pub(super) fn settle(&mut self) -> Value {
        self.request(json!({"op":"settle"}), true)
    }
    /// Runs the table's frames, in which the app takes up the sessions' commands: an
    /// agent may have acted since the last reply (#314).
    #[track_caller]
    pub(super) fn settle_for_agents(&mut self) -> Value {
        self.again(super::Again::OtherDriver)
    }
    /// The answer to a command, with the table's frames run meanwhile.
    pub(super) fn answered(&mut self, asked: &mut Asked) -> (i32, Value) {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            self.settle_for_agents();
            if let Some(ended) = asked.ended() {
                return ended;
            }
            assert!(Instant::now() < end, "a command was not answered");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    /// The answer to a command given while `pending` keeps the table unsettled, with
    /// `steps` of table time run at once.
    pub(super) fn answered_while(
        &mut self,
        asked: &mut Asked,
        steps: u32,
        pending: &str,
    ) -> (i32, Value) {
        loop {
            let view = self.request(json!({"op":"advance","steps":steps}), true);
            assert!(view["pending"].to_string().contains(pending), "{view}");
            if let Some(ended) = asked.ended() {
                return ended;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    pub(super) fn ask(&mut self, args: &[&str]) -> (i32, Value) {
        let mut asked = self.player(args.get(1).copied().unwrap_or("none"), args);
        self.answered(&mut asked)
    }
    /// Runs frames until the faction's seat waits, as its command asked.
    pub(super) fn until_waiting(&mut self, faction: &str) {
        let end = Instant::now() + Duration::from_secs(30);
        loop {
            let view = self.settle_for_agents();
            if seat(&view, faction)["waits"] == true {
                return;
            }
            assert!(Instant::now() < end, "{faction}'s seat does not wait");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    pub(super) fn key(&mut self, key: &str) -> Value {
        let revision = self.revision();
        self.request(json!({"op":"key","revision":revision,"key":key}), true);
        self.settle()
    }
    pub(super) fn revision(&mut self) -> u64 {
        self.table()["observation"]["revision"].as_u64().unwrap()
    }
    /// Hand a faction over and join as it: the session's identity.
    pub(super) fn seat_agent(&mut self, key: &str, faction: &str) -> String {
        self.key(key);
        let (code, joined) = self.ask(&["join", faction]);
        assert_eq!((code, &joined["status"]), (0, &json!("joined")), "{joined}");
        assert_eq!(joined["brief"]["faction"], joined["view"]["faction"]);
        joined["player"].as_str().unwrap().to_owned()
    }
    /// A session's choice at the present revision.
    pub(super) fn decide(&mut self, player: &str, action: &str, status: &str) -> Value {
        let revision = self.revision().to_string();
        let id = format!("{revision}:{action}");
        let (code, answer) = self.ask(&["choose", player, &revision, &id]);
        assert_eq!(answer["status"], status, "{action}: {answer}");
        assert_eq!(code, i32::from(status == "refused"));
        answer
    }
    /// While an agent's faction decides, no shown control submits anything (#206): none
    /// names a choice, and the panel's, the popover's and the modal's buttons are gone.
    pub(super) fn offers_nothing(&mut self) {
        const ACTING: [&str; 4] = [
            "choice-commit",
            "execution-commit",
            "popover:commit",
            "transfer:primary",
        ];
        let view = self.table();
        let acting: Vec<&Value> = view["table"]["controls"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["choice"] == true || ACTING.contains(&c["name"].as_str().unwrap()))
            .collect();
        assert!(acting.is_empty(), "{acting:?}");
    }
    pub(super) fn save_bytes(&self) -> Vec<u8> {
        std::fs::read(&self.save).unwrap()
    }
}

pub(super) fn seat<'a>(view: &'a Value, faction: &str) -> &'a Value {
    let seats = view["table"]["faction_seats"]["factions"]
        .as_array()
        .unwrap();
    seats.iter().find(|s| s["faction"] == faction).unwrap()
}
pub(super) fn holding(view: &Value) -> Vec<String> {
    serde_json::from_value(view["table"]["faction_seats"]["holding"].clone()).unwrap()
}
/// The decisions in a save.
pub(super) fn decisions(save: &Path) -> Vec<String> {
    let record: Value = serde_json::from_slice(&std::fs::read(save).unwrap()).unwrap();
    serde_json::from_value(record["payload"]["decisions"].clone()).unwrap()
}

/// The save is, byte for byte, what the same decisions by hand write.
pub(super) fn assert_by_hand(save: &Path) {
    use cuba_libre_unfolded::save::Session;
    assert_by_hand_of(save, Session::KIDNAP_ROLLS_1);
}

/// The same of a match created with `seed`.
pub(super) fn assert_by_hand_of(save: &Path, seed: u64) {
    use cuba_libre_unfolded::save::Session;
    let dir = tempfile::tempdir().unwrap();
    let by_hand = dir.path().join("by-hand.json");
    let mut session = Session::create_seeded(&by_hand, seed).unwrap();
    for action in decisions(save) {
        let seen = session.observe();
        let id = format!("{}:{action}", seen.revision);
        let owner = seen.choices.iter().find(|c| c.id == id).unwrap().owner;
        session.submit(owner, seen.revision, &id).unwrap();
    }
    assert_eq!(
        std::fs::read(save).unwrap(),
        std::fs::read(&by_hand).unwrap()
    );
    drop(Session::open(save, None).unwrap());
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan"]
fn native_an_agent_session_plays_a_handed_over_faction() {
    let mut app = start("faction-seats-play-", "issue-203", "1920x1280");
    // Every faction is the human's, and nothing listens.
    let view = app.observe();
    for faction in ["Government", "M26", "Directorio", "Syndicate"] {
        assert_eq!(seat(&view, faction)["state"], "human");
    }
    assert_eq!(view["table"]["faction_seats"]["socket"], Value::Null);
    let mut unheard = app.player("a", &["join", "directorio"]);
    assert_eq!(unheard.0.wait().unwrap().code(), Some(4));

    // Two sessions claim one seat; another faction is the human's.
    let view = app.key(DIRECTORIO);
    assert_eq!(seat(&view, "Directorio")["state"], "awaiting");
    let (code, answer) = app.ask(&["join", "government"]);
    assert_eq!((code, &answer["status"]), (1, &json!("refused")));
    let mut claims = [
        app.player("a", &["join", "directorio"]),
        app.player("b", &["join", "directorio"]),
    ];
    let ends: Vec<(i32, Value)> = claims.iter_mut().map(|c| app.answered(c)).collect();
    let mut codes: Vec<i32> = ends.iter().map(|(code, _)| *code).collect();
    codes.sort_unstable();
    assert_eq!(codes, [0, 1], "{ends:?}");
    let won = ends.iter().position(|(code, _)| *code == 0).unwrap();
    let player = ends[won].1["player"].as_str().unwrap().to_owned();
    // One session, one seat, by its tool's identifier.
    app.key(GOVERNMENT);
    let mut again = app.player(["a", "b"][won], &["join", "government"]);
    let (code, answer) = app.answered(&mut again);
    assert_eq!(code, 1);
    assert!(
        answer["error"]
            .as_str()
            .unwrap()
            .contains("already plays Directorio")
    );
    app.key(GOVERNMENT);
    let view = app.settled_table();
    assert_eq!(seat(&view, "Directorio")["state"], "at-table");
    assert_eq!(seat(&view, "Government")["state"], "human");

    // It waits while the human plays 26July, and is told its decision once.
    let mut waiting = app.player("w", &["wait", &player]);
    app.until_waiting("Directorio");
    for action in ["terror", "kidnap"] {
        app.choose(action);
    }
    app.roll();
    for action in ["terror:santiago", "end-terror"] {
        assert!(waiting.ended().is_none(), "{action} is the human's");
        app.choose(action);
    }
    let (code, told) = app.answered(&mut waiting);
    assert_eq!((code, &told["status"]), (0, &json!("decision")));
    let view = app.settled_table();
    assert_eq!(seat(&view, "Directorio")["state"], "thinking");
    assert_eq!(view["table"]["faction_seats"]["awaits"], "Directorio");
    // After a rolled Kidnap the observation holds the generator's state; no view does.
    assert!(view["observation"]["kidnap"]["random_before"].is_u64());
    let results = &told["view"]["results"];
    assert_eq!(results[0]["articles"][0]["die"], 1);
    assert!(!told.to_string().contains("random_before"));

    // The human may read the options, and submits none by a click or a key.
    let revision = app.revision();
    app.activate("option:event:shaded", revision);
    app.offers_nothing();
    app.capture("an-agent-decides");
    let mut view = app.table();
    while view["table"]["choice"]["focus"] != "seat-strip:take-back" {
        app.request(json!({"op":"key","revision":revision,"key":"Tab"}), true);
        view = app.settle();
    }

    // The pinned briefing holds the session's choice. Putting it away lets it be applied,
    // and the human's focus stays.
    let sent = format!("{revision}:event:unshaded");
    let (code, answer) = app.ask(&["choose", &player, &revision.to_string(), &sent]);
    assert_eq!((code, &answer["status"]), (0, &json!("held")), "{answer}");
    let view = app.settled_table();
    assert_eq!(seat(&view, "Directorio")["holds_choice"], true);
    assert_eq!(holding(&view), ["a pinned or opened briefing"]);
    assert_eq!(view["observation"]["revision"], revision);
    let view = app.key("Escape");
    assert_eq!(view["observation"]["revision"], revision + 1, "{view}");
    assert_eq!(view["table"]["choice"]["focus"], "seat-strip:take-back");
    assert_eq!(decisions(&app.save).last().unwrap(), "event:unshaded");

    // A lost answer costs nothing: the identity gives the whole view again.
    let (_, seen) = app.ask(&["observe", &player]);
    assert_eq!(seen["view"]["revision"], revision + 1);
    assert_eq!(seen["view"]["decision"]["yours"], true);
    // In the second form, a refusal and the next decision are answered at once.
    let at = (revision + 1).to_string();
    let (code, answer) = app.ask(&["choose", &player, &at, &format!("{at}:pass"), "--wait"]);
    assert_eq!((code, &answer["status"]), (1, &json!("refused")));
    let own = format!("{at}:rally:beneficiary:directorio");
    let mut waiting = app.player("w", &["choose", &player, &at, &own, "--wait"]);
    app.until_waiting("Directorio");
    let view = app.settled_table();
    // Directorio has no Base: its Rally completes the Event, and the human turns the card.
    assert_eq!(view["observation"]["choices"][0]["id"], "7:advance-card");
    assert_eq!(view["table"]["faction_seats"]["awaits"], Value::Null);
    assert_eq!(seat(&view, "Directorio")["state"], "at-table");
    // Its edition is put away (#208).
    app.key("Escape");
    let (code, answer) = app.ask(&["choose", &player, "7", "7:advance-card"]);
    assert_eq!((code, &answer["status"]), (1, &json!("refused")));
    // The card is the human's, though the authority names Directorio. A session's choice
    // waits for the card in the air.
    let government = app.seat_agent(GOVERNMENT, "government");
    app.request(
        json!({"op":"activate","revision":7,"choice":"7:advance-card"}),
        true,
    );
    let view = app.observe();
    assert!(
        holding(&view).contains(&"card advance".to_owned()),
        "{view}"
    );
    assert!(view["pending"].to_string().contains("card advance"));
    let mut sent = app.player("g", &["choose", &government, "8", "8:government:assault"]);
    let (_, answer) = app.answered_while(&mut sent, 1, "card advance");
    assert_eq!(answer["status"], "held", "{answer}");
    let view = app.settle();
    assert_eq!(view["observation"]["executing"], "Government");
    let _ = waiting.ended();

    // Save · quit ends every session, and after a relaunch the human plays every faction.
    // An empty Assault cannot finish (#563): Government's agent goes back and Passes,
    // then waits for its next decision.
    let (code, answer) = app.ask(&["choose", &government, "9", "9:back-to-choice"]);
    assert_eq!(
        (code, &answer["status"]),
        (0, &json!("applied")),
        "{answer}"
    );
    let mut waits = app.player(
        "g2",
        &["choose", &government, "10", "10:government:pass", "--wait"],
    );
    app.until_waiting("Government");
    app.key("Escape");
    let revision = app.revision();
    assert_eq!(revision, 11);
    let quit = app.quit_by_request(
        "save-quit",
        json!({"op":"activate","revision":revision,"component":"quit"}),
    );
    assert_eq!(quit["status"], "exited", "{quit}");
    for asked in [&mut waiting, &mut waits] {
        let code = asked.0.wait().unwrap().code();
        let (_, answer) = asked.ended().unwrap();
        assert_eq!(
            (code, &answer["status"]),
            (Some(0), &json!("closed")),
            "{answer}"
        );
    }
    assert!(
        !app.player_socket().exists(),
        "the socket goes with the table"
    );
    assert_by_hand(&app.save);
    let saved = app.save_bytes();
    app.launch_as_is("1920x1280");
    let view = app.observe();
    assert_eq!(view["observation"]["revision"], revision);
    assert_eq!(seat(&view, "Government")["state"], "human");
    // Syndicate's Pass is playable after the reload of Government's decision.
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let (_, seen) = app.ask(&["observe", &syndicate]);
    assert_eq!(seen["view"]["decision"]["stands"], "open");
    assert_eq!(seat(&app.settled_table(), "Syndicate")["state"], "thinking");
    let (code, _) = app.ask(&["observe", &government]);
    assert_eq!(code, 1, "an identity ends with its table");
    assert_eq!(app.save_bytes(), saved);
    app.quit();
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan"]
fn native_closing_the_table_answers_a_queued_player_choice() {
    let mut app = start("queued-player-close-", "issue-224", "1920x1280");
    let player = app.seat_agent(M26, "m26");
    let (code, observed) = app.ask(&["observe", &player]);
    assert_eq!(code, 0, "{observed}");
    assert_eq!(observed["view"]["decision"]["yours"], true, "{observed}");
    let settled = app.settled_table();
    assert_eq!(settled["pending"], json!([]), "{settled}");
    let revision = settled["observation"]["revision"].as_u64().unwrap();
    let choice = format!("{revision}:pass");
    assert!(
        observed["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|offered| offered["id"] == choice && offered["supported"] == true),
        "{observed}"
    );
    let saved = app.save_bytes();
    let mut queued = app.player("m26", &["choose", &player, &revision.to_string(), &choice]);

    // Observe runs no frame. With the settled table otherwise unchanged, this
    // pending reason means the transport has admitted the request.
    let end = Instant::now() + Duration::from_secs(10);
    // The session's request reaches the table from another driver (#314).
    while {
        app.outside(super::Again::OtherDriver);
        app.observe()["pending"] != json!(["faction seats"])
    } {
        assert!(
            Instant::now() < end,
            "the choice did not reach the frame queue"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    // The development seat's quit drops the real table without another frame.
    app.quit();
    let end = Instant::now() + Duration::from_secs(10);
    let (code, answer) = loop {
        if let Some(ended) = queued.ended() {
            break ended;
        }
        assert!(
            Instant::now() < end,
            "the closed socket did not end the command"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["status"], "closed", "{answer}");
    assert_eq!(answer["reason"], "The table closed.", "{answer}");
    assert!(!app.player_socket().exists());
    assert_eq!(app.save_bytes(), saved);
}

/// 26July's choices wait for what moves and for what the human opened, and for nothing
/// its own steps drew.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan"]
fn native_an_agents_choice_waits_for_the_table_and_the_human() {
    let mut app = start("faction-seats-held-", "issue-203", "1920x1280");
    let m26 = app.seat_agent(M26, "26july");
    app.decide(&m26, "terror", "applied");
    let view = app.settled_table();
    assert_eq!(view["table"]["choice"]["pinned"], Value::Null);

    // A space popover, whose rows are read and which has no button for 26July.
    app.activate("space:santiago", 1);
    app.activate("popover:row:kidnap", 1);
    app.offers_nothing();
    app.capture("an-agents-popover");
    app.decide(&m26, "transfer", "held");
    assert_eq!(holding(&app.settled_table()), ["an open popover"]);
    // Looking around holds nothing more and lets nothing through.
    app.request(json!({"op":"key","revision":1,"key":"ArrowLeft"}), true);
    let view = app.settle();
    assert_eq!(view["observation"]["revision"], 1);
    app.activate("space:santiago", 1);
    // Its own transfer is not drawn as the modal, and no key of the human's closes it.
    let view = app.settled_table();
    assert_eq!(view["observation"]["revision"], 2, "{view}");
    assert_eq!(view["table"]["transfer"]["state"]["shown"], false);
    app.offers_nothing();
    assert_eq!(app.key("Escape")["observation"]["revision"], 2);

    // It asks the human's Government, whose modal holds its withdrawal; the human's Wait
    // moves the match on, so that choice is released and not applied.
    app.decide(&m26, "ask:0:3", "applied");
    // The edition that tells the human of it lies over the modal, and is put away (#208).
    let view = app.settled_table();
    assert_eq!(holding(&view), ["the transfer modal", "an edition"]);
    let view = app.key("Escape");
    assert_eq!(view["observation"]["revision"], 3);
    // Going back withdraws; End Terror waits for a resolved space (#563).
    app.decide(&m26, "back-to-choice", "held");
    let view = app.settled_table();
    assert_eq!(holding(&view), ["the transfer modal"]);
    assert_eq!(seat(&view, "M26")["state"], "at-table");
    let view = app.key("Escape");
    assert_eq!(view["observation"]["revision"], 4);
    let (_, seen) = app.ask(&["observe", &m26]);
    assert_eq!(seen["released"][0]["id"], "3:back-to-choice", "{seen}");
    assert_eq!(seen["view"]["decision"]["faction"], "Government");
    // The human opens it again and gives 2 of Government's 6.
    app.choose("reopen");
    app.choose("authorize:2");
    assert_eq!(
        app.table()["observation"]["resources"],
        json!([4, 2, 5, 15])
    );

    // A pinned card tag, and the ribbon's tag.
    let revision = app.revision();
    app.activate("card:preview", revision);
    app.decide(&m26, "kidnap", "held");
    assert_eq!(holding(&app.settled_table()), ["a pinned card tag"]);
    let view = app.key("Escape");
    assert_eq!(view["observation"]["kidnap_open"], true, "{view}");
    // Its own Kidnap step pins nothing of the human's.
    assert_eq!(view["table"]["choice"]["pinned"], Value::Null);
    // Until the human pins its row to read it: then the choice waits, and goes on once
    // the tag is put away.
    let revision = app.revision();
    app.activate("step:kidnap", revision);
    app.decide(&m26, "kidnap:cancel", "held");
    let view = app.settled_table();
    assert_eq!(holding(&view), ["a pinned or opened briefing"]);
    assert_eq!(view["table"]["choice"]["pinned"], "kidnap");
    let view = app.key("Escape");
    assert_eq!(view["observation"]["kidnap_open"], false, "{view}");
    // Two choices that reach one frame: the second waits for what the first changed.
    let at = app.revision();
    let mut pair = [(at, "kidnap"), (at + 1, "kidnap:cancel")].map(|(at, action)| {
        let sent = app.player(
            "p",
            &["choose", &m26, &at.to_string(), &format!("{at}:{action}")],
        );
        std::thread::sleep(Duration::from_millis(300));
        sent
    });
    app.request(json!({"op":"advance","steps":1}), true);
    let [first, second] = pair.each_mut().map(|sent| app.answered(sent).1);
    assert_eq!(
        (&first["status"], &second["status"]),
        (&json!("applied"), &json!("held")),
        "{second}"
    );
    let revision = app.settled_table()["observation"]["revision"]
        .as_u64()
        .unwrap();
    assert_eq!(revision, at + 2);
    app.activate("briefing-ribbon", revision);
    app.decide(&m26, "kidnap", "held");
    assert_eq!(
        holding(&app.settled_table()),
        ["a pinned or opened briefing"]
    );
    app.activate("briefing-ribbon", revision);
    assert_eq!(app.settled_table()["observation"]["kidnap_open"], true);

    // A hover that dwells holds nothing, over a map the human just zoomed.
    let revision = app.revision();
    app.point("space:las-villas");
    app.request(
        json!({"op":"scroll","revision":revision,"component":"space:las-villas","y":6}),
        true,
    );
    app.point("area:standings");
    let pointed = json!({"op":"point","revision":revision,"component":"space:las-villas"});
    app.request(pointed, true);
    let cancel = format!("{revision}:kidnap:cancel");
    let mut sent = app.player("c", &["choose", &m26, &revision.to_string(), &cancel]);
    let (_, answer) = app.answered_while(&mut sent, 1, "hover dwell");
    assert_eq!(answer["status"], "applied", "{answer}");
    app.settle();
    app.decide(&m26, "kidnap", "applied");

    let revision = app.revision();
    let roll = format!("{revision}:kidnap:roll");
    let mut rolled = app.player("r", &["choose", &m26, &revision.to_string(), &roll]);
    // One frame at a time, so the die is seen in the air.
    let view = loop {
        let view = app.request(json!({"op":"advance","steps":1}), true);
        if view["observation"]["revision"] == revision + 1 {
            break view;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(
        view["table"]["die"]["landed"], false,
        "{}",
        view["table"]["die"]
    );
    while rolled.ended().is_none() {
        std::thread::sleep(Duration::from_millis(20));
    }
    // The next choice waits for the die to land and to show its result.
    let at = revision + 1;
    let terror = format!("{at}:terror:santiago");
    let mut next = app.player("n", &["choose", &m26, &at.to_string(), &terror]);
    let mut seen = vec![];
    let view = loop {
        let view = app.request(json!({"op":"advance","steps":6}), true);
        if view["observation"]["revision"] == at + 1 {
            break view;
        }
        seen.push((
            view["table"]["die"]["landed"].clone(),
            holding(&view),
            view["table"]["die"]["seek"].clone(),
        ));
        std::thread::sleep(Duration::from_millis(5));
    };
    let (_, answer) = app.answered(&mut next);
    assert_eq!(answer["status"], "held", "{answer}");
    let moving = seen
        .iter()
        .filter(|s| s.1.contains(&"Kidnap die landing".into()));
    let shown: Vec<_> = seen.iter().filter(|s| s.1 == ["Kidnap result"]).collect();
    assert!(moving.count() > 2, "{seen:?}");
    // Two seconds, in steps of a tenth.
    assert!((19..=21).contains(&shown.len()), "{} {seen:?}", shown.len());
    assert!(shown.iter().all(|s| s.0 == true), "{shown:?}");
    assert!(view["table"]["die"].is_null(), "{}", view["table"]["die"]);
    // Continue closes the result at once.
    assert_by_hand(&app.save);
    app.quit();
}

/// The seat goes back to the human before a choice, with the session waiting, with one
/// held, and with a card or a die in the air.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan"]
fn native_the_human_takes_a_seat_back_at_any_time() {
    let mut app = start("faction-seats-back-", "issue-203", "1920x1280");
    // Waiting, before a choice.
    let m26 = app.seat_agent(M26, "26july");
    let (_, told) = app.ask(&["wait", &m26]);
    assert_eq!(told["status"], "decision");
    let (_, again) = app.ask(&["observe", &m26]);
    assert_eq!(again["status"], "observed");
    let (code, answer) = app.ask(&["wait", &m26]);
    assert_eq!(
        (code, &answer["status"]),
        (1, &json!("refused")),
        "told once"
    );
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let mut waiting = app.player("s", &["wait", &syndicate]);
    app.until_waiting("Syndicate");
    let view = app.key(SYNDICATE);
    assert_eq!(seat(&view, "Syndicate")["state"], "human");
    let (_, told) = app.answered(&mut waiting);
    assert_eq!(told["status"], "closed", "{told}");
    let reason = told["reason"].as_str().unwrap();
    assert!(reason.contains("The human plays Syndicate now"), "{told}");

    // A held choice is not applied.
    app.decide(&m26, "terror", "applied");
    app.activate("space:santiago", 1);
    app.decide(&m26, "kidnap", "held");
    let view = app.key(M26);
    assert_eq!(seat(&view, "M26")["state"], "human");
    app.activate("space:santiago", 1);
    assert_eq!(app.settled_table()["observation"]["revision"], 1);
    let (_, answer) = app.ask(&["observe", &m26]);
    assert_eq!(answer["status"], "closed");
    assert!(
        answer["reason"]
            .as_str()
            .unwrap()
            .contains("was not applied")
    );
    // The human plays it again.
    app.choose("kidnap");
    assert_eq!(app.table()["observation"]["kidnap_open"], true);

    // A seat nobody holds waits, and the human's input does nothing for it. With the die
    // in the air it is still the human's to take back.
    app.key(M26);
    let revision = app.revision();
    app.offers_nothing();
    assert_eq!(seat(&app.settled_table(), "M26")["state"], "awaiting");
    app.key(M26);
    let roll = format!("{revision}:kidnap:roll");
    app.request(
        json!({"op":"activate","revision":revision,"choice":roll}),
        true,
    );
    app.request(json!({"op":"key","revision":revision + 1,"key":M26}), true);
    let view = app.observe();
    assert_eq!(seat(&view, "M26")["state"], "awaiting");
    assert_eq!(view["table"]["die"]["landed"], false);
    app.request(json!({"op":"key","revision":revision + 1,"key":M26}), true);
    assert_eq!(seat(&app.observe(), "M26")["state"], "human");
    app.settle();

    // The landed die's result holds an agent's choice for a while, which settling runs.
    let m26 = app.seat_agent(M26, "26july");
    app.decide(&m26, "terror:santiago", "held");
    let view = app.settled_table();
    assert_eq!(view["observation"]["revision"], revision + 2, "{view}");
    app.key(M26);

    // A session whose command died keeps its seat, and its next wait is told.
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let mut dead = app.player("d", &["wait", &directorio]);
    app.until_waiting("Directorio");
    dead.0.kill().unwrap();
    dead.0.wait().unwrap();
    let end = Instant::now() + Duration::from_secs(10);
    while seat(&app.settle_for_agents(), "Directorio")["waits"] == true {
        assert!(Instant::now() < end, "a dead client's wait is held");
    }
    app.choose("end-terror");
    assert_eq!(seat(&app.table(), "Directorio")["state"], "thinking");
    let (_, told) = app.ask(&["wait", &directorio]);
    assert_eq!(told["status"], "decision");
    assert_by_hand(&app.save);

    // The development seat keeps the table running for it with the shared loop.
    // Read its initial settled line before sending choices so the test does not race
    // with the first observation.
    let mut kept = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
        .args(["seat-wait", app.socket.to_str().unwrap(), "--timeout", "60"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    app.outside(super::Again::OtherDriver);
    let mut stdout = std::io::BufReader::new(kept.stdout.take().unwrap());
    let mut printed = String::new();
    let bytes = std::io::BufRead::read_line(&mut stdout, &mut printed).unwrap();
    assert!(
        bytes > 0,
        "seat-wait exited before its initial settled line: {:?}",
        kept.wait().unwrap()
    );
    let first: Value = serde_json::from_str(&printed)
        .unwrap_or_else(|error| panic!("invalid initial seat-wait line {printed:?}: {error}"));
    assert_eq!(first["awaits"], "Directorio", "{printed}");
    for choice in ["event:shaded", "resolve-shaded"] {
        let at = decisions(&app.save).len().to_string();
        let mut asked = app.player(
            "k",
            &["choose", &directorio, &at, &format!("{at}:{choice}")],
        );
        let end = Instant::now() + Duration::from_secs(30);
        let (_, answer) = loop {
            if let Some(ended) = asked.ended() {
                break ended;
            }
            assert!(Instant::now() < end, "the table does not run");
            std::thread::sleep(Duration::from_millis(50));
        };
        assert!(["applied", "held"].contains(&answer["status"].as_str().unwrap()));
        while !decisions(&app.save).contains(&choice.to_owned()) {
            assert!(Instant::now() < end, "{choice} is not applied");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    // Only the card is left, which is the human's: the loop returns.
    std::io::Read::read_to_string(&mut stdout, &mut printed).unwrap();
    let status = kept.wait().unwrap();
    assert!(status.success(), "seat-wait exited {status}: {printed}");
    let last: Value = serde_json::from_str(printed.lines().last().unwrap()).unwrap();
    assert_eq!(last["awaits"], Value::Null, "{printed}");
    assert!(printed.contains("\"awaits\":\"Directorio\""), "{printed}");
    app.quit();
}

/// #501: card 17 (Alberto Bayo) Pass succession through the development seat and real
/// faction sockets (`cuba-player`) at 3840×2160.
///
/// Exercises:
/// 1. Opening all-four-Pass succession (26July human -> Directorio, Government, Syndicate
///    via real faction sockets), verifying each wake, legal options, brief/table/Edition
///    attribution, Resources (6,0,5,15 -> 9,1,6,16), all-Eligible Pact settlement without an
///    Event offering only the human's advance (#545), same-build reopen after a Pass and at
///    settlement, and wrong-seat / stale / repeated refusals without mutating state or save.
/// 2. 2nd Eligible Pass succession after 26July Terror + Kidnap (Directorio human ->
///    Government real socket -> Syndicate wakes as 2nd Eligible with Pass, Limited Operation
///    and Event legal).
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained card 17 Pass captures"]
fn native_card_17_passes_wake_faction_seats_reopen_and_settle_at_4k() {
    let mut app = available_forces::unlaunched("card-17-passes-", "issue-501");
    app.launch_size("3840x2160");

    // Part A: opening all-four-Pass succession.
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let government = app.seat_agent(GOVERNMENT, "government");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let mut dir_wait = app.player("dir-wait", &["wait", &directorio]);
    app.until_waiting("Directorio");

    // 1. Human 26July Passes via development seat.
    app.choose("pass");
    let after_m26 = app.table();
    assert_eq!(after_m26["observation"]["revision"], 1);
    assert_eq!(after_m26["observation"]["resources"], json!([6, 1, 5, 15]));
    assert_eq!(after_m26["observation"]["owner"], "Directorio");
    assert_eq!(
        after_m26["observation"]["eligibility"]["first"],
        "Directorio"
    );
    assert_eq!(
        after_m26["observation"]["eligibility"]["second"],
        "Government"
    );
    assert_eq!(after_m26["observation"]["eligibility"]["m26_box"], "Pass");
    assert_eq!(
        after_m26["observation"]["passed"],
        json!([false, true, false, false])
    );

    // Directorio wakes with its true 1st Eligible options and factual record of 26July's Pass.
    let (code, dir_woke) = app.answered(&mut dir_wait);
    assert_eq!(
        (code, &dir_woke["status"]),
        (0, &json!("decision")),
        "{dir_woke}"
    );
    assert_eq!(dir_woke["view"]["decision"]["faction"], "Directorio");
    assert_eq!(dir_woke["view"]["decision"]["stands"], "open");
    let dir_choices: Vec<(&str, bool)> = dir_woke["view"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["id"].as_str().unwrap(), c["supported"].as_bool().unwrap()))
        .collect();
    assert!(
        dir_choices.contains(&("1:directorio:pass", true)),
        "{dir_choices:?}"
    );
    assert!(
        dir_choices.contains(&("1:event:unshaded", true)),
        "{dir_choices:?}"
    );
    assert!(
        dir_choices.contains(&("1:event:shaded", true)),
        "{dir_choices:?}"
    );
    assert!(
        dir_choices.contains(&("1:directorio:rally", true)),
        "{dir_choices:?}"
    );
    assert!(
        dir_woke["view"]["results"]
            .to_string()
            .contains("26July Passes"),
        "{dir_woke}"
    );
    assert_eq!(
        dir_woke["view"]["state"]["eligibility"]["card_actions"],
        json!([{"faction": "M26", "kind": {"Pass": {"from": 0, "to": 1}}}])
    );

    // Wrong-seat, stale-revision, and unsupported submissions are refused without mutation.
    let saved_at_1 = app.save_bytes();
    app.decide(&government, "directorio:pass", "refused");
    app.decide(&syndicate, "syndicate:pass", "refused");
    let (stale_code, stale_ans) = app.ask(&["choose", &directorio, "0", "0:directorio:pass"]);
    assert_eq!((stale_code, &stale_ans["status"]), (1, &json!("refused")));
    // Terror may be opened; Assassinate is refused at the opening menu.
    assert!(
        dir_choices.contains(&("1:directorio:terror", true))
            && dir_choices.contains(&("1:directorio:assassinate", false)),
        "{dir_choices:?}"
    );
    app.decide(&directorio, "directorio:assassinate", "refused");
    assert_eq!(app.table()["observation"], after_m26["observation"]);
    assert_eq!(app.save_bytes(), saved_at_1);

    // Reopen on the same build after 26July's Pass without repeating Pass income.
    app.capture("after-m26-pass");
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], after_m26["observation"]);
    assert_eq!(app.save_bytes(), saved_at_1);

    // Re-seat Directorio, Government, and Syndicate; verify Directorio's join brief reflects 26July's Pass.
    app.key(DIRECTORIO);
    let (code, dir_joined) = app.ask(&["join", "directorio"]);
    assert_eq!((code, &dir_joined["status"]), (0, &json!("joined")));
    assert_eq!(dir_joined["brief"]["revision"], 1);
    assert_eq!(
        dir_joined["view"]["state"]["resources"],
        json!([6, 1, 5, 15])
    );
    let directorio = dir_joined["player"].as_str().unwrap().to_owned();
    let government = app.seat_agent(GOVERNMENT, "government");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");

    // 2. Directorio Passes through its real faction socket; Government wakes as 1st Eligible.
    let mut gov_wait = app.player("gov-wait", &["wait", &government]);
    app.until_waiting("Government");
    app.decide(&directorio, "directorio:pass", "applied");
    let dir_ed = app.settle_for_agents();
    assert_eq!(dir_ed["observation"]["revision"], 2);
    assert_eq!(dir_ed["observation"]["resources"], json!([6, 1, 6, 15]));
    assert_eq!(dir_ed["observation"]["owner"], "Government");
    let dir_report = &dir_ed["table"]["newspaper"]["open"]["report"];
    assert_eq!(dir_report["headline"], "Directorio Passes", "{dir_report}");
    assert_eq!(
        dir_report["summary"], "Directorio receives 1 Resource, 5 → 6.",
        "{dir_report}"
    );
    app.activate("edition", 2);

    let (code, gov_woke) = app.answered(&mut gov_wait);
    assert_eq!(
        (code, &gov_woke["status"]),
        (0, &json!("decision")),
        "{gov_woke}"
    );
    assert_eq!(gov_woke["view"]["decision"]["faction"], "Government");
    assert_eq!(gov_woke["view"]["state"]["resources"], json!([6, 1, 6, 15]));
    assert!(
        gov_woke["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "2:government:pass" && c["supported"] == true),
        "{gov_woke}"
    );
    assert!(
        gov_woke["view"]["results"]
            .to_string()
            .contains("Directorio Passes"),
        "{gov_woke}"
    );

    // 3. Government Passes through its real faction socket (+3 Resources: 6 -> 9); Syndicate wakes.
    let mut syn_wait = app.player("syn-wait", &["wait", &syndicate]);
    app.until_waiting("Syndicate");
    app.decide(&government, "government:pass", "applied");
    let gov_ed = app.settle_for_agents();
    assert_eq!(gov_ed["observation"]["revision"], 3);
    assert_eq!(gov_ed["observation"]["resources"], json!([9, 1, 6, 15]));
    assert_eq!(gov_ed["observation"]["owner"], "Syndicate");
    let gov_report = &gov_ed["table"]["newspaper"]["open"]["report"];
    assert_eq!(gov_report["headline"], "Government Passes", "{gov_report}");
    assert_eq!(
        gov_report["summary"], "Government receives 3 Resources, 6 → 9.",
        "{gov_report}"
    );
    app.activate("edition", 3);

    let (code, syn_woke) = app.answered(&mut syn_wait);
    assert_eq!(
        (code, &syn_woke["status"]),
        (0, &json!("decision")),
        "{syn_woke}"
    );
    assert_eq!(syn_woke["view"]["decision"]["faction"], "Syndicate");
    assert_eq!(syn_woke["view"]["state"]["resources"], json!([9, 1, 6, 15]));
    assert!(
        syn_woke["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "3:syndicate:pass" && c["supported"] == true),
        "{syn_woke}"
    );

    // 4. Syndicate Passes through its real faction socket; card 17 settles once without an Event.
    app.decide(&syndicate, "syndicate:pass", "applied");
    let syn_ed = app.settle_for_agents();
    assert_eq!(syn_ed["observation"]["revision"], 4);
    assert_eq!(syn_ed["observation"]["current_card"], 17);
    assert_eq!(syn_ed["observation"]["resources"], json!([9, 1, 6, 16]));
    assert_only_advance(&syn_ed["observation"]);
    assert_eq!(
        syn_ed["observation"]["cards"]["current"]["status"],
        "Unexecuted"
    );
    let syn_report = &syn_ed["table"]["newspaper"]["open"]["report"];
    assert_eq!(syn_report["headline"], "Syndicate Passes", "{syn_report}");
    assert_eq!(
        syn_report["summary"], "Syndicate receives 1 Resource, 15 → 16.",
        "{syn_report}"
    );
    assert!(
        syn_report
            .to_string()
            .contains("All four factions are Eligible for card 18."),
        "{syn_report}"
    );
    app.capture("all-four-pass-edition");
    let settled = app.activate("edition", 4);
    assert!(settled["table"]["newspaper"]["open"].is_null());
    assert_eq!(
        settled["observation"]["cards"]["preview"]["order"],
        json!(["M26", "Directorio", "Government", "Syndicate"])
    );
    assert_eq!(
        settled["observation"]["eligible"],
        json!([true, true, true, true])
    );
    assert!(
        settled["observation"]["eligibility"]["next_card"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["eligible"] == true && f["reason"] == "Passed")
    );
    assert_eq!(
        settled["observation"]["eligibility"]["card_actions"],
        json!([
            {"faction": "M26", "kind": {"Pass": {"from": 0, "to": 1}}},
            {"faction": "Directorio", "kind": {"Pass": {"from": 5, "to": 6}}},
            {"faction": "Government", "kind": {"Pass": {"from": 6, "to": 9}}},
            {"faction": "Syndicate", "kind": {"Pass": {"from": 15, "to": 16}}},
        ])
    );

    // The settled card waits for the human's advance (#545); repeated, advance and
    // wrong-seat submissions from faction seats are refused.
    let (obs_code, syn_obs) = app.ask(&["observe", &syndicate]);
    assert_eq!((obs_code, &syn_obs["status"]), (0, &json!("observed")));
    assert_eq!(syn_obs["view"]["decision"]["stands"], "card");
    assert_eq!(syn_obs["view"]["decision"]["yours"], false);
    assert_eq!(syn_obs["view"]["proclamations"]["can_publish"], false);

    let saved_settled = app.save_bytes();
    app.decide(&syndicate, "syndicate:pass", "refused");
    app.decide(&syndicate, "advance-card", "refused");
    app.decide(&directorio, "directorio:pass", "refused");
    let (rep_code, rep_ans) = app.ask(&["choose", &syndicate, "3", "3:syndicate:pass"]);
    assert_eq!((rep_code, &rep_ans["status"]), (1, &json!("refused")));
    assert_eq!(app.table()["observation"], settled["observation"]);
    assert_eq!(app.save_bytes(), saved_settled);

    // Reopen at settlement on the same build without duplicating Pass income or settlement.
    app.capture("all-four-pass-settled");
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], settled["observation"]);
    assert_eq!(app.save_bytes(), saved_settled);
    app.capture("all-four-pass-reopened");
    app.quit();

    // Part B: 2nd Eligible Pass succession after Terror with Kidnap (Directorio -> Government -> Syndicate).
    app.save = app.root.join("second-eligible.json");
    {
        let mut session = cuba_libre_unfolded::save::Session::create_seeded(&app.save, 5).unwrap();
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
        ] {
            let view = session.observe();
            let id = format!("{}:{action}", view.revision);
            session.submit(view.owner, view.revision, &id).unwrap();
        }
    }
    app.launch_size("3840x2160");
    let government = app.seat_agent(GOVERNMENT, "government");
    let syndicate = app.seat_agent(SYNDICATE, "syndicate");
    let mut gov_wait = app.player("gov-wait-2", &["wait", &government]);
    app.until_waiting("Government");

    // Human Directorio Passes as 2nd Eligible via development seat.
    app.activate("option:directorio:pass", 5);
    app.choose("directorio:pass");
    let (code, gov_woke) = app.answered(&mut gov_wait);
    assert_eq!(
        (code, &gov_woke["status"]),
        (0, &json!("decision")),
        "{gov_woke}"
    );
    assert_eq!(gov_woke["view"]["decision"]["faction"], "Government");
    assert_eq!(gov_woke["view"]["state"]["next"]["role"], "2nd Eligible");
    assert_eq!(
        gov_woke["view"]["state"]["next"]["options"],
        json!(["Pass", "Limited Operation", "Event"])
    );
    let gov_choices: Vec<(&str, bool)> = gov_woke["view"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["id"].as_str().unwrap(), c["supported"].as_bool().unwrap()))
        .collect();
    assert_eq!(
        gov_choices,
        [
            ("6:government:pass", true),
            ("6:event:unshaded", true),
            ("6:event:shaded", true),
            ("6:government:train", true),
            ("6:government:garrison", true),
            ("6:government:sweep", true),
            ("6:government:assault", true),
        ]
    );

    // Government Passes through its real faction socket (+3 Resources: 3 -> 6); Syndicate wakes as 2nd Eligible.
    let mut syn_wait = app.player("syn-wait-2", &["wait", &syndicate]);
    app.until_waiting("Syndicate");
    app.decide(&government, "government:pass", "applied");
    let gov_ed = app.settle_for_agents();
    assert_eq!(gov_ed["observation"]["resources"], json!([6, 2, 6, 15]));
    assert_eq!(gov_ed["observation"]["owner"], "Syndicate");
    let gov_report = &gov_ed["table"]["newspaper"]["open"]["report"];
    assert_eq!(gov_report["headline"], "Government Passes", "{gov_report}");
    assert_eq!(
        gov_report["summary"], "Government receives 3 Resources, 3 → 6.",
        "{gov_report}"
    );
    app.activate("edition", 7);

    let (code, syn_woke) = app.answered(&mut syn_wait);
    assert_eq!(
        (code, &syn_woke["status"]),
        (0, &json!("decision")),
        "{syn_woke}"
    );
    assert_eq!(syn_woke["view"]["decision"]["faction"], "Syndicate");
    assert_eq!(syn_woke["view"]["state"]["next"]["role"], "2nd Eligible");
    assert_eq!(
        syn_woke["view"]["state"]["next"]["options"],
        json!(["Pass", "Limited Operation", "Event"])
    );
    let syn_choices: Vec<(&str, bool)> = syn_woke["view"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["id"].as_str().unwrap(), c["supported"].as_bool().unwrap()))
        .collect();
    assert_eq!(
        syn_choices,
        [
            ("7:syndicate:pass", true),
            ("7:event:unshaded", true),
            ("7:event:shaded", true),
            // Limited Rally, playable on card 17 since #556.
            ("7:syndicate:limited-rally", true),
            ("7:syndicate:march", false),
            ("7:syndicate:terror", false),
            // Limited Construct, playable on card 17 since #525.
            ("7:syndicate:limited-operation", true),
        ]
    );
    app.capture("second-eligible-syndicate-handoff");
    app.quit();
}

/// #503: Shaded *Alberto Bayo* Event across 1st- and 2nd-Eligible factions through the
/// development seat and real faction sockets (`cuba-player`) at 3840×2160.
///
/// Exercises:
/// 1. Part A (`26July Pass -> Directorio Pass -> Government shaded -> Syndicate Pass`):
///    Government wakes on its real faction socket, chooses shaded Event, reopens pending
///    on the same build without mutation, resolves shaded (flipping 2 Underground 26July
///    Guerrillas in Santiago de Cuba and 1 in Oriente in place), emits a factual Edition
///    attributed to Government, hands Syndicate 2nd Eligible (no second Event), refuses
///    stale/wrong-seat/illegal second-Event submissions, settles on Syndicate Pass with
///    Directorio and Syndicate Eligible for Pact and 26July Ineligible (`EventMakesIneligible`)
///    despite its Pass, offers only the human's `advance-card`, and reopens settled
///    without duplicating flips or Eligibility adjustment.
/// 2. Part B (`Terror with Kidnap -> Directorio Pass -> Government Pass -> Syndicate shaded`):
///    Syndicate plays shaded as replacement 2nd Eligible, verifies Event and piece-management
///    briefings (`R 5.1, 5.2` / `R 1.4.1, 1.4.5`, not Construct), exercises Syndicate Casino
///    management (`close-casino:havana:open-casino:1` via piece management, confirming
///    Available Casinos stay at 7 while Havana's open Casino closes in place), resolves
///    shaded settling card 17 once, verifies the 4-row refined C Sequence of Play Panel 3
///    (`392 × 573` px at 3840×2160 matching `art/atlas/card-action-record/mixed-actions.png`),
///    and reopens settled on the same build.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained card 17 shaded captures"]
fn native_card_17_shaded_routes_sockets_casino_management_and_panel3_at_4k() {
    let mut app = available_forces::unlaunched("card-17-shaded-", "issue-503");
    app.launch_size("3840x2160");

    // Part A: 26July Pass -> Directorio Pass -> Government shaded (real socket) -> Syndicate Pass.
    let government = app.seat_agent(GOVERNMENT, "government");
    let mut gov_wait = app.player("gov-wait", &["wait", &government]);
    app.until_waiting("Government");

    app.choose("pass");
    app.activate("option:directorio:pass", 1);
    app.choose("directorio:pass");

    let (code, gov_woke) = app.answered(&mut gov_wait);
    assert_eq!(
        (code, &gov_woke["status"]),
        (0, &json!("decision")),
        "{gov_woke}"
    );
    assert_eq!(gov_woke["view"]["decision"]["faction"], "Government");
    assert!(
        gov_woke["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "2:event:shaded" && c["supported"] == true),
        "{gov_woke}"
    );

    // Government chooses shaded Event through its real faction socket.
    app.decide(&government, "event:shaded", "applied");
    let open = app.settle_for_agents();
    assert_eq!(open["observation"]["revision"], 3);
    assert_eq!(open["observation"]["owner"], "Government");
    assert_eq!(open["observation"]["executing"], "Government");
    assert_eq!(open["observation"]["event_executor"], "Government");
    assert_eq!(
        choice_part(&open, "choice-heading")["text"],
        "Government · Shaded Event"
    );
    assert!(
        choice_part(&open, "choice-subtitle")["text"]
            .as_str()
            .unwrap()
            .contains("Alberto Bayo · Government executes (R 5.2)"),
        "{}",
        choice_part(&open, "choice-subtitle")
    );
    app.capture("gov-shaded-pending-4k");

    // Reopen pending shaded Event on the same build without mutation.
    let pending_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], open["observation"]);
    assert_eq!(app.save_bytes(), pending_bytes);

    // Re-seat Government and resolve shaded Event; refuse stale revision first.
    let government = app.seat_agent(GOVERNMENT, "government");
    let (stale_code, stale_ans) = app.ask(&["choose", &government, "2", "2:event:shaded"]);
    assert_eq!((stale_code, &stale_ans["status"]), (1, &json!("refused")));
    assert_eq!(app.save_bytes(), pending_bytes);

    app.decide(&government, "resolve-shaded", "applied");
    let gov_ed = app.settle_for_agents();
    assert_eq!(gov_ed["observation"]["revision"], 4);
    assert_eq!(gov_ed["observation"]["owner"], "Syndicate");
    assert_eq!(gov_ed["observation"]["event_executor"], "Government");
    assert_eq!(
        gov_ed["observation"]["eligibility"]["event_restriction"],
        json!({"faction": "M26", "through_card": 18})
    );
    let gov_report = &gov_ed["table"]["newspaper"]["open"]["report"];
    assert_eq!(
        gov_report["headline"], "Government ends the Event, shaded text",
        "{gov_report}"
    );
    assert_eq!(gov_report["faction"], "Government", "{gov_report}");
    assert_eq!(gov_report["role"], "1st Eligible", "{gov_report}");
    assert_eq!(gov_report["recorded"], "Event", "{gov_report}");
    let gov_elig: Vec<&str> = gov_report["notes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["title"] == "Eligibility")
        .expect("Eligibility note in Government Edition")["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        gov_elig.contains(&"Government recorded the Event."),
        "{gov_elig:?}"
    );
    assert!(
        gov_elig.contains(&"Government is Ineligible for the next card."),
        "{gov_elig:?}"
    );
    app.capture("gov-shaded-edition-4k");
    let at_syn = app.activate("edition", 4);
    assert!(at_syn["table"]["newspaper"]["open"].is_null());

    // Syndicate is 2nd Eligible: Pass + Operations/SAs, NO second Event!
    let syn_actions: Vec<&str> = at_syn["observation"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert!(syn_actions.contains(&"4:syndicate:pass"), "{syn_actions:?}");
    assert!(
        syn_actions
            .iter()
            .all(|id| !id.ends_with(":event:shaded") && !id.ends_with(":event:unshaded")),
        "second Event must not be offered: {syn_actions:?}"
    );
    // Wrong-seat Government refused on Syndicate's Pass and on illegal second Event.
    let syn_bytes = app.save_bytes();
    app.decide(&government, "syndicate:pass", "refused");
    app.decide(&government, "event:shaded", "refused");
    assert_eq!(app.save_bytes(), syn_bytes);

    // Human Syndicate Passes -> settles card 17 once, offering only the advance (#545).
    app.activate("option:syndicate:pass", 4);
    app.choose("syndicate:pass");
    let settled = app.table();
    assert_eq!(settled["observation"]["revision"], 5);
    assert_only_advance(&settled["observation"]);
    assert_eq!(
        settled["observation"]["eligible"],
        json!([false, false, true, true])
    );
    assert_eq!(
        settled["observation"]["eligibility"]["next_card"],
        json!([
            {"faction": "Government", "eligible": false, "reason": "ExecutedEvent"},
            {"faction": "M26", "eligible": false, "reason": "EventMakesIneligible"},
            {"faction": "Directorio", "eligible": true, "reason": "Passed"},
            {"faction": "Syndicate", "eligible": true, "reason": "Passed"},
        ])
    );
    assert_eq!(
        settled["table"]["eligibility"]["track"]["adjusted"], true,
        "{}",
        settled["table"]["eligibility"]
    );
    assert_eq!(
        choice_part(&settled, "execution-heading")["text"],
        "Syndicate · passed",
        "{}",
        settled["table"]["choice"]
    );
    assert_eq!(
        choice_part(&settled, "resources-record:syndicate")["text"],
        "Syndicate Resources 15 → 16"
    );
    assert_eq!(
        choice_part(&settled, "box-record")["text"],
        "Recorded Pass (R 2.3.3)"
    );
    app.capture("gov-shaded-settled-4k");

    // Reopen settled save on the same build: identical state and bytes, no duplicate flips/settlement.
    let settled_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], settled["observation"]);
    assert_eq!(app.save_bytes(), settled_bytes);
    app.quit();

    // Part B: Terror with Kidnap -> Directorio Pass -> Government Pass -> Syndicate shaded
    // with Syndicate Casino management + 4-row Panel 3 (392 × 573 px at 3840×2160).
    app.save = app.root.join("syndicate-shaded-panel3.json");
    {
        let mut session = cuba_libre_unfolded::save::Session::create_seeded(&app.save, 5).unwrap();
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "directorio:pass",
            "government:pass",
        ] {
            let view = session.observe();
            let id = format!("{}:{action}", view.revision);
            session.submit(view.owner, view.revision, &id).unwrap();
        }
    }
    app.launch_size("3840x2160");
    let handoff = app.observe();
    assert_eq!(handoff["observation"]["owner"], "Syndicate");
    assert_eq!(handoff["observation"]["revision"], 7);

    // Syndicate chooses shaded Event as replacement 2nd Eligible.
    app.activate("option:event:shaded", 7);
    app.choose("event:shaded");
    let syn_open = app.table();
    assert_eq!(
        choice_part(&syn_open, "choice-heading")["text"],
        "Syndicate · Shaded Event"
    );

    // Verify Syndicate card 17 shaded Event briefings (Event / piece management, not Construct).
    let syn_resolve_brief = app.activate("option:resolve-shaded", 8);
    assert_eq!(
        choice_part(&syn_resolve_brief, "briefing-rule-ref")["text"],
        "R 5.1, 5.2"
    );
    // Exercise Syndicate Casino management during card 17 shaded Event.
    let syn_remove_brief = app.activate("option:remove", 8);
    assert_eq!(
        choice_part(&syn_remove_brief, "briefing-rule-ref")["text"],
        "R 1.4.1, 1.4.5"
    );
    app.choose("remove");
    let managing = app.table();
    assert_eq!(
        choice_part(&managing, "choice-heading")["text"],
        "Syndicate · Manage own pieces"
    );
    app.activate("piece:havana Syndicate Casino Open", 9);
    let casino_pop = app.table();
    assert!(
        casino_pop["table"]["popover"]["card"]["rows"]
            .to_string()
            .contains("Close 1 Casino in place"),
        "{}",
        casino_pop["table"]["popover"]
    );
    assert!(
        casino_pop["table"]["popover"]["card"]["rows"]
            .to_string()
            .contains("Return 1 Casino to Available"),
        "{}",
        casino_pop["table"]["popover"]
    );
    app.capture("syndicate-casino-popover-4k");
    app.activate("popover:casino-close", 9);
    let after_close = app.table();
    assert_eq!(
        after_close["observation"]["standings"][3]["score"], 2,
        "closing Havana's open Casino drops Syndicate open Casinos 3 -> 2"
    );
    assert_eq!(
        available_forces::drawn_count(&after_close, "syndicate-casino"),
        "7",
        "closing Havana's open Casino in place keeps Available Casinos at 7"
    );
    app.activate("option:done-removal", 10);
    app.choose("done-removal");

    // Resolve shaded Event -> settles card 17 once with 4 chronological rows (Panel 3: 392 × 573)!
    app.activate("option:resolve-shaded", 11);
    app.choose("resolve-shaded");
    let panel3 = app.table();
    assert_only_advance(&panel3["observation"]);
    assert_eq!(
        panel3["observation"]["eligible"],
        json!([true, false, true, false])
    );
    let track = &panel3["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], true);
    let rows: Vec<(&str, &str, Option<&str>)> = track["actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["faction"].as_str().unwrap(),
                a["label"].as_str().unwrap(),
                a["sublabel"].as_str(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("M26", "Terror with Kidnap", None),
            ("Directorio", "Pass", None),
            ("Government", "Pass", None),
            ("Syndicate", "Alberto Bayo", Some("Shaded Event")),
        ]
    );
    // Measure Panel 3 at 3840×2160: 392 × 573 px ([101, 300, 493, 873]).
    let panel_bounds = panel3["table"]["eligibility"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["part"] == "eligibility-panel")
        .expect("eligibility-panel part")["bounds"]
        .as_array()
        .unwrap();
    let [l, t, r, b] = [
        panel_bounds[0].as_f64().unwrap(),
        panel_bounds[1].as_f64().unwrap(),
        panel_bounds[2].as_f64().unwrap(),
        panel_bounds[3].as_f64().unwrap(),
    ];
    assert!(
        (l - 101.25).abs() <= 1.0
            && (t - 300.0).abs() <= 1.0
            && (r - 493.25).abs() <= 1.0
            && (b - 873.0).abs() <= 1.0,
        "Panel 3 bounds expected [101.25, 300, 493.25, 873] (392×573), got [{l}, {t}, {r}, {b}]"
    );
    app.capture("syndicate-shaded-panel3-4k");

    // Reopen settled Panel 3 save on the same build without mutation.
    let panel3_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], panel3["observation"]);
    assert_eq!(app.save_bytes(), panel3_bytes);
    app.quit();
}

/// #504: Unshaded *Alberto Bayo* Event across 1st-Eligible, delegated Rally, pending
/// giver transfer, real `cuba-player` faction sockets, and same-build reopen at 3840×2160.
///
/// Exercises (with zero headless lead-up):
/// 1. Part A (26July opening unshaded -> grant to 26July -> place 4 in Sierra Maestra):
///    Pins `option:event:unshaded` at the untouched opening to verify its live briefing
///    (`Alberto Bayo · unshaded`, `R 5.2`, no `NOT IN THIS TASK` pill), grants Rally to
///    26July, places 4 Underground Guerrillas in Sierra Maestra (cost 0, Available 12 -> 8,
///    Base stays, Active Opposition `-2` unchanged), and verifies Directorio receives 2nd
///    Eligible with Pass + Operations/SAs and NO second Event.
/// 2. Part B (`26July Pass -> Directorio unshaded -> grant to 26July -> 26July asks
///    Government -> Government authorizes -> 26July places 4 -> Government Pass ->
///    Syndicate Pass`):
///    Drives Directorio and Government through real `cuba-player` faction sockets while
///    human plays 26July and Syndicate. Verifies interim factual Edition attributing the
///    grant to Directorio, reopens same-build save during delegated Rally and during the
///    pending Government transfer, refuses wrong-seat (Directorio on 26July's Rally;
///    stale revision) without mutation, verifies Directorio becomes Ineligible while 26July
///    stays Eligible for Pact, settles card 17 once with only the human's `advance-card` offered,
///    and reopens settled without duplicating placements, transfers or settlement.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained card 17 unshaded captures"]
fn native_card_17_unshaded_routes_sockets_delegation_reopen_and_settlement_at_4k() {
    // Part A: untouched opening 26July unshaded -> grant to 26July -> place 4 -> Directorio 2nd Eligible.
    let mut app_a = available_forces::unlaunched("card-17-unshaded-opening-", "issue-504");
    app_a.launch_size("3840x2160");
    let opening_brief = app_a.activate("option:event:unshaded", 0);
    assert_eq!(
        opening_brief["table"]["briefing"]["title"], "Alberto Bayo · unshaded",
        "{}",
        opening_brief["table"]["briefing"]
    );
    assert_eq!(opening_brief["table"]["briefing"]["rule"], "R 2.3.4, 5.2");
    assert!(
        opening_brief["table"]["choice_parts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["part"] != "pill:event:unshaded"),
        "opening event:unshaded must not carry NOT IN THIS TASK pill"
    );
    app_a.capture("m26-opening-unshaded-briefing-4k");

    app_a.choose("event:unshaded");
    app_a.activate("option:rally:beneficiary:26july", 1);
    app_a.choose("rally:beneficiary:26july");
    app_a.activate("option:rally:sierra-maestra:place:4", 2);
    app_a.choose("rally:sierra-maestra:place:4");
    let after_m26 = app_a.table();
    assert_eq!(after_m26["observation"]["revision"], 3);
    assert_eq!(after_m26["observation"]["owner"], "Directorio");
    assert_eq!(after_m26["observation"]["eligibility"]["m26_box"], "Event");
    assert_eq!(
        available_forces::drawn_count(&after_m26, "26july-guerrilla"),
        "8"
    );
    assert!(
        after_m26["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| {
                let id = c["id"].as_str().unwrap();
                !id.ends_with(":event:unshaded") && !id.ends_with(":event:shaded")
            }),
        "no 2nd Event for Directorio after 26July unshaded Event"
    );
    let note_bottom = choice_part(&after_m26, "choice-subtitle-note")["bounds"][3]
        .as_f64()
        .unwrap();
    let row0_top = choice_part(&after_m26, "option:directorio:pass")["bounds"][1]
        .as_f64()
        .unwrap();
    assert!(
        note_bottom + 10. <= row0_top,
        "choice-subtitle-note bottom ({note_bottom}) must sit clearly above Pass row top ({row0_top})"
    );
    app_a.capture("m26-opening-unshaded-after-place-4k");
    app_a.quit();

    // Part B: 26July Pass -> Directorio (socket) unshaded -> grant to 26July (human) ->
    // 26July asks Government (socket) -> reopen Transfer request -> Government authorizes ->
    // 26July places 4 -> Government Pass -> Syndicate (human) Pass -> settled at 4K!
    let mut app = available_forces::unlaunched("card-17-unshaded-delegated-", "issue-504");
    app.launch_size("3840x2160");
    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let _government = app.seat_agent(GOVERNMENT, "government");
    let mut dr_wait = app.player("dr-wait", &["wait", &directorio]);
    app.until_waiting("Directorio");

    app.choose("pass");
    let (code, dr_woke) = app.answered(&mut dr_wait);
    assert_eq!(
        (code, &dr_woke["status"]),
        (0, &json!("decision")),
        "{dr_woke}"
    );
    assert_eq!(dr_woke["view"]["decision"]["faction"], "Directorio");

    app.decide(&directorio, "event:unshaded", "applied");
    app.decide(&directorio, "rally:beneficiary:26july", "applied");
    let grant_ed = app.settle_for_agents();
    assert_eq!(grant_ed["observation"]["revision"], 3);
    assert_eq!(grant_ed["observation"]["owner"], "M26");
    assert_eq!(grant_ed["observation"]["executing"], "M26");
    assert_eq!(grant_ed["observation"]["event_executor"], "Directorio");
    let grant_report = &grant_ed["table"]["newspaper"]["open"]["report"];
    assert_eq!(grant_report["faction"], "Directorio", "{grant_report}");
    assert_eq!(
        grant_report["summary"], "Directorio grants the free Rally to 26July.",
        "{grant_report}"
    );
    app.capture("delegated-grant-edition-4k");
    let at_rally = app.activate("edition", 3);
    assert!(at_rally["table"]["newspaper"]["open"].is_null());
    assert_eq!(
        choice_part(&at_rally, "choice-heading")["text"],
        "26July · Free Rally"
    );

    // Wrong-seat refusal: Directorio socket cannot commit 26July's free Rally.
    let rally_bytes = app.save_bytes();
    app.decide(&directorio, "rally:sierra-maestra:place:4", "refused");
    assert_eq!(app.save_bytes(), rally_bytes);

    // Reopen same-build save during delegated Rally.
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], at_rally["observation"]);
    assert_eq!(app.save_bytes(), rally_bytes);

    // Re-seat Government and Directorio; 26July asks Government for 1 Resource.
    let _directorio = app.seat_agent(DIRECTORIO, "directorio");
    let government = app.seat_agent(GOVERNMENT, "government");
    let mut gov_wait_tx = app.player("gov-wait-tx", &["wait", &government]);
    app.until_waiting("Government");

    app.activate("option:transfer", 3);
    app.choose("transfer");
    app.choose("ask:0:1");
    let (code, gov_tx) = app.answered(&mut gov_wait_tx);
    assert_eq!(
        (code, &gov_tx["status"]),
        (0, &json!("decision")),
        "{gov_tx}"
    );
    assert_eq!(gov_tx["view"]["decision"]["faction"], "Government");
    let pending_tx = app.table();
    assert_eq!(pending_tx["observation"]["revision"], 5);
    assert_eq!(pending_tx["observation"]["owner"], "Government");
    assert_eq!(pending_tx["observation"]["executing"], "M26");
    assert_eq!(pending_tx["observation"]["event_executor"], "Directorio");

    // Reopen same-build save during the Transfer request!
    let tx_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], pending_tx["observation"]);
    assert_eq!(app.save_bytes(), tx_bytes);

    let directorio = app.seat_agent(DIRECTORIO, "directorio");
    let government = app.seat_agent(GOVERNMENT, "government");
    // Wrong seat (Directorio) and stale revision (Government at rev 4 instead of 5) are
    // both refused through the real faction socket without mutating position or save bytes.
    app.decide(&directorio, "authorize:1", "refused");
    assert_eq!(app.save_bytes(), tx_bytes);
    let (stale_code, stale_answer) = app.ask(&["choose", &government, "4", "4:authorize:1"]);
    assert_eq!(
        (stale_code, &stale_answer["status"]),
        (1, &json!("refused")),
        "stale revision submission must be refused: {stale_answer}"
    );
    assert_eq!(app.revision(), 5);
    assert_eq!(app.save_bytes(), tx_bytes);

    // Government authorizes 1 Resource via socket; human 26July resumes and places 4.
    app.decide(&government, "authorize:1", "applied");
    let resumed = app.settle_for_agents();
    assert_eq!(resumed["observation"]["revision"], 6);
    assert_eq!(resumed["observation"]["owner"], "M26");
    assert_eq!(resumed["observation"]["resources"], json!([5, 2, 5, 15]));
    assert!(
        !resumed["table"]["newspaper"]["open"].is_null(),
        "agent Government's authorization inside agent Directorio's Event must open an interim Edition: {}",
        resumed["table"]["newspaper"]
    );
    app.activate("edition", 6);

    let mut gov_wait_2nd = app.player("gov-wait-2nd", &["wait", &government]);
    app.until_waiting("Government");
    app.activate("option:rally:sierra-maestra:place:4", 6);
    app.choose("rally:sierra-maestra:place:4");
    let after_rally = app.table();
    assert_eq!(after_rally["observation"]["revision"], 7);
    assert_eq!(after_rally["observation"]["owner"], "Government");
    assert!(
        !after_rally["table"]["newspaper"]["open"].is_null(),
        "completing agent Directorio's Event must open its factual Edition: {}",
        after_rally["table"]["newspaper"]
    );
    let done_report = &after_rally["table"]["newspaper"]["open"]["report"];
    assert_eq!(done_report["faction"], "Directorio", "{done_report}");
    assert_eq!(done_report["recorded"], "Event", "{done_report}");
    assert_eq!(done_report["role"], "1st Eligible", "{done_report}");
    assert_eq!(
        done_report["headline"], "Directorio ends the Event, unshaded text",
        "{done_report}"
    );
    app.activate("edition", 7);
    let (code, gov_2nd) = app.answered(&mut gov_wait_2nd);
    assert_eq!(
        (code, &gov_2nd["status"]),
        (0, &json!("decision")),
        "{gov_2nd}"
    );
    assert_eq!(gov_2nd["view"]["decision"]["faction"], "Government");
    assert_eq!(
        gov_2nd["view"]["state"]["eligibility"]["directorio_box"],
        "Event"
    );

    // Government Passes via socket (5 -> 8), then human Syndicate Passes (15 -> 16) -> settles once!
    app.decide(&government, "government:pass", "applied");
    let gov_pass_ed = app.settle_for_agents();
    assert_eq!(gov_pass_ed["observation"]["revision"], 8);
    assert_eq!(gov_pass_ed["observation"]["owner"], "Syndicate");
    assert!(
        !gov_pass_ed["table"]["newspaper"]["open"].is_null(),
        "agent Government's Pass must open its factual Edition: {}",
        gov_pass_ed["table"]["newspaper"]
    );
    app.activate("edition", 8);
    app.activate("option:syndicate:pass", 8);
    app.choose("syndicate:pass");
    let settled = app.table();
    assert_eq!(settled["observation"]["revision"], 9);
    assert_eq!(settled["observation"]["resources"], json!([8, 2, 5, 16]));
    assert_only_advance(&settled["observation"]);
    assert!(settled["observation"]["eligibility"]["event_restriction"].is_null());
    assert_eq!(
        settled["observation"]["eligibility"]["next_card"],
        json!([
            {"faction": "Government", "eligible": true, "reason": "Passed"},
            {"faction": "M26", "eligible": true, "reason": "Passed"},
            {"faction": "Directorio", "eligible": false, "reason": "ExecutedEvent"},
            {"faction": "Syndicate", "eligible": true, "reason": "Passed"},
        ])
    );
    assert_eq!(
        choice_part(&settled, "execution-heading")["text"],
        "Syndicate · passed"
    );
    app.capture("delegated-unshaded-settled-4k");

    // Reopen settled save on the same build without mutation or duplicate settlement.
    let settled_bytes = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], settled["observation"]);
    assert_eq!(app.save_bytes(), settled_bytes);
    app.quit();
}
