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
    /// The answer to a command, with the table's frames run meanwhile.
    pub(super) fn answered(&mut self, asked: &mut Asked) -> (i32, Value) {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            self.settled_table();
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
    pub(super) fn key(&mut self, key: &str) -> Value {
        let revision = self.revision();
        self.request(json!({"op":"key","revision":revision,"key":key}), true);
        self.settled_table()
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
    while app.observe()["pending"] != json!(["faction seats"]) {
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
