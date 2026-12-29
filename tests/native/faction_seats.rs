//! #203: agent sessions play handed-over factions at the windowless table, over its socket,
//! while the human's side is driven through the development seat. The window starts each
//! one's client itself, a stand-in for Codex that is installed, signed in and checked for
//! this run alone. It runs no model: the test asks the table what its session would.
//! Kidnap's die is a 1 (`Session::KIDNAP_ROLLS_1`).
use super::{available_forces::start, *};
use cuba_libre_unfolded::agent_clients::{Client, GAME, Rooms};
use std::{
    io::{BufRead, BufReader, ErrorKind, Write},
    os::unix::{fs::PermissionsExt, net::UnixStream},
    time::{Duration, Instant, SystemTime},
};
use unfolded_client_launch::{Launcher, Machine};

/// Handing Government, 26July, Directorio and Syndicate over, and taking them back. The
/// controls on their cards are `seat_controls`'s.
pub(super) const GOVERNMENT: &str = "F1";
pub(super) const M26: &str = "F2";
pub(super) const DIRECTORIO: &str = "F3";
pub(super) const SYNDICATE: &str = "F4";

/// Codex as the game's checks and its launch meet it. A session of it asks the game's own
/// tool server for its tools, as every client does, and calls none.
const STAND_IN: &str = r#"#!/bin/sh
case "$1" in
--version) echo "codex-cli VERSION" ;;
login) echo "Logged in using ChatGPT" ;;
debug) echo '{"models":[{"slug":"MODEL"}]}' ;;
*)
  admission=$(sed -n 's/^env = { \(.*\) = "\(.*\)" }$/\1=\2/p' "$CODEX_HOME/${HOME##*/}.config.toml")
  {
    echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"a stand-in","version":"1"}}}'
    echo '{"jsonrpc":"2.0","method":"notifications/initialized"}'
    echo '{"jsonrpc":"2.0","id":2,"method":"tools/list"}'
    exec sleep 600
  } | env "$admission" 'PROGRAM' seat "$HOME.seat"
  ;;
esac
"#;

/// Keys that could be a generator's state or the face-down order.
fn assert_hidden(answer: &Value) {
    let text = answer.to_string();
    for hidden in ["random", "draw_deck", "seed", "played_cards"] {
        assert!(!text.contains(&format!("\"{hidden}")), "{hidden} is told");
    }
}

/// A session's request in progress, as its client's tool server makes it.
pub(super) struct Asked {
    call: BufReader<UnixStream>,
    heard: Vec<u8>,
}
impl Asked {
    /// Its answer, when that has come.
    pub(super) fn ended(&mut self) -> Option<Value> {
        match self.call.read_until(b'\n', &mut self.heard) {
            Err(error) if error.kind() == ErrorKind::WouldBlock => None,
            read => {
                read.unwrap();
                let answer = serde_json::from_slice(&self.heard).unwrap();
                assert_hidden(&answer);
                Some(answer)
            }
        }
    }
}

impl Native {
    /// The folder of this run alone in which its app finds the clients.
    fn programs(&self) -> PathBuf {
        self.socket.with_file_name("programs")
    }
    /// What the app of this run is started with, so that no client or sign-in of the owner's
    /// is within its reach.
    pub(super) fn env(&self) -> [(&'static str, std::ffi::OsString); 2] {
        let owners = std::env::var_os("PATH").unwrap_or_default();
        let path = std::iter::once(self.programs()).chain(std::env::split_paths(&owners));
        [
            ("PATH", std::env::join_paths(path).unwrap()),
            ("XDG_DATA_HOME", self.socket.with_file_name("data").into()),
        ]
    }
    /// Where the sessions of the running app's table are, and where it listens for them.
    pub(super) fn rooms(&self) -> Rooms {
        Rooms {
            data: self.socket.with_file_name("data/cuba-libre-unfolded"),
            save: self.save.clone(),
        }
    }
    /// Install the stand-in for Codex, and record what the owner would have.
    fn install_stand_in(&self) {
        let program = self.programs().join(Client::Codex.name());
        if program.exists() {
            return;
        }
        let pin = GAME.pin(Client::Codex);
        let stand_in = STAND_IN
            .replace("VERSION", pin.version)
            .replace("MODEL", pin.model)
            .replace("PROGRAM", env!("CARGO_BIN_EXE_cuba-libre"));
        std::fs::create_dir_all(self.programs()).unwrap();
        std::fs::write(&program, stand_in).unwrap();
        std::fs::set_permissions(&program, PermissionsExt::from_mode(0o700)).unwrap();
        let mut machine = Machine::this(&self.rooms().data);
        for (name, value) in self.env() {
            machine.env.retain(|(known, _)| known != name);
            machine.env.push((name.into(), value));
        }
        let launcher = Launcher {
            game: GAME,
            machine,
        };
        let now = SystemTime::now();
        launcher.confirm_no_charges(Client::Codex, now).unwrap();
        launcher.record_check(Client::Codex, now).unwrap();
        let ready = launcher.readiness(Client::Codex);
        assert!(ready.ready(), "{:?}", ready.refused);
    }
    /// Hand a faction over with its key, and run the table's frames until its client runs,
    /// which asks the table nothing more: its launch.
    pub(super) fn hand_over(&mut self, key: &str, faction: &str) -> Value {
        self.install_stand_in();
        self.key(key);
        self.press(&format!("seat:{faction}:codex"));
        let socket = self.rooms().socket();
        let sessions = socket.parent().unwrap();
        let file =
            |number: u32, ending: &str| sessions.join(format!("{faction}-{number}.{ending}"));
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            let view = self.settled_table();
            let last = (1..).take_while(|&it| file(it, "seat").exists()).last();
            if let Some(last) = last.filter(|&it| file(it, "started.json").exists()) {
                return serde_json::from_slice(&std::fs::read(file(last, "seat")).unwrap())
                    .unwrap();
            }
            assert!(
                Instant::now() < end,
                "{faction}'s client does not run: {}",
                view["table"]["faction_seats"]
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    /// Ask the table as a session does.
    pub(super) fn player(&self, request: Value) -> Asked {
        let mut call = UnixStream::connect(self.rooms().socket()).unwrap();
        writeln!(call, "{request}").unwrap();
        call.set_nonblocking(true).unwrap();
        Asked {
            call: BufReader::new(call),
            heard: Vec::new(),
        }
    }
    /// The answer to a request, with the table's frames run meanwhile.
    pub(super) fn answered(&mut self, asked: &mut Asked) -> Value {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            self.settled_table();
            if let Some(answer) = asked.ended() {
                return answer;
            }
            assert!(Instant::now() < end, "a request was not answered");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    /// The answer to a request made while `pending` keeps the table unsettled, with
    /// `steps` of table time run at once.
    pub(super) fn answered_while(&mut self, asked: &mut Asked, steps: u32, pending: &str) -> Value {
        loop {
            let view = self.request(json!({"op":"advance","steps":steps}), true);
            assert!(view["pending"].to_string().contains(pending), "{view}");
            if let Some(answer) = asked.ended() {
                return answer;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    pub(super) fn ask(&mut self, request: Value) -> Value {
        let mut asked = self.player(request);
        self.answered(&mut asked)
    }
    /// What a session sees as it looks at the table.
    pub(super) fn look(&mut self, player: &str) -> Value {
        let seen = self.ask(json!({"op": "observe", "player": player}));
        assert_eq!(seen["status"], "observed", "{seen}");
        seen
    }
    pub(super) fn key(&mut self, key: &str) -> Value {
        let revision = self.revision();
        self.request(json!({"op":"key","revision":revision,"key":key}), true);
        self.settled_table()
    }
    pub(super) fn revision(&mut self) -> u64 {
        self.table()["observation"]["revision"].as_u64().unwrap()
    }
    /// Hand a faction over, and have its session sit and look at the table: its identity.
    pub(super) fn seat_agent(&mut self, key: &str, faction: &str) -> String {
        let launch = self.hand_over(key, faction);
        let sat = self.ask(json!({"op": "sit", "key": launch["key"]}));
        assert_eq!(sat["status"], "joined", "{sat}");
        let player = sat["player"].as_str().unwrap().to_owned();
        let seen = self.look(&player);
        assert_eq!(seen["brief"]["faction"], seen["view"]["faction"]);
        assert_eq!(seen["view"]["faction"], launch["faction"]);
        player
    }
    /// A session's choice at the present revision.
    pub(super) fn decide(&mut self, player: &str, action: &str, status: &str) -> Value {
        let revision = self.revision();
        let answer = self.ask(choice(player, revision, &format!("{revision}:{action}")));
        assert_eq!(answer["status"], status, "{action}: {answer}");
        answer
    }
    pub(super) fn save_bytes(&self) -> Vec<u8> {
        std::fs::read(&self.save).unwrap()
    }
}

/// A session's request to make the choice `id`.
pub(super) fn choice(player: &str, revision: u64, id: &str) -> Value {
    json!({"op": "choose", "player": player, "revision": revision, "id": id})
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
    let player = app.seat_agent(M26, "26july");
    let observed = app.look(&player);
    assert_eq!(observed["view"]["decision"]["yours"], true, "{observed}");
    let settled = app.settled_table();
    assert_eq!(settled["pending"], json!([]), "{settled}");
    let revision = settled["observation"]["revision"].as_u64().unwrap();
    let pass = format!("{revision}:pass");
    assert!(
        observed["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|offered| offered["id"] == pass && offered["supported"] == true),
        "{observed}"
    );
    let saved = app.save_bytes();
    let mut queued = app.player(choice(&player, revision, &pass));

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
    let answer = loop {
        if let Some(ended) = queued.ended() {
            break ended;
        }
        assert!(
            Instant::now() < end,
            "the closed socket did not end the request"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(answer["status"], "closed", "{answer}");
    assert_eq!(answer["reason"], "The table closed.", "{answer}");
    // The path goes once the queued request has its answer.
    while app.rooms().socket().exists() {
        assert!(Instant::now() < end, "the closed table left its socket");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(app.save_bytes(), saved);
}
